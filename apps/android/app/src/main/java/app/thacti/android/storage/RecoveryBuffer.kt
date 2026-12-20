package app.thacti.android.storage

import java.util.ArrayDeque

data class RecoveryEntry(
    val id: String,
    val rawTranscript: String,
    val finalText: String,
    val sourcePackage: String,
    val createdAtMs: Long,
)

/**
 * Thread-safe 15-minute in-memory missed-field & failure recovery ring buffer.
 */
class RecoveryBuffer(
    private val ttlMs: Long = 15L * 60L * 1000L,
    private val maxItems: Int = 30,
    private val clockMs: () -> Long = { System.currentTimeMillis() },
) {
    private val queue = ArrayDeque<RecoveryEntry>()

    @Synchronized
    fun push(id: String, rawTranscript: String, finalText: String, sourcePackage: String) {
        val now = clockMs()
        evictExpiredLocked(now)
        queue.addFirst(
            RecoveryEntry(
                id = id,
                rawTranscript = rawTranscript,
                finalText = finalText,
                sourcePackage = sourcePackage,
                createdAtMs = now,
            ),
        )
        while (queue.size > maxItems) {
            queue.removeLast()
        }
    }

    @Synchronized
    fun list(): List<RecoveryEntry> {
        evictExpiredLocked(clockMs())
        return queue.toList()
    }

    @Synchronized
    fun latest(): RecoveryEntry? {
        evictExpiredLocked(clockMs())
        return queue.peekFirst()
    }

    private fun evictExpiredLocked(nowMs: Long) {
        while (queue.isNotEmpty() && nowMs - queue.peekLast().createdAtMs > ttlMs) {
            queue.removeLast()
        }
    }
}
