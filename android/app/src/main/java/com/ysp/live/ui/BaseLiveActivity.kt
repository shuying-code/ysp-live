package com.ysp.live.ui // 声明包名

import android.Manifest // 引入依赖 android.Manifest
import android.app.Activity // 引入依赖 android.app.Activity
import android.app.admin.DevicePolicyManager // 引入依赖 android.app.admin.DevicePolicyManager
import android.content.ComponentName // 引入依赖 android.content.ComponentName
import android.content.Context // 引入依赖 android.content.Context
import android.content.Intent // 引入依赖 android.content.Intent
import android.content.IntentFilter // 引入依赖 android.content.IntentFilter
import android.content.ServiceConnection // 引入依赖 android.content.ServiceConnection
import android.content.pm.ActivityInfo // 引入依赖 android.content.pm.ActivityInfo
import android.content.pm.PackageManager // 引入依赖 android.content.pm.PackageManager
import android.content.res.ColorStateList // 引入依赖 android.content.res.ColorStateList
import android.content.res.Configuration // 引入依赖 android.content.res.Configuration
import android.graphics.Color // 引入依赖 android.graphics.Color
import android.graphics.SurfaceTexture // 引入依赖 android.graphics.SurfaceTexture
import android.graphics.Typeface // 引入依赖 android.graphics.Typeface
import android.graphics.drawable.ColorDrawable // 引入依赖 android.graphics.drawable.ColorDrawable
import android.graphics.drawable.StateListDrawable // 引入依赖 android.graphics.drawable.StateListDr...
import android.os.Build // 引入依赖 android.os.Build
import android.os.Bundle // 引入依赖 android.os.Bundle
import android.os.Handler // 引入依赖 android.os.Handler
import android.os.IBinder // 引入依赖 android.os.IBinder
import android.os.Looper // 引入依赖 android.os.Looper
import android.text.TextUtils // 引入依赖 android.text.TextUtils
import android.text.format.DateFormat // 引入依赖 android.text.format.DateFormat
import android.util.Log // 引入依赖 android.util.Log
import android.util.TypedValue // 引入依赖 android.util.TypedValue
import android.view.Gravity // 引入依赖 android.view.Gravity
import android.view.KeyEvent // 引入依赖 android.view.KeyEvent
import android.view.MotionEvent // 引入依赖 android.view.MotionEvent
import android.view.Surface // 引入依赖 android.view.Surface
import android.view.SurfaceHolder // 引入依赖 android.view.SurfaceHolder
import android.view.SurfaceView // 引入依赖 android.view.SurfaceView
import android.view.TextureView // 引入依赖 android.view.TextureView
import android.view.View // 引入依赖 android.view.View
import android.view.ViewGroup // 引入依赖 android.view.ViewGroup
import android.view.WindowInsets // 引入依赖 android.view.WindowInsets
import android.view.WindowInsetsController // 引入依赖 android.view.WindowInsetsController
import android.view.WindowManager // 引入依赖 android.view.WindowManager
import android.widget.AbsListView // 引入依赖 android.widget.AbsListView
import android.widget.BaseAdapter // 引入依赖 android.widget.BaseAdapter
import android.widget.FrameLayout // 引入依赖 android.widget.FrameLayout
import android.widget.LinearLayout // 引入依赖 android.widget.LinearLayout
import android.widget.ListView // 引入依赖 android.widget.ListView
import android.widget.ProgressBar // 引入依赖 android.widget.ProgressBar
import android.widget.TextView // 引入依赖 android.widget.TextView
import androidx.core.content.ContextCompat // 引入依赖 androidx.core.content.ContextCompat
import androidx.core.os.ConfigurationCompat // 引入依赖 androidx.core.os.ConfigurationCompat
import androidx.core.view.ViewCompat // 引入依赖 androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat // 引入依赖 androidx.core.view.WindowInsetsCompat
import com.ysp.live.NativeCore // 引入依赖 com.ysp.live.NativeCore
import com.ysp.live.R // 引入依赖 com.ysp.live.R
import com.ysp.live.auth.AuthQuality // 引入依赖 com.ysp.live.auth.AuthQuality
import com.ysp.live.auth.AuthStream // 引入依赖 com.ysp.live.auth.AuthStream
import com.ysp.live.auth.AuthWebViewBridge // 引入依赖 com.ysp.live.auth.AuthWebViewBridge
import com.ysp.live.auth.CctvLiveFallback // 引入依赖 com.ysp.live.auth.CctvLiveFallback
import com.ysp.live.auth.OfficialPlaybackState // 引入依赖 com.ysp.live.auth.OfficialPlaybackState
import com.ysp.live.data.Channel // 引入依赖 com.ysp.live.data.Channel
import com.ysp.live.data.ChannelRepository // 引入依赖 com.ysp.live.data.ChannelRepository
import com.ysp.live.data.EpgProgram // 引入依赖 com.ysp.live.data.EpgProgram
import com.ysp.live.data.EpgRepository // 引入依赖 com.ysp.live.data.EpgRepository
import com.ysp.live.playback.NotificationChannels // 引入依赖 com.ysp.live.playback.NotificationCha...
import com.ysp.live.playback.PlaybackHealth // 引入依赖 com.ysp.live.playback.PlaybackHealth
import com.ysp.live.playback.PlaybackService // 引入依赖 com.ysp.live.playback.PlaybackService
import com.ysp.live.playback.PlaybackStatusText // 引入依赖 com.ysp.live.playback.PlaybackStatusText
import java.text.SimpleDateFormat // 引入依赖 java.text.SimpleDateFormat
import java.util.Date // 引入依赖 java.util.Date
import java.util.Locale // 引入依赖 java.util.Locale
import java.util.TimeZone // 引入依赖 java.util.TimeZone

abstract class BaseLiveActivity : Activity() { // 定义类 BaseLiveActivity
    protected abstract val tvMode: Boolean // 执行语句

    private enum class PlaybackUiState { // 定义枚举 class
        IDLE, // 执行语句
        CONNECTING, // 执行语句
        BUFFERING, // 执行语句
        PLAYING, // 执行语句
        STOPPED, // 执行语句
        ERROR, // 执行语句
    } // 结束代码块

    private val tag = "YspLive" // 声明只读变量 tag
    private val handler = Handler(Looper.getMainLooper()) // 声明只读变量 handler
    private val drawerAutoHideRunnable = Runnable { hideChannelDrawer() } // 声明只读变量 drawerAutoHideRunnable
    private val guideLoadRunnable = Runnable { // 声明只读变量 guideLoadRunnable
        pendingGuideChannel?.let { channel -> // 执行语句
            loadGuide(channel, guideLoadGeneration) // 调用 loadGuide
        } // 结束代码块
    } // 结束代码块
    private val cctvFallbackRunnable = Runnable { activateCctvFallback() } // 声明只读变量 cctvFallbackRunnable
    private val officialHealthRunnable = Runnable { pollOfficialPlayback() } // 声明只读变量 officialHealthRunnable
    private val preferences by lazy { // 声明只读变量 preferences
        getSharedPreferences("ysp_live", Context.MODE_PRIVATE) // 调用 getSharedPreferences
    } // 结束代码块

    private lateinit var rootLayout: FrameLayout // 声明可变变量 rootLayout
    private lateinit var videoStage: FrameLayout // 声明可变变量 videoStage
    private lateinit var videoWindow: FrameLayout // 声明可变变量 videoWindow
    private lateinit var videoView: View // 声明可变变量 videoView
    private lateinit var statusView: TextView // 声明可变变量 statusView
    private lateinit var loadingContent: LinearLayout // 声明可变变量 loadingContent
    private lateinit var loadingIndicator: ProgressBar // 声明可变变量 loadingIndicator
    private lateinit var loadingOverlay: FrameLayout // 声明可变变量 loadingOverlay
    private lateinit var drawer: LinearLayout // 声明可变变量 drawer
    private lateinit var drawerSeparator: View // 声明可变变量 drawerSeparator
    private lateinit var guidePane: LinearLayout // 声明可变变量 guidePane
    private lateinit var channelList: ListView // 声明可变变量 channelList
    private lateinit var channelAdapter: ChannelAdapter // 声明可变变量 channelAdapter
    private var channelListHeaderCount = 0 // 声明可变变量 channelListHeaderCount
    private lateinit var channelTopSpacer: View // 声明可变变量 channelTopSpacer
    private lateinit var channelBottomSpacer: View // 声明可变变量 channelBottomSpacer
    private lateinit var guideTitle: TextView // 声明可变变量 guideTitle
    private lateinit var guideSubtitle: TextView // 声明可变变量 guideSubtitle
    private lateinit var guideStatus: TextView // 声明可变变量 guideStatus
    private lateinit var guideList: ListView // 声明可变变量 guideList
    private lateinit var guideAdapter: EpgAdapter // 声明可变变量 guideAdapter
    private lateinit var webHost: FrameLayout // 声明可变变量 webHost
    private lateinit var authBridge: AuthWebViewBridge // 声明可变变量 authBridge

    private var channels: List<Channel> = emptyList() // 声明可变变量 channels
    private var currentChannel: Channel? = null // 声明可变变量 currentChannel
    private var pendingStream: AuthStream? = null // 声明可变变量 pendingStream
    private var qualityLadder: List<AuthQuality> = emptyList() // 声明可变变量 qualityLadder
    private var qualityIndex = -1 // 声明可变变量 qualityIndex
    private var pendingQuality: AuthQuality? = null // 声明可变变量 pendingQuality
    private var qualityRequestGeneration = 0 // 声明可变变量 qualityRequestGeneration
    private var qualityTimeoutRunnable: Runnable? = null // 声明可变变量 qualityTimeoutRunnable
    private var firstFrameTimeoutRunnable: Runnable? = null // 声明可变变量 firstFrameTimeoutRunnable
    private var lastPlaybackFailureAt = 0L // 声明可变变量 lastPlaybackFailureAt
    private var fallbackRetryRunnable: Runnable? = null // 声明可变变量 fallbackRetryRunnable
    private var fallbackRetryAttempts = 0 // 声明可变变量 fallbackRetryAttempts
    private var playback: PlaybackService? = null // 声明可变变量 playback
    private var bound = false // 声明可变变量 bound
    private var authStartedForPid: String? = null // 声明可变变量 authStartedForPid
    private var officialPlayerActive = false // 声明可变变量 officialPlayerActive
    private var lastRecoveryAt = 0L // 声明可变变量 lastRecoveryAt
    private var lastStatusMessage = "" // 声明可变变量 lastStatusMessage
    private var playbackUiState = PlaybackUiState.IDLE // 声明可变变量 playbackUiState
    private var bufferingOverlayRunnable: Runnable? = null // 声明可变变量 bufferingOverlayRunnable
    private var pendingSurface: Surface? = null // 声明可变变量 pendingSurface
    private var pendingSurfaceWidth = 0 // 声明可变变量 pendingSurfaceWidth
    private var pendingSurfaceHeight = 0 // 声明可变变量 pendingSurfaceHeight
    private var ownsPendingSurface = false // 声明可变变量 ownsPendingSurface
    private var touchTracking = false // 声明可变变量 touchTracking
    private var touchMoved = false // 声明可变变量 touchMoved
    private var touchDownX = 0f // 声明可变变量 touchDownX
    private var touchDownY = 0f // 声明可变变量 touchDownY
    private var touchDownPosition = -1 // 声明可变变量 touchDownPosition
    private var touchStartedOutsideDrawer = false // 声明可变变量 touchStartedOutsideDrawer
    private var consumeDrawerToggleUp = false // 声明可变变量 consumeDrawerToggleUp
    private var lastChannelPickPid: String? = null // 声明可变变量 lastChannelPickPid
    private var lastChannelPickAt = 0L // 声明可变变量 lastChannelPickAt
    private var pendingGuideChannel: Channel? = null // 声明可变变量 pendingGuideChannel
    private var guideLoadGeneration = 0 // 声明可变变量 guideLoadGeneration
    private var fallbackActive = false // 声明可变变量 fallbackActive
    private var channelRestricted = false
    private var fallbackAttemptedForPid: String? = null // 声明可变变量 fallbackAttemptedForPid
    private var fallbackScheduledForPid: String? = null // 声明可变变量 fallbackScheduledForPid
    private var backupUrls: List<String> = emptyList() // 声明可变变量 backupUrls
    private var backupIndex = 0 // 声明可变变量 backupIndex
    private var usingBackup = false // 声明可变变量 usingBackup
    private var backupRequestInFlight = false // 声明可变变量 backupRequestInFlight
    private var nativeLastMediaTime = -1.0 // 声明可变变量 nativeLastMediaTime
    private var avSyncUnhealthySince = 0L // 声明可变变量 avSyncUnhealthySince
    private var lastHealthProgressAt = 0L // 声明可变变量 lastHealthProgressAt
    private var lastHealthActionAt = 0L // 声明可变变量 lastHealthActionAt
    private var healthActionStage = 0 // 声明可变变量 healthActionStage
    private var officialProbeInFlight = false // 声明可变变量 officialProbeInFlight
    private var officialPlaybackStarted = false // 声明可变变量 officialPlaybackStarted
    private var officialLastMediaTime = -1.0 // 声明可变变量 officialLastMediaTime
    private var officialVideoId: String? = null // 声明可变变量 officialVideoId
    private var officialStartedAt = 0L // 声明可变变量 officialStartedAt
    private var drawerFullWidth = 0 // 声明可变变量 drawerFullWidth
    private var drawerChannelWidth = 0 // 声明可变变量 drawerChannelWidth
    private var channelRowHeight = 0 // 声明可变变量 channelRowHeight
    private var epgRowHeight = 0 // 声明可变变量 epgRowHeight
    private var safeInsetLeft = 0 // 声明可变变量 safeInsetLeft
    private var safeInsetTop = 0 // 声明可变变量 safeInsetTop
    private var safeInsetRight = 0 // 声明可变变量 safeInsetRight
    private var safeInsetBottom = 0 // 声明可变变量 safeInsetBottom
    private var lastResponsiveSignature = "" // 声明可变变量 lastResponsiveSignature
    private var videoAspectRatio = DEFAULT_VIDEO_ASPECT_RATIO // 声明可变变量 videoAspectRatio
    private var hasKnownVideoAspect = false // 声明可变变量 hasKnownVideoAspect
    private var lastVideoWindowSignature = "" // 声明可变变量 lastVideoWindowSignature

    override fun onCreate(savedInstanceState: Bundle?) { // 定义函数 onCreate
        super.onCreate(savedInstanceState) // 执行语句
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) // 执行语句
        NotificationChannels.ensure(this) // 执行语句
        requestedOrientation = if (tvMode) { // 赋值 requestedOrientation
            ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE // 执行语句
        } else { // 否则分支
            ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE // 执行语句
        } // 结束代码块
        enableDeviceOwnerKioskIfPossible() // 调用 enableDeviceOwnerKioskIfPossible

        channels = ChannelRepository.load(this) // 赋值 channels
        currentChannel = resolveInitialChannel() // 赋值 currentChannel
        buildUi() // 调用 buildUi
        hideSystemBars() // 调用 hideSystemBars
        requestNotificationPermission() // 调用 requestNotificationPermission

        Log.i( // 执行语句
            tag, // 执行语句
            "频道=${channels.size}，Rust=${NativeCore.version()}，TV=$tvMode" // 执行语句
        ) // 结束代码块
    } // 结束代码块

    override fun onConfigurationChanged(newConfig: Configuration) { // 定义函数 onConfigurationChanged
        super.onConfigurationChanged(newConfig) // 执行语句
        hideSystemBars() // 调用 hideSystemBars
        if (::rootLayout.isInitialized) { // 条件判断
            lastResponsiveSignature = "" // 赋值 lastResponsiveSignature
            ViewCompat.requestApplyInsets(rootLayout) // 执行语句
            rootLayout.post { updateResponsiveLayout(force = true) } // 赋值 rootLayout.post { upd...
        } // 结束代码块
    } // 结束代码块

    override fun onStart() { // 定义函数 onStart
        super.onStart() // 执行语句
        if (!bound) bindPlaybackService() // 条件判断
        handler.removeCallbacks(officialHealthRunnable) // 执行语句
        handler.postDelayed(officialHealthRunnable, HEALTH_POLL_INTERVAL_MS) // 执行语句
    } // 结束代码块

    override fun onStop() { // 定义函数 onStop
        handler.removeCallbacks(officialHealthRunnable) // 执行语句
        playback?.detachSurface() // 执行语句
        playback?.statusListener = null // 赋值 playback?.statusListener
        playback?.endedListener = null // 赋值 playback?.endedListener
        playback?.errorListener = null // 赋值 playback?.errorListener
        playback?.videoSizeListener = null // 赋值 playback?.videoSizeLi...
        playback?.healthListener = null // 赋值 playback?.healthListener
        if (bound) { // 条件判断
            runCatching { unbindService(serviceConnection) } // 执行语句
            bound = false // 赋值 bound
        } // 结束代码块
        playback = null // 赋值 playback
        super.onStop() // 执行语句
    } // 结束代码块

    override fun onDestroy() { // 定义函数 onDestroy
        handler.removeCallbacksAndMessages(null) // 执行语句
        if (::authBridge.isInitialized) authBridge.destroy() // 条件判断
        super.onDestroy() // 执行语句
    } // 结束代码块

    override fun onWindowFocusChanged(hasFocus: Boolean) { // 定义函数 onWindowFocusChanged
        super.onWindowFocusChanged(hasFocus) // 执行语句
        if (hasFocus) hideSystemBars() // 条件判断
    } // 结束代码块

    @Deprecated("Deprecated in Android 13+") // 注解/属性标记
    override fun onBackPressed() { // 定义函数 onBackPressed
        if (drawer.visibility == View.VISIBLE) { // 条件判断
            hideChannelDrawer() // 调用 hideChannelDrawer
        } else { // 否则分支
            moveTaskToBack(true) // 调用 moveTaskToBack
        } // 结束代码块
    } // 结束代码块

    override fun dispatchKeyEvent(event: KeyEvent): Boolean { // 定义函数 dispatchKeyEvent
        if (!::drawer.isInitialized) return super.dispatchKeyEvent(event) // 条件判断
        if (consumeDrawerToggleUp && isChannelToggleKey(event.keyCode)) { // 条件判断
            if (event.action == KeyEvent.ACTION_UP) { // 条件判断
                consumeDrawerToggleUp = false // 赋值 consumeDrawerToggleUp
            } // 结束代码块
            return true // 返回结果
        } // 结束代码块
        if (isChannelToggleKey(event.keyCode)) { // 条件判断
            if (drawer.visibility == View.VISIBLE) { // 条件判断
                if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) { // 条件判断
                    consumeDrawerToggleUp = true // 赋值 consumeDrawerToggleUp
                    if (!guideList.hasFocus()) { // 条件判断
                        val position = channelIndexFromListPosition( // 声明只读变量 position
                            channelList.selectedItemPosition // 执行语句
                        ) // 结束代码块
                        if (position >= 0) { // 条件判断
                            selectChannel(channelAdapter.getItem(position)) // 调用 selectChannel
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                return true // 返回结果
            } // 结束代码块
            if (event.action == KeyEvent.ACTION_DOWN) { // 条件判断
                if (event.repeatCount == 0) { // 条件判断
                    consumeDrawerToggleUp = true // 赋值 consumeDrawerToggleUp
                    showChannelDrawer() // 调用 showChannelDrawer
                } // 结束代码块
                return true // 返回结果
            } // 结束代码块
        } // 结束代码块
        if (drawer.visibility == View.VISIBLE) { // 条件判断
            resetDrawerAutoHide() // 调用 resetDrawerAutoHide
            if (event.action == KeyEvent.ACTION_DOWN) { // 条件判断
                when (event.keyCode) { // 分支匹配
                    KeyEvent.KEYCODE_DPAD_UP -> { // 执行语句
                        if (!guideList.hasFocus()) { // 条件判断
                            moveChannelSelection(-1) // 调用 moveChannelSelection
                            return true // 返回结果
                        } // 结束代码块
                    } // 结束代码块
                    KeyEvent.KEYCODE_DPAD_DOWN -> { // 执行语句
                        if (!guideList.hasFocus()) { // 条件判断
                            moveChannelSelection(1) // 调用 moveChannelSelection
                            return true // 返回结果
                        } // 结束代码块
                    } // 结束代码块
                    KeyEvent.KEYCODE_DPAD_RIGHT -> { // 执行语句
                        if (guideList.visibility == View.VISIBLE) { // 条件判断
                            guideList.requestFocus() // 执行语句
                            return true // 返回结果
                        } // 结束代码块
                    } // 结束代码块
                    KeyEvent.KEYCODE_DPAD_LEFT -> { // 执行语句
                        if (guideList.hasFocus()) { // 条件判断
                            channelList.requestFocus() // 执行语句
                            return true // 返回结果
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        return super.dispatchKeyEvent(event) // 返回结果
    } // 结束代码块

    override fun dispatchTouchEvent(event: MotionEvent): Boolean { // 定义函数 dispatchTouchEvent
        if (!::drawer.isInitialized) return super.dispatchTouchEvent(event) // 条件判断
        if (drawer.visibility == View.VISIBLE) { // 条件判断
            when (event.actionMasked) { // 分支匹配
                MotionEvent.ACTION_DOWN -> { // 执行语句
                    resetDrawerAutoHide() // 调用 resetDrawerAutoHide
                    touchTracking = true // 赋值 touchTracking
                    touchMoved = false // 赋值 touchMoved
                    touchDownX = event.rawX // 赋值 touchDownX
                    touchDownY = event.rawY // 赋值 touchDownY
                    touchDownPosition = channelPositionAt(event) // 赋值 touchDownPosition
                    touchStartedOutsideDrawer = !isInsideDrawer(event) // 赋值 touchStartedOutsideDr...
                    if (touchStartedOutsideDrawer) return true // 条件判断
                } // 结束代码块
                MotionEvent.ACTION_POINTER_DOWN -> { // 执行语句
                    touchMoved = true // 赋值 touchMoved
                    if (touchStartedOutsideDrawer) return true // 条件判断
                } // 结束代码块
                MotionEvent.ACTION_MOVE -> { // 执行语句
                    if (touchTracking && !touchMoved) { // 条件判断
                        val dx = event.rawX - touchDownX // 声明只读变量 dx
                        val dy = event.rawY - touchDownY // 声明只读变量 dy
                        touchMoved = (dx * dx + dy * dy) > // 赋值 touchMoved
                            dp(TAP_SLOP_DP) * dp(TAP_SLOP_DP) // 调用 dp
                    } // 结束代码块
                    if (touchStartedOutsideDrawer) return true // 条件判断
                } // 结束代码块
                MotionEvent.ACTION_CANCEL -> { // 执行语句
                    val wasOutside = touchStartedOutsideDrawer // 声明只读变量 wasOutside
                    touchTracking = false // 赋值 touchTracking
                    touchMoved = false // 赋值 touchMoved
                    touchDownPosition = -1 // 赋值 touchDownPosition
                    touchStartedOutsideDrawer = false // 赋值 touchStartedOutsideDr...
                    if (wasOutside) return true // 条件判断
                } // 结束代码块
                MotionEvent.ACTION_UP -> { // 执行语句
                    val position = touchDownPosition // 声明只读变量 position
                    val upPosition = channelPositionAt(event) // 声明只读变量 upPosition
                    val wasOutside = touchStartedOutsideDrawer // 声明只读变量 wasOutside
                    val shouldSelect = // 声明只读变量 shouldSelect
                        touchTracking && // 执行语句
                            !touchMoved && // 执行语句
                            position >= 0 && // 执行语句
                            position == upPosition // 执行语句
                    val shouldDismiss = // 声明只读变量 shouldDismiss
                        wasOutside && // 执行语句
                            touchTracking && // 执行语句
                            !touchMoved && // 执行语句
                            !isInsideDrawer(event) // 执行语句
                    touchTracking = false // 赋值 touchTracking
                    touchMoved = false // 赋值 touchMoved
                    touchDownPosition = -1 // 赋值 touchDownPosition
                    touchStartedOutsideDrawer = false // 赋值 touchStartedOutsideDr...
                    if (wasOutside) { // 条件判断
                        if (shouldDismiss) dismissDrawerStep() // 条件判断
                        return true // 返回结果
                    } // 结束代码块
                    val handled = super.dispatchTouchEvent(event) // 声明只读变量 handled
                    if (shouldSelect) { // 条件判断
                        selectChannel(channelAdapter.getItem(position)) // 调用 selectChannel
                    } // 结束代码块
                    return handled // 返回结果
                } // 结束代码块
            } // 结束代码块
            return super.dispatchTouchEvent(event) // 返回结果
        } // 结束代码块

        when (event.actionMasked) { // 分支匹配
            MotionEvent.ACTION_DOWN -> { // 执行语句
                touchTracking = true // 赋值 touchTracking
                touchMoved = false // 赋值 touchMoved
                touchDownX = event.rawX // 赋值 touchDownX
                touchDownY = event.rawY // 赋值 touchDownY
            } // 结束代码块
            MotionEvent.ACTION_POINTER_DOWN -> touchMoved = true // 赋值 MotionEvent.ACTION_PO...
            MotionEvent.ACTION_MOVE -> { // 执行语句
                if (touchTracking && !touchMoved) { // 条件判断
                    val dx = event.rawX - touchDownX // 声明只读变量 dx
                    val dy = event.rawY - touchDownY // 声明只读变量 dy
                    touchMoved = (dx * dx + dy * dy) > // 赋值 touchMoved
                        dp(TAP_SLOP_DP) * dp(TAP_SLOP_DP) // 调用 dp
                } // 结束代码块
            } // 结束代码块
            MotionEvent.ACTION_CANCEL -> { // 执行语句
                touchTracking = false // 赋值 touchTracking
                touchMoved = false // 赋值 touchMoved
            } // 结束代码块
            MotionEvent.ACTION_UP -> { // 执行语句
                val shouldShow = touchTracking && !touchMoved // 声明只读变量 shouldShow
                touchTracking = false // 赋值 touchTracking
                touchMoved = false // 赋值 touchMoved
                val handled = super.dispatchTouchEvent(event) // 声明只读变量 handled
                if (shouldShow) showChannelDrawer() // 条件判断
                return handled // 返回结果
            } // 结束代码块
        } // 结束代码块
        return super.dispatchTouchEvent(event) // 返回结果
    } // 结束代码块

    private fun isInsideDrawer(event: MotionEvent): Boolean { // 定义函数 isInsideDrawer
        if (!::drawer.isInitialized || drawer.visibility != View.VISIBLE) return false // 条件判断
        val location = IntArray(2) // 声明只读变量 location
        drawer.getLocationOnScreen(location) // 执行语句
        return event.rawX >= location[0] && // 返回结果
            event.rawX < location[0] + drawer.width && // 执行语句
            event.rawY >= location[1] && // 执行语句
            event.rawY < location[1] + drawer.height // 执行语句
    } // 结束代码块

    private fun channelPositionAt(event: MotionEvent): Int { // 定义函数 channelPositionAt
        if (!::channelList.isInitialized) return -1 // 条件判断
        val location = IntArray(2) // 声明只读变量 location
        channelList.getLocationOnScreen(location) // 执行语句
        val x = (event.rawX - location[0]).toInt() // 声明只读变量 x
        val y = (event.rawY - location[1]).toInt() // 声明只读变量 y
        if (x !in 0 until channelList.width || y !in 0 until channelList.height) { // 条件判断
            return -1 // 返回结果
        } // 结束代码块
        return channelIndexFromListPosition(channelList.pointToPosition(x, y)) // 返回结果
    } // 结束代码块

    private fun channelIndexFromListPosition(position: Int): Int { // 定义函数 channelIndexFromListPosition
        val index = position - channelListHeaderCount // 声明只读变量 index
        return if (index in channels.indices) index else -1 // 返回结果
    } // 结束代码块

    private fun listPositionForChannel(position: Int): Int = // 定义函数 listPositionForChannel
        position + channelListHeaderCount // 执行语句

    private fun buildUi() { // 定义函数 buildUi
        val root = FrameLayout(this).apply { // 声明只读变量 root
            setBackgroundColor(Color.BLACK) // 调用 setBackgroundColor
            clipChildren = true // 赋值 clipChildren
        } // 结束代码块
        rootLayout = root // 赋值 rootLayout

        val content = LinearLayout(this).apply { // 声明只读变量 content
            orientation = LinearLayout.VERTICAL // 赋值 orientation
            setBackgroundColor(Color.BLACK) // 调用 setBackgroundColor
            clipChildren = true // 赋值 clipChildren
            clipToPadding = true // 赋值 clipToPadding
        } // 结束代码块
        root.addView( // 执行语句
            content, // 执行语句
            FrameLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            ), // 结束代码块
        ) // 结束代码块

        videoStage = FrameLayout(this).apply { // 赋值 videoStage
            setBackgroundColor(Color.BLACK) // 调用 setBackgroundColor
            clipChildren = true // 赋值 clipChildren
            clipToPadding = true // 赋值 clipToPadding
        } // 结束代码块
        content.addView( // 执行语句
            videoStage, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                0, // 执行语句
                1f, // 执行语句
            ), // 结束代码块
        ) // 结束代码块
        videoWindow = FrameLayout(this).apply { // 赋值 videoWindow
            setBackgroundColor(Color.BLACK) // 调用 setBackgroundColor
            clipChildren = true // 赋值 clipChildren
            clipToPadding = true // 赋值 clipToPadding
        } // 结束代码块
        videoStage.addView( // 执行语句
            videoWindow, // 执行语句
            FrameLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                Gravity.CENTER, // 执行语句
            ), // 结束代码块
        ) // 结束代码块
        videoView = createVideoView() // 赋值 videoView
        videoWindow.addView(videoView) // 执行语句
        videoView.addOnLayoutChangeListener { view, _, _, _, _, _, _, _, _ -> // 执行语句
            view.post { resizeVideoSurfaceToView() } // 执行语句
        } // 结束代码块
        videoStage.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> // 执行语句
            updatePlaybackWindow() // 调用 updatePlaybackWindow
        } // 结束代码块

        loadingOverlay = FrameLayout(this).apply { // 赋值 loadingOverlay
            setBackgroundColor(0xFF0B0B0B.toInt()) // 调用 setBackgroundColor
            isClickable = true // 赋值 isClickable
            isFocusable = false // 赋值 isFocusable
            visibility = View.GONE // 赋值 visibility
        } // 结束代码块
        loadingContent = LinearLayout(this).apply { // 赋值 loadingContent
            orientation = LinearLayout.VERTICAL // 赋值 orientation
            gravity = Gravity.CENTER_HORIZONTAL // 赋值 gravity
            setPadding(dp(24), dp(20), dp(24), dp(20)) // 调用 setPadding
        } // 结束代码块
        loadingIndicator = ProgressBar(this).apply { // 赋值 loadingIndicator
            indeterminateTintList = ColorStateList.valueOf(0xFF42A5F5.toInt()) // 赋值 indeterminateTintList
        } // 结束代码块
        loadingContent.addView( // 执行语句
            loadingIndicator, // 执行语句
            LinearLayout.LayoutParams(dp(40), dp(40)).apply { // 执行语句
                gravity = Gravity.CENTER_HORIZONTAL // 赋值 gravity
            }, // 结束代码块
        ) // 结束代码块
        statusView = TextView(this).apply { // 赋值 statusView
            setTextColor(0xFFE8F2FF.toInt()) // 调用 setTextColor
            setTextSize(TypedValue.COMPLEX_UNIT_SP, if (tvMode) 18f else 14f) // 调用 setTextSize
            maxLines = 2 // 赋值 maxLines
            ellipsize = TextUtils.TruncateAt.END // 赋值 ellipsize
            setMaxWidth(dp(if (tvMode) 700 else 520)) // 调用 setMaxWidth
            gravity = Gravity.CENTER // 赋值 gravity
            isFocusable = false // 赋值 isFocusable
            isClickable = false // 赋值 isClickable
        } // 结束代码块
        loadingContent.addView( // 执行语句
            statusView, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.WRAP_CONTENT, // 执行语句
                ViewGroup.LayoutParams.WRAP_CONTENT, // 执行语句
            ).apply { topMargin = dp(16) }, // 赋值 ).apply { topMargin
        ) // 结束代码块
        loadingOverlay.addView( // 执行语句
            loadingContent, // 执行语句
            FrameLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.WRAP_CONTENT, // 执行语句
                ViewGroup.LayoutParams.WRAP_CONTENT, // 执行语句
                Gravity.CENTER, // 执行语句
            ), // 结束代码块
        ) // 结束代码块
        videoStage.addView( // 执行语句
            loadingOverlay, // 执行语句
            FrameLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            ), // 结束代码块
        ) // 结束代码块

        drawer = LinearLayout(this).apply { // 赋值 drawer
            orientation = LinearLayout.HORIZONTAL // 赋值 orientation
            setBackgroundColor(0xF20B0B0B.toInt()) // 调用 setBackgroundColor
            visibility = View.GONE // 赋值 visibility
        } // 结束代码块

        channelAdapter = ChannelAdapter(channels, tvMode, ::selectChannel) // 赋值 channelAdapter
        channelList = ListView(this).apply { // 赋值 channelList
            channelTopSpacer = createListSpacer() // 赋值 channelTopSpacer
            channelBottomSpacer = createListSpacer() // 赋值 channelBottomSpacer
            addHeaderView(channelTopSpacer, null, false) // 调用 addHeaderView
            addFooterView(channelBottomSpacer, null, false) // 调用 addFooterView
            adapter = channelAdapter // 赋值 adapter
            divider = null // 赋值 divider
            dividerHeight = 0 // 赋值 dividerHeight
            setBackgroundColor(Color.TRANSPARENT) // 调用 setBackgroundColor
            setPadding(0, dp(8), 0, dp(16)) // 调用 setPadding
            isFocusable = true // 赋值 isFocusable
            isFocusableInTouchMode = true // 赋值 isFocusableInTouchMode
            setOnItemSelectedListener(object : android.widget.AdapterView.OnItemSelectedListener { // 调用 setOnItemSelectedListener
                override fun onItemSelected( // 定义函数 onItemSelected
                    parent: android.widget.AdapterView<*>?, // 执行语句
                    view: View?, // 执行语句
                    position: Int, // 执行语句
                    id: Long, // 执行语句
                ) { // 执行语句
                    resetDrawerAutoHide() // 调用 resetDrawerAutoHide
                    val channelPosition = channelIndexFromListPosition(position) // 声明只读变量 channelPosition
                    channels.getOrNull(channelPosition)?.let(::scheduleGuideLoad) // 执行语句
                } // 结束代码块

                override fun onNothingSelected(parent: android.widget.AdapterView<*>?) = Unit // 定义函数 onNothingSelected
            }) // 结束代码块
            setOnKeyListener { _, keyCode, event -> // 执行语句
                resetDrawerAutoHide() // 调用 resetDrawerAutoHide
                if ( // 条件判断
                    event.action == KeyEvent.ACTION_DOWN && // 执行语句
                    keyCode == KeyEvent.KEYCODE_DPAD_RIGHT && // 执行语句
                    guideList.visibility == View.VISIBLE // 执行语句
                ) { // 执行语句
                    guideList.requestFocus() // 执行语句
                    true // 执行语句
                } else { // 否则分支
                    false // 执行语句
                } // 结束代码块
            } // 结束代码块
            setOnScrollListener(object : AbsListView.OnScrollListener { // 调用 setOnScrollListener
                override fun onScrollStateChanged(view: AbsListView?, scrollState: Int) { // 定义函数 onScrollStateChanged
                    resetDrawerAutoHide() // 调用 resetDrawerAutoHide
                } // 结束代码块

                override fun onScroll( // 定义函数 onScroll
                    view: AbsListView?, // 执行语句
                    firstVisibleItem: Int, // 执行语句
                    visibleItemCount: Int, // 执行语句
                    totalItemCount: Int, // 执行语句
                ) = Unit // 赋值 )
            }) // 结束代码块
        } // 结束代码块
        channelListHeaderCount = channelList.headerViewsCount // 赋值 channelListHeaderCount

        guideAdapter = EpgAdapter(tvMode) // 赋值 guideAdapter
        guideTitle = TextView(this).apply { // 赋值 guideTitle
            text = getString(R.string.guide_title_today) // 赋值 text
            setTextColor(0xFF90CAF9.toInt()) // 调用 setTextColor
            setTextSize(TypedValue.COMPLEX_UNIT_SP, if (tvMode) 16f else 13f) // 调用 setTextSize
            isFocusable = false // 赋值 isFocusable
        } // 结束代码块
        guideSubtitle = TextView(this).apply { // 赋值 guideSubtitle
            text = currentChannel?.name.orEmpty() // 赋值 text
            setTextColor(Color.WHITE) // 调用 setTextColor
            setTypeface(Typeface.DEFAULT_BOLD) // 调用 setTypeface
            setTextSize(TypedValue.COMPLEX_UNIT_SP, if (tvMode) 22f else 18f) // 调用 setTextSize
            maxLines = 1 // 赋值 maxLines
            ellipsize = TextUtils.TruncateAt.END // 赋值 ellipsize
            isFocusable = false // 赋值 isFocusable
        } // 结束代码块
        guideStatus = TextView(this).apply { // 赋值 guideStatus
            text = getString(R.string.guide_loading) // 赋值 text
            setTextColor(0xFFB0BEC5.toInt()) // 调用 setTextColor
            setTextSize(TypedValue.COMPLEX_UNIT_SP, if (tvMode) 17f else 14f) // 调用 setTextSize
            gravity = Gravity.CENTER // 赋值 gravity
            isClickable = true // 赋值 isClickable
            isFocusable = false // 赋值 isFocusable
            setPadding(dp(8), dp(24), dp(8), dp(24)) // 调用 setPadding
            setOnClickListener { // 执行语句
                val channel = pendingGuideChannel ?: return@setOnClickListener // 声明只读变量 channel
                guideLoadGeneration += 1 // 执行语句
                showGuideLoading(channel) // 调用 showGuideLoading
                loadGuide(channel, guideLoadGeneration) // 调用 loadGuide
            } // 结束代码块
        } // 结束代码块
        guideList = ListView(this).apply { // 赋值 guideList
            adapter = guideAdapter // 赋值 adapter
            divider = ColorDrawable(0x18FFFFFF) // 赋值 divider
            dividerHeight = dp(1) // 赋值 dividerHeight
            setBackgroundColor(Color.TRANSPARENT) // 调用 setBackgroundColor
            selector = ColorDrawable(Color.TRANSPARENT) // 赋值 selector
            setPadding(0, dp(6), 0, dp(8)) // 调用 setPadding
            isFocusable = true // 赋值 isFocusable
            isFocusableInTouchMode = true // 赋值 isFocusableInTouchMode
            visibility = View.GONE // 赋值 visibility
            setOnKeyListener { _, keyCode, event -> // 执行语句
                resetDrawerAutoHide() // 调用 resetDrawerAutoHide
                if ( // 条件判断
                    event.action == KeyEvent.ACTION_DOWN && // 执行语句
                    keyCode == KeyEvent.KEYCODE_DPAD_LEFT // 执行语句
                ) { // 执行语句
                    channelList.requestFocus() // 执行语句
                    true // 执行语句
                } else { // 否则分支
                    false // 执行语句
                } // 结束代码块
            } // 结束代码块
            setOnScrollListener(object : AbsListView.OnScrollListener { // 调用 setOnScrollListener
                override fun onScrollStateChanged(view: AbsListView?, scrollState: Int) { // 定义函数 onScrollStateChanged
                    resetDrawerAutoHide() // 调用 resetDrawerAutoHide
                } // 结束代码块

                override fun onScroll( // 定义函数 onScroll
                    view: AbsListView?, // 执行语句
                    firstVisibleItem: Int, // 执行语句
                    visibleItemCount: Int, // 执行语句
                    totalItemCount: Int, // 执行语句
                ) = Unit // 赋值 )
            }) // 结束代码块
        } // 结束代码块

        guidePane = LinearLayout(this).apply { // 赋值 guidePane
            orientation = LinearLayout.VERTICAL // 赋值 orientation
            setBackgroundColor(0xF2161616.toInt()) // 调用 setBackgroundColor
            setPadding(dp(14), dp(12), dp(14), dp(10)) // 调用 setPadding
        } // 结束代码块
        guidePane.addView( // 执行语句
            guideTitle, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.WRAP_CONTENT, // 执行语句
            ), // 结束代码块
        ) // 结束代码块
        guidePane.addView( // 执行语句
            guideSubtitle, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.WRAP_CONTENT, // 执行语句
            ).apply { topMargin = dp(3) }, // 赋值 ).apply { topMargin
        ) // 结束代码块
        guidePane.addView( // 执行语句
            guideStatus, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.WRAP_CONTENT, // 执行语句
            ).apply { topMargin = dp(10) }, // 赋值 ).apply { topMargin
        ) // 结束代码块
        guidePane.addView( // 执行语句
            guideList, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                0, // 执行语句
                1f, // 执行语句
            ), // 结束代码块
        ) // 结束代码块

        val initialWidth = maxOf( // 声明只读变量 initialWidth
            resources.displayMetrics.widthPixels, // 执行语句
            resources.displayMetrics.heightPixels, // 执行语句
        ) // 结束代码块
        drawerFullWidth = (initialWidth * if (tvMode) 0.74f else 0.80f).toInt() // 赋值 drawerFullWidth
        drawerChannelWidth = (drawerFullWidth * if (tvMode) 0.42f else 0.36f).toInt() // 赋值 drawerChannelWidth
        drawer.addView( // 执行语句
            channelList, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                drawerChannelWidth, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            ), // 结束代码块
        ) // 结束代码块
        drawerSeparator = View(this).apply { setBackgroundColor(0x33FFFFFF) } // 赋值 drawerSeparator
        drawer.addView( // 执行语句
            drawerSeparator, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                dp(1), // 调用 dp
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            ), // 结束代码块
        ) // 结束代码块
        drawer.addView( // 执行语句
            guidePane, // 执行语句
            LinearLayout.LayoutParams( // 执行语句
                0, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                1f, // 执行语句
            ), // 结束代码块
        ) // 结束代码块
        videoStage.addView( // 执行语句
            drawer, // 执行语句
            FrameLayout.LayoutParams( // 执行语句
                drawerFullWidth, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                Gravity.START, // 执行语句
            ), // 结束代码块
        ) // 结束代码块

        webHost = FrameLayout(this).apply { // 赋值 webHost
            isFocusable = false // 赋值 isFocusable
            isClickable = false // 赋值 isClickable
            clipChildren = true // 赋值 clipChildren
        } // 结束代码块
        videoWindow.addView( // 执行语句
            webHost, // 执行语句
            FrameLayout.LayoutParams(1, 1, Gravity.END or Gravity.BOTTOM), // 执行语句
        ) // 结束代码块
        ViewCompat.setOnApplyWindowInsetsListener(root) { _, insets -> // 执行语句
            val cutout = insets.getInsets(WindowInsetsCompat.Type.displayCutout()) // 声明只读变量 cutout
            val changed = // 声明只读变量 changed
                safeInsetLeft != cutout.left || // 执行语句
                    safeInsetTop != cutout.top || // 执行语句
                    safeInsetRight != cutout.right || // 执行语句
                    safeInsetBottom != cutout.bottom // 执行语句
            safeInsetLeft = cutout.left // 赋值 safeInsetLeft
            safeInsetTop = cutout.top // 赋值 safeInsetTop
            safeInsetRight = cutout.right // 赋值 safeInsetRight
            safeInsetBottom = cutout.bottom // 赋值 safeInsetBottom
            if (changed) { // 条件判断
                handler.post { updateResponsiveLayout(force = true) } // 赋值 handler.post { update...
            } // 结束代码块
            insets // 执行语句
        } // 结束代码块

        setContentView(root) // 调用 setContentView
        root.addOnLayoutChangeListener { _, left, top, right, bottom, oldLeft, oldTop, oldRight, oldBottom -> // 执行语句
            if ( // 条件判断
                right - left != oldRight - oldLeft || // 执行语句
                bottom - top != oldBottom - oldTop // 执行语句
            ) { // 执行语句
                updateResponsiveLayout() // 调用 updateResponsiveLayout
            } // 结束代码块
        } // 结束代码块
        ViewCompat.requestApplyInsets(root) // 执行语句
        root.post { updateResponsiveLayout(force = true) } // 赋值 root.post { updateRes...
        authBridge = AuthWebViewBridge( // 赋值 authBridge
            activity = this, // 赋值 activity
            container = webHost, // 赋值 container
            onStream = ::onAuthStream, // 赋值 onStream
            onStatus = ::setStatus, // 赋值 onStatus
            onPlaybackError = ::onOfficialPlaybackError, // 赋值 onPlaybackError
            onVideoSize = { width, height -> // 赋值 onVideoSize
                if (officialPlayerActive) { // 条件判断
                    onPlaybackVideoSize(width, height) // 调用 onPlaybackVideoSize
                } // 结束代码块
            }, // 结束代码块
        ) // 结束代码块

        currentChannel?.let { selected -> // 执行语句
            channelAdapter.setSelectedPid(selected.pid) // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun createListSpacer(): View = View(this).apply { // 定义函数 createListSpacer
        isFocusable = false // 赋值 isFocusable
        isClickable = false // 赋值 isClickable
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO // 赋值 importantForAccessibi...
        layoutParams = AbsListView.LayoutParams( // 赋值 layoutParams
            ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            0, // 执行语句
        ) // 结束代码块
    } // 结束代码块

    /**
     * Recompute all size-dependent parts from the current window rather than the
     * physical display. This is what makes split-screen, unfolding and display
     * scaling work without recreating playback.
     */
    private fun updateResponsiveLayout(force: Boolean = false) { // 定义函数 updateResponsiveLayout
        if ( // 条件判断
            !::rootLayout.isInitialized || // 执行语句
            !::drawer.isInitialized || // 执行语句
            !::channelList.isInitialized || // 执行语句
            !::channelAdapter.isInitialized || // 执行语句
            !::guideAdapter.isInitialized // 执行语句
        ) { // 执行语句
            return // 返回结果
        } // 结束代码块
        val windowWidth = rootLayout.width // 声明只读变量 windowWidth
        val windowHeight = rootLayout.height // 声明只读变量 windowHeight
        if (windowWidth <= 0 || windowHeight <= 0) return // 条件判断

        val configuration = resources.configuration // 声明只读变量 configuration
        val density = resources.displayMetrics.density.takeIf { it > 0f } ?: return // 声明只读变量 density
        val signature = buildString { // 声明只读变量 signature
            append(windowWidth) // 调用 append
            append(':') // 调用 append
            append(windowHeight) // 调用 append
            append(':') // 调用 append
            append(safeInsetLeft) // 调用 append
            append(':') // 调用 append
            append(safeInsetTop) // 调用 append
            append(':') // 调用 append
            append(safeInsetRight) // 调用 append
            append(':') // 调用 append
            append(safeInsetBottom) // 调用 append
            append(':') // 调用 append
            append(configuration.densityDpi) // 调用 append
            append(':') // 调用 append
            append(configuration.fontScale) // 调用 append
        } // 结束代码块
        if (!force && signature == lastResponsiveSignature) return // 条件判断
        lastResponsiveSignature = signature // 赋值 lastResponsiveSignature

        val contentWidth = (windowWidth - safeInsetLeft - safeInsetRight) // 声明只读变量 contentWidth
            .coerceAtLeast(1) // 执行语句
        val contentHeight = (windowHeight - safeInsetTop - safeInsetBottom) // 声明只读变量 contentHeight
            .coerceAtLeast(1) // 执行语句
        val widthDp = contentWidth / density // 声明只读变量 widthDp
        val maxPanelWidthDp = if (tvMode) 1100f else 820f // 声明只读变量 maxPanelWidthDp
        val minVideoWidthDp = if (tvMode) 220f else 200f // 声明只读变量 minVideoWidthDp
        val panelFraction = if (tvMode) 0.78f else 0.80f // 声明只读变量 panelFraction
        val fullWidthDp = if (widthDp < 600f) { // 声明只读变量 fullWidthDp
            widthDp // 执行语句
        } else { // 否则分支
            minOf( // 调用 minOf
                widthDp * panelFraction, // 执行语句
                maxPanelWidthDp, // 执行语句
                widthDp - minVideoWidthDp, // 执行语句
            ) // 结束代码块
        } // 结束代码块
        val fullWidthPx = (fullWidthDp * density).toInt().coerceIn(1, contentWidth) // 声明只读变量 fullWidthPx

        val separatorWidth = dp(1) // 声明只读变量 separatorWidth
        val minGuideWidth = minOf(dp(168), contentWidth / 3) // 声明只读变量 minGuideWidth
        val maxChannelWidth = ( // 声明只读变量 maxChannelWidth
            fullWidthPx - minGuideWidth - separatorWidth // 执行语句
            ).coerceAtLeast(1) // 执行语句
        val channelTarget = when { // 声明只读变量 channelTarget
            tvMode -> fullWidthPx * 0.38f // 执行语句
            else -> fullWidthPx * 0.34f // 否则分支
        } // 结束代码块
        val channelFloor = minOf(dp(if (tvMode) 224 else 188), maxChannelWidth) // 声明只读变量 channelFloor
        val channelCeiling = minOf( // 声明只读变量 channelCeiling
            maxChannelWidth, // 执行语句
            dp(if (tvMode) 340 else 300), // 调用 dp
        ) // 结束代码块
        val channelWidthPx = channelTarget.toInt() // 声明只读变量 channelWidthPx
            .coerceIn(channelFloor, channelCeiling) // 执行语句

        channelRowHeight = textAwareRowHeightPx( // 赋值 channelRowHeight
            baseDp = if (tvMode) 58 else 48, // 赋值 baseDp
            textSp = if (tvMode) 20f else 16f, // 赋值 textSp
        ) // 结束代码块
        epgRowHeight = textAwareRowHeightPx( // 赋值 epgRowHeight
            baseDp = if (tvMode) 52 else 42, // 赋值 baseDp
            textSp = if (tvMode) 18f else 14f, // 赋值 textSp
        ) // 结束代码块

        drawerFullWidth = fullWidthPx // 赋值 drawerFullWidth
        drawerChannelWidth = channelWidthPx // 赋值 drawerChannelWidth
        Log.i( // 执行语句
            tag, // 执行语句
            "响应式布局[ResponsiveLayout]: 窗口=${widthDp.toInt()}x" + // 执行语句
                "${(contentHeight / density).toInt()}dp，面板=" + // 执行语句
                "${(drawerFullWidth / density).toInt()}dp，频道列=" + // 执行语句
                "${(drawerChannelWidth / density).toInt()}dp，行高=" + // 执行语句
                "${(channelRowHeight / density).toInt()}dp，安全区=" + // 执行语句
                "$safeInsetLeft/$safeInsetTop/$safeInsetRight/$safeInsetBottom", // 执行语句
        ) // 结束代码块
        drawer.setPadding( // 执行语句
            safeInsetLeft, // 执行语句
            safeInsetTop, // 执行语句
            safeInsetRight, // 执行语句
            safeInsetBottom, // 执行语句
        ) // 结束代码块
        channelAdapter.setRowHeightPx(channelRowHeight) // 执行语句
        guideAdapter.setRowHeightPx(epgRowHeight) // 执行语句

        (channelList.layoutParams as? LinearLayout.LayoutParams)?.let { params -> // 执行语句
            if (params.width != channelWidthPx) { // 条件判断
                params.width = channelWidthPx // 赋值 params.width
                channelList.layoutParams = params // 赋值 channelList.layoutParams
            } // 结束代码块
        } // 结束代码块
        applyDrawerWidth() // 调用 applyDrawerWidth

        val listVerticalPadding = channelList.paddingTop + channelList.paddingBottom // 声明只读变量 listVerticalPadding
        val centerInset = ( // 声明只读变量 centerInset
            (contentHeight - listVerticalPadding - channelRowHeight) / 2 // 执行语句
            ).coerceAtLeast(0) // 执行语句
        setSpacerHeight(channelTopSpacer, centerInset) // 调用 setSpacerHeight
        setSpacerHeight(channelBottomSpacer, centerInset) // 调用 setSpacerHeight

        loadingContent.setPadding( // 执行语句
            dp(24) + safeInsetLeft, // 调用 dp
            dp(20) + safeInsetTop, // 调用 dp
            dp(24) + safeInsetRight, // 调用 dp
            dp(20) + safeInsetBottom, // 调用 dp
        ) // 结束代码块
        statusView.maxWidth = minOf( // 赋值 statusView.maxWidth
            dp(if (tvMode) 700 else 520), // 调用 dp
            (contentWidth - dp(64)).coerceAtLeast(dp(160)), // 执行语句
        ) // 结束代码块

        if (drawer.visibility == View.VISIBLE) { // 条件判断
            val selected = channels.indexOfFirst { it.pid == currentChannel?.pid } // 声明只读变量 selected
            if (selected >= 0) { // 条件判断
                channelList.post { centerChannelSelection(selected) } // 执行语句
            } // 结束代码块
        } // 结束代码块
        updatePlaybackWindow() // 调用 updatePlaybackWindow
        videoView.post { resizeVideoSurfaceToView() } // 执行语句
    } // 结束代码块

    private fun applyDrawerWidth(guideVisible: Boolean? = null) { // 定义函数 applyDrawerWidth
        if (!::drawer.isInitialized) return // 条件判断
        val showGuide = guideVisible ?: ( // 声明只读变量 showGuide
            ::guidePane.isInitialized && guidePane.visibility == View.VISIBLE // 执行语句
            ) // 结束代码块
        val contentWidth = if (showGuide) drawerFullWidth else drawerChannelWidth // 声明只读变量 contentWidth
        val params = drawer.layoutParams as? FrameLayout.LayoutParams ?: return // 声明只读变量 params
        val width = ( // 声明只读变量 width
            contentWidth + safeInsetLeft + safeInsetRight // 执行语句
            ).coerceAtLeast(1) // 执行语句
        if (params.width != width) { // 条件判断
            params.width = width // 赋值 params.width
            drawer.layoutParams = params // 赋值 drawer.layoutParams
        } // 结束代码块
    } // 结束代码块

    private fun setSpacerHeight(spacer: View, height: Int) { // 定义函数 setSpacerHeight
        val params = spacer.layoutParams as? AbsListView.LayoutParams ?: return // 声明只读变量 params
        if (params.height == height) return // 条件判断
        params.height = height // 赋值 params.height
        spacer.layoutParams = params // 赋值 spacer.layoutParams
    } // 结束代码块

    private fun textAwareRowHeightPx(baseDp: Int, textSp: Float): Int { // 定义函数 textAwareRowHeightPx
        val textHeight = TypedValue.applyDimension( // 声明只读变量 textHeight
            TypedValue.COMPLEX_UNIT_SP, // 执行语句
            textSp, // 执行语句
            resources.displayMetrics, // 执行语句
        ).toInt() // 执行语句
        return maxOf(dp(baseDp), textHeight + dp(22)) // 返回结果
    } // 结束代码块

    private fun updatePlaybackWindow(force: Boolean = false) { // 定义函数 updatePlaybackWindow
        if (!::videoStage.isInitialized || !::videoWindow.isInitialized) return // 条件判断
        val stageWidth = videoStage.width // 声明只读变量 stageWidth
        val stageHeight = videoStage.height // 声明只读变量 stageHeight
        if (stageWidth <= 0 || stageHeight <= 0) return // 条件判断

        val ratio = videoAspectRatio.takeIf { // 声明只读变量 ratio
            it.isFinite() && it in MIN_VIDEO_ASPECT_RATIO..MAX_VIDEO_ASPECT_RATIO // 执行语句
        } ?: DEFAULT_VIDEO_ASPECT_RATIO // 执行语句
        val safeLeft = safeInsetLeft.coerceIn(0, stageWidth - 1) // 声明只读变量 safeLeft
        val safeTop = safeInsetTop.coerceIn(0, stageHeight - 1) // 声明只读变量 safeTop
        val safeRight = safeInsetRight.coerceIn(0, stageWidth - safeLeft - 1) // 声明只读变量 safeRight
        val safeBottom = safeInsetBottom.coerceIn(0, stageHeight - safeTop - 1) // 声明只读变量 safeBottom
        val safeWidth = (stageWidth - safeLeft - safeRight).coerceAtLeast(1) // 声明只读变量 safeWidth
        val safeHeight = (stageHeight - safeTop - safeBottom).coerceAtLeast(1) // 声明只读变量 safeHeight

        val targetWidth: Int // 声明只读变量 targetWidth
        val targetHeight: Int // 声明只读变量 targetHeight
        if (safeWidth.toFloat() / safeHeight <= ratio) { // 条件判断
            targetWidth = safeWidth // 赋值 targetWidth
            targetHeight = (safeWidth / ratio).toInt().coerceIn(1, safeHeight) // 赋值 targetHeight
        } else { // 否则分支
            targetHeight = safeHeight // 赋值 targetHeight
            targetWidth = (safeHeight * ratio).toInt().coerceIn(1, safeWidth) // 赋值 targetWidth
        } // 结束代码块
        val left = safeLeft + (safeWidth - targetWidth) / 2 // 声明只读变量 left
        val top = safeTop + (safeHeight - targetHeight) / 2 // 声明只读变量 top
        val signature = buildString { // 声明只读变量 signature
            append(stageWidth) // 调用 append
            append(':') // 调用 append
            append(stageHeight) // 调用 append
            append(':') // 调用 append
            append(targetWidth) // 调用 append
            append(':') // 调用 append
            append(targetHeight) // 调用 append
            append(':') // 调用 append
            append(left) // 调用 append
            append(':') // 调用 append
            append(top) // 调用 append
            append(':') // 调用 append
            append(String.format(Locale.US, "%.5f", ratio)) // 调用 append
        } // 结束代码块
        if (!force && signature == lastVideoWindowSignature) return // 条件判断
        lastVideoWindowSignature = signature // 赋值 lastVideoWindowSignature

        videoWindow.layoutParams = FrameLayout.LayoutParams( // 赋值 videoWindow.layoutParams
            targetWidth, // 执行语句
            targetHeight, // 执行语句
            Gravity.TOP or Gravity.START, // 执行语句
        ).apply { // 执行语句
            leftMargin = left // 赋值 leftMargin
            topMargin = top // 赋值 topMargin
        } // 结束代码块
        Log.i( // 执行语句
            tag, // 执行语句
            "播放窗口[PlaybackWindow]: ${targetWidth}x$targetHeight @ $left,$top，" + // 执行语句
                "舞台=${stageWidth}x$stageHeight，源比例=" + // 执行语句
                String.format(Locale.US, "%.4f", ratio), // 执行语句
        ) // 结束代码块
        videoView.post { resizeVideoSurfaceToView() } // 执行语句
    } // 结束代码块

    private fun onPlaybackVideoSize(width: Int, height: Int) { // 定义函数 onPlaybackVideoSize
        if (width <= 0 || height <= 0) return // 条件判断
        val ratio = width.toFloat() / height // 声明只读变量 ratio
        if ( // 条件判断
            !ratio.isFinite() || // 执行语句
            ratio < MIN_VIDEO_ASPECT_RATIO || // 执行语句
            ratio > MAX_VIDEO_ASPECT_RATIO // 执行语句
        ) { // 执行语句
            Log.w(tag, "忽略异常视频尺寸: ${width}x$height") // 执行语句
            return // 返回结果
        } // 结束代码块
        if (hasKnownVideoAspect && kotlin.math.abs(ratio - videoAspectRatio) < 0.0005f) { // 条件判断
            return // 返回结果
        } // 结束代码块
        hasKnownVideoAspect = true // 赋值 hasKnownVideoAspect
        videoAspectRatio = ratio // 赋值 videoAspectRatio
        Log.i( // 执行语句
            tag, // 执行语句
            "视频尺寸[VideoSize]: ${width}x$height，比例=" + // 执行语句
                String.format(Locale.US, "%.4f", ratio), // 执行语句
        ) // 结束代码块
        updatePlaybackWindow(force = true) // 赋值 updatePlaybackWindow(...
    } // 结束代码块

    private fun resetPlaybackWindowAspect() { // 定义函数 resetPlaybackWindowAspect
        hasKnownVideoAspect = false // 赋值 hasKnownVideoAspect
        videoAspectRatio = DEFAULT_VIDEO_ASPECT_RATIO // 赋值 videoAspectRatio
        updatePlaybackWindow(force = true) // 赋值 updatePlaybackWindow(...
    } // 结束代码块

    private fun resizeVideoSurfaceToView() { // 定义函数 resizeVideoSurfaceToView
        if (!::videoView.isInitialized) return // 条件判断
        val surface = pendingSurface?.takeIf { it.isValid } ?: return // 声明只读变量 surface
        val width = videoView.width // 声明只读变量 width
        val height = videoView.height // 声明只读变量 height
        if (width <= 0 || height <= 0) return // 条件判断
        if ( // 条件判断
            pendingSurfaceWidth == width && // 执行语句
            pendingSurfaceHeight == height // 执行语句
        ) { // 执行语句
            return // 返回结果
        } // 结束代码块
        pendingSurfaceWidth = width // 赋值 pendingSurfaceWidth
        pendingSurfaceHeight = height // 赋值 pendingSurfaceHeight
        playback?.resizeSurface(width, height) // 执行语句
    } // 结束代码块

    private fun bindPlaybackService() { // 定义函数 bindPlaybackService
        val intent = Intent(this, PlaybackService::class.java) // 声明只读变量 intent
        val started = runCatching { // 声明只读变量 started
            ContextCompat.startForegroundService(this, intent) // 执行语句
        }.isSuccess // 执行语句
        if (!started) { // 条件判断
            setStatus("无法启动前台播放服务") // 调用 setStatus
            return // 返回结果
        } // 结束代码块
        bound = runCatching { // 赋值 bound
            bindService(intent, serviceConnection, Context.BIND_AUTO_CREATE) // 调用 bindService
        }.getOrDefault(false) // 执行语句
        if (!bound) { // 条件判断
            setStatus("播放服务绑定失败") // 调用 setStatus
        } // 结束代码块
    } // 结束代码块

    private fun createVideoView(): View { // 定义函数 createVideoView
        if (tvMode) { // 条件判断
            return SurfaceView(this).apply { // 返回结果
                setBackgroundColor(Color.BLACK) // 调用 setBackgroundColor
                layoutParams = FrameLayout.LayoutParams( // 赋值 layoutParams
                    ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                    ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ) // 结束代码块
                holder.addCallback(object : SurfaceHolder.Callback { // 执行语句
                    override fun surfaceCreated(holder: SurfaceHolder) { // 定义函数 surfaceCreated
                        attachVideoSurface( // 调用 attachVideoSurface
                            holder.surface, // 执行语句
                            holder.surfaceFrame.width(), // 执行语句
                            holder.surfaceFrame.height(), // 执行语句
                            owned = false, // 赋值 owned
                        ) // 结束代码块
                    } // 结束代码块

                    override fun surfaceChanged( // 定义函数 surfaceChanged
                        holder: SurfaceHolder, // 执行语句
                        format: Int, // 执行语句
                        width: Int, // 执行语句
                        height: Int, // 执行语句
                    ) { // 执行语句
                        if (width <= 0 || height <= 0) return // 条件判断
                        pendingSurfaceWidth = width // 赋值 pendingSurfaceWidth
                        pendingSurfaceHeight = height // 赋值 pendingSurfaceHeight
                        playback?.resizeSurface(width, height) // 执行语句
                    } // 结束代码块

                    override fun surfaceDestroyed(holder: SurfaceHolder) { // 定义函数 surfaceDestroyed
                        detachVideoSurface() // 调用 detachVideoSurface
                    } // 结束代码块
                }) // 结束代码块
            } // 结束代码块
        } // 结束代码块

        return TextureView(this).apply { // 返回结果
            isOpaque = true // 赋值 isOpaque
            layoutParams = FrameLayout.LayoutParams( // 赋值 layoutParams
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            ) // 结束代码块
            surfaceTextureListener = object : TextureView.SurfaceTextureListener { // 赋值 surfaceTextureListener
                override fun onSurfaceTextureAvailable( // 定义函数 onSurfaceTextureAvailable
                    texture: SurfaceTexture, // 执行语句
                    width: Int, // 执行语句
                    height: Int, // 执行语句
                ) { // 执行语句
                    val surface = Surface(texture) // 声明只读变量 surface
                    attachVideoSurface(surface, width, height, owned = true) // 赋值 attachVideoSurface(su...
                } // 结束代码块

                override fun onSurfaceTextureSizeChanged( // 定义函数 onSurfaceTextureSizeChanged
                    texture: SurfaceTexture, // 执行语句
                    width: Int, // 执行语句
                    height: Int, // 执行语句
                ) { // 执行语句
                    if (width <= 0 || height <= 0) return // 条件判断
                    pendingSurfaceWidth = width // 赋值 pendingSurfaceWidth
                    pendingSurfaceHeight = height // 赋值 pendingSurfaceHeight
                    playback?.resizeSurface(width, height) // 执行语句
                } // 结束代码块

                override fun onSurfaceTextureDestroyed(texture: SurfaceTexture): Boolean { // 定义函数 onSurfaceTextureDestroyed
                    detachVideoSurface() // 调用 detachVideoSurface
                    return true // 返回结果
                } // 结束代码块

                override fun onSurfaceTextureUpdated(texture: SurfaceTexture) = Unit // 定义函数 onSurfaceTextureUpdated
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun attachVideoSurface( // 定义函数 attachVideoSurface
        surface: Surface, // 执行语句
        width: Int, // 执行语句
        height: Int, // 执行语句
        owned: Boolean, // 执行语句
    ) { // 执行语句
        if (pendingSurface !== surface) { // 条件判断
            releasePendingSurface() // 调用 releasePendingSurface
        } // 结束代码块
        pendingSurface = surface // 赋值 pendingSurface
        pendingSurfaceWidth = width // 赋值 pendingSurfaceWidth
        pendingSurfaceHeight = height // 赋值 pendingSurfaceHeight
        ownsPendingSurface = owned // 赋值 ownsPendingSurface
        playback?.attachSurface(surface, width, height) // 执行语句
    } // 结束代码块

    private fun detachVideoSurface() { // 定义函数 detachVideoSurface
        playback?.detachSurface() // 执行语句
        releasePendingSurface() // 调用 releasePendingSurface
    } // 结束代码块

    private fun releasePendingSurface() { // 定义函数 releasePendingSurface
        val surface = pendingSurface // 声明只读变量 surface
        pendingSurface = null // 赋值 pendingSurface
        pendingSurfaceWidth = 0 // 赋值 pendingSurfaceWidth
        pendingSurfaceHeight = 0 // 赋值 pendingSurfaceHeight
        if (ownsPendingSurface) { // 条件判断
            runCatching { surface?.release() } // 执行语句
        } // 结束代码块
        ownsPendingSurface = false // 赋值 ownsPendingSurface
    } // 结束代码块

    private val serviceConnection = object : ServiceConnection { // 声明只读变量 serviceConnection
        override fun onServiceConnected(name: ComponentName?, service: IBinder?) { // 定义函数 onServiceConnected
            val mediaService = (service as? PlaybackService.LocalBinder)?.service() ?: return // 声明只读变量 mediaService
            playback = mediaService // 赋值 playback
            mediaService.statusListener = ::setStatus // 赋值 mediaService.statusLi...
            mediaService.endedListener = ::onNativePlaybackEnded // 赋值 mediaService.endedLis...
            mediaService.errorListener = ::onNativePlaybackError // 赋值 mediaService.errorLis...
            mediaService.videoSizeListener = { width, height -> // 赋值 mediaService.videoSiz...
                if (!officialPlayerActive) { // 条件判断
                    onPlaybackVideoSize(width, height) // 调用 onPlaybackVideoSize
                } // 结束代码块
            } // 结束代码块
            mediaService.healthListener = ::onPlaybackHealth // 赋值 mediaService.healthLi...
            pendingSurface?.takeIf { it.isValid }?.let { surface -> // 执行语句
                mediaService.attachSurface( // 执行语句
                    surface, // 执行语句
                    pendingSurfaceWidth, // 执行语句
                    pendingSurfaceHeight, // 执行语句
                ) // 结束代码块
            } // 结束代码块

            val channel = currentChannel ?: resolveInitialChannel().also { // 声明只读变量 channel
                currentChannel = it // 赋值 currentChannel
                channelAdapter.setSelectedPid(it.pid) // 执行语句
            } // 结束代码块
            channelAdapter.setSelectedPid(channel.pid) // 执行语句

            if ( // 条件判断
                ChannelRepository.supportsNativePlayback(channel) && // 执行语句
                mediaService.hasMedia && // 执行语句
                mediaService.currentPid == channel.pid // 执行语句
            ) { // 执行语句
                setStatus("正在播放 · ${channel.name}") // 调用 setStatus
                return // 返回结果
            } // 结束代码块
            if (authStartedForPid != channel.pid) { // 条件判断
                handler.postDelayed({ // 执行语句
                    if (!isFinishing && !isDestroyed && currentChannel?.pid == channel.pid) { // 条件判断
                        startAuth(channel) // 调用 startAuth
                    } // 结束代码块
                }, 350) // 执行语句
            } // 结束代码块
        } // 结束代码块

        override fun onServiceDisconnected(name: ComponentName?) { // 定义函数 onServiceDisconnected
            playback = null // 赋值 playback
            setStatus("播放服务已断开") // 调用 setStatus
        } // 结束代码块
    } // 结束代码块

    private fun scheduleRecovery() { // 定义函数 scheduleRecovery
        if (fallbackActive || channelRestricted) return // 条件判断
        val now = android.os.SystemClock.elapsedRealtime() // 声明只读变量 now
        if (now - lastRecoveryAt < 15_000) return // 条件判断
        lastRecoveryAt = now // 赋值 lastRecoveryAt
        cancelQualityFlow() // 调用 cancelQualityFlow
        handler.postDelayed({ // 执行语句
            if (!isFinishing && !isDestroyed && ::authBridge.isInitialized) { // 条件判断
                authBridge.reload() // 执行语句
            } // 结束代码块
        }, 1_500) // 执行语句
    } // 结束代码块

    private fun startAuth(channel: Channel) { // 定义函数 startAuth
        resetPlaybackWindowAspect() // 调用 resetPlaybackWindowAspect
        cancelCctvFallback() // 调用 cancelCctvFallback
        cancelQualityFlow() // 调用 cancelQualityFlow
        lastPlaybackFailureAt = 0L // 赋值 lastPlaybackFailureAt
        fallbackActive = false // 赋值 fallbackActive
        channelRestricted = false
        fallbackAttemptedForPid = null // 赋值 fallbackAttemptedForPid
        cancelFallbackPageRetry() // 调用 cancelFallbackPageRetry
        backupUrls = emptyList() // 赋值 backupUrls
        backupIndex = 0 // 赋值 backupIndex
        usingBackup = false // 赋值 usingBackup
        backupRequestInFlight = false // 赋值 backupRequestInFlight
        currentChannel = channel // 赋值 currentChannel
        authStartedForPid = channel.pid // 赋值 authStartedForPid
        pendingStream = null // 赋值 pendingStream
        playbackUiState = PlaybackUiState.CONNECTING // 赋值 playbackUiState
        cancelBufferingOverlay() // 调用 cancelBufferingOverlay
        preferences.edit().putString("last_pid", channel.pid).apply() // 执行语句
        channelAdapter.setSelectedPid(channel.pid) // 执行语句
        showLoadingOverlay("正在切换 · ${channel.name}") // 调用 showLoadingOverlay
        officialPlayerActive = !ChannelRepository.supportsNativePlayback(channel) // 赋值 officialPlayerActive
        resetPlaybackHealth() // 调用 resetPlaybackHealth
        if (officialPlayerActive) { // 条件判断
            playback?.stopPlayback() // 执行语句
        } else { // 否则分支
            playback?.pausePlayback() // 执行语句
        } // 结束代码块
        setOfficialPlayerMode(officialPlayerActive) // 调用 setOfficialPlayerMode
        setStatus("正在鉴权 · ${channel.name}") // 调用 setStatus
        authBridge.load(channel) // 执行语句
        scheduleCctvFallback(channel) // 调用 scheduleCctvFallback
    } // 结束代码块

    private fun scheduleCctvFallback(channel: Channel) { // 定义函数 scheduleCctvFallback
        if (!CCTV_WEB_FALLBACK_ENABLED) return // 条件判断
        if (CctvLiveFallback.urlFor(channel) == null) return // 条件判断
        fallbackScheduledForPid = channel.pid // 赋值 fallbackScheduledForPid
        handler.postDelayed(cctvFallbackRunnable, CCTV_FALLBACK_TIMEOUT_MS) // 执行语句
    } // 结束代码块

    private fun requestCctvFallbackForStatus(message: String): Boolean { // 定义函数 requestCctvFallbackForStatus
        if (!CCTV_WEB_FALLBACK_ENABLED) return false // 条件判断
        if (fallbackActive || !isCctvPrimaryFailure(message)) return false // 条件判断
        val channel = currentChannel ?: return false // 声明只读变量 channel
        if (fallbackAttemptedForPid == channel.pid) return false // 条件判断
        if (CctvLiveFallback.urlFor(channel) == null) return false // 条件判断
        handler.removeCallbacks(cctvFallbackRunnable) // 执行语句
        fallbackScheduledForPid = channel.pid // 赋值 fallbackScheduledForPid
        handler.post(cctvFallbackRunnable) // 执行语句
        return true // 返回结果
    } // 结束代码块

    private fun isCctvPrimaryFailure(message: String): Boolean = // 定义函数 isCctvPrimaryFailure
        message.startsWith("鉴权页加载失败") || // 执行语句
            message.startsWith("官方播放器返回了不受支持的播放地址") // 执行语句

    private fun activateCctvFallback(force: Boolean = false): Boolean { // 定义函数 activateCctvFallback
        if (!CCTV_WEB_FALLBACK_ENABLED) return false // 条件判断
        val channel = currentChannel ?: return false // 声明只读变量 channel
        val scheduledPid = fallbackScheduledForPid ?: return false // 声明只读变量 scheduledPid
        if (scheduledPid != channel.pid || isFinishing || isDestroyed) return false // 条件判断
        fallbackScheduledForPid = null // 赋值 fallbackScheduledForPid
        if ( // 条件判断
            fallbackActive || // 执行语句
            fallbackAttemptedForPid == channel.pid || // 执行语句
            (!force && playbackUiState == PlaybackUiState.PLAYING) // 执行语句
        ) { // 执行语句
            return false // 返回结果
        } // 结束代码块
        val url = CctvLiveFallback.urlFor(channel) ?: return false // 声明只读变量 url
        fallbackAttemptedForPid = channel.pid // 赋值 fallbackAttemptedForPid
        fallbackActive = true // 赋值 fallbackActive
        cancelFallbackPageRetry() // 调用 cancelFallbackPageRetry
        fallbackRetryAttempts = 0 // 赋值 fallbackRetryAttempts
        cancelQualityFlow() // 调用 cancelQualityFlow
        pendingStream = null // 赋值 pendingStream
        officialPlayerActive = true // 赋值 officialPlayerActive
        playbackUiState = PlaybackUiState.CONNECTING // 赋值 playbackUiState
        cancelBufferingOverlay() // 调用 cancelBufferingOverlay
        showLoadingOverlay("备选线路 · ${channel.name}", showProgress = true) // 赋值 showLoadingOverlay("备...
        playback?.stopPlayback() // 执行语句
        setOfficialPlayerMode(true) // 调用 setOfficialPlayerMode
        setStatus("正在加载央视备选线路 · ${channel.name}") // 调用 setStatus
        authBridge.loadCctvFallback(channel.pid, url) // 执行语句
        resetPlaybackHealth() // 调用 resetPlaybackHealth
        return true // 返回结果
    } // 结束代码块

    private fun forceCctvFallback(reason: String): Boolean { // 定义函数 forceCctvFallback
        if (!CCTV_WEB_FALLBACK_ENABLED) return false // 条件判断
        if (fallbackActive) return false // 条件判断
        val channel = currentChannel ?: return false // 声明只读变量 channel
        if (fallbackAttemptedForPid == channel.pid) return false // 条件判断
        if (CctvLiveFallback.urlFor(channel) == null) return false // 条件判断
        Log.w(tag, "强制切换央视备选：$reason") // 执行语句
        fallbackScheduledForPid = channel.pid // 赋值 fallbackScheduledForPid
        handler.removeCallbacks(cctvFallbackRunnable) // 执行语句
        return activateCctvFallback(force = true) // 返回结果
    } // 结束代码块

    private fun cancelCctvFallback() { // 定义函数 cancelCctvFallback
        handler.removeCallbacks(cctvFallbackRunnable) // 执行语句
        fallbackScheduledForPid = null // 赋值 fallbackScheduledForPid
    } // 结束代码块

    private fun scheduleFallbackPageRetry() { // 定义函数 scheduleFallbackPageRetry
        if (!fallbackActive) return // 条件判断
        cancelFallbackPageRetry() // 调用 cancelFallbackPageRetry
        if (fallbackRetryAttempts >= MAX_FALLBACK_PAGE_RETRIES) { // 条件判断
            setStatus("播放失败 · 央视备选线路未恢复") // 调用 setStatus
            return // 返回结果
        } // 结束代码块
        fallbackRetryAttempts += 1 // 执行语句
        val attempt = fallbackRetryAttempts // 声明只读变量 attempt
        val channelName = currentChannel?.name.orEmpty() // 声明只读变量 channelName
        val runnable = Runnable { // 声明只读变量 runnable
            fallbackRetryRunnable = null // 赋值 fallbackRetryRunnable
            if (!fallbackActive || isFinishing || isDestroyed) return@Runnable // 条件判断
            playbackUiState = PlaybackUiState.CONNECTING // 赋值 playbackUiState
            showLoadingOverlay( // 调用 showLoadingOverlay
                "央视备选重连中 · $channelName · $attempt/$MAX_FALLBACK_PAGE_RETRIES", // 执行语句
                showProgress = true, // 赋值 showProgress
            ) // 结束代码块
            resetPlaybackHealth() // 调用 resetPlaybackHealth
            authBridge.reload() // 执行语句
        } // 结束代码块
        fallbackRetryRunnable = runnable // 赋值 fallbackRetryRunnable
        handler.postDelayed(runnable, FALLBACK_PAGE_RETRY_MS) // 执行语句
    } // 结束代码块

    private fun cancelFallbackPageRetry() { // 定义函数 cancelFallbackPageRetry
        fallbackRetryRunnable?.let(handler::removeCallbacks) // 执行语句
        fallbackRetryRunnable = null // 赋值 fallbackRetryRunnable
    } // 结束代码块

    private fun resetPlaybackHealth() { // 定义函数 resetPlaybackHealth
        val now = android.os.SystemClock.elapsedRealtime() // 声明只读变量 now
        nativeLastMediaTime = -1.0 // 赋值 nativeLastMediaTime
        avSyncUnhealthySince = 0L // 赋值 avSyncUnhealthySince
        lastHealthProgressAt = now // 赋值 lastHealthProgressAt
        lastHealthActionAt = 0L // 赋值 lastHealthActionAt
        healthActionStage = 0 // 赋值 healthActionStage
        officialProbeInFlight = false // 赋值 officialProbeInFlight
        officialPlaybackStarted = false // 赋值 officialPlaybackStarted
        officialLastMediaTime = -1.0 // 赋值 officialLastMediaTime
        officialVideoId = null // 赋值 officialVideoId
        officialStartedAt = now // 赋值 officialStartedAt
    } // 结束代码块

    private fun onPlaybackHealth(health: PlaybackHealth) { // 定义函数 onPlaybackHealth
        if (officialPlayerActive || fallbackActive || !health.loaded || health.idle) return // 条件判断
        val now = android.os.SystemClock.elapsedRealtime() // 声明只读变量 now
        val mediaTime = health.mediaTimeSeconds // 声明只读变量 mediaTime
        if (mediaTime.isFinite() && mediaTime >= 0.0) { // 条件判断
            if (nativeLastMediaTime < 0.0) { // 条件判断
                nativeLastMediaTime = mediaTime // 赋值 nativeLastMediaTime
            } else if (mediaTime > nativeLastMediaTime + 0.04) { // 否则若满足条件
                nativeLastMediaTime = mediaTime // 赋值 nativeLastMediaTime
                onPlaybackProgress(now) // 调用 onPlaybackProgress
            } else if (mediaTime < nativeLastMediaTime - 1.0) { // 否则若满足条件
                nativeLastMediaTime = mediaTime // 赋值 nativeLastMediaTime
            } // 结束代码块
        } // 结束代码块
        if (health.paused) return // 条件判断
        if ( // 条件判断
            playbackUiState != PlaybackUiState.PLAYING && // 执行语句
            playbackUiState != PlaybackUiState.BUFFERING // 执行语句
        ) { // 执行语句
            return // 返回结果
        } // 结束代码块
        if (now - lastHealthProgressAt >= NATIVE_HEALTH_STALL_MS) { // 条件判断
            recoverPlaybackHealth( // 调用 recoverPlaybackHealth
                if (health.pausedForCache) { // 条件判断
                    "原生播放器持续缓冲" // 执行语句
                } else { // 否则分支
                    "原生播放器未推进" // 执行语句
                } // 结束代码块
            ) // 结束代码块
            return // 返回结果
        } // 结束代码块
        val avSync = health.avSyncSeconds // 声明只读变量 avSync
        if (avSync != null && avSync.isFinite() && kotlin.math.abs(avSync) >= AV_SYNC_THRESHOLD_SECONDS) { // 条件判断
            if (avSyncUnhealthySince == 0L) { // 条件判断
                avSyncUnhealthySince = now // 赋值 avSyncUnhealthySince
            } else if (now - avSyncUnhealthySince >= AV_SYNC_HOLD_MS) { // 否则若满足条件
                recoverPlaybackHealth("音画时间差 ${String.format(Locale.US, "%.2f", avSync)} 秒") // 调用 recoverPlaybackHealth
            } // 结束代码块
        } else { // 否则分支
            avSyncUnhealthySince = 0L // 赋值 avSyncUnhealthySince
        } // 结束代码块
    } // 结束代码块

    private fun onPlaybackProgress(now: Long) { // 定义函数 onPlaybackProgress
        lastHealthProgressAt = now // 赋值 lastHealthProgressAt
        avSyncUnhealthySince = 0L // 赋值 avSyncUnhealthySince
        if ( // 条件判断
            healthActionStage > 0 && // 执行语句
            now - lastHealthActionAt >= HEALTH_STAGE_RESET_MS // 执行语句
        ) { // 执行语句
            healthActionStage = 0 // 赋值 healthActionStage
        } // 结束代码块
    } // 结束代码块

    private fun pollOfficialPlayback() { // 定义函数 pollOfficialPlayback
        if (isFinishing || isDestroyed) return // 条件判断
        val now = android.os.SystemClock.elapsedRealtime() // 声明只读变量 now
        if ( // 条件判断
            officialPlayerActive && // 执行语句
            playbackUiState != PlaybackUiState.ERROR && // 执行语句
            playbackUiState != PlaybackUiState.STOPPED // 执行语句
        ) { // 执行语句
            val pid = currentChannel?.pid // 声明只读变量 pid
            if (!officialProbeInFlight) { // 条件判断
                officialProbeInFlight = true // 赋值 officialProbeInFlight
                authBridge.requestOfficialState { state -> // 执行语句
                    handler.post { // 执行语句
                        officialProbeInFlight = false // 赋值 officialProbeInFlight
                        if ( // 条件判断
                            officialPlayerActive && // 执行语句
                            currentChannel?.pid == pid // 执行语句
                        ) { // 执行语句
                            handleOfficialPlaybackState(state, android.os.SystemClock.elapsedRealtime()) // 调用 handleOfficialPlaybackState
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            val stallThreshold = when { // 声明只读变量 stallThreshold
                !officialPlaybackStarted && fallbackActive -> // 执行语句
                    OFFICIAL_FALLBACK_START_MS // 执行语句
                !officialPlaybackStarted -> OFFICIAL_START_RECOVERY_MS // 执行语句
                fallbackActive -> OFFICIAL_FALLBACK_STALL_MS // 执行语句
                else -> OFFICIAL_PRIMARY_STALL_MS // 否则分支
            } // 结束代码块
            if (now - lastHealthProgressAt >= stallThreshold) { // 条件判断
                recoverPlaybackHealth("官方播放器未推进") // 调用 recoverPlaybackHealth
            } // 结束代码块
        } // 结束代码块
        handler.removeCallbacks(officialHealthRunnable) // 执行语句
        handler.postDelayed(officialHealthRunnable, HEALTH_POLL_INTERVAL_MS) // 执行语句
    } // 结束代码块

    private fun handleOfficialPlaybackState(state: OfficialPlaybackState?, now: Long) { // 定义函数 handleOfficialPlaybackState
        if (state == null) return // 条件判断
        if (state.errorCode != 0) { // 条件判断
            val detail = state.errorMessage?.take(80).orEmpty() // 声明只读变量 detail
            handlePlaybackFailure( // 调用 handlePlaybackFailure
                if (detail.isBlank()) { // 条件判断
                    "官方播放器错误 ${state.errorCode}" // 执行语句
                } else { // 否则分支
                    "官方播放器错误 ${state.errorCode}：$detail" // 执行语句
                } // 结束代码块
            ) // 结束代码块
            return // 返回结果
        } // 结束代码块
        val current = state.currentTime // 声明只读变量 current
        val videoChanged = // 声明只读变量 videoChanged
            !state.videoId.isNullOrBlank() && // 执行语句
                !officialVideoId.isNullOrBlank() && // 执行语句
                state.videoId != officialVideoId // 执行语句
        if (!state.videoId.isNullOrBlank()) { // 条件判断
            officialVideoId = state.videoId // 赋值 officialVideoId
        } // 结束代码块
        if (videoChanged) { // 条件判断
            officialLastMediaTime = current // 赋值 officialLastMediaTime
            onPlaybackProgress(now) // 调用 onPlaybackProgress
            return // 返回结果
        } // 结束代码块
        val progressed = // 声明只读变量 progressed
            !state.paused && // 执行语句
                current.isFinite() && // 执行语句
                ( // 开始代码块
                    officialLastMediaTime >= 0.0 && // 执行语句
                        current > officialLastMediaTime + 0.04 || // 执行语句
                        officialLastMediaTime < 0.0 && current > 0.05 // 执行语句
                    ) // 结束代码块
        if (progressed) { // 条件判断
            officialLastMediaTime = current // 赋值 officialLastMediaTime
            officialPlaybackStarted = true // 赋值 officialPlaybackStarted
            onPlaybackProgress(now) // 调用 onPlaybackProgress
            setStatus( // 调用 setStatus
                when { // 分支匹配
                    fallbackActive -> "正在播放 · 央视备选" // 执行语句
                    usingBackup -> "正在播放 · 备用线路" // 执行语句
                    else -> "正在播放 · 官方播放器" // 否则分支
                } // 结束代码块
            ) // 结束代码块
        } else if ( // 否则若满足条件
            current.isFinite() && // 执行语句
            officialLastMediaTime >= 0.0 && // 执行语句
            current < officialLastMediaTime - 1.0 // 执行语句
        ) { // 执行语句
            officialLastMediaTime = current // 赋值 officialLastMediaTime
            onPlaybackProgress(now) // 调用 onPlaybackProgress
        } // 结束代码块
    } // 结束代码块

    private fun recoverPlaybackHealth(reason: String) { // 定义函数 recoverPlaybackHealth
        val channel = currentChannel ?: return // 声明只读变量 channel
        if ( // 条件判断
            playbackUiState == PlaybackUiState.ERROR || // 执行语句
            playbackUiState == PlaybackUiState.STOPPED // 执行语句
        ) { // 执行语句
            return // 返回结果
        } // 结束代码块
        val now = android.os.SystemClock.elapsedRealtime() // 声明只读变量 now
        if (now - lastHealthActionAt < HEALTH_ACTION_COOLDOWN_MS) return // 条件判断
        lastHealthActionAt = now // 赋值 lastHealthActionAt
        lastHealthProgressAt = now // 赋值 lastHealthProgressAt
        healthActionStage += 1 // 执行语句
        Log.w(tag, "播放健康恢复[$healthActionStage]：$reason") // 执行语句
        when (healthActionStage) { // 分支匹配
            1 -> { // 执行语句
                setStatus("正在恢复直播 · ${channel.name}") // 调用 setStatus
                if (officialPlayerActive) { // 条件判断
                    authBridge.recoverOfficialVideo() // 执行语句
                } else if (playback?.seekToLiveEdge() != true) { // 否则若满足条件
                    restartPrimaryPlayback(channel) // 调用 restartPrimaryPlayback
                } // 结束代码块
            } // 结束代码块
            2 -> { // 执行语句
                if (tryBackupFallback(reason)) return // 条件判断
                if ( // 条件判断
                    officialPlayerActive && // 执行语句
                    !fallbackActive && // 执行语句
                    qualityLadder.size > 1 && // 执行语句
                    requestNextLowerQuality("直播卡顿，降低清晰度") // 调用 requestNextLowerQuality
                ) { // 执行语句
                    return // 返回结果
                } // 结束代码块
                restartPrimaryPlayback(channel) // 调用 restartPrimaryPlayback
            } // 结束代码块
            3 -> { // 执行语句
                if (tryBackupFallback(reason)) return // 条件判断
                restartPrimaryPlayback(channel) // 调用 restartPrimaryPlayback
            } // 结束代码块
            4 -> { // 执行语句
                if (tryBackupFallback(reason)) return // 条件判断
                stopAfterRepeatedStalls(channel) // 调用 stopAfterRepeatedStalls
            } // 结束代码块
            else -> stopAfterRepeatedStalls(channel) // 否则分支
        } // 结束代码块
    } // 结束代码块

    private fun restartPrimaryPlayback(channel: Channel) { // 定义函数 restartPrimaryPlayback
        cancelQualityFlow() // 调用 cancelQualityFlow
        usingBackup = false // 赋值 usingBackup
        backupRequestInFlight = false // 赋值 backupRequestInFlight
        officialProbeInFlight = false // 赋值 officialProbeInFlight
        officialPlaybackStarted = false // 赋值 officialPlaybackStarted
        officialLastMediaTime = -1.0 // 赋值 officialLastMediaTime
        lastHealthProgressAt = android.os.SystemClock.elapsedRealtime() // 赋值 lastHealthProgressAt
        playbackUiState = PlaybackUiState.CONNECTING // 赋值 playbackUiState
        if (!officialPlayerActive) { // 条件判断
            playback?.pausePlayback() // 执行语句
        } // 结束代码块
        setStatus("播放异常，正在重新鉴权 · ${channel.name}") // 调用 setStatus
        authBridge.reload() // 执行语句
    } // 结束代码块

    private fun stopAfterRepeatedStalls(channel: Channel) { // 定义函数 stopAfterRepeatedStalls
        handler.removeCallbacks(officialHealthRunnable) // 执行语句
        usingBackup = false // 赋值 usingBackup
        backupRequestInFlight = false // 赋值 backupRequestInFlight
        cancelFallbackPageRetry() // 调用 cancelFallbackPageRetry
        playback?.stopPlayback() // 执行语句
        playbackUiState = PlaybackUiState.STOPPED // 赋值 playbackUiState
        cancelBufferingOverlay() // 调用 cancelBufferingOverlay
        setStatus("已停止 · ${channel.name} 连续恢复失败") // 调用 setStatus
    } // 结束代码块

    private fun onAuthStream(stream: AuthStream) { // 定义函数 onAuthStream
        if (fallbackActive) return // 条件判断
        val channel = currentChannel ?: return // 声明只读变量 channel
        if (!stream.livePid.isNullOrBlank() && stream.livePid != channel.pid) { // 条件判断
            Log.w(tag, "忽略不匹配的 livepid") // 执行语句
            return // 返回结果
        } // 结束代码块

        val expected = pendingQuality // 声明只读变量 expected
        if (expected != null) { // 条件判断
            val definition = stream.definition // 声明只读变量 definition
            if (!definition.isNullOrBlank() && definition != expected.fn) { // 条件判断
                Log.i(tag, "忽略非目标清晰度回调：$definition（期望 ${expected.fn}）") // 执行语句
                return // 返回结果
            } // 结束代码块
            cancelQualityTimeout() // 调用 cancelQualityTimeout
            pendingQuality = null // 赋值 pendingQuality
            qualityIndex = qualityIndexFor(definition) // 赋值 qualityIndex
                .takeIf { it >= 0 } // 执行语句
                ?: qualityLadder.indexOfFirst { it.fn == expected.fn } // 执行语句
        } else if (qualityIndex < 0) { // 否则若满足条件
            if (qualityLadder.isEmpty() && stream.qualities.isNotEmpty()) { // 条件判断
                qualityLadder = stream.qualities // 赋值 qualityLadder
            } // 结束代码块
            qualityIndex = qualityIndexFor(stream.definition).coerceAtLeast(0) // 赋值 qualityIndex
            val highest = qualityLadder.firstOrNull() // 声明只读变量 highest
            val definition = stream.definition // 声明只读变量 definition
            if ( // 条件判断
                highest != null && // 执行语句
                !definition.isNullOrBlank() && // 执行语句
                definition != highest.fn && // 执行语句
                requestQualityAt(0, "默认使用最高清晰度") // 调用 requestQualityAt
            ) { // 执行语句
                return // 返回结果
            } // 结束代码块
        } else { // 否则分支
            val known = qualityLadder.getOrNull(qualityIndex)?.fn // 声明只读变量 known
            val definition = stream.definition // 声明只读变量 definition
            if (!definition.isNullOrBlank() && known != null && definition != known) { // 条件判断
                Log.i(tag, "忽略旧清晰度回调：$definition（当前 $known）") // 执行语句
                return // 返回结果
            } // 结束代码块
        } // 结束代码块
        if (qualityLadder.isEmpty() && stream.qualities.isNotEmpty()) { // 条件判断
            qualityLadder = stream.qualities // 赋值 qualityLadder
        } // 结束代码块
        backupUrls = stream.backupUrls // 赋值 backupUrls
        backupIndex = 0 // 赋值 backupIndex
        usingBackup = false // 赋值 usingBackup
        backupRequestInFlight = false // 赋值 backupRequestInFlight
        if (backupUrls.isNotEmpty()) { // 条件判断
            Log.i(tag, "官方返回 ${backupUrls.size} 条备用线路") // 执行语句
        } // 结束代码块

        val qualityLabel = stream.qualityLabel.ifBlank { "当前清晰度" } // 声明只读变量 qualityLabel
        if (officialPlayerActive) { // 条件判断
            setStatus("正在连接 · ${channel.name} · $qualityLabel") // 调用 setStatus
            armPlaybackTimeout("官方播放超时") // 调用 armPlaybackTimeout
            return // 返回结果
        } // 结束代码块
        pendingStream = stream // 赋值 pendingStream
        playback?.let { playPending(it) } ?: setStatus( // 执行语句
            "正在连接 · ${channel.name} · $qualityLabel" // 执行语句
        ) // 结束代码块
    } // 结束代码块

    private fun playPending(service: PlaybackService) { // 定义函数 playPending
        val stream = pendingStream ?: return // 声明只读变量 stream
        val channel = currentChannel ?: return // 声明只读变量 channel
        pendingStream = null // 赋值 pendingStream
        service.play(stream.url, channel.name, channel.pid) // 执行语句
        val qualityLabel = stream.qualityLabel // 声明只读变量 qualityLabel
        setStatus( // 调用 setStatus
            "原生播放 · ${channel.name}" + // 执行语句
                qualityLabel.takeIf { it.isNotBlank() }?.let { " · $it" }.orEmpty() // 执行语句
        ) // 结束代码块
        armPlaybackTimeout("原生播放超时") // 调用 armPlaybackTimeout
    } // 结束代码块

    private fun tryBackupFallback(reason: String): Boolean { // 定义函数 tryBackupFallback
        val channel = currentChannel ?: return false // 声明只读变量 channel
        if ( // 条件判断
            fallbackActive || // 执行语句
            backupRequestInFlight || // 执行语句
            backupIndex >= backupUrls.size // 执行语句
        ) { // 执行语句
            return false // 返回结果
        } // 结束代码块
        val url = backupUrls[backupIndex] // 声明只读变量 url
        backupIndex += 1 // 执行语句
        val host = runCatching { java.net.URI(url).host }.getOrNull().orEmpty() // 声明只读变量 host
        Log.w( // 执行语句
            tag, // 执行语句
            "尝试备用线路 $backupIndex/${backupUrls.size}：$host · $reason", // 执行语句
        ) // 结束代码块
        cancelFirstFrameTimeout() // 调用 cancelFirstFrameTimeout
        pendingStream = null // 赋值 pendingStream
        usingBackup = true // 赋值 usingBackup
        playbackUiState = PlaybackUiState.CONNECTING // 赋值 playbackUiState
        cancelBufferingOverlay() // 调用 cancelBufferingOverlay
        resetPlaybackHealth() // 调用 resetPlaybackHealth
        setStatus("正在切换备用线路 · ${channel.name}") // 调用 setStatus

        if (officialPlayerActive) { // 条件判断
            backupRequestInFlight = true // 赋值 backupRequestInFlight
            showLoadingOverlay( // 调用 showLoadingOverlay
                "备用线路 · ${channel.name} · $backupIndex/${backupUrls.size}", // 执行语句
                showProgress = true, // 赋值 showProgress
            ) // 结束代码块
            authBridge.playBackup(url) { accepted -> // 执行语句
                handler.post { // 执行语句
                    backupRequestInFlight = false // 赋值 backupRequestInFlight
                    if (accepted) { // 条件判断
                        armPlaybackTimeout("备用线路起播超时") // 调用 armPlaybackTimeout
                    } else { // 否则分支
                        usingBackup = false // 赋值 usingBackup
                        lastPlaybackFailureAt = 0L // 赋值 lastPlaybackFailureAt
                        handlePlaybackFailure("备用线路启动失败") // 调用 handlePlaybackFailure
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            return true // 返回结果
        } // 结束代码块

        val definition = qualityLadder.getOrNull(qualityIndex)?.fn // 声明只读变量 definition
        val backupStream = AuthStream( // 声明只读变量 backupStream
            url = url, // 赋值 url
            definition = definition, // 赋值 definition
            livePid = channel.pid, // 赋值 livePid
            qualities = qualityLadder, // 赋值 qualities
            backupUrls = backupUrls.drop(backupIndex), // 赋值 backupUrls
        ) // 结束代码块
        pendingStream = backupStream // 赋值 pendingStream
        playback?.let(::playPending) ?: setStatus( // 执行语句
            "正在连接 · ${channel.name} · 备用线路", // 执行语句
        ) // 结束代码块
        return true // 返回结果
    } // 结束代码块

    private fun qualityIndexFor(definition: String?): Int { // 定义函数 qualityIndexFor
        if (definition.isNullOrBlank()) return -1 // 条件判断
        return qualityLadder.indexOfFirst { it.fn == definition } // 返回结果
    } // 结束代码块

    /**
     * Request one rung of the quality ladder. The official page is responsible
     * for generating a fresh, authenticated URL for that definition.
     */
    private fun requestQualityAt(index: Int, reason: String): Boolean { // 定义函数 requestQualityAt
        val target = qualityLadder.getOrNull(index) ?: return false // 声明只读变量 target
        cancelQualityTimeout() // 调用 cancelQualityTimeout
        pendingQuality = target // 赋值 pendingQuality
        qualityIndex = index // 赋值 qualityIndex
        pendingStream = null // 赋值 pendingStream
        val generation = ++qualityRequestGeneration // 声明只读变量 generation
        val channelName = currentChannel?.name.orEmpty() // 声明只读变量 channelName
        showLoadingOverlay( // 调用 showLoadingOverlay
            "$reason · ${target.label}", // 执行语句
            showProgress = true, // 赋值 showProgress
        ) // 结束代码块
        setStatus("正在切换清晰度 · ${target.label}") // 调用 setStatus
        authBridge.requestQuality(target.fn) { available -> // 执行语句
            handler.post { // 执行语句
                if ( // 条件判断
                    generation != qualityRequestGeneration || // 执行语句
                    pendingQuality?.fn != target.fn // 执行语句
                ) { // 执行语句
                    return@post // 返回结果
                } // 结束代码块
                if (!available) { // 条件判断
                    pendingQuality = null // 赋值 pendingQuality
                    Log.w(tag, "官方播放器无法切换到清晰度 ${target.fn}") // 执行语句
                    if (!requestNextLowerQuality("清晰度不可用")) { // 条件判断
                        showLoadingOverlay( // 调用 showLoadingOverlay
                            "没有可用的更低清晰度", // 执行语句
                            showProgress = false, // 赋值 showProgress
                        ) // 结束代码块
                        scheduleRecovery() // 调用 scheduleRecovery
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        val timeout = Runnable { // 声明只读变量 timeout
            if ( // 条件判断
                generation != qualityRequestGeneration || // 执行语句
                pendingQuality?.fn != target.fn // 执行语句
            ) { // 执行语句
                return@Runnable // 返回结果
            } // 结束代码块
            pendingQuality = null // 赋值 pendingQuality
            Log.w(tag, "清晰度请求超时：${target.fn}") // 执行语句
            if (!requestNextLowerQuality("清晰度请求超时")) { // 条件判断
                showLoadingOverlay( // 调用 showLoadingOverlay
                    "$channelName · 清晰度切换失败", // 执行语句
                    showProgress = false, // 赋值 showProgress
                ) // 结束代码块
                scheduleRecovery() // 调用 scheduleRecovery
            } // 结束代码块
        } // 结束代码块
        qualityTimeoutRunnable = timeout // 赋值 qualityTimeoutRunnable
        handler.postDelayed(timeout, QUALITY_REQUEST_TIMEOUT_MS) // 执行语句
        return true // 返回结果
    } // 结束代码块

    private fun requestNextLowerQuality(reason: String): Boolean { // 定义函数 requestNextLowerQuality
        val next = qualityIndex + 1 // 声明只读变量 next
        if (next !in qualityLadder.indices) return false // 条件判断
        return requestQualityAt(next, reason) // 返回结果
    } // 结束代码块

    private fun onNativePlaybackEnded() { // 定义函数 onNativePlaybackEnded
        handlePlaybackFailure("直播流已结束") // 调用 handlePlaybackFailure
    } // 结束代码块

    private fun onNativePlaybackError(message: String) { // 定义函数 onNativePlaybackError
        handlePlaybackFailure(message) // 调用 handlePlaybackFailure
    } // 结束代码块

    private fun onOfficialPlaybackError(message: String) { // 定义函数 onOfficialPlaybackError
        if (!officialPlayerActive || channelRestricted) return // 条件判断
        handlePlaybackFailure(message) // 调用 handlePlaybackFailure
    } // 结束代码块

    private fun handlePlaybackFailure(reason: String) { // 定义函数 handlePlaybackFailure
        if (pendingQuality != null) return // 条件判断
        val now = android.os.SystemClock.elapsedRealtime() // 声明只读变量 now
        if (now - lastPlaybackFailureAt < 2_000L) return // 条件判断
        lastPlaybackFailureAt = now // 赋值 lastPlaybackFailureAt
        cancelFirstFrameTimeout() // 调用 cancelFirstFrameTimeout
        pendingStream = null // 赋值 pendingStream
        val channelName = currentChannel?.name.orEmpty() // 声明只读变量 channelName
        if (fallbackActive) { // 条件判断
            stopAfterRepeatedStalls(currentChannel ?: return) // 调用 stopAfterRepeatedStalls
            return // 返回结果
        } // 结束代码块
        if (tryBackupFallback(reason)) return // 条件判断
        usingBackup = false // 赋值 usingBackup
        if (forceCctvFallback("主线路失败：$reason")) return // 条件判断
        Log.w(tag, "播放失败，尝试降低清晰度：$reason") // 执行语句
        if (requestNextLowerQuality("播放失败，降低清晰度")) return // 条件判断
        setStatus("播放失败 · $channelName") // 调用 setStatus
        scheduleRecovery() // 调用 scheduleRecovery
    } // 结束代码块

    private fun armPlaybackTimeout(reason: String) { // 定义函数 armPlaybackTimeout
        cancelFirstFrameTimeout() // 调用 cancelFirstFrameTimeout
        if (!officialPlayerActive && qualityLadder.isEmpty()) { // 条件判断
            // The re-authentication path still owns timeout handling when the（中文说明：超时、路径）
            // player did not provide a format list.（中文说明：格式化）
        } // 结束代码块
        val timeout = Runnable { // 声明只读变量 timeout
            if (playbackUiState != PlaybackUiState.PLAYING && pendingQuality == null) { // 条件判断
                handlePlaybackFailure(reason) // 调用 handlePlaybackFailure
            } // 结束代码块
        } // 结束代码块
        firstFrameTimeoutRunnable = timeout // 赋值 firstFrameTimeoutRunn...
        handler.postDelayed(timeout, PLAYBACK_START_TIMEOUT_MS) // 执行语句
    } // 结束代码块

    private fun cancelFirstFrameTimeout() { // 定义函数 cancelFirstFrameTimeout
        firstFrameTimeoutRunnable?.let(handler::removeCallbacks) // 执行语句
        firstFrameTimeoutRunnable = null // 赋值 firstFrameTimeoutRunn...
    } // 结束代码块

    private fun cancelQualityTimeout() { // 定义函数 cancelQualityTimeout
        qualityTimeoutRunnable?.let(handler::removeCallbacks) // 执行语句
        qualityTimeoutRunnable = null // 赋值 qualityTimeoutRunnable
    } // 结束代码块

    private fun cancelQualityFlow() { // 定义函数 cancelQualityFlow
        qualityRequestGeneration += 1 // 执行语句
        cancelQualityTimeout() // 调用 cancelQualityTimeout
        cancelFirstFrameTimeout() // 调用 cancelFirstFrameTimeout
        pendingQuality = null // 赋值 pendingQuality
        qualityLadder = emptyList() // 赋值 qualityLadder
        qualityIndex = -1 // 赋值 qualityIndex
    } // 结束代码块

    private fun setStatus(message: String) { // 定义函数 setStatus
        if (message == lastStatusMessage) return // 条件判断
        lastStatusMessage = message // 赋值 lastStatusMessage
        Log.i(tag, message) // 执行语句
        val channelName = currentChannel?.name.orEmpty() // 声明只读变量 channelName
        if (message.startsWith("正在播放 ·")) { // 条件判断
            cancelCctvFallback() // 调用 cancelCctvFallback
        } // 结束代码块
        if (requestCctvFallbackForStatus(message)) { // 条件判断
            return // 返回结果
        } // 结束代码块
        when { // 分支匹配
            message.startsWith("正在播放 ·") -> { // 执行语句
                cancelFirstFrameTimeout() // 调用 cancelFirstFrameTimeout
                cancelBufferingOverlay() // 调用 cancelBufferingOverlay
                cancelFallbackPageRetry() // 调用 cancelFallbackPageRetry
                fallbackRetryAttempts = 0 // 赋值 fallbackRetryAttempts
                playbackUiState = PlaybackUiState.PLAYING // 赋值 playbackUiState
                hideLoadingOverlay() // 调用 hideLoadingOverlay
            } // 结束代码块
            message.startsWith("正在鉴权") || message.startsWith("正在切换") -> // 执行语句
                showLoadingOverlay("正在切换 · $channelName") // 调用 showLoadingOverlay
            message.startsWith("官方鉴权页已加载") || // 执行语句
                message.startsWith("央视备选页已加载") || // 执行语句
                message.startsWith("正在连接") || // 执行语句
                message.startsWith("官方播放器已取流") -> { // 执行语句
                if (playbackUiState == PlaybackUiState.CONNECTING) { // 条件判断
                    showLoadingOverlay("正在连接 · $channelName") // 调用 showLoadingOverlay
                } // 结束代码块
            } // 结束代码块
            message.contains("缓冲") -> { // 执行语句
                if (playbackUiState == PlaybackUiState.CONNECTING || // 条件判断
                    playbackUiState == PlaybackUiState.PLAYING || // 执行语句
                    playbackUiState == PlaybackUiState.BUFFERING // 执行语句
                ) { // 执行语句
                    playbackUiState = PlaybackUiState.BUFFERING // 赋值 playbackUiState
                    scheduleBufferingOverlay(channelName) // 调用 scheduleBufferingOverlay
                } // 结束代码块
            } // 结束代码块
            message.startsWith("播放异常") -> { // 执行语句
                cancelBufferingOverlay() // 调用 cancelBufferingOverlay
                playbackUiState = PlaybackUiState.CONNECTING // 赋值 playbackUiState
                showLoadingOverlay("播放异常，正在重新连接", showProgress = true) // 赋值 showLoadingOverlay("播...
            } // 结束代码块
            message.startsWith("已停止") -> { // 执行语句
                cancelBufferingOverlay() // 调用 cancelBufferingOverlay
                playbackUiState = PlaybackUiState.STOPPED // 赋值 playbackUiState
                showLoadingOverlay("已停止，可选择频道重新播放", showProgress = false) // 赋值 showLoadingOverlay("已...
            } // 结束代码块
            message.startsWith("播放已停止") || message.startsWith("播放结束") -> { // 执行语句
                if (playbackUiState != PlaybackUiState.CONNECTING) { // 条件判断
                    cancelBufferingOverlay() // 调用 cancelBufferingOverlay
                    playbackUiState = PlaybackUiState.STOPPED // 赋值 playbackUiState
                    showLoadingOverlay("已停止，可选择频道重新播放", showProgress = false) // 赋值 showLoadingOverlay("已...
                } // 结束代码块
            } // 结束代码块
            message.startsWith("鉴权页错误") -> Log.w(tag, "忽略网页内部脚本错误") // 执行语句
            message.startsWith("央视备选页加载失败") -> { // 执行语句
                cancelBufferingOverlay() // 调用 cancelBufferingOverlay
                playbackUiState = PlaybackUiState.CONNECTING // 赋值 playbackUiState
                showLoadingOverlay("央视备选网络中断，准备重连", showProgress = true) // 赋值 showLoadingOverlay("央...
                scheduleFallbackPageRetry() // 调用 scheduleFallbackPageRetry
            } // 结束代码块
            message.startsWith("播放错误") -> { // 执行语句
                cancelBufferingOverlay() // 调用 cancelBufferingOverlay
                if (qualityLadder.size > 1) { // 条件判断
                    showLoadingOverlay("播放失败，正在降低清晰度", showProgress = true) // 赋值 showLoadingOverlay("播...
                } // 结束代码块
            } // 结束代码块
            message.contains("地区限制") ||
                message.contains("访问受限") ||
                message.startsWith("官方页面加载失败") -> {
                channelRestricted = true
                cancelFirstFrameTimeout()
                cancelBufferingOverlay()
                cancelFallbackPageRetry()
                playbackUiState = PlaybackUiState.ERROR
                val display = if (channelName.isNotBlank()) {
                    "$channelName · $message"
                } else {
                    message
                }
                showLoadingOverlay(display, showProgress = false)
            }
            message.contains("错误") || // 执行语句
                message.contains("失败") || // 执行语句
                message.contains("无法") || // 执行语句
                message.contains("断开") || // 执行语句
                message.contains("不受支持") -> { // 执行语句
                cancelBufferingOverlay() // 调用 cancelBufferingOverlay
                playbackUiState = PlaybackUiState.ERROR // 赋值 playbackUiState
                showLoadingOverlay("播放失败，请重新选择频道", showProgress = false) // 赋值 showLoadingOverlay("播...
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun scheduleBufferingOverlay(channelName: String) { // 定义函数 scheduleBufferingOverlay
        cancelBufferingOverlay() // 调用 cancelBufferingOverlay
        if (loadingOverlay.visibility == View.VISIBLE) { // 条件判断
            showLoadingOverlay("正在缓冲 · $channelName") // 调用 showLoadingOverlay
            return // 返回结果
        } // 结束代码块
        val pid = currentChannel?.pid // 声明只读变量 pid
        val runnable = Runnable { // 声明只读变量 runnable
            bufferingOverlayRunnable = null // 赋值 bufferingOverlayRunnable
            if ( // 条件判断
                playbackUiState == PlaybackUiState.BUFFERING && // 执行语句
                currentChannel?.pid == pid // 执行语句
            ) { // 执行语句
                showLoadingOverlay("正在缓冲 · $channelName") // 调用 showLoadingOverlay
            } // 结束代码块
        } // 结束代码块
        bufferingOverlayRunnable = runnable // 赋值 bufferingOverlayRunnable
        handler.postDelayed(runnable, 600) // 执行语句
    } // 结束代码块

    private fun cancelBufferingOverlay() { // 定义函数 cancelBufferingOverlay
        bufferingOverlayRunnable?.let(handler::removeCallbacks) // 执行语句
        bufferingOverlayRunnable = null // 赋值 bufferingOverlayRunnable
    } // 结束代码块

    private fun showLoadingOverlay(message: String, showProgress: Boolean = true) { // 定义函数 showLoadingOverlay
        if (!::loadingOverlay.isInitialized) return // 条件判断
        statusView.text = PlaybackStatusText.forDisplay(this, message) // 赋值 statusView.text
        loadingIndicator.visibility = if (showProgress) View.VISIBLE else View.GONE // 赋值 loadingIndicator.visi...
        loadingOverlay.visibility = View.VISIBLE // 赋值 loadingOverlay.visibi...
        if (!::drawer.isInitialized || drawer.visibility != View.VISIBLE) { // 条件判断
            loadingOverlay.bringToFront() // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun hideLoadingOverlay() { // 定义函数 hideLoadingOverlay
        if (::loadingOverlay.isInitialized) { // 条件判断
            loadingOverlay.visibility = View.GONE // 赋值 loadingOverlay.visibi...
        } // 结束代码块
    } // 结束代码块

    private fun setOfficialPlayerMode(enabled: Boolean) { // 定义函数 setOfficialPlayerMode
        webHost.layoutParams = if (enabled) { // 赋值 webHost.layoutParams
            FrameLayout.LayoutParams( // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            FrameLayout.LayoutParams(1, 1, Gravity.END or Gravity.BOTTOM) // 执行语句
        } // 结束代码块
        webHost.isFocusable = enabled // 赋值 webHost.isFocusable
        webHost.isClickable = enabled // 赋值 webHost.isClickable
        webHost.visibility = View.VISIBLE // 赋值 webHost.visibility
        if (enabled) { // 条件判断
            webHost.bringToFront() // 执行语句
        } // 结束代码块
        if (::drawer.isInitialized && drawer.visibility == View.VISIBLE) { // 条件判断
            drawer.bringToFront() // 执行语句
        } else if ( // 否则若满足条件
            ::loadingOverlay.isInitialized && // 执行语句
            loadingOverlay.visibility == View.VISIBLE // 执行语句
        ) { // 执行语句
            loadingOverlay.bringToFront() // 执行语句
        } // 结束代码块
        if (::authBridge.isInitialized) { // 条件判断
            authBridge.setOfficialPlayerMode(enabled) // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun resolveInitialChannel(): Channel { // 定义函数 resolveInitialChannel
        val lastPid = preferences.getString("last_pid", null) // 声明只读变量 lastPid
        return channels.firstOrNull { it.pid == lastPid } // 返回结果
            ?: channels.firstOrNull { it.pid == ChannelRepository.DEFAULT_PID } // 执行语句
            ?: channels.firstOrNull() // 执行语句
            ?: ChannelRepository.fallbackChannels().first() // 执行语句
    } // 结束代码块

    private fun showChannelDrawer() { // 定义函数 showChannelDrawer
        if (!::drawer.isInitialized) return // 条件判断
        if (drawer.visibility == View.VISIBLE) { // 条件判断
            resetDrawerAutoHide() // 调用 resetDrawerAutoHide
            return // 返回结果
        } // 结束代码块
        setDrawerGuideVisible(true) // 调用 setDrawerGuideVisible
        drawer.visibility = View.VISIBLE // 赋值 drawer.visibility
        drawer.bringToFront() // 执行语句
        val selected = channels.indexOfFirst { it.pid == currentChannel?.pid } // 声明只读变量 selected
        if (selected >= 0) { // 条件判断
            channelList.setSelection(listPositionForChannel(selected)) // 执行语句
        } // 结束代码块
        (channels.getOrNull(selected) ?: currentChannel)?.let(::scheduleGuideLoad) // 执行语句
        channelList.post { // 执行语句
            if (drawer.visibility == View.VISIBLE) { // 条件判断
                channelList.requestFocusFromTouch() // 执行语句
                channelList.requestFocus() // 执行语句
                centerChannelSelection(selected) // 调用 centerChannelSelection
            } // 结束代码块
        } // 结束代码块
        resetDrawerAutoHide() // 调用 resetDrawerAutoHide
    } // 结束代码块

    private fun centerChannelSelection(position: Int) { // 定义函数 centerChannelSelection
        if (position !in channels.indices || channelList.height <= 0) return // 条件判断
        val rowHeight = channelRowHeight.takeIf { it > 0 } // 声明只读变量 rowHeight
            ?: dp(if (tvMode) 58 else 48) // 执行语句
        val top = ((channelList.height - rowHeight) / 2).coerceAtLeast(0) // 声明只读变量 top
        channelList.setSelectionFromTop(listPositionForChannel(position), top) // 执行语句
    } // 结束代码块

    private fun scheduleGuideLoad(channel: Channel) { // 定义函数 scheduleGuideLoad
        pendingGuideChannel = channel // 赋值 pendingGuideChannel
        guideLoadGeneration += 1 // 执行语句
        handler.removeCallbacks(guideLoadRunnable) // 执行语句
        showGuideLoading(channel) // 调用 showGuideLoading
        handler.postDelayed(guideLoadRunnable, 220) // 执行语句
    } // 结束代码块

    private fun showGuideLoading(channel: Channel) { // 定义函数 showGuideLoading
        if (!::guideTitle.isInitialized) return // 条件判断
        val date = currentGuideDate() // 声明只读变量 date
        guideTitle.text = getString(R.string.guide_title_today) // 赋值 guideTitle.text
        guideSubtitle.text = getString( // 赋值 guideSubtitle.text
            R.string.guide_subtitle, // 执行语句
            channel.name, // 执行语句
            formatGuideDate(date), // 调用 formatGuideDate
        ) // 结束代码块
        guideStatus.text = getString(R.string.guide_loading) // 赋值 guideStatus.text
        guideStatus.visibility = View.VISIBLE // 赋值 guideStatus.visibility
        guideList.visibility = View.GONE // 赋值 guideList.visibility
        guideAdapter.setPrograms(emptyList()) // 执行语句
    } // 结束代码块

    private fun loadGuide(channel: Channel, generation: Int) { // 定义函数 loadGuide
        val date = currentGuideDate() // 声明只读变量 date
        EpgRepository.load(channel.pid, date) { result -> // 执行语句
            handler.post { // 执行语句
                if ( // 条件判断
                    isFinishing || // 执行语句
                    isDestroyed || // 执行语句
                    generation != guideLoadGeneration || // 执行语句
                    pendingGuideChannel?.pid != channel.pid // 执行语句
                ) { // 执行语句
                    return@post // 返回结果
                } // 结束代码块
                result.fold( // 执行语句
                    onSuccess = { programs -> // 赋值 onSuccess
                        guideAdapter.setPrograms(programs) // 执行语句
                        guideSubtitle.text = getString( // 赋值 guideSubtitle.text
                            R.string.guide_subtitle, // 执行语句
                            channel.name, // 执行语句
                            formatGuideDate(date), // 调用 formatGuideDate
                        ) // 结束代码块
                        if (programs.isEmpty()) { // 条件判断
                            guideStatus.text = getString(R.string.guide_empty_today) // 赋值 guideStatus.text
                            guideStatus.visibility = View.VISIBLE // 赋值 guideStatus.visibility
                            guideList.visibility = View.GONE // 赋值 guideList.visibility
                        } else { // 否则分支
                            guideStatus.visibility = View.GONE // 赋值 guideStatus.visibility
                            guideList.visibility = View.VISIBLE // 赋值 guideList.visibility
                            guideList.setSelection( // 执行语句
                                (guideAdapter.focusPosition - 1).coerceAtLeast(0) // 执行语句
                            ) // 结束代码块
                        } // 结束代码块
                    }, // 结束代码块
                    onFailure = { // 赋值 onFailure
                        guideStatus.text = getString(R.string.guide_load_failed) // 赋值 guideStatus.text
                        guideStatus.visibility = View.VISIBLE // 赋值 guideStatus.visibility
                        guideList.visibility = View.GONE // 赋值 guideList.visibility
                    }, // 结束代码块
                ) // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun currentGuideDate(): String = // 定义函数 currentGuideDate
        SimpleDateFormat("yyyyMMdd", Locale.US).apply { // 调用 SimpleDateFormat
            timeZone = TimeZone.getTimeZone("Asia/Shanghai") // 赋值 timeZone
        }.format(Date()) // 执行语句

    private fun formatGuideDate(date: String): String = runCatching { // 定义函数 formatGuideDate
        val parser = SimpleDateFormat("yyyyMMdd", Locale.US).apply { // 声明只读变量 parser
            timeZone = TimeZone.getTimeZone("Asia/Shanghai") // 赋值 timeZone
        } // 结束代码块
        val locale = ConfigurationCompat.getLocales(resources.configuration)[0] // 声明只读变量 locale
            ?: Locale.getDefault() // 执行语句
        val formatter = SimpleDateFormat( // 声明只读变量 formatter
            DateFormat.getBestDateTimePattern(locale, "MMMdEEEE"), // 执行语句
            locale, // 执行语句
        ).apply { // 执行语句
            timeZone = TimeZone.getTimeZone("Asia/Shanghai") // 赋值 timeZone
        } // 结束代码块
        formatter.format(parser.parse(date) ?: Date()) // 执行语句
    }.getOrDefault(date) // 执行语句

    private fun selectChannel(channel: Channel) { // 定义函数 selectChannel
        val now = android.os.SystemClock.elapsedRealtime() // 声明只读变量 now
        if (channel.pid == lastChannelPickPid && now - lastChannelPickAt < 400L) return // 条件判断
        lastChannelPickPid = channel.pid // 赋值 lastChannelPickPid
        lastChannelPickAt = now // 赋值 lastChannelPickAt
        startAuth(channel) // 调用 startAuth
        val position = channels.indexOfFirst { it.pid == channel.pid } // 声明只读变量 position
        scheduleGuideLoad(channel) // 调用 scheduleGuideLoad
        channelList.post { // 执行语句
            if (drawer.visibility != View.VISIBLE) return@post // 条件判断
            if (position >= 0) { // 条件判断
                channelList.setSelection(listPositionForChannel(position)) // 执行语句
                centerChannelSelection(position) // 调用 centerChannelSelection
            } // 结束代码块
            channelList.requestFocusFromTouch() // 执行语句
            channelList.requestFocus() // 执行语句
        } // 结束代码块
        resetDrawerAutoHide() // 调用 resetDrawerAutoHide
    } // 结束代码块

    private fun moveChannelSelection(direction: Int) { // 定义函数 moveChannelSelection
        if (channels.isEmpty()) return // 条件判断
        val last = channels.lastIndex // 声明只读变量 last
        val selected = channelIndexFromListPosition(channelList.selectedItemPosition) // 声明只读变量 selected
        val current = if (selected in 0..last) { // 声明只读变量 current
            selected // 执行语句
        } else { // 否则分支
            channels.indexOfFirst { it.pid == currentChannel?.pid }.coerceAtLeast(0) // 执行语句
        } // 结束代码块
        val target = (current + direction).coerceIn(0, last) // 声明只读变量 target
        channelList.setSelection(listPositionForChannel(target)) // 执行语句
        centerChannelSelection(target) // 调用 centerChannelSelection
        scheduleGuideLoad(channels[target]) // 调用 scheduleGuideLoad
    } // 结束代码块

    private fun hideChannelDrawer() { // 定义函数 hideChannelDrawer
        handler.removeCallbacks(drawerAutoHideRunnable) // 执行语句
        handler.removeCallbacks(guideLoadRunnable) // 执行语句
        guideLoadGeneration += 1 // 执行语句
        pendingGuideChannel = null // 赋值 pendingGuideChannel
        if (::drawer.isInitialized) { // 条件判断
            drawer.visibility = View.GONE // 赋值 drawer.visibility
        } // 结束代码块
        if ( // 条件判断
            ::loadingOverlay.isInitialized && // 执行语句
            loadingOverlay.visibility == View.VISIBLE // 执行语句
        ) { // 执行语句
            loadingOverlay.bringToFront() // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun dismissDrawerStep() { // 定义函数 dismissDrawerStep
        if (!::drawer.isInitialized || drawer.visibility != View.VISIBLE) return // 条件判断
        if (::guidePane.isInitialized && guidePane.visibility == View.VISIBLE) { // 条件判断
            setDrawerGuideVisible(false) // 调用 setDrawerGuideVisible
            guideList.clearFocus() // 执行语句
            channelList.requestFocus() // 执行语句
            resetDrawerAutoHide() // 调用 resetDrawerAutoHide
        } else { // 否则分支
            hideChannelDrawer() // 调用 hideChannelDrawer
        } // 结束代码块
    } // 结束代码块

    private fun setDrawerGuideVisible(visible: Boolean) { // 定义函数 setDrawerGuideVisible
        if (!::guidePane.isInitialized || !::drawerSeparator.isInitialized) return // 条件判断
        guidePane.visibility = if (visible) View.VISIBLE else View.GONE // 赋值 guidePane.visibility
        drawerSeparator.visibility = if (visible) View.VISIBLE else View.GONE // 赋值 drawerSeparator.visib...
        applyDrawerWidth(visible) // 调用 applyDrawerWidth
    } // 结束代码块

    private fun resetDrawerAutoHide() { // 定义函数 resetDrawerAutoHide
        handler.removeCallbacks(drawerAutoHideRunnable) // 执行语句
        if (::drawer.isInitialized && drawer.visibility == View.VISIBLE) { // 条件判断
            handler.postDelayed(drawerAutoHideRunnable, DRAWER_AUTO_HIDE_MS) // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun isChannelToggleKey(keyCode: Int): Boolean = // 定义函数 isChannelToggleKey
        keyCode == KeyEvent.KEYCODE_DPAD_CENTER || // 执行语句
            keyCode == KeyEvent.KEYCODE_ENTER || // 执行语句
            keyCode == KeyEvent.KEYCODE_NUMPAD_ENTER // 执行语句

    companion object { // 执行语句
        private const val DRAWER_AUTO_HIDE_MS = 5_000L // 声明只读变量 DRAWER_AUTO_HIDE_MS
        private const val TAP_SLOP_DP = 24 // 声明只读变量 TAP_SLOP_DP
        private const val CCTV_FALLBACK_TIMEOUT_MS = 10_000L // 声明只读变量 CCTV_FALLBACK_TIMEOUT_MS
        private const val CCTV_WEB_FALLBACK_ENABLED = false // 声明只读变量 CCTV_WEB_FALLBACK_ENABLED
        private const val QUALITY_REQUEST_TIMEOUT_MS = 10_000L // 声明只读变量 QUALITY_REQUEST_TIMEOUT_MS
        private const val PLAYBACK_START_TIMEOUT_MS = 15_000L // 声明只读变量 PLAYBACK_START_TIMEOUT_MS
        private const val HEALTH_POLL_INTERVAL_MS = 1_000L // 声明只读变量 HEALTH_POLL_INTERVAL_MS
        private const val NATIVE_HEALTH_STALL_MS = 6_000L // 声明只读变量 NATIVE_HEALTH_STALL_MS
        private const val OFFICIAL_PRIMARY_STALL_MS = 8_000L // 声明只读变量 OFFICIAL_PRIMARY_STALL_MS
        private const val OFFICIAL_FALLBACK_STALL_MS = 18_000L // 声明只读变量 OFFICIAL_FALLBACK_STALL_MS
        private const val OFFICIAL_START_RECOVERY_MS = 16_000L // 声明只读变量 OFFICIAL_START_RECOVERY_MS
        private const val OFFICIAL_FALLBACK_START_MS = 30_000L // 声明只读变量 OFFICIAL_FALLBACK_START_MS
        private const val HEALTH_ACTION_COOLDOWN_MS = 6_000L // 声明只读变量 HEALTH_ACTION_COOLDOWN_MS
        private const val HEALTH_STAGE_RESET_MS = 45_000L // 声明只读变量 HEALTH_STAGE_RESET_MS
        private const val AV_SYNC_HOLD_MS = 3_000L // 声明只读变量 AV_SYNC_HOLD_MS
        private const val AV_SYNC_THRESHOLD_SECONDS = 1.5 // 声明只读变量 AV_SYNC_THRESHOLD_SECONDS
        private const val FALLBACK_PAGE_RETRY_MS = 6_000L // 声明只读变量 FALLBACK_PAGE_RETRY_MS
        private const val MAX_FALLBACK_PAGE_RETRIES = 8 // 声明只读变量 MAX_FALLBACK_PAGE_RETRIES
        private const val DEFAULT_VIDEO_ASPECT_RATIO = 16f / 9f // 声明只读变量 DEFAULT_VIDEO_ASPECT_RATIO
        private const val MIN_VIDEO_ASPECT_RATIO = 0.2f // 声明只读变量 MIN_VIDEO_ASPECT_RATIO
        private const val MAX_VIDEO_ASPECT_RATIO = 5f // 声明只读变量 MAX_VIDEO_ASPECT_RATIO
    } // 结束代码块

    private fun requestNotificationPermission() { // 定义函数 requestNotificationPermission
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && // 条件判断
            ContextCompat.checkSelfPermission( // 执行语句
                this, // 执行语句
                Manifest.permission.POST_NOTIFICATIONS, // 执行语句
            ) != PackageManager.PERMISSION_GRANTED // 执行语句
        ) { // 执行语句
            requestPermissions( // 调用 requestPermissions
                arrayOf(Manifest.permission.POST_NOTIFICATIONS), // 调用 arrayOf
                1001, // 执行语句
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun hideSystemBars() { // 定义函数 hideSystemBars
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) { // 条件判断
            window.setDecorFitsSystemWindows(false) // 执行语句
            window.decorView.windowInsetsController?.let { controller -> // 执行语句
                controller.hide(WindowInsets.Type.systemBars()) // 执行语句
                controller.systemBarsBehavior = // 执行语句
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE // 执行语句
            } // 结束代码块
        } else { // 否则分支
            @Suppress("DEPRECATION") // 注解/属性标记
            window.decorView.systemUiVisibility = ( // 赋值 window.decorView.syst...
                View.SYSTEM_UI_FLAG_FULLSCREEN or // 执行语句
                    View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or // 执行语句
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or // 执行语句
                    View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or // 执行语句
                    View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or // 执行语句
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE // 执行语句
                ) // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun enableDeviceOwnerKioskIfPossible() { // 定义函数 enableDeviceOwnerKioskIfPossible
        if (!tvMode) return // 条件判断
        val devicePolicyManager = getSystemService(DevicePolicyManager::class.java) ?: return // 声明只读变量 devicePolicyManager
        if (!devicePolicyManager.isDeviceOwnerApp(packageName)) return // 条件判断

        val kioskAlias = ComponentName(packageName, "com.ysp.live.ui.KioskHomeAlias") // 声明只读变量 kioskAlias
        val aliasExists = runCatching { // 声明只读变量 aliasExists
            packageManager.getActivityInfo(kioskAlias, 0) // 执行语句
        }.isSuccess // 执行语句
        if (!aliasExists) return // 条件判断

        val admin = ComponentName(packageName, "com.ysp.live.kiosk.YspDeviceAdminReceiver") // 声明只读变量 admin
        runCatching { // 执行语句
            devicePolicyManager.setLockTaskPackages(admin, arrayOf(packageName)) // 执行语句
            val homeFilter = IntentFilter(Intent.ACTION_MAIN).apply { // 声明只读变量 homeFilter
                addCategory(Intent.CATEGORY_HOME) // 调用 addCategory
                addCategory(Intent.CATEGORY_DEFAULT) // 调用 addCategory
            } // 结束代码块
            devicePolicyManager.addPersistentPreferredActivity( // 执行语句
                admin, // 执行语句
                homeFilter, // 执行语句
                kioskAlias, // 执行语句
            ) // 结束代码块
            startLockTask() // 调用 startLockTask
            Log.i(tag, "Device Owner Kiosk 模式已启用") // 执行语句
        }.onFailure { error -> // 执行语句
            Log.w(tag, "Device Owner Kiosk 启用失败: ${error.javaClass.simpleName}") // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun dp(value: Int): Int = // 定义函数 dp
        (value * resources.displayMetrics.density).toInt() // 执行语句

    private class EpgAdapter( // 定义类 EpgAdapter
        private val tvMode: Boolean, // 声明只读变量 tvMode
    ) : BaseAdapter() { // 执行语句
        private var programs: List<EpgProgram> = emptyList() // 声明可变变量 programs
        private var currentPosition = -1 // 声明可变变量 currentPosition
        private var rowHeightPx = dp(if (tvMode) 52 else 42) // 声明可变变量 rowHeightPx
        var focusPosition = 0 // 声明可变变量 focusPosition
            private set // 执行语句

        fun setRowHeightPx(height: Int) { // 定义函数 setRowHeightPx
            if (height <= 0 || rowHeightPx == height) return // 条件判断
            rowHeightPx = height // 赋值 rowHeightPx
            notifyDataSetChanged() // 调用 notifyDataSetChanged
        } // 结束代码块

        fun setPrograms(value: List<EpgProgram>) { // 定义函数 setPrograms
            programs = value // 赋值 programs
            val now = System.currentTimeMillis() / 1000L // 声明只读变量 now
            currentPosition = programs.indexOfFirst { // 赋值 currentPosition
                now >= it.startTime && now < it.endTime // 执行语句
            } // 结束代码块
            val nextPosition = programs.indexOfFirst { it.endTime > now } // 声明只读变量 nextPosition
            focusPosition = when { // 赋值 focusPosition
                currentPosition >= 0 -> currentPosition // 执行语句
                nextPosition >= 0 -> nextPosition // 执行语句
                programs.isNotEmpty() -> programs.lastIndex // 执行语句
                else -> 0 // 否则分支
            } // 结束代码块
            notifyDataSetChanged() // 调用 notifyDataSetChanged
        } // 结束代码块

        override fun getCount(): Int = programs.size // 定义函数 getCount

        override fun getItem(position: Int): EpgProgram = programs[position] // 定义函数 getItem

        override fun getItemId(position: Int): Long = // 定义函数 getItemId
            programs[position].id.hashCode().toLong() // 执行语句

        override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View { // 定义函数 getView
            val view = (convertView as? TextView) ?: TextView(parent?.context).apply { // 声明只读变量 view
                isFocusable = false // 赋值 isFocusable
                isClickable = false // 赋值 isClickable
                gravity = Gravity.CENTER_VERTICAL // 赋值 gravity
                setTextColor(0xFFE8F2FF.toInt()) // 调用 setTextColor
                setPadding(dp(8), 0, dp(8), 0) // 调用 setPadding
                maxLines = 1 // 赋值 maxLines
                ellipsize = TextUtils.TruncateAt.END // 赋值 ellipsize
                background = programRowBackground() // 赋值 background
            } // 结束代码块
            val program = getItem(position) // 声明只读变量 program
            val start = program.startLabel.ifBlank { "--:--" } // 声明只读变量 start
            val end = program.endLabel.ifBlank { "--:--" } // 声明只读变量 end
            val isCurrent = position == currentPosition // 声明只读变量 isCurrent
            view.text = buildString { // 赋值 view.text
                if (isCurrent) append("● ") // 条件判断
                append("$start–$end  ${program.title}") // 调用 append
            } // 结束代码块
            view.setTextColor( // 执行语句
                if (isCurrent) 0xFF90CAF9.toInt() else 0xFFE8F2FF.toInt() // 条件判断
            ) // 结束代码块
            view.setTypeface( // 执行语句
                Typeface.DEFAULT, // 执行语句
                if (isCurrent) Typeface.BOLD else Typeface.NORMAL, // 条件判断
            ) // 结束代码块
            view.setTextSize( // 执行语句
                TypedValue.COMPLEX_UNIT_SP, // 执行语句
                if (tvMode) 18f else 14f, // 条件判断
            ) // 结束代码块
            view.isSelected = isCurrent // 赋值 view.isSelected
            view.layoutParams = AbsListView.LayoutParams( // 赋值 view.layoutParams
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                rowHeightPx, // 执行语句
            ) // 结束代码块
            return view // 返回结果
        } // 结束代码块

        private fun programRowBackground(): StateListDrawable = // 定义函数 programRowBackground
            StateListDrawable().apply { // 调用 StateListDrawable
                addState( // 调用 addState
                    intArrayOf(android.R.attr.state_selected), // 调用 intArrayOf
                    ColorDrawable(0xFF0D47A1.toInt()), // 调用 ColorDrawable
                ) // 结束代码块
                addState(intArrayOf(), ColorDrawable(Color.TRANSPARENT)) // 调用 addState
            } // 结束代码块

        private fun dp(value: Int): Int { // 定义函数 dp
            val density = android.content.res.Resources.getSystem().displayMetrics.density // 声明只读变量 density
            return (value * density).toInt() // 返回结果
        } // 结束代码块
    } // 结束代码块

    private class ChannelAdapter( // 定义类 ChannelAdapter
        private val channels: List<Channel>, // 声明只读变量 channels
        private val tvMode: Boolean, // 声明只读变量 tvMode
        private val onChannelClick: (Channel) -> Unit, // 声明只读变量 onChannelClick
    ) : BaseAdapter() { // 执行语句
        private var selectedPid: String? = null // 声明可变变量 selectedPid
        private var rowHeightPx = dp(if (tvMode) 58 else 48) // 声明可变变量 rowHeightPx

        fun setSelectedPid(pid: String?) { // 定义函数 setSelectedPid
            selectedPid = pid // 赋值 selectedPid
            notifyDataSetChanged() // 调用 notifyDataSetChanged
        } // 结束代码块

        fun setRowHeightPx(height: Int) { // 定义函数 setRowHeightPx
            if (height <= 0 || rowHeightPx == height) return // 条件判断
            rowHeightPx = height // 赋值 rowHeightPx
            notifyDataSetChanged() // 调用 notifyDataSetChanged
        } // 结束代码块

        override fun getCount(): Int = channels.size // 定义函数 getCount

        override fun getItem(position: Int): Channel = channels[position] // 定义函数 getItem

        override fun getItemId(position: Int): Long = position.toLong() // 定义函数 getItemId

        override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View { // 定义函数 getView
            val view = (convertView as? TextView) ?: TextView(parent?.context).apply { // 声明只读变量 view
                isFocusable = true // 赋值 isFocusable
                isFocusableInTouchMode = true // 赋值 isFocusableInTouchMode
                isClickable = true // 赋值 isClickable
                gravity = Gravity.CENTER_VERTICAL // 赋值 gravity
                setTextColor(Color.WHITE) // 调用 setTextColor
                setPadding(dp(20), 0, dp(20), 0) // 调用 setPadding
                maxLines = 1 // 赋值 maxLines
                ellipsize = TextUtils.TruncateAt.END // 赋值 ellipsize
                background = rowBackground() // 赋值 background
            } // 结束代码块
            val channel = getItem(position) // 声明只读变量 channel
            view.text = channel.name // 赋值 view.text
            view.setOnClickListener { onChannelClick(getItem(position)) } // 执行语句
            view.setTextSize( // 执行语句
                TypedValue.COMPLEX_UNIT_SP, // 执行语句
                if (tvMode) 20f else 16f, // 条件判断
            ) // 结束代码块
            val isCurrent = channel.pid == selectedPid // 声明只读变量 isCurrent
            view.isSelected = isCurrent // 赋值 view.isSelected
            view.background = if (isCurrent) { // 赋值 view.background
                currentRowBackground() // 调用 currentRowBackground
            } else { // 否则分支
                rowBackground() // 调用 rowBackground
            } // 结束代码块
            view.layoutParams = AbsListView.LayoutParams( // 赋值 view.layoutParams
                ViewGroup.LayoutParams.MATCH_PARENT, // 执行语句
                rowHeightPx, // 执行语句
            ) // 结束代码块
            return view // 返回结果
        } // 结束代码块

        private fun currentRowBackground(): StateListDrawable = StateListDrawable().apply { // 定义函数 currentRowBackground
            addState( // 调用 addState
                intArrayOf(android.R.attr.state_focused), // 调用 intArrayOf
                ColorDrawable(0xFF1E88E5.toInt()), // 调用 ColorDrawable
            ) // 结束代码块
            addState(intArrayOf(), ColorDrawable(0xFF0D47A1.toInt())) // 调用 addState
        } // 结束代码块

        private fun rowBackground(): StateListDrawable = StateListDrawable().apply { // 定义函数 rowBackground
            addState( // 调用 addState
                intArrayOf(android.R.attr.state_focused), // 调用 intArrayOf
                ColorDrawable(0xFF1E88E5.toInt()), // 调用 ColorDrawable
            ) // 结束代码块
            addState( // 调用 addState
                intArrayOf(android.R.attr.state_selected), // 调用 intArrayOf
                ColorDrawable(0xFF0D47A1.toInt()), // 调用 ColorDrawable
            ) // 结束代码块
            addState(intArrayOf(), ColorDrawable(Color.TRANSPARENT)) // 调用 addState
        } // 结束代码块

        private fun dp(value: Int): Int { // 定义函数 dp
            val density = android.content.res.Resources.getSystem().displayMetrics.density // 声明只读变量 density
            return (value * density).toInt() // 返回结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

