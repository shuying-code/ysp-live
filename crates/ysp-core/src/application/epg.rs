use crate::domain::error::CoreError; // 引入模块 crate::domain::error::CoreError
use crate::domain::model::validate_pid; // 引入模块 crate::domain::model::validate_pid

pub const EPG_BASE: &str = "https://capi.yangshipin.cn/api/yspepg/program/"; // 定义常量 EPG_BASE

pub fn program_url(pid: &str, date_yyyymmdd: &str) -> Result<String, CoreError> { // 定义公开函数 program_url
    validate_pid(pid)?; // 调用 validate_pid
    validate_date(date_yyyymmdd)?; // 调用 validate_date
    Ok(format!("{EPG_BASE}{pid}/{date_yyyymmdd}")) // 返回成功结果
} // 结束代码块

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
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn rejects_bad_date() { // 定义函数 rejects_bad_date
        assert!(program_url("600152137", "2026-11-19").is_err()); // 断言校验结果
        assert!(program_url("600152137", "20261319").is_err()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
