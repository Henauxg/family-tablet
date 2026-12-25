package app.familytablet

import android.Manifest
import android.content.Context
import android.content.Intent
import android.media.AudioManager
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.View
import android.view.WindowManager
import android.widget.TextView

/** A call from a tablet: it rings, then it is answered or declined. */
class CallActivity : PageActivity() {
    enum class Action { RING, ANSWER, TEST }

    private var call: IncomingCall? = null
    private var isRinging = false
    private val handler = Handler(Looper.getMainLooper())
    private val giveUp = Runnable { if (isRinging) finishAndRemoveTask() }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        setContentView(R.layout.activity_call)
        avoidSystemBars()
        shown = this
        findViewById<View>(R.id.answer).setOnClickListener { answer() }
        findViewById<View>(R.id.decline).setOnClickListener { declineOrClose() }
        follow(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        follow(intent)
    }

    override fun onDestroy() {
        handler.removeCallbacks(giveUp)
        if (shown === this) shown = null
        super.onDestroy()
    }

    private fun follow(intent: Intent) {
        if (intent.action == Action.TEST.name) {
            if (call == null) showTest()
            return
        }
        val wanted = intent.call()
        if (wanted == null) {
            // The notification of the ongoing call leads here.
            if (call == null) finishAndRemoveTask()
            return
        }
        val isTalking = call != null && !isRinging
        when (intent.action) {
            Action.ANSWER.name -> {
                call = wanted
                answer()
            }
            else -> if (!isTalking) ring(wanted)
        }
    }

    /** Without a call, there is nothing to answer: the person stops the ringing. */
    private fun showTest() {
        isRinging = true
        findViewById<TextView>(R.id.caller).setText(R.string.test_ring_title)
        findViewById<TextView>(R.id.status).setText(R.string.test_ring_works)
        findViewById<View>(R.id.answer).visibility = View.GONE
        findViewById<TextView>(R.id.decline).setText(R.string.test_ring_stop)
        handler.postDelayed(giveUp, RingingCalls.RINGING_MILLISECONDS)
    }

    private fun ring(ringing: IncomingCall) {
        RingingNotification(this).cancelTest()
        call = ringing
        isRinging = true
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        showNative(R.string.calls_you, answers = true)
        handler.removeCallbacks(giveUp)
        handler.postDelayed(giveUp, RingingCalls.RINGING_MILLISECONDS)
    }

    private fun answer() {
        val answered = call ?: return
        isRinging = false
        RingingNotification(this).cancel(answered.id)
        showNative(R.string.connecting, answers = false)
        if (isAllowed(Manifest.permission.RECORD_AUDIO)) {
            openCall()
        } else {
            requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), MICROPHONE)
        }
    }

    override fun onRequestPermissionsResult(code: Int, permissions: Array<String>, results: IntArray) {
        super.onRequestPermissionsResult(code, permissions, results)
        // Without the microphone, the page says what to do.
        if (code == MICROPHONE) openCall()
    }

    private fun openCall() {
        val (server, answered) = (SavedSettings(this).server ?: return) to (call ?: return)
        volumeControlStream = AudioManager.STREAM_VOICE_CALL
        openPage(server, "/?appel=${answered.id}")
        findViewById<View>(R.id.ringing).visibility = View.GONE
    }

    private fun declineOrClose() {
        val ringing = call
        if (ringing == null) RingingNotification(this).cancelTest()
        if (isRinging && ringing != null) sendBroadcast(DeclineReceiver.intent(this, ringing.id))
        finishAndRemoveTask()
    }

    private fun showNative(status: Int, answers: Boolean) {
        val tablet = call?.tablet ?: return
        findViewById<TextView>(R.id.caller).text = SavedSettings(this).tabletTitle(tablet)
        findViewById<TextView>(R.id.status).setText(status)
        findViewById<View>(R.id.answer).visibility = if (answers) View.VISIBLE else View.GONE
        findViewById<TextView>(R.id.decline).setText(if (answers) R.string.decline else R.string.close)
        findViewById<View>(R.id.ringing).visibility = View.VISIBLE
    }

    override fun onPageFailed() = showNative(R.string.server_silent, answers = false)

    override fun onPageMessage(message: String) {
        if (message == "call-ended") finishAndRemoveTask()
    }

    companion object {
        private const val TABLET = "tablet"
        private const val MICROPHONE = 1

        /** On the main thread only. */
        private var shown: CallActivity? = null

        fun intent(context: Context, call: IncomingCall, action: Action): Intent =
            Intent(context, CallActivity::class.java)
                .setAction(action.name)
                .setData(Uri.fromParts("call", "${call.id}", null))
                .putExtra(TABLET, call.tablet)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

        private fun Intent.call(): IncomingCall? {
            val id = data?.schemeSpecificPart?.toIntOrNull() ?: return null
            return IncomingCall(id, getIntExtra(TABLET, 0))
        }

        fun testIntent(context: Context): Intent = Intent(context, CallActivity::class.java)
            .setAction(Action.TEST.name)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

        /** Someone answered elsewhere, or the call is over. */
        fun stopRinging(id: Int) {
            Handler(Looper.getMainLooper()).post {
                shown?.takeIf { it.isRinging && it.call?.id == id }?.finishAndRemoveTask()
            }
        }
    }
}
