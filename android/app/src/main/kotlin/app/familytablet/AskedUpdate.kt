package app.familytablet

import android.app.Activity
import android.app.AlertDialog
import android.util.Log
import kotlin.concurrent.thread

/** An update that the person asks for, and waits for in front of the [screen]. */
class AskedUpdate(private val screen: Activity) {
    private var isRunning = false
    private var message: AlertDialog? = null

    /** The person went to Android's settings to allow the installation. */
    private var isWaitingForSettings = false

    /** The screen is in front again, maybe after Android asked whether to install. */
    fun resume() {
        if (!isRunning) close()
        if (isWaitingForSettings && PhoneSetting.UPDATES.isAllowed(screen)) start()
        isWaitingForSettings = false
    }

    fun start() {
        if (isRunning) return
        // Android ends the app to replace it, and the call with it.
        if (OngoingCallService.isRunning) return say(R.string.update_after_call)
        if (!PhoneSetting.UPDATES.isAllowed(screen)) {
            isWaitingForSettings = PhoneSetting.UPDATES.ask(screen)
            return
        }
        isRunning = true
        say(R.string.update_search)
        thread {
            val update = AppUpdate(screen.applicationContext)
            val result = runCatching {
                update.install(isAsked = true) { screen.runOnUiThread { say(R.string.update_download) } }
            }
            result.onFailure { Log.w("FamilyTablet", "the app is not updated", it) }
            screen.runOnUiThread {
                isRunning = false
                result.onSuccess { if (!it) say(R.string.no_update) }
                result.onFailure { say(R.string.server_silent) }
            }
        }
    }

    private fun say(text: Int) {
        if (screen.isDestroyed) return
        val open = message?.takeIf { it.isShowing }
        if (open != null) return open.setMessage(screen.getString(text))
        message = AlertDialog.Builder(screen).setMessage(text).setPositiveButton(R.string.close, null).show()
    }

    fun close() {
        message?.dismiss()
    }
}
