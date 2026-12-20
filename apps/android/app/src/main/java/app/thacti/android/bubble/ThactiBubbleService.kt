package app.thacti.android.bubble

import android.accessibilityservice.AccessibilityService
import android.annotation.SuppressLint
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.view.GestureDetector
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import app.thacti.android.ThactiApp
import app.thacti.android.ai.TransformMode
import app.thacti.android.audio.AudioRecorderEngine
import app.thacti.android.audio.VoiceCaptureForegroundService
import app.thacti.android.storage.ThaiRegisterPreset
import app.thacti.android.storage.VoiceHistoryEntity
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.util.UUID

/**
 * Thacti Floating Bubble Accessibility Service:
 * - Renders a draggable 52dp `TYPE_ACCESSIBILITY_OVERLAY` bubble (no SYSTEM_ALERT_WINDOW needed).
 * - Automatically hides inside all 18 Thai banking/wallet apps, password managers, password/PIN/OTP fields.
 * - Tap = Dictation (Groq Whisper + DeepSeek Tinglish) -> 3-Tier Safe Insert.
 * - Double-Tap = Auto `TH <-> EN` translate focused field text.
 * - Long-Press = Compact Action Sheet (4 Thai Registers + Copy Recovery).
 */
class ThactiBubbleService : AccessibilityService() {
    private val serviceScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val recorder = AudioRecorderEngine()
    private val mainHandler = Handler(Looper.getMainLooper())

    private var windowManager: WindowManager? = null
    private var bubbleView: TextView? = null
    private var bubbleParams: WindowManager.LayoutParams? = null
    private var sheetView: View? = null

    private var currentPackage: String = ""
    private var currentNode: AccessibilityNodeInfo? = null
    private var blockedPackagesCache: Set<String> = emptySet()

    private val app: ThactiApp
        get() = application as ThactiApp

    override fun onServiceConnected() {
        super.onServiceConnected()
        windowManager = getSystemService(WINDOW_SERVICE) as WindowManager
        serviceScope.launch {
            blockedPackagesCache = app.repository.enabledBlockedPackages()
        }
        isRunning = true
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        val pkg = event?.packageName?.toString().orEmpty()
        if (pkg.isNotEmpty() && pkg != packageName) {
            currentPackage = pkg
        }

        val focused = rootInActiveWindow?.findFocus(AccessibilityNodeInfo.FOCUS_INPUT)
        currentNode = focused

        if (!bubbleEnabledByTile || focused == null || !focused.isEditable) {
            if (recorder.isRecording() && isBlockedNow(focused)) {
                cancelRecording()
            }
            hideBubble()
            return
        }

        if (isBlockedNow(focused)) {
            if (recorder.isRecording()) cancelRecording()
            hideBubble()
            return
        }

        showBubble()
    }

    override fun onInterrupt() {
        cancelRecording()
        hideSheet()
        hideBubble()
    }

    override fun onDestroy() {
        super.onDestroy()
        isRunning = false
        cancelRecording()
        hideSheet()
        hideBubble()
        serviceScope.cancel()
    }

    private fun isBlockedNow(node: AccessibilityNodeInfo?): Boolean {
        val snapshot = NodePrivacySnapshot(
            packageName = node?.packageName?.toString() ?: currentPackage,
            isPassword = node?.isPassword == true,
            isSensitiveData = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                node?.isAccessibilityDataSensitive == true
            } else {
                false
            },
            inputType = node?.inputType ?: 0,
            hintOrLabel = buildString {
                append(node?.hintText?.toString().orEmpty())
                append(' ')
                append(node?.contentDescription?.toString().orEmpty())
            },
        )
        val guard = ThaiPrivacyGuard(
            blockedPackages = blockedPackagesCache.ifEmpty {
                app.thactiBuiltinBlockedPackages()
            },
        )
        return guard.evaluate(snapshot) is GuardDecision.Blocked
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun showBubble() {
        if (bubbleView != null) return
        val wm = windowManager ?: return
        val density = resources.displayMetrics.density
        val sizePx = (52 * density).toInt()

        val view = TextView(this).apply {
            text = "🎙"
            textSize = 20f
            gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
            background = GradientDrawable().apply {
                shape = GradientDrawable.OVAL
                setColor(Color.parseColor("#E64F46E5"))
                setStroke((2 * density).toInt(), Color.parseColor("#9938BDF8"))
            }
            elevation = 10 * density
        }

        val params = WindowManager.LayoutParams(
            sizePx,
            sizePx,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.END
            x = (12 * density).toInt()
            y = (320 * density).toInt()
        }

        val detector = GestureDetector(
            this,
            object : GestureDetector.SimpleOnGestureListener() {
                override fun onSingleTapConfirmed(e: MotionEvent): Boolean {
                    onBubbleTap()
                    return true
                }

                override fun onDoubleTap(e: MotionEvent): Boolean {
                    onBubbleDoubleTapTranslate()
                    return true
                }

                override fun onLongPress(e: MotionEvent) {
                    showActionSheet()
                }
            },
        )

        var startX = 0
        var startY = 0
        var touchX = 0f
        var touchY = 0f

        view.setOnTouchListener { _, ev ->
            detector.onTouchEvent(ev)
            when (ev.action) {
                MotionEvent.ACTION_DOWN -> {
                    startX = params.x
                    startY = params.y
                    touchX = ev.rawX
                    touchY = ev.rawY
                }
                MotionEvent.ACTION_MOVE -> {
                    val dx = (touchX - ev.rawX).toInt()
                    val dy = (ev.rawY - touchY).toInt()
                    params.x = (startX + dx).coerceAtLeast(0)
                    params.y = (startY + dy).coerceAtLeast(48)
                    runCatching { wm.updateViewLayout(view, params) }
                }
            }
            true
        }

        runCatching {
            wm.addView(view, params)
            bubbleView = view
            bubbleParams = params
        }
    }

    private fun hideBubble() {
        val v = bubbleView ?: return
        runCatching { windowManager?.removeView(v) }
        bubbleView = null
        bubbleParams = null
    }

    private fun setBubbleVisual(label: String, colorHex: String) {
        mainHandler.post {
            val density = resources.displayMetrics.density
            bubbleView?.apply {
                text = label
                background = GradientDrawable().apply {
                    shape = GradientDrawable.OVAL
                    setColor(Color.parseColor(colorHex))
                    setStroke((2 * density).toInt(), Color.parseColor("#AAFFFFFF"))
                }
            }
        }
    }

    private fun onBubbleTap() {
        if (isBlockedNow(currentNode)) {
            cancelRecording()
            hideBubble()
            return
        }

        if (!recorder.isRecording()) {
            VoiceCaptureForegroundService.start(this)
            val res = recorder.start()
            if (res.isFailure) {
                VoiceCaptureForegroundService.stop(this)
                Toast.makeText(this, "กรุณาอนุญาตสิทธิ์ไมโครโฟนในแอป Thacti", Toast.LENGTH_SHORT).show()
                return
            }
            setBubbleVisual("■", "#E6E11D48")
        } else {
            stopAndTranscribe()
        }
    }

    private fun cancelRecording() {
        if (recorder.isRecording()) {
            recorder.cancel()
        }
        VoiceCaptureForegroundService.stop(this)
        setBubbleVisual("🎙", "#E64F46E5")
    }

    private fun stopAndTranscribe() {
        val wavResult = recorder.stopAndEncodeWav()
        VoiceCaptureForegroundService.stop(this)
        val wavBytes = wavResult.getOrElse { err ->
            setBubbleVisual("🎙", "#E64F46E5")
            Toast.makeText(this, err.message ?: "อัดเสียงไม่สำเร็จ", Toast.LENGTH_SHORT).show()
            return
        }

        setBubbleVisual("…", "#E6D97706")
        val targetPkg = currentPackage
        val targetNode = currentNode

        serviceScope.launch {
            val started = System.currentTimeMillis()
            val settings = app.repository.getSettings()
            val groqKey = app.repository.getApiKey(settings.sttProvider)
            if (groqKey.isNullOrBlank()) {
                setBubbleVisual("🎙", "#E64F46E5")
                Toast.makeText(this@ThactiBubbleService, "กรุณาตั้งค่า Groq API Key ในแอป Thacti", Toast.LENGTH_SHORT).show()
                return@launch
            }

            val glossary = app.repository.listGlossary().filter { it.enabled }.map { it.term }
            val rawText = app.groqStt.transcribe(
                apiKey = groqKey,
                wavBytes = wavBytes,
                model = settings.sttModel,
                promptHint = app.thactiPromptHint(glossary),
            ).getOrElse { err ->
                setBubbleVisual("🎙", "#E64F46E5")
                Toast.makeText(this@ThactiBubbleService, "Groq STT ผิดพลาด: ${err.message}", Toast.LENGTH_SHORT).show()
                return@launch
            }

            if (rawText.isBlank()) {
                setBubbleVisual("🎙", "#E64F46E5")
                return@launch
            }

            val deepSeekKey = app.repository.getApiKey(settings.llmProvider)
            val finalText = if (!deepSeekKey.isNullOrBlank()) {
                app.deepSeekLlm.transform(
                    apiKey = deepSeekKey,
                    inputText = rawText,
                    mode = TransformMode.TinglishDictation,
                    model = settings.llmModel,
                    particle = settings.thaiParticle,
                    defaultRegister = settings.defaultRegister,
                    keepEnglishTerms = settings.keepEnglishTerms,
                    glossaryTerms = glossary,
                ).getOrDefault(rawText)
            } else {
                rawText
            }

            val id = UUID.randomUUID().toString()
            app.repository.recovery.push(id, rawText, finalText, targetPkg)

            var injected = false
            if (!isBlockedNow(targetNode)) {
                val tier = SafeTextInjector.inject(this@ThactiBubbleService, targetNode, finalText)
                injected = tier != InjectionTier.CLIPBOARD_FALLBACK
            }

            val latency = System.currentTimeMillis() - started
            withContext(Dispatchers.IO) {
                app.repository.insertHistory(
                    VoiceHistoryEntity(
                        id = id,
                        createdAt = System.currentTimeMillis(),
                        sourcePackage = targetPkg,
                        sttProvider = settings.sttProvider,
                        llmProvider = settings.llmProvider,
                        mode = "dictation",
                        rawTranscript = rawText,
                        finalText = finalText,
                        injected = injected,
                        latencyMs = latency,
                    ),
                )
            }
            setBubbleVisual("🎙", "#E64F46E5")
        }
    }

    private fun onBubbleDoubleTapTranslate() {
        val node = currentNode ?: return
        if (isBlockedNow(node)) return
        val sourceText = node.text?.toString()?.trim().orEmpty()
        if (sourceText.isEmpty()) {
            Toast.makeText(this, "ไม่มีข้อความในช่องพิมพ์ให้แปล", Toast.LENGTH_SHORT).show()
            return
        }
        serviceScope.launch {
            val settings = app.repository.getSettings()
            runLlmOnFocusedNode(
                node,
                sourceText,
                TransformMode.Translate(settings.translationPair, settings.customTargetLanguage),
            )
        }
    }

    private fun translateFocusedWith(pair: String, customTarget: String? = null) {
        val node = currentNode ?: return
        if (isBlockedNow(node)) return
        val sourceText = node.text?.toString()?.trim()?.ifEmpty {
            app.repository.recovery.latest()?.finalText.orEmpty()
        }.orEmpty()
        if (sourceText.isEmpty()) {
            Toast.makeText(this, "ไม่มีข้อความให้แปล", Toast.LENGTH_SHORT).show()
            return
        }
        runLlmOnFocusedNode(node, sourceText, TransformMode.Translate(pair, customTarget))
    }

    private fun runLlmOnFocusedNode(
        node: AccessibilityNodeInfo,
        sourceText: String,
        mode: TransformMode,
    ) {
        setBubbleVisual("…", "#E60284C7")
        serviceScope.launch {
            val settings = app.repository.getSettings()
            val deepSeekKey = app.repository.getApiKey(settings.llmProvider)
            if (deepSeekKey.isNullOrBlank()) {
                setBubbleVisual("🎙", "#E64F46E5")
                Toast.makeText(this@ThactiBubbleService, "กรุณาตั้งค่า DeepSeek API Key ในแอป Thacti", Toast.LENGTH_SHORT).show()
                return@launch
            }
            val glossary = app.repository.listGlossary().filter { it.enabled }.map { it.term }
            val result = app.deepSeekLlm.transform(
                apiKey = deepSeekKey,
                inputText = sourceText,
                mode = mode,
                model = settings.llmModel,
                particle = settings.thaiParticle,
                defaultRegister = settings.defaultRegister,
                keepEnglishTerms = settings.keepEnglishTerms,
                glossaryTerms = glossary,
            )
            result.onSuccess { text ->
                if (!isBlockedNow(node)) {
                    SafeTextInjector.inject(this@ThactiBubbleService, node, text)
                }
            }.onFailure { err ->
                Toast.makeText(this@ThactiBubbleService, "DeepSeek ผิดพลาด: ${err.message}", Toast.LENGTH_SHORT).show()
            }
            setBubbleVisual("🎙", "#E64F46E5")
        }
    }

    private fun showActionSheet() {
        hideSheet()
        val wm = windowManager ?: return
        val density = resources.displayMetrics.density
        val pad = (10 * density).toInt()

        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad, pad, pad)
            background = GradientDrawable().apply {
                cornerRadius = 20 * density
                setColor(Color.parseColor("#F20F172A"))
                setStroke((1 * density).toInt(), Color.parseColor("#5538BDF8"))
            }
        }

        val translateRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val translateActions = listOf(
            "TH↔EN" to { translateFocusedWith("th_en") },
            "TH↔จีน" to { translateFocusedWith("th_zh_cn") },
            "TH↔ตัวเต็ม" to { translateFocusedWith("th_zh_tw") },
            "TH↔JP" to { translateFocusedWith("th_ja") },
            "TH↔KR" to { translateFocusedWith("th_ko") },
            "ภาษาหลัก" to { onBubbleDoubleTapTranslate() },
        )
        for ((label, handler) in translateActions) {
            val btn = TextView(this).apply {
                text = label
                textSize = 11f
                setTextColor(Color.parseColor("#6EE7B7"))
                setPadding((8 * density).toInt(), (5 * density).toInt(), (8 * density).toInt(), (5 * density).toInt())
                setOnClickListener {
                    hideSheet()
                    handler()
                }
            }
            translateRow.addView(btn)
        }

        val registerRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val registerActions = listOf(
            "แชท" to { applyRegister(ThaiRegisterPreset.CASUAL) },
            "สุภาพ" to { applyRegister(ThaiRegisterPreset.POLITE) },
            "ทางการ" to { applyRegister(ThaiRegisterPreset.FORMAL) },
            "Bullet" to { applyRegister(ThaiRegisterPreset.CONCISE) },
            "→ไทย" to { translateFocusedWith("any_to_target", "ภาษาไทย") },
            "✕" to { hideSheet() },
        )
        for ((label, handler) in registerActions) {
            val btn = TextView(this).apply {
                text = label
                textSize = 11f
                setTextColor(Color.WHITE)
                setPadding((8 * density).toInt(), (5 * density).toInt(), (8 * density).toInt(), (5 * density).toInt())
                setOnClickListener {
                    hideSheet()
                    handler()
                }
            }
            registerRow.addView(btn)
        }

        container.addView(translateRow)
        container.addView(registerRow)

        val params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
            y = (110 * density).toInt()
        }

        runCatching {
            wm.addView(container, params)
            sheetView = container
        }
    }

    private fun applyRegister(preset: ThaiRegisterPreset) {
        val node = currentNode ?: return
        val source = node.text?.toString()?.trim()?.ifEmpty {
            app.repository.recovery.latest()?.rawTranscript.orEmpty()
        }.orEmpty()
        if (source.isEmpty()) return
        runLlmOnFocusedNode(node, source, TransformMode.ThaiRegister(preset))
    }

    private fun hideSheet() {
        val v = sheetView ?: return
        runCatching { windowManager?.removeView(v) }
        sheetView = null
    }

    companion object {
        @Volatile
        var isRunning: Boolean = false

        @Volatile
        var bubbleEnabledByTile: Boolean = true
    }
}
