use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::io::Read;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use ysp_core::program_url;

const EPG_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_EPG_BYTES: u64 = 2 * 1024 * 1024;
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
    AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Clone, Debug, Serialize)]
pub struct EpgProgram {
    pub title: String,
    #[serde(rename = "start")]
    pub start_time: i64,
    #[serde(rename = "end")]
    pub end_time: i64,
    #[serde(rename = "startLabel")]
    pub start_label: String,
    #[serde(rename = "endLabel")]
    pub end_label: String,
}

pub fn today_key() -> String {
    let (year, month, day) = shanghai_date();
    format!("{year:04}{month:02}{day:02}")
}

pub fn today_label() -> String {
    let (_, month, day) = shanghai_date();
    let days = (now_secs() + 8 * 3600).div_euclid(86_400);
    let weekday = match (days + 4).rem_euclid(7) {
        0 => "周日",
        1 => "周一",
        2 => "周二",
        3 => "周三",
        4 => "周四",
        5 => "周五",
        _ => "周六",
    };
    format!("{month}月{day}日 {weekday}")
}

pub fn fetch_today(pid: &str) -> Result<Vec<EpgProgram>> {
    let date = today_key();
    let url = program_url(pid, &date)?;
    let agent = ureq::AgentBuilder::new().timeout(EPG_TIMEOUT).build();
    let response = agent
        .get(&url)
        .set("Referer", "https://yangshipin.cn/")
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/octet-stream")
        .call()
        .with_context(|| format!("节目单请求失败：HTTP {url}"))?;

    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_EPG_BYTES)
        .read_to_end(&mut bytes)
        .context("读取节目单响应失败")?;
    parse_programs(&bytes)
}

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

fn shanghai_date() -> (i32, u32, u32) {
    let days = (now_secs() + 8 * 3600).div_euclid(86_400);
    civil_from_days(days)
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 {
        year += 1;
    }
    (year as i32, month as u32, day as u32)
}

fn format_hhmm(timestamp: i64) -> String {
    let seconds = (timestamp + 8 * 3600).rem_euclid(86_400);
    format!("{:02}:{:02}", seconds / 3600, seconds % 3600 / 60)
}

fn parse_programs(bytes: &[u8]) -> Result<Vec<EpgProgram>> {
    let mut reader = ProtoReader::new(bytes);
    let mut programs = Vec::new();
    while reader.has_more() {
        let key = reader.read_varint()?;
        let tag = key >> 3;
        let wire = (key & 0x07) as u8;
        if tag == 2 && wire == 2 {
            let payload = reader.read_bytes()?;
            if let Ok(Some(program)) = parse_program(payload) {
                programs.push(program);
            }
        } else {
            reader.skip(wire)?;
        }
    }
    programs.sort_by_key(|program| program.start_time);
    Ok(programs)
}

fn parse_program(bytes: &[u8]) -> Result<Option<EpgProgram>> {
    let mut reader = ProtoReader::new(bytes);
    let mut title = String::new();
    let mut start_time = 0i64;
    let mut end_time = 0i64;
    let mut start_label = String::new();
    let mut end_label = String::new();

    while reader.has_more() {
        let key = reader.read_varint()?;
        let tag = key >> 3;
        let wire = (key & 0x07) as u8;
        match (tag, wire) {
            (2, 2) => title = reader.read_string()?,
            (3, 0) => start_time = reader.read_varint()? as i64,
            (4, 0) => end_time = reader.read_varint()? as i64,
            (5, 2) => start_label = reader.read_string()?,
            (6, 2) => end_label = reader.read_string()?,
            _ => reader.skip(wire)?,
        }
    }

    if title.trim().is_empty() || start_time <= 0 || end_time <= start_time {
        return Ok(None);
    }
    if start_label.trim().is_empty() {
        start_label = format_hhmm(start_time);
    }
    if end_label.trim().is_empty() {
        end_label = format_hhmm(end_time);
    }
    Ok(Some(EpgProgram {
        title,
        start_time,
        end_time,
        start_label,
        end_label,
    }))
}

struct ProtoReader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> ProtoReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    fn has_more(&self) -> bool {
        self.position < self.data.len()
    }

    fn read_varint(&mut self) -> Result<u64> {
        let mut result = 0u64;
        let mut shift = 0u32;
        while shift < 64 {
            let byte = *self
                .data
                .get(self.position)
                .context("节目单 protobuf 数据不完整")?;
            self.position += 1;
            result |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
        }
        bail!("节目单 protobuf varint 过长")
    }

    fn read_bytes(&mut self) -> Result<&'a [u8]> {
        let length = self.read_varint()? as usize;
        let end = self
            .position
            .checked_add(length)
            .filter(|end| *end <= self.data.len())
            .context("节目单 protobuf 长度无效")?;
        let bytes = &self.data[self.position..end];
        self.position = end;
        Ok(bytes)
    }

    fn read_string(&mut self) -> Result<String> {
        Ok(String::from_utf8_lossy(self.read_bytes()?).into_owned())
    }

    fn skip(&mut self, wire: u8) -> Result<()> {
        match wire {
            0 => {
                self.read_varint()?;
            }
            1 => self.advance(8)?,
            2 => {
                let length = self.read_varint()? as usize;
                self.advance(length)?;
            }
            5 => self.advance(4)?,
            other => bail!("不支持的节目单 protobuf 字段类型：{other}"),
        }
        Ok(())
    }

    fn advance(&mut self, length: usize) -> Result<()> {
        self.position = self
            .position
            .checked_add(length)
            .filter(|end| *end <= self.data.len())
            .context("节目单 protobuf 跳转越界")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(mut value: u64) -> Vec<u8> {
        let mut bytes = Vec::new();
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            bytes.push(byte);
            if value == 0 {
                return bytes;
            }
        }
    }

    fn field_varint(tag: u64, value: u64) -> Vec<u8> {
        let mut bytes = varint(tag << 3);
        bytes.extend(varint(value));
        bytes
    }

    fn field_string(tag: u64, value: &str) -> Vec<u8> {
        let mut bytes = varint((tag << 3) | 2);
        bytes.extend(varint(value.len() as u64));
        bytes.extend_from_slice(value.as_bytes());
        bytes
    }

    #[test]
    fn parses_epg_protobuf() {
        let mut program = Vec::new();
        program.extend(field_string(1, "p1"));
        program.extend(field_string(2, "新闻联播"));
        program.extend(field_varint(3, 1_800_000_000));
        program.extend(field_varint(4, 1_800_001_800));
        program.extend(field_string(5, "19:00"));
        program.extend(field_string(6, "19:30"));
        let mut outer = varint((2 << 3) | 2);
        outer.extend(varint(program.len() as u64));
        outer.extend(program);

        let programs = parse_programs(&outer).unwrap();
        assert_eq!(programs.len(), 1);
        assert_eq!(programs[0].title, "新闻联播");
        assert_eq!(programs[0].start_label, "19:00");
        assert_eq!(programs[0].end_label, "19:30");
    }

    #[test]
    fn date_key_has_expected_shape() {
        let key = today_key();
        assert_eq!(key.len(), 8);
        assert!(key.bytes().all(|byte| byte.is_ascii_digit()));
    }
}
