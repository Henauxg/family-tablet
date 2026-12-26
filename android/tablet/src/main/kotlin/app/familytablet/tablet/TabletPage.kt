package app.familytablet.tablet

import android.annotation.SuppressLint
import android.app.Activity
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.net.http.SslError
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import android.webkit.CookieManager
import android.webkit.PermissionRequest
import android.webkit.RenderProcessGoneDetail
import android.webkit.SslErrorHandler
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import app.familytablet.APP_PRODUCT
import app.familytablet.ServerAddress
import app.familytablet.answers
import java.time.LocalDateTime
import kotlin.concurrent.thread

/**
 * Shows the server's tablet page in [holder], and loads it again whenever it fails. A page that
 * works stays, even without internet: it keeps the clock and the messages by itself.
 */
class TabletPage(
    private val screen: Activity,
    private val holder: FrameLayout,
    private val server: ServerAddress,
    private val onLanguage: (ScreenLanguage) -> Unit,
    private val onShown: (isShown: Boolean) -> Unit,
) {
    private val handler = Handler(Looper.getMainLooper())
    private val plan = LoadPlan()
    private val sound = CallSound(screen)
    private var view: WebView? = null
    var isShown = false
        private set
    val isInCall get() = sound.isMicrophoneOn()
    private var question: Any? = null
    private var isAnswerDue = false
    private var loadStart = 0L
    private var loadedAt = LocalDateTime.now()

    fun open() {
        val load = plan.next()
        handler.postDelayed({
            if (load.source == Source.SERVER) loadFromServer() else load(load.source)
        }, load.delayMilliseconds)
    }

    /**
     * It asks the server first. While the server is replaced, the proxy in front of it answers with
     * an error, and the web view would keep that error in place of the page.
     */
    private fun loadFromServer() {
        val asked = Any().also { question = it }
        thread {
            val answers = server.answers()
            screen.runOnUiThread {
                if (asked !== question) return@runOnUiThread
                if (answers) load(Source.SERVER) else open()
            }
        }
    }

    /** It ends the call that the page holds. */
    fun close() {
        handler.removeCallbacksAndMessages(null)
        question = null
        val old = view
        view = null
        isShown = false
        isAnswerDue = false
        holder.removeView(old)
        // It can say once more that its process ended.
        old?.destroy()
    }

    private fun load(source: Source) {
        Log.i("FamilyTablet", "the page is loaded from the ${source.name.lowercase()}")
        val page = createView().also { view = it }
        page.settings.cacheMode = when (source) {
            Source.SERVER -> WebSettings.LOAD_DEFAULT
            Source.CACHE -> WebSettings.LOAD_CACHE_ELSE_NETWORK
        }
        holder.addView(page)
        page.loadUrl(server.url(PATH).toString())
        loadStart = SystemClock.elapsedRealtime()
        loadedAt = LocalDateTime.now()
        handler.postDelayed(::check, START_CHECK_MILLISECONDS)
    }

    private fun fail(reason: String) {
        Log.w("FamilyTablet", "the page failed: $reason")
        close()
        onShown(false)
        open()
    }

    /** A page can also be blank or stuck, without an error. */
    private fun check() {
        val page = view ?: return
        if (isShown && isAnswerDue) return fail("it no longer answers")
        if (!isShown && SystemClock.elapsedRealtime() - loadStart > MAX_START_MILLISECONDS) {
            return fail("it does not start")
        }
        isAnswerDue = true
        page.evaluateJavascript(HAS_CONTENT) { answer ->
            if (page === view) onAnswer(page, hasContent = answer == "true")
        }
        handler.postDelayed(::check, if (isShown) CHECK_MILLISECONDS else START_CHECK_MILLISECONDS)
    }

    private fun onAnswer(page: WebView, hasContent: Boolean) {
        isAnswerDue = false
        if (!hasContent) {
            if (isShown) fail("it is blank")
            return
        }
        plan.onPageWorks()
        page.settings.cacheMode = WebSettings.LOAD_DEFAULT
        if (!isShown) {
            isShown = true
            onShown(true)
        } else if (isReloadDue(loadedAt, LocalDateTime.now())) {
            reload(page)
        }
    }

    private fun reload(page: WebView) = thread {
        if (!server.answers()) return@thread
        screen.runOnUiThread {
            if (page !== view || isInCall) return@runOnUiThread
            loadedAt = LocalDateTime.now()
            page.reload()
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun createView() = WebView(screen).apply {
        setBackgroundColor(Color.TRANSPARENT)
        settings.javaScriptEnabled = true
        settings.domStorageEnabled = true
        settings.allowFileAccess = false
        settings.userAgentString += " $APP_PRODUCT"
        // The other side of a call must be heard without another touch.
        settings.mediaPlaybackRequiresUserGesture = false
        // The page chooses its text sizes for the whole screen.
        settings.textZoom = 100
        // A long touch would select text, and show a menu.
        setOnLongClickListener { true }
        isHapticFeedbackEnabled = false
        webViewClient = Client()
        webChromeClient = Chrome()
        // The page finds this object, and knows that no question can appear: see `android_app.rs`.
        // The page also tells the app which language the family chose: see `tablet_app.rs`.
        if (WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)) {
            WebViewCompat.addWebMessageListener(this, APP_OBJECT, setOf(server.origin)) { _, message, _, isMainFrame, _ ->
                if (isMainFrame) message.data?.let(ScreenLanguage::fromMessage)?.let(onLanguage)
            }
        }
    }

    private fun isFromServer(address: Uri) =
        ServerAddress.parse(address.toString(), BuildConfig.DEBUG) == server

    private fun isAllowed(permission: String) =
        screen.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

    private inner class Chrome : WebChromeClient() {
        /** It answers at once: nobody in front of the tablet can. */
        override fun onPermissionRequest(request: PermissionRequest) {
            if (!isFromServer(request.origin) || !mayUse(request.resources.toList(), ::isAllowed)) {
                return request.deny()
            }
            if (PermissionRequest.RESOURCE_AUDIO_CAPTURE in request.resources) sound.turnUp()
            request.grant(request.resources)
        }
    }

    private inner class Client : WebViewClient() {
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest) =
            !isFromServer(request.url)

        /**
         * The page asks for something else just after the server connects the tablet. A power cut can
         * come at any time, and the web view waits before it writes the cookie.
         */
        override fun onLoadResource(view: WebView, address: String) = CookieManager.getInstance().flush()

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (request.isForMainFrame) failIn(view, error.description.toString())
        }

        override fun onReceivedHttpError(view: WebView, request: WebResourceRequest, answer: WebResourceResponse) {
            if (request.isForMainFrame) failIn(view, "the server answered ${answer.statusCode}")
        }

        override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
            handler.cancel()
            failIn(view, "its certificate is not right")
        }

        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            failIn(view, "its process ended")
            return true
        }

        private fun failIn(failed: WebView, reason: String) {
            if (failed === view) fail(reason)
        }
    }

    private companion object {
        const val PATH = "/tablette"
        const val APP_OBJECT = "familyTabletApp"
        const val HAS_CONTENT = "!!document.querySelector('#main')?.childElementCount"
        const val START_CHECK_MILLISECONDS = 500L
        const val CHECK_MILLISECONDS = 30_000L
        const val MAX_START_MILLISECONDS = 60_000L
    }
}
