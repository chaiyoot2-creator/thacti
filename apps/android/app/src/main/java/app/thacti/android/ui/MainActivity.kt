package app.thacti.android.ui

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.ScrollableTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import app.thacti.android.ThactiApp
import app.thacti.android.ai.TransformMode
import app.thacti.android.audio.AudioRecorderEngine
import app.thacti.android.audio.VoiceCaptureForegroundService
import app.thacti.android.bubble.SafeTextInjector
import app.thacti.android.bubble.ThactiBubbleService
import app.thacti.android.storage.AppSettings
import app.thacti.android.storage.ConfiguredProvider
import app.thacti.android.storage.GlossaryTermEntity
import app.thacti.android.storage.PrivacyBlocklistEntity
import app.thacti.android.storage.ThaiParticleProfile
import app.thacti.android.storage.ThaiRegisterPreset
import app.thacti.android.storage.VoiceHistoryEntity
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val thactiApp = application as ThactiApp
        setContent {
            MaterialTheme(
                colorScheme = darkColorScheme(
                    background = Color(0xFF020617),
                    surface = Color(0xFF0F172A),
                    primary = Color(0xFF6366F1),
                    secondary = Color(0xFF38BDF8),
                ),
            ) {
                ThactiCompanionScreen(app = thactiApp)
            }
        }
    }
}

@Composable
private fun ThactiCompanionScreen(app: ThactiApp) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var tabIndex by remember { mutableIntStateOf(0) }
    var settings by remember { mutableStateOf(AppSettings()) }
    var providers by remember { mutableStateOf<List<ConfiguredProvider>>(emptyList()) }
    var history by remember { mutableStateOf<List<VoiceHistoryEntity>>(emptyList()) }
    var glossary by remember { mutableStateOf<List<GlossaryTermEntity>>(emptyList()) }
    var blocklist by remember { mutableStateOf<List<PrivacyBlocklistEntity>>(emptyList()) }
    var statusBanner by remember { mutableStateOf<String?>(null) }

    var hasMicPermission by remember {
        mutableStateOf(
            ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) ==
                PackageManager.PERMISSION_GRANTED,
        )
    }

    val micLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        hasMicPermission = granted
    }

    suspend fun reloadAll() {
        app.repository.ensureSeeded()
        settings = app.repository.getSettings()
        providers = app.repository.listConfiguredProviders()
        history = app.repository.searchHistory("")
        glossary = app.repository.listGlossary()
        blocklist = app.repository.listBlocklist()
    }

    LaunchedEffect(Unit) {
        reloadAll()
    }

    val tabs = listOf("BYOK & ภาษาไทย", "เชื่อมต่อ PC", "ประวัติ", "คำเฉพาะ", "ธนาคารไทย/Blocklist")

    Scaffold(
        containerColor = Color(0xFF020617),
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .padding(horizontal = 16.dp, vertical = 12.dp),
        ) {
            Text(
                text = "Thacti Android",
                style = MaterialTheme.typography.headlineSmall,
                fontWeight = FontWeight.Bold,
                color = Color.White,
            )
            Text(
                text = "Floating Bubble · Groq Whisper + DeepSeek · 18 Thai Banks Shield",
                style = MaterialTheme.typography.bodySmall,
                color = Color(0xFF94A3B8),
            )

            Spacer(Modifier.height(10.dp))

            // Permission & Accessibility Onboarding Banner
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF1E293B)),
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(
                        text = "สถานะสิทธิ์การทำงาน (ใช้ร่วมกับ Gboard เดิม)",
                        style = MaterialTheme.typography.labelLarge,
                        color = Color(0xFFE2E8F0),
                    )
                    Spacer(Modifier.height(6.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(
                            onClick = { micLauncher.launch(Manifest.permission.RECORD_AUDIO) },
                        ) {
                            Text(if (hasMicPermission) "✓ ไมโครโฟนพร้อม" else "อนุญาตไมโครโฟน")
                        }
                        Button(
                            onClick = {
                                context.startActivity(
                                    Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
                                        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                                )
                            },
                            colors = ButtonDefaults.buttonColors(containerColor = Color(0xFF4F46E5)),
                        ) {
                            Text(
                                if (ThactiBubbleService.isRunning) {
                                    "✓ ปุ่มลอยเปิดอยู่"
                                } else {
                                    "เปิด Thacti Bubble"
                                },
                            )
                        }
                    }
                }
            }

            statusBanner?.let { msg ->
                Spacer(Modifier.height(8.dp))
                Text(
                    text = msg,
                    style = MaterialTheme.typography.bodySmall,
                    color = Color(0xFF38BDF8),
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(Color(0xFF0C4A6E), RoundedCornerShape(10.dp))
                        .padding(10.dp),
                )
            }

            Spacer(Modifier.height(10.dp))

            ScrollableTabRow(
                selectedTabIndex = tabIndex,
                containerColor = Color(0xFF0F172A),
                edgePadding = 4.dp,
            ) {
                tabs.forEachIndexed { idx, title ->
                    Tab(
                        selected = tabIndex == idx,
                        onClick = { tabIndex = idx },
                        text = { Text(title, maxLines = 1) },
                    )
                }
            }

            Spacer(Modifier.height(12.dp))

            when (tabIndex) {
                0 -> ByokAndThaiTab(
                    settings = settings,
                    providers = providers,
                    onSaveKey = { id, key ->
                        scope.launch {
                            app.repository.saveApiKey(id, key)
                            providers = app.repository.listConfiguredProviders()
                            statusBanner = "บันทึกคีย์ $id ด้วย Android Keystore AES-256-GCM แล้ว"
                        }
                    },
                    onTestKey = { id ->
                        scope.launch {
                            val key = app.repository.getApiKey(id)
                            if (key.isNullOrBlank()) {
                                statusBanner = "กรุณาบันทึกคีย์ $id ก่อนทดสอบ"
                                return@launch
                            }
                            val res = if (id == "groq") {
                                app.groqStt.testConnection(key)
                            } else {
                                app.deepSeekLlm.testConnection(key)
                            }
                            statusBanner = res.fold(
                                onSuccess = { ms -> "เชื่อมต่อ $id สำเร็จ ($ms ms)" },
                                onFailure = { err -> "เชื่อมต่อ $id ไม่สำเร็จ: ${err.message}" },
                            )
                        }
                    },
                    onUpdateSettings = { next ->
                        settings = next
                        scope.launch {
                            app.repository.saveSettings(next)
                            statusBanner = "บันทึกการตั้งค่าแล้ว"
                        }
                    },
                )
                1 -> PhoneMicBridgeTab(
                    app = app,
                    onStatus = { statusBanner = it },
                )
                2 -> HistoryListTab(
                    history = history,
                    onCopy = { text ->
                        SafeTextInjector.copyToClipboard(context, text)
                        statusBanner = "คัดลอกลงคลิปบอร์ดแล้ว"
                    },
                )
                3 -> GlossaryListTab(
                    terms = glossary,
                    onAdd = { term ->
                        scope.launch {
                            app.repository.upsertGlossary(term, null, "general")
                            glossary = app.repository.listGlossary()
                        }
                    },
                    onDelete = { id ->
                        scope.launch {
                            app.repository.deleteGlossary(id)
                            glossary = app.repository.listGlossary()
                        }
                    },
                )
                4 -> BlocklistAppsTab(
                    entries = blocklist,
                    onAdd = { pkg, label ->
                        scope.launch {
                            app.repository.addBlocklistPackage(pkg, label)
                            blocklist = app.repository.listBlocklist()
                        }
                    },
                    onToggle = { id, enabled ->
                        scope.launch {
                            app.repository.toggleBlocklist(id, enabled)
                            blocklist = app.repository.listBlocklist()
                        }
                    },
                )
            }
        }
    }
}

@Composable
private fun ByokAndThaiTab(
    settings: AppSettings,
    providers: List<ConfiguredProvider>,
    onSaveKey: (String, String) -> Unit,
    onTestKey: (String) -> Unit,
    onUpdateSettings: (AppSettings) -> Unit,
) {
    LazyColumn(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item {
            ProviderKeyCard(
                providerId = "groq",
                title = "Groq Whisper (STT หลัก)",
                hint = providers.firstOrNull { it.providerId == "groq" }?.keyHint,
                placeholder = "gsk_...",
                onSave = { onSaveKey("groq", it) },
                onTest = { onTestKey("groq") },
            )
        }
        item {
            ProviderKeyCard(
                providerId = "deepseek",
                title = "DeepSeek (LLM หลัก)",
                hint = providers.firstOrNull { it.providerId == "deepseek" }?.keyHint,
                placeholder = "sk-...",
                onSave = { onSaveKey("deepseek", it) },
                onTest = { onTestKey("deepseek") },
            )
        }
        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF0F172A)),
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("โปรไฟล์คำลงท้ายภาษาไทย", fontWeight = FontWeight.SemiBold, color = Color.White)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(
                            ThaiParticleProfile.KRAB to "ครับ",
                            ThaiParticleProfile.KA to "ค่ะ/คะ",
                            ThaiParticleProfile.NONE to "ไม่เติม",
                        ).forEach { (profile, label) ->
                            FilterChip(
                                selected = settings.thaiParticle == profile,
                                onClick = { onUpdateSettings(settings.copy(thaiParticle = profile)) },
                                label = { Text(label) },
                            )
                        }
                    }

                    Text("ระดับภาษาเริ่มต้น", fontWeight = FontWeight.SemiBold, color = Color.White)
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(
                            ThaiRegisterPreset.CASUAL to "แชท",
                            ThaiRegisterPreset.POLITE to "สุภาพ",
                            ThaiRegisterPreset.FORMAL to "ทางการ",
                            ThaiRegisterPreset.CONCISE to "Bullet",
                        ).forEach { (preset, label) ->
                            FilterChip(
                                selected = settings.defaultRegister == preset,
                                onClick = { onUpdateSettings(settings.copy(defaultRegister = preset)) },
                                label = { Text(label) },
                            )
                        }
                    }

                    Text(
                        "คู่ภาษาแปลเริ่มต้น (Double-Tap ปุ่มลอย)",
                        fontWeight = FontWeight.SemiBold,
                        color = Color.White,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(
                            "th_en" to "TH↔EN",
                            "th_zh_cn" to "TH↔จีนตัวย่อ",
                            "th_zh_tw" to "TH↔จีนตัวเต็ม",
                        ).forEach { (pairId, label) ->
                            FilterChip(
                                selected = settings.translationPair == pairId,
                                onClick = { onUpdateSettings(settings.copy(translationPair = pairId)) },
                                label = { Text(label) },
                            )
                        }
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(
                            "th_ja" to "TH↔ญี่ปุ่น",
                            "th_ko" to "TH↔เกาหลี",
                            "any_to_target" to "กำหนดเอง",
                        ).forEach { (pairId, label) ->
                            FilterChip(
                                selected = settings.translationPair == pairId,
                                onClick = { onUpdateSettings(settings.copy(translationPair = pairId)) },
                                label = { Text(label) },
                            )
                        }
                    }
                    if (settings.translationPair == "any_to_target") {
                        OutlinedTextField(
                            value = settings.customTargetLanguage,
                            onValueChange = {
                                onUpdateSettings(settings.copy(customTargetLanguage = it))
                            },
                            placeholder = { Text("พิมพ์ภาษาปลายทาง เช่น จีนตัวย่อ, ฝรั่งเศส, เวียดนาม") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ProviderKeyCard(
    providerId: String,
    title: String,
    hint: String?,
    placeholder: String,
    onSave: (String) -> Unit,
    onTest: () -> Unit,
) {
    var input by remember(providerId) { mutableStateOf("") }
    Card(
        colors = CardDefaults.cardColors(containerColor = Color(0xFF0F172A)),
        shape = RoundedCornerShape(16.dp),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(title, fontWeight = FontWeight.SemiBold, color = Color.White)
                Text(
                    text = hint ?: "ยังไม่ตั้งค่า",
                    style = MaterialTheme.typography.labelSmall,
                    color = if (hint != null) Color(0xFF34D399) else Color(0xFFFBBF24),
                )
            }
            OutlinedTextField(
                value = input,
                onValueChange = { input = it },
                placeholder = { Text(placeholder) },
                visualTransformation = PasswordVisualTransformation(),
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(
                    enabled = input.isNotBlank(),
                    onClick = {
                        onSave(input.trim())
                        input = ""
                    },
                ) {
                    Text("บันทึก (Keystore)")
                }
                OutlinedButton(enabled = hint != null, onClick = onTest) {
                    Text("ทดสอบการเชื่อมต่อ")
                }
            }
        }
    }
}

@Composable
private fun HistoryListTab(
    history: List<VoiceHistoryEntity>,
    onCopy: (String) -> Unit,
) {
    if (history.isEmpty()) {
        Text(
            text = "ยังไม่มีประวัติการสั่งงานด้วยเสียง",
            color = Color(0xFF94A3B8),
            modifier = Modifier.padding(16.dp),
        )
        return
    }
    LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        items(history, key = { it.id }) { item ->
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF0F172A)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(item.finalText, color = Color.White)
                    Spacer(Modifier.height(4.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "${item.sourcePackage} · ${item.latencyMs} ms",
                            style = MaterialTheme.typography.labelSmall,
                            color = Color(0xFF94A3B8),
                        )
                        OutlinedButton(onClick = { onCopy(item.finalText) }) {
                            Text("คัดลอก")
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun GlossaryListTab(
    terms: List<GlossaryTermEntity>,
    onAdd: (String) -> Unit,
    onDelete: (Long) -> Unit,
) {
    var input by remember { mutableStateOf("") }
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedTextField(
                value = input,
                onValueChange = { input = it },
                placeholder = { Text("เพิ่มคำเฉพาะ เช่น Thacti, K PLUS") },
                singleLine = true,
                modifier = Modifier.weight(1f),
            )
            Button(
                enabled = input.isNotBlank(),
                onClick = {
                    onAdd(input.trim())
                    input = ""
                },
            ) {
                Text("เพิ่ม")
            }
        }
        LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            items(terms, key = { it.id }) { item ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(Color(0xFF0F172A), RoundedCornerShape(12.dp))
                        .padding(horizontal = 12.dp, vertical = 8.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(item.term, color = Color.White)
                    OutlinedButton(onClick = { onDelete(item.id) }) {
                        Text("ลบ")
                    }
                }
            }
        }
    }
}

@Composable
private fun PhoneMicBridgeTab(
    app: ThactiApp,
    onStatus: (String) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val bridgeState by app.lanBridge.state.collectAsState()
    val phoneMicRecorder = remember { AudioRecorderEngine() }
    var isRecordingPhoneMic by remember { mutableStateOf(false) }
    var pairingInput by remember { mutableStateOf("") }
    var clipInput by remember { mutableStateOf("") }

    LazyColumn(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF0F172A)),
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = "Serverless LAN / Tailscale E2EE Bridge",
                        fontWeight = FontWeight.SemiBold,
                        color = Color.White,
                    )
                    Text(
                        text = bridgeState.statusText,
                        style = MaterialTheme.typography.bodySmall,
                        color = if (bridgeState.connected) Color(0xFF34D399) else Color(0xFF94A3B8),
                    )
                    OutlinedTextField(
                        value = pairingInput,
                        onValueChange = { pairingInput = it },
                        placeholder = { Text("วางรหัส thacti://pair?d=... จาก Windows PC") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Button(
                            enabled = pairingInput.isNotBlank(),
                            onClick = {
                                val res = app.lanBridge.connectWithPairingUri(pairingInput)
                                res.onFailure { onStatus("จับคู่ไม่สำเร็จ: ${it.message}") }
                            },
                        ) {
                            Text("เชื่อมต่อ PC (E2EE)")
                        }
                        if (bridgeState.connected) {
                            OutlinedButton(onClick = { app.lanBridge.disconnect() }) {
                                Text("ตัดการเชื่อมต่อ")
                            }
                        }
                    }
                }
            }
        }

        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF0F172A)),
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = "Phone Mic → PC Cursor",
                        fontWeight = FontWeight.SemiBold,
                        color = Color.White,
                    )
                    Text(
                        text = "พูดใส่มือถือแล้วส่งข้อความที่ขัดเกลาแล้วตรงเข้าเคอร์เซอร์ Windows ผ่าน LAN/Tailscale แบบ E2EE",
                        style = MaterialTheme.typography.bodySmall,
                        color = Color(0xFF94A3B8),
                    )
                    Button(
                        enabled = bridgeState.connected,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = if (isRecordingPhoneMic) Color(0xFFE11D48) else Color(0xFF4F46E5),
                        ),
                        onClick = {
                            if (!isRecordingPhoneMic) {
                                VoiceCaptureForegroundService.start(context)
                                if (phoneMicRecorder.start().isSuccess) {
                                    isRecordingPhoneMic = true
                                    onStatus("กำลังอัดเสียง Phone Mic — แตะอีกครั้งเพื่อส่งเข้า PC")
                                } else {
                                    VoiceCaptureForegroundService.stop(context)
                                    onStatus("กรุณาอนุญาตสิทธิ์ไมโครโฟนก่อน")
                                }
                            } else {
                                isRecordingPhoneMic = false
                                val wavRes = phoneMicRecorder.stopAndEncodeWav()
                                VoiceCaptureForegroundService.stop(context)
                                val wav = wavRes.getOrElse {
                                    onStatus("อัดเสียงไม่สำเร็จ: ${it.message}")
                                    return@Button
                                }
                                scope.launch {
                                    val started = System.currentTimeMillis()
                                    val settings = app.repository.getSettings()
                                    val groqKey = app.repository.getApiKey(settings.sttProvider)
                                    if (groqKey.isNullOrBlank()) {
                                        onStatus("กรุณาตั้งค่า Groq API Key ก่อน")
                                        return@launch
                                    }
                                    val glossary = app.repository.listGlossary().filter { it.enabled }.map { it.term }
                                    val raw = app.groqStt.transcribe(
                                        groqKey,
                                        wav,
                                        settings.sttModel,
                                        app.thactiPromptHint(glossary),
                                    ).getOrElse {
                                        onStatus("Groq STT ผิดพลาด: ${it.message}")
                                        return@launch
                                    }
                                    val dsKey = app.repository.getApiKey(settings.llmProvider)
                                    val polished = if (!dsKey.isNullOrBlank()) {
                                        app.deepSeekLlm.transform(
                                            apiKey = dsKey,
                                            inputText = raw,
                                            mode = TransformMode.TinglishDictation,
                                            model = settings.llmModel,
                                            particle = settings.thaiParticle,
                                            defaultRegister = settings.defaultRegister,
                                            keepEnglishTerms = settings.keepEnglishTerms,
                                            glossaryTerms = glossary,
                                        ).getOrDefault(raw)
                                    } else {
                                        raw
                                    }
                                    val latency = System.currentTimeMillis() - started
                                    val sent = app.lanBridge.sendPhoneMicText(raw, polished, latency)
                                    onStatus(
                                        if (sent) "ส่งเข้าเคอร์เซอร์ PC แล้ว ($latency ms)" else "ส่งไม่สำเร็จ — ตรวจสอบการเชื่อมต่อ PC",
                                    )
                                }
                            }
                        },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(if (isRecordingPhoneMic) "■ หยุดและส่งเข้า PC ทันที" else "🎙 กดเพื่อพูดเข้าเคอร์เซอร์ PC")
                    }
                }
            }
        }

        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF0F172A)),
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("ส่งข้อความ / Clipboard ไปยัง PC", fontWeight = FontWeight.SemiBold, color = Color.White)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        OutlinedTextField(
                            value = clipInput,
                            onValueChange = { clipInput = it },
                            placeholder = { Text("พิมพ์หรือวางข้อความ...") },
                            singleLine = true,
                            modifier = Modifier.weight(1f),
                        )
                        Button(
                            enabled = bridgeState.connected && clipInput.isNotBlank(),
                            onClick = {
                                if (app.lanBridge.sendClipboardToPc(clipInput.trim())) {
                                    clipInput = ""
                                    onStatus("ส่ง Clipboard E2EE ไปยัง PC แล้ว")
                                }
                            },
                        ) {
                            Text("ส่ง")
                        }
                    }
                    bridgeState.lastClipboardFromPc?.let { fromPc ->
                        Text(
                            text = "ล่าสุดจาก PC: $fromPc",
                            style = MaterialTheme.typography.bodySmall,
                            color = Color(0xFF38BDF8),
                        )
                    }
                    if (bridgeState.syncedPrompts.isNotEmpty()) {
                        Text(
                            text = "Prompts ที่ซิงก์จาก Desktop (${bridgeState.syncedPrompts.size} รายการ):",
                            style = MaterialTheme.typography.labelMedium,
                            color = Color(0xFFE2E8F0),
                        )
                        bridgeState.syncedPrompts.forEach { p ->
                            Text(
                                text = "• ${p.title}: ${p.instruction}",
                                style = MaterialTheme.typography.bodySmall,
                                color = Color(0xFF94A3B8),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun BlocklistAppsTab(
    entries: List<PrivacyBlocklistEntity>,
    onAdd: (String, String) -> Unit,
    onToggle: (Long, Boolean) -> Unit,
) {
    var pkgInput by remember { mutableStateOf("") }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedTextField(
                value = pkgInput,
                onValueChange = { pkgInput = it },
                placeholder = { Text("เพิ่ม package name เช่น com.example.bank") },
                singleLine = true,
                modifier = Modifier.weight(1f),
            )
            Button(
                enabled = pkgInput.isNotBlank(),
                onClick = {
                    onAdd(pkgInput.trim(), pkgInput.trim())
                    pkgInput = ""
                },
            ) {
                Text("เพิ่ม")
            }
        }
        LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            items(entries, key = { it.id }) { entry ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(Color(0xFF0F172A), RoundedCornerShape(12.dp))
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Checkbox(
                        checked = entry.enabled,
                        onCheckedChange = { onToggle(entry.id, it) },
                    )
                    Column {
                        Text(entry.displayLabel, color = Color.White, fontWeight = FontWeight.Medium)
                        Text(
                            entry.packageName,
                            style = MaterialTheme.typography.labelSmall,
                            color = Color(0xFF94A3B8),
                        )
                    }
                }
            }
        }
    }
}
