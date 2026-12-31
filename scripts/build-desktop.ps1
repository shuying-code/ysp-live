param(
    [switch]$Release # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$root = Split-Path -Parent $PSScriptRoot # 变量赋值 $root
if (-not $env:CARGO_TARGET_DIR) { # 条件判断
    $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "ysp-live\cargo-target" # 变量赋值 $env:CARGO_TARGET_DIR
} # 结束代码块

$args = @("build", "-p", "ysp-desktop") # 变量赋值 $args
if ($Release) { $args += "--release" } # 条件判断

Push-Location $root # 执行脚本语句
try { # 异常捕获块
    cargo @args # 执行脚本语句
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" } # 条件判断
    $profile = if ($Release) { "release" } else { "debug" } # 变量赋值 $profile
    $binary = Join-Path $env:CARGO_TARGET_DIR "$profile\ysp-desktop.exe" # 变量赋值 $binary
    if (Test-Path $binary) { # 条件判断
        Get-Item $binary | Select-Object FullName, Length # 执行脚本语句
    } # 结束代码块
} finally { # 执行脚本语句
    Pop-Location # 执行脚本语句
} # 结束代码块

