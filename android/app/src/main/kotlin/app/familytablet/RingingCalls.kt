package app.familytablet

import android.content.Context
import android.os.SystemClock

/** The calls that ring on this phone. */
object RingingCalls {
    /** As long as the server lets a call ring. */
    const val RINGING_MILLISECONDS = 45_000L

    private var stopped: Pair<Int, Long>? = null

    @Synchronized
    fun start(context: Context, call: IncomingCall) {
        // Firebase may deliver the end of a call before its start.
        val isOver = stopped?.let { (id, time) ->
            id == call.id && SystemClock.elapsedRealtime() - time < RINGING_MILLISECONDS
        }
        if (isOver != true && !MainActivity.isRingingByItself(context)) {
            RingingNotification(context).show(call)
        }
    }

    @Synchronized
    fun stop(context: Context, id: Int) {
        stopped = id to SystemClock.elapsedRealtime()
        RingingNotification(context).cancel(id)
        CallActivity.stopRinging(id)
    }
}
