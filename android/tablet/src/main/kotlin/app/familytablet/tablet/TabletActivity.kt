package app.familytablet.tablet

import android.annotation.SuppressLint
import android.app.Activity
import android.app.KeyguardManager
import android.content.ActivityNotFoundException
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.LocaleList
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.os.UserManager
import android.provider.Settings
import android.util.Log
import android.view.ContextThemeWrapper
import android.view.KeyEvent
import android.view.LayoutInflater
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.webkit.WebView
import android.widget.FrameLayout
import android.window.OnBackInvokedDispatcher
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import app.familytablet.AddressForm

/** The only screen: the server's tablet page. The first time, it asks where the server is. */
class TabletActivity : Activity(), FamilyScreen.Choices {
    private val settings by lazy { SavedSettings(this) }
    private val lock by lazy { TabletLock(this) }
    private val corner by lazy { CornerTouches(CORNER_DP * resources.displayMetrics.density) }
    private lateinit var addressForm: AddressForm
    private lateinit var family: FamilyScreen
    private lateinit var languages: LocaleList
    private var shownLanguage = ScreenLanguage.ANDROID
    private var page: TabletPage? = null
    private var isFamilyOutside = false
    private var isGoingOut = false
    private var addressFormEnd = NEVER
    private val handler = Handler(Looper.getMainLooper())

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        languages = resources.configuration.locales
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        setShowWhenLocked(true)
        setTurnScreenOn(true)
        setContentView(R.layout.activity_tablet)
        followInsets()
        if (Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT) {}
        }
        registerReceiver(screenOff, IntentFilter(Intent.ACTION_SCREEN_OFF))
        registerReceiver(dataOpened, IntentFilter(Intent.ACTION_USER_UNLOCKED))
        createOwnScreens()
        if (!isDataOpen) return showOverPage(R.id.waiting)
        WebView.setWebContentsDebuggingEnabled(BuildConfig.DEBUG)
        showPage()
    }

    override fun onResume() {
        super.onResume()
        // Android's lock screen can pass over the page on the way out.
        if (isGoingOut) return
        isFamilyOutside = false
        keepLocked()
        leaveLockScreen()
    }

    override fun onPause() {
        if (!isGoingOut) handler.removeCallbacksAndMessages(null)
        super.onPause()
    }

    /** Just after a restart or an update, Android can still end a lock that it seemed to accept. */
    private fun keepLocked() {
        if (isDataOpen) lock.close() else lock.closeEarly()
        hideSystemBars()
        if (SystemClock.elapsedRealtime() > addressFormEnd) leaveAddressForm()
        followLanguage()
        handler.postDelayed(::keepLocked, LOCK_CHECK_MILLISECONDS)
    }

    /** Android's language only changes outside, in its settings. The page reads it once. */
    override fun onConfigurationChanged(configuration: Configuration) {
        super.onConfigurationChanged(configuration)
        // Android can also reorder this list by itself, and a new page would end a call.
        if (page?.isInCall == true) return
        if (resources.configuration.locales != languages) recreate()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) hideSystemBars()
    }

    override fun onDestroy() {
        unregisterReceiver(screenOff)
        unregisterReceiver(dataOpened)
        page?.close()
        super.onDestroy()
    }

    /** There is nothing to go back to. */
    @SuppressLint("GestureBackNavigation", "MissingSuperCall")
    @Deprecated("Android 13 and later use the callback in `onCreate`")
    override fun onBackPressed() = Unit

    /** The volume buttons do nothing here: one press too many would make a call silent. */
    override fun dispatchKeyEvent(event: KeyEvent) =
        event.keyCode in VOLUME_KEYS || super.dispatchKeyEvent(event)

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        family.stayOpen()
        if (addressFormEnd != NEVER) stayOnAddressForm()
        if (event.actionMasked == MotionEvent.ACTION_DOWN &&
            corner.isWayOut(event.x, event.y, event.eventTime)
        ) {
            family.open()
        }
        return super.dispatchTouchEvent(event)
    }

    private fun createOwnScreens() {
        val holder = findViewById<FrameLayout>(R.id.own_screens)
        holder.removeAllViews()
        shownLanguage = settings.language
        LayoutInflater.from(inLanguage(shownLanguage)).inflate(R.layout.own_screens, holder)
        family = FamilyScreen(this, this)
        addressForm = AddressForm(this, BuildConfig.DEBUG, ::leaveAddressForm) { server ->
            settings.server = server
            hideKeyboard()
            showPage()
        }
    }

    /**
     * The activity itself keeps Android's language, because the page reads it from there for the
     * choice "Automatic".
     */
    private fun inLanguage(language: ScreenLanguage): Context {
        val locale = language.locale ?: return this
        val change = Configuration().apply {
            setLocale(locale)
            // Zero leaves Android's text size as it is.
            fontScale = 0f
        }
        return ContextThemeWrapper(this, R.style.Theme_Tablet).apply { applyOverrideConfiguration(change) }
    }

    /** The page and a call go on. A screen that the family uses changes once it is closed. */
    private fun followLanguage() {
        val isInUse = family.isOpen || addressFormEnd != NEVER
        if (page == null || isInUse || shownLanguage == settings.language) return
        createOwnScreens()
        showPageOrWaiting()
    }

    private fun onLanguage(language: ScreenLanguage) {
        settings.language = language
        followLanguage()
    }

    private fun showPage() {
        page?.close()
        page = null
        addressFormEnd = NEVER
        val server = settings.server ?: return showOverPage(R.id.address_form)
        showOverPage(R.id.waiting)
        page = TabletPage(this, findViewById<FrameLayout>(R.id.page_holder), server, ::onLanguage) {
            if (addressFormEnd == NEVER) showPageOrWaiting()
        }.also(TabletPage::open)
        askPermissions()
    }

    private fun showPageOrWaiting() = showOverPage(if (page?.isShown == true) null else R.id.waiting)

    private fun stayOnAddressForm() {
        addressFormEnd = SystemClock.elapsedRealtime() + ADDRESS_FORM_MILLISECONDS
    }

    /** The page stayed behind: the family changed its mind, or left the form open. */
    private fun leaveAddressForm() {
        addressFormEnd = NEVER
        hideKeyboard()
        showPageOrWaiting()
    }

    /** The page is always there: a web view that is hidden draws nothing, and never starts. */
    private fun showOverPage(shown: Int?) {
        for (view in listOf(R.id.address_form, R.id.waiting)) {
            findViewById<View>(view).visibility = if (view == shown) View.VISIBLE else View.GONE
        }
    }

    /** Now, with the family there, and never during a call. */
    private fun askPermissions() {
        if (hasPermissions || settings.hasAskedPermissions) return
        settings.hasAskedPermissions = true
        requestPermissions(NEEDED_PERMISSIONS.toTypedArray(), 0)
    }

    /** Otherwise it waits behind the page, and comes in front after an update. */
    private fun leaveLockScreen() {
        val lockScreen = getSystemService(KeyguardManager::class.java)
        if (lockScreen.isKeyguardLocked && !lockScreen.isKeyguardSecure) {
            lockScreen.requestDismissKeyguard(this, null)
        }
    }

    private fun hideKeyboard() =
        WindowCompat.getInsetsController(window, window.decorView).hide(WindowInsetsCompat.Type.ime())

    private fun hideSystemBars() {
        // Before the lock, Android would explain over the page how to leave a full screen.
        if (lock.isOwner && !lock.isClosed) return
        val bars = WindowCompat.getInsetsController(window, window.decorView)
        // The other behaviors do not say when a swipe shows the bars, and a locked tablet then keeps them.
        bars.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_DEFAULT
        bars.hide(WindowInsetsCompat.Type.systemBars())
    }

    /** Keeps the content above the keyboard, and hides the bars again after a swipe. */
    private fun followInsets() {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(R.id.root)) { view, insets ->
            val bars = listOf(WindowInsetsCompat.Type.statusBars(), WindowInsetsCompat.Type.navigationBars())
            if (bars.any(insets::isVisible)) view.post(::hideSystemBars)
            val keyboard = insets.getInsets(WindowInsetsCompat.Type.ime() or WindowInsetsCompat.Type.displayCutout())
            view.setPadding(keyboard.left, keyboard.top, keyboard.right, keyboard.bottom)
            WindowInsetsCompat.CONSUMED
        }
    }

    /**
     * For some seconds after a start, Android keeps what the apps saved closed. An app that cannot
     * start then loses its place as the home app, until the next restart.
     */
    private val isDataOpen get() = getSystemService(UserManager::class.java).isUserUnlocked

    private val dataOpened = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = recreate()
    }

    /** The power button turned the screen off, and the tablet's user would not know why. */
    private val screenOff = object : BroadcastReceiver() {
        @Suppress("DEPRECATION") // Nothing else turns the screen on for a screen already in front.
        override fun onReceive(context: Context, intent: Intent) {
            if (isFamilyOutside) return
            val kind = PowerManager.SCREEN_BRIGHT_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP
            getSystemService(PowerManager::class.java).newWakeLock(kind, "familytablet:screen")
                .acquire(WAKE_MILLISECONDS)
        }
    }

    override val isOwner get() = lock.isOwner

    override val hasPermissions
        get() = NEEDED_PERMISSIONS.all { checkSelfPermission(it) == PackageManager.PERMISSION_GRANTED }

    override fun openAndroidSettings() = goOut(Intent(Settings.ACTION_SETTINGS))

    override fun openPermissions() =
        goOut(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))

    override fun openHomeChoice() = goOut(Intent(Settings.ACTION_HOME_SETTINGS))

    override fun changeAddress() {
        if (!isDataOpen) return
        settings.server?.let(addressForm::fill)
        stayOnAddressForm()
        showOverPage(R.id.address_form)
    }

    override fun removeLock() = lock.remove()

    private fun goOut(settings: Intent) {
        isFamilyOutside = true
        isGoingOut = true
        handler.removeCallbacksAndMessages(null)
        lock.open()
        handler.postDelayed({ openOutside(settings) }, WAY_OUT_MILLISECONDS)
        passLockScreen(settings, LOCK_SCREEN_CHECKS)
    }

    /**
     * After a restart, the lock hides Android's lock screen. Android puts it back once the lock is
     * open, and the settings would open behind it.
     */
    private fun passLockScreen(settings: Intent, checksLeft: Int) {
        val lockScreen = getSystemService(KeyguardManager::class.java)
        if (lockScreen.isKeyguardLocked && !lockScreen.isKeyguardSecure) {
            lockScreen.requestDismissKeyguard(this, object : KeyguardManager.KeyguardDismissCallback() {
                override fun onDismissSucceeded() = openOutside(settings)
                override fun onDismissCancelled() = openOutside(settings)
                override fun onDismissError() = openOutside(settings)
            })
        } else if (checksLeft > 0) {
            handler.postDelayed({ passLockScreen(settings, checksLeft - 1) }, LOCK_SCREEN_CHECK_MILLISECONDS)
        } else {
            openOutside(settings)
        }
    }

    private fun openOutside(settings: Intent) {
        if (!isGoingOut) return
        isGoingOut = false
        handler.removeCallbacksAndMessages(null)
        try {
            startActivity(settings.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        } catch (error: ActivityNotFoundException) {
            Log.w("FamilyTablet", "this tablet has no such setting", error)
            isFamilyOutside = false
            keepLocked()
        }
    }

    private companion object {
        const val CORNER_DP = 96
        const val WAKE_MILLISECONDS = 3_000L
        const val LOCK_CHECK_MILLISECONDS = 3_000L
        const val LOCK_SCREEN_CHECKS = 8
        const val LOCK_SCREEN_CHECK_MILLISECONDS = 100L
        const val WAY_OUT_MILLISECONDS = 5_000L
        /** Longer than the family's screen: touches on the keyboard do not count. */
        const val ADDRESS_FORM_MILLISECONDS = 5 * 60_000L
        const val NEVER = Long.MAX_VALUE
        val VOLUME_KEYS = setOf(KeyEvent.KEYCODE_VOLUME_UP, KeyEvent.KEYCODE_VOLUME_DOWN, KeyEvent.KEYCODE_VOLUME_MUTE)
    }
}
