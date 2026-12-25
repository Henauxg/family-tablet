package app.familytablet

import android.util.Log
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import java.io.IOException

/** Receives what the family's server tells the phones. */
class CallMessagingService : FirebaseMessagingService() {
    override fun onMessageReceived(message: RemoteMessage) {
        if (message.data["kind"] == "test") return RingingNotification(this).showTest()
        val call = IncomingCall(
            id = message.data["call"]?.toIntOrNull() ?: return,
            tablet = message.data["tablet"]?.toIntOrNull() ?: return,
        )
        when (message.data["kind"]) {
            "ring" -> RingingCalls.start(this, call)
            "stop" -> RingingCalls.stop(this, call.id)
        }
    }

    /** Firebase calls this phone another way from now on. */
    override fun onRegistered(installationId: String) {
        val server = SavedSettings(this).server ?: return
        try {
            ServerClient(server).registerPhone(installationId)
        } catch (error: IOException) {
            // The app registers again each time it opens.
            Log.w("FamilyTablet", "the phone's new ID is not registered", error)
        }
    }
}
