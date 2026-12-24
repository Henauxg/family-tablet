package app.familytablet.tablet

import android.content.Context
import android.media.AudioManager

/** The sound of the page's calls. */
class CallSound(context: Context) {
    private val audio = context.getSystemService(AudioManager::class.java)

    /** Someone may have turned the sound down with the buttons since the last call. */
    fun turnUp() {
        for (stream in STREAMS) audio.setStreamVolume(stream, audio.getStreamMaxVolume(stream), 0)
    }

    fun isMicrophoneOn() = audio.activeRecordingConfigurations.isNotEmpty()

    private companion object {
        /** A web view plays calls as music. The sound of calls is for one that does as phones do. */
        val STREAMS = listOf(AudioManager.STREAM_MUSIC, AudioManager.STREAM_VOICE_CALL)
    }
}
