package com.ysp.live.auth // 声明包名

import com.ysp.live.data.Channel // 引入依赖 com.ysp.live.data.Channel
import com.ysp.live.data.ChannelKind // 引入依赖 com.ysp.live.data.ChannelKind
import java.util.Locale // 引入依赖 java.util.Locale

object CctvLiveFallback { // 定义单例对象 CctvLiveFallback
    private val pagePaths = mapOf( // 声明只读变量 pagePaths
        "CCTV1" to "cctv1", // 执行语句
        "CCTV2" to "cctv2", // 执行语句
        "CCTV3" to "cctv3", // 执行语句
        "CCTV4" to "cctv4", // 执行语句
        "CCTV5" to "cctv5", // 执行语句
        "CCTV5+" to "cctv5plus", // 执行语句
        "CCTV6" to "cctv6", // 执行语句
        "CCTV7" to "cctv7", // 执行语句
        "CCTV8" to "cctv8", // 执行语句
        "CCTV9" to "cctvjilu", // 执行语句
        "CCTV10" to "cctv10", // 执行语句
        "CCTV11" to "cctv11", // 执行语句
        "CCTV12" to "cctv12", // 执行语句
        "CCTV13" to "cctv13", // 执行语句
        "CCTV14" to "cctvchild", // 执行语句
        "CCTV15" to "cctv15", // 执行语句
        "CCTV16-HD" to "cctv16", // 执行语句
        "CCTV16(4K)" to "cctv16", // 执行语句
        "CCTV17" to "cctv17", // 执行语句
    ) // 结束代码块

    fun urlFor(channel: Channel): String? { // 定义函数 urlFor
        if (channel.kind != ChannelKind.CCTV) return null // 条件判断
        val name = channel.name // 声明只读变量 name
            .uppercase(Locale.ROOT) // 执行语句
            .replace('＋', '+') // 执行语句
            .replace('（', '(') // 执行语句
            .replace('）', ')') // 执行语句
            .replace(" ", "") // 执行语句
            .replace("－", "-") // 执行语句
        val path = pagePaths[name] ?: return null // 声明只读变量 path
        return "https://tv.cctv.com/live/$path/m/" // 返回结果
    } // 结束代码块
} // 结束代码块
