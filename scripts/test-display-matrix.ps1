param(
    [string]$Serial = "",
    [string]$OutputDir = "",
    [int]$SettleSeconds = 6,
    [int]$MaxCases = 0,
    [switch]$KeepAppRunning
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($OutputDir)) {
    $OutputDir = Join-Path $root "work\display-matrix-run"
}
New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

$script:AdbArgs = @()
if (-not [string]::IsNullOrWhiteSpace($Serial)) {
    $script:AdbArgs = @("-s", $Serial)
}

function Invoke-Adb {
    param([string[]]$CommandArgs)
    $allArgs = @($script:AdbArgs) + $CommandArgs
    $ErrorActionPreference = "Continue"
    $output = & adb @allArgs 2>&1
    $exitCode = $LASTEXITCODE
    if ($exitCode -ne 0) {
        throw "adb $($CommandArgs -join ' ') failed: $($output -join ' ')"
    }
    return $output
}

function Get-SizeOverride {
    param([string]$Text, [string]$Label)
    $match = [regex]::Match($Text, "$Label size: (\d+x\d+)")
    if ($match.Success) { return $match.Groups[1].Value }
    return $null
}

function Get-DensityOverride {
    param([string]$Text, [string]$Label)
    $match = [regex]::Match($Text, "$Label density: (\d+)")
    if ($match.Success) { return $match.Groups[1].Value }
    return $null
}

$deviceState = (Invoke-Adb @("get-state")) -join "`n"
if ($deviceState.Trim() -ne "device") {
    throw "No authorized Android device is connected."
}

$originalSizeText = (Invoke-Adb @("shell", "wm", "size")) -join "`n"
$originalDensityText = (Invoke-Adb @("shell", "wm", "density")) -join "`n"
$originalSizeOverride = Get-SizeOverride $originalSizeText "Override"
$originalDensityOverride = Get-DensityOverride $originalDensityText "Override"
$physical = [regex]::Match($originalSizeText, "Physical size: (\d+)x(\d+)")
if (-not $physical.Success) {
    throw "Unable to read physical display size."
}
$naturalWidth = [int]$physical.Groups[1].Value
$naturalHeight = [int]$physical.Groups[2].Value
$naturalPortrait = $naturalHeight -gt $naturalWidth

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
    @{ Name = "compact-split"; Width = 1200; Height = 672;  Density = 420 }
)
if ($MaxCases -gt 0) {
    $cases = @($cases | Select-Object -First $MaxCases)
}

$results = @()
$startedAt = Get-Date
try {
    foreach ($case in $cases) {
        $baseWidth = if ($naturalPortrait) { $case.Height } else { $case.Width }
        $baseHeight = if ($naturalPortrait) { $case.Width } else { $case.Height }
        Invoke-Adb @("shell", "logcat", "-c") | Out-Null
        Invoke-Adb @("shell", "wm", "size", "${baseWidth}x${baseHeight}") | Out-Null
        Invoke-Adb @("shell", "wm", "density", "$($case.Density)") | Out-Null
        Start-Sleep -Milliseconds 1200

        Invoke-Adb @("shell", "am", "force-stop", "com.ysp.live") | Out-Null
        Invoke-Adb @(
            "shell", "am", "start", "-W",
            "-n", "com.ysp.live/.ui.PhoneMainActivity"
        ) | Out-Null
        Start-Sleep -Seconds $SettleSeconds

        $playbackRemotePath = "/sdcard/ysp-display-$($case.Name)-playback.png"
        $playbackLocalPath = Join-Path $OutputDir "$($case.Name)-playback.png"
        Invoke-Adb @("shell", "screencap", "-p", $playbackRemotePath) | Out-Null
        Invoke-Adb @("pull", $playbackRemotePath, $playbackLocalPath) | Out-Null

        $rawLogs = Invoke-Adb @(
            "shell", "logcat", "-d", "-s", "YspLive", "YspMpv"
        )
        $logPath = Join-Path $OutputDir "$($case.Name)-logcat.txt"
        $rawLogs | Set-Content -LiteralPath $logPath -Encoding UTF8
        $logs = @($rawLogs) -join "`n"
        $playbackMatches = @(
            $logs -split "`n" | Where-Object { $_ -match "PlaybackWindow" }
        )
        $playbackLine = (
            $playbackMatches | Select-Object -Last 1
        )

        $tapX = [int]($case.Width * 0.65)
        $tapY = [int]($case.Height * 0.50)
        Invoke-Adb @("shell", "input", "tap", "$tapX", "$tapY") | Out-Null
        Start-Sleep -Milliseconds 900

        $drawerRemotePath = "/sdcard/ysp-display-$($case.Name)-drawer.png"
        $drawerLocalPath = Join-Path $OutputDir "$($case.Name)-drawer.png"
        Invoke-Adb @("shell", "screencap", "-p", $drawerRemotePath) | Out-Null
        Invoke-Adb @("pull", $drawerRemotePath, $drawerLocalPath) | Out-Null

        $layoutLine = (
            $logs -split "`n" |
                Where-Object { $_ -match "ResponsiveLayout" } |
                Select-Object -Last 1
        )
        $results += [pscustomobject]@{
            Case = $case.Name
            PlaybackScreenshot = $playbackLocalPath
            DrawerScreenshot = $drawerLocalPath
            Playback = $playbackLine
            Layout = $layoutLine
        }
        Write-Host "$($case.Name): $playbackLine"
        Write-Host "  $layoutLine"
        Write-Host "  log: $logPath"
    }
} finally {
    if ($null -ne $originalSizeOverride) {
        Invoke-Adb @("shell", "wm", "size", $originalSizeOverride) | Out-Null
    } else {
        Invoke-Adb @("shell", "wm", "size", "reset") | Out-Null
    }
    if ($null -ne $originalDensityOverride) {
        Invoke-Adb @("shell", "wm", "density", $originalDensityOverride) | Out-Null
    } else {
        Invoke-Adb @("shell", "wm", "density", "reset") | Out-Null
    }
    if (-not $KeepAppRunning) {
        Invoke-Adb @("shell", "am", "force-stop", "com.ysp.live") | Out-Null
    }
}

$summaryPath = Join-Path $OutputDir "summary.txt"
$results |
    Format-Table -AutoSize -Wrap |
    Out-String |
    Set-Content -LiteralPath $summaryPath -Encoding UTF8
$results |
    Export-Csv -LiteralPath (Join-Path $OutputDir "summary.csv") `
        -NoTypeInformation -Encoding UTF8
Write-Host "Screenshots and summary: $OutputDir"
Write-Host "Elapsed: $([int]((Get-Date) - $startedAt).TotalSeconds) s"
