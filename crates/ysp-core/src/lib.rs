//! ysp-core 跨端核心库入口，采用 DDD 四层架构：
//! `interfaces` -> `application` -> `domain` <- `infrastructure`

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

pub use application::epg::{program_url, EPG_BASE};
pub use domain::error::CoreError;
pub use domain::model::{validate_pid, Channel, ChannelCatalog, ChannelKind};
pub use interfaces::bridge::{
    formats_high_to_low, BridgeEvent, LiveInfo, LiveStreamLease, PlayUrl, StreamFormat,
    DEFAULT_STREAM_REFRESH_AFTER,
};
