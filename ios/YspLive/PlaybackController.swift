import AVFoundation // 引入依赖 AVFoundation
import Combine // 引入依赖 Combine
import Foundation // 引入依赖 Foundation
import UIKit // 引入依赖 UIKit
import WebKit // 引入依赖 WebKit

final class PlaybackController: NSObject, ObservableObject { // 定义类 PlaybackController
    @Published private(set) var currentChannel: Channel? // 注解/属性标记
    @Published private(set) var player: AVPlayer? // 注解/属性标记
    @Published private(set) var status = L10n.t("playback.initial_status") // 注解/属性标记
    @Published private(set) var isPreparing = false // 注解/属性标记
    @Published private(set) var isBuffering = false // 注解/属性标记
    @Published private(set) var hasVisibleVideo = false // 注解/属性标记
    @Published private(set) var usesOfficialPlayer = false // 注解/属性标记
    @Published var errorMessage: String? // 注解/属性标记

    let webView: WKWebView // 声明常量 webView

    private static let bridgeName = "yspBridge" // 声明常量 bridgeName
    private static let cctvWebFallbackEnabled = false // 声明常量 cctvWebFallbackEnabled
    private static let knownEncryptedPids: Set<String> = [ // 声明常量 knownEncryptedPids
        "600002493", // 执行语句
        "600002309", // 执行语句
        "600002521" // 执行语句
    ] // 结束代码块
    // Match the Android auth WebView so the official page returns the same（中文说明：返回）
    // player payload and HLS streams.（中文说明：加载、载荷）
    private static let userAgent = // 声明常量 userAgent
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36" // 执行语句
    private static let cctvUserAgent = // 声明常量 cctvUserAgent
        "Mozilla/5.0 (iPhone; CPU iPhone OS 26_4 like Mac OS X) " + // 执行语句
        "AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.4 " + // 执行语句
        "Mobile/15E148 Safari/604.1" // 执行语句
    private static let cctvPagePaths: [String: String] = [ // 声明常量 cctvPagePaths
        "CCTV1": "cctv1", // 执行语句
        "CCTV2": "cctv2", // 执行语句
        "CCTV3": "cctv3", // 执行语句
        "CCTV4": "cctv4", // 执行语句
        "CCTV5": "cctv5", // 执行语句
        "CCTV5+": "cctv5plus", // 执行语句
        "CCTV6": "cctv6", // 执行语句
        "CCTV7": "cctv7", // 执行语句
        "CCTV8": "cctv8", // 执行语句
        "CCTV9": "cctvjilu", // 执行语句
        "CCTV10": "cctv10", // 执行语句
        "CCTV11": "cctv11", // 执行语句
        "CCTV12": "cctv12", // 执行语句
        "CCTV13": "cctv13", // 执行语句
        "CCTV14": "cctvchild", // 执行语句
        "CCTV15": "cctv15", // 执行语句
        "CCTV16-HD": "cctv16", // 执行语句
        "CCTV16(4K)": "cctv16", // 执行语句
        "CCTV17": "cctv17" // 执行语句
    ] // 结束代码块

    private enum RenderMode { // 定义枚举 RenderMode
        case idle // 分支选项
        case native // 分支选项
        case official // 分支选项
    } // 结束代码块

    private var renderMode = RenderMode.idle // 声明变量 renderMode
    private var generation = 0 // 声明变量 generation
    private var pendingChannel: Channel? // 声明变量 pendingChannel
    private var authTimeoutTask: Task<Void, Never>? // 声明变量 authTimeoutTask
    private var fallbackRetryTask: Task<Void, Never>? // 声明变量 fallbackRetryTask
    private var fallbackRetryAttempts = 0 // 声明变量 fallbackRetryAttempts
    private var watchdogTimer: Timer? // 声明变量 watchdogTimer
    private var watchdogStartedAt = Date() // 声明变量 watchdogStartedAt
    private var lastWatchdogActionAt = Date.distantPast // 声明变量 lastWatchdogActionAt
    private var itemStatusObservation: NSKeyValueObservation? // 声明变量 itemStatusObservation
    private var timeControlObservation: NSKeyValueObservation? // 声明变量 timeControlObservation
    private var periodicTimeObserver: Any? // 声明变量 periodicTimeObserver
    private var observedPlayer: AVPlayer? // 声明变量 observedPlayer
    private var observers: [NSObjectProtocol] = [] // 声明变量 observers
    private var hasRenderedFrame = false // 声明变量 hasRenderedFrame
    private var lastObservedTime = CMTime.invalid // 声明变量 lastObservedTime
    private var lastProgressAt = Date.distantPast // 声明变量 lastProgressAt
    private var nativeRecoveryAttempts = 0 // 声明变量 nativeRecoveryAttempts
    private var usedOfficialFallback = false // 声明变量 usedOfficialFallback
    private var cctvFallbackUsed = false // 声明变量 cctvFallbackUsed
    private var playingCctvFallback = false // 声明变量 playingCctvFallback
    private var officialStartedAt = Date() // 声明变量 officialStartedAt
    private var officialPlaying = false // 声明变量 officialPlaying
    private var officialProbeInFlight = false // 声明变量 officialProbeInFlight
    private var officialProbeStartedAt = Date.distantPast // 声明变量 officialProbeStartedAt
    private var officialLastPosition = 0.0 // 声明变量 officialLastPosition
    private var officialVideoId: String? // 声明变量 officialVideoId
    private var officialLastProgressAt = Date.distantPast // 声明变量 officialLastProgressAt
    private var officialRecoveryAttempts = 0 // 声明变量 officialRecoveryAttempts
    private var officialHealthySince: Date? // 声明变量 officialHealthySince
    private var qualityLadder: [QualityOption] = [] // 声明变量 qualityLadder
    private var qualityIndex = -1 // 声明变量 qualityIndex
    private var backupUrls: [URL] = [] // 声明变量 backupUrls
    private var backupIndex = 0 // 声明变量 backupIndex
    private var playingBackup = false // 声明变量 playingBackup
    private var officialHasVideoFrame = false // 声明变量 officialHasVideoFrame
    private var isForeground = true // 声明变量 isForeground
    private var backgroundedAt: Date? // 声明变量 backgroundedAt

    override init() { // 执行语句
        let configuration = WKWebViewConfiguration() // 声明常量 configuration
        configuration.allowsInlineMediaPlayback = true // 赋值 configuration.allowsI...
        configuration.mediaTypesRequiringUserActionForPlayback = [] // 赋值 configuration.mediaTy...
        let contentController = WKUserContentController() // 声明常量 contentController
        configuration.userContentController = contentController // 赋值 configuration.userCon...
        webView = WKWebView(frame: .zero, configuration: configuration) // 赋值 webView

        super.init() // 执行语句

        contentController.add(self, name: Self.bridgeName) // 执行语句
        installScripts(into: contentController) // 调用 installScripts
        webView.navigationDelegate = self // 赋值 webView.navigationDel...
        webView.customUserAgent = Self.userAgent // 赋值 webView.customUserAgent
        webView.alpha = 0.01 // 赋值 webView.alpha
        webView.isOpaque = false // 赋值 webView.isOpaque
        webView.backgroundColor = .clear // 赋值 webView.backgroundColor
        webView.scrollView.isScrollEnabled = false // 赋值 webView.scrollView.is...
        webView.allowsBackForwardNavigationGestures = false // 赋值 webView.allowsBackFor...

        NotificationCenter.default.addObserver( // 执行语句
            self, // 执行语句
            selector: #selector(handleItemFailure(_:)), // 执行语句
            name: .AVPlayerItemFailedToPlayToEndTime, // 执行语句
            object: nil // 执行语句
        ) // 结束代码块
        observers.append( // 执行语句
            NotificationCenter.default.addObserver( // 执行语句
                forName: .AVPlayerItemPlaybackStalled, // 执行语句
                object: nil, // 执行语句
                queue: .main // 执行语句
            ) { [weak self] _ in // 执行语句
                guard let self, self.renderMode == .native else { return } // 前置条件守卫
                self.isBuffering = true // 赋值 self.isBuffering
                self.status = L10n.t("status.buffering") // 赋值 self.status
            } // 结束代码块
        ) // 结束代码块
        observers.append( // 执行语句
            NotificationCenter.default.addObserver( // 执行语句
                forName: UIApplication.didEnterBackgroundNotification, // 执行语句
                object: nil, // 执行语句
                queue: .main // 执行语句
            ) { [weak self] _ in // 执行语句
                self?.isForeground = false // 赋值 self?.isForeground
                self?.backgroundedAt = Date() // 赋值 self?.backgroundedAt
            } // 结束代码块
        ) // 结束代码块
        observers.append( // 执行语句
            NotificationCenter.default.addObserver( // 执行语句
                forName: UIApplication.willEnterForegroundNotification, // 执行语句
                object: nil, // 执行语句
                queue: .main // 执行语句
            ) { [weak self] _ in // 执行语句
                guard let self else { return } // 前置条件守卫
                self.isForeground = true // 赋值 self.isForeground
                self.resumeAfterForeground() // 调用 resumeAfterForeground
            } // 结束代码块
        ) // 结束代码块
    } // 结束代码块

    deinit { // 执行语句
        authTimeoutTask?.cancel() // 执行语句
        fallbackRetryTask?.cancel() // 执行语句
        watchdogTimer?.invalidate() // 执行语句
        itemStatusObservation?.invalidate() // 执行语句
        timeControlObservation?.invalidate() // 执行语句
        if let periodicTimeObserver, let observedPlayer { // 条件判断
            observedPlayer.removeTimeObserver(periodicTimeObserver) // 执行语句
        } // 结束代码块
        NotificationCenter.default.removeObserver(self) // 执行语句
        observers.forEach { NotificationCenter.default.removeObserver($0) } // 执行语句
    } // 结束代码块

    func play(_ channel: Channel) { // 定义函数 play
        beginPlay(channel, resetRecovery: true) // 调用 beginPlay
    } // 结束代码块

    private func beginPlay(_ channel: Channel, resetRecovery: Bool) { // 定义函数 beginPlay
        guard !channel.pid.isEmpty else { // 前置条件守卫
            errorMessage = L10n.t("error.channel_missing_pid") // 赋值 errorMessage
            return // 返回结果
        } // 结束代码块

        generation &+= 1 // 执行语句
        let token = generation // 声明常量 token
        authTimeoutTask?.cancel() // 执行语句
        authTimeoutTask = nil // 赋值 authTimeoutTask
        fallbackRetryTask?.cancel() // 执行语句
        fallbackRetryTask = nil // 赋值 fallbackRetryTask
        stopWatchdog() // 调用 stopWatchdog
        tearDownNativePlayer() // 调用 tearDownNativePlayer

        currentChannel = channel // 赋值 currentChannel
        pendingChannel = channel // 赋值 pendingChannel
        renderMode = .idle // 赋值 renderMode
        usesOfficialPlayer = false // 赋值 usesOfficialPlayer
        playingCctvFallback = false // 赋值 playingCctvFallback
        backupUrls = [] // 赋值 backupUrls
        backupIndex = 0 // 赋值 backupIndex
        playingBackup = false // 赋值 playingBackup
        officialHasVideoFrame = false // 赋值 officialHasVideoFrame
        isPreparing = true // 赋值 isPreparing
        isBuffering = false // 赋值 isBuffering
        hasVisibleVideo = false // 赋值 hasVisibleVideo
        errorMessage = nil // 赋值 errorMessage
        status = L10n.t("status.auth_loading") // 赋值 status
        hasRenderedFrame = false // 赋值 hasRenderedFrame
        lastObservedTime = .invalid // 赋值 lastObservedTime
        lastProgressAt = Date() // 赋值 lastProgressAt
        officialPlaying = false // 赋值 officialPlaying
        officialProbeInFlight = false // 赋值 officialProbeInFlight
        webView.isHidden = false // 赋值 webView.isHidden
        webView.alpha = 0.01 // 赋值 webView.alpha
        webView.customUserAgent = Self.userAgent // 赋值 webView.customUserAgent
        configureAudioSession() // 调用 configureAudioSession
        webView.evaluateJavaScript( // 执行语句
            "window.__yspStopBackupPlayer && window.__yspStopBackupPlayer();" // 执行语句
        ) { _, _ in } // 执行语句
        if resetRecovery { // 条件判断
            nativeRecoveryAttempts = 0 // 赋值 nativeRecoveryAttempts
            usedOfficialFallback = false // 赋值 usedOfficialFallback
            cctvFallbackUsed = false // 赋值 cctvFallbackUsed
            playingCctvFallback = false // 赋值 playingCctvFallback
            officialRecoveryAttempts = 0 // 赋值 officialRecoveryAttempts
            officialHealthySince = nil // 赋值 officialHealthySince
            officialVideoId = nil // 赋值 officialVideoId
            qualityLadder = [] // 赋值 qualityLadder
            qualityIndex = -1 // 赋值 qualityIndex
        } // 结束代码块

        guard let url = channel.resolvedPageURL else { // 前置条件守卫
            isPreparing = false // 赋值 isPreparing
            errorMessage = L10n.t("error.channel_invalid_url") // 赋值 errorMessage
            return // 返回结果
        } // 结束代码块
        let pageUserAgent = channel.isFengshows ? Self.cctvUserAgent : Self.userAgent
        webView.customUserAgent = pageUserAgent
        var request = URLRequest(url: url) // 声明变量 request
        request.cachePolicy = .reloadIgnoringLocalCacheData // 赋值 request.cachePolicy
        request.setValue(pageUserAgent, forHTTPHeaderField: "User-Agent") // 执行语句
        webView.load(request) // 执行语句

        authTimeoutTask = Task { [weak self] in // 赋值 authTimeoutTask
            try? await Task.sleep(nanoseconds: 20_000_000_000) // 执行语句
            guard !Task.isCancelled else { return } // 前置条件守卫
            await MainActor.run { // 执行语句
                guard // 执行语句
                    let self, // 声明常量 self
                    token == self.generation, // 执行语句
                    self.isPreparing, // 执行语句
                    self.renderMode == .idle, // 执行语句
                    self.pendingChannel?.pid == channel.pid // 执行语句
                else { // 否则分支
                    return // 返回结果
                } // 结束代码块
                self.failPlayback( // 调用 failPlayback
                    title: L10n.t("title.auth_timeout"), // 执行语句
                    message: L10n.t("msg.auth_timeout") // 执行语句
                ) // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    func reload() { // 定义函数 reload
        if let channel = currentChannel { // 条件判断
            play(channel) // 调用 play
        } // 结束代码块
    } // 结束代码块

    func stop() { // 定义函数 stop
        generation &+= 1 // 执行语句
        authTimeoutTask?.cancel() // 执行语句
        authTimeoutTask = nil // 赋值 authTimeoutTask
        fallbackRetryTask?.cancel() // 执行语句
        fallbackRetryTask = nil // 赋值 fallbackRetryTask
        stopWatchdog() // 调用 stopWatchdog
        tearDownNativePlayer() // 调用 tearDownNativePlayer
        pendingChannel = nil // 赋值 pendingChannel
        renderMode = .idle // 赋值 renderMode
        usesOfficialPlayer = false // 赋值 usesOfficialPlayer
        playingCctvFallback = false // 赋值 playingCctvFallback
        backupUrls = [] // 赋值 backupUrls
        backupIndex = 0 // 赋值 backupIndex
        playingBackup = false // 赋值 playingBackup
        officialHasVideoFrame = false // 赋值 officialHasVideoFrame
        isPreparing = false // 赋值 isPreparing
        isBuffering = false // 赋值 isBuffering
        hasVisibleVideo = false // 赋值 hasVisibleVideo
        hasRenderedFrame = false // 赋值 hasRenderedFrame
        status = L10n.t("playback.initial_status") // 赋值 status
        webView.isHidden = true // 赋值 webView.isHidden
        webView.alpha = 0.01 // 赋值 webView.alpha
        webView.stopLoading() // 执行语句
        webView.evaluateJavaScript( // 执行语句
            "window.__yspPauseOfficialVideo && window.__yspPauseOfficialVideo();" // 执行语句
        ) { _, _ in } // 执行语句
    } // 结束代码块

    private func installScripts(into controller: WKUserContentController) { // 定义函数 installScripts
        let compatibilityShim = """
        (function () {
          if (!window.YspAndroidBridge) {
            window.YspAndroidBridge = {
              postMessage: function (text) {
                try {
                  window.webkit.messageHandlers.yspBridge.postMessage(String(text));
                } catch (error) {}
              },
              isOfficialPlayerMode: function () { return false; }
            };
          }
        })();
        """ // 执行语句
        controller.addUserScript( // 执行语句
            WKUserScript( // 调用 WKUserScript
                source: compatibilityShim, // 执行语句
                injectionTime: .atDocumentStart, // 执行语句
                forMainFrameOnly: true // 执行语句
            ) // 结束代码块
        ) // 结束代码块

        if let url = Bundle.main.url(forResource: "auth_bridge", withExtension: "js"), // 条件判断
           let script = try? String(contentsOf: url, encoding: .utf8) { // 声明常量 script
            controller.addUserScript( // 执行语句
                WKUserScript( // 调用 WKUserScript
                    source: script, // 执行语句
                    injectionTime: .atDocumentStart, // 执行语句
                    forMainFrameOnly: true // 执行语句
                ) // 结束代码块
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func handleBridgeMessage(_ raw: String) { // 定义函数 handleBridgeMessage
        guard raw.utf8.count <= 256 * 1024 else { return } // 前置条件守卫
        guard // 执行语句
            let data = raw.data(using: .utf8), // 声明常量 data
            let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any], // 声明常量 object
            let type = object["type"] as? String // 声明常量 type
        else { // 否则分支
            return // 返回结果
        } // 结束代码块

        switch type { // 分支匹配
        case "bridge_ready": // 分支选项
            if isPreparing, renderMode == .idle { // 条件判断
                status = L10n.t("status.official_loaded") // 赋值 status
            } // 结束代码块

        case "live_info": // 分支选项
            guard let channel = pendingChannel else { return } // 前置条件守卫
            guard // 执行语句
                let rawURL = object["playurl"] as? String, // 声明常量 rawURL
                let url = URL(string: rawURL), // 声明常量 url
                url.scheme?.lowercased() == "https", // 执行语句
                url.user == nil, // 执行语句
                url.password == nil, // 执行语句
                url.host?.isEmpty == false, // 执行语句
                url.path.lowercased().hasSuffix(".m3u8") || url.path.lowercased().hasSuffix(".flv") // 执行语句
            else { // 否则分支
                failPlayback( // 调用 failPlayback
                    title: L10n.t("title.stream_failed"), // 执行语句
                    message: L10n.t("msg.invalid_stream") // 执行语句
                ) // 结束代码块
                return // 返回结果
            } // 结束代码块
            if let livePid = object["livepid"] as? String, // 条件判断
               !livePid.isEmpty, // 执行语句
               livePid != channel.pid { // 执行语句
                return // 返回结果
            } // 结束代码块
            backupUrls = backupURLs(in: object, excluding: url) // 赋值 backupUrls
            backupIndex = 0 // 赋值 backupIndex
            playingBackup = false // 赋值 playingBackup
            officialHasVideoFrame = false // 赋值 officialHasVideoFrame
            officialPlaying = false // 赋值 officialPlaying
            officialRecoveryAttempts = 0 // 赋值 officialRecoveryAttempts
            officialHealthySince = nil // 赋值 officialHealthySince
            lastWatchdogActionAt = .distantPast // 赋值 lastWatchdogActionAt
            let token = generation // 声明常量 token
            let encryption = encryptionFlag(in: object) // 声明常量 encryption
            updateQualityLadder( // 调用 updateQualityLadder
                formats: object["formats"] as? [[String: Any]], // 执行语句
                currentDefinition: stringValue(object["defn"]) // 执行语句
            ) // 结束代码块
            pendingChannel = nil // 赋值 pendingChannel
            authTimeoutTask?.cancel() // 执行语句
            authTimeoutTask = nil // 赋值 authTimeoutTask
            if (encryption != nil && encryption != 0) || url.path.lowercased().hasSuffix(".flv") { // 条件判断
                logPlayback( // 调用 logPlayback
                    "live_info pid=\(channel.pid) mode=official " + // 执行语句
                    "host=\(url.host ?? "unknown") backups=\(backupUrls.count)" // 执行语句
                ) // 结束代码块
                beginOfficialPlayback(generation: token, automaticFallback: false) // 调用 beginOfficialPlayback
            } else if Self.knownEncryptedPids.contains(channel.pid) { // 否则若满足条件
                logPlayback( // 调用 logPlayback
                    "live_info pid=\(channel.pid) mode=official-known " + // 执行语句
                    "host=\(url.host ?? "unknown") backups=\(backupUrls.count)" // 执行语句
                ) // 结束代码块
                beginOfficialPlayback(generation: token, automaticFallback: false) // 调用 beginOfficialPlayback
            } else { // 否则分支
                logPlayback( // 调用 logPlayback
                    "live_info pid=\(channel.pid) mode=native " + // 执行语句
                    "host=\(url.host ?? "unknown") backups=\(backupUrls.count)" // 执行语句
                ) // 结束代码块
                startNativePlayback(url: url, generation: token) // 调用 startNativePlayback
            } // 结束代码块

        case "playing": // 分支选项
            guard renderMode == .official else { return } // 前置条件守卫
            if let reportedBackup = boolValue(object["backup"]) { // 条件判断
                if playingBackup, !reportedBackup { // 条件判断
                    return // 返回结果
                } // 结束代码块
                playingBackup = reportedBackup // 赋值 playingBackup
            } // 结束代码块
            fallbackRetryTask?.cancel() // 执行语句
            fallbackRetryTask = nil // 赋值 fallbackRetryTask
            fallbackRetryAttempts = 0 // 赋值 fallbackRetryAttempts
            officialPlaying = true // 赋值 officialPlaying
            officialLastProgressAt = Date() // 赋值 officialLastProgressAt
            let width = (object["width"] as? NSNumber)?.intValue ?? 0 // 声明常量 width
            let height = (object["height"] as? NSNumber)?.intValue ?? 0 // 声明常量 height
            if width > 0, height > 0 { // 条件判断
                officialHasVideoFrame = true // 赋值 officialHasVideoFrame
            } // 结束代码块
            logPlayback( // 调用 logPlayback
                "playing backup=\(playingBackup) width=\(width) " + // 执行语句
                "height=\(height) hasFrame=\(officialHasVideoFrame)" // 执行语句
            ) // 结束代码块
            if officialHasVideoFrame { // 条件判断
                hasVisibleVideo = true // 赋值 hasVisibleVideo
                isPreparing = false // 赋值 isPreparing
                isBuffering = false // 赋值 isBuffering
                status = playingBackup // 赋值 status
                    ? L10n.t("status.playing_backup") // 执行语句
                    : L10n.t("status.playing") // 执行语句
            } else { // 否则分支
                isBuffering = true // 赋值 isBuffering
                status = playingBackup // 赋值 status
                    ? L10n.t("status.backup_started_waiting") // 执行语句
                    : L10n.t("status.video_started_waiting") // 执行语句
            } // 结束代码块

        case "buffering": // 分支选项
            guard renderMode == .official else { return } // 前置条件守卫
            if let reportedBackup = boolValue(object["backup"]), // 条件判断
               playingBackup, // 执行语句
               !reportedBackup { // 执行语句
                return // 返回结果
            } // 结束代码块
            isBuffering = true // 赋值 isBuffering
            status = L10n.t("status.buffering") // 赋值 status
            logPlayback( // 调用 logPlayback
                "buffering backup=\(playingBackup) visible=\(hasVisibleVideo)" // 执行语句
            ) // 结束代码块

        case "video_size": // 分支选项
            guard renderMode == .official else { return } // 前置条件守卫
            if let reportedBackup = boolValue(object["backup"]), // 条件判断
               playingBackup, // 执行语句
               !reportedBackup { // 执行语句
                return // 返回结果
            } // 结束代码块
            let width = (object["width"] as? NSNumber)?.intValue ?? 0 // 声明常量 width
            let height = (object["height"] as? NSNumber)?.intValue ?? 0 // 声明常量 height
            if width > 0, height > 0 { // 条件判断
                officialHasVideoFrame = true // 赋值 officialHasVideoFrame
                officialLastProgressAt = Date() // 赋值 officialLastProgressAt
                hasVisibleVideo = true // 赋值 hasVisibleVideo
                isPreparing = false // 赋值 isPreparing
                isBuffering = false // 赋值 isBuffering
                status = playingBackup // 赋值 status
                    ? L10n.t("status.playing_backup") // 执行语句
                    : L10n.t("status.playing") // 执行语句
            } // 结束代码块

        case "video_progress": // 分支选项
            guard renderMode == .official else { return } // 前置条件守卫
            if let reportedBackup = boolValue(object["backup"]), // 条件判断
               playingBackup, // 执行语句
               !reportedBackup { // 执行语句
                return // 返回结果
            } // 结束代码块
            let width = (object["width"] as? NSNumber)?.intValue ?? 0 // 声明常量 width
            let height = (object["height"] as? NSNumber)?.intValue ?? 0 // 声明常量 height
            guard width > 0, height > 0 else { return } // 前置条件守卫
            officialHasVideoFrame = true // 赋值 officialHasVideoFrame
            officialPlaying = true // 赋值 officialPlaying
            officialLastProgressAt = Date() // 赋值 officialLastProgressAt
            hasVisibleVideo = true // 赋值 hasVisibleVideo
            isPreparing = false // 赋值 isPreparing
            isBuffering = false // 赋值 isBuffering
            status = playingBackup // 赋值 status
                ? L10n.t("status.playing_backup") // 执行语句
                : L10n.t("status.playing") // 执行语句

        case "playback_error": // 分支选项
            let message = object["message"] as? String ?? L10n.t("msg.official_error") // 声明常量 message
            if let reportedBackup = boolValue(object["backup"]), // 条件判断
               playingBackup, // 执行语句
               !reportedBackup { // 执行语句
                return // 返回结果
            } // 结束代码块
            if renderMode == .official || isPreparing { // 条件判断
                if tryNextBackup( // 条件判断
                    generation: generation, // 执行语句
                    reason: message // 执行语句
                ) { // 执行语句
                    return // 返回结果
                } // 结束代码块
                failPlayback(title: L10n.t("title.playback_failed"), message: message) // 调用 failPlayback
            } // 结束代码块

        case "error": // 分支选项
            let message = object["message"] as? String ?? L10n.t("msg.official_error") // 声明常量 message
            if isPreparing { // 条件判断
                failPlayback(title: L10n.t("title.stream_failed"), message: message) // 调用 failPlayback
            } // 结束代码块

        default: // 分支选项
            break // 跳出循环或分支
        } // 结束代码块
    } // 结束代码块

    private func encryptionFlag(in object: [String: Any]) -> Int? { // 定义函数 encryptionFlag
        func number(_ value: Any?) -> Int? { // 定义函数 number
            if let value = value as? NSNumber { return value.intValue } // 条件判断
            if let value = value as? String { return Int(value) } // 条件判断
            return nil // 返回结果
        } // 结束代码块

        if let direct = number(object["encrypt"]) { return direct } // 条件判断
        guard let formats = object["formats"] as? [[String: Any]] else { // 前置条件守卫
            return nil // 返回结果
        } // 结束代码块
        var sawEncryption = false // 声明变量 sawEncryption
        for format in formats { // 遍历循环
            guard let value = number(format["encrypt"]) else { continue } // 前置条件守卫
            sawEncryption = true // 赋值 sawEncryption
            if value != 0 { return value } // 条件判断
        } // 结束代码块
        return sawEncryption ? 0 : nil // 返回结果
    } // 结束代码块

    private func backupURLs( // 定义函数 backupURLs
        in object: [String: Any], // 执行语句
        excluding primary: URL // 执行语句
    ) -> [URL] { // 执行语句
        guard let values = object["backupurls"] as? [String] else { // 前置条件守卫
            return [] // 返回结果
        } // 结束代码块
        var seen = Set([primary.absoluteString]) // 声明变量 seen
        var result: [URL] = [] // 声明变量 result
        for value in values.prefix(16) { // 遍历循环
            guard result.count < 4 else { break } // 前置条件守卫
            guard // 执行语句
                let url = URL(string: value), // 声明常量 url
                url.scheme?.lowercased() == "https", // 执行语句
                url.user == nil, // 执行语句
                url.password == nil, // 执行语句
                !url.path.isEmpty, // 执行语句
                url.path.lowercased().hasSuffix(".m3u8"), // 执行语句
                url.host?.isEmpty == false // 执行语句
            else { // 否则分支
                continue // 跳过本轮继续循环
            } // 结束代码块
            if seen.insert(url.absoluteString).inserted { // 条件判断
                result.append(url) // 执行语句
            } // 结束代码块
        } // 结束代码块
        return result // 返回结果
    } // 结束代码块

    private func updateQualityLadder( // 定义函数 updateQualityLadder
        formats: [[String: Any]]?, // 执行语句
        currentDefinition: String? // 执行语句
    ) { // 执行语句
        guard let formats, !formats.isEmpty else { // 前置条件守卫
            qualityLadder = [] // 赋值 qualityLadder
            qualityIndex = -1 // 赋值 qualityIndex
            return // 返回结果
        } // 结束代码块
        var options: [(ordinal: Int, option: QualityOption)] = [] // 声明变量 options
        for (ordinal, format) in formats.enumerated() { // 遍历循环
            let fn = stringValue(format["fn"]) // 声明常量 fn
            guard !fn.isEmpty, fn.lowercased() != "audio" else { continue } // 前置条件守卫
            let fnName = stringValue(format["fnname"]) // 声明常量 fnName
            let defnName = stringValue(format["defnname"]) // 声明常量 defnName
            let defnRate = stringValue(format["defnrate"]) // 声明常量 defnRate
            if fnName.lowercased().contains("audio") || // 条件判断
                defnName.lowercased().contains("audio") { // 执行语句
                continue // 跳过本轮继续循环
            } // 结束代码块
            let label = [fnName, defnName, defnRate, fn].first { !$0.isEmpty } ?? fn // 声明常量 label
            let score = [fn, fnName, defnName, defnRate].map(qualityScore).max() ?? 0 // 声明常量 score
            options.append((ordinal, QualityOption(fn: fn, label: label, score: score))) // 执行语句
        } // 结束代码块
        options.sort { // 执行语句
            if $0.option.score != $1.option.score { // 条件判断
                return $0.option.score > $1.option.score // 返回结果
            } // 结束代码块
            return $0.ordinal > $1.ordinal // 返回结果
        } // 结束代码块
        var seen = Set<String>() // 声明变量 seen
        qualityLadder = options.compactMap { item in // 赋值 qualityLadder
            seen.insert(item.option.fn).inserted ? item.option : nil // 执行语句
        } // 结束代码块
        qualityIndex = qualityLadder.firstIndex { // 赋值 qualityIndex
            $0.fn == (currentDefinition ?? "") // 执行语句
        } ?? (qualityLadder.isEmpty ? -1 : 0) // 执行语句
    } // 结束代码块

    private func stringValue(_ value: Any?) -> String { // 定义函数 stringValue
        if let value = value as? String { return value.trimmingCharacters(in: .whitespaces) } // 条件判断
        if let value = value as? NSNumber { return value.stringValue } // 条件判断
        return "" // 返回结果
    } // 结束代码块

    private func boolValue(_ value: Any?) -> Bool? { // 定义函数 boolValue
        if let value = value as? NSNumber { return value.boolValue } // 条件判断
        if let value = value as? Bool { return value } // 条件判断
        return nil // 返回结果
    } // 结束代码块

    private func qualityScore(_ raw: String) -> Int { // 定义函数 qualityScore
        if raw.isEmpty { return 0 } // 条件判断
        let lower = raw.lowercased() // 声明常量 lower
        var best = 0 // 声明变量 best
        if lower.contains("8k") { // 条件判断
            best = 4320 // 赋值 best
        } else if lower.contains("4k") || lower.contains("2160") { // 否则若满足条件
            best = 2160 // 赋值 best
        } else if lower.contains("2k") || lower.contains("1440") { // 否则若满足条件
            best = 1440 // 赋值 best
        } // 结束代码块
        for token in lower.components(separatedBy: CharacterSet.decimalDigits.inverted) { // 遍历循环
            guard let value = Int(token), (240...4320).contains(value) else { continue } // 前置条件守卫
            best = max(best, value) // 赋值 best
        } // 结束代码块
        if best == 0 { // 条件判断
            if lower.contains("蓝光") { // 条件判断
                best = 1080 // 赋值 best
            } else if lower.contains("超清") { // 否则若满足条件
                best = 720 // 赋值 best
            } else if lower.contains("高清") { // 否则若满足条件
                best = 480 // 赋值 best
            } else if lower.contains("标清") { // 否则若满足条件
                best = 360 // 赋值 best
            } // 结束代码块
        } // 结束代码块
        if best == 0 { // 条件判断
            switch lower.trimmingCharacters(in: .whitespaces) { // 分支匹配
            case "uhd8", "8k": best = 4320 // 分支选项
            case "uhd", "4k": best = 2160 // 分支选项
            case "qhd", "2k": best = 1440 // 分支选项
            case "fhd": best = 1080 // 分支选项
            case "shd": best = 720 // 分支选项
            case "hd": best = 540 // 分支选项
            case "sd": best = 360 // 分支选项
            default: break // 分支选项
            } // 结束代码块
        } // 结束代码块
        return best // 返回结果
    } // 结束代码块

    private func requestLowerOfficialQuality(generation token: Int) -> Bool { // 定义函数 requestLowerOfficialQuality
        guard // 执行语句
            token == generation, // 执行语句
            renderMode == .official, // 执行语句
            !playingCctvFallback // 执行语句
        else { // 否则分支
            return false // 返回结果
        } // 结束代码块
        let next = qualityIndex + 1 // 声明常量 next
        guard next >= 0, next < qualityLadder.count else { return false } // 前置条件守卫
        qualityIndex = next // 赋值 qualityIndex
        let option = qualityLadder[next] // 声明常量 option
        guard // 执行语句
            let data = try? JSONSerialization.data( // 声明常量 data
                withJSONObject: [option.fn], // 执行语句
                options: [] // 执行语句
            ), // 结束代码块
            let encoded = String(data: data, encoding: .utf8), // 声明常量 encoded
            encoded.hasPrefix("["), // 执行语句
            encoded.hasSuffix("]") // 执行语句
        else { // 否则分支
            return false // 返回结果
        } // 结束代码块
        let quoted = String(encoded.dropFirst().dropLast()) // 声明常量 quoted
        pendingChannel = currentChannel // 赋值 pendingChannel
        usesOfficialPlayer = true // 赋值 usesOfficialPlayer
        webView.isHidden = false // 赋值 webView.isHidden
        webView.alpha = 1 // 赋值 webView.alpha
        playingBackup = false // 赋值 playingBackup
        officialHasVideoFrame = false // 赋值 officialHasVideoFrame
        officialPlaying = false // 赋值 officialPlaying
        officialProbeInFlight = false // 赋值 officialProbeInFlight
        officialStartedAt = Date() // 赋值 officialStartedAt
        officialLastProgressAt = Date() // 赋值 officialLastProgressAt
        officialLastPosition = 0 // 赋值 officialLastPosition
        officialVideoId = nil // 赋值 officialVideoId
        officialHealthySince = nil // 赋值 officialHealthySince
        isPreparing = true // 赋值 isPreparing
        isBuffering = true // 赋值 isBuffering
        status = L10n.t( // 赋值 status
            "status.quality_lowering", // 执行语句
            L10n.qualityLabel(option.label) // 执行语句
        ) // 结束代码块
        authTimeoutTask?.cancel() // 执行语句
        if let channel = currentChannel { // 条件判断
            authTimeoutTask = Task { [weak self] in // 赋值 authTimeoutTask
                try? await Task.sleep(nanoseconds: 12_000_000_000) // 执行语句
                guard !Task.isCancelled else { return } // 前置条件守卫
                await MainActor.run { // 执行语句
                    guard // 执行语句
                        let self, // 声明常量 self
                        token == self.generation, // 执行语句
                        self.renderMode == .official, // 执行语句
                        self.pendingChannel?.pid == channel.pid, // 执行语句
                        !self.playingCctvFallback // 执行语句
                    else { // 否则分支
                        return // 返回结果
                    } // 结束代码块
                    self.authTimeoutTask = nil // 赋值 self.authTimeoutTask
                    self.pendingChannel = nil // 赋值 self.pendingChannel
                    self.qualityIndex = self.qualityLadder.count // 赋值 self.qualityIndex
                    self.officialRecoveryAttempts = 0 // 赋值 self.officialRecovery...
                    self.lastWatchdogActionAt = .distantPast // 赋值 self.lastWatchdogActi...
                    self.officialLastProgressAt = .distantPast // 赋值 self.officialLastProg...
                    self.isBuffering = true // 赋值 self.isBuffering
                    self.status = L10n.t("status.quality_timeout") // 赋值 self.status
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        let script = """
        (function () {
          try {
            return Boolean(
              window.__yspApplyLiveQuality &&
              window.__yspApplyLiveQuality(\(quoted))
            );
          } catch (_) {
            return false;
          }
        })();
        """ // 执行语句
        webView.evaluateJavaScript(script) { [weak self] result, _ in // 执行语句
            DispatchQueue.main.async { // 执行语句
                guard let self, token == self.generation else { return } // 前置条件守卫
                let accepted = (result as? Bool) // 声明常量 accepted
                    ?? (result as? NSNumber)?.boolValue // 执行语句
                    ?? false // 执行语句
                if !accepted { // 条件判断
                    self.pendingChannel = nil // 赋值 self.pendingChannel
                    self.qualityIndex = self.qualityLadder.count // 赋值 self.qualityIndex
                    self.officialLastProgressAt = Date.distantPast // 赋值 self.officialLastProg...
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        return true // 返回结果
    } // 结束代码块

    @discardableResult // 注解/属性标记
    private func tryNextBackup(generation token: Int, reason: String) -> Bool { // 定义函数 tryNextBackup
        guard // 执行语句
            token == generation, // 执行语句
            !playingCctvFallback, // 执行语句
            backupIndex >= 0, // 执行语句
            backupIndex < backupUrls.count, // 执行语句
            renderMode == .official || renderMode == .native // 执行语句
        else { // 否则分支
            return false // 返回结果
        } // 结束代码块
        let url = backupUrls[backupIndex] // 声明常量 url
        backupIndex += 1 // 执行语句
        playingBackup = true // 赋值 playingBackup
        configureAudioSession() // 调用 configureAudioSession
        lastWatchdogActionAt = Date() // 赋值 lastWatchdogActionAt
        lastProgressAt = Date() // 赋值 lastProgressAt
        officialLastProgressAt = Date() // 赋值 officialLastProgressAt
        logPlayback( // 调用 logPlayback
            "backup \(backupIndex)/\(backupUrls.count) host=\(hostLabel(url)) " + // 执行语句
            "reason=\(safeLogReason(reason))" // 执行语句
        ) // 结束代码块

        if renderMode == .native { // 条件判断
            startNativePlayback( // 调用 startNativePlayback
                url: url, // 执行语句
                generation: token, // 执行语句
                isBackup: true // 执行语句
            ) // 结束代码块
            return true // 返回结果
        } // 结束代码块

        pendingChannel = nil // 赋值 pendingChannel
        usesOfficialPlayer = true // 赋值 usesOfficialPlayer
        webView.isHidden = false // 赋值 webView.isHidden
        webView.alpha = 1 // 赋值 webView.alpha
        isPreparing = true // 赋值 isPreparing
        isBuffering = false // 赋值 isBuffering
        hasRenderedFrame = false // 赋值 hasRenderedFrame
        officialHasVideoFrame = false // 赋值 officialHasVideoFrame
        officialPlaying = false // 赋值 officialPlaying
        officialProbeInFlight = false // 赋值 officialProbeInFlight
        officialStartedAt = Date() // 赋值 officialStartedAt
        officialLastProgressAt = Date() // 赋值 officialLastProgressAt
        officialLastPosition = 0 // 赋值 officialLastPosition
        officialVideoId = nil // 赋值 officialVideoId
        officialHealthySince = nil // 赋值 officialHealthySince
        status = L10n.t("status.switching_backup") // 赋值 status
        startWatchdog(generation: token) // 调用 startWatchdog

        guard // 执行语句
            let data = try? JSONSerialization.data( // 声明常量 data
                withJSONObject: [url.absoluteString], // 执行语句
                options: [] // 执行语句
            ), // 结束代码块
            let encoded = String(data: data, encoding: .utf8), // 声明常量 encoded
            encoded.hasPrefix("["), // 执行语句
            encoded.hasSuffix("]") // 执行语句
        else { // 否则分支
            playingBackup = false // 赋值 playingBackup
            return false // 返回结果
        } // 结束代码块
        let quoted = String(encoded.dropFirst().dropLast()) // 声明常量 quoted
        let script = """
        (function () {
          try {
            window.__yspSetNativeMode && window.__yspSetNativeMode(false);
            return Boolean(
              window.__yspPlayBackupUrl &&
              window.__yspPlayBackupUrl(\(quoted))
            );
          } catch (_) {
            return false;
          }
        })();
        """ // 执行语句
        webView.evaluateJavaScript(script) { [weak self] result, _ in // 执行语句
            DispatchQueue.main.async { // 执行语句
                guard let self, token == self.generation else { return } // 前置条件守卫
                let accepted = (result as? Bool) // 声明常量 accepted
                    ?? (result as? NSNumber)?.boolValue // 执行语句
                    ?? false // 执行语句
                if accepted { // 条件判断
                    self.status = L10n.t("status.starting_backup") // 赋值 self.status
                    return // 返回结果
                } // 结束代码块
                self.logPlayback( // 调用 logPlayback
                    "backup \(self.backupIndex)/\(self.backupUrls.count) " + // 执行语句
                    "was rejected by the page" // 执行语句
                ) // 结束代码块
                self.playingBackup = false // 赋值 self.playingBackup
                if !self.tryNextBackup( // 条件判断
                    generation: token, // 执行语句
                    reason: "备用线路启动失败" // 执行语句
                ) { // 执行语句
                    self.failPlayback( // 调用 failPlayback
                        title: L10n.t("title.backup_unavailable"), // 执行语句
                        message: L10n.t("msg.backup_unavailable") // 执行语句
                    ) // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        return true // 返回结果
    } // 结束代码块

    private func cctvFallbackURL(for channel: Channel) -> URL? { // 定义函数 cctvFallbackURL
        guard Self.cctvWebFallbackEnabled else { return nil } // 前置条件守卫
        guard channel.group == .cctv else { return nil } // 前置条件守卫
        let name = channel.channelName // 声明常量 name
            .uppercased() // 执行语句
            .replacingOccurrences(of: "＋", with: "+") // 执行语句
            .replacingOccurrences(of: "（", with: "(") // 执行语句
            .replacingOccurrences(of: "）", with: ")") // 执行语句
            .replacingOccurrences(of: " ", with: "") // 执行语句
            .replacingOccurrences(of: "－", with: "-") // 执行语句
        guard let path = Self.cctvPagePaths[name] else { return nil } // 前置条件守卫
        return URL(string: "https://tv.cctv.com/live/\(path)/m/") // 返回结果
    } // 结束代码块

    private func startNativePlayback( // 定义函数 startNativePlayback
        url: URL, // 执行语句
        generation token: Int, // 执行语句
        isBackup: Bool = false // 赋值 isBackup: Bool
    ) { // 执行语句
        guard token == generation else { return } // 前置条件守卫
        authTimeoutTask?.cancel() // 执行语句
        authTimeoutTask = nil // 赋值 authTimeoutTask
        tearDownNativePlayer() // 调用 tearDownNativePlayer
        renderMode = .native // 赋值 renderMode
        usesOfficialPlayer = false // 赋值 usesOfficialPlayer
        playingBackup = isBackup // 赋值 playingBackup
        webView.isHidden = true // 赋值 webView.isHidden
        webView.alpha = 0.01 // 赋值 webView.alpha
        isPreparing = true // 赋值 isPreparing
        isBuffering = false // 赋值 isBuffering
        hasRenderedFrame = false // 赋值 hasRenderedFrame
        officialHasVideoFrame = false // 赋值 officialHasVideoFrame
        lastObservedTime = .invalid // 赋值 lastObservedTime
        lastProgressAt = Date() // 赋值 lastProgressAt
        status = isBackup // 赋值 status
            ? L10n.t("status.starting_backup") // 执行语句
            : L10n.t( // 执行语句
                "status.starting_channel", // 执行语句
                currentChannel?.channelName ?? L10n.t("live") // 执行语句
            ) // 结束代码块
        logPlayback( // 调用 logPlayback
            "native start backup=\(isBackup) host=\(url.host ?? "unknown")" // 执行语句
        ) // 结束代码块

        let headers: [String: String] = [ // 声明常量 headers
            "Referer": currentChannel?.refererURL ?? "https://yangshipin.cn/", // 执行语句
            "User-Agent": Self.userAgent // 执行语句
        ] // 结束代码块
        let asset = AVURLAsset( // 声明常量 asset
            url: url, // 执行语句
            options: ["AVURLAssetHTTPHeaderFieldsKey": headers] // 执行语句
        ) // 结束代码块
        let item = AVPlayerItem(asset: asset) // 声明常量 item
        item.preferredForwardBufferDuration = 6 // 赋值 item.preferredForward...
        item.canUseNetworkResourcesForLiveStreamingWhilePaused = true // 赋值 item.canUseNetworkRes...
        let newPlayer = AVPlayer(playerItem: item) // 声明常量 newPlayer
        newPlayer.automaticallyWaitsToMinimizeStalling = true // 赋值 newPlayer.automatical...
        player = newPlayer // 赋值 player
        itemStatusObservation?.invalidate() // 执行语句
        itemStatusObservation = item.observe(\.status, options: [.new]) { [weak self] item, _ in // 赋值 itemStatusObservation
            DispatchQueue.main.async { // 执行语句
                guard // 执行语句
                    let self, // 声明常量 self
                    token == self.generation, // 执行语句
                    self.renderMode == .native, // 执行语句
                    item === self.player?.currentItem // 执行语句
                else { // 否则分支
                    return // 返回结果
                } // 结束代码块
                switch item.status { // 分支匹配
                case .readyToPlay: // 分支选项
                    if !self.hasRenderedFrame { // 条件判断
                        self.status = L10n.t( // 赋值 self.status
                            "status.starting_channel", // 执行语句
                            self.currentChannel?.channelName ?? L10n.t("live") // 执行语句
                        ) // 结束代码块
                    } // 结束代码块
                case .failed: // 分支选项
                    self.failPlayback( // 调用 failPlayback
                        title: L10n.t("title.playback_failed"), // 执行语句
                        message: item.error?.localizedDescription // 执行语句
                            ?? L10n.t("msg.video_load_failed") // 执行语句
                    ) // 结束代码块
                default: // 分支选项
                    break // 跳出循环或分支
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        timeControlObservation?.invalidate() // 执行语句
        timeControlObservation = newPlayer.observe(\.timeControlStatus, options: [.new]) { [weak self] player, _ in // 赋值 timeControlObservation
            DispatchQueue.main.async { // 执行语句
                guard // 执行语句
                    let self, // 声明常量 self
                    token == self.generation, // 执行语句
                    self.renderMode == .native, // 执行语句
                    player === self.player // 执行语句
                else { // 否则分支
                    return // 返回结果
                } // 结束代码块
                self.isBuffering = player.timeControlStatus == .waitingToPlayAtSpecifiedRate // 赋值 self.isBuffering
                if self.isBuffering { // 条件判断
                    self.status = L10n.t("status.buffering") // 赋值 self.status
                } else if self.hasRenderedFrame { // 否则若满足条件
                    self.status = self.playingBackup // 赋值 self.status
                        ? L10n.t("status.playing_backup") // 执行语句
                        : L10n.t("status.playing") // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        addNativeTimeObserver(to: newPlayer, generation: token) // 调用 addNativeTimeObserver
        configureAudioSession() // 调用 configureAudioSession
        webView.evaluateJavaScript( // 执行语句
            """
            (function () {
              try {
                window.__yspSetNativeMode && window.__yspSetNativeMode(true);
                window.__yspPauseOfficialVideo && window.__yspPauseOfficialVideo();
              } catch (_) {}
            })();
            """ // 执行语句
        ) { _, _ in } // 执行语句
        newPlayer.playImmediately(atRate: 1) // 执行语句
        startWatchdog(generation: token) // 调用 startWatchdog
    } // 结束代码块

    private func addNativeTimeObserver(to player: AVPlayer, generation token: Int) { // 定义函数 addNativeTimeObserver
        removeNativeTimeObserver() // 调用 removeNativeTimeObserver
        let interval = CMTime(seconds: 0.5, preferredTimescale: 600) // 声明常量 interval
        periodicTimeObserver = player.addPeriodicTimeObserver( // 赋值 periodicTimeObserver
            forInterval: interval, // 执行语句
            queue: .main // 执行语句
        ) { [weak self, weak player] time in // 执行语句
            guard let self, let player else { return } // 前置条件守卫
            self.observeNativeProgress(time, player: player, generation: token) // 调用 observeNativeProgress
        } // 结束代码块
        observedPlayer = player // 赋值 observedPlayer
    } // 结束代码块

    private func removeNativeTimeObserver() { // 定义函数 removeNativeTimeObserver
        if let periodicTimeObserver, let observedPlayer { // 条件判断
            observedPlayer.removeTimeObserver(periodicTimeObserver) // 执行语句
        } // 结束代码块
        periodicTimeObserver = nil // 赋值 periodicTimeObserver
        observedPlayer = nil // 赋值 observedPlayer
    } // 结束代码块

    private func observeNativeProgress( // 定义函数 observeNativeProgress
        _ time: CMTime, // 执行语句
        player: AVPlayer, // 执行语句
        generation token: Int // 执行语句
    ) { // 执行语句
        guard // 执行语句
            token == generation, // 执行语句
            renderMode == .native, // 执行语句
            player === self.player // 执行语句
        else { // 否则分支
            return // 返回结果
        } // 结束代码块
        let seconds = time.seconds // 声明常量 seconds
        guard seconds.isFinite else { return } // 前置条件守卫
        defer { lastObservedTime = time } // 延迟清理逻辑
        guard lastObservedTime.isValid else { return } // 前置条件守卫
        let previous = lastObservedTime.seconds // 声明常量 previous
        guard previous.isFinite else { return } // 前置条件守卫
        let delta = seconds - previous // 声明常量 delta
        guard delta > 0.04, delta < 30 else { return } // 前置条件守卫

        lastProgressAt = Date() // 赋值 lastProgressAt
        if !hasRenderedFrame { // 条件判断
            hasRenderedFrame = true // 赋值 hasRenderedFrame
            hasVisibleVideo = true // 赋值 hasVisibleVideo
            isPreparing = false // 赋值 isPreparing
            isBuffering = false // 赋值 isBuffering
            status = playingBackup // 赋值 status
                ? L10n.t("status.playing_backup") // 执行语句
                : L10n.t("status.playing") // 执行语句
        } else if !isBuffering { // 否则若满足条件
            status = playingBackup // 赋值 status
                ? L10n.t("status.playing_backup") // 执行语句
                : L10n.t("status.playing") // 执行语句
        } // 结束代码块
        if nativeRecoveryAttempts > 0, // 条件判断
           Date().timeIntervalSince(lastWatchdogActionAt) >= 10 { // 调用 Date
            nativeRecoveryAttempts = 0 // 赋值 nativeRecoveryAttempts
        } // 结束代码块
    } // 结束代码块

    private func startWatchdog(generation token: Int) { // 定义函数 startWatchdog
        stopWatchdog() // 调用 stopWatchdog
        watchdogStartedAt = Date() // 赋值 watchdogStartedAt
        lastWatchdogActionAt = .distantPast // 赋值 lastWatchdogActionAt
        let timer = Timer(timeInterval: 1, repeats: true) { [weak self] _ in // 声明常量 timer
            self?.watchdogTick(generation: token) // 执行语句
        } // 结束代码块
        RunLoop.main.add(timer, forMode: .common) // 执行语句
        watchdogTimer = timer // 赋值 watchdogTimer
    } // 结束代码块

    private func stopWatchdog() { // 定义函数 stopWatchdog
        watchdogTimer?.invalidate() // 执行语句
        watchdogTimer = nil // 赋值 watchdogTimer
    } // 结束代码块

    private func watchdogTick(generation token: Int) { // 定义函数 watchdogTick
        guard token == generation else { // 前置条件守卫
            stopWatchdog() // 调用 stopWatchdog
            return // 返回结果
        } // 结束代码块
        guard isForeground, errorMessage == nil else { return } // 前置条件守卫

        switch renderMode { // 分支匹配
        case .idle: // 分支选项
            break // 跳出循环或分支

        case .native: // 分支选项
            let elapsed = Date().timeIntervalSince(watchdogStartedAt) // 声明常量 elapsed
            if !hasRenderedFrame, elapsed >= 10 { // 条件判断
                if !playingBackup, // 条件判断
                   tryNextBackup( // 调用 tryNextBackup
                       generation: token, // 执行语句
                       reason: "原生主线路起播超时" // 执行语句
                   ) { // 执行语句
                    return // 返回结果
                } // 结束代码块
                if !usedOfficialFallback { // 条件判断
                    usedOfficialFallback = true // 赋值 usedOfficialFallback
                    beginOfficialPlayback(generation: token, automaticFallback: true) // 调用 beginOfficialPlayback
                } else { // 否则分支
                    failPlayback( // 调用 failPlayback
                        title: L10n.t("title.video_start_timeout"), // 执行语句
                        message: L10n.t("msg.video_start_timeout") // 执行语句
                    ) // 结束代码块
                } // 结束代码块
                return // 返回结果
            } // 结束代码块

            guard hasRenderedFrame else { return } // 前置条件守卫
            let stalledFor = Date().timeIntervalSince(lastProgressAt) // 声明常量 stalledFor
            let cooldown = Date().timeIntervalSince(lastWatchdogActionAt) // 声明常量 cooldown
            if stalledFor >= 4, cooldown >= 4, // 条件判断
               player?.timeControlStatus != .paused { // 执行语句
                recoverNativeStall(generation: token) // 调用 recoverNativeStall
            } // 结束代码块

        case .official: // 分支选项
            if pendingChannel != nil { return } // 条件判断
            if officialProbeInFlight, // 条件判断
               Date().timeIntervalSince(officialProbeStartedAt) >= 3 { // 调用 Date
                officialProbeInFlight = false // 赋值 officialProbeInFlight
            } // 结束代码块
            if !officialProbeInFlight { // 条件判断
                probeOfficialState(generation: token) // 调用 probeOfficialState
            } // 结束代码块
            let elapsed = Date().timeIntervalSince(officialStartedAt) // 声明常量 elapsed
            let stalledFor = Date().timeIntervalSince(officialLastProgressAt) // 声明常量 stalledFor
            let cooldown = Date().timeIntervalSince(lastWatchdogActionAt) // 声明常量 cooldown
            let startupThreshold: TimeInterval = playingCctvFallback // 声明常量 startupThreshold
                ? 30 // 执行语句
                : (playingBackup ? 18 : 10) // 执行语句
            let stallThreshold: TimeInterval = playingCctvFallback // 声明常量 stallThreshold
                ? 18 // 执行语句
                : (playingBackup ? 18 : 6) // 执行语句
            if (!officialPlaying || !officialHasVideoFrame), // 条件判断
               elapsed >= startupThreshold, // 执行语句
               cooldown >= 4 { // 执行语句
                recoverOfficialStall(generation: token, startup: true) // 调用 recoverOfficialStall
            } else if officialPlaying, stalledFor >= stallThreshold, cooldown >= 6 { // 否则若满足条件
                recoverOfficialStall(generation: token, startup: false) // 调用 recoverOfficialStall
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func recoverOfficialStall(generation token: Int, startup: Bool) { // 定义函数 recoverOfficialStall
        guard token == generation, renderMode == .official else { return } // 前置条件守卫
        lastWatchdogActionAt = Date() // 赋值 lastWatchdogActionAt
        officialLastProgressAt = Date() // 赋值 officialLastProgressAt
        isBuffering = true // 赋值 isBuffering
        logPlayback( // 调用 logPlayback
            "official stall startup=\(startup) backup=\(playingBackup) " + // 执行语句
            "attempt=\(officialRecoveryAttempts) visible=\(hasVisibleVideo)" // 执行语句
        ) // 结束代码块

        if officialRecoveryAttempts == 0 { // 条件判断
            requestOfficialRecovery(generation: token) // 调用 requestOfficialRecovery
            return // 返回结果
        } // 结束代码块
        if !playingCctvFallback, // 条件判断
           tryNextBackup( // 调用 tryNextBackup
               generation: token, // 执行语句
               reason: startup ? "主线路起播超时" : "主线路持续卡顿" // 执行语句
           ) { // 执行语句
            officialRecoveryAttempts = 0 // 赋值 officialRecoveryAttempts
            return // 返回结果
        } // 结束代码块
        if !playingCctvFallback, // 条件判断
           officialRecoveryAttempts == 1, // 执行语句
           requestLowerOfficialQuality(generation: token) { // 调用 requestLowerOfficialQuality
            officialRecoveryAttempts += 1 // 执行语句
            return // 返回结果
        } // 结束代码块
        if !playingCctvFallback, // 条件判断
           let channel = currentChannel, // 声明常量 channel
           beginCctvFallback(for: channel, reason: startup ? "主线路起播超时" : "主线路持续卡顿") { // 调用 beginCctvFallback
            officialRecoveryAttempts = 0 // 赋值 officialRecoveryAttempts
            return // 返回结果
        } // 结束代码块
        if officialRecoveryAttempts < 2 { // 条件判断
            requestOfficialRecovery(generation: token) // 调用 requestOfficialRecovery
            return // 返回结果
        } // 结束代码块
        failPlayback( // 调用 failPlayback
            title: playingCctvFallback // 执行语句
                ? L10n.t("title.cctv_stalled") // 执行语句
                : L10n.t("title.live_stalled"), // 执行语句
            message: L10n.t("msg.live_stalled") // 执行语句
        ) // 结束代码块
    } // 结束代码块

    private func recoverNativeStall(generation token: Int) { // 定义函数 recoverNativeStall
        guard token == generation, renderMode == .native else { return } // 前置条件守卫
        lastWatchdogActionAt = Date() // 赋值 lastWatchdogActionAt
        lastProgressAt = Date() // 赋值 lastProgressAt
        nativeRecoveryAttempts += 1 // 执行语句
        isBuffering = true // 赋值 isBuffering

        if nativeRecoveryAttempts == 1 { // 条件判断
            status = L10n.t("status.recovering_live") // 赋值 status
            seekToLiveEdge() // 调用 seekToLiveEdge
        } else if nativeRecoveryAttempts == 2, let channel = currentChannel { // 否则若满足条件
            if tryNextBackup( // 条件判断
                generation: token, // 执行语句
                reason: "原生播放持续卡顿" // 执行语句
            ) { // 执行语句
                return // 返回结果
            } // 结束代码块
            status = L10n.t("status.reconnecting") // 赋值 status
            beginPlay(channel, resetRecovery: false) // 调用 beginPlay
        } else if nativeRecoveryAttempts == 3, // 否则若满足条件
                  !usedOfficialFallback { // 执行语句
            usedOfficialFallback = true // 赋值 usedOfficialFallback
            beginOfficialPlayback(generation: token, automaticFallback: true) // 调用 beginOfficialPlayback
            return // 返回结果
        } else { // 否则分支
            failPlayback( // 调用 failPlayback
                title: L10n.t("title.playback_stalled"), // 执行语句
                message: L10n.t("msg.playback_stalled") // 执行语句
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func seekToLiveEdge() { // 定义函数 seekToLiveEdge
        guard let player else { return } // 前置条件守卫
        lastObservedTime = .invalid // 赋值 lastObservedTime
        var target = CMTime.positiveInfinity // 声明变量 target
        if let rangeValue = player.currentItem?.seekableTimeRanges.last { // 条件判断
            let range = rangeValue.timeRangeValue // 声明常量 range
            let end = CMTimeAdd(range.start, range.duration) // 声明常量 end
            if end.isValid, end.seconds.isFinite, end.seconds > 0 { // 条件判断
                target = CMTimeSubtract( // 赋值 target
                    end, // 执行语句
                    CMTime(seconds: 0.25, preferredTimescale: 600) // 调用 CMTime
                ) // 结束代码块
            } // 结束代码块
        } // 结束代码块
        player.seek( // 执行语句
            to: target, // 执行语句
            toleranceBefore: .zero, // 执行语句
            toleranceAfter: .zero // 执行语句
        ) // 结束代码块
        player.playImmediately(atRate: 1) // 执行语句
    } // 结束代码块

    private func beginOfficialPlayback( // 定义函数 beginOfficialPlayback
        generation token: Int, // 执行语句
        automaticFallback: Bool // 执行语句
    ) { // 执行语句
        guard token == generation, currentChannel != nil else { return } // 前置条件守卫
        authTimeoutTask?.cancel() // 执行语句
        authTimeoutTask = nil // 赋值 authTimeoutTask
        pendingChannel = nil // 赋值 pendingChannel
        tearDownNativePlayer() // 调用 tearDownNativePlayer
        renderMode = .official // 赋值 renderMode
        usesOfficialPlayer = true // 赋值 usesOfficialPlayer
        playingCctvFallback = false // 赋值 playingCctvFallback
        playingBackup = false // 赋值 playingBackup
        webView.customUserAgent = Self.userAgent // 赋值 webView.customUserAgent
        webView.isHidden = false // 赋值 webView.isHidden
        webView.alpha = 1 // 赋值 webView.alpha
        isPreparing = true // 赋值 isPreparing
        isBuffering = false // 赋值 isBuffering
        hasRenderedFrame = false // 赋值 hasRenderedFrame
        officialHasVideoFrame = false // 赋值 officialHasVideoFrame
        officialPlaying = false // 赋值 officialPlaying
        officialProbeInFlight = false // 赋值 officialProbeInFlight
        officialStartedAt = Date() // 赋值 officialStartedAt
        officialLastProgressAt = Date() // 赋值 officialLastProgressAt
        officialLastPosition = 0 // 赋值 officialLastPosition
        officialVideoId = nil // 赋值 officialVideoId
        officialHealthySince = nil // 赋值 officialHealthySince
        if automaticFallback { // 条件判断
            officialRecoveryAttempts = 0 // 赋值 officialRecoveryAttempts
        } // 结束代码块
        configureAudioSession() // 调用 configureAudioSession
        status = automaticFallback // 赋值 status
            ? L10n.t("status.switching_compatible") // 执行语句
            : L10n.t("status.starting_official") // 执行语句
        logPlayback( // 调用 logPlayback
            "official start automatic=\(automaticFallback) " + // 执行语句
            "backup=\(playingBackup)" // 执行语句
        ) // 结束代码块
        webView.evaluateJavaScript( // 执行语句
            "window.__yspStopBackupPlayer && window.__yspStopBackupPlayer();" // 执行语句
        ) { _, _ in } // 执行语句
        startWatchdog(generation: token) // 调用 startWatchdog
        resumeOfficialVideo(generation: token, retries: 6) // 调用 resumeOfficialVideo
    } // 结束代码块

    @discardableResult // 注解/属性标记
    private func beginCctvFallback(for channel: Channel, reason: String) -> Bool { // 定义函数 beginCctvFallback
        guard Self.cctvWebFallbackEnabled else { return false } // 前置条件守卫
        guard !cctvFallbackUsed else { return false } // 前置条件守卫
        guard let url = cctvFallbackURL(for: channel) else { return false } // 前置条件守卫
        let token = generation // 声明常量 token
        cctvFallbackUsed = true // 赋值 cctvFallbackUsed
        playingCctvFallback = true // 赋值 playingCctvFallback
        fallbackRetryTask?.cancel() // 执行语句
        fallbackRetryTask = nil // 赋值 fallbackRetryTask
        fallbackRetryAttempts = 0 // 赋值 fallbackRetryAttempts
        authTimeoutTask?.cancel() // 执行语句
        authTimeoutTask = nil // 赋值 authTimeoutTask
        pendingChannel = nil // 赋值 pendingChannel
        stopWatchdog() // 调用 stopWatchdog
        tearDownNativePlayer() // 调用 tearDownNativePlayer
        renderMode = .official // 赋值 renderMode
        usesOfficialPlayer = true // 赋值 usesOfficialPlayer
        webView.customUserAgent = Self.cctvUserAgent // 赋值 webView.customUserAgent
        webView.isHidden = false // 赋值 webView.isHidden
        webView.alpha = 1 // 赋值 webView.alpha
        isPreparing = true // 赋值 isPreparing
        isBuffering = false // 赋值 isBuffering
        errorMessage = nil // 赋值 errorMessage
        hasRenderedFrame = false // 赋值 hasRenderedFrame
        officialHasVideoFrame = false // 赋值 officialHasVideoFrame
        officialPlaying = false // 赋值 officialPlaying
        officialProbeInFlight = false // 赋值 officialProbeInFlight
        officialStartedAt = Date() // 赋值 officialStartedAt
        officialLastProgressAt = Date() // 赋值 officialLastProgressAt
        officialLastPosition = 0 // 赋值 officialLastPosition
        officialVideoId = nil // 赋值 officialVideoId
        officialRecoveryAttempts = 0 // 赋值 officialRecoveryAttempts
        officialHealthySince = nil // 赋值 officialHealthySince
        status = L10n.t("status.cctv_switch") // 赋值 status
        logPlayback( // 调用 logPlayback
            "cctv fallback start reason=\(safeLogReason(reason))" // 执行语句
        ) // 结束代码块
        startWatchdog(generation: token) // 调用 startWatchdog

        var request = URLRequest(url: url) // 声明变量 request
        request.cachePolicy = .reloadIgnoringLocalCacheData // 赋值 request.cachePolicy
        request.setValue(Self.cctvUserAgent, forHTTPHeaderField: "User-Agent") // 执行语句
        webView.load(request) // 执行语句

        DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) { [weak self] in // 执行语句
            guard // 执行语句
                let self, // 声明常量 self
                token == self.generation, // 执行语句
                self.playingCctvFallback, // 执行语句
                self.renderMode == .official, // 执行语句
                self.isPreparing // 执行语句
            else { // 否则分支
                return // 返回结果
            } // 结束代码块
            self.resumeOfficialVideo(generation: token, retries: 10) // 调用 resumeOfficialVideo
        } // 结束代码块
        status = L10n.t("status.cctv_switch") // 赋值 status
        return true // 返回结果
    } // 结束代码块

    private func scheduleCctvPageRetry(reason: String) { // 定义函数 scheduleCctvPageRetry
        guard playingCctvFallback, let channel = currentChannel else { return } // 前置条件守卫
        fallbackRetryTask?.cancel() // 执行语句
        if fallbackRetryAttempts >= 8 { // 条件判断
            failPlayback( // 调用 failPlayback
                title: L10n.t("title.cctv_unrecovered"), // 执行语句
                message: L10n.t("msg.cctv_unrecovered") // 执行语句
            ) // 结束代码块
            return // 返回结果
        } // 结束代码块
        fallbackRetryAttempts += 1 // 执行语句
        let attempt = fallbackRetryAttempts // 声明常量 attempt
        let token = generation // 声明常量 token
        let pid = channel.pid // 声明常量 pid
        isPreparing = true // 赋值 isPreparing
        isBuffering = true // 赋值 isBuffering
        status = L10n.t("status.cctv_retry", attempt) // 赋值 status
        fallbackRetryTask = Task { [weak self] in // 赋值 fallbackRetryTask
            try? await Task.sleep(nanoseconds: 6_000_000_000) // 执行语句
            guard !Task.isCancelled else { return } // 前置条件守卫
            await MainActor.run { // 执行语句
                guard // 执行语句
                    let self, // 声明常量 self
                    token == self.generation, // 执行语句
                    self.playingCctvFallback, // 执行语句
                    self.currentChannel?.pid == pid, // 执行语句
                    let url = self.currentChannel.flatMap({ // 声明常量 url
                        self.cctvFallbackURL(for: $0) // 调用 cctvFallbackURL
                    }) // 结束代码块
                else { // 否则分支
                    return // 返回结果
                } // 结束代码块
                self.fallbackRetryTask = nil // 赋值 self.fallbackRetryTask
                self.status = L10n.t("status.cctv_retry", attempt) // 赋值 self.status
                var request = URLRequest(url: url) // 声明变量 request
                request.cachePolicy = .reloadIgnoringLocalCacheData // 赋值 request.cachePolicy
                request.setValue( // 执行语句
                    Self.cctvUserAgent, // 执行语句
                    forHTTPHeaderField: "User-Agent" // 执行语句
                ) // 结束代码块
                self.webView.load(request) // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func resumeOfficialVideo(generation token: Int, retries: Int) { // 定义函数 resumeOfficialVideo
        guard token == generation, renderMode == .official else { return } // 前置条件守卫
        let script = """
        (function () {
          try {
            window.__yspSetNativeMode && window.__yspSetNativeMode(false);
            return Boolean(
              window.__yspUseOfficialPlayer &&
              window.__yspUseOfficialPlayer()
            );
          } catch (_) {
            return false;
          }
        })();
        """ // 执行语句
        webView.evaluateJavaScript(script) { [weak self] result, _ in // 执行语句
            DispatchQueue.main.async { // 执行语句
                guard // 执行语句
                    let self, // 声明常量 self
                    token == self.generation, // 执行语句
                    self.renderMode == .official // 执行语句
                else { // 否则分支
                    return // 返回结果
                } // 结束代码块
                let succeeded = (result as? Bool) // 声明常量 succeeded
                    ?? (result as? NSNumber)?.boolValue // 执行语句
                    ?? false // 执行语句
                if !succeeded, retries > 0 { // 条件判断
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.8) { // 执行语句
                        self.resumeOfficialVideo( // 调用 resumeOfficialVideo
                            generation: token, // 执行语句
                            retries: retries - 1 // 执行语句
                        ) // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func requestOfficialRecovery(generation token: Int) { // 定义函数 requestOfficialRecovery
        guard token == generation, renderMode == .official else { return } // 前置条件守卫
        officialRecoveryAttempts += 1 // 执行语句
        officialHealthySince = nil // 赋值 officialHealthySince
        lastWatchdogActionAt = Date() // 赋值 lastWatchdogActionAt
        officialLastProgressAt = Date() // 赋值 officialLastProgressAt
        isBuffering = true // 赋值 isBuffering
        status = L10n.t("status.recovering_live") // 赋值 status
        logPlayback( // 调用 logPlayback
            "official recovery attempt=\(officialRecoveryAttempts)" // 执行语句
        ) // 结束代码块
        let script = """
        (function () {
          try {
            window.__yspSetNativeMode && window.__yspSetNativeMode(false);
            return Boolean(
              window.__yspRecoverOfficialVideo &&
              window.__yspRecoverOfficialVideo()
            );
          } catch (_) {
            return false;
          }
        })();
        """ // 执行语句
        webView.evaluateJavaScript(script) { _, _ in } // 执行语句
    } // 结束代码块

    private func probeOfficialState(generation token: Int) { // 定义函数 probeOfficialState
        guard token == generation, renderMode == .official else { return } // 前置条件守卫
        officialProbeInFlight = true // 赋值 officialProbeInFlight
        officialProbeStartedAt = Date() // 赋值 officialProbeStartedAt
        let script = """
        (function () {
          try {
            return window.__yspGetOfficialState
              ? window.__yspGetOfficialState()
              : "";
          } catch (_) {
            return "";
          }
        })();
        """ // 执行语句
        webView.evaluateJavaScript(script) { [weak self] result, _ in // 执行语句
            DispatchQueue.main.async { // 执行语句
                guard // 执行语句
                    let self, // 声明常量 self
                    token == self.generation, // 执行语句
                    self.renderMode == .official // 执行语句
                else { // 否则分支
                    return // 返回结果
                } // 结束代码块
                self.officialProbeInFlight = false // 赋值 self.officialProbeInF...
                guard // 执行语句
                    let raw = result as? String, // 声明常量 raw
                    let data = raw.data(using: .utf8), // 声明常量 data
                    let object = try? JSONSerialization.jsonObject(with: data), // 声明常量 object
                    let state = object as? [String: Any] // 定义单例对象 as
                else { // 否则分支
                    return // 返回结果
                } // 结束代码块
                if let mediaError = state["error"] as? [String: Any], // 条件判断
                   let code = (mediaError["code"] as? NSNumber)?.intValue, // 声明常量 code
                   code != 0 { // 执行语句
                    self.failPlayback( // 调用 failPlayback
                            title: L10n.t("title.playback_failed"), // 执行语句
                            message: mediaError["message"] as? String // 执行语句
                                ?? L10n.t("msg.video_decode_failed") // 执行语句
                    ) // 结束代码块
                    return // 返回结果
                } // 结束代码块
                let paused = (state["paused"] as? NSNumber)?.boolValue ?? true // 声明常量 paused
                let current = (state["currentTime"] as? NSNumber)?.doubleValue ?? 0 // 声明常量 current
                let width = (state["videoWidth"] as? NSNumber)?.intValue ?? 0 // 声明常量 width
                let height = (state["videoHeight"] as? NSNumber)?.intValue ?? 0 // 声明常量 height
                if width > 0, height > 0 { // 条件判断
                    self.officialHasVideoFrame = true // 赋值 self.officialHasVideo...
                } // 结束代码块
                let videoId = state["videoId"] as? String // 声明常量 videoId
                let videoChanged = // 声明常量 videoChanged
                    videoId?.isEmpty == false && // 执行语句
                    self.officialVideoId?.isEmpty == false && // 执行语句
                    videoId != self.officialVideoId // 执行语句
                if let videoId, !videoId.isEmpty { // 条件判断
                    self.officialVideoId = videoId // 赋值 self.officialVideoId
                } // 结束代码块
                if videoChanged { // 条件判断
                    self.officialHasVideoFrame = false // 赋值 self.officialHasVideo...
                    self.officialLastPosition = current // 赋值 self.officialLastPosi...
                    self.officialLastProgressAt = Date() // 赋值 self.officialLastProg...
                    self.isPreparing = true // 赋值 self.isPreparing
                    self.isBuffering = true // 赋值 self.isBuffering
                    self.status = self.playingBackup // 赋值 self.status
                        ? L10n.t("status.backup_switched_waiting") // 执行语句
                        : L10n.t("status.video_switched_waiting") // 执行语句
                    return // 返回结果
                } // 结束代码块
                guard !paused, current.isFinite else { return } // 前置条件守卫
                if current > self.officialLastPosition + 0.04 { // 条件判断
                    self.officialPlaying = true // 赋值 self.officialPlaying
                    self.officialLastProgressAt = Date() // 赋值 self.officialLastProg...
                    if self.officialHasVideoFrame { // 条件判断
                        self.hasVisibleVideo = true // 赋值 self.hasVisibleVideo
                        self.isPreparing = false // 赋值 self.isPreparing
                        self.isBuffering = false // 赋值 self.isBuffering
                        self.status = self.playingBackup // 赋值 self.status
                            ? L10n.t("status.playing_backup") // 执行语句
                            : L10n.t("status.playing") // 执行语句
                    } else { // 否则分支
                        self.isBuffering = true // 赋值 self.isBuffering
                        self.status = self.playingBackup // 赋值 self.status
                            ? L10n.t("status.backup_started_waiting") // 执行语句
                            : L10n.t("status.video_started_waiting") // 执行语句
                    } // 结束代码块
                    if self.officialHasVideoFrame { // 条件判断
                        if let healthySince = self.officialHealthySince { // 条件判断
                            if Date().timeIntervalSince(healthySince) >= 20 { // 条件判断
                                self.officialRecoveryAttempts = 0 // 赋值 self.officialRecovery...
                            } // 结束代码块
                        } else { // 否则分支
                            self.officialHealthySince = Date() // 赋值 self.officialHealthyS...
                        } // 结束代码块
                    } // 结束代码块
                } else if current < self.officialLastPosition - 1 { // 否则若满足条件
                    self.officialLastProgressAt = Date() // 赋值 self.officialLastProg...
                } // 结束代码块
                self.officialLastPosition = current // 赋值 self.officialLastPosi...
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func resumeAfterForeground() { // 定义函数 resumeAfterForeground
        let token = generation // 声明常量 token
        let inactiveFor = backgroundedAt.map { Date().timeIntervalSince($0) } ?? 0 // 声明常量 inactiveFor
        backgroundedAt = nil // 赋值 backgroundedAt
        guard errorMessage == nil else { return } // 前置条件守卫

        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) { [weak self] in // 执行语句
            guard let self, token == self.generation else { return } // 前置条件守卫
            switch self.renderMode { // 分支匹配
            case .idle: // 分支选项
                break // 跳出循环或分支
            case .native: // 分支选项
                guard self.player != nil else { return } // 前置条件守卫
                if self.hasRenderedFrame, // 条件判断
                   inactiveFor >= 8 // 执行语句
                    || Date().timeIntervalSince(self.lastProgressAt) >= 3 { // 执行语句
                    self.status = L10n.t("status.recovering_live") // 赋值 self.status
                    self.isBuffering = true // 赋值 self.isBuffering
                    self.lastProgressAt = Date() // 赋值 self.lastProgressAt
                    self.seekToLiveEdge() // 调用 seekToLiveEdge
                } else { // 否则分支
                    self.player?.playImmediately(atRate: 1) // 执行语句
                } // 结束代码块
            case .official: // 分支选项
                let stalled = Date().timeIntervalSince(self.officialLastProgressAt) >= 3 // 声明常量 stalled
                if self.officialPlaying, inactiveFor >= 8 || stalled { // 条件判断
                    self.requestOfficialRecovery(generation: token) // 调用 requestOfficialRecovery
                } else { // 否则分支
                    self.resumeOfficialVideo(generation: token, retries: 3) // 调用 resumeOfficialVideo
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private func failPlayback(title: String, message: String) { // 定义函数 failPlayback
        if !playingCctvFallback, // 条件判断
           tryNextBackup( // 调用 tryNextBackup
               generation: generation, // 执行语句
               reason: "\(title)：\(message)" // 执行语句
           ) { // 执行语句
            return // 返回结果
        } // 结束代码块
        if renderMode == .native, // 条件判断
           !usedOfficialFallback { // 执行语句
            usedOfficialFallback = true // 赋值 usedOfficialFallback
            beginOfficialPlayback(generation: generation, automaticFallback: true) // 调用 beginOfficialPlayback
            return // 返回结果
        } // 结束代码块
        if !cctvFallbackUsed, // 条件判断
           let channel = currentChannel, // 声明常量 channel
           beginCctvFallback(for: channel, reason: "\(title)：\(message)") { // 调用 beginCctvFallback
            return // 返回结果
        } // 结束代码块
        authTimeoutTask?.cancel() // 执行语句
        authTimeoutTask = nil // 赋值 authTimeoutTask
        fallbackRetryTask?.cancel() // 执行语句
        fallbackRetryTask = nil // 赋值 fallbackRetryTask
        stopWatchdog() // 调用 stopWatchdog
        pendingChannel = nil // 赋值 pendingChannel
        isPreparing = false // 赋值 isPreparing
        isBuffering = false // 赋值 isBuffering
        hasVisibleVideo = false // 赋值 hasVisibleVideo
        status = title // 赋值 status
        errorMessage = message // 赋值 errorMessage
        tearDownNativePlayer() // 调用 tearDownNativePlayer
        webView.isHidden = true // 赋值 webView.isHidden
        if renderMode == .official { // 条件判断
            webView.evaluateJavaScript( // 执行语句
                "window.__yspPauseOfficialVideo && window.__yspPauseOfficialVideo();" // 执行语句
            ) { _, _ in } // 执行语句
        } // 结束代码块
    } // 结束代码块

    private func tearDownNativePlayer() { // 定义函数 tearDownNativePlayer
        itemStatusObservation?.invalidate() // 执行语句
        itemStatusObservation = nil // 赋值 itemStatusObservation
        timeControlObservation?.invalidate() // 执行语句
        timeControlObservation = nil // 赋值 timeControlObservation
        removeNativeTimeObserver() // 调用 removeNativeTimeObserver
        player?.pause() // 执行语句
        player?.replaceCurrentItem(with: nil) // 执行语句
        player = nil // 赋值 player
        hasRenderedFrame = false // 赋值 hasRenderedFrame
        lastObservedTime = .invalid // 赋值 lastObservedTime
    } // 结束代码块

    private func configureAudioSession() { // 定义函数 configureAudioSession
        let session = AVAudioSession.sharedInstance() // 声明常量 session
        try? session.setCategory( // 执行语句
            .playback, // 执行语句
            mode: .moviePlayback, // 执行语句
            options: [.allowAirPlay, .allowBluetoothA2DP] // 执行语句
        ) // 结束代码块
        try? session.setActive(true) // 执行语句
    } // 结束代码块

    private func logPlayback(_ message: String) { // 定义函数 logPlayback
        let safe = message.replacingOccurrences( // 声明常量 safe
            of: #"https?://[^\s]+"#, // 执行语句
            with: "<url>", // 执行语句
            options: .regularExpression // 执行语句
        ) // 结束代码块
        NSLog("[YspPlayback] %@", safe) // 调用 NSLog
    } // 结束代码块

    private func safeLogReason(_ message: String) -> String { // 定义函数 safeLogReason
        let safe = message.replacingOccurrences( // 声明常量 safe
            of: #"https?://[^\s]+"#, // 执行语句
            with: "<url>", // 执行语句
            options: .regularExpression // 执行语句
        ) // 结束代码块
        return String(safe.prefix(160)) // 返回结果
    } // 结束代码块

    private func hostLabel(_ url: URL) -> String { // 定义函数 hostLabel
        url.host ?? "unknown" // 执行语句
    } // 结束代码块

    @objc private func handleItemFailure(_ notification: Notification) { // 注解/属性标记
        guard // 执行语句
            let item = notification.object as? AVPlayerItem, // 定义单例对象 as
            item === player?.currentItem // 执行语句
        else { // 否则分支
            return // 返回结果
        } // 结束代码块
        DispatchQueue.main.async { // 执行语句
            guard self.renderMode == .native, item === self.player?.currentItem else { // 前置条件守卫
                return // 返回结果
            } // 结束代码块
            self.failPlayback( // 调用 failPlayback
                title: L10n.t("title.playback_failed"), // 执行语句
                message: item.error?.localizedDescription // 执行语句
                    ?? L10n.t("msg.video_playback_failed") // 执行语句
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

private struct QualityOption { // 定义结构体 QualityOption
    let fn: String // 声明常量 fn
    let label: String // 声明常量 label
    let score: Int // 声明常量 score
} // 结束代码块

extension PlaybackController: WKScriptMessageHandler { // 定义扩展 PlaybackController
    func userContentController( // 定义函数 userContentController
        _ userContentController: WKUserContentController, // 执行语句
        didReceive message: WKScriptMessage // 执行语句
    ) { // 执行语句
        guard // 执行语句
            message.name == Self.bridgeName, // 执行语句
            message.frameInfo.isMainFrame, // 执行语句
            let sourceURL = message.frameInfo.request.url, // 声明常量 sourceURL
            Self.isAllowed(sourceURL), // 执行语句
            let body = message.body as? String // 声明常量 body
        else { // 否则分支
            return // 返回结果
        } // 结束代码块
        handleBridgeMessage(body) // 调用 handleBridgeMessage
    } // 结束代码块
} // 结束代码块

extension PlaybackController: WKNavigationDelegate { // 定义扩展 PlaybackController
    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) { // 定义函数 webView
        guard // 执行语句
            renderMode == .official, // 执行语句
            playingCctvFallback, // 执行语句
            isPreparing // 执行语句
        else { // 否则分支
            return // 返回结果
        } // 结束代码块
        status = L10n.t("status.cctv_page_loaded") // 赋值 status
        resumeOfficialVideo(generation: generation, retries: 10) // 调用 resumeOfficialVideo
    } // 结束代码块

    func webView( // 定义函数 webView
        _ webView: WKWebView, // 执行语句
        decidePolicyFor navigationAction: WKNavigationAction, // 执行语句
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void // 执行语句
    ) { // 执行语句
        guard let url = navigationAction.request.url else { // 前置条件守卫
            decisionHandler(.cancel) // 调用 decisionHandler
            return // 返回结果
        } // 结束代码块
        if navigationAction.targetFrame?.isMainFrame == false { // 条件判断
            let scheme = url.scheme?.lowercased() // 声明常量 scheme
            let safeScheme = scheme == "https" || scheme == "about" || scheme == "blob" // 声明常量 safeScheme
            decisionHandler(safeScheme ? .allow : .cancel) // 调用 decisionHandler
            return // 返回结果
        } // 结束代码块
        decisionHandler(Self.isAllowed(url) ? .allow : .cancel) // 调用 decisionHandler
    } // 结束代码块

    func webView( // 定义函数 webView
        _ webView: WKWebView, // 执行语句
        didFailProvisionalNavigation navigation: WKNavigation!, // 执行语句
        withError error: Error // 执行语句
    ) { // 执行语句
        guard isPreparing || usesOfficialPlayer else { return } // 前置条件守卫
        if playingCctvFallback { // 条件判断
            scheduleCctvPageRetry( // 调用 scheduleCctvPageRetry
                reason: "央视备选网络中断：\(error.localizedDescription)" // 执行语句
            ) // 结束代码块
            return // 返回结果
        } // 结束代码块
        failPlayback( // 调用 failPlayback
            title: L10n.t("title.auth_page_failed"), // 执行语句
            message: L10n.t("msg.auth_page_failed", error.localizedDescription) // 执行语句
        ) // 结束代码块
    } // 结束代码块

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) { // 定义函数 webViewWebContentProcessDidTerminate
        guard isPreparing || usesOfficialPlayer else { return } // 前置条件守卫
        if playingCctvFallback { // 条件判断
            scheduleCctvPageRetry(reason: "央视备选页面已终止") // 调用 scheduleCctvPageRetry
            return // 返回结果
        } // 结束代码块
        failPlayback( // 调用 failPlayback
            title: L10n.t("title.auth_page_terminated"), // 执行语句
            message: L10n.t("msg.auth_page_terminated") // 执行语句
        ) // 结束代码块
    } // 结束代码块

    private static func isAllowed(_ url: URL) -> Bool { // 定义函数 isAllowed
        guard // 执行语句
            url.scheme?.lowercased() == "https", // 执行语句
            url.user == nil, // 执行语句
            url.password == nil // 执行语句
        else { // 否则分支
            return false // 返回结果
        } // 结束代码块
        let host = (url.host ?? "").lowercased() // 声明常量 host
        return [ // 返回结果
            "yangshipin.cn", // 执行语句
            "cctv.com", // 执行语句
            "cctv.cn", // 执行语句
            "cntv.cn", // 执行语句
            "fengshows.com", // 执行语句
            "fengshows.cn", // 执行语句
            "gdtv.cn", // 执行语句
            "itouchtv.cn" // 执行语句
        ].contains { host == $0 || host.hasSuffix(".\($0)") } // 执行语句
    } // 结束代码块
} // 结束代码块
