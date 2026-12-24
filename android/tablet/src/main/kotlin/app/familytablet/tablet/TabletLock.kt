package app.familytablet.tablet

import android.app.Activity
import android.app.ActivityManager
import android.app.admin.DevicePolicyManager
import android.content.ComponentName
import android.content.Intent
import android.content.IntentFilter
import android.os.UserManager
import android.util.Log

/**
 * Keeps the tablet on the app's screen. Only the owner of the tablet can do so: without
 * `dpm set-device-owner`, everything here does nothing.
 */
class TabletLock(private val screen: Activity) {
    private val policy = screen.getSystemService(DevicePolicyManager::class.java)
    private val admin = ComponentName(screen, AdminReceiver::class.java)

    val isOwner get() = policy.isDeviceOwnerApp(screen.packageName)

    val isClosed: Boolean
        get() {
            val activities = screen.getSystemService(ActivityManager::class.java)
            return activities.lockTaskModeState != ActivityManager.LOCK_TASK_MODE_NONE
        }

    private var hasRules = false

    /** The app must be in front. */
    fun close() {
        if (!isOwner) return
        if (!hasRules) setRules()
        hasRules = true
        start()
    }

    /** Before Android opens the app's data. It keeps the rules of the last time itself. */
    fun closeEarly() {
        if (isOwner && policy.isLockTaskPermitted(screen.packageName)) start()
    }

    private fun start() {
        if (isClosed) return
        Log.i("FamilyTablet", "the tablet is locked")
        screen.startLockTask()
    }

    private fun setRules() {
        policy.setLockTaskPackages(admin, arrayOf(screen.packageName))
        // No status bar, no other app, and no menu on the power button.
        policy.setLockTaskFeatures(admin, DevicePolicyManager.LOCK_TASK_FEATURE_NONE)
        policy.setKeyguardDisabled(admin, true)
        for (restriction in RESTRICTIONS) policy.addUserRestriction(admin, restriction)
        val home = IntentFilter(Intent.ACTION_MAIN).apply {
            addCategory(Intent.CATEGORY_HOME)
            addCategory(Intent.CATEGORY_DEFAULT)
        }
        policy.addPersistentPreferredActivity(admin, home, screen.componentName)
        for (permission in NEEDED_PERMISSIONS) {
            policy.setPermissionGrantState(
                admin, screen.packageName, permission, DevicePolicyManager.PERMISSION_GRANT_STATE_GRANTED,
            )
        }
    }

    /** Lets the family use the rest of the tablet, until the app is in front again. */
    fun open() {
        if (isClosed) screen.stopLockTask()
    }

    /** The tablet is then an ordinary one. */
    @Suppress("DEPRECATION") // The other way is to erase the tablet.
    fun remove() {
        open()
        policy.clearPackagePersistentPreferredActivities(admin, screen.packageName)
        for (restriction in RESTRICTIONS) policy.clearUserRestriction(admin, restriction)
        policy.setKeyguardDisabled(admin, false)
        policy.setLockTaskPackages(admin, emptyArray())
        policy.clearDeviceOwnerApp(screen.packageName)
    }

    private companion object {
        val RESTRICTIONS = listOf(
            UserManager.DISALLOW_SYSTEM_ERROR_DIALOGS,
            // Android's safe mode starts without this app.
            UserManager.DISALLOW_SAFE_BOOT,
        )
    }
}
