package app.thacti.android.bubble

import android.text.InputType
import app.thacti.android.storage.ThaiBanksSeed

sealed interface GuardDecision {
    data object Allowed : GuardDecision
    data class Blocked(val reason: String) : GuardDecision
}

data class NodePrivacySnapshot(
    val packageName: String,
    val isPassword: Boolean,
    val isSensitiveData: Boolean,
    val inputType: Int,
    val hintOrLabel: String,
)

/**
 * Pure, testable Thai Banking & Sensitive Field Privacy Guard.
 * Evaluated before showing the bubble, before starting audio, and before injecting text.
 */
class ThaiPrivacyGuard(
    private val blockedPackages: Set<String> = ThaiBanksSeed.BUILTIN_BLOCKED_PACKAGES
        .map { it.first.lowercase() }
        .toSet(),
    private val sensitiveKeywords: List<String> = ThaiBanksSeed.SENSITIVE_FIELD_KEYWORDS,
) {
    fun evaluate(node: NodePrivacySnapshot): GuardDecision {
        if (node.isPassword || node.isSensitiveData) {
            return GuardDecision.Blocked("ช่องกรอกรหัสผ่าน/ข้อมูลอ่อนไหว")
        }

        if (isSensitiveInputType(node.inputType)) {
            return GuardDecision.Blocked("ช่องรหัสผ่าน/ตัวเลข/PIN/เบอร์โทร")
        }

        val pkg = node.packageName.trim().lowercase()
        if (pkg.isNotEmpty() && pkg in blockedPackages) {
            return GuardDecision.Blocked("แอปในรายการป้องกันธนาคาร/ความปลอดภัย ($pkg)")
        }

        val labelLower = node.hintOrLabel.lowercase()
        if (labelLower.isNotEmpty()) {
            val hit = sensitiveKeywords.firstOrNull { labelLower.contains(it.lowercase()) }
            if (hit != null) {
                return GuardDecision.Blocked("พบคำอ่อนไหวในช่องพิมพ์ ($hit)")
            }
        }

        return GuardDecision.Allowed
    }

    companion object {
        fun isSensitiveInputType(inputType: Int): Boolean {
            if (inputType == InputType.TYPE_NULL) return false
            val clazz = inputType and InputType.TYPE_MASK_CLASS
            val variation = inputType and InputType.TYPE_MASK_VARIATION

            if (clazz == InputType.TYPE_CLASS_NUMBER || clazz == InputType.TYPE_CLASS_PHONE) {
                return true
            }
            if (clazz == InputType.TYPE_CLASS_TEXT) {
                return variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
                    variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD ||
                    variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
            }
            return false
        }
    }
}
