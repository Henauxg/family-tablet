package app.familytablet

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Log
import java.io.IOException
import kotlin.concurrent.thread

/** Declines a call: the tablet, and the other phones, are told at once. */
class DeclineReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val id = intent.data?.schemeSpecificPart?.toIntOrNull() ?: return
        RingingCalls.stop(context, id)
        val server = SavedSettings(context).server ?: return
        val result = goAsync()
        thread {
            try {
                ServerClient(server).declineCall(id)
            } catch (error: IOException) {
                Log.w("FamilyTablet", "a call is not declined: it rings on the other phones", error)
            } finally {
                result.finish()
            }
        }
    }

    companion object {
        fun intent(context: Context, id: Int): Intent =
            Intent(context, DeclineReceiver::class.java).setData(Uri.fromParts("call", "$id", null))
    }
}
