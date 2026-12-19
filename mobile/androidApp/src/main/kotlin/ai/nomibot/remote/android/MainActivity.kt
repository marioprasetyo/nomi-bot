package ai.nomibot.remote.android

import ai.nomibot.app.NomiBotApp
import ai.nomibot.app.state.RemoteAppController
import ai.nomibot.remote.NomiBotRemoteClient
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import java.io.File

class MainActivity : ComponentActivity() {
    private var controller: RemoteAppController? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val dataDir = File(filesDir, "nomibot-remote").apply { mkdirs() }.absolutePath
        val secretStore = AndroidSecretStore(applicationContext)
        val client = NomiBotRemoteClient(dataDir = dataDir, secretStore = secretStore)
        val appController = RemoteAppController(
            client = client,
            platformName = "android",
            defaultDeviceName = Build.MODEL ?: "Android",
        )
        controller = appController

        setContent {
            NomiBotApp(appController)
        }
    }

    override fun onDestroy() {
        controller?.dispose()
        controller = null
        super.onDestroy()
    }
}
