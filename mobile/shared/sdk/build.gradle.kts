import com.android.build.api.dsl.KotlinMultiplatformAndroidLibraryTarget
import java.util.Properties
import org.gradle.api.plugins.ExtensionAware
import org.jetbrains.kotlin.gradle.plugin.mpp.KotlinNativeTarget

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.kotlin.serialization)
    alias(libs.plugins.kover)
}

val bindgenVersion = "0.3.7"
val rustCrate = "nomibot-remote-ffi"
val rustLibrary = "nomibot_remote_ffi"
val cinteropPackage = "$rustLibrary.cinterop"

val exe = if (System.getProperty("os.name").startsWith("Windows")) ".exe" else ""

val rustWorkspace: File = layout.settingsDirectory.dir("rust").asFile.canonicalFile
val rustRelease = providers.gradleProperty("nomibot.rust.release").map(String::toBoolean).getOrElse(false)
val rustProfile = if (rustRelease) "release" else "debug"
val rustTarget = rustWorkspace.resolve("target")
val bindgen = rustTarget.resolve("tools/bin/gobley-uniffi-bindgen$exe")
val bindingsConfig = rustWorkspace.resolve("crates/$rustCrate/kotlin-bindings.toml")
val uniffiDir = layout.buildDirectory.dir("generated/uniffi/bindings")

val cargo: String = System.getenv("PATH").orEmpty().split(File.pathSeparator)
    .map { File(it, "cargo$exe") }
    .firstOrNull { it.canExecute() }?.path
    ?: File(System.getProperty("user.home"), ".cargo/bin/cargo$exe").path

val hostLibrary: File = rustTarget.resolve("$rustProfile/${System.mapLibraryName(rustLibrary)}")

val iosDeploymentTarget = "15.0"

val cargoNdkVersion = "4.1.2"
val cargoNdk = rustTarget.resolve("tools/bin/cargo-ndk$exe")
val androidAbis = listOf("arm64-v8a", "armeabi-v7a", "x86_64")
val androidMinSdk = libs.versions.android.minSdk.get()
val androidJniLibsDir = layout.buildDirectory.dir("generated/uniffi/jniLibs")

val androidNdk: File? = run {
    System.getenv("ANDROID_NDK_HOME")?.takeIf { it.isNotBlank() }?.let { return@run File(it) }
    val localProperties = Properties().apply {
        layout.settingsDirectory.file("local.properties").asFile.takeIf { it.isFile }?.reader()?.use { load(it) }
    }
    val sdk = (System.getenv("ANDROID_HOME")?.takeIf { it.isNotBlank() } ?: localProperties.getProperty("sdk.dir"))
        ?.let(::File) ?: return@run null
    val pinned = providers.gradleProperty("nomibot.android.ndkVersion").orNull
    if (pinned != null) return@run sdk.resolve("ndk/$pinned")
    sdk.resolve("ndk").listFiles()?.filter { it.isDirectory }
        ?.maxByOrNull { dir -> dir.name.split('.').map { it.toIntOrNull() ?: 0 }.fold(0L) { acc, part -> acc * 100_000 + part } }
}

val appleTriples = mapOf(
    "iosArm64" to "aarch64-apple-ios",
    "iosSimulatorArm64" to "aarch64-apple-ios-sim",
)

val rustSources = files(
    rustWorkspace.resolve("Cargo.toml"),
    rustWorkspace.resolve("Cargo.lock"),
    rustWorkspace.resolve("../../rust/crates/nomibot-core/Cargo.toml"),
    rustWorkspace.resolve("../../rust/crates/nomibot-core/src"),
    rustWorkspace.resolve("crates/nomibot-remote-client/Cargo.toml"),
    rustWorkspace.resolve("crates/nomibot-remote-client/src"),
    rustWorkspace.resolve("crates/nomibot-remote-ffi/Cargo.toml"),
    rustWorkspace.resolve("crates/nomibot-remote-ffi/src"),
    bindingsConfig,
)

fun Exec.cargoBuild(triple: String?) {
    group = "rust"
    workingDir = rustWorkspace
    commandLine(
        buildList {
            addAll(listOf(cargo, "build", "--package", rustCrate))
            if (rustRelease) add("--release")
            if (triple != null) addAll(listOf("--target", triple))
        },
    )
    if (triple != null && triple in appleTriples.values) {
        environment("IPHONEOS_DEPLOYMENT_TARGET", iosDeploymentTarget)
    }
    inputs.files(rustSources)
}

val installBindgen = tasks.register<Exec>("installBindgen") {
    group = "rust"
    description = "Installs pinned gobley-uniffi-bindgen $bindgenVersion into mobile/rust/target/tools."
    commandLine(
        cargo, "install", "gobley-uniffi-bindgen",
        "--version", bindgenVersion, "--locked", "--root", rustTarget.resolve("tools").path,
    )
    inputs.property("version", bindgenVersion)
    outputs.file(bindgen)
}

val cargoBuildHost = tasks.register<Exec>("cargoBuildHost") {
    description = "Builds $rustCrate for the host machine to extract UniFFI bindings."
    cargoBuild(triple = null)
    outputs.file(hostLibrary)
}

val generateUniffiBindings = tasks.register<Exec>("generateUniffiBindings") {
    group = "rust"
    description = "Generates Kotlin Multiplatform bindings and cinterop header for $rustCrate."
    dependsOn(installBindgen, cargoBuildHost)
    val outDir = uniffiDir.get().asFile
    commandLine(
        bindgen.path, "--library", hostLibrary.path, "--crate", rustLibrary,
        "--config", bindingsConfig.path, "--out-dir", outDir.path,
    )
    inputs.file(hostLibrary)
    inputs.file(bindingsConfig)
    outputs.dir(outDir)
}

val installCargoNdk = tasks.register<Exec>("installCargoNdk") {
    group = "rust"
    description = "Installs pinned cargo-ndk $cargoNdkVersion into mobile/rust/target/tools."
    commandLine(
        cargo, "install", "cargo-ndk",
        "--version", cargoNdkVersion, "--locked", "--root", rustTarget.resolve("tools").path,
    )
    inputs.property("version", cargoNdkVersion)
    outputs.file(cargoNdk)
}

val cargoBuildAndroid = tasks.register<Exec>("cargoBuildAndroid") {
    group = "rust"
    description = "Builds $rustCrate for ${androidAbis.joinToString()} into build/generated/uniffi/jniLibs."
    dependsOn(installCargoNdk)
    val outDir = androidJniLibsDir.get().asFile
    val resolvedNdkPath: String? = androidNdk?.takeIf { it.isDirectory }?.path
    val cargoPath = cargo
    val cargoNdkParent = cargoNdk.parent
    val envPath = System.getenv("PATH").orEmpty()
    val minSdk = androidMinSdk
    val abis = androidAbis
    val crate = rustCrate
    val release = rustRelease
    workingDir = rustWorkspace
    inputs.files(rustSources)
    inputs.property("abis", abis)
    outputs.dir(outDir)
    doFirst {
        val ndk = requireNotNull(resolvedNdkPath) {
            "No Android NDK found: set ANDROID_NDK_HOME or install one via the Android SDK manager."
        }
        val path = listOf(cargoNdkParent, File(cargoPath).parent, envPath)
        environment("PATH", path.joinToString(File.pathSeparator))
        environment("ANDROID_NDK_HOME", ndk)
        commandLine(
            buildList {
                addAll(listOf(cargoPath, "ndk", "--platform", minSdk, "--output-dir", outDir.path))
                abis.forEach { addAll(listOf("--target", it)) }
                addAll(listOf("build", "--package", crate))
                if (release) add("--release")
            },
        )
    }
}

fun generated(sourceSet: String) = generateUniffiBindings.map { uniffiDir.get().dir("$sourceSet/kotlin") }

kotlin {
    jvmToolchain(libs.versions.jvm.toolchain.get().toInt())

    (this as ExtensionAware).extensions.configure<KotlinMultiplatformAndroidLibraryTarget>("android") {
        namespace = "ai.nomibot.sdk"
        compileSdk = libs.versions.android.compileSdk.get().toInt()
        minSdk = libs.versions.android.minSdk.get().toInt()
        withHostTest {}
    }

    iosArm64()
    iosSimulatorArm64()

    targets.withType<KotlinNativeTarget>().configureEach {
        val triple = appleTriples.getValue(name)
        val libraryDir = rustTarget.resolve("$triple/$rustProfile")
        val cargoBuildTarget = tasks.register<Exec>("cargoBuild${name.replaceFirstChar(Char::uppercase)}") {
            description = "Builds $rustCrate as a static library for $triple."
            cargoBuild(triple)
            outputs.file(libraryDir.resolve("lib$rustLibrary.a"))
        }
        compilations.getByName("main").cinterops.create(rustLibrary) {
            definitionFile.set(project.file("src/nativeInterop/cinterop/$rustLibrary.def"))
            packageName(cinteropPackage)
            headers(uniffiDir.map { it.file("nativeInterop/cinterop/headers/$rustLibrary/$rustLibrary.h") })
            extraOpts("-libraryPath", libraryDir.path, "-staticLibrary", "lib$rustLibrary.a")
            tasks.named(interopProcessingTaskName).configure {
                dependsOn(generateUniffiBindings, cargoBuildTarget)
            }
        }
    }

    sourceSets {
        commonMain {
            kotlin.srcDir(generated("commonMain"))
            dependencies {
                api(libs.coroutines.core)
                api(libs.serialization.json)
                implementation(libs.atomicfu)
            }
        }
        commonTest.dependencies {
            implementation(kotlin("test"))
            implementation(libs.coroutines.test)
        }
        androidMain {
            kotlin.srcDir(generated("androidMain"))
            dependencies {
                implementation("net.java.dev.jna:jna:${libs.versions.jna.get()}@aar")
                implementation(libs.androidx.annotation)
            }
        }
        nativeMain {
            kotlin.srcDir(generated("nativeMain"))
        }
    }
}

tasks.matching { it.name.endsWith("ArtProfile") }.configureEach {
    dependsOn(generateUniffiBindings)
}
