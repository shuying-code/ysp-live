package com.ysp.live.kiosk // 声明包名

import android.app.admin.DeviceAdminReceiver // 引入依赖 android.app.admin.DeviceAdminReceiver

/**
 * Minimal admin receiver used only by the kiosk variant.
 * Device Owner provisioning is an explicit enterprise/dedicated-device step.
 */
class YspDeviceAdminReceiver : DeviceAdminReceiver() // 定义类 YspDeviceAdminReceiver

