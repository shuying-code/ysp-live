use anyhow::{bail, Context, Result}; // 引入模块 anyhow::
use serde::Serialize; // 引入模块 serde::Serialize
use std::io::Read; // 引入模块 std::io::Read
use std::time::{Duration, SystemTime, UNIX_EPOCH}; // 引入模块 std::time::
use ysp_core::program_url; // 引入模块 ysp_core::program_url

const EPG_TIMEOUT: Duration = Duration::from_secs(8); // 定义常量 EPG_TIMEOUT
const MAX_EPG_BYTES: u64 = 2 * 1024 * 1024; // 定义常量 MAX_EPG_BYTES
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
    AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"; // 执行语句

#[derive(Clone, Debug, Serialize)] // 派生常用特征实现
pub struct EpgProgram { // 定义结构体 EpgProgram
    pub title: String, // 字段/参数 title
    #[serde(rename = "start")] // 序列化/反序列化属性
    pub start_time: i64, // 字段/参数 start_time
    #[serde(rename = "end")] // 序列化/反序列化属性
    pub end_time: i64, // 字段/参数 end_time
    #[serde(rename = "startLabel")] // 序列化/反序列化属性
    pub start_label: String, // 字段/参数 start_label
    #[serde(rename = "endLabel")] // 序列化/反序列化属性
    pub end_label: String, // 字段/参数 end_label
} // 结束代码块

pub fn today_key() -> String { // 定义公开函数 today_key
    let (year, month, day) = shanghai_date(); // 解构绑定变量
    format!("{year:04}{month:02}{day:02}") // 格式化字符串
} // 结束代码块

pub fn today_label() -> String { // 定义公开函数 today_label
    let (_, month, day) = shanghai_date(); // 解构绑定变量
    let days = (now_secs() + 8 * 3600).div_euclid(86_400); // 绑定变量 days
    let weekday = match (days + 4).rem_euclid(7) { // 绑定变量 weekday
        0 => "周日", // 匹配分支处理
        1 => "周一", // 匹配分支处理
        2 => "周二", // 匹配分支处理
        3 => "周三", // 匹配分支处理
        4 => "周四", // 匹配分支处理
        5 => "周五", // 匹配分支处理
        _ => "周六", // 匹配分支处理
    }; // 结束代码块
    format!("{month}月{day}日 {weekday}") // 格式化字符串
} // 结束代码块

pub fn fetch_today(pid: &str) -> Result<Vec<EpgProgram>> { // 定义公开函数 fetch_today
    let date = today_key(); // 绑定变量 date
    let url = program_url(pid, &date)?; // 绑定变量 url
    let agent = ureq::AgentBuilder::new().timeout(EPG_TIMEOUT).build(); // 绑定变量 agent
    let response = agent // 绑定变量 response
        .get(&url) // 调用方法 get
        .set("Referer", "https://yangshipin.cn/") // 调用方法 set
        .set("User-Agent", USER_AGENT) // 调用方法 set
        .set("Accept", "application/octet-stream") // 调用方法 set
        .call() // 调用方法 call
        .with_context(|| format!("节目单请求失败：HTTP {url}"))?; // 错误处理与转换

    let mut bytes = Vec::new(); // 声明可变变量 bytes
    response // 执行语句
        .into_reader() // 调用方法 into_reader
        .take(MAX_EPG_BYTES) // 调用方法 take
        .read_to_end(&mut bytes) // 调用方法 read_to_end
        .context("读取节目单响应失败")?; // 错误处理与转换
    parse_programs(&bytes) // 调用 parse_programs
} // 结束代码块

pub fn now_secs() -> i64 { // 定义公开函数 now_secs
    SystemTime::now() // 执行语句
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|duration| duration.as_secs() as i64) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
} // 结束代码块

fn shanghai_date() -> (i32, u32, u32) { // 定义函数 shanghai_date
    let days = (now_secs() + 8 * 3600).div_euclid(86_400); // 绑定变量 days
    civil_from_days(days) // 调用 civil_from_days
} // 结束代码块

fn civil_from_days(days: i64) -> (i32, u32, u32) { // 定义函数 civil_from_days
    let z = days + 719_468; // 绑定变量 z
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097; // 绑定变量 era
    let doe = (z - era * 146_097) as u64; // 绑定变量 doe
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // 绑定变量 yoe
    let mut year = yoe as i64 + era * 400; // 声明可变变量 year
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 绑定变量 doy
    let mp = (5 * doy + 2) / 153; // 绑定变量 mp
    let day = doy - (153 * mp + 2) / 5 + 1; // 绑定变量 day
    let month = if mp < 10 { mp + 3 } else { mp - 9 }; // 绑定变量 month
    if month <= 2 { // 条件判断
        year += 1; // 执行语句
    } // 结束代码块
    (year as i32, month as u32, day as u32) // 执行语句
} // 结束代码块

fn format_hhmm(timestamp: i64) -> String { // 定义函数 format_hhmm
    let seconds = (timestamp + 8 * 3600).rem_euclid(86_400); // 绑定变量 seconds
    format!("{:02}:{:02}", seconds / 3600, seconds % 3600 / 60) // 格式化字符串
} // 结束代码块

fn parse_programs(bytes: &[u8]) -> Result<Vec<EpgProgram>> { // 定义函数 parse_programs
    let mut reader = ProtoReader::new(bytes); // 声明可变变量 reader
    let mut programs = Vec::new(); // 声明可变变量 programs
    while reader.has_more() { // 条件循环
        let key = reader.read_varint()?; // 绑定变量 key
        let tag = key >> 3; // 绑定变量 tag
        let wire = (key & 0x07) as u8; // 绑定变量 wire
        if tag == 2 && wire == 2 { // 条件判断
            let payload = reader.read_bytes()?; // 绑定变量 payload
            if let Ok(Some(program)) = parse_program(payload) { // 模式匹配条件分支
                programs.push(program); // 执行语句
            } // 结束代码块
        } else { // 否则分支
            reader.skip(wire)?; // 错误向上传播
        } // 结束代码块
    } // 结束代码块
    programs.sort_by_key(|program| program.start_time); // 执行语句
    Ok(programs) // 返回成功结果
} // 结束代码块

fn parse_program(bytes: &[u8]) -> Result<Option<EpgProgram>> { // 定义函数 parse_program
    let mut reader = ProtoReader::new(bytes); // 声明可变变量 reader
    let mut title = String::new(); // 声明可变变量 title
    let mut start_time = 0i64; // 声明可变变量 start_time
    let mut end_time = 0i64; // 声明可变变量 end_time
    let mut start_label = String::new(); // 声明可变变量 start_label
    let mut end_label = String::new(); // 声明可变变量 end_label

    while reader.has_more() { // 条件循环
        let key = reader.read_varint()?; // 绑定变量 key
        let tag = key >> 3; // 绑定变量 tag
        let wire = (key & 0x07) as u8; // 绑定变量 wire
        match (tag, wire) { // 模式匹配分支
            (2, 2) => title = reader.read_string()?, // 匹配分支处理
            (3, 0) => start_time = reader.read_varint()? as i64, // 匹配分支处理
            (4, 0) => end_time = reader.read_varint()? as i64, // 匹配分支处理
            (5, 2) => start_label = reader.read_string()?, // 匹配分支处理
            (6, 2) => end_label = reader.read_string()?, // 匹配分支处理
            _ => reader.skip(wire)?, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    if title.trim().is_empty() || start_time <= 0 || end_time <= start_time { // 条件判断
        return Ok(None); // 返回结果
    } // 结束代码块
    if start_label.trim().is_empty() { // 条件判断
        start_label = format_hhmm(start_time); // 赋值 start_label
    } // 结束代码块
    if end_label.trim().is_empty() { // 条件判断
        end_label = format_hhmm(end_time); // 赋值 end_label
    } // 结束代码块
    Ok(Some(EpgProgram { // 返回成功结果
        title, // 传入或列举 title
        start_time, // 传入或列举 start_time
        end_time, // 传入或列举 end_time
        start_label, // 传入或列举 start_label
        end_label, // 传入或列举 end_label
    })) // 执行语句
} // 结束代码块

struct ProtoReader<'a> { // 定义结构体 ProtoReader
    data: &'a [u8], // 字段/参数 data
    position: usize, // 字段/参数 position
} // 结束代码块

impl<'a> ProtoReader<'a> { // 实现方法或特征
    fn new(data: &'a [u8]) -> Self { // 定义函数 new
        Self { data, position: 0 } // 构造或分支 Self
    } // 结束代码块

    fn has_more(&self) -> bool { // 定义函数 has_more
        self.position < self.data.len() // 执行语句
    } // 结束代码块

    fn read_varint(&mut self) -> Result<u64> { // 定义函数 read_varint
        let mut result = 0u64; // 声明可变变量 result
        let mut shift = 0u32; // 声明可变变量 shift
        while shift < 64 { // 条件循环
            let byte = *self // 绑定变量 byte
                .data // 调用方法 data
                .get(self.position) // 调用方法 get
                .context("节目单 protobuf 数据不完整")?; // 错误处理与转换
            self.position += 1; // 执行语句
            result |= u64::from(byte & 0x7f) << shift; // 执行语句
            if byte & 0x80 == 0 { // 条件判断
                return Ok(result); // 返回结果
            } // 结束代码块
            shift += 7; // 执行语句
        } // 结束代码块
        bail!("节目单 protobuf varint 过长") // 立即返回错误
    } // 结束代码块

    fn read_bytes(&mut self) -> Result<&'a [u8]> { // 定义函数 read_bytes
        let length = self.read_varint()? as usize; // 绑定变量 length
        let end = self // 绑定变量 end
            .position // 调用方法 position
            .checked_add(length) // 调用方法 checked_add
            .filter(|end| *end <= self.data.len()) // 按条件过滤
            .context("节目单 protobuf 长度无效")?; // 错误处理与转换
        let bytes = &self.data[self.position..end]; // 绑定变量 bytes
        self.position = end; // 赋值 self.position
        Ok(bytes) // 返回成功结果
    } // 结束代码块

    fn read_string(&mut self) -> Result<String> { // 定义函数 read_string
        Ok(String::from_utf8_lossy(self.read_bytes()?).into_owned()) // 返回成功结果
    } // 结束代码块

    fn skip(&mut self, wire: u8) -> Result<()> { // 定义函数 skip
        match wire { // 模式匹配分支
            0 => { // 匹配分支处理
                self.read_varint()?; // 调用 read_varint
            } // 结束代码块
            1 => self.advance(8)?, // 匹配分支处理
            2 => { // 匹配分支处理
                let length = self.read_varint()? as usize; // 绑定变量 length
                self.advance(length)?; // 调用 advance
            } // 结束代码块
            5 => self.advance(4)?, // 匹配分支处理
            other => bail!("不支持的节目单 protobuf 字段类型：{other}"), // 匹配分支处理
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    fn advance(&mut self, length: usize) -> Result<()> { // 定义函数 advance
        self.position = self // 赋值 self.position
            .position // 调用方法 position
            .checked_add(length) // 调用方法 checked_add
            .filter(|end| *end <= self.data.len()) // 按条件过滤
            .context("节目单 protobuf 跳转越界")?; // 错误处理与转换
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    fn varint(mut value: u64) -> Vec<u8> { // 定义函数 varint
        let mut bytes = Vec::new(); // 声明可变变量 bytes
        loop { // 持续循环
            let mut byte = (value & 0x7f) as u8; // 声明可变变量 byte
            value >>= 7; // 执行语句
            if value != 0 { // 条件判断
                byte |= 0x80; // 执行语句
            } // 结束代码块
            bytes.push(byte); // 执行语句
            if value == 0 { // 条件判断
                return bytes; // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn field_varint(tag: u64, value: u64) -> Vec<u8> { // 定义函数 field_varint
        let mut bytes = varint(tag << 3); // 声明可变变量 bytes
        bytes.extend(varint(value)); // 执行语句
        bytes // 执行语句
    } // 结束代码块

    fn field_string(tag: u64, value: &str) -> Vec<u8> { // 定义函数 field_string
        let mut bytes = varint((tag << 3) | 2); // 声明可变变量 bytes
        bytes.extend(varint(value.len() as u64)); // 执行语句
        bytes.extend_from_slice(value.as_bytes()); // 执行语句
        bytes // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_epg_protobuf() { // 定义函数 parses_epg_protobuf
        let mut program = Vec::new(); // 声明可变变量 program
        program.extend(field_string(1, "p1")); // 执行语句
        program.extend(field_string(2, "新闻联播")); // 执行语句
        program.extend(field_varint(3, 1_800_000_000)); // 执行语句
        program.extend(field_varint(4, 1_800_001_800)); // 执行语句
        program.extend(field_string(5, "19:00")); // 执行语句
        program.extend(field_string(6, "19:30")); // 执行语句
        let mut outer = varint((2 << 3) | 2); // 声明可变变量 outer
        outer.extend(varint(program.len() as u64)); // 执行语句
        outer.extend(program); // 执行语句

        let programs = parse_programs(&outer).unwrap(); // 绑定变量 programs
        assert_eq!(programs.len(), 1); // 断言校验结果
        assert_eq!(programs[0].title, "新闻联播"); // 断言校验结果
        assert_eq!(programs[0].start_label, "19:00"); // 断言校验结果
        assert_eq!(programs[0].end_label, "19:30"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn date_key_has_expected_shape() { // 定义函数 date_key_has_expected_shape
        let key = today_key(); // 绑定变量 key
        assert_eq!(key.len(), 8); // 断言校验结果
        assert!(key.bytes().all(|byte| byte.is_ascii_digit())); // 断言校验结果
    } // 结束代码块
} // 结束代码块
