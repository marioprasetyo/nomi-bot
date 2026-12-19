package ai.nomibot.app

import ai.nomibot.app.state.RemoteAppController
import ai.nomibot.remote.NomiBotRemoteClient
import ai.nomibot.sdk.PlatformSecretStore
import androidx.compose.ui.window.ComposeUIViewController
import kotlinx.cinterop.ExperimentalForeignApi
import platform.Foundation.NSFileManager
import platform.Foundation.NSHomeDirectory
import platform.UIKit.UIDevice
import platform.UIKit.UIViewController

@OptIn(ExperimentalForeignApi::class)
fun MainViewController(secretStore: PlatformSecretStore): UIViewController {
    val dataDir = NSHomeDirectory() + "/Documents/nomibot-remote"
    NSFileManager.defaultManager.createDirectoryAtPath(
        path = dataDir,
        withIntermediateDirectories = true,
        attributes = null,
        error = null,
    )
    val client = NomiBotRemoteClient(dataDir = dataDir, secretStore = secretStore)
    val controller = RemoteAppController(
        client = client,
        platformName = "ios",
        defaultDeviceName = UIDevice.currentDevice.name,
    )
    return ComposeUIViewController {
        NomiBotApp(controller)
    }
}
