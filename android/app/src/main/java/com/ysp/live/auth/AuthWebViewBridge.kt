package com.ysp.live.auth

import android.annotation.SuppressLint
import android.app.Activity
import android.content.pm.ApplicationInfo
import android.graphics.Bitmap
import android.graphics.Color
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import com.ysp.live.NativeCore
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener
import java.net.URI
import java.util.UUID

data class AuthQuality(
    val fn: String,
    val label: String,
    val score: Int,
)

data class AuthStream(
    val url: String,
    val definition: String?,
    val livePid: String?,
    val qualities: List<AuthQuality>,
    val backupUrls: List<String> = emptyList(),
) {
    val qualityLabel: String
        get() = qualities.firstOrNull { it.fn == definition }?.label
            ?: definition.orEmpty()
}

data class OfficialPlaybackState(
    val videoId: String?,
    val paused: Boolean,
    val readyState: Int,
    val currentTime: Double,
    val videoWidth: Int,
    val videoHeight: Int,
    val errorCode: Int,
    val errorMessage: String?,
)

class AuthWebViewBridge(
    private val activity: Activity,
    private val container: ViewGroup,
    private val onStream: (AuthStream) -> Unit,
    private val onStatus: (String) -> Unit,
    private val onPlaybackError: (String) -> Unit = {},
    private val onVideoSize: (Int, Int) -> Unit = { _, _ -> },
) {
    private enum class PageSource {
        NONE,
        YSP,
        CCTV,
    }

    private val bridgeToken: String =
        UUID.randomUUID().toString() + UUID.randomUUID().toString()

    private val script: String = activity.assets
        .open("auth_bridge.js")
        .bufferedReader()
        .use { it.readText() }

    private val injectedScript: String = buildInjectedScript()

    private var documentStartSupported = false
    private var officialPlayerMode = false
    private var pageSource = PageSource.NONE
    private var fallbackUrl: String? = null
    private var currentPid: String? = null
    private var pageReady = false
    private var loadGeneration = 0L
    private var awaitingChannelStream = false
    private var resumeRunnable: Runnable? = null
    private lateinit var webView: WebView

    init {
        if ((activity.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0) {
            WebView.setWebContentsDebuggingEnabled(true)
        }
        webView = WebView(activity)
        webView.setBackgroundColor(Color.TRANSPARENT)
        webView.alpha = 0.01f
        webView.visibility = View.INVISIBLE
        webView.isFocusable = false
        webView.isClickable = false
        webView.layoutParams = FrameLayout.LayoutParams(1, 1)
        container.addView(webView)

        configureSettings()
        webView.addJavascriptInterface(AndroidBridge(), "YspAndroidBridge")

        documentStartSupported = runCatching {
            if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
                WebViewCompat.addDocumentStartJavaScript(webView, injectedScript, setOf("*"))
                true
            } else {
                false
            }
        }.getOrDefault(false)

        webView.webViewClient = object : WebViewClient() {
            override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                if (
                    !documentStartSupported &&
                    url != null &&
                    isAllowedPage(url)
                ) {
                    view?.evaluateJavascript(injectedScript, null)
                }
            }

            override fun onPageFinished(view: WebView?, url: String?) {
                if (pageSource == PageSource.CCTV) {
                    pageReady = true
                    onStatus("央视备选页已加载")
                    if (officialPlayerMode) {
                        resumeOfficialVideo(
                            350,
                            retriesLeft = CCTV_RESUME_RETRIES,
                        )
                    }
                    return
                }
                val finishedPid = pidFromUrl(url)
                if (
                    finishedPid != null &&
                    !currentPid.isNullOrBlank() &&
                    finishedPid != currentPid
                ) {
                    return
                }
                pageReady = true
                onStatus("官方鉴权页已加载，等待播放器取流")
                if (officialPlayerMode) {
                    resumeOfficialVideo(240)
                } else {
                    pauseOfficialVideo()
                }
            }

            override fun shouldOverrideUrlLoading(
                view: WebView?,
                request: WebResourceRequest?,
            ): Boolean {
                val target = request?.url?.toString() ?: return true
                if (request?.isForMainFrame == false) {
                    val scheme = request.url.scheme?.lowercase()
                    return scheme != "https" && scheme != "about" && scheme != "blob"
                }
                return !isAllowedPage(target)
            }

            @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
            override fun shouldOverrideUrlLoading(view: WebView?, url: String?): Boolean {
                val target = url ?: return true
                return !isAllowedPage(target)
            }

            override fun onReceivedError(
                view: WebView?,
                request: WebResourceRequest?,
                error: WebResourceError?,
            ) {
                if (request?.isForMainFrame == true) {
                    if (pageSource == PageSource.CCTV) {
                        pageReady = false
                        onStatus("央视备选页加载失败：${error?.description ?: "网络错误"}")
                    } else {
                        onStatus("鉴权页加载失败：${error?.description ?: "网络错误"}")
                    }
                }
            }
        }
    }

    fun load(pid: String) {
        val generation = ++loadGeneration
        currentPid = pid
        fallbackUrl = null
        awaitingChannelStream = true
        resumeRunnable?.let(webView::removeCallbacks)
        resumeRunnable = null
        webView.onResume()
        pauseOfficialVideo()
        if (!pageReady || pageSource != PageSource.YSP) {
            loadFullPage(pid)
            return
        }
        val quotedPid = JSONObject.quote(pid)
        webView.evaluateJavascript(
            "(function(){try{return !!(window.__yspSwitchOfficialChannel&&" +
                "window.__yspSwitchOfficialChannel($quotedPid));}catch(e){return false;}})()",
        ) { result ->
            if (generation != loadGeneration) return@evaluateJavascript
            if (result == "true") {
                Log.i(TAG, "使用官方页内切换频道")
                onStatus("正在连接 · 官方播放器")
            } else {
                loadFullPage(pid)
            }
        }
    }

    private fun loadFullPage(pid: String) {
        pageSource = PageSource.YSP
        pageReady = false
        awaitingChannelStream = true
        webView.settings.userAgentString = YSP_USER_AGENT
        onStatus("正在加载官方播放器")
        webView.loadUrl("https://yangshipin.cn/tv/home?pid=$pid")
    }

    fun loadCctvFallback(pid: String, url: String) {
        if (!isAllowedPage(url)) {
            onStatus("央视备选线路地址无效")
            return
        }
        ++loadGeneration
        currentPid = pid
        pageSource = PageSource.CCTV
        fallbackUrl = url
        pageReady = false
        awaitingChannelStream = false
        resumeRunnable?.let(webView::removeCallbacks)
        resumeRunnable = null
        webView.onResume()
        pauseOfficialVideo()
        webView.settings.userAgentString = CCTV_USER_AGENT
        onStatus("正在加载央视备选线路")
        webView.loadUrl(url)
    }

    fun setOfficialPlayerMode(enabled: Boolean) {
        officialPlayerMode = enabled
        webView.alpha = if (enabled) 1f else 0.01f
        webView.visibility = if (enabled) View.VISIBLE else View.INVISIBLE
        webView.isFocusable = enabled
        webView.isClickable = enabled
        webView.layoutParams = if (enabled) {
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            )
        } else {
            FrameLayout.LayoutParams(1, 1)
        }
        if (enabled) {
            webView.onResume()
        } else {
            pauseOfficialVideo()
        }
    }

    /**
     * Ask the official player to fetch another definition. This is used both
     * for the initial "highest quality" selection and for playback fallbacks.
     */
    fun requestQuality(definition: String, callback: (Boolean) -> Unit = {}) {
        if (pageSource != PageSource.YSP || definition.isBlank()) {
            callback(false)
            return
        }
        awaitingChannelStream = true
        val quoted = JSONObject.quote(definition)
        webView.onResume()
        webView.evaluateJavascript(
            "(function(){try{return !!(window.__yspApplyLiveQuality&&" +
                "window.__yspApplyLiveQuality($quoted));}catch(e){return false;}})()",
        ) { result ->
            val accepted = result == "true"
            if (!accepted) awaitingChannelStream = false
            callback(accepted)
        }
    }

    fun requestOfficialState(callback: (OfficialPlaybackState?) -> Unit) {
        if (pageSource == PageSource.NONE) {
            callback(null)
            return
        }
        val generation = loadGeneration
        webView.evaluateJavascript(
            "(function(){try{return window.__yspGetOfficialState?" +
                "window.__yspGetOfficialState():\"\";}catch(e){return \"\";}})()",
        ) { result ->
            if (generation != loadGeneration) {
                callback(null)
                return@evaluateJavascript
            }
            val raw = runCatching {
                (JSONTokener(result).nextValue() as? String).orEmpty()
            }.getOrDefault("")
            if (raw.isBlank()) {
                callback(null)
                return@evaluateJavascript
            }
            val state = runCatching { JSONObject(raw) }.getOrNull()
            if (state == null) {
                callback(null)
                return@evaluateJavascript
            }
            val error = state.optJSONObject("error")
            callback(
                OfficialPlaybackState(
                    videoId = state.optString("videoId").takeIf { it.isNotBlank() },
                    paused = state.optBoolean("paused", true),
                    readyState = state.optInt("readyState"),
                    currentTime = state.optDouble("currentTime", 0.0),
                    videoWidth = state.optInt("videoWidth"),
                    videoHeight = state.optInt("videoHeight"),
                    errorCode = error?.optInt("code") ?: 0,
                    errorMessage = error?.optString("message")?.takeIf { it.isNotBlank() },
                )
            )
        }
    }

    fun recoverOfficialVideo() {
        if (pageSource == PageSource.NONE) return
        webView.evaluateJavascript(
            "(function(){try{window.__yspSetNativeMode&&" +
                "window.__yspSetNativeMode(false);return !!(window.__yspRecoverOfficialVideo&&" +
                "window.__yspRecoverOfficialVideo());}catch(e){return false;}})()",
            null,
        )
    }

    fun playBackup(url: String, callback: (Boolean) -> Unit = {}) {
        if (pageSource != PageSource.YSP || !isAllowedStreamUrl(url)) {
            callback(false)
            return
        }
        val generation = loadGeneration
        val quoted = JSONObject.quote(url)
        webView.evaluateJavascript(
            "(function(){try{return !!(window.__yspPlayBackupUrl&&" +
                "window.__yspPlayBackupUrl($quoted));}catch(e){return false;}})()",
        ) { result ->
            if (generation != loadGeneration) {
                callback(false)
            } else {
                callback(result == "true")
            }
        }
    }

    fun reload() {
        loadGeneration += 1
        awaitingChannelStream = true
        pageReady = false
        resumeRunnable?.let(webView::removeCallbacks)
        resumeRunnable = null
        webView.onResume()
        if (pageSource == PageSource.CCTV) {
            awaitingChannelStream = false
            onStatus("央视备选线路重连中")
            fallbackUrl?.let(webView::loadUrl) ?: webView.reload()
        } else {
            onStatus("播放异常，正在重新鉴权")
            webView.reload()
        }
    }

    fun destroy() {
        loadGeneration += 1
        resumeRunnable?.let(webView::removeCallbacks)
        resumeRunnable = null
        runCatching { container.removeView(webView) }
        runCatching { webView.stopLoading() }
        runCatching { webView.loadUrl("about:blank") }
        runCatching { webView.clearHistory() }
        runCatching { webView.removeJavascriptInterface("YspAndroidBridge") }
        runCatching { webView.destroy() }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun configureSettings() {
        webView.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            databaseEnabled = true
            mediaPlaybackRequiresUserGesture = false
            javaScriptCanOpenWindowsAutomatically = false
            setSupportMultipleWindows(false)
            allowFileAccess = false
            allowContentAccess = false
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
            cacheMode = WebSettings.LOAD_DEFAULT
            userAgentString = YSP_USER_AGENT
        }
    }

    private fun buildInjectedScript(): String {
        val quotedToken = JSONObject.quote(bridgeToken)
        return (
            "(function(){try{if(window.top===window){" +
                "window.__yspBridgeSessionToken=$quotedToken;}}catch(e){}})();\n" +
                script
            )
    }

    private fun handleMessage(payload: String) {
        if (payload.length > MAX_BRIDGE_MESSAGE_CHARS) {
            Log.w(TAG, "忽略过大的鉴权桥消息")
            return
        }
        val objectValue = runCatching { JSONObject(payload) }.getOrNull() ?: return
        if (
            objectValue.optString(BRIDGE_TOKEN_FIELD) != bridgeToken ||
            !isAllowedPage(webView.url.orEmpty())
        ) {
            Log.w(TAG, "忽略来源或会话令牌无效的鉴权桥消息")
            return
        }
        objectValue.remove(BRIDGE_TOKEN_FIELD)
        when (objectValue.optString("type")) {
            "video_size" -> {
                val width = objectValue.optInt("width")
                val height = objectValue.optInt("height")
                if (width in 16..16384 && height in 16..16384) {
                    onVideoSize(width, height)
                }
            }
            "live_info" -> {
                if (pageSource != PageSource.YSP) return
                val url = objectValue.optString("playurl")
                if (!isAllowedStreamUrl(url)) {
                    onStatus("官方播放器返回了不受支持的播放地址")
                    return
                }
                val livePid = objectValue.optString("livepid").ifBlank { null }
                if (
                    livePid != null &&
                    livePid.length > MAX_PID_LENGTH
                ) {
                    Log.w(TAG, "忽略长度异常的频道 PID")
                    return
                }
                if (
                    livePid != null &&
                    !currentPid.isNullOrBlank() &&
                    livePid != currentPid
                ) {
                    Log.i(TAG, "忽略上一条频道的取流回调")
                    return
                }
                val formats = objectValue.optJSONArray("formats")
                val qualities = rankQualities(formats)
                val backupUrls = objectValue
                    .optJSONArray("backupurls")
                    ?.let { values ->
                        buildList {
                            for (index in 0 until minOf(values.length(), MAX_BACKUP_CANDIDATES)) {
                                val candidate = values.optString(index).trim()
                                if (candidate.isEmpty() || candidate == url) continue
                                if (!isAllowedStreamUrl(candidate)) continue
                                if (candidate !in this) add(candidate)
                                if (size >= MAX_BACKUP_URLS) break
                            }
                        }
                    }
                    .orEmpty()
                awaitingChannelStream = false
                if (!officialPlayerMode) {
                    pauseOfficialVideo()
                    webView.onPause()
                } else {
                    resumeOfficialVideo(240)
                }
                onStream(
                    AuthStream(
                        url = url,
                        definition = objectValue
                            .optString("defn")
                            .take(MAX_DEFINITION_LENGTH)
                            .ifBlank { null },
                        livePid = livePid,
                        qualities = qualities,
                        backupUrls = backupUrls,
                    )
                )
            }
            "bridge_ready" -> {
                if (pageSource == PageSource.YSP) {
                    onStatus("官方鉴权桥已注入")
                }
            }
            "playing" -> {
                if (officialPlayerMode && !awaitingChannelStream) {
                    val backup = objectValue.optBoolean("backup")
                    onStatus(
                        if (backup) {
                            "正在播放 · 备用线路"
                        } else if (pageSource == PageSource.CCTV) {
                            "正在播放 · 央视备选"
                        } else {
                            "正在播放 · 官方播放器"
                        }
                    )
                }
            }
            "buffering" -> {
                if (officialPlayerMode && !awaitingChannelStream) {
                    val backup = objectValue.optBoolean("backup")
                    onStatus(
                        if (backup) {
                            "备用线路缓冲中"
                        } else if (pageSource == PageSource.CCTV) {
                            "央视备选缓冲中"
                        } else {
                            "官方播放器缓冲中"
                        }
                    )
                }
            }
            "playback_error" -> {
                val message = objectValue.optString("message").take(120)
                if (officialPlayerMode && !awaitingChannelStream) {
                    onPlaybackError(message.ifBlank { "官方播放器播放失败" })
                }
            }
            "error" -> {
                val message = redactUrls(objectValue.optString("message").take(120))
                if (pageSource == PageSource.CCTV) {
                    Log.w(TAG, "忽略央视备选页脚本错误：$message")
                } else if (awaitingChannelStream) {
                    Log.w(TAG, "忽略切台期间的页面脚本错误：$message")
                } else {
                    onStatus("鉴权页错误：$message")
                }
            }
        }
    }

    private fun pauseOfficialVideo() {
        val nativeMode = if (officialPlayerMode) "false" else "true"
        webView.evaluateJavascript(
            "window.__yspPauseOfficialVideo&&window.__yspPauseOfficialVideo();" +
                "window.__yspSetNativeMode&&window.__yspSetNativeMode($nativeMode);" +
                "(function(){var media=document.querySelectorAll('video,audio');" +
                "for(var i=0;i<media.length;i++){try{var v=media[i];" +
                "v.autoplay=false;v.muted=true;v.pause();}catch(e){}}})();",
            null,
        )
    }

    private fun resumeOfficialVideo(delayMs: Long = 0L, retriesLeft: Int = 1) {
        if (!officialPlayerMode) return
        resumeRunnable?.let(webView::removeCallbacks)
        val generation = loadGeneration
        val runnable = Runnable {
            if (generation != loadGeneration || !officialPlayerMode) return@Runnable
            webView.evaluateJavascript(
                "(function(){try{return !!(window.__yspSetNativeMode&&" +
                    "window.__yspSetNativeMode(false)," +
                    "window.__yspResumeOfficialVideo&&" +
                    "window.__yspResumeOfficialVideo());}catch(e){return false;}})()",
            ) { result ->
                if (generation != loadGeneration || !officialPlayerMode) {
                    return@evaluateJavascript
                }
                if (result != "true" && retriesLeft > 0) {
                    resumeOfficialVideo(
                        if (pageSource == PageSource.CCTV) 800 else 900,
                        retriesLeft - 1,
                    )
                }
            }
        }
        resumeRunnable = runnable
        webView.postDelayed(runnable, delayMs)
    }

    private fun isAllowedPage(raw: String): Boolean = runCatching {
        if (raw.length > MAX_URL_LENGTH) return false
        val uri = URI(raw)
        if (!uri.scheme.equals("https", ignoreCase = true)) return false
        if (uri.rawUserInfo != null) return false
        val host = uri.host?.lowercase() ?: return false
        host == "yangshipin.cn" ||
            host.endsWith(".yangshipin.cn") ||
            host == "cctv.com" ||
            host.endsWith(".cctv.com") ||
            host == "cctv.cn" ||
            host.endsWith(".cctv.cn") ||
            host == "cntv.cn" ||
            host.endsWith(".cntv.cn")
    }.getOrDefault(false)

    private fun isAllowedStreamUrl(raw: String): Boolean {
        if (raw.isBlank() || raw.length > MAX_URL_LENGTH) return false
        val structural = runCatching {
            val uri = URI(raw)
            uri.scheme.equals("https", ignoreCase = true) &&
                uri.rawUserInfo == null &&
                !uri.host.isNullOrBlank() &&
                uri.path.orEmpty().lowercase().endsWith(".m3u8")
        }.getOrDefault(false)
        if (!structural) return false
        return !NativeCore.isNativeLoaded || NativeCore.validatePlayUrl(raw)
    }

    private fun pidFromUrl(raw: String?): String? = runCatching {
        val query = URI(raw).rawQuery ?: return@runCatching null
        query.split('&').firstNotNullOfOrNull { part ->
            val pair = part.split('=', limit = 2)
            if (pair.size == 2 && pair[0] == "pid") pair[1] else null
        }
    }.getOrNull()

    private inner class AndroidBridge {
        @JavascriptInterface
        fun isOfficialPlayerMode(): Boolean = officialPlayerMode

        @JavascriptInterface
        fun postMessage(payload: String) {
            if (payload.length > MAX_BRIDGE_MESSAGE_CHARS) return
            activity.runOnUiThread {
                runCatching { handleMessage(payload) }.onFailure {
                    onStatus("鉴权消息解析失败")
                }
            }
        }
    }

    companion object {
        private const val TAG = "YspLive"
        private const val CCTV_RESUME_RETRIES = 14
        private const val MAX_BACKUP_URLS = 4
        private const val MAX_BACKUP_CANDIDATES = 16
        private const val MAX_BRIDGE_MESSAGE_CHARS = 128 * 1024
        private const val MAX_DEFINITION_LENGTH = 64
        private const val MAX_PID_LENGTH = 128
        private const val MAX_URL_LENGTH = 8192
        private const val BRIDGE_TOKEN_FIELD = "__yspBridgeToken"
        private const val YSP_USER_AGENT =
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) " +
                "AppleWebKit/537.36 (KHTML, like Gecko) " +
                "Chrome/131.0.0.0 Safari/537.36"
        private const val CCTV_USER_AGENT =
            "Mozilla/5.0 (Linux; Android 12; M2007J3SC) " +
                "AppleWebKit/537.36 (KHTML, like Gecko) " +
                "Chrome/131.0.0.0 Mobile Safari/537.36"
    }
}

private data class RankedQuality(
    val ordinal: Int,
    val quality: AuthQuality,
)

private const val MAX_FORMATS = 64

private val URL_REDACT = Regex("""(?i)https?://\S+""")

private fun redactUrls(message: String): String =
    if (URL_REDACT.containsMatchIn(message)) URL_REDACT.replace(message, "[url]") else message

private fun rankQualities(formats: JSONArray?): List<AuthQuality> {
    if (formats == null || formats.length() == 0) return emptyList()
    val count = minOf(formats.length(), MAX_FORMATS)
    val entries = ArrayList<RankedQuality>(count)
    for (index in 0 until count) {
        val item = formats.optJSONObject(index) ?: continue
        val fn = item.optString("fn").trim()
        if (fn.isEmpty() || fn.equals("audio", ignoreCase = true)) continue
        val fnName = item.optString("fnname").trim()
        val defnName = item.optString("defnname").trim()
        val defnRate = item.optString("defnrate").trim()
        if (
            fnName.contains("audio", ignoreCase = true) ||
            defnName.contains("audio", ignoreCase = true)
        ) {
            continue
        }
        val label = fnName.ifBlank { defnName.ifBlank { defnRate.ifBlank { fn } } }
        val score = maxOf(
            qualityScore(fn),
            qualityScore(fnName),
            qualityScore(defnName),
            qualityScore(defnRate),
        )
        entries += RankedQuality(index, AuthQuality(fn, label, score))
    }
    entries.sortWith { left, right ->
        val byScore = right.quality.score.compareTo(left.quality.score)
        if (byScore != 0) byScore else right.ordinal.compareTo(left.ordinal)
    }
    return entries.map { it.quality }.distinctBy { it.fn }
}

private fun qualityScore(raw: String): Int {
    if (raw.isBlank()) return 0
    val lower = raw.lowercase()
    var best = when {
        lower.contains("8k") -> 4320
        lower.contains("4k") || lower.contains("2160") -> 2160
        lower.contains("2k") || lower.contains("1440") -> 1440
        else -> 0
    }
    for (match in Regex("""\d{1,4}""").findAll(lower)) {
        val value = match.value.toIntOrNull() ?: continue
        if (value in 240..4320) best = maxOf(best, value)
    }
    if (best == 0) {
        best = when {
            lower.contains("蓝光") -> 1080
            lower.contains("超清") -> 720
            lower.contains("高清") -> 480
            lower.contains("标清") -> 360
            else -> 0
        }
    }
    if (best == 0) {
        best = when (lower.trim()) {
            "uhd8", "8k" -> 4320
            "uhd", "4k" -> 2160
            "qhd", "2k" -> 1440
            "fhd" -> 1080
            "shd" -> 720
            "hd" -> 540
            "sd" -> 360
            else -> 0
        }
    }
    return best
}

