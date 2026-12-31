use jni::objects::{JClass, JString}; // 引入模块 jni::objects::
use jni::sys::{jboolean, jstring}; // 引入模块 jni::sys::
use jni::JNIEnv; // 引入模块 jni::JNIEnv

use ysp_core::{program_url, ChannelCatalog, PlayUrl}; // 引入模块 ysp_core::

fn read_string(env: &mut JNIEnv<'_>, value: &JString<'_>) -> Option<String> { // 定义函数 read_string
    env.get_string(value).ok().map(Into::into) // 执行语句
} // 结束代码块

fn new_string(env: &mut JNIEnv<'_>, value: &str) -> jstring { // 定义函数 new_string
    env.new_string(value) // 执行语句
        .map(|string| string.into_raw()) // 映射转换值
        .unwrap_or(std::ptr::null_mut()) // 调用方法 unwrap_or
} // 结束代码块

#[no_mangle] // 保持原始导出符号名
pub extern "system" fn Java_com_ysp_live_NativeCore_nativeVersion( // 定义公开函数 Java_com_ysp_live_NativeCore_nativeVersion
    mut env: JNIEnv<'_>, // 执行语句
    _class: JClass<'_>, // 字段/参数 _class
) -> jstring { // 执行语句
    new_string(&mut env, env!("CARGO_PKG_VERSION")) // 调用 new_string
} // 结束代码块

#[no_mangle] // 保持原始导出符号名
pub extern "system" fn Java_com_ysp_live_NativeCore_nativeChannelCount( // 定义公开函数 Java_com_ysp_live_NativeCore_nativeChannelCount
    mut env: JNIEnv<'_>, // 执行语句
    _class: JClass<'_>, // 字段/参数 _class
    json: JString<'_>, // 字段/参数 json
) -> jni::sys::jint { // 执行语句
    let Some(json) = read_string(&mut env, &json) else { // 绑定变量 Some
        return 0; // 返回结果
    }; // 结束代码块
    ChannelCatalog::from_json(&json) // 执行语句
        .map(|catalog| catalog.channels.len() as jni::sys::jint) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
} // 结束代码块

#[no_mangle] // 保持原始导出符号名
pub extern "system" fn Java_com_ysp_live_NativeCore_nativeValidatePlayUrl( // 定义公开函数 Java_com_ysp_live_NativeCore_nativeValidatePlayUrl
    mut env: JNIEnv<'_>, // 执行语句
    _class: JClass<'_>, // 字段/参数 _class
    url: JString<'_>, // 字段/参数 url
) -> jboolean { // 执行语句
    read_string(&mut env, &url) // 调用 read_string
        .and_then(|url| PlayUrl::parse(&url).ok()) // 映射转换值
        .is_some() as jboolean // 调用方法 is_some
} // 结束代码块

#[no_mangle] // 保持原始导出符号名
pub extern "system" fn Java_com_ysp_live_NativeCore_nativeEpgUrl( // 定义公开函数 Java_com_ysp_live_NativeCore_nativeEpgUrl
    mut env: JNIEnv<'_>, // 执行语句
    _class: JClass<'_>, // 字段/参数 _class
    pid: JString<'_>, // 字段/参数 pid
    date: JString<'_>, // 字段/参数 date
) -> jstring { // 执行语句
    let Some(pid) = read_string(&mut env, &pid) else { // 绑定变量 Some
        return std::ptr::null_mut(); // 返回结果
    }; // 结束代码块
    let Some(date) = read_string(&mut env, &date) else { // 绑定变量 Some
        return std::ptr::null_mut(); // 返回结果
    }; // 结束代码块
    match program_url(&pid, &date) { // 模式匹配分支
        Ok(url) => new_string(&mut env, &url), // 返回成功结果
        Err(_) => std::ptr::null_mut(), // 返回错误结果
    } // 结束代码块
} // 结束代码块
