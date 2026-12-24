package app.familytablet

import android.Manifest
import android.annotation.SuppressLint
import android.app.AlertDialog
import android.app.KeyguardManager
import android.app.NotificationManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.util.Log
import android.view.View
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.widget.TextView
import android.widget.Toast
import kotlin.concurrent.thread

/** The family's back-end. The first time, it asks where the server is. */
class MainActivity : PageActivity() {
    private val settings by lazy { SavedSettings(this) }
    private var chosenFiles: ValueCallback<Array<Uri>>? = null
    private var isRegistered = false
    private var askedPermissions = false
    private lateinit var addressForm: AddressForm
    private var linkQuestion: AlertDialog? = null

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        setContentView(R.layout.activity_main)
        avoidSystemBars()
        addressForm = AddressForm(this, BuildConfig.DEBUG) { server ->
            settings.server = server
            showPage()
        }
        findViewById<View>(R.id.retry).setOnClickListener { showPage() }
        findViewById<View>(R.id.change_address).setOnClickListener { showOnly(R.id.address_form) }
        showPage()
        if (state == null) followLink(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        followLink(intent)
    }

    override fun onStart() {
        super.onStart()
        isStarted = true
    }

    override fun onResume() {
        super.onResume()
        if (isRegistered) askForNextSetting()
    }

    override fun onStop() {
        isStarted = false
        super.onStop()
    }

    override fun onDestroy() {
        linkQuestion?.dismiss()
        isSignedIn = false
        super.onDestroy()
    }

    private fun showPage() {
        isSignedIn = false
        val server = settings.server ?: return showOnly(R.id.address_form)
        if (!isWebViewRecent) {
            findViewById<TextView>(R.id.failure_text).setText(R.string.web_view_too_old)
            return showOnly(R.id.failure)
        }
        showOnly(R.id.page_holder)
        openPage(server, "/")
    }

    /**
     * The back-end's settings open the app with `familytablet:https://famille.example`. Any page can
     * hold such a link, so the person says whether this is their family's server.
     */
    private fun followLink(intent: Intent) {
        if (intent.action != Intent.ACTION_VIEW) return
        val server = ServerAddress.parse(intent.data?.schemeSpecificPart.orEmpty(), BuildConfig.DEBUG)
        if (server == null || server == settings.server) return
        linkQuestion?.dismiss()
        linkQuestion = AlertDialog.Builder(this)
            .setTitle(R.string.link_title)
            .setMessage(getString(R.string.link_text, server.origin))
            .setPositiveButton(R.string.link_use) { _, _ ->
                showOnly(R.id.address_form)
                addressForm.use(server)
            }
            .setNegativeButton(R.string.cancel, null)
            .show()
    }

    private fun showOnly(shown: Int) {
        for (view in listOf(R.id.page_holder, R.id.address_form, R.id.failure)) {
            findViewById<View>(view).visibility = if (view == shown) View.VISIBLE else View.GONE
        }
    }

    override fun onPageFailed() {
        isSignedIn = false
        showOnly(R.id.failure)
    }

    override fun onPageMessage(message: String) {
        when (message) {
            "signed-in" -> {
                isSignedIn = true
                register()
            }
            "call-ended" -> onCallOver()
        }
    }

    private fun register() {
        val server = settings.server ?: return
        thread {
            val result = runCatching { PhoneRegistration(applicationContext, server).register() }
            result.onFailure { Log.w("FamilyTablet", "the phone is not registered", it) }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                isRegistered = result.getOrDefault(false)
                if (isRegistered) {
                    askForNextSetting()
                } else if (result.isFailure) {
                    Toast.makeText(this, R.string.not_registered, Toast.LENGTH_LONG).show()
                }
            }
        }
    }

    /** Asks for what makes the phone ring in every case, one thing at a time. */
    private fun askForNextSetting() {
        val permissions = buildList {
            add(Manifest.permission.RECORD_AUDIO)
            if (Build.VERSION.SDK_INT >= 33) add(Manifest.permission.POST_NOTIFICATIONS)
        }
        val missing = permissions.filterNot(::isAllowed)
        if (missing.isNotEmpty() && !askedPermissions) {
            askedPermissions = true
            return requestPermissions(missing.toTypedArray(), 0)
        }
        val manager = getSystemService(NotificationManager::class.java)
        when {
            !getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(packageName) &&
                isFirstTime("battery") -> askForBattery()
            Build.VERSION.SDK_INT >= 34 && !manager.canUseFullScreenIntent() &&
                isFirstTime("full-screen") -> askForFullScreen()
            !packageManager.canRequestPackageInstalls() && isFirstTime("updates") -> askForUpdates()
        }
    }

    private fun isFirstTime(setting: String): Boolean {
        val asked = settings.askedSettings
        settings.askedSettings = asked + setting
        return setting !in asked
    }

    // The app is given to the family as a file: the rule of the Play Store does not apply.
    @SuppressLint("BatteryLife")
    private fun askForBattery() =
        openSettings(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS)

    private fun askForFullScreen() {
        AlertDialog.Builder(this)
            .setTitle(R.string.full_screen_title)
            .setMessage(R.string.full_screen_text)
            .setPositiveButton(R.string.open_settings) { _, _ ->
                openSettings("android.settings.MANAGE_APP_USE_FULL_SCREEN_INTENT")
            }
            .setNegativeButton(R.string.later, null)
            .show()
    }

    private fun askForUpdates() {
        AlertDialog.Builder(this)
            .setTitle(R.string.updates_title)
            .setMessage(R.string.updates_text)
            .setPositiveButton(R.string.open_settings) { _, _ ->
                openSettings(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES)
            }
            .setNegativeButton(R.string.later, null)
            .show()
    }

    private fun openSettings(action: String) {
        try {
            startActivity(Intent(action, Uri.fromParts("package", packageName, null)))
        } catch (error: ActivityNotFoundException) {
            Log.w("FamilyTablet", "this phone has no such setting", error)
        }
    }

    override fun chooseFiles(
        parameters: WebChromeClient.FileChooserParams,
        answer: ValueCallback<Array<Uri>>,
    ): Boolean {
        chosenFiles?.onReceiveValue(null)
        chosenFiles = answer
        val several = parameters.mode == WebChromeClient.FileChooserParams.MODE_OPEN_MULTIPLE
        val intent = Intent(Intent.ACTION_GET_CONTENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("image/*")
            .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, several)
        return try {
            startActivityForResult(intent, CHOOSE_FILES)
            true
        } catch (_: ActivityNotFoundException) {
            chosenFiles = null
            false
        }
    }

    override fun onActivityResult(code: Int, result: Int, data: Intent?) {
        super.onActivityResult(code, result, data)
        if (code != CHOOSE_FILES) return
        val several = data?.clipData?.let { clip -> List(clip.itemCount) { clip.getItemAt(it).uri } }
        val files = if (result == RESULT_OK) several ?: listOfNotNull(data?.data) else emptyList()
        chosenFiles?.onReceiveValue(files.toTypedArray())
        chosenFiles = null
    }

    companion object {
        private const val CHOOSE_FILES = 1

        @Volatile
        private var isStarted = false

        @Volatile
        private var isSignedIn = false

        /** The page in front rings by itself, so the phone must not. */
        fun isRingingByItself(context: Context) = isSignedIn && isInFront(context)

        /** On a phone that locks, Android does not always stop the screen that was in front. */
        fun isInFront(context: Context): Boolean {
            val isScreenOn = context.getSystemService(PowerManager::class.java).isInteractive
            val isLocked = context.getSystemService(KeyguardManager::class.java).isKeyguardLocked
            return isStarted && isScreenOn && !isLocked
        }
    }
}
