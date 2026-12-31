import Foundation // 引入依赖 Foundation

enum L10n { // 定义枚举 L10n
    static var locale: Locale { // 声明变量 locale
        let identifier = Bundle.main.preferredLocalizations.first ?? "en" // 声明常量 identifier
        return Locale(identifier: identifier) // 返回结果
    } // 结束代码块

    static func t(_ key: String, _ arguments: CVarArg...) -> String { // 定义函数 t
        let format = NSLocalizedString(key, comment: "") // 声明常量 format
        guard !arguments.isEmpty else { return format } // 前置条件守卫
        return String(format: format, locale: locale, arguments: arguments) // 返回结果
    } // 结束代码块

    static func qualityLabel(_ raw: String) -> String { // 定义函数 qualityLabel
        let replacements = [ // 声明常量 replacements
            ("超高清", "quality.ultra_hd"), // 执行语句
            ("蓝光", "quality.blu_ray"), // 执行语句
            ("超清", "quality.super_hd"), // 执行语句
            ("高清", "quality.hd"), // 执行语句
            ("标清", "quality.sd"), // 执行语句
            ("当前清晰度", "quality.current") // 执行语句
        ] // 结束代码块
        return replacements.reduce(raw) { value, replacement in // 返回结果
            value.replacingOccurrences( // 执行语句
                of: replacement.0, // 执行语句
                with: t(replacement.1) // 执行语句
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
