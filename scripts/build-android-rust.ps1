param(
    [ValidateSet("arm64-v8a", "armeabi-v7a", "x86_64", "all")] # 类型或参数特性
    [string]$Abi = "all" # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$root = Split-Path -Parent $PSScriptRoot # 变量赋值 $root
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } elseif ($env:ANDROID_SDK_ROOT) { $env:ANDROID_SDK_ROOT } else { "C:\Android\Sdk" } # 变量赋值 $sdk
$isWindowsHost = $env:OS -eq "Windows_NT" # 变量赋值 $isWindowsHost
$ndk = if ($env:ANDROID_NDK_HOME) { # 变量赋值 $ndk
    $env:ANDROID_NDK_HOME # 执行脚本语句
} else { # 否则分支
    Join-Path (Join-Path $sdk "ndk") "26.1.10909125" # 执行脚本语句
} # 结束代码块
$hostTag = if ($isWindowsHost) { # 变量赋值 $hostTag
    "windows-x86_64" # 执行脚本语句
} elseif ($IsMacOS) { # 否则若满足条件
    "darwin-x86_64" # 执行脚本语句
} else { # 否则分支
    "linux-x86_64" # 执行脚本语句
} # 结束代码块
$toolchain = Join-Path $ndk "toolchains/llvm/prebuilt/$hostTag/bin" # 变量赋值 $toolchain
$api = "23" # 变量赋值 $api

if (-not (Test-Path $toolchain)) { # 条件判断
    throw "Android NDK toolchain not found: $toolchain" # 抛出异常
} # 结束代码块

if (-not $env:CARGO_TARGET_DIR) { # 条件判断
    if ($isWindowsHost) { # 条件判断
        if (-not $env:LOCALAPPDATA) { # 条件判断
            throw "LOCALAPPDATA is not set." # 抛出异常
        } # 结束代码块
        $env:CARGO_TARGET_DIR = Join-Path (Join-Path $env:LOCALAPPDATA "ysp-live") "cargo-target" # 变量赋值 $env:CARGO_TARGET_DIR
    } else { # 否则分支
        if (-not $HOME) { # 条件判断
            throw "HOME is not set." # 抛出异常
        } # 结束代码块
        $env:CARGO_TARGET_DIR = Join-Path (Join-Path $HOME ".cache/ysp-live") "cargo-target" # 变量赋值 $env:CARGO_TARGET_DIR
    } # 结束代码块
} # 结束代码块

$targets = @{ # 变量赋值 $targets
    "arm64-v8a" = @{ # 执行脚本语句
        Target = "aarch64-linux-android" # 执行脚本语句
        Cc = "aarch64-linux-android$api-clang" # 执行脚本语句
        Env = "aarch64_linux_android" # 执行脚本语句
    } # 结束代码块
    "armeabi-v7a" = @{ # 执行脚本语句
        Target = "armv7-linux-androideabi" # 执行脚本语句
        Cc = "armv7a-linux-androideabi$api-clang" # 执行脚本语句
        Env = "armv7_linux_androideabi" # 执行脚本语句
    } # 结束代码块
    "x86_64" = @{ # 执行脚本语句
        Target = "x86_64-linux-android" # 执行脚本语句
        Cc = "x86_64-linux-android$api-clang" # 执行脚本语句
        Env = "x86_64_linux_android" # 执行脚本语句
    } # 结束代码块
} # 结束代码块

$selected = if ($Abi -eq "all") { $targets.Keys } else { @($Abi) } # 变量赋值 $selected
foreach ($name in $selected) { # 遍历循环
    $spec = $targets[$name] # 变量赋值 $spec
    $compilerName = if ($isWindowsHost) { "$($spec.Cc).cmd" } else { $spec.Cc } # 变量赋值 $compilerName
    $compiler = Join-Path $toolchain $compilerName # 变量赋值 $compiler
    $archiverName = if ($isWindowsHost) { "llvm-ar.exe" } else { "llvm-ar" } # 变量赋值 $archiverName
    $archiver = Join-Path $toolchain $archiverName # 变量赋值 $archiver
    if (-not (Test-Path $compiler)) { # 条件判断
        throw "Compiler not found: $compiler" # 抛出异常
    } # 结束代码块

    $envKey = $spec.Target.ToUpperInvariant().Replace("-", "_") # 变量赋值 $envKey
    # cc-rs accepts both the Cargo style variable and the toolchain style（中文说明）
    # variable. Set both so dependencies with C build scripts work too.（中文说明：构建、设置）
    Set-Item -Path "Env:CC_$($spec.Env)" -Value $compiler # 执行脚本语句
    Set-Item -Path "Env:CC_$($spec.Target)" -Value $compiler # 执行脚本语句
    Set-Item -Path "Env:AR_$($spec.Env)" -Value $archiver # 执行脚本语句
    Set-Item -Path "Env:AR_$($spec.Target)" -Value $archiver # 执行脚本语句
    Set-Item -Path "Env:CARGO_TARGET_$envKey`_LINKER" -Value $compiler # 执行脚本语句

    Write-Host "Building Rust JNI for $name ($($spec.Target))" # 输出提示信息
    cargo build --manifest-path (Join-Path $root "Cargo.toml") -p ysp-android-jni --release --target $($spec.Target) # 执行脚本语句
    if ($LASTEXITCODE -ne 0) { # 条件判断
        throw "cargo build failed for $name" # 抛出异常
    } # 结束代码块

    $source = Join-Path (Join-Path (Join-Path $env:CARGO_TARGET_DIR $spec.Target) "release") "libysp_core_android.so" # 变量赋值 $source
    $dest = Join-Path (Join-Path (Join-Path (Join-Path $root "android") "app") "src") "main" # 变量赋值 $dest
    $dest = Join-Path (Join-Path $dest "jniLibs") $name # 变量赋值 $dest
    if (-not (Test-Path $source)) { # 条件判断
        throw "Rust shared library not found: $source" # 抛出异常
    } # 结束代码块
    New-Item -ItemType Directory -Force -Path $dest | Out-Null # 创建文件或目录
    Copy-Item -Force -LiteralPath $source -Destination (Join-Path $dest "libysp_core_android.so") # 复制文件或目录
    Get-Item (Join-Path $dest "libysp_core_android.so") | Select-Object FullName, Length # 执行脚本语句
} # 结束代码块

