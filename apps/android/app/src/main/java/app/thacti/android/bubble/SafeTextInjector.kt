package app.thacti.android.bubble

import android.accessibilityservice.AccessibilityService
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.os.Bundle
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.Toast

enum class InjectionTier {
    API33_INPUT_CONNECTION,
    ACCESSIBILITY_SET_TEXT,
    CLIPBOARD_FALLBACK,
}

object SafeTextInjector {
    fun sanitizeForSafeInsert(text: String): String = text.trimEnd('\r', '\n')

    /**
     * 3-Tier Safe Text Injection (never synthesizes Enter / Send):
     * 1. Android 13+ (API 33+): `AccessibilityService.inputMethod?.currentInputConnection?.commitText`
     * 2. Android 10+: `ACTION_SET_TEXT` preserving cursor selection
     * 3. Fallback: ClipboardManager + Toast prompt
     */
    fun inject(
        service: AccessibilityService,
        focusedNode: AccessibilityNodeInfo?,
        rawText: String,
    ): InjectionTier {
        val clean = sanitizeForSafeInsert(rawText)
        if (clean.isEmpty()) return InjectionTier.CLIPBOARD_FALLBACK

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val ic = runCatching { service.inputMethod?.currentInputConnection }.getOrNull()
            if (ic != null) {
                runCatching {
                    ic.commitText(clean, 1, null)
                    return InjectionTier.API33_INPUT_CONNECTION
                }
            }
        }

        if (focusedNode != null && focusedNode.isEditable) {
            val existing = focusedNode.text?.toString().orEmpty()
            val start = focusedNode.textSelectionStart.coerceIn(0, existing.length)
            val end = focusedNode.textSelectionEnd.coerceIn(start, existing.length)
            val merged = buildString {
                append(existing.substring(0, start))
                append(clean)
                append(existing.substring(end))
            }
            val args = Bundle().apply {
                putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, merged)
            }
            if (focusedNode.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args)) {
                return InjectionTier.ACCESSIBILITY_SET_TEXT
            }
        }

        copyToClipboard(service, clean)
        Toast.makeText(service, "คัดลอกลงคลิปบอร์ดแล้ว — แตะวางได้เลย", Toast.LENGTH_SHORT).show()
        return InjectionTier.CLIPBOARD_FALLBACK
    }

    fun copyToClipboard(context: Context, text: String) {
        val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return
        cm.setPrimaryClip(ClipData.newPlainText("Thacti", text))
    }
}
