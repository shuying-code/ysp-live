package com.ysp.live.playback // 声明包名

import android.app.ActivityManager // 引入依赖 android.app.ActivityManager
import android.content.Context // 引入依赖 android.content.Context
import android.os.Handler // 引入依赖 android.os.Handler
import android.os.Looper // 引入依赖 android.os.Looper
import android.os.SystemClock // 引入依赖 android.os.SystemClock
import android.util.Log // 引入依赖 android.util.Log
import android.view.Surface // 引入依赖 android.view.Surface
import io.github.yuroyami.libmpvkt.jni.MpvNative // 引入依赖 io.github.yuroyami.libmpvkt.jni.MpvNa...
import java.nio.ByteBuffer // 引入依赖 java.nio.ByteBuffer
import java.nio.ByteOrder // 引入依赖 java.nio.ByteOrder

data class PlaybackHealth( // 定义类 PlaybackHealth
    val mediaTimeSeconds: Double, // 声明只读变量 mediaTimeSeconds
    val avSyncSeconds: Double?, // 声明只读变量 avSyncSeconds
    val pausedForCache: Boolean, // 声明只读变量 pausedForCache
    val paused: Boolean, // 声明只读变量 paused
    val idle: Boolean, // 声明只读变量 idle
    val loaded: Boolean, // 声明只读变量 loaded
) // 结束代码块

/**
 * Small app-owned wrapper around the libmpv client API.
 *
 * The prebuilt `libmpvkt_jni.so` exposes a stable JNI surface in this package.
 * Keeping this wrapper local avoids pulling the full Kotlin multiplatform
 * wrapper and its coroutine dependency into the TV APK.
 */
class LibMpvPlayer( // 定义类 LibMpvPlayer
    context: Context, // 执行语句
    private val listener: Listener, // 声明只读变量 listener
) { // 执行语句
    interface Listener { // 定义接口 Listener
        fun onStatus(text: String) // 定义函数 onStatus
        fun onEnded() // 定义函数 onEnded
        fun onError(text: String) // 定义函数 onError
        fun onVideoSize(width: Int, height: Int) = Unit // 定义函数 onVideoSize
        fun onHealth(health: PlaybackHealth) = Unit // 定义函数 onHealth
    } // 结束代码块

    private val appContext = context.applicationContext // 声明只读变量 appContext
    private val mainHandler = Handler(Looper.getMainLooper()) // 声明只读变量 mainHandler
    private val lock = Any() // 声明只读变量 lock

    @Volatile // 注解/属性标记
    private var handle = 0L // 声明可变变量 handle

    @Volatile // 注解/属性标记
    private var closing = false // 声明可变变量 closing

    @Volatile // 注解/属性标记
    private var loaded = false // 声明可变变量 loaded

    @Volatile // 注解/属性标记
    private var currentTitle = "直播" // 声明可变变量 currentTitle

    private var surfaceHandle = 0L // 声明可变变量 surfaceHandle
    private var eventThread: Thread? = null // 声明可变变量 eventThread
    private var lastStatus = "" // 声明可变变量 lastStatus
    private var lastInspectAt = 0L // 声明可变变量 lastInspectAt
    private var lastVideoWidth = 0 // 声明可变变量 lastVideoWidth
    private var lastVideoHeight = 0 // 声明可变变量 lastVideoHeight
    private var wasPausedForCache = false // 声明可变变量 wasPausedForCache
    private var suppressEndEventUntil = 0L // 声明可变变量 suppressEndEventUntil

    fun start(): Boolean = synchronized(lock) { // 定义函数 start
        if (handle != 0L) return true // 条件判断

        val started = runCatching { // 声明只读变量 started
            MpvNative.initAndroid(appContext) // 执行语句
            handle = MpvNative.create() // 赋值 handle
            check(handle != 0L) { "mpv_create 返回空句柄" } // 调用 check

            val activityManager = appContext.getSystemService(ActivityManager::class.java) // 声明只读变量 activityManager
            val lowRam = activityManager?.isLowRamDevice == true || // 声明只读变量 lowRam
                (activityManager?.memoryClass ?: 256) <= 192 // 执行语句

            setOption("osc", "no") // 调用 setOption
            setOption("input-default-bindings", "no") // 调用 setOption
            setOption("config", "no") // 调用 setOption
            setOption("ytdl", "no") // 调用 setOption
            setOption("keep-open", "no") // 调用 setOption
            setOption("force-window", "no") // 调用 setOption
            setOption("keepaspect", "yes") // 调用 setOption
            setOption("panscan", "0") // 调用 setOption
            setOption("vo", "null") // 调用 setOption
            setOption("gpu-context", "android") // 调用 setOption
            setOption("opengl-es", "yes") // 调用 setOption
            setOption("hwdec", "auto-safe") // 调用 setOption
            setOption("cache", "yes") // 调用 setOption
            setOption("cache-secs", if (lowRam) "3" else "6") // 调用 setOption
            setOption("cache-pause", "yes") // 调用 setOption
            setOption("cache-pause-wait", if (lowRam) "1.6" else "1.2") // 调用 setOption
            setOption("demuxer-readahead-secs", if (lowRam) "2" else "3") // 调用 setOption
            setOption("demuxer-max-bytes", if (lowRam) "24MiB" else "64MiB") // 调用 setOption
            setOption("demuxer-max-back-bytes", if (lowRam) "6MiB" else "16MiB") // 调用 setOption
            setOption("network-timeout", "20") // 调用 setOption
            setOption("video-sync", "audio") // 调用 setOption
            setOption("audio-pitch-correction", "yes") // 调用 setOption
            setOption("user-agent", USER_AGENT) // 调用 setOption
            setOption("http-header-fields", "Referer: https://yangshipin.cn/") // 调用 setOption

            val result = MpvNative.initialize(handle) // 声明只读变量 result
            check(result >= 0) { // 调用 check
                "mpv_initialize 失败: ${MpvNative.errorString(result)}" // 执行语句
            } // 结束代码块
            MpvNative.requestLogMessages(handle, "warn") // 执行语句

            closing = false // 赋值 closing
            eventThread = Thread(::eventLoop, "ysp-mpv-events").apply { // 赋值 eventThread
                isDaemon = true // 赋值 isDaemon
                start() // 调用 start
            } // 结束代码块
            true // 执行语句
        }.getOrElse { error -> // 执行语句
            Log.e(TAG, "libmpv 初始化失败", error) // 执行语句
            handle = 0L // 赋值 handle
            false // 执行语句
        } // 结束代码块

        if (!started) { // 条件判断
            listener.onError("libmpv 初始化失败，请检查 ABI 和原生库") // 执行语句
        } // 结束代码块
        started // 执行语句
    } // 结束代码块

    fun attachSurface(surface: Surface, width: Int, height: Int) { // 定义函数 attachSurface
        synchronized(lock) { // 调用 synchronized
            if (handle == 0L || !surface.isValid) return // 条件判断
            detachSurfaceLocked() // 调用 detachSurfaceLocked
            surfaceHandle = MpvNative.surfaceHandle(surface) // 赋值 surfaceHandle
            val result = MpvNative.setOptionNode( // 声明只读变量 result
                handle, // 执行语句
                "wid", // 执行语句
                encodeInt64(surfaceHandle), // 调用 encodeInt64
            ) // 结束代码块
            if (result < 0) { // 条件判断
                MpvNative.releaseSurfaceHandle(surfaceHandle) // 执行语句
                surfaceHandle = 0L // 赋值 surfaceHandle
                listener.onError("无法绑定视频 Surface") // 执行语句
                return // 返回结果
            } // 结束代码块
            val forceWindowResult = MpvNative.setOptionString(handle, "force-window", "yes") // 声明只读变量 forceWindowResult
            val voResult = MpvNative.setPropertyString(handle, "vo", "gpu") // 声明只读变量 voResult
            val sizeResult = resizeSurfaceLocked(width, height) // 声明只读变量 sizeResult
            Log.i( // 执行语句
                TAG, // 执行语句
                "绑定 Surface: wid=$result force-window=$forceWindowResult " + // 执行语句
                    "vo=$voResult size=$sizeResult ${surfaceSize(width, height)}", // 执行语句
            ) // 结束代码块
            logState("surface-attached") // 调用 logState
        } // 结束代码块
    } // 结束代码块

    fun resizeSurface(width: Int, height: Int) { // 定义函数 resizeSurface
        synchronized(lock) { // 调用 synchronized
            val result = resizeSurfaceLocked(width, height) // 声明只读变量 result
            if (result >= 0) { // 条件判断
                Log.i(TAG, "调整 Surface: ${surfaceSize(width, height)}") // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fun detachSurface() { // 定义函数 detachSurface
        synchronized(lock) { // 调用 synchronized
            detachSurfaceLocked() // 调用 detachSurfaceLocked
        } // 结束代码块
    } // 结束代码块

    fun play(url: String, title: String, pid: String?) { // 定义函数 play
        if (handle == 0L) { // 条件判断
            listener.onError("播放器尚未初始化") // 执行语句
            return // 返回结果
        } // 结束代码块
        currentTitle = title // 赋值 currentTitle
        wasPausedForCache = false // 赋值 wasPausedForCache
        lastVideoWidth = 0 // 赋值 lastVideoWidth
        lastVideoHeight = 0 // 赋值 lastVideoHeight
        val result = synchronized(lock) { // 声明只读变量 result
            if (loaded) { // 条件判断
                suppressEndEventUntil = SystemClock.elapsedRealtime() + 1_500 // 赋值 suppressEndEventUntil
            } // 结束代码块
            MpvNative.command(handle, arrayOf("loadfile", url, "replace")) // 执行语句
        } // 结束代码块
        if (result < 0) { // 条件判断
            loaded = false // 赋值 loaded
            val reason = runCatching { MpvNative.errorString(result) } // 声明只读变量 reason
                .getOrDefault("未知错误") // 执行语句
            listener.onError("载入直播流失败：$reason") // 执行语句
            return // 返回结果
        } // 结束代码块
        loaded = true // 赋值 loaded
        synchronized(lock) { // 调用 synchronized
            MpvNative.setPropertyString(handle, "pause", "no") // 执行语句
        } // 结束代码块
        reportStatus("正在连接 · $title") // 调用 reportStatus
        logState("loadfile") // 调用 logState
    } // 结束代码块

    fun pause() { // 定义函数 pause
        synchronized(lock) { // 调用 synchronized
            if (handle != 0L) { // 条件判断
                MpvNative.setPropertyString(handle, "pause", "yes") // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fun resume() { // 定义函数 resume
        synchronized(lock) { // 调用 synchronized
            if (handle != 0L) { // 条件判断
                MpvNative.setPropertyString(handle, "pause", "no") // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fun seekToLiveEdge(): Boolean { // 定义函数 seekToLiveEdge
        val result = synchronized(lock) { // 声明只读变量 result
            if (handle == 0L || !loaded) return false // 条件判断
            val seekResult = MpvNative.command( // 声明只读变量 seekResult
                handle, // 执行语句
                arrayOf("seek", "100", "absolute-percent"), // 调用 arrayOf
            ) // 结束代码块
            if (seekResult >= 0) { // 条件判断
                MpvNative.setPropertyString(handle, "pause", "no") // 执行语句
            } // 结束代码块
            seekResult // 执行语句
        } // 结束代码块
        if (result < 0) return false // 条件判断
        reportStatus("正在恢复直播 · $currentTitle") // 调用 reportStatus
        Log.i(TAG, "已跳转到直播沿") // 执行语句
        return true // 返回结果
    } // 结束代码块

    fun stop() { // 定义函数 stop
        loaded = false // 赋值 loaded
        wasPausedForCache = false // 赋值 wasPausedForCache
        synchronized(lock) { // 调用 synchronized
            if (handle != 0L) { // 条件判断
                suppressEndEventUntil = SystemClock.elapsedRealtime() + 1_500 // 赋值 suppressEndEventUntil
                MpvNative.command(handle, arrayOf("stop")) // 执行语句
            } // 结束代码块
        } // 结束代码块
        reportStatus("播放已停止") // 调用 reportStatus
    } // 结束代码块

    fun close() { // 定义函数 close
        val threadToJoin = synchronized(lock) { // 声明只读变量 threadToJoin
            if (handle == 0L) return@synchronized null // 条件判断
            closing = true // 赋值 closing
            detachSurfaceLocked() // 调用 detachSurfaceLocked
            MpvNative.wakeup(handle) // 执行语句
            eventThread // 执行语句
        } // 结束代码块
        threadToJoin?.let { thread -> // 执行语句
            runCatching { thread.join(2_000) } // 执行语句
        } // 结束代码块
        synchronized(lock) { // 调用 synchronized
            if (handle != 0L) { // 条件判断
                runCatching { MpvNative.terminateDestroy(handle) } // 执行语句
                handle = 0L // 赋值 handle
            } // 结束代码块
            eventThread = null // 赋值 eventThread
        } // 结束代码块
    } // 结束代码块

    private fun eventLoop() { // 定义函数 eventLoop
        while (!closing && handle != 0L) { // 条件循环
            val packet = runCatching { MpvNative.waitEvent(handle, 0.5) } // 声明只读变量 packet
                .getOrNull() // 执行语句
            if (packet == null || packet.size < 16) { // 条件判断
                continue // 跳过本轮继续循环
            } // 结束代码块

            val buffer = ByteBuffer.wrap(packet).order(ByteOrder.LITTLE_ENDIAN) // 声明只读变量 buffer
            val eventId = buffer.getInt(0) // 声明只读变量 eventId
            val error = buffer.getInt(12) // 声明只读变量 error
            when (eventId) { // 分支匹配
                1 -> break // 执行语句
                2 -> logMessage(packet) // 执行语句
                7 -> { // 执行语句
                    if (SystemClock.elapsedRealtime() < suppressEndEventUntil) { // 条件判断
                        suppressEndEventUntil = 0L // 赋值 suppressEndEventUntil
                    } else { // 否则分支
                        loaded = false // 赋值 loaded
                        if (error < 0) { // 条件判断
                            val reason = runCatching { MpvNative.errorString(error) } // 声明只读变量 reason
                                .getOrDefault("播放结束") // 执行语句
                            mainHandler.post { listener.onError(reason) } // 执行语句
                        } else { // 否则分支
                            mainHandler.post { listener.onEnded() } // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                8 -> { // 执行语句
                    reportVideoSize() // 调用 reportVideoSize
                    reportStatus("正在播放 · $currentTitle") // 调用 reportStatus
                    logState("file-loaded") // 调用 logState
                } // 结束代码块
            } // 结束代码块

            val now = SystemClock.elapsedRealtime() // 声明只读变量 now
            if (now - lastInspectAt >= 1_000L) { // 条件判断
                lastInspectAt = now // 赋值 lastInspectAt
                inspectState() // 调用 inspectState
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private fun inspectState() { // 定义函数 inspectState
        if (handle == 0L || closing) return // 条件判断
        reportVideoSize() // 调用 reportVideoSize
        val pausedForCache = property("paused-for-cache") == "yes" // 声明只读变量 pausedForCache
        if (pausedForCache) { // 条件判断
            if (!wasPausedForCache) { // 条件判断
                reportStatus("缓冲中 · $currentTitle") // 调用 reportStatus
            } // 结束代码块
            wasPausedForCache = true // 赋值 wasPausedForCache
        } else if (wasPausedForCache) { // 否则若满足条件
            wasPausedForCache = false // 赋值 wasPausedForCache
            if (loaded) { // 条件判断
                reportStatus("正在播放 · $currentTitle") // 调用 reportStatus
            } // 结束代码块
        } // 结束代码块

        val idle = property("idle-active") // 声明只读变量 idle
        if (loaded && idle == "yes") { // 条件判断
            loaded = false // 赋值 loaded
            reportStatus("播放结束 · $currentTitle") // 调用 reportStatus
        } // 结束代码块
        if (loaded && idle != "yes") { // 条件判断
            val health = PlaybackHealth( // 声明只读变量 health
                mediaTimeSeconds = property("time-pos")?.toDoubleOrNull() ?: -1.0, // 赋值 mediaTimeSeconds
                avSyncSeconds = property("avsync")?.toDoubleOrNull(), // 赋值 avSyncSeconds
                pausedForCache = pausedForCache, // 赋值 pausedForCache
                paused = property("pause") == "yes", // 赋值 paused
                idle = false, // 赋值 idle
                loaded = true, // 赋值 loaded
            ) // 结束代码块
            mainHandler.post { listener.onHealth(health) } // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun property(name: String): String? = // 定义函数 property
        runCatching { MpvNative.getPropertyString(handle, name) }.getOrNull() // 执行语句

    private fun reportVideoSize() { // 定义函数 reportVideoSize
        val width = property("width")?.toIntOrNull() ?: return // 声明只读变量 width
        val height = property("height")?.toIntOrNull() ?: return // 声明只读变量 height
        if (width <= 0 || height <= 0) return // 条件判断
        if (width == lastVideoWidth && height == lastVideoHeight) return // 条件判断
        lastVideoWidth = width // 赋值 lastVideoWidth
        lastVideoHeight = height // 赋值 lastVideoHeight
        mainHandler.post { listener.onVideoSize(width, height) } // 执行语句
    } // 结束代码块

    private fun setOption(name: String, value: String) { // 定义函数 setOption
        val result = MpvNative.setOptionString(handle, name, value) // 声明只读变量 result
        if (result < 0) { // 条件判断
            Log.w(TAG, "忽略无效 mpv 选项 $name: ${MpvNative.errorString(result)}") // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun detachSurfaceLocked() { // 定义函数 detachSurfaceLocked
        if (surfaceHandle == 0L) return // 条件判断
        runCatching { // 执行语句
            MpvNative.setPropertyString(handle, "vo", "null") // 执行语句
            MpvNative.setOptionString(handle, "force-window", "no") // 执行语句
            MpvNative.setOptionNode(handle, "wid", encodeInt64(0)) // 执行语句
            MpvNative.releaseSurfaceHandle(surfaceHandle) // 执行语句
        } // 结束代码块
        surfaceHandle = 0L // 赋值 surfaceHandle
    } // 结束代码块

    private fun resizeSurfaceLocked(width: Int, height: Int): Int { // 定义函数 resizeSurfaceLocked
        if (handle == 0L || surfaceHandle == 0L || width <= 0 || height <= 0) return -1 // 条件判断
        return MpvNative.setPropertyString( // 返回结果
            handle, // 执行语句
            "android-surface-size", // 执行语句
            surfaceSize(width, height), // 调用 surfaceSize
        ) // 结束代码块
    } // 结束代码块

    private fun logMessage(packet: ByteArray) { // 定义函数 logMessage
        val values = decodeStringMap(packet) ?: return // 声明只读变量 values
        val text = values["text"].orEmpty().trim() // 声明只读变量 text
        if (text.isBlank()) return // 条件判断
        val redacted = text.replace(Regex("""https?://\S+"""), "<url>") // 声明只读变量 redacted
        if (KNOWN_NOISE.any { redacted.contains(it) }) return // 条件判断
        val prefix = values["prefix"].orEmpty() // 声明只读变量 prefix
        val level = values["level"].orEmpty() // 声明只读变量 level
        Log.i(TAG, "mpv[$level/$prefix] $redacted") // 执行语句
    } // 结束代码块

    private fun logState(stage: String) { // 定义函数 logState
        if (handle == 0L || closing) return // 条件判断
        val fields = listOf( // 声明只读变量 fields
            "video-format", // 执行语句
            "width", // 执行语句
            "height", // 执行语句
            "hwdec-current", // 执行语句
            "estimated-vf-fps", // 执行语句
            "idle-active", // 执行语句
            "paused-for-cache", // 执行语句
            "pause", // 执行语句
            "time-pos", // 执行语句
            "avsync", // 执行语句
            "video-sync", // 执行语句
        ) // 结束代码块
        val state = fields.joinToString(" ") { name -> // 声明只读变量 state
            "$name=${property(name) ?: "<unavailable>"}" // 执行语句
        } // 结束代码块
        Log.i(TAG, "状态[$stage] $state") // 执行语句
    } // 结束代码块

    private fun surfaceSize(width: Int, height: Int): String = "${width}x$height" // 定义函数 surfaceSize

    private fun decodeStringMap(packet: ByteArray): Map<String, String>? { // 定义函数 decodeStringMap
        val buffer = ByteBuffer.wrap(packet).order(ByteOrder.LITTLE_ENDIAN) // 声明只读变量 buffer
        if (buffer.getInt(0) != 2 || packet.size < 17) return null // 条件判断
        buffer.position(16) // 执行语句
        if (buffer.get().toInt() != 8) return null // 条件判断
        val count = buffer.int // 声明只读变量 count
        if (count < 0) return null // 条件判断
        val values = linkedMapOf<String, String>() // 声明只读变量 values
        repeat(count) { // 调用 repeat
            if (buffer.remaining() < 5) return values // 条件判断
            val keyLength = buffer.int // 声明只读变量 keyLength
            if (keyLength < 0 || keyLength > buffer.remaining()) return values // 条件判断
            val key = ByteArray(keyLength).also(buffer::get).toString(Charsets.UTF_8) // 声明只读变量 key
            if (buffer.remaining() < 1) return values // 条件判断
            val tag = buffer.get().toInt() // 声明只读变量 tag
            if (tag == 1) { // 条件判断
                if (buffer.remaining() < 4) return values // 条件判断
                val valueLength = buffer.int // 声明只读变量 valueLength
                if (valueLength < 0 || valueLength > buffer.remaining()) return values // 条件判断
                values[key] = ByteArray(valueLength).also(buffer::get).toString(Charsets.UTF_8) // 赋值 values[key]
            } else { // 否则分支
                return values // 返回结果
            } // 结束代码块
        } // 结束代码块
        return values // 返回结果
    } // 结束代码块

    private fun reportStatus(text: String) { // 定义函数 reportStatus
        if (text == lastStatus) return // 条件判断
        lastStatus = text // 赋值 lastStatus
        mainHandler.post { listener.onStatus(text) } // 执行语句
    } // 结束代码块

    private fun encodeInt64(value: Long): ByteArray = // 定义函数 encodeInt64
        ByteBuffer.allocate(9) // 执行语句
            .order(ByteOrder.LITTLE_ENDIAN) // 执行语句
            .put(4) // 执行语句
            .putLong(value) // 执行语句
            .array() // 执行语句

    companion object { // 执行语句
        private const val TAG = "YspMpv" // 声明只读变量 TAG
        private const val USER_AGENT = // 声明只读变量 USER_AGENT
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) " + // 执行语句
                "AppleWebKit/537.36 (KHTML, like Gecko) " + // 执行语句
                "Chrome/131.0.0.0 Safari/537.36" // 执行语句
        private val KNOWN_NOISE = listOf( // 声明只读变量 KNOWN_NOISE
            "h264_mediacodec: Both surface and native_window are NULL", // 执行语句
            "Packet corrupt", // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块
