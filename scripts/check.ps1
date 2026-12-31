$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$root = Split-Path -Parent $PSScriptRoot # 变量赋值 $root
if (-not $env:CARGO_TARGET_DIR) { # 条件判断
    $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "ysp-live\cargo-target" # 变量赋值 $env:CARGO_TARGET_DIR
} # 结束代码块

Push-Location $root # 执行脚本语句
try { # 异常捕获块
    cargo test -p ysp-core # 执行脚本语句
    if ($LASTEXITCODE -ne 0) { throw "core tests failed" } # 条件判断
    cargo check -p ysp-desktop # 执行脚本语句
    if ($LASTEXITCODE -ne 0) { throw "desktop check failed" } # 条件判断
    cargo check -p ysp-android-jni --target aarch64-linux-android # 执行脚本语句
    if ($LASTEXITCODE -ne 0) { throw "android jni check failed" } # 条件判断
    Write-Host "All Rust checks passed." # 输出提示信息
} finally { # 执行脚本语句
    Pop-Location # 执行脚本语句
} # 结束代码块

