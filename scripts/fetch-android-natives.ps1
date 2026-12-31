param(
    [ValidateSet("arm64-v8a", "armeabi-v7a", "x86_64", "x86")] # 类型或参数特性
    [string]$Abi = "arm64-v8a",
    [switch]$Force # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式

$root = Split-Path -Parent $PSScriptRoot # 变量赋值 $root
$destination = Join-Path $root "android\app\src\main\jniLibs\$Abi" # 变量赋值 $destination
$assetVersion = "v0.3.0" # 变量赋值 $assetVersion
$assetBase = "https://github.com/yuroyami/libmpv-kotlin-multiplatform/releases/download/$assetVersion" # 变量赋值 $assetBase
$expectedSha256 = @{ # 变量赋值 $expectedSha256
    "arm64-v8a"   = "eb39891cf973fced3d84a418fa6ac8c95104add122a9e7048bcdf4b27cf01b12" # 执行脚本语句
    "armeabi-v7a" = "2ddb60f137142c28b7f183574b6bec986e412567509373d2b5ee7d2edac8a927" # 执行脚本语句
    "x86_64"      = "0ae4ddc84dbe4e37992e27440b8411458fa4a986780bd93456fd96a6a2f26ce9" # 执行脚本语句
    "x86"         = "16578a130cf771730505505af5cf3ee51a51738a630e7e79e4335fd8616da146" # 执行脚本语句
} # 结束代码块

$archiveName = "libmpvkt-natives-$Abi.zip" # 变量赋值 $archiveName
$archiveUrl = "$assetBase/$archiveName" # 变量赋值 $archiveUrl
$expected = $expectedSha256[$Abi] # 变量赋值 $expected

if (-not (Test-Path -LiteralPath $destination) -or $Force) { # 条件判断
    New-Item -ItemType Directory -Force -Path $destination | Out-Null # 创建文件或目录
} elseif ((Get-ChildItem -LiteralPath $destination -Filter "*.so" -File | Measure-Object).Count -gt 0) { # 否则若满足条件
    Write-Host "Native libs already present for $Abi. Use -Force to replace them." # 输出提示信息
    exit 0 # 执行脚本语句
} # 结束代码块

$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("ysp-live-native-" + [guid]::NewGuid().ToString("N")) # 变量赋值 $tempRoot
$archivePath = Join-Path $tempRoot $archiveName # 变量赋值 $archivePath
$extractPath = Join-Path $tempRoot "extract" # 变量赋值 $extractPath

try { # 异常捕获块
    New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null # 创建文件或目录
    Write-Host "Downloading $archiveUrl" # 输出提示信息

    $curl = Get-Command curl.exe -ErrorAction SilentlyContinue # 变量赋值 $curl
    if ($curl) { # 条件判断
        & $curl.Source -L --retry 3 --retry-delay 2 -o $archivePath $archiveUrl # 执行脚本语句
        if ($LASTEXITCODE -ne 0) { # 条件判断
            throw "curl failed with exit code $LASTEXITCODE" # 抛出异常
        } # 结束代码块
    } else { # 否则分支
        Invoke-WebRequest -Uri $archiveUrl -OutFile $archivePath # 发起网络请求
    } # 结束代码块

    $actual = (Get-FileHash -LiteralPath $archivePath -Algorithm SHA256).Hash.ToLowerInvariant() # 变量赋值 $actual
    if ($actual -ne $expected) { # 条件判断
        throw "SHA-256 mismatch for $Abi. Expected $expected, got $actual" # 抛出异常
    } # 结束代码块

    Expand-Archive -LiteralPath $archivePath -DestinationPath $extractPath -Force # 执行脚本语句
    $libs = Get-ChildItem -LiteralPath $extractPath -Recurse -File -Filter "*.so" # 变量赋值 $libs
    if ($libs.Count -eq 0) { # 条件判断
        throw "No .so files found in $archiveName" # 抛出异常
    } # 结束代码块

    if ($Force) { # 条件判断
        Get-ChildItem -LiteralPath $destination -File -Filter "*.so" |
            Remove-Item -Force # 删除文件或目录
    } # 结束代码块
    foreach ($lib in $libs) { # 遍历循环
        Copy-Item -LiteralPath $lib.FullName -Destination $destination -Force # 复制文件或目录
    } # 结束代码块
    Write-Host "Installed $($libs.Count) native libs into $destination" # 输出提示信息
} finally { # 执行脚本语句
    # This path is generated from GetTempPath() above and is never a repository path.（中文说明：路径）
    if (Test-Path -LiteralPath $tempRoot) { # 条件判断
        Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue # 删除文件或目录
    } # 结束代码块
} # 结束代码块
