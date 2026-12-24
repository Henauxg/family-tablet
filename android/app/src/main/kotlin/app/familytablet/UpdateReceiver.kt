package app.familytablet

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.content.IntentCompat

/** Learns what became of an update. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        when (status) {
            PackageInstaller.STATUS_SUCCESS -> Unit
            PackageInstaller.STATUS_PENDING_USER_ACTION -> askUser(context, intent)
            else -> {
                val reason = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)
                Log.w("FamilyTablet", "Android refused the update: $reason")
                SavedSettings(context).refusedUpdate = intent.action
            }
        }
    }

    private fun askUser(context: Context, intent: Intent) {
        val question = IntentCompat.getParcelableExtra(intent, Intent.EXTRA_INTENT, Intent::class.java)
            ?: return
        val open = PendingIntent.getActivity(
            context, 0, question, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val manager = context.getSystemService(NotificationManager::class.java)
        val name = context.getString(R.string.update_channel)
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_DEFAULT),
        )
        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(app.familytablet.shared.R.drawable.ic_launcher_foreground)
            .setContentTitle(context.getString(R.string.update_title))
            .setContentText(context.getString(R.string.update_text))
            .setContentIntent(open)
            .setAutoCancel(true)
            .build()
        manager.notify("update", 0, notification)
    }

    private companion object {
        const val CHANNEL = "update"
    }
}
