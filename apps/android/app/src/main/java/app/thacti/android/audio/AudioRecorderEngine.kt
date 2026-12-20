package app.thacti.android.audio

import android.annotation.SuppressLint
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import java.util.concurrent.atomic.AtomicBoolean

class AudioRecorderEngine {
    private val recording = AtomicBoolean(false)
    private val samplesLock = Any()
    private val captured = ArrayList<Short>(WavEncoder.SAMPLE_RATE * 10)
    private var workerThread: Thread? = null
    private var startedAtMs: Long = 0L

    @SuppressLint("MissingPermission")
    fun start(onLevels: ((FloatArray) -> Unit)? = null): Result<Unit> {
        if (recording.get()) return Result.success(Unit)
        val minBuf = AudioRecord.getMinBufferSize(
            WavEncoder.SAMPLE_RATE,
            AudioFormat.CHANNEL_IN_MONO,
            AudioFormat.ENCODING_PCM_16BIT,
        )
        if (minBuf <= 0) {
            return Result.failure(IllegalStateException("AudioRecord buffer initialization failed"))
        }

        val recorder = AudioRecord(
            MediaRecorder.AudioSource.VOICE_RECOGNITION,
            WavEncoder.SAMPLE_RATE,
            AudioFormat.CHANNEL_IN_MONO,
            AudioFormat.ENCODING_PCM_16BIT,
            minBuf * 2,
        )
        if (recorder.state != AudioRecord.STATE_INITIALIZED) {
            recorder.release()
            return Result.failure(IllegalStateException("Microphone AudioRecord failed to initialize"))
        }

        synchronized(samplesLock) { captured.clear() }
        startedAtMs = System.currentTimeMillis()
        recording.set(true)
        recorder.startRecording()

        workerThread = Thread({
            val chunk = ShortArray(1024)
            try {
                while (recording.get()) {
                    val read = recorder.read(chunk, 0, chunk.size)
                    if (read > 0) {
                        synchronized(samplesLock) {
                            // Cap at 5 minutes of 16 kHz mono audio in RAM
                            if (captured.size < WavEncoder.SAMPLE_RATE * 300) {
                                for (i in 0 until read) captured.add(chunk[i])
                            }
                        }
                        onLevels?.invoke(WavEncoder.computeSixBandLevels(chunk, read))
                    }
                }
            } finally {
                runCatching { recorder.stop() }
                recorder.release()
            }
        }, "thacti-audio-record").apply { start() }

        return Result.success(Unit)
    }

    fun cancel() {
        recording.set(false)
        runCatching { workerThread?.join(500) }
        workerThread = null
        synchronized(samplesLock) { captured.clear() }
    }

    fun stopAndEncodeWav(): Result<ByteArray> {
        if (!recording.getAndSet(false)) {
            return Result.failure(IllegalStateException("Not recording"))
        }
        runCatching { workerThread?.join(800) }
        workerThread = null

        val elapsed = System.currentTimeMillis() - startedAtMs
        val pcm = synchronized(samplesLock) {
            val arr = ShortArray(captured.size) { captured[it] }
            captured.clear()
            arr
        }

        if (elapsed < 200L || pcm.isEmpty()) {
            return Result.failure(IllegalStateException("เสียงสั้นเกินไป (< 0.2 วินาที)"))
        }
        return runCatching { WavEncoder.encodePcm16ToWav(pcm) }
    }

    fun isRecording(): Boolean = recording.get()
}
