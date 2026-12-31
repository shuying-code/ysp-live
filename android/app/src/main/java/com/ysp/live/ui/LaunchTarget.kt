package com.ysp.live.ui // 声明包名

import android.app.Activity // 引入依赖 android.app.Activity
import android.content.Context // 引入依赖 android.content.Context
import android.content.pm.PackageManager // 引入依赖 android.content.pm.PackageManager
import android.content.res.Configuration // 引入依赖 android.content.res.Configuration

object LaunchTarget { // 定义单例对象 LaunchTarget
    fun activityClass(context: Context): Class<out Activity> { // 定义函数 activityClass
        val uiMode = context.resources.configuration.uiMode and Configuration.UI_MODE_TYPE_MASK // 声明只读变量 uiMode
        val isTv = context.packageManager.hasSystemFeature(PackageManager.FEATURE_LEANBACK) || // 声明只读变量 isTv
            uiMode == Configuration.UI_MODE_TYPE_TELEVISION // 执行语句
        return if (isTv) TvMainActivity::class.java else PhoneMainActivity::class.java // 返回结果
    } // 结束代码块
} // 结束代码块

