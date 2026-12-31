package io.github.yuroyami.libmpvkt.jni // 声明包名

import android.content.Context // 引入依赖 android.content.Context
import android.view.Surface // 引入依赖 android.view.Surface

/**
 * Minimal JNI surface for the prebuilt libmpv Android binaries.
 *
 * The symbol names must match the native library exactly:
 * `Java_io_github_yuroyami_libmpvkt_jni_MpvNative_*`.
 */
object MpvNative { // 定义单例对象 MpvNative
    init { // 执行语句
        System.loadLibrary("mpv") // 执行语句
        System.loadLibrary("mpvkt_jni") // 执行语句
    } // 结束代码块

    external fun initAndroid(appContext: Context) // 定义函数 initAndroid
    external fun create(): Long // 定义函数 create
    external fun initialize(handle: Long): Int // 定义函数 initialize
    external fun terminateDestroy(handle: Long) // 定义函数 terminateDestroy

    external fun setOptionString(handle: Long, name: String, value: String): Int // 定义函数 setOptionString
    external fun setOptionNode(handle: Long, name: String, value: ByteArray): Int // 定义函数 setOptionNode
    external fun command(handle: Long, args: Array<String>): Int // 定义函数 command
    external fun getPropertyString(handle: Long, name: String): String? // 定义函数 getPropertyString
    external fun setPropertyString(handle: Long, name: String, value: String): Int // 定义函数 setPropertyString
    external fun waitEvent(handle: Long, timeoutSeconds: Double): ByteArray? // 定义函数 waitEvent
    external fun wakeup(handle: Long) // 定义函数 wakeup
    external fun requestLogMessages(handle: Long, minLevel: String): Int // 定义函数 requestLogMessages
    external fun errorString(code: Int): String // 定义函数 errorString

    external fun surfaceHandle(surface: Surface): Long // 定义函数 surfaceHandle
    external fun releaseSurfaceHandle(handle: Long) // 定义函数 releaseSurfaceHandle
} // 结束代码块
