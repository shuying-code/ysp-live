//! ysp-android-jni Android 原生桥接库入口（保留全部 JNI 导出符号）。

pub mod interfaces; // 声明子模块 interfaces

pub use interfaces::jni_bridge::*; // 引入模块 interfaces::jni_bridge::*
