package app.familytablet

import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat

/** Keeps the microphone on during a call when the app is not in front. */
class OngoingCallService : Service() {
    override fun onCreate() {
        super.onCreate()
        isRunning = true
    }

    override fun onDestroy() {
        isRunning = false
        super.onDestroy()
    }

    override fun onBind(intent: Intent?) = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val screen = intent?.component?.let { Intent(intent).setClassName(this, intent.action.orEmpty()) }
        if (screen == null) {
            stopSelf()
            return START_NOT_STICKY
        }
        val back = PendingIntent.getActivity(this, 0, screen.setAction(null), PendingIntent.FLAG_IMMUTABLE)
        val notification = NotificationCompat.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.ic_call)
            .setContentTitle(getString(R.string.ongoing_call))
            .setContentIntent(back)
            .setOngoing(true)
            .build()
        ServiceCompat.startForeground(
            this, NOTIFICATION, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE,
        )
        return START_NOT_STICKY
    }

    companion object {
        private const val CHANNEL = "ongoing"
        private const val NOTIFICATION = 1

        @Volatile
        var isRunning = false
            private set

        /** The app must be in front, and allowed to use the microphone. */
        fun start(screen: Activity) {
            val intent = Intent(screen, OngoingCallService::class.java)
            screen.startService(intent.setAction(screen.javaClass.name))
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, OngoingCallService::class.java))
        }

        fun createChannel(context: Context) {
            val name = context.getString(R.string.ongoing_channel)
            val channel = NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_LOW)
            context.getSystemService(NotificationManager::class.java)
                .createNotificationChannel(channel)
        }
    }
}
