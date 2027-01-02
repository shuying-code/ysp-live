import Foundation // 引入依赖 Foundation

struct EpgProgram: Identifiable, Equatable { // 定义结构体 EpgProgram
    let id: String // 声明常量 id
    let title: String // 声明常量 title
    let startTime: Int64 // 声明常量 startTime
    let endTime: Int64 // 声明常量 endTime
    let startLabel: String // 声明常量 startLabel
    let endLabel: String // 声明常量 endLabel

    var isCurrent: Bool { // 声明变量 isCurrent
        let now = Int64(Date().timeIntervalSince1970) // 声明常量 now
        return now >= startTime && now < endTime // 返回结果
    } // 结束代码块
} // 结束代码块

enum EpgError: LocalizedError { // 定义枚举 EpgError
    case invalidURL // 分支选项
    case invalidResponse // 分支选项
    case httpStatus(Int) // 分支选项
    case malformedData // 分支选项

    var errorDescription: String? { // 声明变量 errorDescription
        switch self { // 分支匹配
        case .invalidURL: // 分支选项
            return L10n.t("epg.invalid_url") // 返回结果
        case .invalidResponse: // 分支选项
            return L10n.t("epg.invalid_response") // 返回结果
        case .httpStatus(let status): // 分支选项
            return L10n.t("epg.http_status", status) // 返回结果
        case .malformedData: // 分支选项
            return L10n.t("epg.malformed") // 返回结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

actor EpgRepository { // 定义Actor EpgRepository
    static let shared = EpgRepository() // 声明常量 shared

    private static let maxResponseBytes = 2 * 1024 * 1024 // 声明常量 maxResponseBytes
    private static let maxCacheEntries = 48 // 声明常量 maxCacheEntries

    private let userAgent = // 声明常量 userAgent
        "Mozilla/5.0 (Linux; Android 12) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36" // 执行语句
    private var cache: [String: [EpgProgram]] = [:] // 声明变量 cache

    func load(pid: String, date: String) async throws -> [EpgProgram] { // 定义函数 load
        if pid.hasPrefix("gdtv-") {
            return []
        }
        let cacheKey = "\(pid)/\(date)" // 声明常量 cacheKey
        if let cached = cache[cacheKey] { // 条件判断
            return cached // 返回结果
        } // 结束代码块
        if pid.hasPrefix("fengshows-") {
            let liveId = String(pid.dropFirst("fengshows-".count))
            guard let url = URL(string: "https://api.fengshows.cn/live/\(liveId)/resources?dir=asc&date=\(date)&page=1&page_size=99") else {
                throw EpgError.invalidURL
            }
            var request = URLRequest(url: url)
            request.timeoutInterval = 8
            request.setValue("https://www.fengshows.com/", forHTTPHeaderField: "Referer")
            request.setValue(userAgent, forHTTPHeaderField: "User-Agent")
            request.setValue("application/json", forHTTPHeaderField: "Accept")
            let (data, response) = try await URLSession.shared.data(for: request)
            guard let http = response as? HTTPURLResponse else {
                throw EpgError.invalidResponse
            }
            guard (200...299).contains(http.statusCode) else {
                throw EpgError.httpStatus(http.statusCode)
            }
            let programs = try Self.parseFengshowsPrograms(data)
            if cache.count >= Self.maxCacheEntries {
                cache.removeAll(keepingCapacity: true)
            }
            cache[cacheKey] = programs
            return programs
        }
        guard let url = URL(string: "https://capi.yangshipin.cn/api/yspepg/program/\(pid)/\(date)") else { // 前置条件守卫
            throw EpgError.invalidURL // 抛出异常
        } // 结束代码块

        var request = URLRequest(url: url) // 声明变量 request
        request.timeoutInterval = 8 // 赋值 request.timeoutInterval
        request.setValue("https://yangshipin.cn/", forHTTPHeaderField: "Referer") // 执行语句
        request.setValue(userAgent, forHTTPHeaderField: "User-Agent") // 执行语句
        request.setValue("application/octet-stream", forHTTPHeaderField: "Accept") // 执行语句

        let (bytes, response) = try await URLSession.shared.bytes(for: request) // 赋值 let (bytes, response)
        guard let http = response as? HTTPURLResponse else { // 前置条件守卫
            throw EpgError.invalidResponse // 抛出异常
        } // 结束代码块
        guard (200...299).contains(http.statusCode) else { // 前置条件守卫
            throw EpgError.httpStatus(http.statusCode) // 抛出异常
        } // 结束代码块
        guard http.expectedContentLength <= Int64(Self.maxResponseBytes) else { // 前置条件守卫
            throw EpgError.malformedData // 抛出异常
        } // 结束代码块

        var data = Data() // 声明变量 data
        data.reserveCapacity(Int(max(0, min(http.expectedContentLength, 256 * 1024)))) // 执行语句
        for try await byte in bytes { // 遍历循环
            guard data.count < Self.maxResponseBytes else { // 前置条件守卫
                throw EpgError.malformedData // 抛出异常
            } // 结束代码块
            data.append(byte) // 执行语句
        } // 结束代码块

        let programs = try EpgParser.parse([UInt8](data)) // 声明常量 programs
        if cache.count >= Self.maxCacheEntries { // 条件判断
            cache.removeAll(keepingCapacity: true) // 执行语句
        } // 结束代码块
        cache[cacheKey] = programs // 赋值 cache[cacheKey]
        return programs // 返回结果
    } // 结束代码块

    private static func parseFengshowsPrograms(_ data: Data) throws -> [EpgProgram] {
        guard let items = try JSONSerialization.jsonObject(with: data) as? [[String: Any]] else {
            return []
        }
        let parser = ISO8601DateFormatter()
        parser.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        let fallbackParser = ISO8601DateFormatter()
        fallbackParser.formatOptions = [.withInternetDateTime]
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeZone = TimeZone(identifier: "Asia/Shanghai")
        formatter.dateFormat = "HH:mm"

        var entries: [(Int64, String)] = []
        for item in items {
            guard
                let title = (item["title"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines),
                !title.isEmpty,
                let eventTime = item["event_time"] as? String,
                let date = parser.date(from: eventTime) ?? fallbackParser.date(from: eventTime)
            else { continue }
            entries.append((Int64(date.timeIntervalSince1970), title))
        }
        entries.sort { $0.0 < $1.0 }
        return entries.enumerated().map { index, entry in
            let start = entry.0
            let nextStart = index + 1 < entries.count ? entries[index + 1].0 : (start + 3600)
            let end = max(nextStart, start + 60)
            return EpgProgram(
                id: "\(start)-\(entry.1)",
                title: entry.1,
                startTime: start,
                endTime: end,
                startLabel: formatter.string(from: Date(timeIntervalSince1970: TimeInterval(start))),
                endLabel: formatter.string(from: Date(timeIntervalSince1970: TimeInterval(end)))
            )
        }
    }
} // 结束代码块

enum EpgDate { // 定义枚举 EpgDate
    static func todayKey() -> String { // 定义函数 todayKey
        let formatter = DateFormatter() // 声明常量 formatter
        formatter.locale = Locale(identifier: "en_US_POSIX") // 赋值 formatter.locale
        formatter.timeZone = TimeZone(identifier: "Asia/Shanghai") // 赋值 formatter.timeZone
        formatter.dateFormat = "yyyyMMdd" // 赋值 formatter.dateFormat
        return formatter.string(from: Date()) // 返回结果
    } // 结束代码块

    static func todayLabel() -> String { // 定义函数 todayLabel
        let formatter = DateFormatter() // 声明常量 formatter
        formatter.locale = L10n.locale // 赋值 formatter.locale
        formatter.timeZone = TimeZone(identifier: "Asia/Shanghai") // 赋值 formatter.timeZone
        formatter.setLocalizedDateFormatFromTemplate("MMMdEEEE") // 执行语句
        return formatter.string(from: Date()) // 返回结果
    } // 结束代码块
} // 结束代码块

private enum EpgParser { // 定义枚举 EpgParser
    static func parse(_ bytes: [UInt8]) throws -> [EpgProgram] { // 定义函数 parse
        var reader = ProtoReader(bytes: bytes) // 声明变量 reader
        var programs: [EpgProgram] = [] // 声明变量 programs

        while reader.hasMore { // 条件循环
            let key = try reader.readVarint() // 声明常量 key
            let tag = key >> 3 // 声明常量 tag
            let wire = UInt8(key & 0x07) // 声明常量 wire
            if tag == 2 && wire == 2 { // 条件判断
                let payload = try reader.readBytes() // 声明常量 payload
                if let program = try? parseProgram(payload) { // 条件判断
                    programs.append(program) // 执行语句
                } // 结束代码块
            } else { // 否则分支
                try reader.skip(wire: wire) // 异常捕获块
            } // 结束代码块
        } // 结束代码块

        return programs.sorted { $0.startTime < $1.startTime } // 返回结果
    } // 结束代码块

    private static func parseProgram(_ bytes: [UInt8]) throws -> EpgProgram { // 定义函数 parseProgram
        var reader = ProtoReader(bytes: bytes) // 声明变量 reader
        var id = "" // 声明变量 id
        var title = "" // 声明变量 title
        var startTime: Int64 = 0 // 声明变量 startTime
        var endTime: Int64 = 0 // 声明变量 endTime
        var startLabel = "" // 声明变量 startLabel
        var endLabel = "" // 声明变量 endLabel

        while reader.hasMore { // 条件循环
            let key = try reader.readVarint() // 声明常量 key
            let tag = key >> 3 // 声明常量 tag
            let wire = UInt8(key & 0x07) // 声明常量 wire
            switch (tag, wire) { // 分支匹配
            case (1, 2): // 分支选项
                id = try reader.readString() // 赋值 id
            case (2, 2): // 分支选项
                title = try reader.readString() // 赋值 title
            case (3, 0): // 分支选项
                startTime = Int64(clamping: try reader.readVarint()) // 赋值 startTime
            case (4, 0): // 分支选项
                endTime = Int64(clamping: try reader.readVarint()) // 赋值 endTime
            case (5, 2): // 分支选项
                startLabel = try reader.readString() // 赋值 startLabel
            case (6, 2): // 分支选项
                endLabel = try reader.readString() // 赋值 endLabel
            default: // 分支选项
                try reader.skip(wire: wire) // 异常捕获块
            } // 结束代码块
        } // 结束代码块

        guard !title.isEmpty, startTime > 0, endTime > startTime else { // 前置条件守卫
            throw EpgError.malformedData // 抛出异常
        } // 结束代码块
        return EpgProgram( // 返回结果
            id: id.isEmpty ? "\(startTime)-\(title)" : id, // 执行语句
            title: title, // 执行语句
            startTime: startTime, // 执行语句
            endTime: endTime, // 执行语句
            startLabel: startLabel, // 执行语句
            endLabel: endLabel // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

private struct ProtoReader { // 定义结构体 ProtoReader
    let bytes: [UInt8] // 声明常量 bytes
    private(set) var position = 0 // 赋值 private(set) var posi...

    var hasMore: Bool { // 声明变量 hasMore
        position < bytes.count // 执行语句
    } // 结束代码块

    mutating func readVarint() throws -> UInt64 { // 定义函数 readVarint
        var result: UInt64 = 0 // 声明变量 result
        var shift: UInt64 = 0 // 声明变量 shift
        while shift < 64 { // 条件循环
            guard position < bytes.count else { // 前置条件守卫
                throw EpgError.malformedData // 抛出异常
            } // 结束代码块
            let byte = bytes[position] // 声明常量 byte
            position += 1 // 执行语句
            result |= UInt64(byte & 0x7F) << shift // 执行语句
            if byte & 0x80 == 0 { // 条件判断
                return result // 返回结果
            } // 结束代码块
            shift += 7 // 执行语句
        } // 结束代码块
        throw EpgError.malformedData // 抛出异常
    } // 结束代码块

    mutating func readBytes() throws -> [UInt8] { // 定义函数 readBytes
        let length = try readVarint() // 声明常量 length
        guard length <= UInt64(Int.max), length <= UInt64(bytes.count - position) else { // 前置条件守卫
            throw EpgError.malformedData // 抛出异常
        } // 结束代码块
        let end = position + Int(length) // 声明常量 end
        let result = Array(bytes[position..<end]) // 声明常量 result
        position = end // 赋值 position
        return result // 返回结果
    } // 结束代码块

    mutating func readString() throws -> String { // 定义函数 readString
        String(decoding: try readBytes(), as: UTF8.self) // 调用 String
    } // 结束代码块

    mutating func skip(wire: UInt8) throws { // 定义函数 skip
        switch wire { // 分支匹配
        case 0: // 分支选项
            _ = try readVarint() // 赋值 _
        case 1: // 分支选项
            try advance(8) // 异常捕获块
        case 2: // 分支选项
            let length = try readVarint() // 声明常量 length
            guard length <= UInt64(Int.max) else { // 前置条件守卫
                throw EpgError.malformedData // 抛出异常
            } // 结束代码块
            try advance(Int(length)) // 异常捕获块
        case 5: // 分支选项
            try advance(4) // 异常捕获块
        default: // 分支选项
            throw EpgError.malformedData // 抛出异常
        } // 结束代码块
    } // 结束代码块

    private mutating func advance(_ length: Int) throws { // 定义函数 advance
        guard length >= 0, length <= bytes.count - position else { // 前置条件守卫
            throw EpgError.malformedData // 抛出异常
        } // 结束代码块
        position += length // 执行语句
    } // 结束代码块
} // 结束代码块
