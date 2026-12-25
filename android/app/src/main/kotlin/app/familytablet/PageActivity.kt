package app.familytablet

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.net.http.SslError
import android.view.View
import android.view.WindowManager
import android.webkit.PermissionRequest
import android.webkit.RenderProcessGoneDetail
import android.webkit.SslErrorHandler
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

/** A screen that shows one page of the family's server, which can hold a call. */
abstract class PageActivity : Activity() {
    private var page: WebView? = null
    private var server: ServerAddress? = null
    private var waitingForMicrophone: PermissionRequest? = null

    /** The page says something to the app: see `phone_app.rs`. */
    protected abstract fun onPageMessage(message: String)

    protected abstract fun onPageFailed()

    /** The page asks for files. It waits for `answer`. */
    protected open fun chooseFiles(
        parameters: WebChromeClient.FileChooserParams,
        answer: ValueCallback<Array<Uri>>,
    ) = false

    @SuppressLint("SetJavaScriptEnabled")
    protected fun openPage(server: ServerAddress, path: String) {
        closePage()
        this.server = server
        val page = WebView(this).also { this.page = it }
        page.setBackgroundColor(Color.TRANSPARENT)
        page.settings.javaScriptEnabled = true
        page.settings.allowFileAccess = false
        // The page shows the version: see `phone_app.rs`.
        page.settings.userAgentString += " FamilyTablet/${BuildConfig.VERSION_NAME}"
        // The page rings before anyone touches it.
        page.settings.mediaPlaybackRequiresUserGesture = false
        page.webViewClient = Client()
        page.webChromeClient = Chrome()
        WebViewCompat.addWebMessageListener(page, APP_OBJECT, setOf(server.origin)) { _, message, _, isMainFrame, _ ->
            if (isMainFrame) message.data?.let(::onPageMessage)
        }
        findViewById<FrameLayout>(R.id.page_holder).addView(page)
        page.loadUrl(server.url(path).toString())
    }

    /** It ends the call that the page holds. */
    protected fun closePage() {
        waitingForMicrophone = null
        page?.let {
            (it.parent as? FrameLayout)?.removeView(it)
            it.destroy()
        }
        page = null
        onCallOver()
    }

    protected fun onCallOver() {
        OngoingCallService.stop(this)
        window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    protected fun isAllowed(permission: String) =
        checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

    /** Keeps the content clear of the status bar, the navigation bar and the keyboard. */
    protected fun avoidSystemBars() {
        ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(R.id.root)) { view, insets ->
            val kinds = WindowInsetsCompat.Type.systemBars() or
                WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime()
            val bars = insets.getInsets(kinds)
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
    }

    override fun onRequestPermissionsResult(code: Int, permissions: Array<String>, results: IntArray) {
        super.onRequestPermissionsResult(code, permissions, results)
        waitingForMicrophone?.let(::answerMicrophoneRequest)
        waitingForMicrophone = null
    }

    override fun onDestroy() {
        closePage()
        super.onDestroy()
    }

    private fun isFromServer(address: Uri) =
        server != null && ServerAddress.parse(address.toString(), BuildConfig.DEBUG) == server

    private fun answerMicrophoneRequest(request: PermissionRequest) {
        if (!isAllowed(Manifest.permission.RECORD_AUDIO)) return request.deny()
        request.grant(arrayOf(PermissionRequest.RESOURCE_AUDIO_CAPTURE))
        // The page asks for the microphone when a call starts, and for nothing else.
        RingingNotification(this).cancelAll()
        OngoingCallService.start(this)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    private inner class Chrome : WebChromeClient() {
        override fun onPermissionRequest(request: PermissionRequest) {
            val wanted = request.resources.toList()
            when {
                !isFromServer(request.origin) || wanted != listOf(PermissionRequest.RESOURCE_AUDIO_CAPTURE) ->
                    request.deny()
                isAllowed(Manifest.permission.RECORD_AUDIO) -> answerMicrophoneRequest(request)
                else -> {
                    waitingForMicrophone = request
                    requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), 0)
                }
            }
        }

        override fun onPermissionRequestCanceled(request: PermissionRequest) {
            waitingForMicrophone = null
        }

        override fun onShowFileChooser(
            view: WebView,
            answer: ValueCallback<Array<Uri>>,
            parameters: FileChooserParams,
        ) = chooseFiles(parameters, answer)
    }

    private inner class Client : WebViewClient() {
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest) =
            !isFromServer(request.url)

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (request.isForMainFrame) fail()
        }

        override fun onReceivedHttpError(view: WebView, request: WebResourceRequest, answer: WebResourceResponse) {
            if (request.isForMainFrame) fail()
        }

        override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
            handler.cancel()
            fail()
        }

        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            fail()
            return true
        }

        private fun fail() {
            closePage()
            onPageFailed()
        }
    }

    companion object {
        private const val APP_OBJECT = "familyTabletApp"

        /** An old web view cannot speak to the app: the phone would never ring. */
        val isWebViewRecent get() = WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)
    }
}
