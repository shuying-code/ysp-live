//! ysp-core 跨端核心库入口，采用 DDD 四层架构：
//! `interfaces` -> `application` -> `domain` <- `infrastructure`（中文说明）

pub mod application; // 声明子模块 application
pub mod domain; // 声明子模块 domain
pub mod infrastructure; // 声明子模块 infrastructure
pub mod interfaces; // 声明子模块 interfaces

pub use application::epg::{fengshows_epg_url, program_url, EPG_BASE}; // 引入模块 application::epg::
pub use domain::error::CoreError; // 引入模块 domain::error::CoreError
pub use domain::model::{
    is_allowed_official_host, is_yangshipin_pid, validate_pid, Channel, ChannelCatalog,
    ChannelKind, ChannelSource,
}; // 引入模块 domain::model::
pub use interfaces::bridge::{ // 引入模块 interfaces::bridge::
    formats_high_to_low, BridgeEvent, LiveInfo, LiveStreamLease, PlayUrl, StreamFormat, // 执行语句
    DEFAULT_STREAM_REFRESH_AFTER, // 构造或分支 DEFAULT_STREAM_REFRESH_AFTER
}; // 结束代码块
