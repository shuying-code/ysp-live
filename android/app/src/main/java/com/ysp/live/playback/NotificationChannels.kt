package com.ysp.live.playback // 声明包名

import android.Manifest // 引入依赖 android.Manifest
import android.app.Notification // 引入依赖 android.app.Notification
import android.app.NotificationChannel // 引入依赖 android.app.NotificationChannel
import android.app.NotificationManager // 引入依赖 android.app.NotificationManager
import android.app.PendingIntent // 引入依赖 android.app.PendingIntent
import android.content.Context // 引入依赖 android.content.Context
import android.content.Intent // 引入依赖 android.content.Intent
import android.content.pm.PackageManager // 引入依赖 android.content.pm.PackageManager
import android.os.Build // 引入依赖 android.os.Build
import androidx.core.content.ContextCompat // 引入依赖 androidx.core.content.ContextCompat
import com.ysp.live.R // 引入依赖 com.ysp.live.R
import com.ysp.live.ui.LaunchTarget // 引入依赖 com.ysp.live.ui.LaunchTarget

object NotificationChannels { // 定义单例对象 NotificationChannels
    const val PLAYBACK_CHANNEL = "ysp_live_playback" // 声明只读变量 PLAYBACK_CHANNEL
    private const val BOOT_CHANNEL = "ysp_live_boot" // 声明只读变量 BOOT_CHANNEL
    private const val BOOT_NOTIFICATION_ID = 4101 // 声明只读变量 BOOT_NOTIFICATION_ID

    fun ensure(context: Context) { // 定义函数 ensure
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return // 条件判断
        val manager = context.getSystemService(NotificationManager::class.java) // 声明只读变量 manager
        manager.createNotificationChannel( // 执行语句
            NotificationChannel( // 调用 NotificationChannel
                PLAYBACK_CHANNEL, // 执行语句
                context.getString(R.string.notification_channel_playback_name), // 执行语句
                NotificationManager.IMPORTANCE_LOW, // 执行语句
            ).apply { // 执行语句
                description = context.getString(R.string.notification_channel_playback_description) // 赋值 description
                setShowBadge(false) // 调用 setShowBadge
            } // 结束代码块
        ) // 结束代码块
        manager.createNotificationChannel( // 执行语句
            NotificationChannel( // 调用 NotificationChannel
                BOOT_CHANNEL, // 执行语句
                context.getString(R.string.notification_channel_boot_name), // 执行语句
                NotificationManager.IMPORTANCE_DEFAULT, // 执行语句
            ).apply { // 执行语句
                description = context.getString(R.string.notification_channel_boot_description) // 赋值 description
                setShowBadge(true) // 调用 setShowBadge
            } // 结束代码块
        ) // 结束代码块
    } // 结束代码块

    fun postBootNotice(context: Context, text: String) { // 定义函数 postBootNotice
        ensure(context) // 调用 ensure
        if (Build.VERSION.SDK_INT >= 33 && // 条件判断
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) != // 执行语句
            PackageManager.PERMISSION_GRANTED // 执行语句
        ) { // 执行语句
            return // 返回结果
        } // 结束代码块

        val intent = Intent(context, LaunchTarget.activityClass(context)).apply { // 声明只读变量 intent
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP) // 调用 addFlags
        } // 结束代码块
        val pending = PendingIntent.getActivity( // 声明只读变量 pending
            context, // 执行语句
            2, // 执行语句
            intent, // 执行语句
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE, // 执行语句
        ) // 结束代码块
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) { // 声明只读变量 builder
            Notification.Builder(context, BOOT_CHANNEL) // 执行语句
        } else { // 否则分支
            @Suppress("DEPRECATION") // 注解/属性标记
            Notification.Builder(context) // 执行语句
        } // 结束代码块
        val notification = builder // 声明只读变量 notification
            .setSmallIcon(android.R.drawable.ic_media_play) // 执行语句
            .setContentTitle(context.getString(R.string.app_name)) // 执行语句
            .setContentText(text) // 执行语句
            .setContentIntent(pending) // 执行语句
            .setAutoCancel(true) // 执行语句
            .build() // 执行语句

        runCatching { // 执行语句
            context.getSystemService(NotificationManager::class.java) // 执行语句
                .notify(BOOT_NOTIFICATION_ID, notification) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

