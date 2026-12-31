import SwiftUI // 引入依赖 SwiftUI

@main // 注解/属性标记
struct YspLiveApp: App { // 定义结构体 YspLiveApp
    @StateObject private var playback = PlaybackController() // 注解/属性标记

    var body: some Scene { // 声明变量 body
        WindowGroup { // 执行语句
            RootView() // 调用 RootView
                .environmentObject(playback) // 执行语句
                .preferredColorScheme(.dark) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
