package com.ysp.live.auth // 声明包名

import android.annotation.SuppressLint // 引入依赖 android.annotation.SuppressLint
import android.app.Activity // 引入依赖 android.app.Activity
import android.content.pm.ApplicationInfo // 引入依赖 android.content.pm.ApplicationInfo
import android.graphics.Bitmap // 引入依赖 android.graphics.Bitmap
import android.graphics.Color // 引入依赖 android.graphics.Color
import android.util.Log // 引入依赖 android.util.Log
import android.view.View // 引入依赖 android.view.View
import android.view.ViewGroup // 引入依赖 android.view.ViewGroup
import android.webkit.JavascriptInterface // 引入依赖 android.webkit.JavascriptInterface
import android.webkit.WebResourceError // 引入依赖 android.webkit.WebResourceError
import android.webkit.WebResourceRequest // 引入依赖 android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse // 引入依赖 android.webkit.WebResourceResponse
import android.webkit.WebSettings // 引入依赖 android.webkit.WebSettings
import android.webkit.WebView // 引入依赖 android.webkit.WebView
import android.webkit.WebViewClient // 引入依赖 android.webkit.WebViewClient
import android.widget.FrameLayout // 引入依赖 android.widget.FrameLayout
import androidx.webkit.WebViewCompat // 引入依赖 androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature // 引入依赖 androidx.webkit.WebViewFeature
import com.ysp.live.NativeCore // 引入依赖 com.ysp.live.NativeCore
import com.ysp.live.data.Channel // 引入依赖 com.ysp.live.data.Channel
import com.ysp.live.data.ChannelSource // 引入依赖 com.ysp.live.data.ChannelSource
import org.json.JSONArray // 引入依赖 org.json.JSONArray
import org.json.JSONObject // 引入依赖 org.json.JSONObject
import org.json.JSONTokener // 引入依赖 org.json.JSONTokener
import java.net.URI // 引入依赖 java.net.URI
import java.util.UUID // 引入依赖 java.util.UUID

data class AuthQuality( // 定义类 AuthQuality
    val fn: String, // 声明只读变量 fn
    val label: String, // 声明只读变量 label
    val score: Int, // 声明只读变量 score
) // 结束代码块

data class AuthStream( // 定义类 AuthStream
    val url: String, // 声明只读变量 url
    val definition: String?, // 声明只读变量 definition
    val livePid: String?, // 声明只读变量 livePid
    val qualities: List<AuthQuality>, // 声明只读变量 qualities
    val backupUrls: List<String> = emptyList(), // 声明只读变量 backupUrls
) { // 执行语句
    val qualityLabel: String // 声明只读变量 qualityLabel
        get() = qualities.firstOrNull { it.fn == definition }?.label // 赋值 get()
            ?: definition.orEmpty() // 执行语句
} // 结束代码块

data class OfficialPlaybackState( // 定义类 OfficialPlaybackState
    val videoId: String?, // 声明只读变量 videoId
    val paused: Boolean, // 声明只读变量 paused
    val readyState: Int, // 声明只读变量 readyState
    val currentTime: Double, // 声明只读变量 currentTime
    val videoWidth: Int, // 声明只读变量 videoWidth
    val videoHeight: Int, // 声明只读变量 videoHeight
    val errorCode: Int, // 声明只读变量 errorCode
    val errorMessage: String?, // 声明只读变量 errorMessage
) // 结束代码块

class AuthWebViewBridge( // 定义类 AuthWebViewBridge
    private val activity: Activity, // 声明只读变量 activity
    private val container: ViewGroup, // 声明只读变量 container
    private val onStream: (AuthStream) -> Unit, // 声明只读变量 onStream
    private val onStatus: (String) -> Unit, // 声明只读变量 onStatus
    private val onPlaybackError: (String) -> Unit = {}, // 声明只读变量 onPlaybackError
    private val onVideoSize: (Int, Int) -> Unit = { _, _ -> }, // 声明只读变量 onVideoSize
) { // 执行语句
    private enum class PageSource { // 定义枚举 class
        NONE, // 执行语句
        YSP, // 执行语句
        FENGSHOWS, // 执行语句
        GDTV, // 执行语句
        CCTV, // 执行语句
    } // 结束代码块

    private val bridgeToken: String = // 声明只读变量 bridgeToken
        UUID.randomUUID().toString() + UUID.randomUUID().toString() // 执行语句

    private val script: String = activity.assets // 声明只读变量 script
        .open("auth_bridge.js") // 执行语句
        .bufferedReader() // 执行语句
        .use { it.readText() } // 执行语句

    private val injectedScript: String = buildInjectedScript() // 声明只读变量 injectedScript

    private var documentStartSupported = false // 声明可变变量 documentStartSupported
    private var officialPlayerMode = false // 声明可变变量 officialPlayerMode
    private var pageSource = PageSource.NONE // 声明可变变量 pageSource
    private var fallbackUrl: String? = null // 声明可变变量 fallbackUrl
    private var currentPid: String? = null // 声明可变变量 currentPid
    private var pageReady = false // 声明可变变量 pageReady
    private var loadGeneration = 0L // 声明可变变量 loadGeneration
    private var httpErrorGeneration = -1L
    private var terminalRestrictionGeneration = -1L
    private var awaitingChannelStream = false // 声明可变变量 awaitingChannelStream
    private var resumeRunnable: Runnable? = null // 声明可变变量 resumeRunnable
    private val defaultUserAgent: String = runCatching {
        WebSettings.getDefaultUserAgent(activity)
    }.getOrDefault(YSP_USER_AGENT)
    private lateinit var webView: WebView // 声明可变变量 webView

    init { // 执行语句
        if ((activity.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0) { // 条件判断
            WebView.setWebContentsDebuggingEnabled(true) // 执行语句
        } // 结束代码块
        webView = WebView(activity) // 赋值 webView
        webView.setBackgroundColor(Color.TRANSPARENT) // 执行语句
        webView.alpha = 0.01f // 赋值 webView.alpha
        webView.visibility = View.INVISIBLE // 赋值 webView.visibility
        webView.isFocusable = false // 赋值 webView.isFocusable
        webView.isClickable = false // 赋值 webView.isClickable
        webView.layoutParams = FrameLayout.LayoutParams(1, 1) // 赋值 webView.layoutParams
        container.addView(webView) // 执行语句

        configureSettings() // 调用 configureSettings
        webView.addJavascriptInterface(AndroidBridge(), "YspAndroidBridge") // 执行语句

        documentStartSupported = runCatching { // 赋值 documentStartSupported
            if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) { // 条件判断
                WebViewCompat.addDocumentStartJavaScript(webView, injectedScript, setOf("*")) // 执行语句
                true // 执行语句
            } else { // 否则分支
                false // 执行语句
            } // 结束代码块
        }.getOrDefault(false) // 执行语句

        webView.webViewClient = object : WebViewClient() { // 赋值 webView.webViewClient
            override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) { // 定义函数 onPageStarted
                if ( // 条件判断
                    !documentStartSupported && // 执行语句
                    url != null && // 执行语句
                    isAllowedPage(url) // 调用 isAllowedPage
                ) { // 执行语句
                    view?.evaluateJavascript(injectedScript, null) // 执行语句
                } // 结束代码块
            } // 结束代码块

            override fun onPageFinished(view: WebView?, url: String?) { // 定义函数 onPageFinished
                if (httpErrorGeneration == loadGeneration || terminalRestrictionGeneration == loadGeneration) {
                    return
                }
                if (pageSource == PageSource.CCTV) { // 条件判断
                    pageReady = true // 赋值 pageReady
                    onStatus("央视备选页已加载") // 调用 onStatus
                    if (officialPlayerMode) { // 条件判断
                        resumeOfficialVideo( // 调用 resumeOfficialVideo
                            350, // 执行语句
                            retriesLeft = CCTV_RESUME_RETRIES, // 赋值 retriesLeft
                        ) // 结束代码块
                    } // 结束代码块
                    return // 返回结果
                } // 结束代码块
                if (pageSource == PageSource.FENGSHOWS || pageSource == PageSource.GDTV) {
                    pageReady = true
                    onStatus("官方直播页已加载")
                    if (officialPlayerMode) {
                        resumeOfficialVideo(350, retriesLeft = 10)
                    }
                    return
                }
                val finishedPid = pidFromUrl(url) // 声明只读变量 finishedPid
                if ( // 条件判断
                    finishedPid != null && // 执行语句
                    !currentPid.isNullOrBlank() && // 执行语句
                    finishedPid != currentPid // 执行语句
                ) { // 执行语句
                    return // 返回结果
                } // 结束代码块
                pageReady = true // 赋值 pageReady
                onStatus("官方鉴权页已加载，等待播放器取流") // 调用 onStatus
                if (officialPlayerMode) { // 条件判断
                    resumeOfficialVideo(240) // 调用 resumeOfficialVideo
                } else { // 否则分支
                    pauseOfficialVideo() // 调用 pauseOfficialVideo
                } // 结束代码块
            } // 结束代码块

            override fun shouldOverrideUrlLoading( // 定义函数 shouldOverrideUrlLoading
                view: WebView?, // 执行语句
                request: WebResourceRequest?, // 执行语句
            ): Boolean { // 执行语句
                val target = request?.url?.toString() ?: return true // 声明只读变量 target
                if (request?.isForMainFrame == false) { // 条件判断
                    val scheme = request.url.scheme?.lowercase() // 声明只读变量 scheme
                    return scheme != "https" && scheme != "about" && scheme != "blob" // 返回结果
                } // 结束代码块
                return !isAllowedPage(target) // 返回结果
            } // 结束代码块

            @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION") // 注解/属性标记
            override fun shouldOverrideUrlLoading(view: WebView?, url: String?): Boolean { // 定义函数 shouldOverrideUrlLoading
                val target = url ?: return true // 声明只读变量 target
                return !isAllowedPage(target) // 返回结果
            } // 结束代码块

            override fun onReceivedError( // 定义函数 onReceivedError
                view: WebView?, // 执行语句
                request: WebResourceRequest?, // 执行语句
                error: WebResourceError?, // 执行语句
            ) { // 执行语句
                if (request?.isForMainFrame == true) { // 条件判断
                    if (pageSource == PageSource.CCTV) { // 条件判断
                        pageReady = false // 赋值 pageReady
                        onStatus("央视备选页加载失败：${error?.description ?: "网络错误"}") // 调用 onStatus
                    } else { // 否则分支
                        onStatus("鉴权页加载失败：${error?.description ?: "网络错误"}") // 调用 onStatus
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块

            override fun onReceivedHttpError(
                view: WebView?,
                request: WebResourceRequest?,
                errorResponse: WebResourceResponse?,
            ) {
                if (request?.isForMainFrame == true) {
                    val statusCode = errorResponse?.statusCode ?: 0
                    if (statusCode >= 400) {
                        httpErrorGeneration = loadGeneration
                        terminalRestrictionGeneration = loadGeneration
                        pageReady = false
                        awaitingChannelStream = false
                        resumeRunnable?.let(webView::removeCallbacks)
                        resumeRunnable = null
                        if (statusCode == 403) {
                            onStatus("官方页面访问受限（HTTP 403），当前网络暂不可播")
                        } else {
                            onStatus("官方页面加载失败（HTTP $statusCode）")
                        }
                    }
                }
            }
        } // 结束代码块
    } // 结束代码块

    fun load(channel: Channel) {
        if (channel.source == ChannelSource.YANGSHIPIN) {
            load(channel.pid)
            return
        }
        val targetSource = when (channel.source) {
            ChannelSource.FENGSHOWS -> PageSource.FENGSHOWS
            ChannelSource.GDTV -> PageSource.GDTV
            ChannelSource.YANGSHIPIN -> PageSource.YSP
        }
        if (!isAllowedPage(channel.pageUrl)) {
            onStatus("官方页面地址不在白名单内")
            return
        }
        ++loadGeneration
        currentPid = channel.pid
        fallbackUrl = null
        pageSource = targetSource
        pageReady = false
        awaitingChannelStream = true
        resumeRunnable?.let(webView::removeCallbacks)
        resumeRunnable = null
        webView.onResume()
        pauseOfficialVideo()
        webView.settings.userAgentString = if (channel.source == ChannelSource.FENGSHOWS) {
            defaultUserAgent
        } else {
            YSP_USER_AGENT
        }
        onStatus("正在加载官方直播页")
        webView.loadUrl(channel.pageUrl)
    }

    fun load(pid: String) { // 定义函数 load
        val generation = ++loadGeneration // 声明只读变量 generation
        currentPid = pid // 赋值 currentPid
        fallbackUrl = null // 赋值 fallbackUrl
        awaitingChannelStream = true // 赋值 awaitingChannelStream
        resumeRunnable?.let(webView::removeCallbacks) // 执行语句
        resumeRunnable = null // 赋值 resumeRunnable
        webView.onResume() // 执行语句
        pauseOfficialVideo() // 调用 pauseOfficialVideo
        if (!pageReady || pageSource != PageSource.YSP) { // 条件判断
            loadFullPage(pid) // 调用 loadFullPage
            return // 返回结果
        } // 结束代码块
        val quotedPid = JSONObject.quote(pid) // 声明只读变量 quotedPid
        webView.evaluateJavascript( // 执行语句
            "(function(){try{return !!(window.__yspSwitchOfficialChannel&&" + // 执行语句
                "window.__yspSwitchOfficialChannel($quotedPid));}catch(e){return false;}})()", // 执行语句
        ) { result -> // 执行语句
            if (generation != loadGeneration) return@evaluateJavascript // 条件判断
            if (result == "true") { // 条件判断
                Log.i(TAG, "使用官方页内切换频道") // 执行语句
                onStatus("正在连接 · 官方播放器") // 调用 onStatus
            } else { // 否则分支
                loadFullPage(pid) // 调用 loadFullPage
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun loadFullPage(pid: String) { // 定义函数 loadFullPage
        pageSource = PageSource.YSP // 赋值 pageSource
        pageReady = false // 赋值 pageReady
        awaitingChannelStream = true // 赋值 awaitingChannelStream
        webView.settings.userAgentString = YSP_USER_AGENT // 赋值 webView.settings.user...
        onStatus("正在加载官方播放器") // 调用 onStatus
        webView.loadUrl("https://yangshipin.cn/tv/home?pid=$pid") // 执行语句
    } // 结束代码块

    fun loadCctvFallback(pid: String, url: String) { // 定义函数 loadCctvFallback
        if (!isAllowedPage(url)) { // 条件判断
            onStatus("央视备选线路地址无效") // 调用 onStatus
            return // 返回结果
        } // 结束代码块
        ++loadGeneration // 执行语句
        currentPid = pid // 赋值 currentPid
        pageSource = PageSource.CCTV // 赋值 pageSource
        fallbackUrl = url // 赋值 fallbackUrl
        pageReady = false // 赋值 pageReady
        awaitingChannelStream = false // 赋值 awaitingChannelStream
        resumeRunnable?.let(webView::removeCallbacks) // 执行语句
        resumeRunnable = null // 赋值 resumeRunnable
        webView.onResume() // 执行语句
        pauseOfficialVideo() // 调用 pauseOfficialVideo
        webView.settings.userAgentString = CCTV_USER_AGENT // 赋值 webView.settings.user...
        onStatus("正在加载央视备选线路") // 调用 onStatus
        webView.loadUrl(url) // 执行语句
    } // 结束代码块

    fun setOfficialPlayerMode(enabled: Boolean) { // 定义函数 setOfficialPlayerMode
        officialPlayerMode = enabled // 赋值 officialPlayerMode
        webView.alpha = if (enabled) 1f else 0.01f // 赋值 webView.alpha
        webView.visibility = if (enabled) View.VISIBLE else View.INVISIBLE // 赋值 webView.visibility
        webView.isFocusable = enabled // 赋值 webView.isFocusable
        webView.isClickable = enabled // 赋值 webView.isClickable
        webView.layoutParams = if (enabled) { // 赋值 webView.layoutParams
            FrameLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            FrameLayout.LayoutParams(1, 1) // 执行语句
        } // 结束代码块
        if (enabled) { // 条件判断
            webView.onResume() // 执行语句
        } else { // 否则分支
            pauseOfficialVideo() // 调用 pauseOfficialVideo
        } // 结束代码块
    } // 结束代码块

    /**
     * Ask the official player to fetch another definition. This is used both
     * for the initial "highest quality" selection and for playback fallbacks.
     */
    fun requestQuality(definition: String, callback: (Boolean) -> Unit = {}) { // 定义函数 requestQuality
        if (pageSource != PageSource.YSP || definition.isBlank()) { // 条件判断
            callback(false) // 调用 callback
            return // 返回结果
        } // 结束代码块
        awaitingChannelStream = true // 赋值 awaitingChannelStream
        val quoted = JSONObject.quote(definition) // 声明只读变量 quoted
        webView.onResume() // 执行语句
        webView.evaluateJavascript( // 执行语句
            "(function(){try{return !!(window.__yspApplyLiveQuality&&" + // 执行语句
                "window.__yspApplyLiveQuality($quoted));}catch(e){return false;}})()", // 执行语句
        ) { result -> // 执行语句
            val accepted = result == "true" // 声明只读变量 accepted
            if (!accepted) awaitingChannelStream = false // 条件判断
            callback(accepted) // 调用 callback
        } // 结束代码块
    } // 结束代码块

    fun requestOfficialState(callback: (OfficialPlaybackState?) -> Unit) { // 定义函数 requestOfficialState
        if (pageSource == PageSource.NONE) { // 条件判断
            callback(null) // 调用 callback
            return // 返回结果
        } // 结束代码块
        val generation = loadGeneration // 声明只读变量 generation
        webView.evaluateJavascript( // 执行语句
            "(function(){try{return window.__yspGetOfficialState?" + // 执行语句
                "window.__yspGetOfficialState():\"\";}catch(e){return \"\";}})()", // 执行语句
        ) { result -> // 执行语句
            if (generation != loadGeneration) { // 条件判断
                callback(null) // 调用 callback
                return@evaluateJavascript // 返回结果
            } // 结束代码块
            val raw = runCatching { // 声明只读变量 raw
                (JSONTokener(result).nextValue() as? String).orEmpty() // 执行语句
            }.getOrDefault("") // 执行语句
            if (raw.isBlank()) { // 条件判断
                callback(null) // 调用 callback
                return@evaluateJavascript // 返回结果
            } // 结束代码块
            val state = runCatching { JSONObject(raw) }.getOrNull() // 声明只读变量 state
            if (state == null) { // 条件判断
                callback(null) // 调用 callback
                return@evaluateJavascript // 返回结果
            } // 结束代码块
            val error = state.optJSONObject("error") // 声明只读变量 error
            callback( // 调用 callback
                OfficialPlaybackState( // 调用 OfficialPlaybackState
                    videoId = state.optString("videoId").takeIf { it.isNotBlank() }, // 赋值 videoId
                    paused = state.optBoolean("paused", true), // 赋值 paused
                    readyState = state.optInt("readyState"), // 赋值 readyState
                    currentTime = state.optDouble("currentTime", 0.0), // 赋值 currentTime
                    videoWidth = state.optInt("videoWidth"), // 赋值 videoWidth
                    videoHeight = state.optInt("videoHeight"), // 赋值 videoHeight
                    errorCode = error?.optInt("code") ?: 0, // 赋值 errorCode
                    errorMessage = error?.optString("message")?.takeIf { it.isNotBlank() }, // 赋值 errorMessage
                ) // 结束代码块
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fun recoverOfficialVideo() { // 定义函数 recoverOfficialVideo
        if (pageSource == PageSource.NONE) return // 条件判断
        webView.evaluateJavascript( // 执行语句
            "(function(){try{window.__yspSetNativeMode&&" + // 执行语句
                "window.__yspSetNativeMode(false);return !!(window.__yspRecoverOfficialVideo&&" + // 执行语句
                "window.__yspRecoverOfficialVideo());}catch(e){return false;}})()", // 执行语句
            null, // 执行语句
        ) // 结束代码块
    } // 结束代码块

    fun playBackup(url: String, callback: (Boolean) -> Unit = {}) { // 定义函数 playBackup
        if (pageSource != PageSource.YSP || !isAllowedStreamUrl(url)) { // 条件判断
            callback(false) // 调用 callback
            return // 返回结果
        } // 结束代码块
        val generation = loadGeneration // 声明只读变量 generation
        val quoted = JSONObject.quote(url) // 声明只读变量 quoted
        webView.evaluateJavascript( // 执行语句
            "(function(){try{return !!(window.__yspPlayBackupUrl&&" + // 执行语句
                "window.__yspPlayBackupUrl($quoted));}catch(e){return false;}})()", // 执行语句
        ) { result -> // 执行语句
            if (generation != loadGeneration) { // 条件判断
                callback(false) // 调用 callback
            } else { // 否则分支
                callback(result == "true") // 调用 callback
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fun reload() { // 定义函数 reload
        loadGeneration += 1 // 执行语句
        awaitingChannelStream = true // 赋值 awaitingChannelStream
        pageReady = false // 赋值 pageReady
        resumeRunnable?.let(webView::removeCallbacks) // 执行语句
        resumeRunnable = null // 赋值 resumeRunnable
        webView.onResume() // 执行语句
        if (pageSource == PageSource.CCTV) { // 条件判断
            awaitingChannelStream = false // 赋值 awaitingChannelStream
            onStatus("央视备选线路重连中") // 调用 onStatus
            fallbackUrl?.let(webView::loadUrl) ?: webView.reload() // 执行语句
        } else { // 否则分支
            onStatus("播放异常，正在重新鉴权") // 调用 onStatus
            webView.reload() // 执行语句
        } // 结束代码块
    } // 结束代码块

    fun destroy() { // 定义函数 destroy
        loadGeneration += 1 // 执行语句
        resumeRunnable?.let(webView::removeCallbacks) // 执行语句
        resumeRunnable = null // 赋值 resumeRunnable
        runCatching { container.removeView(webView) } // 执行语句
        runCatching { webView.stopLoading() } // 执行语句
        runCatching { webView.loadUrl("about:blank") } // 执行语句
        runCatching { webView.clearHistory() } // 执行语句
        runCatching { webView.removeJavascriptInterface("YspAndroidBridge") } // 执行语句
        runCatching { webView.destroy() } // 执行语句
    } // 结束代码块

    @SuppressLint("SetJavaScriptEnabled") // 注解/属性标记
    private fun configureSettings() { // 定义函数 configureSettings
        webView.settings.apply { // 执行语句
            javaScriptEnabled = true // 赋值 javaScriptEnabled
            domStorageEnabled = true // 赋值 domStorageEnabled
            databaseEnabled = true // 赋值 databaseEnabled
            mediaPlaybackRequiresUserGesture = false // 赋值 mediaPlaybackRequires...
            javaScriptCanOpenWindowsAutomatically = false // 赋值 javaScriptCanOpenWind...
            setSupportMultipleWindows(false) // 调用 setSupportMultipleWindows
            allowFileAccess = false // 赋值 allowFileAccess
            allowContentAccess = false // 赋值 allowContentAccess
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW // 赋值 mixedContentMode
            cacheMode = WebSettings.LOAD_DEFAULT // 赋值 cacheMode
            userAgentString = YSP_USER_AGENT // 赋值 userAgentString
        } // 结束代码块
    } // 结束代码块

    private fun buildInjectedScript(): String { // 定义函数 buildInjectedScript
        val quotedToken = JSONObject.quote(bridgeToken) // 声明只读变量 quotedToken
        return ( // 返回结果
            "(function(){try{if(window.top===window){" + // 执行语句
                "window.__yspBridgeSessionToken=$quotedToken;}}catch(e){}})();\n" + // 执行语句
                script // 执行语句
            ) // 结束代码块
    } // 结束代码块

    private fun handleMessage(payload: String) { // 定义函数 handleMessage
        if (payload.length > MAX_BRIDGE_MESSAGE_CHARS) { // 条件判断
            Log.w(TAG, "忽略过大的鉴权桥消息") // 执行语句
            return // 返回结果
        } // 结束代码块
        val objectValue = runCatching { JSONObject(payload) }.getOrNull() ?: return // 声明只读变量 objectValue
        if ( // 条件判断
            objectValue.optString(BRIDGE_TOKEN_FIELD) != bridgeToken || // 执行语句
            !isAllowedPage(webView.url.orEmpty()) // 执行语句
        ) { // 执行语句
            Log.w(TAG, "忽略来源或会话令牌无效的鉴权桥消息") // 执行语句
            return // 返回结果
        } // 结束代码块
        objectValue.remove(BRIDGE_TOKEN_FIELD) // 执行语句
        when (objectValue.optString("type")) { // 分支匹配
            "video_size" -> { // 执行语句
                val width = objectValue.optInt("width") // 声明只读变量 width
                val height = objectValue.optInt("height") // 声明只读变量 height
                if (width in 16..16384 && height in 16..16384) { // 条件判断
                    onVideoSize(width, height) // 调用 onVideoSize
                } // 结束代码块
            } // 结束代码块
            "live_info" -> { // 执行语句
                if (pageSource == PageSource.CCTV || pageSource == PageSource.NONE) return // 条件判断
                val url = objectValue.optString("playurl") // 声明只读变量 url
                if (!isAllowedStreamUrl(url)) { // 条件判断
                    onStatus("官方播放器返回了不受支持的播放地址") // 调用 onStatus
                    return // 返回结果
                } // 结束代码块
                val livePid = objectValue.optString("livepid").ifBlank { null } // 声明只读变量 livePid
                if ( // 条件判断
                    livePid != null && // 执行语句
                    livePid.length > MAX_PID_LENGTH // 执行语句
                ) { // 执行语句
                    Log.w(TAG, "忽略长度异常的频道 PID") // 执行语句
                    return // 返回结果
                } // 结束代码块
                if ( // 条件判断
                    livePid != null && // 执行语句
                    !currentPid.isNullOrBlank() && // 执行语句
                    livePid != currentPid // 执行语句
                ) { // 执行语句
                    Log.i(TAG, "忽略上一条频道的取流回调") // 执行语句
                    return // 返回结果
                } // 结束代码块
                val formats = objectValue.optJSONArray("formats") // 声明只读变量 formats
                val qualities = rankQualities(formats) // 声明只读变量 qualities
                val backupUrls = objectValue // 声明只读变量 backupUrls
                    .optJSONArray("backupurls") // 执行语句
                    ?.let { values -> // 执行语句
                        buildList { // 执行语句
                            for (index in 0 until minOf(values.length(), MAX_BACKUP_CANDIDATES)) { // 遍历循环
                                val candidate = values.optString(index).trim() // 声明只读变量 candidate
                                if (candidate.isEmpty() || candidate == url) continue // 条件判断
                                if (!isAllowedStreamUrl(candidate)) continue // 条件判断
                                if (candidate !in this) add(candidate) // 条件判断
                                if (size >= MAX_BACKUP_URLS) break // 条件判断
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                    .orEmpty() // 执行语句
                awaitingChannelStream = false // 赋值 awaitingChannelStream
                if (!officialPlayerMode) { // 条件判断
                    pauseOfficialVideo() // 调用 pauseOfficialVideo
                    webView.onPause() // 执行语句
                } else { // 否则分支
                    resumeOfficialVideo(240) // 调用 resumeOfficialVideo
                } // 结束代码块
                onStream( // 调用 onStream
                    AuthStream( // 调用 AuthStream
                        url = url, // 赋值 url
                        definition = objectValue // 赋值 definition
                            .optString("defn") // 执行语句
                            .take(MAX_DEFINITION_LENGTH) // 执行语句
                            .ifBlank { null }, // 执行语句
                        livePid = livePid, // 赋值 livePid
                        qualities = qualities, // 赋值 qualities
                        backupUrls = backupUrls, // 赋值 backupUrls
                    ) // 结束代码块
                ) // 结束代码块
            } // 结束代码块
            "bridge_ready" -> { // 执行语句
                if (pageSource == PageSource.YSP) { // 条件判断
                    onStatus("官方鉴权桥已注入") // 调用 onStatus
                } // 结束代码块
            } // 结束代码块
            "playing" -> { // 执行语句
                if (terminalRestrictionGeneration == loadGeneration) return
                if (officialPlayerMode && !awaitingChannelStream) { // 条件判断
                    val backup = objectValue.optBoolean("backup") // 声明只读变量 backup
                    onStatus( // 调用 onStatus
                        if (backup) { // 条件判断
                            "正在播放 · 备用线路" // 执行语句
                        } else if (pageSource == PageSource.CCTV) { // 否则若满足条件
                            "正在播放 · 央视备选" // 执行语句
                        } else { // 否则分支
                            "正在播放 · 官方播放器" // 执行语句
                        } // 结束代码块
                    ) // 结束代码块
                } // 结束代码块
            } // 结束代码块
            "buffering" -> { // 执行语句
                if (terminalRestrictionGeneration == loadGeneration) return
                if (officialPlayerMode && !awaitingChannelStream) { // 条件判断
                    val backup = objectValue.optBoolean("backup") // 声明只读变量 backup
                    onStatus( // 调用 onStatus
                        if (backup) { // 条件判断
                            "备用线路缓冲中" // 执行语句
                        } else if (pageSource == PageSource.CCTV) { // 否则若满足条件
                            "央视备选缓冲中" // 执行语句
                        } else { // 否则分支
                            "官方播放器缓冲中" // 执行语句
                        } // 结束代码块
                    ) // 结束代码块
                } // 结束代码块
            } // 结束代码块
            "playback_error" -> { // 执行语句
                if (terminalRestrictionGeneration == loadGeneration) return
                val message = objectValue.optString("message").take(120) // 声明只读变量 message
                if (officialPlayerMode && !awaitingChannelStream) { // 条件判断
                    onPlaybackError(message.ifBlank { "官方播放器播放失败" }) // 调用 onPlaybackError
                } // 结束代码块
            } // 结束代码块
            "error" -> { // 执行语句
                val code = objectValue.optString("code")
                val message = redactUrls(objectValue.optString("message").take(120)) // 声明只读变量 message
                if (code == "geo_blocked") {
                    terminalRestrictionGeneration = loadGeneration
                    awaitingChannelStream = false
                    resumeRunnable?.let(webView::removeCallbacks)
                    resumeRunnable = null
                    onStatus(message.ifBlank { "该频道受官方地区限制，当前地区暂不可播" })
                } else if (pageSource == PageSource.CCTV) { // 条件判断
                    Log.w(TAG, "忽略央视备选页脚本错误：$message") // 执行语句
                } else if (awaitingChannelStream) { // 否则若满足条件
                    Log.w(TAG, "忽略切台期间的页面脚本错误：$message") // 执行语句
                } else { // 否则分支
                    onStatus("鉴权页错误：$message") // 调用 onStatus
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun pauseOfficialVideo() { // 定义函数 pauseOfficialVideo
        val nativeMode = if (officialPlayerMode) "false" else "true" // 声明只读变量 nativeMode
        webView.evaluateJavascript( // 执行语句
            "window.__yspPauseOfficialVideo&&window.__yspPauseOfficialVideo();" + // 执行语句
                "window.__yspSetNativeMode&&window.__yspSetNativeMode($nativeMode);" + // 执行语句
                "(function(){var media=document.querySelectorAll('video,audio');" + // 执行语句
                "for(var i=0;i<media.length;i++){try{var v=media[i];" + // 执行语句
                "v.autoplay=false;v.muted=true;v.pause();}catch(e){}}})();", // 执行语句
            null, // 执行语句
        ) // 结束代码块
    } // 结束代码块

    private fun resumeOfficialVideo(delayMs: Long = 0L, retriesLeft: Int = 1) { // 定义函数 resumeOfficialVideo
        if (!officialPlayerMode) return // 条件判断
        resumeRunnable?.let(webView::removeCallbacks) // 执行语句
        val generation = loadGeneration // 声明只读变量 generation
        val runnable = Runnable { // 声明只读变量 runnable
            if (generation != loadGeneration || !officialPlayerMode) return@Runnable // 条件判断
            webView.evaluateJavascript( // 执行语句
                "(function(){try{return !!(window.__yspSetNativeMode&&" + // 执行语句
                    "window.__yspSetNativeMode(false)," + // 执行语句
                    "window.__yspResumeOfficialVideo&&" + // 执行语句
                    "window.__yspResumeOfficialVideo());}catch(e){return false;}})()", // 执行语句
            ) { result -> // 执行语句
                if (generation != loadGeneration || !officialPlayerMode) { // 条件判断
                    return@evaluateJavascript // 返回结果
                } // 结束代码块
                if (result != "true" && retriesLeft > 0) { // 条件判断
                    resumeOfficialVideo( // 调用 resumeOfficialVideo
                        if (pageSource == PageSource.CCTV) 800 else 900, // 条件判断
                        retriesLeft - 1, // 执行语句
                    ) // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        resumeRunnable = runnable // 赋值 resumeRunnable
        webView.postDelayed(runnable, delayMs) // 执行语句
    } // 结束代码块

    private fun isAllowedPage(raw: String): Boolean = runCatching { // 定义函数 isAllowedPage
        if (raw.length > MAX_URL_LENGTH) return false // 条件判断
        val uri = URI(raw) // 声明只读变量 uri
        if (!uri.scheme.equals("https", ignoreCase = true)) return false // 条件判断
        if (uri.rawUserInfo != null) return false // 条件判断
        val host = uri.host?.lowercase() ?: return false // 声明只读变量 host
        host == "yangshipin.cn" || // 执行语句
            host.endsWith(".yangshipin.cn") || // 执行语句
            host == "cctv.com" || // 执行语句
            host.endsWith(".cctv.com") || // 执行语句
            host == "cctv.cn" || // 执行语句
            host.endsWith(".cctv.cn") || // 执行语句
            host == "cntv.cn" || // 执行语句
            host.endsWith(".cntv.cn") || // 执行语句
            host == "fengshows.com" || // 执行语句
            host.endsWith(".fengshows.com") || // 执行语句
            host == "fengshows.cn" || // 执行语句
            host.endsWith(".fengshows.cn") || // 执行语句
            host == "gdtv.cn" || // 执行语句
            host.endsWith(".gdtv.cn") || // 执行语句
            host == "itouchtv.cn" || // 执行语句
            host.endsWith(".itouchtv.cn") // 执行语句
    }.getOrDefault(false) // 执行语句

    private fun isAllowedStreamUrl(raw: String): Boolean { // 定义函数 isAllowedStreamUrl
        if (raw.isBlank() || raw.length > MAX_URL_LENGTH) return false // 条件判断
        val structural = runCatching { // 声明只读变量 structural
            val uri = URI(raw) // 声明只读变量 uri
            val lowerPath = uri.path.orEmpty().lowercase()
            uri.scheme.equals("https", ignoreCase = true) && // 赋值 uri.scheme.equals("ht...
                uri.rawUserInfo == null && // 执行语句
                !uri.host.isNullOrBlank() && // 执行语句
                (lowerPath.endsWith(".m3u8") || lowerPath.endsWith(".flv")) // 执行语句
        }.getOrDefault(false) // 执行语句
        if (!structural) return false // 条件判断
        return !NativeCore.isNativeLoaded || NativeCore.validatePlayUrl(raw) // 返回结果
    } // 结束代码块

    private fun pidFromUrl(raw: String?): String? = runCatching { // 定义函数 pidFromUrl
        val uri = URI(raw)
        val host = uri.host?.lowercase().orEmpty()
        val path = uri.path.orEmpty()
        if (host == "gdtv.cn" || host.endsWith(".gdtv.cn")) {
            val match = Regex("""/tvChannelDetail/(\d+)(?:/|$)""", RegexOption.IGNORE_CASE).find(path)
            return@runCatching match?.groupValues?.get(1)?.let { "gdtv-$it" }
        }
        if (host == "fengshows.com" || host.endsWith(".fengshows.com")) {
            val match = Regex("""/live/([0-9a-fA-F-]{8,64})(?:/|$)""").find(path)
            return@runCatching match?.groupValues?.get(1)?.lowercase()?.let { "fengshows-$it" }
        }
        val query = uri.rawQuery ?: return@runCatching null // 声明只读变量 query
        query.split('&').firstNotNullOfOrNull { part -> // 执行语句
            val pair = part.split('=', limit = 2) // 声明只读变量 pair
            if (pair.size == 2 && pair[0] == "pid") pair[1] else null // 条件判断
        } // 结束代码块
    }.getOrNull() // 执行语句

    private inner class AndroidBridge { // 定义类 AndroidBridge
        @JavascriptInterface // 注解/属性标记
        fun isOfficialPlayerMode(): Boolean = officialPlayerMode // 定义函数 isOfficialPlayerMode

        @JavascriptInterface // 注解/属性标记
        fun postMessage(payload: String) { // 定义函数 postMessage
            if (payload.length > MAX_BRIDGE_MESSAGE_CHARS) return // 条件判断
            activity.runOnUiThread { // 执行语句
                runCatching { handleMessage(payload) }.onFailure { // 执行语句
                    onStatus("鉴权消息解析失败") // 调用 onStatus
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    companion object { // 执行语句
        private const val TAG = "YspLive" // 声明只读变量 TAG
        private const val CCTV_RESUME_RETRIES = 14 // 声明只读变量 CCTV_RESUME_RETRIES
        private const val MAX_BACKUP_URLS = 4 // 声明只读变量 MAX_BACKUP_URLS
        private const val MAX_BACKUP_CANDIDATES = 16 // 声明只读变量 MAX_BACKUP_CANDIDATES
        private const val MAX_BRIDGE_MESSAGE_CHARS = 128 * 1024 // 声明只读变量 MAX_BRIDGE_MESSAGE_CHARS
        private const val MAX_DEFINITION_LENGTH = 64 // 声明只读变量 MAX_DEFINITION_LENGTH
        private const val MAX_PID_LENGTH = 128 // 声明只读变量 MAX_PID_LENGTH
        private const val MAX_URL_LENGTH = 8192 // 声明只读变量 MAX_URL_LENGTH
        private const val BRIDGE_TOKEN_FIELD = "__yspBridgeToken" // 声明只读变量 BRIDGE_TOKEN_FIELD
        private const val YSP_USER_AGENT = // 声明只读变量 YSP_USER_AGENT
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) " + // 执行语句
                "AppleWebKit/537.36 (KHTML, like Gecko) " + // 执行语句
                "Chrome/131.0.0.0 Safari/537.36" // 执行语句
        private const val CCTV_USER_AGENT = // 声明只读变量 CCTV_USER_AGENT
            "Mozilla/5.0 (Linux; Android 12; M2007J3SC) " + // 执行语句
                "AppleWebKit/537.36 (KHTML, like Gecko) " + // 执行语句
                "Chrome/131.0.0.0 Mobile Safari/537.36" // 执行语句
    } // 结束代码块
} // 结束代码块

private data class RankedQuality( // 定义类 RankedQuality
    val ordinal: Int, // 声明只读变量 ordinal
    val quality: AuthQuality, // 声明只读变量 quality
) // 结束代码块

private const val MAX_FORMATS = 64 // 声明只读变量 MAX_FORMATS

private val URL_REDACT = Regex("""(?i)https?://\S+""") // 声明只读变量 URL_REDACT

private fun redactUrls(message: String): String = // 定义函数 redactUrls
    if (URL_REDACT.containsMatchIn(message)) URL_REDACT.replace(message, "[url]") else message // 条件判断

private fun rankQualities(formats: JSONArray?): List<AuthQuality> { // 定义函数 rankQualities
    if (formats == null || formats.length() == 0) return emptyList() // 条件判断
    val count = minOf(formats.length(), MAX_FORMATS) // 声明只读变量 count
    val entries = ArrayList<RankedQuality>(count) // 声明只读变量 entries
    for (index in 0 until count) { // 遍历循环
        val item = formats.optJSONObject(index) ?: continue // 声明只读变量 item
        val fn = item.optString("fn").trim() // 声明只读变量 fn
        if (fn.isEmpty() || fn.equals("audio", ignoreCase = true)) continue // 条件判断
        val fnName = item.optString("fnname").trim() // 声明只读变量 fnName
        val defnName = item.optString("defnname").trim() // 声明只读变量 defnName
        val defnRate = item.optString("defnrate").trim() // 声明只读变量 defnRate
        if ( // 条件判断
            fnName.contains("audio", ignoreCase = true) || // 赋值 fnName.contains("audi...
            defnName.contains("audio", ignoreCase = true) // 赋值 defnName.contains("au...
        ) { // 执行语句
            continue // 跳过本轮继续循环
        } // 结束代码块
        val label = fnName.ifBlank { defnName.ifBlank { defnRate.ifBlank { fn } } } // 声明只读变量 label
        val score = maxOf( // 声明只读变量 score
            qualityScore(fn), // 调用 qualityScore
            qualityScore(fnName), // 调用 qualityScore
            qualityScore(defnName), // 调用 qualityScore
            qualityScore(defnRate), // 调用 qualityScore
        ) // 结束代码块
        entries += RankedQuality(index, AuthQuality(fn, label, score)) // 执行语句
    } // 结束代码块
    entries.sortWith { left, right -> // 执行语句
        val byScore = right.quality.score.compareTo(left.quality.score) // 声明只读变量 byScore
        if (byScore != 0) byScore else right.ordinal.compareTo(left.ordinal) // 条件判断
    } // 结束代码块
    return entries.map { it.quality }.distinctBy { it.fn } // 返回结果
} // 结束代码块

private fun qualityScore(raw: String): Int { // 定义函数 qualityScore
    if (raw.isBlank()) return 0 // 条件判断
    val lower = raw.lowercase() // 声明只读变量 lower
    var best = when { // 声明可变变量 best
        lower.contains("8k") -> 4320 // 执行语句
        lower.contains("4k") || lower.contains("2160") -> 2160 // 执行语句
        lower.contains("2k") || lower.contains("1440") -> 1440 // 执行语句
        else -> 0 // 否则分支
    } // 结束代码块
    for (match in Regex("""\d{1,4}""").findAll(lower)) { // 遍历循环
        val value = match.value.toIntOrNull() ?: continue // 声明只读变量 value
        if (value in 240..4320) best = maxOf(best, value) // 条件判断
    } // 结束代码块
    if (best == 0) { // 条件判断
        best = when { // 赋值 best
            lower.contains("蓝光") -> 1080 // 执行语句
            lower.contains("超清") -> 720 // 执行语句
            lower.contains("高清") -> 480 // 执行语句
            lower.contains("标清") -> 360 // 执行语句
            else -> 0 // 否则分支
        } // 结束代码块
    } // 结束代码块
    if (best == 0) { // 条件判断
        best = when (lower.trim()) { // 赋值 best
            "uhd8", "8k" -> 4320 // 执行语句
            "uhd", "4k" -> 2160 // 执行语句
            "qhd", "2k" -> 1440 // 执行语句
            "fhd" -> 1080 // 执行语句
            "shd" -> 720 // 执行语句
            "hd" -> 540 // 执行语句
            "sd" -> 360 // 执行语句
            else -> 0 // 否则分支
        } // 结束代码块
    } // 结束代码块
    return best // 返回结果
} // 结束代码块

