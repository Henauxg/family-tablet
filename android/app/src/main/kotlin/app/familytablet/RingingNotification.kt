package app.familytablet

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.media.AudioAttributes
import android.media.RingtoneManager
import androidx.core.app.NotificationCompat
import androidx.core.app.Person

/** Makes the phone ring. On a locked phone, Android shows the call's screen instead. */
class RingingNotification(private val context: Context) {
    private val manager = context.getSystemService(NotificationManager::class.java)

    fun show(call: IncomingCall) {
        val title = SavedSettings(context).tabletTitle(call.tablet)
        val caller = Person.Builder().setName(title).setImportant(true).build()
        val screen = activity(call, CallActivity.Action.RING)
        val decline = PendingIntent.getBroadcast(
            context, 0, DeclineReceiver.intent(context, call.id), FLAGS,
        )
        val answer = activity(call, CallActivity.Action.ANSWER)
        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_call)
            .setContentTitle(title)
            .setContentText(context.getString(R.string.calls_you))
            .setCategory(NotificationCompat.CATEGORY_CALL)
            .setPriority(NotificationCompat.PRIORITY_MAX)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setStyle(NotificationCompat.CallStyle.forIncomingCall(caller, decline, answer))
            .setContentIntent(screen)
            .setFullScreenIntent(screen, true)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setTimeoutAfter(RingingCalls.RINGING_MILLISECONDS)
            .build()
        // The ringtone starts again until the notification goes.
        notification.flags = notification.flags or Notification.FLAG_INSISTENT
        manager.notify(TAG, call.id, notification)
    }

    fun cancel(id: Int) = manager.cancel(TAG, id)

    fun cancelAll() = manager.activeNotifications.filter { it.tag == TAG }.forEach { cancel(it.id) }

    private fun activity(call: IncomingCall, action: CallActivity.Action) =
        PendingIntent.getActivity(context, 0, CallActivity.intent(context, call, action), FLAGS)

    companion object {
        private const val CHANNEL = "ringing"
        private const val TAG = "call"
        private const val FLAGS = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT

        fun createChannel(context: Context) {
            val channel = NotificationChannel(
                CHANNEL,
                context.getString(R.string.ringing_channel),
                NotificationManager.IMPORTANCE_HIGH,
            )
            val sound = AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build()
            channel.setSound(RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE), sound)
            channel.enableVibration(true)
            channel.vibrationPattern = longArrayOf(0, 1_000, 1_000)
            context.getSystemService(NotificationManager::class.java)
                .createNotificationChannel(channel)
        }
    }
}
