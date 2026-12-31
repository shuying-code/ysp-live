//! ysp-android-jni Android 原生桥接库入口（保留全部 JNI 导出符号）。

pub mod interfaces;

pub use interfaces::jni_bridge::*;
