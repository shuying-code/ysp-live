package com.ysp.live // 声明包名

import org.json.JSONArray // 引入依赖 org.json.JSONArray
import java.net.URI // 引入依赖 java.net.URI

/**
 * Optional JNI facade. The Android host remains usable when the Rust .so has
 * not been built yet, so UI/WebView work can be developed independently.
 */
object NativeCore { // 定义单例对象 NativeCore
    private val nativeLoaded: Boolean = runCatching { // 声明只读变量 nativeLoaded
        System.loadLibrary("ysp_core_android") // 执行语句
    }.isSuccess // 执行语句

    val isNativeLoaded: Boolean // 声明只读变量 isNativeLoaded
        get() = nativeLoaded // 赋值 get()

    @JvmStatic // 注解/属性标记
    private external fun nativeVersion(): String // 定义函数 nativeVersion

    @JvmStatic // 注解/属性标记
    private external fun nativeChannelCount(json: String): Int // 定义函数 nativeChannelCount

    @JvmStatic // 注解/属性标记
    private external fun nativeValidatePlayUrl(url: String): Boolean // 定义函数 nativeValidatePlayUrl

    @JvmStatic // 注解/属性标记
    private external fun nativeEpgUrl(pid: String, date: String): String? // 定义函数 nativeEpgUrl

    fun version(): String { // 定义函数 version
        if (!nativeLoaded) return "kotlin-fallback" // 条件判断
        return runCatching { nativeVersion() }.getOrDefault("jni-error") // 返回结果
    } // 结束代码块

    fun channelCount(json: String): Int { // 定义函数 channelCount
        if (nativeLoaded) { // 条件判断
            runCatching { nativeChannelCount(json) } // 执行语句
                .getOrNull() // 执行语句
                ?.takeIf { it > 0 } // 执行语句
                ?.let { return it } // 执行语句
        } // 结束代码块
        return runCatching { JSONArray(json).length() }.getOrDefault(0) // 返回结果
    } // 结束代码块

    fun validatePlayUrl(url: String): Boolean { // 定义函数 validatePlayUrl
        if (!nativeLoaded) return kotlinValidatePlayUrl(url) // 条件判断
        return runCatching { nativeValidatePlayUrl(url) } // 返回结果
            .getOrDefault(kotlinValidatePlayUrl(url)) // 执行语句
    } // 结束代码块

    fun epgUrl(pid: String, date: String): String? { // 定义函数 epgUrl
        if (nativeLoaded) { // 条件判断
            runCatching { nativeEpgUrl(pid, date) }.getOrNull()?.let { return it } // 执行语句
        } // 结束代码块
        if (!pid.all(Char::isDigit) || date.length != 8 || !date.all(Char::isDigit)) { // 条件判断
            return null // 返回结果
        } // 结束代码块
        return "https://capi.yangshipin.cn/api/yspepg/program/$pid/$date" // 返回结果
    } // 结束代码块

    private fun kotlinValidatePlayUrl(url: String): Boolean = runCatching { // 定义函数 kotlinValidatePlayUrl
        if (url.length > 8192) return@runCatching false // 条件判断
        val uri = URI(url) // 声明只读变量 uri
        uri.scheme.equals("https", ignoreCase = true) && // 赋值 uri.scheme.equals("ht...
            uri.rawUserInfo == null && // 执行语句
            !uri.host.isNullOrBlank() && // 执行语句
            uri.path.orEmpty().lowercase().endsWith(".m3u8") // 执行语句
    }.getOrDefault(false) // 执行语句
} // 结束代码块

