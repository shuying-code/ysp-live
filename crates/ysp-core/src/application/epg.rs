use crate::domain::error::CoreError; // 引入模块 crate::domain::error::CoreError
use crate::domain::model::is_yangshipin_pid; // 引入模块 crate::domain::model::is_yangshipin_pid

pub const EPG_BASE: &str = "https://capi.yangshipin.cn/api/yspepg/program/"; // 定义常量 EPG_BASE

pub fn program_url(pid: &str, date_yyyymmdd: &str) -> Result<String, CoreError> { // 定义公开函数 program_url
    if !is_yangshipin_pid(pid) {
        return Err(CoreError::InvalidPid(pid.to_string()));
    }
    validate_date(date_yyyymmdd)?; // 调用 validate_date
    Ok(format!("{EPG_BASE}{pid}/{date_yyyymmdd}")) // 返回成功结果
} // 结束代码块

pub fn fengshows_epg_url(pid: &str, date_yyyymmdd: &str) -> Result<Option<String>, CoreError> {
    validate_date(date_yyyymmdd)?;
    let Some(live_id) = pid.strip_prefix("fengshows-") else {
        return Ok(None);
    };
    let valid_id = (8..=64).contains(&live_id.len())
        && live_id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-');
    if !valid_id {
        return Err(CoreError::InvalidPid(pid.to_string()));
    }
    Ok(Some(format!(
        "https://api.fengshows.cn/live/{live_id}/resources?dir=asc&date={date_yyyymmdd}&page=1&page_size=99"
    )))
}

fn validate_date(date: &str) -> Result<(), CoreError> { // 定义函数 validate_date
    if date.len() != 8 || !date.bytes().all(|byte| byte.is_ascii_digit()) { // 条件判断
        return Err(CoreError::InvalidDate); // 返回结果
    } // 结束代码块
    let month: u32 = date[4..6].parse().map_err(|_| CoreError::InvalidDate)?; // 绑定变量 month
    let day: u32 = date[6..8].parse().map_err(|_| CoreError::InvalidDate)?; // 绑定变量 day
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) { // 条件判断
        return Err(CoreError::InvalidDate); // 返回结果
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn builds_epg_url() { // 定义函数 builds_epg_url
        assert_eq!( // 断言校验结果
            program_url("600152137", "20261119").unwrap(), // 调用 program_url
            "https://capi.yangshipin.cn/api/yspepg/program/600152137/20261119" // 执行语句
        ); // 执行语句
        assert!(program_url("gdtv-51", "20261119").is_err());
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn builds_fengshows_epg_url() {
        assert_eq!(
            fengshows_epg_url("fengshows-7c96b084-60e1-40a9-89c5-682b994fb680", "20270102").unwrap(),
            Some("https://api.fengshows.cn/live/7c96b084-60e1-40a9-89c5-682b994fb680/resources?dir=asc&date=20270102&page=1&page_size=99".to_string())
        );
        assert_eq!(fengshows_epg_url("600152137", "20270102").unwrap(), None);
        assert!(fengshows_epg_url("fengshows-bad!", "20270102").is_err());
    }

    #[test] // 单元测试用例标记
    fn rejects_bad_date() { // 定义函数 rejects_bad_date
        assert!(program_url("600152137", "2026-11-19").is_err()); // 断言校验结果
        assert!(program_url("600152137", "20261319").is_err()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
