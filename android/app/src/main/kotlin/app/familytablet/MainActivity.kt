package app.familytablet

import android.Manifest
import android.annotation.SuppressLint
import android.app.AlertDialog
import android.app.NotificationManager
import android.content.ActivityNotFoundException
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
import android.widget.EditText
import android.widget.TextView
import android.widget.Toast
import java.io.IOException
import kotlin.concurrent.thread

/** The family's back-end. The first time, it asks where the server is. */
class MainActivity : PageActivity() {
    private val settings by lazy { SavedSettings(this) }
    private var chosenFiles: ValueCallback<Array<Uri>>? = null
    private var isRegistered = false
    private var askedPermissions = false

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        setContentView(R.layout.activity_main)
        avoidSystemBars()
        findViewById<View>(R.id.save_address).setOnClickListener { checkAddress() }
        findViewById<EditText>(R.id.address).setOnEditorActionListener { _, _, _ -> checkAddress(); true }
        findViewById<View>(R.id.retry).setOnClickListener { showPage() }
        findViewById<View>(R.id.change_address).setOnClickListener { showOnly(R.id.address_form) }
        showPage()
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

    private fun showOnly(shown: Int) {
        for (view in listOf(R.id.page_holder, R.id.address_form, R.id.failure)) {
            findViewById<View>(view).visibility = if (view == shown) View.VISIBLE else View.GONE
        }
    }

    private fun checkAddress() {
        val typed = findViewById<EditText>(R.id.address).text.toString()
        val problem = findViewById<TextView>(R.id.address_problem)
        val explain = { text: Int ->
            problem.setText(text)
            problem.visibility = View.VISIBLE
        }
        val server = ServerAddress.parse(typed, BuildConfig.DEBUG)
            ?: return explain(R.string.address_invalid)
        problem.visibility = View.GONE
        val button = findViewById<View>(R.id.save_address)
        button.isEnabled = false
        thread {
            val isKnown = try {
                ServerClient(server).isFamilyTablet()
            } catch (_: IOException) {
                false
            }
            runOnUiThread {
                button.isEnabled = true
                if (isKnown) {
                    settings.server = server
                    showPage()
                } else {
                    explain(R.string.address_silent)
                }
            }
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
        var isStarted = false
            private set

        @Volatile
        private var isSignedIn = false

        /** The page in front rings by itself, so the phone must not. */
        val isRingingByItself get() = isStarted && isSignedIn
    }
}
