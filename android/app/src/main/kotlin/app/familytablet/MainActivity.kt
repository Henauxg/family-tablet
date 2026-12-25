package app.familytablet

import android.app.AlertDialog
import android.app.KeyguardManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.PowerManager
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
    private var memberName: String? = null
    private lateinit var addressForm: AddressForm
    private lateinit var setup: SetupScreen
    private lateinit var testRing: TestRingScreen
    private var linkQuestion: AlertDialog? = null

    /** The link that the person accepted, until its server answers. */
    private var acceptedLink: AppLink? = null

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        setContentView(R.layout.activity_main)
        avoidSystemBars()
        addressForm = AddressForm(this, BuildConfig.DEBUG) { server ->
            settings.server = server
            // The page that is still open can be that of another server.
            isSignedIn = false
            val code = acceptedLink?.takeIf { it.server == server }?.code
            acceptedLink = null
            if (code == null) showPage() else signIn(server, code)
        }
        setup = SetupScreen(this, settings, ::continueSetup)
        testRing = TestRingScreen(this) {
            settings.askedSettings += TEST_RING
            continueSetup()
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
        if (isRegistered) continueSetup()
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
        isRegistered = false
        val server = settings.server ?: return showOnly(R.id.address_form)
        if (!isWebViewRecent) {
            findViewById<TextView>(R.id.failure_text).setText(R.string.web_view_too_old)
            return showOnly(R.id.failure)
        }
        showOnly(R.id.page_holder)
        openPage(server, "/")
    }

    /**
     * The back-end opens the app with an `AppLink`. Any page can hold such a link, so the person says
     * whether this is their family's server.
     */
    private fun followLink(intent: Intent) {
        if (intent.action != Intent.ACTION_VIEW) return
        val link = AppLink.parse(intent.dataString.orEmpty(), BuildConfig.DEBUG) ?: return
        val server = link.server
        linkQuestion?.dismiss()
        if (server == settings.server) {
            link.code?.let { signIn(server, it) }
            return
        }
        linkQuestion = AlertDialog.Builder(this)
            .setTitle(R.string.link_title)
            .setMessage(getString(R.string.link_text, server.origin))
            .setPositiveButton(R.string.link_use) { _, _ ->
                acceptedLink = link
                showOnly(R.id.address_form)
                addressForm.use(server)
            }
            .setNegativeButton(R.string.cancel, null)
            .show()
    }

    /** Signs in with the code of a link. The app leaves another member's account only if told to. */
    private fun signIn(server: ServerAddress, code: String) {
        val client = ServerClient(server)
        thread {
            val result = runCatching {
                val session = client.openSession(code)
                val current = runCatching { client.member() }
                    .onFailure { client.end(session) }
                    .getOrThrow()
                if (current == null) client.keep(session)
                if (current?.id == session.member.id) client.end(session)
                current to session
            }
            result.onFailure { Log.w("FamilyTablet", "the link does not sign in", it) }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                val (current, session) = result.getOrNull() ?: (null to null)
                when {
                    session == null -> {
                        Toast.makeText(this, R.string.link_failed, Toast.LENGTH_LONG).show()
                        if (!isSignedIn) showPage()
                    }
                    current == null -> showPage()
                    current.id != session.member.id -> askToChangeAccount(client, current, session)
                    !isSignedIn -> showPage()
                }
            }
        }
    }

    private fun askToChangeAccount(
        client: ServerClient,
        current: ServerClient.Member,
        session: ServerClient.NewSession,
    ) {
        if (!isSignedIn) showPage()
        var isAccepted = false
        linkQuestion?.dismiss()
        linkQuestion = AlertDialog.Builder(this)
            .setTitle(R.string.account_title)
            .setMessage(getString(R.string.account_text, current.name, session.member.name))
            .setPositiveButton(R.string.account_change) { _, _ ->
                isAccepted = true
                thread {
                    client.keep(session)
                    runOnUiThread { if (!isDestroyed) showPage() }
                }
            }
            .setNegativeButton(R.string.cancel, null)
            .setOnDismissListener { if (!isAccepted) thread { client.end(session) } }
            .show()
    }

    private fun showOnly(shown: Int) {
        for (view in SCREENS) {
            findViewById<View>(view).visibility = if (view == shown) View.VISIBLE else View.GONE
        }
        isPageShown = shown == R.id.page_holder
        // Only the page starts the setup, which would hide these two when the app comes back.
        if (shown == R.id.address_form || shown == R.id.failure) isRegistered = false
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
            val name = runCatching { ServerClient(server).member()?.name }.getOrNull()
            result.onFailure { Log.w("FamilyTablet", "the phone is not registered", it) }
            runOnUiThread {
                // Meanwhile, the person can open the form to change the address.
                if (isDestroyed || !isPageShown || server != settings.server) return@runOnUiThread
                isRegistered = result.getOrDefault(false)
                memberName = name
                if (isRegistered) {
                    continueSetup()
                } else if (result.isFailure) {
                    Toast.makeText(this, R.string.not_registered, Toast.LENGTH_LONG).show()
                }
            }
        }
    }

    /** Asks for what makes the phone ring in every case, tries it, then leaves the page alone. */
    private fun continueSetup() {
        val server = settings.server ?: return
        val setupShown = SETUP_SHOWN in settings.askedSettings
        if (setup.update(memberName)) {
            if (!setupShown) settings.askedSettings += SETUP_SHOWN
            showOnly(R.id.setup)
        } else if (setupShown && TEST_RING !in settings.askedSettings) {
            // The screen comes to the front again after the ring: it must not ask for another.
            if (findViewById<View>(R.id.test_ring).visibility == View.VISIBLE) return
            showOnly(R.id.test_ring)
            testRing.start(server)
        } else if (!isPageShown) {
            showOnly(R.id.page_holder)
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
        private val SCREENS =
            listOf(R.id.page_holder, R.id.address_form, R.id.failure, R.id.setup, R.id.test_ring)

        /** Among the saved settings that the app asked for, these two say how far the setup is. */
        private const val SETUP_SHOWN = "setup"
        private const val TEST_RING = "test-ring"

        @Volatile
        private var isStarted = false

        @Volatile
        private var isSignedIn = false

        @Volatile
        private var isPageShown = false

        /** The page in front rings by itself, so the phone must not. */
        fun isRingingByItself(context: Context) = isSignedIn && isPageShown && isInFront(context)

        /** On a phone that locks, Android does not always stop the screen that was in front. */
        fun isInFront(context: Context): Boolean {
            val isScreenOn = context.getSystemService(PowerManager::class.java).isInteractive
            val isLocked = context.getSystemService(KeyguardManager::class.java).isKeyguardLocked
            return isStarted && isScreenOn && !isLocked
        }
    }
}
