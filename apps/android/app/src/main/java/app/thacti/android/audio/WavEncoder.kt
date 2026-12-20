package app.thacti.android.audio

import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.min
import kotlin.math.sqrt

object WavEncoder {
    const val SAMPLE_RATE = 16_000
    const val CHANNELS = 1
    const val BITS_PER_SAMPLE = 16

    /**
     * Encode 16 kHz mono 16-bit PCM samples directly into an in-memory WAV byte array.
     * Zero audio files are ever written to Android storage.
     */
    fun encodePcm16ToWav(pcmSamples: ShortArray): ByteArray {
        require(pcmSamples.isNotEmpty()) { "Audio buffer is empty" }
        val dataBytes = pcmSamples.size * 2
        val byteRate = SAMPLE_RATE * CHANNELS * (BITS_PER_SAMPLE / 8)
        val blockAlign = (CHANNELS * (BITS_PER_SAMPLE / 8)).toShort()

        val header = ByteBuffer.allocate(44).order(ByteOrder.LITTLE_ENDIAN).apply {
            put("RIFF".toByteArray(Charsets.US_ASCII))
            putInt(36 + dataBytes)
            put("WAVE".toByteArray(Charsets.US_ASCII))
            put("fmt ".toByteArray(Charsets.US_ASCII))
            putInt(16) // PCM chunk size
            putShort(1) // PCM format
            putShort(CHANNELS.toShort())
            putInt(SAMPLE_RATE)
            putInt(byteRate)
            putShort(blockAlign)
            putShort(BITS_PER_SAMPLE.toShort())
            put("data".toByteArray(Charsets.US_ASCII))
            putInt(dataBytes)
        }

        val out = ByteArrayOutputStream(44 + dataBytes)
        out.write(header.array())
        val pcmBuf = ByteBuffer.allocate(dataBytes).order(ByteOrder.LITTLE_ENDIAN)
        for (sample in pcmSamples) {
            pcmBuf.putShort(sample)
        }
        out.write(pcmBuf.array())
        return out.toByteArray()
    }

    /**
     * Compute 6 normalized amplitude bands [0f..1f] for the bubble pulse animation.
     */
    fun computeSixBandLevels(samples: ShortArray, count: Int = samples.size): FloatArray {
        val len = min(count, samples.size)
        if (len <= 0) return FloatArray(6) { 0f }
        val chunkSize = (len / 6).coerceAtLeast(1)
        val bands = FloatArray(6)
        for (b in 0 until 6) {
            val start = b * chunkSize
            if (start >= len) break
            val end = min((b + 1) * chunkSize, len)
            var sumSq = 0.0
            for (i in start until end) {
                val norm = samples[i].toDouble() / Short.MAX_VALUE.toDouble()
                sumSq += norm * norm
            }
            val rms = sqrt(sumSq / (end - start)).toFloat()
            bands[b] = (rms * 4.5f).coerceIn(0f, 1f)
        }
        return bands
    }
}
