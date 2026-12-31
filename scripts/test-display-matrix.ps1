param(
    [string]$Serial = "",
    [string]$OutputDir = "",
    [int]$SettleSeconds = 6,
    [int]$MaxCases = 0,
    [switch]$KeepAppRunning # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$root = Split-Path -Parent $PSScriptRoot # 变量赋值 $root
if ([string]::IsNullOrWhiteSpace($OutputDir)) { # 条件判断
    $OutputDir = Join-Path $root "work\display-matrix-run" # 变量赋值 $OutputDir
} # 结束代码块
New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null # 创建文件或目录

$script:AdbArgs = @() # 变量赋值 $script:AdbArgs
if (-not [string]::IsNullOrWhiteSpace($Serial)) { # 条件判断
    $script:AdbArgs = @("-s", $Serial) # 变量赋值 $script:AdbArgs
} # 结束代码块

function Invoke-Adb { # 定义函数 Invoke-Adb
    param([string[]]$CommandArgs) # 声明脚本参数
    $allArgs = @($script:AdbArgs) + $CommandArgs # 变量赋值 $allArgs
    $ErrorActionPreference = "Continue" # 设置严格/错误处理模式
    $output = & adb @allArgs 2>&1 # 变量赋值 $output
    $exitCode = $LASTEXITCODE # 变量赋值 $exitCode
    if ($exitCode -ne 0) { # 条件判断
        throw "adb $($CommandArgs -join ' ') failed: $($output -join ' ')" # 抛出异常
    } # 结束代码块
    return $output # 返回结果
} # 结束代码块

function Get-SizeOverride { # 定义函数 Get-SizeOverride
    param([string]$Text, [string]$Label) # 声明脚本参数
    $match = [regex]::Match($Text, "$Label size: (\d+x\d+)") # 变量赋值 $match
    if ($match.Success) { return $match.Groups[1].Value } # 条件判断
    return $null # 返回结果
} # 结束代码块

function Get-DensityOverride { # 定义函数 Get-DensityOverride
    param([string]$Text, [string]$Label) # 声明脚本参数
    $match = [regex]::Match($Text, "$Label density: (\d+)") # 变量赋值 $match
    if ($match.Success) { return $match.Groups[1].Value } # 条件判断
    return $null # 返回结果
} # 结束代码块

$deviceState = (Invoke-Adb @("get-state")) -join "`n" # 变量赋值 $deviceState
if ($deviceState.Trim() -ne "device") { # 条件判断
    throw "No authorized Android device is connected." # 抛出异常
} # 结束代码块

$originalSizeText = (Invoke-Adb @("shell", "wm", "size")) -join "`n" # 变量赋值 $originalSizeText
$originalDensityText = (Invoke-Adb @("shell", "wm", "density")) -join "`n" # 变量赋值 $originalDensityText
$originalSizeOverride = Get-SizeOverride $originalSizeText "Override" # 变量赋值 $originalSizeOverride
$originalDensityOverride = Get-DensityOverride $originalDensityText "Override" # 变量赋值 $originalDensityOverride
$physical = [regex]::Match($originalSizeText, "Physical size: (\d+)x(\d+)") # 变量赋值 $physical
if (-not $physical.Success) { # 条件判断
    throw "Unable to read physical display size." # 抛出异常
} # 结束代码块
$naturalWidth = [int]$physical.Groups[1].Value # 变量赋值 $naturalWidth
$naturalHeight = [int]$physical.Groups[2].Value # 变量赋值 $naturalHeight
$naturalPortrait = $naturalHeight -gt $naturalWidth # 变量赋值 $naturalPortrait

$cases = @(
    @{ Name = "phone-16x9";    Width = 1920; Height = 1080; Density = 440 },
    @{ Name = "phone-18x9";    Width = 2160; Height = 1080; Density = 440 },
    @{ Name = "phone-19.5x9";  Width = 2340; Height = 1080; Density = 440 },
    @{ Name = "phone-20x9";    Width = 2400; Height = 1080; Density = 440 },
    @{ Name = "phone-21x9";    Width = 2520; Height = 1080; Density = 440 },
    @{ Name = "phone-22x9";    Width = 2640; Height = 1080; Density = 440 },
    @{ Name = "fold-outer";    Width = 2268; Height = 832;  Density = 420 },
    @{ Name = "fold-inner";    Width = 2160; Height = 1920; Density = 440 },
    @{ Name = "fold-inner-7x5"; Width = 2440; Height = 2268; Density = 420 },
    @{ Name = "tablet-3x2";    Width = 2400; Height = 1600; Density = 320 },
    @{ Name = "tablet-16x10";  Width = 2560; Height = 1600; Density = 320 },
    @{ Name = "tablet-4x3";    Width = 2048; Height = 1536; Density = 320 },
    @{ Name = "compact-split"; Width = 1200; Height = 672;  Density = 420 } # 执行脚本语句
) # 结束代码块
if ($MaxCases -gt 0) { # 条件判断
    $cases = @($cases | Select-Object -First $MaxCases) # 变量赋值 $cases
} # 结束代码块

$results = @() # 变量赋值 $results
$startedAt = Get-Date # 变量赋值 $startedAt
try { # 异常捕获块
    foreach ($case in $cases) { # 遍历循环
        $baseWidth = if ($naturalPortrait) { $case.Height } else { $case.Width } # 变量赋值 $baseWidth
        $baseHeight = if ($naturalPortrait) { $case.Width } else { $case.Height } # 变量赋值 $baseHeight
        Invoke-Adb @("shell", "logcat", "-c") | Out-Null # 执行脚本语句
        Invoke-Adb @("shell", "wm", "size", "${baseWidth}x${baseHeight}") | Out-Null # 执行脚本语句
        Invoke-Adb @("shell", "wm", "density", "$($case.Density)") | Out-Null # 执行脚本语句
        Start-Sleep -Milliseconds 1200 # 执行脚本语句

        Invoke-Adb @("shell", "am", "force-stop", "com.ysp.live") | Out-Null # 执行脚本语句
        Invoke-Adb @(
            "shell", "am", "start", "-W",
            "-n", "com.ysp.live/.ui.PhoneMainActivity" # 执行脚本语句
        ) | Out-Null # 执行脚本语句
        Start-Sleep -Seconds $SettleSeconds # 执行脚本语句

        $playbackRemotePath = "/sdcard/ysp-display-$($case.Name)-playback.png" # 变量赋值 $playbackRemotePath
        $playbackLocalPath = Join-Path $OutputDir "$($case.Name)-playback.png" # 变量赋值 $playbackLocalPath
        Invoke-Adb @("shell", "screencap", "-p", $playbackRemotePath) | Out-Null # 执行脚本语句
        Invoke-Adb @("pull", $playbackRemotePath, $playbackLocalPath) | Out-Null # 执行脚本语句

        $rawLogs = Invoke-Adb @(
            "shell", "logcat", "-d", "-s", "YspLive", "YspMpv" # 执行脚本语句
        ) # 结束代码块
        $logPath = Join-Path $OutputDir "$($case.Name)-logcat.txt" # 变量赋值 $logPath
        $rawLogs | Set-Content -LiteralPath $logPath -Encoding UTF8 # 执行脚本语句
        $logs = @($rawLogs) -join "`n" # 变量赋值 $logs
        $playbackMatches = @(
            $logs -split "`n" | Where-Object { $_ -match "PlaybackWindow" } # 执行脚本语句
        ) # 结束代码块
        $playbackLine = (
            $playbackMatches | Select-Object -Last 1 # 执行脚本语句
        ) # 结束代码块

        $tapX = [int]($case.Width * 0.65) # 变量赋值 $tapX
        $tapY = [int]($case.Height * 0.50) # 变量赋值 $tapY
        Invoke-Adb @("shell", "input", "tap", "$tapX", "$tapY") | Out-Null # 执行脚本语句
        Start-Sleep -Milliseconds 900 # 执行脚本语句

        $drawerRemotePath = "/sdcard/ysp-display-$($case.Name)-drawer.png" # 变量赋值 $drawerRemotePath
        $drawerLocalPath = Join-Path $OutputDir "$($case.Name)-drawer.png" # 变量赋值 $drawerLocalPath
        Invoke-Adb @("shell", "screencap", "-p", $drawerRemotePath) | Out-Null # 执行脚本语句
        Invoke-Adb @("pull", $drawerRemotePath, $drawerLocalPath) | Out-Null # 执行脚本语句

        $layoutLine = (
            $logs -split "`n" |
                Where-Object { $_ -match "ResponsiveLayout" } |
                Select-Object -Last 1 # 执行脚本语句
        ) # 结束代码块
        $results += [pscustomobject]@{ # 变量赋值 $results +
            Case = $case.Name # 执行脚本语句
            PlaybackScreenshot = $playbackLocalPath # 执行脚本语句
            DrawerScreenshot = $drawerLocalPath # 执行脚本语句
            Playback = $playbackLine # 执行脚本语句
            Layout = $layoutLine # 执行脚本语句
        } # 结束代码块
        Write-Host "$($case.Name): $playbackLine" # 输出提示信息
        Write-Host "  $layoutLine" # 输出提示信息
        Write-Host "  log: $logPath" # 输出提示信息
    } # 结束代码块
} finally { # 执行脚本语句
    if ($null -ne $originalSizeOverride) { # 条件判断
        Invoke-Adb @("shell", "wm", "size", $originalSizeOverride) | Out-Null # 执行脚本语句
    } else { # 否则分支
        Invoke-Adb @("shell", "wm", "size", "reset") | Out-Null # 执行脚本语句
    } # 结束代码块
    if ($null -ne $originalDensityOverride) { # 条件判断
        Invoke-Adb @("shell", "wm", "density", $originalDensityOverride) | Out-Null # 执行脚本语句
    } else { # 否则分支
        Invoke-Adb @("shell", "wm", "density", "reset") | Out-Null # 执行脚本语句
    } # 结束代码块
    if (-not $KeepAppRunning) { # 条件判断
        Invoke-Adb @("shell", "am", "force-stop", "com.ysp.live") | Out-Null # 执行脚本语句
    } # 结束代码块
} # 结束代码块

$summaryPath = Join-Path $OutputDir "summary.txt" # 变量赋值 $summaryPath
$results |
    Format-Table -AutoSize -Wrap |
    Out-String |
    Set-Content -LiteralPath $summaryPath -Encoding UTF8 # 执行脚本语句
$results |
    Export-Csv -LiteralPath (Join-Path $OutputDir "summary.csv") `
        -NoTypeInformation -Encoding UTF8 # 执行脚本语句
Write-Host "Screenshots and summary: $OutputDir" # 输出提示信息
Write-Host "Elapsed: $([int]((Get-Date) - $startedAt).TotalSeconds) s" # 输出提示信息
