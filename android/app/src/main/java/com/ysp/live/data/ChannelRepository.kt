package com.ysp.live.data // 声明包名

import android.content.Context // 引入依赖 android.content.Context
import android.util.Log // 引入依赖 android.util.Log
import org.json.JSONArray // 引入依赖 org.json.JSONArray

enum class ChannelSource { // 定义枚举 ChannelSource
    YANGSHIPIN, // 执行语句
    FENGSHOWS, // 执行语句
    GDTV, // 执行语句
} // 结束代码块

enum class ChannelKind { // 定义枚举 class
    CCTV, // 执行语句
    SATELLITE, // 执行语句
    GUANGDONG, // 执行语句
    PHOENIX, // 执行语句
    OTHER, // 执行语句
} // 结束代码块

data class Channel( // 定义类 Channel
    val name: String, // 声明只读变量 name
    val pid: String, // 声明只读变量 pid
    val kind: ChannelKind, // 声明只读变量 kind
    val source: ChannelSource = ChannelSource.YANGSHIPIN, // 声明只读变量 source
    val pageUrl: String = "https://yangshipin.cn/tv/home?pid=$pid", // 声明只读变量 pageUrl
) // 结束代码块

object ChannelRepository { // 定义单例对象 ChannelRepository
    const val DEFAULT_PID = "600152137" // 声明只读变量 DEFAULT_PID
    private val NATIVE_VERIFIED_PIDS = setOf(DEFAULT_PID) // 声明只读变量 NATIVE_VERIFIED_PIDS

    fun supportsNativePlayback(channel: Channel): Boolean = // 定义函数 supportsNativePlayback
        channel.source == ChannelSource.YANGSHIPIN &&
            channel.kind == ChannelKind.SATELLITE &&
            channel.pid in NATIVE_VERIFIED_PIDS // 执行语句

    fun load(context: Context): List<Channel> { // 定义函数 load
        val json = runCatching { // 声明只读变量 json
            context.assets.open("channels.json").bufferedReader().use { it.readText() } // 执行语句
        }.getOrElse { error -> // 执行语句
            Log.e("YspLive", "读取频道资产失败", error) // 执行语句
            return fallbackChannels() // 返回结果
        } // 结束代码块

        return runCatching { // 返回结果
            val array = JSONArray(json) // 声明只读变量 array
            buildList(array.length()) { // 调用 buildList
                for (index in 0 until array.length()) { // 遍历循环
                    val item = array.getJSONObject(index) // 声明只读变量 item
                    if (item.optBoolean("isVip") || item.optString("payType") == "880") { // 条件判断
                        continue // 跳过本轮继续循环
                    } // 结束代码块

                    val pid = item.getString("pid")
                    val rawType = item.optString("channelType").lowercase() // 声明只读变量 rawType
                    val rawSource = item.optString("source").lowercase()
                    val source = when (rawSource) {
                        "fengshows", "phoenix" -> ChannelSource.FENGSHOWS
                        "gdtv", "guangdong" -> ChannelSource.GDTV
                        else -> when (rawType) {
                            "fengshows", "phoenix" -> ChannelSource.FENGSHOWS
                            "gdtv", "guangdong" -> ChannelSource.GDTV
                            else -> ChannelSource.YANGSHIPIN
                        }
                    }
                    val pageUrl = item.optString("pageUrl").trim().ifEmpty {
                        "https://yangshipin.cn/tv/home?pid=$pid"
                    }
                    add( // 调用 add
                        Channel( // 调用 Channel
                            name = item.getString("channelName"), // 赋值 name
                            pid = pid, // 赋值 pid
                            kind = when (rawType) { // 赋值 kind
                                "yangshi", "cctv" -> ChannelKind.CCTV // 执行语句
                                "weishi", "satellite" -> ChannelKind.SATELLITE // 执行语句
                                "gdtv", "guangdong" -> ChannelKind.GUANGDONG
                                "fengshows", "phoenix" -> ChannelKind.PHOENIX
                                else -> ChannelKind.OTHER // 否则分支
                            }, // 结束代码块
                            source = source,
                            pageUrl = pageUrl,
                        ) // 结束代码块
                    ) // 结束代码块
                } // 结束代码块
            } // 结束代码块
        }.getOrElse { error -> // 执行语句
            Log.e("YspLive", "解析频道目录失败", error) // 执行语句
            fallbackChannels() // 调用 fallbackChannels
        } // 结束代码块
    } // 结束代码块

    fun fallbackChannels(): List<Channel> = listOf( // 定义函数 fallbackChannels
        Channel("CCTV1", "600001859", ChannelKind.CCTV), // 调用 Channel
        Channel("CCTV2", "600001800", ChannelKind.CCTV), // 调用 Channel
        Channel("北京卫视", "600002309", ChannelKind.SATELLITE), // 调用 Channel
        Channel("天津卫视", DEFAULT_PID, ChannelKind.SATELLITE), // 调用 Channel
    ) // 结束代码块
} // 结束代码块

