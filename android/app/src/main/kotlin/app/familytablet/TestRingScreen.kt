package app.familytablet

import android.app.Activity
import android.util.Log
import android.view.View
import android.widget.Button
import android.widget.TextView
import kotlin.concurrent.thread

/** Rings once without a call, in `test_ring.xml`, so that the person knows that it works. */
class TestRingScreen(private val screen: Activity, private val onDone: () -> Unit) {
    private val text = screen.findViewById<TextView>(R.id.test_ring_text)
    private val rang = screen.findViewById<Button>(R.id.test_ring_rang)
    private val silent = screen.findViewById<Button>(R.id.test_ring_silent)

    /** Explains the trial, which starts when the person is ready to lock the phone. */
    fun show(server: ServerAddress) {
        text.setText(R.string.test_ring_before)
        rang.setText(R.string.test_ring_ready)
        silent.visibility = View.GONE
        rang.setOnClickListener { start(server) }
    }

    private fun start(server: ServerAddress) {
        text.setText(R.string.test_ring_text)
        rang.setText(R.string.test_ring_rang)
        silent.visibility = View.VISIBLE
        silent.setText(R.string.test_ring_silent)
        rang.setOnClickListener { finish() }
        silent.setOnClickListener { explain(server) }
        thread {
            val result = runCatching { ServerClient(server).askForTestRing() }
            result.onFailure { Log.w("FamilyTablet", "no test ring", it) }
            screen.runOnUiThread {
                if (result.isFailure && !screen.isDestroyed) text.setText(R.string.test_ring_failed)
            }
        }
    }

    private fun explain(server: ServerAddress) {
        text.setText(R.string.test_ring_help)
        rang.setText(R.string.test_ring_again)
        silent.setText(R.string.test_ring_go_on)
        rang.setOnClickListener { start(server) }
        silent.setOnClickListener { finish() }
    }

    private fun finish() {
        RingingNotification(screen).cancelTest()
        onDone()
    }
}
