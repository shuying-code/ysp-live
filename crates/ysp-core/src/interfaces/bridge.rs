use serde::Deserialize; // 引入模块 serde::Deserialize
use std::collections::HashSet; // 引入模块 std::collections::HashSet
use std::fmt; // 引入模块 std::fmt
use std::time::{Duration, Instant}; // 引入模块 std::time::
use url::Url; // 引入模块 url::Url

use crate::domain::error::CoreError; // 引入模块 crate::domain::error::CoreError

pub const DEFAULT_STREAM_REFRESH_AFTER: Duration = Duration::from_secs(2 * 60 * 60); // 定义常量 DEFAULT_STREAM_REFRESH_AFTER
const MAX_PLAY_URL_LEN: usize = 8192; // 定义常量 MAX_PLAY_URL_LEN
const MAX_BRIDGE_MESSAGE_LEN: usize = 256 * 1024; // 定义常量 MAX_BRIDGE_MESSAGE_LEN

#[derive(Clone, PartialEq, Eq)] // 派生常用特征实现
pub struct PlayUrl { // 定义结构体 PlayUrl
    raw: String, // 字段/参数 raw
    host: String, // 字段/参数 host
    https: bool, // 字段/参数 https
    flv: bool, // 是否为 HTTP-FLV 流
} // 结束代码块

impl PlayUrl { // 实现方法或特征
    pub fn parse(input: &str) -> Result<Self, CoreError> { // 定义公开函数 parse
        let raw = input.trim(); // 绑定变量 raw
        if raw.is_empty() { // 条件判断
            return Err(CoreError::EmptyPlayUrl); // 返回结果
        } // 结束代码块
        if raw.len() > MAX_PLAY_URL_LEN { // 条件判断
            return Err(CoreError::PlayUrlTooLong); // 返回结果
        } // 结束代码块

        let url = Url::parse(raw)?; // 绑定变量 url
        let scheme = url.scheme().to_ascii_lowercase(); // 绑定变量 scheme
        if scheme != "https" { // 条件判断
            return Err(CoreError::UnsupportedScheme(scheme)); // 返回结果
        } // 结束代码块
        if !url.username().is_empty() || url.password().is_some() { // 条件判断
            return Err(CoreError::PlayUrlHasCredentials); // 返回结果
        } // 结束代码块

        let host = url // 绑定变量 host
            .host_str() // 调用方法 host_str
            .filter(|host| !host.is_empty()) // 按条件过滤
            .ok_or(CoreError::MissingHost)? // 错误处理与转换
            .to_ascii_lowercase(); // 调用方法 to_ascii_lowercase
        let lower_path = url.path().to_ascii_lowercase();
        let is_m3u8 = lower_path.ends_with(".m3u8");
        let flv = lower_path.ends_with(".flv");
        if !is_m3u8 && !flv { // 条件判断
            return Err(CoreError::NotHls); // 返回结果
        } // 结束代码块

        Ok(Self { // 返回成功结果
            raw: raw.to_string(), // 字段/参数 raw
            host, // 传入或列举 host
            https: scheme == "https", // 字段/参数 https
            flv, // 传入或列举 flv
        }) // 结束代码块
    } // 结束代码块

    pub fn as_str(&self) -> &str { // 定义公开函数 as_str
        &self.raw // 执行语句
    } // 结束代码块

    pub fn host(&self) -> &str { // 定义公开函数 host
        &self.host // 执行语句
    } // 结束代码块

    pub fn is_https(&self) -> bool { // 定义公开函数 is_https
        self.https // 执行语句
    } // 结束代码块

    pub fn is_flv(&self) -> bool { // 定义公开函数 is_flv
        self.flv // 执行语句
    } // 结束代码块
} // 结束代码块

impl fmt::Debug for PlayUrl { // 实现方法或特征
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { // 定义函数 fmt
        f.debug_struct("PlayUrl") // 执行语句
            .field("host", &self.host) // 调用方法 field
            .field("https", &self.https) // 调用方法 field
            .field("query", &"<redacted>") // 调用方法 field
            .finish() // 调用方法 finish
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)] // 派生常用特征实现
pub struct StreamFormat { // 定义结构体 StreamFormat
    #[serde(default)] // 序列化/反序列化属性
    pub id: Option<i64>, // 字段/参数 id
    #[serde(default, deserialize_with = "deserialize_encrypt")] // 序列化/反序列化属性
    pub encrypt: Option<i64>, // 字段/参数 encrypt
    #[serde(rename = "fn", default)] // 序列化/反序列化属性
    pub fn_name: Option<String>, // 字段/参数 fn_name
    #[serde(default)] // 序列化/反序列化属性
    pub fnname: Option<String>, // 字段/参数 fnname
    #[serde(default)] // 序列化/反序列化属性
    pub defnname: Option<String>, // 字段/参数 defnname
    #[serde(default)] // 序列化/反序列化属性
    pub defnrate: Option<String>, // 字段/参数 defnrate
} // 结束代码块

impl StreamFormat { // 实现方法或特征
    pub fn label(&self) -> String { // 定义公开函数 label
        self.fnname // 执行语句
            .clone() // 克隆数据
            .or_else(|| self.defnname.clone()) // 调用方法 or_else
            .unwrap_or_else(|| { // 调用方法 unwrap_or_else
                self.fn_name // 执行语句
                    .clone() // 克隆数据
                    .unwrap_or_else(|| "未知清晰度".to_string()) // 调用方法 unwrap_or_else
            }) // 结束代码块
    } // 结束代码块

    pub fn is_audio(&self) -> bool { // 定义公开函数 is_audio
        self.fn_name // 执行语句
            .as_deref() // 调用方法 as_deref
            .is_some_and(|name| name.eq_ignore_ascii_case("audio")) // 调用方法 is_some_and
            || [self.fnname.as_deref(), self.defnname.as_deref()] // 执行语句
                .into_iter() // 调用方法 into_iter
                .flatten() // 调用方法 flatten
                .any(|label| label.to_ascii_lowercase().contains("audio")) // 调用方法 any
    } // 结束代码块

    /// Best-effort numeric quality rank. `defnrate`/labels are preferred where（中文说明）
    /// available; the short `fn` codes provide a fallback for older responses.（中文说明：回退、响应）
    pub fn quality_score(&self) -> u32 { // 定义公开函数 quality_score
        let mut best = 0; // 声明可变变量 best
        for value in [ // 遍历循环
            self.fn_name.as_deref(), // 执行语句
            self.fnname.as_deref(), // 执行语句
            self.defnname.as_deref(), // 执行语句
            self.defnrate.as_deref(), // 执行语句
        ] // 结束代码块
        .into_iter() // 调用方法 into_iter
        .flatten() // 调用方法 flatten
        { // 开始代码块
            best = best.max(quality_score_text(value)); // 赋值 best
        } // 结束代码块
        if best > 0 { // 条件判断
            return best; // 返回结果
        } // 结束代码块
        match self // 模式匹配分支
            .fn_name // 调用方法 fn_name
            .as_deref() // 调用方法 as_deref
            .unwrap_or_default() // 调用方法 unwrap_or_default
            .to_ascii_lowercase() // 调用方法 to_ascii_lowercase
            .as_str() // 调用方法 as_str
        { // 开始代码块
            "8k" | "uhd8" => 4320, // 匹配分支处理
            "4k" | "uhd" => 2160, // 匹配分支处理
            "2k" | "qhd" => 1440, // 匹配分支处理
            "fhd" => 1080, // 匹配分支处理
            "shd" => 720, // 匹配分支处理
            "hd" => 540, // 匹配分支处理
            "sd" => 360, // 匹配分支处理
            _ => 0, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn deserialize_encrypt<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error> // 定义函数 deserialize_encrypt
where // 泛型约束条件
    D: serde::Deserializer<'de>, // 执行语句
{ // 开始代码块
    let raw = Option::<serde_json::Value>::deserialize(deserializer)?; // 绑定变量 raw
    Ok(raw.and_then(|value| match value { // 返回成功结果
        serde_json::Value::Number(number) => number.as_i64(), // 匹配分支处理
        serde_json::Value::String(text) => text.parse().ok(), // 匹配分支处理
        _ => None, // 匹配分支处理
    })) // 执行语句
} // 结束代码块

fn quality_score_text(input: &str) -> u32 { // 定义函数 quality_score_text
    let lower = input.to_ascii_lowercase(); // 绑定变量 lower
    let mut best = 0; // 声明可变变量 best
    if lower.contains("8k") { // 条件判断
        best = 4320; // 赋值 best
    } else if lower.contains("4k") || lower.contains("2160") { // 否则若满足条件
        best = 2160; // 赋值 best
    } else if lower.contains("2k") || lower.contains("1440") { // 否则若满足条件
        best = 1440; // 赋值 best
    } // 结束代码块

    let bytes = lower.as_bytes(); // 绑定变量 bytes
    let mut index = 0; // 声明可变变量 index
    while index < bytes.len() { // 条件循环
        if !bytes[index].is_ascii_digit() { // 条件判断
            index += 1; // 执行语句
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let start = index; // 绑定变量 start
        let mut value = 0u32; // 声明可变变量 value
        while index < bytes.len() && bytes[index].is_ascii_digit() { // 条件循环
            value = value // 赋值 value
                .saturating_mul(10) // 调用方法 saturating_mul
                .saturating_add((bytes[index] - b'0') as u32); // 调用方法 saturating_add
            index += 1; // 执行语句
        } // 结束代码块
        if index - start <= 4 && (240..=4320).contains(&value) { // 条件判断
            best = best.max(value); // 赋值 best
        } // 结束代码块
    } // 结束代码块

    if best == 0 { // 条件判断
        if lower.contains("蓝光") { // 条件判断
            best = 1080; // 赋值 best
        } else if lower.contains("超清") { // 否则若满足条件
            best = 720; // 赋值 best
        } else if lower.contains("高清") { // 否则若满足条件
            best = 480; // 赋值 best
        } else if lower.contains("标清") { // 否则若满足条件
            best = 360; // 赋值 best
        } // 结束代码块
    } // 结束代码块
    best // 执行语句
} // 结束代码块

/// Return unique video formats ordered from highest to lowest quality.（中文说明：返回、格式化）
///
/// The upstream API generally lists formats from low to high, so equal/unknown（中文说明：格式化、列出）
/// ranks keep the later entry first. This is still deterministic and lets the（中文说明）
/// host fall back instead of repeatedly selecting the same definition.（中文说明）
pub fn formats_high_to_low(formats: &[StreamFormat]) -> Vec<StreamFormat> { // 定义公开函数 formats_high_to_low
    let mut ranked: Vec<(usize, StreamFormat, u32)> = formats // 声明可变变量 ranked
        .iter() // 调用方法 iter
        .enumerate() // 调用方法 enumerate
        .filter(|(_, format)| !format.is_audio() && format.fn_name.is_some()) // 按条件过滤
        .map(|(index, format)| (index, format.clone(), format.quality_score())) // 映射转换值
        .collect(); // 收集为集合
    ranked.sort_by(|left, right| right.2.cmp(&left.2).then_with(|| right.0.cmp(&left.0))); // 执行语句

    let mut seen = HashSet::new(); // 声明可变变量 seen
    ranked // 执行语句
        .into_iter() // 调用方法 into_iter
        .filter_map(|(_, format, _)| { // 调用方法 filter_map
            let key = format.fn_name.clone()?; // 绑定变量 key
            seen.insert(key).then_some(format) // 执行语句
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

#[derive(Debug, Clone, PartialEq, Eq)] // 派生常用特征实现
pub struct LiveInfo { // 定义结构体 LiveInfo
    pub play_url: PlayUrl, // 字段/参数 play_url
    pub definition: Option<String>, // 字段/参数 definition
    pub formats: Vec<StreamFormat>, // 字段/参数 formats
    pub live_pid: Option<String>, // 字段/参数 live_pid
    pub encrypt: Option<i64>, // 字段/参数 encrypt
} // 结束代码块

impl LiveInfo { // 实现方法或特征
    pub fn encryption(&self) -> Option<i64> { // 定义公开函数 encryption
        self.encrypt // 执行语句
            .or_else(|| self.formats.iter().find_map(|format| format.encrypt)) // 调用方法 or_else
    } // 结束代码块

    /// A non-zero upstream encryption flag means the raw HLS video cannot be（中文说明：视频）
    /// decoded by mpv. Those channels must stay on the official player.（中文说明：通道）
    pub fn encrypted(&self) -> bool { // 定义公开函数 encrypted
        self.encryption().is_some_and(|value| value != 0) // 调用 encryption
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, PartialEq)] // 派生常用特征实现
pub struct PlaybackStatus { // 定义结构体 PlaybackStatus
    pub kind: String, // 字段/参数 kind
    pub width: u32, // 字段/参数 width
    pub height: u32, // 字段/参数 height
    pub current_time: Option<f64>, // 字段/参数 current_time
    pub backup: bool, // 字段/参数 backup
    pub message: Option<String>, // 字段/参数 message
} // 结束代码块

#[derive(Debug, Clone, PartialEq)] // 派生常用特征实现
pub enum BridgeEvent { // 定义枚举 BridgeEvent
    LiveInfo(LiveInfo), // 调用 LiveInfo
    Playback(PlaybackStatus), // 调用 Playback
    Ready { // 构造或分支 Ready
        url: Option<String>, // 字段/参数 url
    }, // 结束代码块
    Error { // 构造或分支 Error
        code: Option<String>, // 字段/参数 code
        message: String, // 字段/参数 message
    }, // 结束代码块
    Ignored { // 构造或分支 Ignored
        kind: String, // 字段/参数 kind
    }, // 结束代码块
} // 结束代码块

impl BridgeEvent { // 实现方法或特征
    pub fn from_ipc(raw: &str) -> Result<Self, CoreError> { // 定义公开函数 from_ipc
        if raw.len() > MAX_BRIDGE_MESSAGE_LEN { // 条件判断
            return Err(CoreError::BridgeMessageTooLarge); // 返回结果
        } // 结束代码块
        let value: serde_json::Value = serde_json::from_str(raw)?; // 绑定变量 value
        let kind = value // 绑定变量 kind
            .get("type") // 调用方法 get
            .and_then(serde_json::Value::as_str) // 映射转换值
            .ok_or(CoreError::MissingField("type"))?; // 错误处理与转换

        match kind { // 模式匹配分支
            "live_info" => { // 匹配分支处理
                let playurl = value // 绑定变量 playurl
                    .get("playurl") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .ok_or(CoreError::MissingField("playurl"))?; // 错误处理与转换
                let play_url = PlayUrl::parse(playurl)?; // 绑定变量 play_url
                let formats = value // 绑定变量 formats
                    .get("formats") // 调用方法 get
                    .cloned() // 调用方法 cloned
                    .map(serde_json::from_value) // 映射转换值
                    .transpose()? // 调用方法 transpose
                    .unwrap_or_default(); // 调用方法 unwrap_or_default

                let encrypt = value.get("encrypt").and_then(|raw| { // 绑定变量 encrypt
                    raw.as_i64() // 执行语句
                        .or_else(|| raw.as_str().and_then(|text| text.parse().ok())) // 调用方法 or_else
                }); // 结束代码块

                Ok(Self::LiveInfo(LiveInfo { // 返回成功结果
                    play_url, // 传入或列举 play_url
                    definition: value // 字段/参数 definition
                        .get("defn") // 调用方法 get
                        .and_then(serde_json::Value::as_str) // 映射转换值
                        .map(str::to_owned), // 映射转换值
                    formats, // 传入或列举 formats
                    live_pid: value // 字段/参数 live_pid
                        .get("livepid") // 调用方法 get
                        .and_then(serde_json::Value::as_str) // 映射转换值
                        .map(str::to_owned), // 映射转换值
                    encrypt, // 传入或列举 encrypt
                })) // 执行语句
            } // 结束代码块
            "bridge_ready" => Ok(Self::Ready { // 匹配分支处理
                url: value // 字段/参数 url
                    .get("url") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .map(str::to_owned), // 映射转换值
            }), // 执行语句
            "error" => Ok(Self::Error { // 匹配分支处理
                code: value // 字段/参数 code
                    .get("code") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .map(str::to_owned), // 映射转换值
                message: value // 字段/参数 message
                    .get("message") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .unwrap_or("鉴权桥未知错误") // 调用方法 unwrap_or
                    .to_string(), // 类型/字符串转换
            }), // 执行语句
            "playing" | "buffering" | "video_size" | "video_progress" | "playback_error" => { // 匹配分支处理
                Ok(Self::Playback(PlaybackStatus { // 返回成功结果
                    kind: kind.to_string(), // 字段/参数 kind
                    width: value // 字段/参数 width
                        .get("width") // 调用方法 get
                        .and_then(serde_json::Value::as_u64) // 映射转换值
                        .unwrap_or(0) as u32, // 调用方法 unwrap_or
                    height: value // 字段/参数 height
                        .get("height") // 调用方法 get
                        .and_then(serde_json::Value::as_u64) // 映射转换值
                        .unwrap_or(0) as u32, // 调用方法 unwrap_or
                    current_time: value.get("currentTime").and_then(serde_json::Value::as_f64), // 字段/参数 current_time
                    backup: value // 字段/参数 backup
                        .get("backup") // 调用方法 get
                        .and_then(serde_json::Value::as_bool) // 映射转换值
                        .unwrap_or(false), // 调用方法 unwrap_or
                    message: value // 字段/参数 message
                        .get("message") // 调用方法 get
                        .and_then(serde_json::Value::as_str) // 映射转换值
                        .map(str::to_owned), // 映射转换值
                })) // 执行语句
            } // 结束代码块
            other => Err(CoreError::UnknownBridgeEvent(other.to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct LiveStreamLease { // 定义结构体 LiveStreamLease
    pub info: LiveInfo, // 字段/参数 info
    acquired_at: Instant, // 字段/参数 acquired_at
} // 结束代码块

impl LiveStreamLease { // 实现方法或特征
    pub fn new(info: LiveInfo) -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            info, // 传入或列举 info
            acquired_at: Instant::now(), // 字段/参数 acquired_at
        } // 结束代码块
    } // 结束代码块

    pub fn age(&self) -> Duration { // 定义公开函数 age
        self.acquired_at.elapsed() // 执行语句
    } // 结束代码块

    pub fn is_stale(&self, max_age: Duration) -> bool { // 定义公开函数 is_stale
        self.age() >= max_age // 调用 age
    } // 结束代码块

    pub fn is_stale_default(&self) -> bool { // 定义公开函数 is_stale_default
        self.is_stale(DEFAULT_STREAM_REFRESH_AFTER) // 调用 is_stale
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_realistic_bridge_message() { // 定义函数 parses_realistic_bridge_message
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/2024078203_web.m3u8?from=player&svrtime=1&pid=600001859",
            "defn":"fhd",
            "livepid":"600001859",
            "formats":[{"id":2024078203,"fn":"fhd","fnname":"蓝光 1080P","defnrate":"1080P"}]
        }"#; // 执行语句
        let event = BridgeEvent::from_ipc(raw).unwrap(); // 绑定变量 event
        let BridgeEvent::LiveInfo(info) = event else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.play_url.host(), "live.example.ysp.cctv.cn"); // 断言校验结果
        assert_eq!(info.definition.as_deref(), Some("fhd")); // 断言校验结果
        assert_eq!(info.formats[0].label(), "蓝光 1080P"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn rejects_non_hls_and_unsafe_urls() { // 定义函数 rejects_non_hls_and_unsafe_urls
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("javascript:alert(1)"), // 执行语句
            Err(CoreError::UnsupportedScheme(_)) // 返回错误结果
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("file:///etc/passwd.m3u8"), // 执行语句
            Err(CoreError::UnsupportedScheme(_)) // 返回错误结果
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("https://example.com/video.mp4"), // 执行语句
            Err(CoreError::NotHls) // 返回错误结果
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("http://example.com/channel.m3u8"), // 执行语句
            Err(CoreError::UnsupportedScheme(scheme)) if scheme == "http" // 返回错误结果
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("http://example.com/channel.flv"), // 执行语句
            Err(CoreError::UnsupportedScheme(scheme)) if scheme == "http" // 返回错误结果
        )); // 执行语句
        let flv_url = PlayUrl::parse("https://tlive.fengshows.com/live/0701pin48.flv?txSecret=abc&txTime=123").unwrap();
        assert!(flv_url.is_flv());
        assert!(flv_url.is_https());
        let hls_url = PlayUrl::parse("https://tcdn.itouchtv.cn/live/nfws.m3u8?t_token=abc").unwrap();
        assert!(!hls_url.is_flv());
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("https://user:secret@example.com/channel.m3u8"), // 执行语句
            Err(CoreError::PlayUrlHasCredentials) // 返回错误结果
        )); // 执行语句
        let oversized = format!("https://example.com/{}.m3u8", "a".repeat(MAX_PLAY_URL_LEN)); // 绑定变量 oversized
        assert!(matches!( // 断言校验结果
            PlayUrl::parse(&oversized), // 执行语句
            Err(CoreError::PlayUrlTooLong) // 返回错误结果
        )); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn rejects_oversized_bridge_messages() { // 定义函数 rejects_oversized_bridge_messages
        let raw = format!( // 绑定变量 raw
            r#"{{"type":"error","message":"{}"}}"#, // 执行语句
            "a".repeat(MAX_BRIDGE_MESSAGE_LEN) // 执行语句
        ); // 执行语句
        assert!(matches!( // 断言校验结果
            BridgeEvent::from_ipc(&raw), // 执行语句
            Err(CoreError::BridgeMessageTooLarge) // 返回错误结果
        )); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn debug_redacts_query_and_path_secrets() { // 定义函数 debug_redacts_query_and_path_secrets
        let url = // 绑定变量 url
            PlayUrl::parse("https://cdn.example.com/secret-token/channel.m3u8?ysign=super-secret") // 执行语句
                .unwrap(); // 提取结果值
        let debug = format!("{url:?}"); // 绑定变量 debug
        assert!(debug.contains("cdn.example.com")); // 断言校验结果
        assert!(!debug.contains("super-secret")); // 断言校验结果
        assert!(!debug.contains("secret-token")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn lease_becomes_stale() { // 定义函数 lease_becomes_stale
        let info = LiveInfo { // 绑定变量 info
            play_url: PlayUrl::parse("https://cdn.example.com/a.m3u8").unwrap(), // 字段/参数 play_url
            definition: None, // 字段/参数 definition
            formats: Vec::new(), // 字段/参数 formats
            live_pid: None, // 字段/参数 live_pid
            encrypt: None, // 字段/参数 encrypt
        }; // 结束代码块
        let lease = LiveStreamLease::new(info); // 绑定变量 lease
        assert!(!lease.is_stale(Duration::from_secs(60))); // 断言校验结果
        assert!(lease.is_stale(Duration::ZERO)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn formats_are_ranked_high_to_low_without_audio() { // 定义函数 formats_are_ranked_high_to_low_without_audio
        let formats = vec![ // 绑定变量 formats
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(1), // 字段/参数 id
                encrypt: None, // 字段/参数 encrypt
                fn_name: Some("sd".into()), // 字段/参数 fn_name
                fnname: Some("标清".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("360P".into()), // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(2), // 字段/参数 id
                encrypt: None, // 字段/参数 encrypt
                fn_name: Some("hd".into()), // 字段/参数 fn_name
                fnname: Some("高清".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("720P".into()), // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(3), // 字段/参数 id
                encrypt: None, // 字段/参数 encrypt
                fn_name: Some("fhd".into()), // 字段/参数 fn_name
                fnname: Some("蓝光 1080P".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("1080P".into()), // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(4), // 字段/参数 id
                encrypt: None, // 字段/参数 encrypt
                fn_name: Some("uhd".into()), // 字段/参数 fn_name
                fnname: Some("超高清 4K".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("2160P".into()), // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(5), // 字段/参数 id
                encrypt: None, // 字段/参数 encrypt
                fn_name: Some("audio".into()), // 字段/参数 fn_name
                fnname: Some("Audio".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: None, // 字段/参数 defnrate
            }, // 结束代码块
        ]; // 执行语句
        let ranked = formats_high_to_low(&formats); // 绑定变量 ranked
        let names: Vec<_> = ranked // 绑定变量 names
            .iter() // 调用方法 iter
            .filter_map(|format| format.fn_name.as_deref()) // 调用方法 filter_map
            .collect(); // 收集为集合
        assert_eq!(names, ["uhd", "fhd", "hd", "sd"]); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn unknown_formats_keep_upstream_order_reversed() { // 定义函数 unknown_formats_keep_upstream_order_reversed
        let formats = vec![ // 绑定变量 formats
            StreamFormat { // 构造或分支 StreamFormat
                id: None, // 字段/参数 id
                encrypt: None, // 字段/参数 encrypt
                fn_name: Some("first".into()), // 字段/参数 fn_name
                fnname: None, // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: None, // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: None, // 字段/参数 id
                encrypt: None, // 字段/参数 encrypt
                fn_name: Some("last".into()), // 字段/参数 fn_name
                fnname: None, // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: None, // 字段/参数 defnrate
            }, // 结束代码块
        ]; // 执行语句
        let ranked = formats_high_to_low(&formats); // 绑定变量 ranked
        assert_eq!(ranked[0].fn_name.as_deref(), Some("last")); // 断言校验结果
        assert_eq!(ranked[1].fn_name.as_deref(), Some("first")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn optional_playback_events_are_parsed() { // 定义函数 optional_playback_events_are_parsed
        for kind in [ // 遍历循环
            "playing", // 执行语句
            "buffering", // 执行语句
            "video_size", // 执行语句
            "video_progress", // 执行语句
            "playback_error", // 执行语句
        ] { // 执行语句
            let raw = format!(r#"{{"type":"{kind}","width":1280,"height":720,"currentTime":3.5}}"#); // 绑定变量 raw
            let event = BridgeEvent::from_ipc(&raw).unwrap(); // 绑定变量 event
            let BridgeEvent::Playback(status) = event else { // 绑定变量 BridgeEvent
                panic!("expected playback status for {kind}"); // 异常终止或未实现分支
            }; // 结束代码块
            assert_eq!(status.kind, kind); // 断言校验结果
            assert_eq!(status.width, 1280); // 断言校验结果
            assert_eq!(status.height, 720); // 断言校验结果
            assert_eq!(status.current_time, Some(3.5)); // 断言校验结果
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_encryption_flag_from_live_info() { // 定义函数 parses_encryption_flag_from_live_info
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/channel.m3u8?pid=600002521",
            "defn":"fhd",
            "livepid":"600002521",
            "encrypt":2,
            "formats":[{"id":1,"fn":"fhd","fnname":"蓝光 1080P","encrypt":2}]
        }"#; // 执行语句
        let BridgeEvent::LiveInfo(info) = BridgeEvent::from_ipc(raw).unwrap() else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.encryption(), Some(2)); // 断言校验结果
        assert!(info.encrypted()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn encryption_falls_back_to_format_flags() { // 定义函数 encryption_falls_back_to_format_flags
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/channel.m3u8?pid=600002521",
            "defn":"fhd",
            "formats":[{"id":1,"fn":"fhd","fnname":"蓝光 1080P","encrypt":"2"}]
        }"#; // 执行语句
        let BridgeEvent::LiveInfo(info) = BridgeEvent::from_ipc(raw).unwrap() else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.encryption(), Some(2)); // 断言校验结果
        assert!(info.encrypted()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn clear_stream_is_not_encrypted() { // 定义函数 clear_stream_is_not_encrypted
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/channel.m3u8?pid=600152137",
            "defn":"fhd",
            "encrypt":0,
            "formats":[{"id":1,"fn":"fhd","fnname":"蓝光 1080P","encrypt":0}]
        }"#; // 执行语句
        let BridgeEvent::LiveInfo(info) = BridgeEvent::from_ipc(raw).unwrap() else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.encryption(), Some(0)); // 断言校验结果
        assert!(!info.encrypted()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
