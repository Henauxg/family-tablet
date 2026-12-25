package app.familytablet

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.NotificationManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import android.util.Log

/** What Android must allow for the phone to ring in every case, in the order the app asks. */
enum class PhoneSetting(val key: String, val title: Int, val reason: Int, val allow: Int) {
    NOTIFICATIONS("notifications", R.string.notifications_title, R.string.notifications_reason, R.string.notifications_allow),
    MICROPHONE("microphone", R.string.microphone_title, R.string.microphone_reason, R.string.microphone_allow),
    BATTERY("battery", R.string.battery_title, R.string.battery_reason, R.string.battery_allow),
    FULL_SCREEN("full-screen", R.string.full_screen_title, R.string.full_screen_reason, R.string.full_screen_allow),
    UPDATES("updates", R.string.updates_title, R.string.updates_reason, R.string.updates_allow);

    /** Before Android 14, every app may show a call on the locked screen. */
    val exists get() = this != FULL_SCREEN || Build.VERSION.SDK_INT >= 34

    fun isAllowed(context: Context): Boolean {
        val notifications = context.getSystemService(NotificationManager::class.java)
        return when (this) {
            NOTIFICATIONS -> notifications.areNotificationsEnabled()
            MICROPHONE -> context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) ==
                PackageManager.PERMISSION_GRANTED
            BATTERY -> context.getSystemService(PowerManager::class.java)
                .isIgnoringBatteryOptimizations(context.packageName)
            FULL_SCREEN -> Build.VERSION.SDK_INT < 34 || notifications.canUseFullScreenIntent()
            UPDATES -> context.packageManager.canRequestPackageInstalls()
        }
    }

    /**
     * Opens Android's question. The answer is there once the screen is in front again. It returns
     * `false` when this phone has no such question.
     */
    // The app is given to the family as a file: the rule of the Play Store does not apply.
    @SuppressLint("BatteryLife")
    fun ask(screen: Activity): Boolean = when (this) {
        NOTIFICATIONS -> if (Build.VERSION.SDK_INT >= 33) {
            askForPermission(screen, Manifest.permission.POST_NOTIFICATIONS)
        } else {
            val settings = Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
            open(screen, settings.putExtra(Settings.EXTRA_APP_PACKAGE, screen.packageName))
        }
        MICROPHONE -> askForPermission(screen, Manifest.permission.RECORD_AUDIO)
        BATTERY -> openForApp(screen, Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS)
        FULL_SCREEN -> openForApp(screen, "android.settings.MANAGE_APP_USE_FULL_SCREEN_INTENT")
        UPDATES -> openForApp(screen, Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES)
    }

    private fun askForPermission(screen: Activity, permission: String): Boolean {
        screen.requestPermissions(arrayOf(permission), 0)
        return true
    }

    private fun openForApp(screen: Activity, action: String) =
        open(screen, Intent(action, Uri.fromParts("package", screen.packageName, null)))

    private fun open(screen: Activity, settings: Intent): Boolean = try {
        screen.startActivity(settings)
        true
    } catch (error: ActivityNotFoundException) {
        Log.w("FamilyTablet", "this phone has no such setting", error)
        false
    }
}
