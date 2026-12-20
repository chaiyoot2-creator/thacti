package app.thacti.android

import android.app.Application
import android.os.Build
import app.thacti.android.ai.DeepSeekLlmClient
import app.thacti.android.ai.GroqSttClient
import app.thacti.android.ai.ThaiPromptEngine
import app.thacti.android.storage.ThaiBanksSeed
import app.thacti.android.storage.ThactiDatabase
import app.thacti.android.storage.ThactiRepository
import app.thacti.android.sync.LanBridgeClient
import app.thacti.android.sync.ThactiE2eeCrypto
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import okhttp3.OkHttpClient
import java.util.UUID
import java.util.concurrent.TimeUnit

class ThactiApp : Application() {
    private val appScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    lateinit var database: ThactiDatabase
        private set

    lateinit var repository: ThactiRepository
        private set

    lateinit var httpClient: OkHttpClient
        private set

    lateinit var groqStt: GroqSttClient
        private set

    lateinit var deepSeekLlm: DeepSeekLlmClient
        private set

    lateinit var lanBridge: LanBridgeClient
        private set

    override fun onCreate() {
        super.onCreate()
        database = ThactiDatabase.build(this)
        repository = ThactiRepository(database.dao())
        httpClient = OkHttpClient.Builder()
            .connectTimeout(10, TimeUnit.SECONDS)
            .readTimeout(25, TimeUnit.SECONDS)
            .writeTimeout(20, TimeUnit.SECONDS)
            .build()
        groqStt = GroqSttClient(httpClient)
        deepSeekLlm = DeepSeekLlmClient(httpClient)
        lanBridge = LanBridgeClient(
            myDeviceId = "and-${UUID.randomUUID()}",
            myDeviceName = "${Build.MANUFACTURER} ${Build.MODEL}".trim(),
            myKeyPair = ThactiE2eeCrypto.generateP256KeyPair(),
        )

        appScope.launch {
            repository.ensureSeeded()
        }
    }

    fun thactiBuiltinBlockedPackages(): Set<String> =
        ThaiBanksSeed.BUILTIN_BLOCKED_PACKAGES.map { it.first.lowercase() }.toSet()

    fun thactiPromptHint(glossary: List<String>): String? =
        ThaiPromptEngine.buildWhisperPromptHint(glossary)
}
