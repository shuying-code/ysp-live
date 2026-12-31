package com.ysp.live.playback // 声明包名

import android.content.Context // 引入依赖 android.content.Context
import com.ysp.live.R // 引入依赖 com.ysp.live.R

/**
 * Playback routing still uses the canonical status strings emitted by the
 * player and authentication bridge. This object only translates those strings
 * at the UI boundary, so changing the system language cannot break routing.
 */
object PlaybackStatusText { // 定义单例对象 PlaybackStatusText
    fun forDisplay(context: Context, message: String): String { // 定义函数 forDisplay
        val text = message.trim() // 声明只读变量 text
        if (text.isEmpty()) return message // 条件判断

        return when { // 返回结果
            text == "正在准备 libmpv" -> context.getString(R.string.notification_preparing_mpv) // 执行语句
            text == "等待从应用发起播放" -> context.getString(R.string.notification_waiting_for_app) // 执行语句
            text == "播放已停止" -> context.getString(R.string.status_playback_stopped) // 执行语句
            text == "播放结束，可重新鉴权" -> context.getString(R.string.status_playback_ended_reauth) // 执行语句
            text == "播放服务已断开" -> context.getString(R.string.status_player_service_disconnected) // 执行语句
            text == "无法启动前台播放服务" -> context.getString(R.string.status_player_service_start_failed) // 执行语句
            text == "播放服务绑定失败" -> context.getString(R.string.status_player_service_bind_failed) // 执行语句
            text == "官方鉴权页已加载" || text == "官方鉴权页已加载，等待播放器取流" -> // 执行语句
                context.getString(R.string.status_auth_page_loaded) // 执行语句
            text == "央视备选页已加载" -> context.getString(R.string.status_cctv_page_loaded) // 执行语句
            text == "官方鉴权桥已注入" -> context.getString(R.string.status_auth_bridge_ready) // 执行语句
            text == "正在加载官方播放器" -> context.getString(R.string.status_loading_official_player) // 执行语句
            text == "正在加载央视备选线路" -> context.getString(R.string.status_loading_cctv_fallback) // 执行语句
            text == "央视备选线路重连中" -> context.getString(R.string.status_reconnecting_cctv) // 执行语句
            text == "官方播放器返回了不受支持的播放地址" -> context.getString(R.string.status_unsupported_stream) // 执行语句
            text == "鉴权消息解析失败" -> context.getString(R.string.status_auth_parse_failed) // 执行语句
            text == "官方播放器播放失败" -> context.getString(R.string.status_official_playback_failed) // 执行语句
            text == "网络错误" -> context.getString(R.string.status_network_error) // 执行语句
            text == "播放异常，正在重新连接" -> context.getString(R.string.status_reconnecting_overlay) // 执行语句
            text == "已停止，可选择频道重新播放" -> context.getString(R.string.status_stopped_overlay) // 执行语句
            text == "央视备选网络中断，准备重连" -> context.getString(R.string.status_fallback_network_overlay) // 执行语句
            text == "播放失败，正在降低清晰度" -> context.getString(R.string.status_lowering_quality_overlay) // 执行语句
            text == "播放失败，请重新选择频道" -> context.getString(R.string.status_playback_failed_overlay) // 执行语句
            text == "没有可用的更低清晰度" -> context.getString(R.string.status_no_lower_quality) // 执行语句
            text == "播放失败 · 央视备选线路未恢复" -> context.getString(R.string.status_fallback_unrecovered) // 执行语句
            text == "备用线路缓冲中" -> context.getString(R.string.status_buffering_backup) // 执行语句
            text == "央视备选缓冲中" -> context.getString(R.string.status_buffering_cctv) // 执行语句
            text == "官方播放器缓冲中" -> context.getString(R.string.status_buffering_official) // 执行语句
            text == "正在播放 · 备用线路" -> context.getString(R.string.status_playing_backup) // 执行语句
            text == "正在播放 · 央视备选" -> context.getString(R.string.status_playing_cctv_fallback) // 执行语句
            text == "正在播放 · 官方播放器" -> context.getString(R.string.status_playing_official) // 执行语句
            text == "libmpv 初始化失败，请检查 ABI 和原生库" -> context.getString(R.string.mpv_init_failed) // 执行语句
            text == "无法绑定视频 Surface" -> context.getString(R.string.mpv_surface_failed) // 执行语句
            text == "播放器尚未初始化" -> context.getString(R.string.mpv_not_ready) // 执行语句
            text == "未知错误" -> context.getString(R.string.mpv_unknown_error) // 执行语句
            text.startsWith("正在切换 · ") -> // 执行语句
                context.getString(R.string.status_switching_detail, text.after("正在切换 · ")) // 执行语句
            text.startsWith("正在鉴权 · ") -> // 执行语句
                context.getString(R.string.status_authenticating_detail, text.after("正在鉴权 · ")) // 执行语句
            text.startsWith("正在连接 · 官方播放器") -> context.getString(R.string.status_connecting_official) // 执行语句
            text.startsWith("正在连接 · ") && text.endsWith(" · 备用线路") -> { // 执行语句
                val channel = text // 声明只读变量 channel
                    .removePrefix("正在连接 · ") // 执行语句
                    .removeSuffix(" · 备用线路") // 执行语句
                    .trim() // 执行语句
                context.getString(R.string.status_connecting_backup_detail, channel) // 执行语句
            } // 结束代码块
            text.startsWith("正在连接 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_connecting_detail, // 执行语句
                    context.localizedDetail(text.after("正在连接 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("原生播放 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_native_playback_detail, // 执行语句
                    context.localizedDetail(text.after("原生播放 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("正在加载央视备选线路 · ") -> // 执行语句
                context.getString(R.string.status_loading_cctv_detail, text.after("正在加载央视备选线路 · ")) // 执行语句
            text.startsWith("正在切换备用线路 · ") -> // 执行语句
                context.getString(R.string.status_switching_backup_detail, text.after("正在切换备用线路 · ")) // 执行语句
            text.startsWith("备选线路 · ") -> // 执行语句
                context.getString(R.string.status_fallback_detail, text.after("备选线路 · ")) // 执行语句
            text.startsWith("备用线路 · ") -> // 执行语句
                fallbackAttempt(context, text.after("备用线路 · ")) // 调用 fallbackAttempt
            text.startsWith("正在播放 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_playing_detail, // 执行语句
                    context.localizedDetail(text.after("正在播放 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("正在缓冲 · ") -> // 执行语句
                context.getString(R.string.status_buffering_detail, text.after("正在缓冲 · ")) // 执行语句
            text.startsWith("缓冲中 · ") -> // 执行语句
                context.getString(R.string.status_buffering_detail, text.after("缓冲中 · ")) // 执行语句
            text.startsWith("正在恢复直播 · ") -> // 执行语句
                context.getString(R.string.status_resuming_live_detail, text.after("正在恢复直播 · ")) // 执行语句
            text.startsWith("播放异常，正在重新鉴权 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_reconnecting_auth_detail, // 执行语句
                    text.after("播放异常，正在重新鉴权 · "), // 执行语句
                ) // 结束代码块
            text.startsWith("已停止 · ") && text.endsWith(" 连续恢复失败") -> { // 执行语句
                val channel = text // 声明只读变量 channel
                    .removePrefix("已停止 · ") // 执行语句
                    .removeSuffix(" 连续恢复失败") // 执行语句
                    .trim() // 执行语句
                context.getString(R.string.status_stopped_recovery_detail, channel) // 执行语句
            } // 结束代码块
            text.startsWith("央视备选重连中 · ") -> // 执行语句
                reconnectingFallback(context, text.after("央视备选重连中 · ")) // 调用 reconnectingFallback
            text.startsWith("鉴权页加载失败：") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_auth_page_failed_detail, // 执行语句
                    context.localizedDetail(text.after("鉴权页加载失败：")), // 执行语句
                ) // 结束代码块
            text.startsWith("央视备选页加载失败：") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_cctv_page_failed_detail, // 执行语句
                    context.localizedDetail(text.after("央视备选页加载失败：")), // 执行语句
                ) // 结束代码块
            text.startsWith("鉴权页错误：") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_auth_page_error_detail, // 执行语句
                    text.after("鉴权页错误："), // 执行语句
                ) // 结束代码块
            text.startsWith("正在切换清晰度 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_switching_quality_detail, // 执行语句
                    context.localizedQualityLabel(text.after("正在切换清晰度 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("默认使用最高清晰度 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_quality_default_detail, // 执行语句
                    context.localizedQualityLabel(text.after("默认使用最高清晰度 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("直播卡顿，降低清晰度 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_quality_stutter_detail, // 执行语句
                    context.localizedQualityLabel(text.after("直播卡顿，降低清晰度 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("播放失败，降低清晰度 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_quality_failure_detail, // 执行语句
                    context.localizedQualityLabel(text.after("播放失败，降低清晰度 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("清晰度不可用 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_quality_unavailable_detail, // 执行语句
                    context.localizedQualityLabel(text.after("清晰度不可用 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("清晰度请求超时 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_quality_timeout_detail, // 执行语句
                    context.localizedQualityLabel(text.after("清晰度请求超时 · ")), // 执行语句
                ) // 结束代码块
            text.endsWith(" · 清晰度切换失败") -> { // 执行语句
                val channel = text.removeSuffix(" · 清晰度切换失败").trim() // 声明只读变量 channel
                context.getString(R.string.status_quality_switch_failed_detail, channel) // 执行语句
            } // 结束代码块
            text.startsWith("播放失败 · ") -> // 执行语句
                context.getString(R.string.status_playback_failed_detail, text.after("播放失败 · ")) // 执行语句
            text.startsWith("播放结束 · ") -> // 执行语句
                context.getString(R.string.status_playback_ended_detail, text.after("播放结束 · ")) // 执行语句
            text.startsWith("播放错误：") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_playback_error_detail, // 执行语句
                    context.localizedDetail(text.after("播放错误：")), // 执行语句
                ) // 结束代码块
            text.startsWith("播放错误 · ") -> // 执行语句
                context.getString( // 执行语句
                    R.string.status_playback_error_detail, // 执行语句
                    context.localizedDetail(text.after("播放错误 · ")), // 执行语句
                ) // 结束代码块
            text.startsWith("载入直播流失败：") -> // 执行语句
                context.getString( // 执行语句
                    R.string.mpv_load_stream_failed_detail, // 执行语句
                    context.localizedDetail(text.after("载入直播流失败：")), // 执行语句
                ) // 结束代码块
            text.startsWith("正在播放") -> context.getString(R.string.status_playing_official) // 执行语句
            else -> message // 否则分支
        } // 结束代码块
    } // 结束代码块

    private fun fallbackAttempt(context: Context, value: String): String { // 定义函数 fallbackAttempt
        val parts = value.split(" · ", limit = 2) // 声明只读变量 parts
        val counter = parts.getOrNull(1)?.split('/') // 声明只读变量 counter
        val index = counter?.getOrNull(0)?.toIntOrNull() // 声明只读变量 index
        val total = counter?.getOrNull(1)?.toIntOrNull() // 声明只读变量 total
        return if (parts.size == 2 && index != null && total != null) { // 返回结果
            context.getString( // 执行语句
                R.string.status_fallback_attempt_detail, // 执行语句
                parts[0], // 执行语句
                index, // 执行语句
                total, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            context.getString(R.string.status_fallback_detail, value) // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun reconnectingFallback(context: Context, value: String): String { // 定义函数 reconnectingFallback
        val parts = value.split(" · ", limit = 2) // 声明只读变量 parts
        val counter = parts.getOrNull(1)?.split('/') // 声明只读变量 counter
        val index = counter?.getOrNull(0)?.toIntOrNull() // 声明只读变量 index
        val total = counter?.getOrNull(1)?.toIntOrNull() // 声明只读变量 total
        return if (parts.size == 2 && index != null && total != null) { // 返回结果
            context.getString( // 执行语句
                R.string.status_fallback_reconnecting_detail, // 执行语句
                parts[0], // 执行语句
                index, // 执行语句
                total, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            context.getString(R.string.status_reconnecting_cctv) // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun String.after(prefix: String): String = removePrefix(prefix).trim() // 定义函数 after

    private fun Context.localizedDetail(value: String): String = when (value.trim()) { // 定义函数 localizedDetail
        "网络错误" -> getString(R.string.status_network_error) // 执行语句
        "未知错误" -> getString(R.string.mpv_unknown_error) // 执行语句
        "直播" -> getString(R.string.live) // 执行语句
        else -> localizedQualityLabel(value.trim()) // 否则分支
    } // 结束代码块

    private fun Context.localizedQualityLabel(value: String): String { // 定义函数 localizedQualityLabel
        var result = value // 声明可变变量 result
        listOf( // 调用 listOf
            "超高清" to R.string.quality_ultra_hd, // 执行语句
            "蓝光" to R.string.quality_blu_ray, // 执行语句
            "超清" to R.string.quality_super_hd, // 执行语句
            "高清" to R.string.quality_hd, // 执行语句
            "标清" to R.string.quality_sd, // 执行语句
            "当前清晰度" to R.string.quality_current, // 执行语句
        ).forEach { (source, resource) -> // 执行语句
            result = result.replace(source, getString(resource)) // 赋值 result
        } // 结束代码块
        return result // 返回结果
    } // 结束代码块
} // 结束代码块
