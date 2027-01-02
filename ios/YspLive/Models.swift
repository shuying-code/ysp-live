import Foundation // 引入依赖 Foundation

enum ChannelGroup: String, CaseIterable, Identifiable { // 定义枚举 ChannelGroup
    case cctv // 分支选项
    case satellite // 分支选项
    case guangdong // 分支选项
    case phoenix // 分支选项
    case other // 分支选项

    var id: String { rawValue } // 声明变量 id
} // 结束代码块

struct Channel: Identifiable, Decodable, Hashable { // 定义结构体 Channel
    let channelName: String // 声明常量 channelName
    let pid: String // 声明常量 pid
    let channelType: String // 声明常量 channelType
    let source: String? // 声明常量 source
    let pageUrl: String? // 声明常量 pageUrl
    let payType: String? // 声明常量 payType
    let isVip: Bool? // 声明常量 isVip
    let isLimitedFree: Bool? // 声明常量 isLimitedFree
    let is4K: Bool? // 声明常量 is4K

    var id: String { pid } // 声明变量 id

    var group: ChannelGroup { // 声明变量 group
        switch channelType.lowercased() {
        case "yangshi", "cctv": return .cctv
        case "weishi", "satellite": return .satellite
        case "gdtv", "guangdong": return .guangdong
        case "fengshows", "phoenix": return .phoenix
        default: return .other
        }
    } // 结束代码块

    var isFengshows: Bool {
        let s = (source ?? channelType).lowercased()
        return s == "fengshows" || s == "phoenix"
    }

    var isGdtv: Bool {
        let s = (source ?? channelType).lowercased()
        return s == "gdtv" || s == "guangdong"
    }

    var refererURL: String {
        if isFengshows { return "https://www.fengshows.com/" }
        if isGdtv { return "https://www.gdtv.cn/" }
        return "https://yangshipin.cn/"
    }

    var resolvedPageURL: URL? {
        if let pageUrl, !pageUrl.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            return URL(string: pageUrl.trimmingCharacters(in: .whitespacesAndNewlines))
        }
        return URL(string: "https://yangshipin.cn/tv/home?pid=\(pid)")
    }

    var isFree: Bool { // 声明变量 isFree
        !(isVip ?? false) && payType != "880" // 执行语句
    } // 结束代码块

    var badge: String? { // 声明变量 badge
        if isLimitedFree == true { // 条件判断
            return L10n.t("channel.limited_free") // 返回结果
        } // 结束代码块
        if is4K == true { // 条件判断
            return "4K" // 返回结果
        } // 结束代码块
        return nil // 返回结果
    } // 结束代码块
} // 结束代码块

enum ChannelCatalog { // 定义枚举 ChannelCatalog
    static func loadBundled() throws -> [Channel] { // 定义函数 loadBundled
        guard let url = Bundle.main.url(forResource: "channels", withExtension: "json") else { // 前置条件守卫
            throw NSError( // 抛出异常
                domain: "YspLive", // 执行语句
                code: 1, // 执行语句
                userInfo: [NSLocalizedDescriptionKey: L10n.t("catalog.missing_file")] // 执行语句
            ) // 结束代码块
        } // 结束代码块
        let data = try Data(contentsOf: url) // 声明常量 data
        return try JSONDecoder() // 返回结果
            .decode([Channel].self, from: data) // 执行语句
            .filter { $0.isFree } // 执行语句
    } // 结束代码块
} // 结束代码块
