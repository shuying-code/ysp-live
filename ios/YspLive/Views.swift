import AVFoundation // 引入依赖 AVFoundation
import Foundation // 引入依赖 Foundation
import SwiftUI // 引入依赖 SwiftUI
import UIKit // 引入依赖 UIKit
import WebKit // 引入依赖 WebKit

struct RootView: View { // 定义结构体 RootView
    @EnvironmentObject private var playback: PlaybackController // 注解/属性标记
    @Environment(\.scenePhase) private var scenePhase // 注解/属性标记

    @State private var channels: [Channel] = [] // 注解/属性标记
    @State private var selectedChannel: Channel? // 注解/属性标记
    @State private var drawerVisible = false // 注解/属性标记
    @State private var drawerRevision = 0 // 注解/属性标记
    @State private var catalogError: String? // 注解/属性标记
    @State private var guidePrograms: [EpgProgram] = [] // 注解/属性标记
    @State private var guideState: GuideState = .idle // 注解/属性标记
    @State private var autoHideTask: Task<Void, Never>? // 注解/属性标记
    @State private var started = false // 注解/属性标记

    private static let lastPidKey = "last_pid" // 声明常量 lastPidKey
    private static let defaultPid = "600152137" // 声明常量 defaultPid

    var body: some View { // 声明变量 body
        GeometryReader { proxy in // 执行语句
            let metrics = DrawerMetrics(size: proxy.size) // 声明常量 metrics
            ZStack { // 执行语句
                Color.black.ignoresSafeArea() // 执行语句

                if let player = playback.player { // 条件判断
                    PlayerLayerView(player: player) // 调用 PlayerLayerView
                        .ignoresSafeArea() // 执行语句
                } // 结束代码块

                AuthWebViewContainer(webView: playback.webView) // 调用 AuthWebViewContainer
                    .frame( // 执行语句
                        width: playback.usesOfficialPlayer ? proxy.size.width : 1, // 执行语句
                        height: playback.usesOfficialPlayer ? proxy.size.height : 1 // 执行语句
                    ) // 结束代码块
                    .opacity(playback.usesOfficialPlayer ? 1 : 0.01) // 执行语句
                    .allowsHitTesting(playback.usesOfficialPlayer) // 执行语句

                if channels.isEmpty && catalogError == nil { // 条件判断
                    LoadingOverlay(message: L10n.t("catalog.loading")) // 调用 LoadingOverlay
                        .zIndex(1) // 执行语句
                } else if playback.isPreparing && !playback.hasVisibleVideo { // 否则若满足条件
                    LoadingOverlay(message: playback.status) // 调用 LoadingOverlay
                        .zIndex(1) // 执行语句
                } else if playback.isPreparing || playback.isBuffering { // 否则若满足条件
                    BufferingBadge(message: playback.status) // 调用 BufferingBadge
                        .zIndex(1) // 执行语句
                } // 结束代码块

                if !drawerVisible { // 条件判断
                    Color.clear // 执行语句
                        .contentShape(Rectangle()) // 执行语句
                        .ignoresSafeArea() // 执行语句
                        .onTapGesture { // 执行语句
                            guard !channels.isEmpty else { return } // 前置条件守卫
                            openDrawer() // 调用 openDrawer
                        } // 结束代码块
                        .zIndex(2) // 执行语句
                } else { // 否则分支
                    Color.black.opacity(0.001) // 执行语句
                        .contentShape(Rectangle()) // 执行语句
                        .ignoresSafeArea() // 执行语句
                        .onTapGesture { // 执行语句
                            closeDrawer() // 调用 closeDrawer
                        } // 结束代码块
                        .zIndex(2) // 执行语句

                    HStack(spacing: 0) { // 调用 HStack
                        ChannelPane( // 调用 ChannelPane
                            channels: channels, // 执行语句
                            selectedChannel: selectedChannel, // 执行语句
                            revision: drawerRevision, // 执行语句
                            onSelect: selectChannel // 执行语句
                        ) // 结束代码块
                        .frame(width: metrics.channelWidth) // 执行语句

                        Rectangle() // 调用 Rectangle
                            .fill(Color.white.opacity(0.2)) // 执行语句
                            .frame(width: 1) // 执行语句

                        GuidePane( // 调用 GuidePane
                            channel: selectedChannel, // 执行语句
                            programs: guidePrograms, // 执行语句
                            state: guideState, // 执行语句
                            onRetry: retryGuide // 执行语句
                        ) // 结束代码块
                    } // 结束代码块
                    .frame(width: metrics.fullWidth, height: proxy.size.height) // 执行语句
                    .background(AndroidTheme.drawerBackground) // 执行语句
                    .transition(.move(edge: .leading)) // 执行语句
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading) // 执行语句
                    .zIndex(4) // 执行语句
                } // 结束代码块

                if let error = catalogError { // 条件判断
                    ErrorOverlay( // 调用 ErrorOverlay
                        title: L10n.t("catalog.load_failed"), // 执行语句
                        message: error, // 执行语句
                        primaryTitle: L10n.t("catalog.retry"), // 执行语句
                        primaryAction: { // 执行语句
                            Task { await loadCatalog() } // 执行语句
                        }, // 结束代码块
                        secondaryTitle: nil, // 执行语句
                        secondaryAction: nil // 执行语句
                    ) // 结束代码块
                    .zIndex(5) // 执行语句
                } else if let error = playback.errorMessage { // 否则若满足条件
                    ErrorOverlay( // 调用 ErrorOverlay
                        title: L10n.t("playback.error_title"), // 执行语句
                        message: error, // 执行语句
                        primaryTitle: L10n.t("playback.reconnect"), // 执行语句
                        primaryAction: playback.reload, // 执行语句
                        secondaryTitle: L10n.t("playback.choose_channel"), // 执行语句
                        secondaryAction: { // 执行语句
                            playback.errorMessage = nil // 赋值 playback.errorMessage
                            openDrawer() // 调用 openDrawer
                        } // 结束代码块
                    ) // 结束代码块
                    .zIndex(5) // 执行语句
                } // 结束代码块
            } // 结束代码块
            .frame(width: proxy.size.width, height: proxy.size.height) // 执行语句
        } // 结束代码块
        .statusBarHidden(true) // 执行语句
        .persistentSystemOverlays(.hidden) // 执行语句
        .preferredColorScheme(.dark) // 执行语句
        .task { // 执行语句
            guard !started else { return } // 前置条件守卫
            started = true // 赋值 started
            await loadCatalog() // 执行语句
        } // 结束代码块
        .task(id: selectedChannel?.pid) { // 执行语句
            guard let channel = selectedChannel else { return } // 前置条件守卫
            await loadGuide(channel) // 执行语句
        } // 结束代码块
        .onAppear { // 执行语句
            UIApplication.shared.isIdleTimerDisabled = true // 赋值 UIApplication.shared....
        } // 结束代码块
        .onChange(of: scenePhase) { _, phase in // 执行语句
            UIApplication.shared.isIdleTimerDisabled = phase == .active // 赋值 UIApplication.shared....
        } // 结束代码块
        .onDisappear { // 执行语句
            autoHideTask?.cancel() // 执行语句
            UIApplication.shared.isIdleTimerDisabled = false // 赋值 UIApplication.shared....
        } // 结束代码块
    } // 结束代码块

    @MainActor // 注解/属性标记
    private func loadCatalog() async { // 定义函数 loadCatalog
        catalogError = nil // 赋值 catalogError
        do { // 执行循环体
            let loaded = try ChannelCatalog.loadBundled() // 声明常量 loaded
            channels = loaded // 赋值 channels

            let savedPid = UserDefaults.standard.string(forKey: Self.lastPidKey) // 声明常量 savedPid
            let initial = loaded.first { $0.pid == savedPid } // 声明常量 initial
                ?? loaded.first { $0.pid == Self.defaultPid } // 执行语句
                ?? loaded.first // 执行语句
            guard let initial else { // 前置条件守卫
                catalogError = L10n.t("catalog.no_channels") // 赋值 catalogError
                return // 返回结果
            } // 结束代码块

            selectedChannel = initial // 赋值 selectedChannel
            playback.play(initial) // 执行语句
        } catch { // 捕获并处理异常
            catalogError = error.localizedDescription // 赋值 catalogError
        } // 结束代码块
    } // 结束代码块

    @MainActor // 注解/属性标记
    private func loadGuide(_ channel: Channel) async { // 定义函数 loadGuide
        guidePrograms = [] // 赋值 guidePrograms
        guideState = .loading // 赋值 guideState
        do { // 执行循环体
            let programs = try await EpgRepository.shared.load( // 声明常量 programs
                pid: channel.pid, // 执行语句
                date: EpgDate.todayKey() // 执行语句
            ) // 结束代码块
            guard !Task.isCancelled, selectedChannel?.pid == channel.pid else { return } // 前置条件守卫
            guidePrograms = programs // 赋值 guidePrograms
            guideState = programs.isEmpty ? .empty : .loaded // 赋值 guideState
        } catch is CancellationError { // 捕获并处理异常
            return // 返回结果
        } catch { // 捕获并处理异常
            guard !Task.isCancelled, selectedChannel?.pid == channel.pid else { return } // 前置条件守卫
            guideState = .failed(error.localizedDescription) // 赋值 guideState
        } // 结束代码块
    } // 结束代码块

    @MainActor // 注解/属性标记
    private func selectChannel(_ channel: Channel) { // 定义函数 selectChannel
        selectedChannel = channel // 赋值 selectedChannel
        UserDefaults.standard.set(channel.pid, forKey: Self.lastPidKey) // 执行语句
        playback.errorMessage = nil // 赋值 playback.errorMessage
        playback.play(channel) // 执行语句
        resetAutoHide() // 调用 resetAutoHide
    } // 结束代码块

    private func retryGuide() { // 定义函数 retryGuide
        guard let channel = selectedChannel else { return } // 前置条件守卫
        Task { await loadGuide(channel) } // 执行语句
    } // 结束代码块

    private func openDrawer() { // 定义函数 openDrawer
        withAnimation(.easeOut(duration: 0.18)) { // 调用 withAnimation
            drawerVisible = true // 赋值 drawerVisible
        } // 结束代码块
        drawerRevision += 1 // 执行语句
        resetAutoHide() // 调用 resetAutoHide
    } // 结束代码块

    private func closeDrawer() { // 定义函数 closeDrawer
        autoHideTask?.cancel() // 执行语句
        autoHideTask = nil // 赋值 autoHideTask
        withAnimation(.easeIn(duration: 0.16)) { // 调用 withAnimation
            drawerVisible = false // 赋值 drawerVisible
        } // 结束代码块
    } // 结束代码块

    private func resetAutoHide() { // 定义函数 resetAutoHide
        autoHideTask?.cancel() // 执行语句
        guard drawerVisible else { return } // 前置条件守卫
        autoHideTask = Task { // 赋值 autoHideTask
            try? await Task.sleep(nanoseconds: 5_000_000_000) // 执行语句
            guard !Task.isCancelled else { return } // 前置条件守卫
            await MainActor.run { // 执行语句
                withAnimation(.easeIn(duration: 0.16)) { // 调用 withAnimation
                    drawerVisible = false // 赋值 drawerVisible
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

private enum GuideState: Equatable { // 定义枚举 GuideState
    case idle // 分支选项
    case loading // 分支选项
    case loaded // 分支选项
    case empty // 分支选项
    case failed(String) // 分支选项
} // 结束代码块

private struct DrawerMetrics { // 定义结构体 DrawerMetrics
    let fullWidth: CGFloat // 声明常量 fullWidth
    let channelWidth: CGFloat // 声明常量 channelWidth

    init(size: CGSize) { // 调用 init
        let width = max(size.width, 1) // 声明常量 width
        let fractionWidth = width * 0.8 // 声明常量 fractionWidth
        let maxPanelWidth: CGFloat = 820 // 声明常量 maxPanelWidth
        let minVideoWidth: CGFloat = 200 // 声明常量 minVideoWidth
        fullWidth = width < 600 // 赋值 fullWidth
            ? width // 执行语句
            : min(fractionWidth, maxPanelWidth, max(width - minVideoWidth, 1)) // 执行语句

        let minGuideWidth = min(168, width / 3) // 声明常量 minGuideWidth
        let maxChannelWidth = max(fullWidth - minGuideWidth - 1, 1) // 声明常量 maxChannelWidth
        let target = fullWidth * 0.34 // 声明常量 target
        let floor = min(188, maxChannelWidth) // 声明常量 floor
        let ceiling = min(300, maxChannelWidth) // 声明常量 ceiling
        channelWidth = min(max(target, floor), ceiling) // 赋值 channelWidth
    } // 结束代码块
} // 结束代码块

private struct ChannelPane: View { // 定义结构体 ChannelPane
    let channels: [Channel] // 声明常量 channels
    let selectedChannel: Channel? // 声明常量 selectedChannel
    let revision: Int // 声明常量 revision
    let onSelect: (Channel) -> Void // 声明常量 onSelect

    private let rowHeight: CGFloat = 48 // 声明常量 rowHeight

    var body: some View { // 声明变量 body
        GeometryReader { proxy in // 执行语句
            ScrollViewReader { reader in // 执行语句
                ScrollView(.vertical, showsIndicators: false) { // 调用 ScrollView
                    LazyVStack(spacing: 0) { // 调用 LazyVStack
                        Color.clear // 执行语句
                            .frame(height: max((proxy.size.height - rowHeight) / 2 - 8, 0)) // 执行语句

                        ForEach(channels) { channel in // 调用 ForEach
                            Button { // 执行语句
                                onSelect(channel) // 调用 onSelect
                            } label: { // 执行语句
                                Text(channel.channelName) // 调用 Text
                                    .font(.system(size: 16)) // 执行语句
                                    .foregroundStyle(Color.white) // 执行语句
                                    .lineLimit(1) // 执行语句
                                    .frame(maxWidth: .infinity, minHeight: rowHeight, alignment: .leading) // 执行语句
                                    .padding(.horizontal, 20) // 执行语句
                                    .background( // 执行语句
                                        channel.id == selectedChannel?.id // 执行语句
                                            ? AndroidTheme.channelSelected // 执行语句
                                            : Color.clear // 执行语句
                                    ) // 结束代码块
                                    .contentShape(Rectangle()) // 执行语句
                            } // 结束代码块
                            .buttonStyle(.plain) // 执行语句
                            .id(channel.id) // 执行语句
                            .accessibilityLabel(channel.channelName) // 执行语句
                        } // 结束代码块

                        Color.clear // 执行语句
                            .frame(height: max((proxy.size.height - rowHeight) / 2 - 8, 0)) // 执行语句
                    } // 结束代码块
                } // 结束代码块
                .padding(.vertical, 8) // 执行语句
                .onAppear { // 执行语句
                    scrollToSelection(reader, proxy: proxy) // 调用 scrollToSelection
                } // 结束代码块
                .onChange(of: revision) { _, _ in // 执行语句
                    scrollToSelection(reader, proxy: proxy) // 调用 scrollToSelection
                } // 结束代码块
                .onChange(of: selectedChannel?.id) { _, _ in // 执行语句
                    scrollToSelection(reader, proxy: proxy) // 调用 scrollToSelection
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        .background(AndroidTheme.drawerBackground) // 执行语句
    } // 结束代码块

    private func scrollToSelection(_ reader: ScrollViewProxy, proxy: GeometryProxy) { // 定义函数 scrollToSelection
        guard let selectedChannel else { return } // 前置条件守卫
        DispatchQueue.main.async { // 执行语句
            withAnimation(.easeOut(duration: 0.18)) { // 调用 withAnimation
                reader.scrollTo(selectedChannel.id, anchor: .center) // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

private struct GuidePane: View { // 定义结构体 GuidePane
    let channel: Channel? // 声明常量 channel
    let programs: [EpgProgram] // 声明常量 programs
    let state: GuideState // 声明常量 state
    let onRetry: () -> Void // 声明常量 onRetry

    var body: some View { // 声明变量 body
        VStack(alignment: .leading, spacing: 0) { // 调用 VStack
            VStack(alignment: .leading, spacing: 3) { // 调用 VStack
                Text("guide.today_title") // 调用 Text
                    .font(.system(size: 13)) // 执行语句
                    .foregroundStyle(AndroidTheme.guideAccent) // 执行语句
                Text(guideSubtitle) // 调用 Text
                    .font(.system(size: 18, weight: .bold)) // 执行语句
                    .foregroundStyle(Color.white) // 执行语句
                    .lineLimit(1) // 执行语句
            } // 结束代码块
            .padding(.horizontal, 14) // 执行语句
            .padding(.top, 12) // 执行语句
            .padding(.bottom, 10) // 执行语句

            switch state { // 分支匹配
            case .idle, .loading: // 分支选项
                guideMessage(L10n.t("guide.loading")) // 调用 guideMessage
            case .empty: // 分支选项
                guideMessage(L10n.t("guide.empty")) // 调用 guideMessage
            case .failed(let message): // 分支选项
                Button(action: onRetry) { // 调用 Button
                    Text("guide.load_failed") // 调用 Text
                        .font(.system(size: 14)) // 执行语句
                        .foregroundStyle(AndroidTheme.secondaryText) // 执行语句
                        .multilineTextAlignment(.center) // 执行语句
                        .accessibilityHint(message) // 执行语句
                        .frame(maxWidth: .infinity) // 执行语句
                        .padding(.horizontal, 18) // 执行语句
                        .padding(.vertical, 24) // 执行语句
                } // 结束代码块
                .buttonStyle(.plain) // 执行语句
            case .loaded: // 分支选项
                programList // 执行语句
            } // 结束代码块
        } // 结束代码块
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading) // 执行语句
        .background(AndroidTheme.guideBackground) // 执行语句
    } // 结束代码块

    private var programList: some View { // 声明变量 programList
        ScrollViewReader { reader in // 执行语句
            ScrollView(.vertical, showsIndicators: false) { // 调用 ScrollView
                LazyVStack(spacing: 0) { // 调用 LazyVStack
                    ForEach(programs) { program in // 调用 ForEach
                        let start = program.startLabel.isEmpty ? "--:--" : program.startLabel // 声明常量 start
                        let end = program.endLabel.isEmpty ? "--:--" : program.endLabel // 声明常量 end
                        Text("\(program.isCurrent ? "● " : "")\(start)–\(end)  \(program.title)") // 调用 Text
                            .font(.system(size: 14, weight: program.isCurrent ? .bold : .regular)) // 执行语句
                            .foregroundStyle( // 执行语句
                                program.isCurrent // 执行语句
                                    ? AndroidTheme.guideAccent // 执行语句
                                    : AndroidTheme.statusText // 执行语句
                            ) // 结束代码块
                            .lineLimit(1) // 执行语句
                            .truncationMode(.tail) // 执行语句
                            .frame(maxWidth: .infinity, minHeight: 42, alignment: .leading) // 执行语句
                            .padding(.horizontal, 8) // 执行语句
                            .background( // 执行语句
                                program.isCurrent // 执行语句
                                    ? AndroidTheme.channelSelected // 执行语句
                                    : Color.clear // 执行语句
                            ) // 结束代码块
                            .id(program.id) // 执行语句

                        Rectangle() // 调用 Rectangle
                            .fill(Color.white.opacity(0.09)) // 执行语句
                            .frame(height: 1) // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            .padding(.top, 6) // 执行语句
            .onAppear { // 执行语句
                scrollToCurrent(reader) // 调用 scrollToCurrent
            } // 结束代码块
            .onChange(of: programs.count) { _, _ in // 执行语句
                scrollToCurrent(reader) // 调用 scrollToCurrent
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func guideMessage(_ message: String) -> some View { // 定义函数 guideMessage
        Text(message) // 调用 Text
            .font(.system(size: 14)) // 执行语句
            .foregroundStyle(AndroidTheme.secondaryText) // 执行语句
            .multilineTextAlignment(.center) // 执行语句
            .frame(maxWidth: .infinity) // 执行语句
            .padding(.horizontal, 18) // 执行语句
            .padding(.top, 24) // 执行语句
    } // 结束代码块

    private var guideSubtitle: String { // 声明变量 guideSubtitle
        let name = channel?.channelName ?? L10n.t("guide.fallback_name") // 声明常量 name
        return "\(name) · \(EpgDate.todayLabel())" // 返回结果
    } // 结束代码块

    private func scrollToCurrent(_ reader: ScrollViewProxy) { // 定义函数 scrollToCurrent
        guard let current = programs.first(where: \.isCurrent) else { return } // 前置条件守卫
        DispatchQueue.main.async { // 执行语句
            reader.scrollTo(current.id, anchor: .center) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

private struct LoadingOverlay: View { // 定义结构体 LoadingOverlay
    let message: String // 声明常量 message

    var body: some View { // 声明变量 body
        ZStack { // 执行语句
            AndroidTheme.loadingBackground.ignoresSafeArea() // 执行语句
            VStack(spacing: 16) { // 调用 VStack
                ProgressView() // 调用 ProgressView
                    .progressViewStyle(.circular) // 执行语句
                    .tint(AndroidTheme.progress) // 执行语句
                    .scaleEffect(1.05) // 执行语句
                Text(message) // 调用 Text
                    .font(.system(size: 14)) // 执行语句
                    .foregroundStyle(AndroidTheme.statusText) // 执行语句
                    .multilineTextAlignment(.center) // 执行语句
                    .lineLimit(2) // 执行语句
                    .padding(.horizontal, 24) // 执行语句
            } // 结束代码块
        } // 结束代码块
        .allowsHitTesting(false) // 执行语句
    } // 结束代码块
} // 结束代码块

private struct BufferingBadge: View { // 定义结构体 BufferingBadge
    let message: String // 声明常量 message

    var body: some View { // 声明变量 body
        VStack { // 执行语句
            HStack(spacing: 9) { // 调用 HStack
                ProgressView() // 调用 ProgressView
                    .progressViewStyle(.circular) // 执行语句
                    .tint(AndroidTheme.progress) // 执行语句
                    .scaleEffect(0.8) // 执行语句
                Text(message) // 调用 Text
                    .font(.system(size: 13, weight: .medium)) // 执行语句
                    .foregroundStyle(AndroidTheme.statusText) // 执行语句
                    .lineLimit(1) // 执行语句
            } // 结束代码块
            .padding(.horizontal, 14) // 执行语句
            .padding(.vertical, 9) // 执行语句
            .background(Color.black.opacity(0.68)) // 执行语句
            .clipShape(Capsule()) // 执行语句
            .padding(.top, 18) // 执行语句

            Spacer() // 调用 Spacer
        } // 结束代码块
        .frame(maxWidth: .infinity, maxHeight: .infinity) // 执行语句
        .allowsHitTesting(false) // 执行语句
    } // 结束代码块
} // 结束代码块

private struct ErrorOverlay: View { // 定义结构体 ErrorOverlay
    let title: String // 声明常量 title
    let message: String // 声明常量 message
    let primaryTitle: String // 声明常量 primaryTitle
    let primaryAction: () -> Void // 声明常量 primaryAction
    let secondaryTitle: String? // 声明常量 secondaryTitle
    let secondaryAction: (() -> Void)? // 声明常量 secondaryAction

    var body: some View { // 声明变量 body
        ZStack { // 执行语句
            Color.black.opacity(0.92).ignoresSafeArea() // 执行语句
            VStack(spacing: 14) { // 调用 VStack
                Text(title) // 调用 Text
                    .font(.system(size: 18, weight: .bold)) // 执行语句
                    .foregroundStyle(AndroidTheme.statusText) // 执行语句
                Text(message) // 调用 Text
                    .font(.system(size: 14)) // 执行语句
                    .foregroundStyle(AndroidTheme.secondaryText) // 执行语句
                    .multilineTextAlignment(.center) // 执行语句
                    .lineLimit(4) // 执行语句

                HStack(spacing: 12) { // 调用 HStack
                    Button(primaryTitle, action: primaryAction) // 调用 Button
                        .buttonStyle(AndroidButtonStyle()) // 执行语句
                    if let secondaryTitle, let secondaryAction { // 条件判断
                        Button(secondaryTitle, action: secondaryAction) // 调用 Button
                            .buttonStyle(AndroidButtonStyle()) // 执行语句
                    } // 结束代码块
                } // 结束代码块
                .padding(.top, 4) // 执行语句
            } // 结束代码块
            .padding(24) // 执行语句
            .frame(maxWidth: 420) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

private struct AndroidButtonStyle: ButtonStyle { // 定义结构体 AndroidButtonStyle
    func makeBody(configuration: Configuration) -> some View { // 定义函数 makeBody
        configuration.label // 执行语句
            .font(.system(size: 14, weight: .semibold)) // 执行语句
            .foregroundStyle(Color.white) // 执行语句
            .padding(.horizontal, 18) // 执行语句
            .padding(.vertical, 10) // 执行语句
            .background( // 执行语句
                configuration.isPressed // 执行语句
                    ? AndroidTheme.channelFocus // 执行语句
                    : AndroidTheme.channelSelected // 执行语句
            ) // 结束代码块
            .clipShape(Capsule()) // 执行语句
    } // 结束代码块
} // 结束代码块

struct PlayerLayerView: UIViewRepresentable { // 定义结构体 PlayerLayerView
    let player: AVPlayer // 声明常量 player

    func makeUIView(context: Context) -> PlayerSurfaceView { // 定义函数 makeUIView
        let view = PlayerSurfaceView() // 声明常量 view
        view.backgroundColor = .black // 赋值 view.backgroundColor
        view.playerLayer.videoGravity = .resizeAspect // 赋值 view.playerLayer.vide...
        view.playerLayer.player = player // 赋值 view.playerLayer.player
        return view // 返回结果
    } // 结束代码块

    func updateUIView(_ uiView: PlayerSurfaceView, context: Context) { // 定义函数 updateUIView
        if uiView.playerLayer.player !== player { // 条件判断
            uiView.playerLayer.player = player // 赋值 uiView.playerLayer.pl...
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

final class PlayerSurfaceView: UIView { // 定义类 PlayerSurfaceView
    override class var layerClass: AnyClass { // 定义类 var
        AVPlayerLayer.self // 执行语句
    } // 结束代码块

    var playerLayer: AVPlayerLayer { // 声明变量 playerLayer
        layer as! AVPlayerLayer // 执行语句
    } // 结束代码块
} // 结束代码块

struct AuthWebViewContainer: UIViewRepresentable { // 定义结构体 AuthWebViewContainer
    let webView: WKWebView // 声明常量 webView

    func makeUIView(context: Context) -> WKWebView { // 定义函数 makeUIView
        webView // 执行语句
    } // 结束代码块

    func updateUIView(_ uiView: WKWebView, context: Context) {} // 定义函数 updateUIView
} // 结束代码块

private enum AndroidTheme { // 定义枚举 AndroidTheme
    static let loadingBackground = Color(red: 11 / 255, green: 11 / 255, blue: 11 / 255) // 声明常量 loadingBackground
    static let drawerBackground = Color(red: 11 / 255, green: 11 / 255, blue: 11 / 255).opacity(0.95) // 声明常量 drawerBackground
    static let guideBackground = Color(red: 22 / 255, green: 22 / 255, blue: 22 / 255).opacity(0.95) // 声明常量 guideBackground
    static let progress = Color(red: 66 / 255, green: 165 / 255, blue: 245 / 255) // 声明常量 progress
    static let statusText = Color(red: 232 / 255, green: 242 / 255, blue: 1) // 声明常量 statusText
    static let secondaryText = Color(red: 176 / 255, green: 190 / 255, blue: 197 / 255) // 声明常量 secondaryText
    static let guideAccent = Color(red: 144 / 255, green: 202 / 255, blue: 249 / 255) // 声明常量 guideAccent
    static let channelSelected = Color(red: 13 / 255, green: 71 / 255, blue: 161 / 255) // 声明常量 channelSelected
    static let channelFocus = Color(red: 30 / 255, green: 136 / 255, blue: 229 / 255) // 声明常量 channelFocus
} // 结束代码块
