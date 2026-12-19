plugins {
    alias(libs.plugins.kotlin.multiplatform) apply false
    alias(libs.plugins.kotlin.serialization) apply false
    alias(libs.plugins.compose.compiler) apply false
    alias(libs.plugins.compose.multiplatform) apply false
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.android.kmp.library) apply false
    alias(libs.plugins.kover)
}

dependencies {
    kover(projects.shared.sdk)
    kover(projects.shared.app)
}

kover {
    reports {
        filters {
            excludes {
                packages("ai.nomibot.sdk", "uniffi.*")
            }
        }
    }
}
