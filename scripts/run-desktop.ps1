param(
    [string]$Channel = "CCTV1",
    [switch]$Visible,
    [int]$RunSeconds = 0 # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$root = Split-Path -Parent $PSScriptRoot # 变量赋值 $root
if (-not $env:CARGO_TARGET_DIR) { # 条件判断
    $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "ysp-live\cargo-target" # 变量赋值 $env:CARGO_TARGET_DIR
} # 结束代码块

$args = @("run", "-p", "ysp-desktop", "--", "--channel", $Channel) # 变量赋值 $args
if ($Visible) { $args += "--debug-visible" } # 条件判断
if ($RunSeconds -gt 0) { $args += @("--run-seconds", "$RunSeconds") } # 条件判断

Push-Location $root # 执行脚本语句
try { # 异常捕获块
    cargo @args # 执行脚本语句
} finally { # 执行脚本语句
    Pop-Location # 执行脚本语句
} # 结束代码块

