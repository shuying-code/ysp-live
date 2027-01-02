use thiserror::Error; // 引入模块 thiserror::Error

#[derive(Debug, Error)] // 派生常用特征实现
pub enum CoreError { // 定义枚举 CoreError
    #[error("JSON 解析失败: {0}")] // 错误提示信息定义
    Json(#[from] serde_json::Error), // 调用 Json

    #[error("URL 解析失败: {0}")] // 错误提示信息定义
    Url(#[from] url::ParseError), // 调用 Url

    #[error("播放地址为空")] // 错误提示信息定义
    EmptyPlayUrl, // 构造或分支 EmptyPlayUrl

    #[error("播放地址协议不受支持: {0}")] // 错误提示信息定义
    UnsupportedScheme(String), // 调用 UnsupportedScheme

    #[error("播放地址缺少主机名")] // 错误提示信息定义
    MissingHost, // 构造或分支 MissingHost

    #[error("播放地址长度超过限制")] // 错误提示信息定义
    PlayUrlTooLong, // 构造或分支 PlayUrlTooLong

    #[error("播放地址包含用户凭据")] // 错误提示信息定义
    PlayUrlHasCredentials, // 构造或分支 PlayUrlHasCredentials

    #[error("播放地址不是受支持的直播流(.m3u8/.flv)")] // 错误提示信息定义
    NotHls, // 构造或分支 NotHls

    #[error("桥消息缺少字段: {0}")] // 错误提示信息定义
    MissingField(&'static str), // 调用 MissingField

    #[error("桥消息长度超过限制")] // 错误提示信息定义
    BridgeMessageTooLarge, // 构造或分支 BridgeMessageTooLarge

    #[error("未知桥消息类型: {0}")] // 错误提示信息定义
    UnknownBridgeEvent(String), // 调用 UnknownBridgeEvent

    #[error("频道数据缺少名称")] // 错误提示信息定义
    ChannelNameMissing, // 构造或分支 ChannelNameMissing

    #[error("频道 PID 非法: {0}")] // 错误提示信息定义
    InvalidPid(String), // 调用 InvalidPid

    #[error("频道 PID 重复: {0}")] // 错误提示信息定义
    DuplicatePid(String), // 调用 DuplicatePid

    #[error("日期必须为 yyyyMMdd")] // 错误提示信息定义
    InvalidDate, // 构造或分支 InvalidDate

    #[error("频道目录为空")] // 错误提示信息定义
    EmptyCatalog, // 构造或分支 EmptyCatalog
} // 结束代码块
