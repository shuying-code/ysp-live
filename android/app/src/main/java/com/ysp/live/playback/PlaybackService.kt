package com.ysp.live.playback // 声明包名

import android.app.Notification // 引入依赖 android.app.Notification
import android.app.NotificationManager // 引入依赖 android.app.NotificationManager
import android.app.PendingIntent // 引入依赖 android.app.PendingIntent
import android.app.Service // 引入依赖 android.app.Service
import android.content.Intent // 引入依赖 android.content.Intent
import android.content.pm.ServiceInfo // 引入依赖 android.content.pm.ServiceInfo
import android.os.Binder // 引入依赖 android.os.Binder
import android.os.Build // 引入依赖 android.os.Build
import android.os.Handler // 引入依赖 android.os.Handler
import android.os.IBinder // 引入依赖 android.os.IBinder
import android.os.Looper // 引入依赖 android.os.Looper
import android.util.Log // 引入依赖 android.util.Log
import android.view.Surface // 引入依赖 android.view.Surface
import com.ysp.live.R // 引入依赖 com.ysp.live.R
import com.ysp.live.ui.LaunchTarget // 引入依赖 com.ysp.live.ui.LaunchTarget

/**
 * Foreground media service. The actual decoding and rendering is libmpv;
 * this class owns the process lifetime, notification and Activity binding.
 */
class PlaybackService : Service(), LibMpvPlayer.Listener { // 定义类 PlaybackService
    companion object { // 执行语句
        const val ACTION_PLAY = "com.ysp.live.action.PLAY" // 声明只读变量 ACTION_PLAY
        const val ACTION_WAITING = "com.ysp.live.action.WAITING" // 声明只读变量 ACTION_WAITING
        const val ACTION_STOP_PLAYBACK = "com.ysp.live.action.STOP_PLAYBACK" // 声明只读变量 ACTION_STOP_PLAYBACK
        const val ACTION_STOP_SERVICE = "com.ysp.live.action.STOP_SERVICE" // 声明只读变量 ACTION_STOP_SERVICE
        const val EXTRA_URL = "com.ysp.live.extra.URL" // 声明只读变量 EXTRA_URL
        const val EXTRA_TITLE = "com.ysp.live.extra.TITLE" // 声明只读变量 EXTRA_TITLE
        const val EXTRA_PID = "com.ysp.live.extra.PID" // 声明只读变量 EXTRA_PID
        private const val NOTIFICATION_ID = 4100 // 声明只读变量 NOTIFICATION_ID
        private const val TAG = "YspLive" // 声明只读变量 TAG
    } // 结束代码块

    inner class LocalBinder : Binder() { // 定义类 LocalBinder
        fun service(): PlaybackService = this@PlaybackService // 定义函数 service
    } // 结束代码块

    private val binder = LocalBinder() // 声明只读变量 binder
    private val mainHandler = Handler(Looper.getMainLooper()) // 声明只读变量 mainHandler
    private lateinit var player: LibMpvPlayer // 声明可变变量 player
    private var lastNotificationText: String? = null // 声明可变变量 lastNotificationText

    var currentPid: String? = null // 声明可变变量 currentPid
        private set // 执行语句
    var currentTitle: String = "" // 声明可变变量 currentTitle
        private set // 执行语句
    var statusListener: ((String) -> Unit)? = null // 声明可变变量 statusListener
    var endedListener: (() -> Unit)? = null // 声明可变变量 endedListener
    var errorListener: ((String) -> Unit)? = null // 声明可变变量 errorListener
    var videoSizeListener: ((Int, Int) -> Unit)? = null // 声明可变变量 videoSizeListener
    var healthListener: ((PlaybackHealth) -> Unit)? = null // 声明可变变量 healthListener

    val hasMedia: Boolean // 声明只读变量 hasMedia
        get() = currentPid != null // 赋值 get()

    override fun onCreate() { // 定义函数 onCreate
        super.onCreate() // 执行语句
        NotificationChannels.ensure(this) // 执行语句
        player = LibMpvPlayer(this, this) // 赋值 player
        if (currentTitle.isBlank()) currentTitle = getString(R.string.live) // 条件判断
        val notificationText = getString(R.string.notification_preparing_mpv) // 声明只读变量 notificationText
        lastNotificationText = notificationText // 赋值 lastNotificationText
        startForegroundCompat(buildNotification(notificationText)) // 调用 startForegroundCompat
        player.start() // 执行语句
    } // 结束代码块

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int { // 定义函数 onStartCommand
        when (intent?.action) { // 分支匹配
            ACTION_PLAY -> { // 执行语句
                val url = intent.getStringExtra(EXTRA_URL) // 声明只读变量 url
                val title = intent.getStringExtra(EXTRA_TITLE) ?: getString(R.string.live) // 声明只读变量 title
                val pid = intent.getStringExtra(EXTRA_PID) // 声明只读变量 pid
                if (!url.isNullOrBlank()) { // 条件判断
                    play(url, title, pid) // 调用 play
                } // 结束代码块
            } // 结束代码块
            ACTION_WAITING -> updateNotification(getString(R.string.notification_waiting_for_app)) // 执行语句
            ACTION_STOP_PLAYBACK -> stopPlayback() // 执行语句
            ACTION_STOP_SERVICE -> { // 执行语句
                stopPlayback() // 调用 stopPlayback
                stopSelf() // 调用 stopSelf
            } // 结束代码块
        } // 结束代码块
        return START_NOT_STICKY // 返回结果
    } // 结束代码块

    override fun onBind(intent: Intent?): IBinder = binder // 定义函数 onBind

    fun play(url: String, title: String, pid: String?) { // 定义函数 play
        currentPid = pid // 赋值 currentPid
        currentTitle = title // 赋值 currentTitle
        updateNotification(getString(R.string.notification_connecting, title)) // 调用 updateNotification
        player.play(url, title, pid) // 执行语句
    } // 结束代码块

    fun attachSurface(surface: Surface, width: Int, height: Int) { // 定义函数 attachSurface
        if (::player.isInitialized) player.attachSurface(surface, width, height) // 条件判断
    } // 结束代码块

    fun resizeSurface(width: Int, height: Int) { // 定义函数 resizeSurface
        if (::player.isInitialized) player.resizeSurface(width, height) // 条件判断
    } // 结束代码块

    fun detachSurface() { // 定义函数 detachSurface
        if (::player.isInitialized) player.detachSurface() // 条件判断
    } // 结束代码块

    fun pausePlayback() { // 定义函数 pausePlayback
        if (::player.isInitialized) player.pause() // 条件判断
    } // 结束代码块

    fun seekToLiveEdge(): Boolean = // 定义函数 seekToLiveEdge
        if (::player.isInitialized) player.seekToLiveEdge() else false // 条件判断

    fun stopPlayback() { // 定义函数 stopPlayback
        if (::player.isInitialized) player.stop() // 条件判断
        currentPid = null // 赋值 currentPid
        currentTitle = getString(R.string.notification_playback_stopped) // 赋值 currentTitle
        updateNotification(getString(R.string.notification_playback_stopped)) // 调用 updateNotification
    } // 结束代码块

    override fun onStatus(text: String) { // 定义函数 onStatus
        updateNotification(PlaybackStatusText.forDisplay(this, text)) // 调用 updateNotification
        mainHandler.post { statusListener?.invoke(text) } // 执行语句
    } // 结束代码块

    override fun onEnded() { // 定义函数 onEnded
        currentPid = null // 赋值 currentPid
        updateNotification(getString(R.string.notification_playback_ended)) // 调用 updateNotification
        mainHandler.post { // 执行语句
            statusListener?.invoke("播放结束，可重新鉴权") // 执行语句
            endedListener?.invoke() // 执行语句
        } // 结束代码块
    } // 结束代码块

    override fun onError(text: String) { // 定义函数 onError
        Log.w(TAG, "libmpv: $text") // 执行语句
        currentPid = null // 赋值 currentPid
        updateNotification( // 调用 updateNotification
            getString( // 调用 getString
                R.string.notification_playback_error, // 执行语句
                PlaybackStatusText.forDisplay(this, text), // 执行语句
            ) // 结束代码块
        ) // 结束代码块
        mainHandler.post { // 执行语句
            statusListener?.invoke("播放错误：$text") // 执行语句
            errorListener?.invoke(text) // 执行语句
        } // 结束代码块
    } // 结束代码块

    override fun onVideoSize(width: Int, height: Int) { // 定义函数 onVideoSize
        mainHandler.post { // 执行语句
            videoSizeListener?.invoke(width, height) // 执行语句
        } // 结束代码块
    } // 结束代码块

    override fun onHealth(health: PlaybackHealth) { // 定义函数 onHealth
        mainHandler.post { // 执行语句
            healthListener?.invoke(health) // 执行语句
        } // 结束代码块
    } // 结束代码块

    override fun onDestroy() { // 定义函数 onDestroy
        if (::player.isInitialized) player.close() // 条件判断
        statusListener = null // 赋值 statusListener
        endedListener = null // 赋值 endedListener
        errorListener = null // 赋值 errorListener
        videoSizeListener = null // 赋值 videoSizeListener
        healthListener = null // 赋值 healthListener
        @Suppress("DEPRECATION") // 注解/属性标记
        stopForeground(true) // 调用 stopForeground
        super.onDestroy() // 执行语句
    } // 结束代码块

    private fun buildNotification(text: String): Notification { // 定义函数 buildNotification
        val launchIntent = Intent(this, LaunchTarget.activityClass(this)).apply { // 声明只读变量 launchIntent
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP) // 调用 addFlags
        } // 结束代码块
        val contentIntent = PendingIntent.getActivity( // 声明只读变量 contentIntent
            this, // 执行语句
            0, // 执行语句
            launchIntent, // 执行语句
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE, // 执行语句
        ) // 结束代码块
        val stopServiceIntent = PendingIntent.getService( // 声明只读变量 stopServiceIntent
            this, // 执行语句
            1, // 执行语句
            Intent(this, PlaybackService::class.java).setAction(ACTION_STOP_SERVICE), // 调用 Intent
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE, // 执行语句
        ) // 结束代码块
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) { // 声明只读变量 builder
            Notification.Builder(this, NotificationChannels.PLAYBACK_CHANNEL) // 执行语句
        } else { // 否则分支
            @Suppress("DEPRECATION") // 注解/属性标记
            Notification.Builder(this) // 执行语句
        } // 结束代码块
        return builder // 返回结果
            .setSmallIcon(android.R.drawable.ic_media_play) // 执行语句
            .setContentTitle(getString(R.string.app_name)) // 执行语句
            .setContentText(text) // 执行语句
            .setContentIntent(contentIntent) // 执行语句
            .setOngoing(true) // 执行语句
            .setOnlyAlertOnce(true) // 执行语句
            .addAction( // 执行语句
                android.R.drawable.ic_media_pause, // 执行语句
                getString(R.string.notification_stop), // 调用 getString
                stopServiceIntent, // 执行语句
            ) // 结束代码块
            .build() // 执行语句
    } // 结束代码块

    private fun updateNotification(text: String) { // 定义函数 updateNotification
        if (text == lastNotificationText) return // 条件判断
        lastNotificationText = text // 赋值 lastNotificationText
        runCatching { // 执行语句
            getSystemService(NotificationManager::class.java) // 调用 getSystemService
                .notify(NOTIFICATION_ID, buildNotification(text)) // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun startForegroundCompat(notification: Notification) { // 定义函数 startForegroundCompat
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) { // 条件判断
            startForeground( // 调用 startForeground
                NOTIFICATION_ID, // 执行语句
                notification, // 执行语句
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            startForeground(NOTIFICATION_ID, notification) // 调用 startForeground
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
