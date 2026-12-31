package com.ysp.live.boot // 声明包名

import android.content.BroadcastReceiver // 引入依赖 android.content.BroadcastReceiver
import android.content.Context // 引入依赖 android.content.Context
import android.content.Intent // 引入依赖 android.content.Intent
import android.util.Log // 引入依赖 android.util.Log
import androidx.core.content.ContextCompat // 引入依赖 androidx.core.content.ContextCompat
import com.ysp.live.R // 引入依赖 com.ysp.live.R
import com.ysp.live.playback.NotificationChannels // 引入依赖 com.ysp.live.playback.NotificationCha...
import com.ysp.live.playback.PlaybackService // 引入依赖 com.ysp.live.playback.PlaybackService
import com.ysp.live.ui.LaunchTarget // 引入依赖 com.ysp.live.ui.LaunchTarget

class BootReceiver : BroadcastReceiver() { // 定义类 BootReceiver
    override fun onReceive(context: Context, intent: Intent) { // 定义函数 onReceive
        when (intent.action) { // 分支匹配
            Intent.ACTION_BOOT_COMPLETED, // 执行语句
            "android.intent.action.QUICKBOOT_POWERON", // 执行语句
            "com.htc.intent.action.QUICKBOOT_POWERON" -> Unit // 执行语句
            else -> return // 否则分支
        } // 结束代码块

        val preferences = context.getSharedPreferences("ysp_live", Context.MODE_PRIVATE) // 声明只读变量 preferences
        if (!preferences.getBoolean("boot_autostart", true)) return // 条件判断

        NotificationChannels.ensure(context) // 执行语句

        // Normal Android apps cannot guarantee a background Activity launch.（中文说明）
        // Try it for TV/OEM builds, then fall back to a foreground service and（中文说明：服务）
        // a user-visible notification. A dedicated TV can be configured as the（中文说明：配置）
        // default HOME app (kiosk flavor) for a reliable boot path.（中文说明：默认、路径）
        val activityIntent = Intent(context, LaunchTarget.activityClass(context)).apply { // 声明只读变量 activityIntent
            addFlags( // 调用 addFlags
                Intent.FLAG_ACTIVITY_NEW_TASK or // 执行语句
                    Intent.FLAG_ACTIVITY_CLEAR_TOP or // 执行语句
                    Intent.FLAG_ACTIVITY_SINGLE_TOP // 执行语句
            ) // 结束代码块
        } // 结束代码块
        val activityStarted = runCatching { context.startActivity(activityIntent) }.isSuccess // 声明只读变量 activityStarted
        if (!activityStarted) { // 条件判断
            Log.i("YspLive", "系统拒绝后台启动 Activity，使用通知回退") // 执行语句
        } // 结束代码块

        val serviceIntent = Intent(context, PlaybackService::class.java) // 声明只读变量 serviceIntent
            .setAction(PlaybackService.ACTION_WAITING) // 执行语句
        val serviceStarted = runCatching { // 声明只读变量 serviceStarted
            ContextCompat.startForegroundService(context, serviceIntent) // 执行语句
        }.isSuccess // 执行语句

        if (!activityStarted && !serviceStarted) { // 条件判断
            NotificationChannels.postBootNotice( // 执行语句
                context, // 执行语句
                context.getString(R.string.notification_boot_fallback), // 执行语句
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

