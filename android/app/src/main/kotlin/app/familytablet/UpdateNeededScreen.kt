package app.familytablet

import android.app.Activity
import android.util.Log
import android.widget.Button
import android.widget.Toast
import kotlin.concurrent.thread

/** The server refuses this version of the app: the person can install the new one. */
class UpdateNeededScreen(private val screen: Activity) {
    private val button = screen.findViewById<Button>(R.id.update)

    /** The person went to Android's settings to allow the installation. */
    private var isWaitingForSettings = false

    init {
        button.setOnClickListener { update() }
    }

    /** The screen is in front again. */
    fun resume() {
        if (isWaitingForSettings && PhoneSetting.UPDATES.isAllowed(screen)) update()
        isWaitingForSettings = false
    }

    private fun update() {
        if (!PhoneSetting.UPDATES.isAllowed(screen)) {
            isWaitingForSettings = PhoneSetting.UPDATES.ask(screen)
            return
        }
        button.isEnabled = false
        button.setText(R.string.updating)
        thread {
            val result = runCatching { AppUpdate(screen.applicationContext).install(isAsked = true) }
            result.onFailure { Log.w("FamilyTablet", "the app is not updated", it) }
            screen.runOnUiThread {
                button.isEnabled = true
                button.setText(R.string.update)
                val problem = result.fold({ if (it) null else R.string.no_update }, { R.string.server_silent })
                if (problem != null && !screen.isDestroyed) {
                    Toast.makeText(screen, problem, Toast.LENGTH_LONG).show()
                }
            }
        }
    }
}
