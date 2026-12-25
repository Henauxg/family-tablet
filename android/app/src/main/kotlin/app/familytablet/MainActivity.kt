package app.familytablet

import android.app.AlertDialog
import android.app.KeyguardManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.util.Log
import android.view.View
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.widget.TextView
import android.widget.Toast
import java.io.File
import kotlin.concurrent.thread

/** The family's back-end. The app's file says where the server is, or else a link or the person. */
class MainActivity : PageActivity() {
    private val settings by lazy { SavedSettings(this) }
    private var chosenFiles: ValueCallback<Array<Uri>>? = null
    private var isRegistered = false
    private var memberName: String? = null
    private var isWaiting = false
    private val handler = Handler(Looper.getMainLooper())
    private val stopWaiting = Runnable {
        setup.endCheck()
        showOnly(R.id.page_holder)
    }
    private lateinit var addressForm: AddressForm
    private lateinit var setup: SetupScreen
    private lateinit var testRing: TestRingScreen
    private val askedUpdate = AskedUpdate(this)
    private var linkQuestion: AlertDialog? = null

    /** The link in the app's own file, from the page that gave the app. */
    private val installerLink by lazy {
        val note = InstallerNote.read(File(applicationInfo.sourceDir))
        note?.let { AppLink.parse(it.link, BuildConfig.DEBUG) }
    }

    /** The link that the person accepted, until its server answers. */
    private var acceptedLink: AppLink? = null

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        setContentView(R.layout.activity_main)
        avoidSystemBars()
        val showForm = { showOnly(R.id.address_form) }
        addressForm = AddressForm(this, BuildConfig.DEBUG, onProblem = showForm) { server ->
            settings.server = server
            // The page that is still open can be that of another server.
            isSignedIn = false
            val link = acceptedLink?.takeIf { it.server == server }
            acceptedLink = null
            if (link?.code == null) showPage() else signIn(link, link.code)
        }
        setup = SetupScreen(this, settings, ::continueSetup, ::startTestRing)
        testRing = TestRingScreen(this) {
            setup.endCheck()
            settings.askedSettings += TEST_RING
            showOnly(R.id.page_holder)
            continueSetup()
        }
        findViewById<View>(R.id.update).setOnClickListener { askedUpdate.start() }
        findViewById<View>(R.id.retry).setOnClickListener { showPage() }
        findViewById<View>(R.id.change_address).setOnClickListener { showOnly(R.id.address_form) }
        findViewById<View>(R.id.type_address).setOnClickListener { showOnly(R.id.address_form) }
        showPage()
        val link = if (state == null) link(intent) else null
        if (link != null) follow(link) else if (settings.server == null) installerLink?.let(::follow)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        link(intent)?.let(::follow)
    }

    override fun onStart() {
        super.onStart()
        isStarted = true
    }

    override fun onResume() {
        super.onResume()
        if (isRegistered) continueSetup()
        askedUpdate.resume()
    }

    override fun onStop() {
        isStarted = false
        super.onStop()
    }

    override fun onDestroy() {
        linkQuestion?.dismiss()
        askedUpdate.close()
        handler.removeCallbacks(stopWaiting)
        isSignedIn = false
        super.onDestroy()
    }

    private fun showPage(waitsForSetup: Boolean = false) {
        isSignedIn = false
        isRegistered = false
        setup.endCheck()
        val server = settings.server ?: return showOnly(R.id.no_server)
        if (!isWebViewRecent) {
            findViewById<TextView>(R.id.failure_text).setText(R.string.web_view_too_old)
            return showOnly(R.id.failure)
        }
        if (waitsForSetup && isSetupLeft) waitForSetup() else showOnly(R.id.page_holder)
        openPage(server, "/")
    }

    /** Hides the page, so that the setup does not interrupt someone who already uses it. */
    private fun waitForSetup() {
        showOnly(R.id.connecting)
        isWaiting = true
        handler.postDelayed(stopWaiting, LONGEST_WAIT_MILLISECONDS)
    }

    private val isSetupLeft
        get() = setup.isNeeded || settings.askedSettings.let { SETUP_SHOWN in it && TEST_RING !in it }

    private fun link(intent: Intent): AppLink? {
        if (intent.action != Intent.ACTION_VIEW) return null
        return AppLink.parse(intent.dataString.orEmpty(), BuildConfig.DEBUG)
    }

    /**
     * Any page can hold a link, and anyone can change the one in the app's file. So the person says
     * whether this is their family's server.
     */
    private fun follow(link: AppLink) {
        val server = link.server
        linkQuestion?.dismiss()
        if (server == settings.server) {
            link.code?.let { signIn(link, it) }
            return
        }
        linkQuestion = AlertDialog.Builder(this)
            .setTitle(R.string.link_title)
            .setMessage(getString(R.string.link_text, server.origin))
            .setPositiveButton(R.string.link_use) { _, _ ->
                acceptedLink = link
                showOnly(R.id.connecting)
                addressForm.use(server)
            }
            .setNegativeButton(R.string.cancel, null)
            .show()
    }

    /** Signs in with the code of a link. The app leaves another member's account only if told to. */
    private fun signIn(link: AppLink, code: String) {
        val client = ServerClient(link.server)
        val failure = if (link == installerLink) R.string.installer_link_failed else R.string.link_failed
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
                        Toast.makeText(this, failure, Toast.LENGTH_LONG).show()
                        if (!isSignedIn) showPage()
                    }
                    current == null -> showPage(waitsForSetup = true)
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
        isWaiting = false
        handler.removeCallbacks(stopWaiting)
        for (view in SCREENS) {
            findViewById<View>(view).visibility = if (view == shown) View.VISIBLE else View.GONE
        }
        isPageShown = shown == R.id.page_holder
        // Only the page starts the setup, which would hide these when the app comes back.
        if (shown in SCREENS_WITHOUT_SETUP) isRegistered = false
    }

    override fun onPageFailed() {
        isSignedIn = false
        showOnly(R.id.failure)
    }

    override fun onPageMessage(message: String) {
        when (message) {
            "signed-in" -> {
                isSignedIn = true
                if (isSetupLeft && isPageShown) waitForSetup()
                register()
            }
            "call-ended" -> onCallOver()
            "search-update" -> askedUpdate.start()
            "update-needed" -> {
                isSignedIn = false
                closePage()
                setup.endCheck()
                showOnly(R.id.update_needed)
            }
            "check-ringing" -> {
                setup.startCheck()
                if (isRegistered) {
                    continueSetup()
                } else {
                    waitForSetup()
                    register()
                }
            }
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
                val isPageOpen = isPageShown || isWaiting
                if (isDestroyed || !isPageOpen || server != settings.server) return@runOnUiThread
                memberName = name
                if (result.getOrDefault(false)) {
                    // After a long wait, the person uses the page: the setup comes the next time.
                    if (isPageShown && isSetupLeft) return@runOnUiThread
                    isRegistered = true
                    continueSetup()
                } else {
                    if (result.isFailure || setup.isChecking) {
                        Toast.makeText(this, R.string.not_registered, Toast.LENGTH_LONG).show()
                    }
                    setup.endCheck()
                    showOnly(R.id.page_holder)
                }
            }
        }
    }

    /** Asks for what makes the phone ring in every case, tries it, then leaves the page alone. */
    private fun continueSetup() {
        // The screen comes to the front again after the ring: it must not ask for another.
        if (findViewById<View>(R.id.test_ring).visibility == View.VISIBLE) return
        val setupShown = SETUP_SHOWN in settings.askedSettings
        if (setup.update(memberName)) {
            if (!setupShown) settings.askedSettings += SETUP_SHOWN
            showOnly(R.id.setup)
        } else if (setupShown && TEST_RING !in settings.askedSettings) {
            startTestRing()
        } else if (!isPageShown) {
            showOnly(R.id.page_holder)
        }
    }

    private fun startTestRing() {
        val server = settings.server ?: return
        showOnly(R.id.test_ring)
        testRing.start(server)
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
            listOf(
                R.id.page_holder, R.id.no_server, R.id.address_form, R.id.failure, R.id.connecting,
                R.id.setup, R.id.test_ring, R.id.update_needed,
            )
        private val SCREENS_WITHOUT_SETUP =
            setOf(R.id.address_form, R.id.failure, R.id.update_needed)
        private const val LONGEST_WAIT_MILLISECONDS = 15_000L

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
