package app.thacti.android.ai

import app.thacti.android.storage.ThaiParticleProfile
import app.thacti.android.storage.ThaiRegisterPreset

enum class TranslateDirection { THAI_TO_ENGLISH, ENGLISH_TO_THAI }

sealed interface TransformMode {
    data object TinglishDictation : TransformMode
    data class ThaiRegister(val preset: ThaiRegisterPreset) : TransformMode
    data object AutoTranslateThEn : TransformMode
    data class Translate(val pair: String, val customTarget: String? = null) : TransformMode
}

object ThaiPromptEngine {
    const val MAX_GLOSSARY_TERMS = 50

    fun detectThaiRatio(text: String): Float {
        var nonWs = 0
        var thai = 0
        for (ch in text) {
            if (ch.isWhitespace()) continue
            nonWs++
            if (ch in '\u0E00'..'\u0E7F') thai++
        }
        return if (nonWs == 0) 0f else thai.toFloat() / nonWs.toFloat()
    }

    fun resolveAutoTranslateDirection(text: String): TranslateDirection =
        if (detectThaiRatio(text) >= 0.30f) {
            TranslateDirection.THAI_TO_ENGLISH
        } else {
            TranslateDirection.ENGLISH_TO_THAI
        }

    private fun particleInstruction(profile: ThaiParticleProfile): String = when (profile) {
        ThaiParticleProfile.KRAB ->
            "ใช้คำลงท้ายสุภาพ 'ครับ' อย่างเป็นธรรมชาติ (ไม่ใส่ซ้ำทุกประโยคหากยาวเกินไป)"
        ThaiParticleProfile.KA ->
            "ใช้คำลงท้ายสุภาพผู้หญิงให้ถูกหลักภาษาไทยอย่างเคร่งครัด: ใช้ 'คะ' สำหรับประโยคคำถาม/เรียกขาน, ใช้ 'ค่ะ' สำหรับประโยคบอกเล่า/ตอบรับ, และใช้ 'นะคะ' สำหรับการขอร้องหรือน้ำเสียงอ่อนโยน"
        ThaiParticleProfile.NONE ->
            "ห้ามเติมคำลงท้าย 'ครับ' หรือ 'ค่ะ/คะ' เพิ่มเอง คงเฉพาะสิ่งที่ผู้พูดระบุจริง"
    }

    private fun registerInstruction(
        register: ThaiRegisterPreset,
        particle: ThaiParticleProfile,
    ): String = when (register) {
        ThaiRegisterPreset.CASUAL ->
            "โทนแชทกันเอง (LINE/Slack/เพื่อนร่วมงาน): กระชับ เป็นธรรมชาติ ไม่ใช้ภาษาทางการเกินจริง"
        ThaiRegisterPreset.POLITE ->
            "โทนสุภาพทำงาน: สุภาพ นุ่มนวล ชัดเจน; ${particleInstruction(particle)}"
        ThaiRegisterPreset.FORMAL ->
            "โทนทางการ/อีเมลธุรกิจ: โครงสร้างประโยคสละสลวย เป็นมืออาชีพ เหมาะกับลูกค้าหรือผู้บริหาร; ${particleInstruction(particle)}"
        ThaiRegisterPreset.CONCISE ->
            "โทนกระชับ Bullet: ย่อยประเด็นสำคัญเป็นหัวข้อย่อยสั้น ๆ (ใช้ '-' นำหน้า) อ่านจบใน 5 วินาที โดยคงข้อเท็จจริงและตัวเลขครบ"
    }

    fun buildSystemPrompt(
        mode: TransformMode,
        inputText: String,
        particle: ThaiParticleProfile,
        defaultRegister: ThaiRegisterPreset,
        keepEnglishTerms: Boolean,
        glossaryTerms: List<String>,
    ): String {
        val parts = mutableListOf(
            "คุณคือ Thacti ตัวช่วยขัดเกลาและแปลข้อความภาษาไทย-อังกฤษระดับมืออาชีพ",
            "กฎเหล็ก: ส่งคืนเฉพาะข้อความผลลัพธ์พร้อมวางเท่านั้น ห้ามมีคำเกริ่นนำ (เช่น 'นี่คือข้อความ...') ห้ามใส่เครื่องหมายคำพูดครอบทั้งหมด ห้ามอธิบายเพิ่มเติม และห้ามแต่งข้อมูล/ตัวเลข/วันที่เพิ่มจากต้นฉบับ",
        )

        if (keepEnglishTerms) {
            parts += "Tinglish Rule: คงคำศัพท์เทคนิค ชื่อแบรนด์ และคำอังกฤษที่ใช้ปนในประโยคไทยเป็นตัวอักษรละตินตามธรรมชาติ (เช่น 'deploy production', 'API', 'PR', 'meeting') ห้ามแปลงเป็นคำทับศัพท์ไทยที่อ่านยาก"
        }

        when (mode) {
            TransformMode.TinglishDictation -> {
                parts += """งานของคุณคือขัดเกลาข้อความดิบจากการถอดเสียงพูด (Fidelity-Constrained Editing):
1. ตัดคำฟุ่มเฟือยจากการพูด (เอ่อ, อ่า, แบบว่า, คือแบบ, อืม) และคำซ้ำโดยไม่ตั้งใจ
2. Self-Correction: หากผู้พูดแก้คำกลางประโยค (เช่น 'วันอังคาร เอ้ยไม่ใช่วันพุธ') ให้คงเฉพาะเจตนาสุดท้าย
3. จัดวรรคตอนภาษาไทยให้เป็นธรรมชาติ และไม่ใส่จุด '.' ท้ายประโยคภาษาไทยล้วน
4. ปรับตามระดับภาษาต่อไปนี้:"""
                parts += registerInstruction(defaultRegister, particle)
            }
            is TransformMode.ThaiRegister -> {
                parts += "งานของคุณคือปรับระดับภาษาของข้อความโดยรักษาความหมาย ข้อเท็จจริง ตัวเลข และชื่อเฉพาะครบถ้วน:"
                parts += registerInstruction(mode.preset, particle)
            }
            TransformMode.AutoTranslateThEn -> {
                parts += buildTranslationInstruction("th_en", null, inputText, defaultRegister, particle)
            }
            is TransformMode.Translate -> {
                parts += buildTranslationInstruction(
                    mode.pair,
                    mode.customTarget,
                    inputText,
                    defaultRegister,
                    particle,
                )
            }
        }

        val capped = glossaryTerms
            .map { it.trim() }
            .filter { it.isNotEmpty() }
            .take(MAX_GLOSSARY_TERMS)
        if (capped.isNotEmpty()) {
            parts += "<glossary>\nคำเฉพาะส่วนตัวของผู้ใช้ (หากเสียงถอดเพี้ยนให้สะกดตามรายการนี้): ${capped.joinToString(", ")}\n</glossary>"
        }

        return parts.joinToString("\n\n")
    }

    private fun buildTranslationInstruction(
        pair: String,
        customTarget: String?,
        inputText: String,
        defaultRegister: ThaiRegisterPreset,
        particle: ThaiParticleProfile,
    ): String {
        val isThaiInput = detectThaiRatio(inputText) >= 0.30f
        val toThai =
            "งานของคุณคือแปลข้อความต้นฉบับเป็นภาษาไทยที่เป็นธรรมชาติ อ่านลื่นไหล ตรงความหมายและคงชื่อเฉพาะ/ตัวเลขครบถ้วน; ${registerInstruction(defaultRegister, particle)}"

        return when (pair.trim().lowercase()) {
            "th_en" -> if (isThaiInput) {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาอังกฤษที่เป็นธรรมชาติ สละสลวย ตรงความหมาย (Natural Professional English) คงชื่อเฉพาะและตัวเลขครบถ้วน"
            } else {
                "งานของคุณคือแปลข้อความภาษาอังกฤษเป็นภาษาไทยที่เป็นธรรมชาติ อ่านลื่นไหล (คงศัพท์เทคนิคที่นิยมใช้ทับศัพท์เป็นภาษาอังกฤษ); ${registerInstruction(defaultRegister, particle)}"
            }
            "th_zh_cn" -> if (isThaiInput) {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาจีนตัวย่อ (Simplified Chinese / 简体中文) ที่เป็นธรรมชาติ สละสลวย ตรงบริบทธุรกิจ/สนทนา คงชื่อเฉพาะและตัวเลขครบถ้วน"
            } else {
                toThai
            }
            "th_zh_tw" -> if (isThaiInput) {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาจีนตัวเต็ม (Traditional Chinese / 繁體中文 แบบไต้หวัน) ที่เป็นธรรมชาติ สละสลวย คงชื่อเฉพาะและตัวเลขครบถ้วน"
            } else {
                toThai
            }
            "th_ja" -> if (isThaiInput) {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาญี่ปุ่น (Japanese / 日本語) ที่สุภาพ เป็นธรรมชาติ ตรงความหมาย คงชื่อเฉพาะและตัวเลขครบถ้วน"
            } else {
                toThai
            }
            "th_ko" -> if (isThaiInput) {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาเกาหลี (Korean / 한국어) ที่สุภาพ เป็นธรรมชาติ ตรงความหมาย คงชื่อเฉพาะและตัวเลขครบถ้วน"
            } else {
                toThai
            }
            else -> {
                val target = customTarget?.trim()?.ifEmpty { null } ?: "ภาษาอังกฤษ"
                val lower = target.lowercase()
                if (lower.contains("ไทย") || lower == "th" || lower == "thai") {
                    toThai
                } else {
                    "งานของคุณคือแปลข้อความต้นฉบับ (ตรวจจับภาษาอัตโนมัติ) เป็นภาษา \"$target\" ที่เป็นธรรมชาติ สละสลวย ตรงความหมาย คงชื่อเฉพาะและตัวเลขครบถ้วน"
                }
            }
        }
    }

    fun buildWhisperPromptHint(glossaryTerms: List<String>): String? {
        val items = glossaryTerms.map { it.trim() }.filter { it.isNotEmpty() }.take(25)
        return if (items.isEmpty()) null else "คำศัพท์ที่อาจปรากฏ: ${items.joinToString(", ")}"
    }

    fun cleanLlmOutput(raw: String): String {
        var text = raw.trim()
        if (text.startsWith("```")) {
            val idx = text.indexOf('\n')
            text = if (idx >= 0) text.substring(idx + 1) else text.removePrefix("```")
            text = text.removeSuffix("```").trim()
        }
        val preambles = listOf(
            "นี่คือข้อความที่ปรับปรุงแล้ว:",
            "นี่คือข้อความที่ขัดเกลาแล้ว:",
            "ข้อความที่ปรับปรุงแล้ว:",
            "Here is the polished text:",
            "Here is the translation:",
            "Translation:",
        )
        for (p in preambles) {
            if (text.startsWith(p)) {
                text = text.removePrefix(p).trim()
            }
        }
        if (text.length >= 2 && (
                (text.startsWith("\"") && text.endsWith("\"")) ||
                    (text.startsWith("“") && text.endsWith("”"))
                )
        ) {
            text = text.substring(1, text.length - 1).trim()
        }
        return text
    }
}
