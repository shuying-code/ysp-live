<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="YSP Live" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <br />
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="96" alt="YSP Live Icon" />

  <h1>YSP Live</h1>

  <p><b>Android TV · Android スマートフォン · iPhone / iPad · Windows · macOS · Linux ライブ配信クライアント</b><br />
  非表示 WebView で公式認証を実行し、検証済みストリームはネイティブプレイヤーで再生、公式ページ内プレイヤーへ滑らかにフォールバック。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/ysp-live?style=flat-square&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Android" src="https://img.shields.io/badge/Android-6.0%2B-3DDC84?style=flat-square&logo=android&logoColor=white">
    <img alt="iOS" src="https://img.shields.io/badge/iOS-17.0%2B-000000?style=flat-square&logo=apple&logoColor=white">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>主な特長</b></a> ·
    <a href="#architecture"><b>アーキテクチャ</b></a> ·
    <a href="#platforms"><b>対応プラットフォーム</b></a> ·
    <a href="#quick-start"><b>クイックスタート</b></a> ·
    <a href="#features"><b>機能詳細</b></a> ·
    <a href="#verification"><b>検証と制限</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>セキュリティとコンプライアンス</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 最新版をダウンロード</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 バグ報告</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 モジュール構成</a> ·
    <a href="CHANGELOG.md">📜 更新履歴</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目次</kbd></summary>
  <ul>
  <li><a href="#highlights">主な特長</a></li>
  <li><a href="#architecture">アーキテクチャ</a></li>
  <li><a href="#platforms">対応プラットフォーム</a></li>
  <li><a href="#quick-start">クイックスタート</a></li>
  <li><a href="#features">機能詳細</a></li>
  <li><a href="#verification">検証と制限</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">セキュリティとコンプライアンス</a></li>
  <li><a href="#contributors-trends">コントリビューターとトレンド</a></li>
  </ul>
</details>

---

> [!NOTE]
> **実機検証ステータス（2026-11-22 / 2026-11-28）**  
> - **Android**：Redmi K30S Ultra（Android 12 / arm64）にて実機再生・チャンネル切替・EPG・CCTV 代替ページ・ネイティブ libmpv を検証済み。Android TV・Kiosk・4K/8K/HDR/AVS3 および全チャンネルの検証は継続中。  
> - **iOS**：GitHub Actions で未署名 IPA をビルドし、iPhone Air で一部チャンネルを検証済み。  
> - **Windows**：無料 51 チャンネル中 **50/51** で再生確認済み（ネイティブ mpv 4 局 + 公式 WebView2 46 局。CCTV10 は上流の著作権制限により `code=12` を返却）。

> [!IMPORTANT]
> **コンプライアンス声明**  
> 本プロジェクトはプレイヤーと公式ページ間の技術的アダプターのみを提供し、**コンテンツの配信や DRM・課金・会員・地域制限の回避は一切行いません**。また、CCTV / 央視頻 / 各衛星局からの再配布許諾は保有していません。公開配布や商用利用の前に、必要な許諾の取得とサードパーティライセンスの確認を行ってください。

---

<a id="highlights"></a>

## ✨ 主な特長

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 公式認証を偽装しない</h3>
      <p>非表示 WebView で公式ページを読み込み、変更されやすい <code>cKey</code>・<code>signature</code>・<code>token</code>・<code>ysign</code> の認証処理を公式 JavaScript 自身に任せることで、リバースエンジニアリングや固定パラメータの埋め込みを回避します。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 ネイティブ再生 + 公式フォールバック</h3>
      <p>検証済みチャンネルは HLS ストリームを <b>libmpv</b>（Android）/ <b>AVPlayer</b>（iOS）/ <b>mpv</b>（デスクトップ）へ渡し、それ以外は公式ページ内プレイヤーへ自動フォールバックして滑らかさと互換性を両立します。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 シード / 72 無料チャンネル</h3>
      <p>CCTV 40 局・衛星局 24 局・広東荔枝網 18 局・鳳凰秀 3 局のシードを内蔵。VIP を除外した 72 局の無料チャンネルを表示し、当日 EPG（protobuf 解析）と CCTV 代替ルートに対応します。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 マルチプラットフォーム + 10 言語 UI</h3>
      <p>Android スマホ/TV デュアル対応（D-pad リモコンドロワー・オプション Kiosk）、SwiftUI ネイティブ iOS、枠なしデスクトップクライアント（Windows / macOS / Linux）を提供し、UI は 10 言語のシステム設定に自動追従します。</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ アーキテクチャ

**意図的な多言語設計**：プラットフォーム API は Kotlin / Swift、共通ルールと検証は Rust（5-Crate ワークスペース）、ページ内フックはフレームワーク非依存の JavaScript で実装しています。

```mermaid
flowchart TB
    JS["公式ページ JS (assets/auth_bridge.js)"] -->|"JSON ブリッジメッセージ (HLS / 画質 / 状態)"| CORE["crates/ysp-core (共通コア · 検証 / EPG / 状態機械)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / パイプ IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (オーバーレイ UI / EPG ドロワー)"]
    JNI --> AND["Kotlin: Android スマホ / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / デスクトップホスト)"]
    UI --> DESK
    JS -.->|"同一プロトコル"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**認証・再生データフロー**

```mermaid
flowchart LR
    Pick["チャンネル選択"] --> Pause["pid を保存し旧プレイヤーを停止"]
    Pause --> WV["非表示 WebView で公式ページを読込"]
    WV --> XHR["/v1/player/get_live_info を傍受"]
    XHR --> Check["Rust / Kotlin / Swift で HTTPS / host / .m3u8 を検証"]
    Check -->|"ネイティブ検証済み"| Native["libmpv / AVPlayer / mpv で再生"]
    Check -->|"その他または異常ストリーム"| Fallback["公式 WebView プレイヤーへフォールバック"]
```

**主な安全制約**：`cKey`/`token`/`ysign` をハードコードしない、`blob:` をネイティブプレイヤーに渡さない、ネイティブ再生安定後は音声トラックを 1 本のみ保持、ナビゲーション許可リストは `yangshipin.cn`・`cctv.com`・`cctv.cn`・`cntv.cn` とそのサブドメインに限定、完全な再生 URL / token / Cookie はログ・通知・永続ストレージに書き出しません。

<details>
<summary><b>🧩 言語モジュール分担・5-Crate 並列ビルド図・ディレクトリ構成を表示</b></summary>

| 言語 / レイヤー | 主なモジュール | 担当領域 |
|---|---|---|
| **Rust（共通コア）** | `crates/ysp-core` | チャンネルモデル、PID/日付検証、HLS URL 検証、ブリッジ解析、リース、EPG URL、切替遷移状態 |
| **Rust（デスクトップ mpv）** | `crates/ysp-desktop-mpv` | mpv プロセス管理、Win32 JobObject、名前付きパイプ IPC、マスク済みログ |
| **Rust（デスクトップ UI）** | `crates/ysp-desktop-ui` | オーバーレイ操作テンプレート、EPG ドロワー、クリック監視、エラーダイアログ |
| **Rust（デスクトップホスト）** | `crates/ysp-desktop` | 非表示 WebView2（`tao 0.37.3` + `wry 0.57.3`）、初期化スクリプト、IPC、フルスクリーン再生 |
| **Rust（Android JNI）** | `crates/ysp-android-jni` | Kotlin から呼び出す `libysp_core_android.so`（`jni 0.21`）を出力 |
| **Kotlin（Android）** | `android/app/src/main/java` | スマホ/TV 入口、WebView 認証、libmpv サービス、D-pad、EPG、フォアグラウンドサービス、自動起動、Kiosk |
| **Swift（iOS）** | `ios/YspLive` | SwiftUI、非表示 WKWebView、AVPlayer、EPG、バックグラウンド復帰（libmpv 非同梱） |
| **JavaScript（ブリッジ）** | `assets/auth_bridge.js` | XHR/fetch 傍受、HLS 転送、公式メディア停止、切替/代替補助関数（ゼロフレームワーク） |

```mermaid
flowchart BT
    subgraph L0["L0: クロスプラットフォームコア（UI/WebView/JNI なし、約 1 秒で .rmeta 生成）"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: デスクトップ並列レイヤー"]
        MPV["ysp-desktop-mpv (wry/tao 非依存)"]
        UI["ysp-desktop-ui (mpv 非依存)"]
    end

    subgraph L2["L2: ターゲット別成果物（default-members は Android JNI を除外）"]
        DESKTOP["ysp-desktop (bin: ysp-desktop · wry/tao WebView2)"]
        JNI["ysp-android-jni (cdylib: libysp_core_android.so)"]
    end

    CORE --> MPV
    CORE --> UI
    CORE --> DESKTOP
    CORE --> JNI
    MPV --> DESKTOP
    UI --> DESKTOP
```

#### ディレクトリ構成

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 共通コア（DDD 4 層）：チャンネルモデル、ブリッジ規約、URL 検証、EPG、遷移状態と単体テスト
│  ├─ ysp-desktop-mpv/          デスクトップ基盤層：mpv プロセス管理、Win32 JobObject、名前付きパイプ IPC、マスク済みログ
│  ├─ ysp-desktop-ui/           デスクトップ UI 層：オーバーレイテンプレート、EPG ドロワー、クリック監視、エラーダイアログ
│  ├─ ysp-desktop/              Windows デスクトップホスト：非表示 WebView2（tao/wry）認証ブリッジと再生制御
│  └─ ysp-android-jni/          Android JNI ファサード（libysp_core_android.so）
├─ android/                     Kotlin Android スマホ/TV ホスト、standard/kiosk 2 バリアント
├─ ios/                         SwiftUI + WKWebView + AVPlayer ネイティブ入口（XcodeGen 設定・サイドロード手順含む）
├─ assets/                      channels.json と auth_bridge.js
├─ docs/                        設計、言語境界、自動起動、ブリッジ規約、サイズ、テスト、コンプライアンス、フィードバック
├─ scripts/                     ビルド、実行、ネイティブライブラリ取得、表示マトリクステスト、静的検査
├─ .github/workflows/           統合リリースワークフロー（release.yml）
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> `android/app/src/main/jniLibs` 内の `.so` は既定で `.gitignore` 対象です。クローン後は `scripts/fetch-android-natives.ps1` を実行してください。

</details>

---

<a id="platforms"></a>

## 💻 対応プラットフォームと配布物

[最新 Release](https://github.com/shuying-code/ysp-live/releases/latest) からダウンロードできます（`SHA256SUMS.txt` 同梱）：

| プラットフォーム | アーキテクチャ / 入口 | ビルド済み成果物 | ステータス |
|---|---|---|---|
| **Android スマホ / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk`（デバッグ署名） | ✅ スマホ実機確認済み / TV は継続検証中 |
| **Android Kiosk** | `arm64-v8a`（HOME alias 付き） | `ysp-live-android-kiosk-arm64.apk` | 🧪 オプションバリアント |
| **iPhone / iPad** | `arm64`（SwiftUI + AVPlayer） | `ysp-live-ios-unsigned.ipa`（未署名、自己署名サイドロード） | ✅ ビルド可 / iPhone Air で一部検証済み |
| **Windows** | x64（`ysp-desktop`） | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 無料 50/51 チャンネル確認済み |
| **macOS** | Universal（`arm64` + `x86_64`） | `ysp-live-macos-universal.dmg` / `.tar.gz`（ad-hoc） | 🧪 CI 自動パッケージ |
| **Linux** | x64（WebKit2GTK 4.1） | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 CI 自動パッケージ |

> デスクトップ版 `mpv` は任意です。未検出（かつ `YSP_MPV` 未設定）の場合は内蔵の公式 WebView プレイヤーへ自動フォールバックします。異なるデバッグ署名の Android APK は上書きインストールできません。iOS の無料 Apple ID 署名は通常 7 日で期限切れになります（詳細は [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)）。

---

<a id="quick-start"></a>

## 🚀 クイックスタート

- **Android**：対応アーキテクチャの APK をサイドロード。スマホはタップでドロワーを開き、TV は方向キーで一覧表示・上下で切替・右で当日 EPG・左で戻る操作が可能です。
- **デスクトップ**：インストーラーまたは実行ファイルを起動（`--channel CCTV1`、`--pid <pid>`、`--list-channels` 対応）。マウス移動で左ドロワー・ウィンドウ操作・画質メニューを表示、<kbd>Esc</kbd> で格納、<kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> で終了。
- **iOS**：[ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) または Xcode を用いて署名・インストールしてください。

<details>
<summary><b>🛠️ ソースビルドコマンドを表示（Rust / Windows / Android / iOS / macOS / Linux）</b></summary>

**Rust 1.85+**（`edition = "2021"`）が必要です。Android は JDK 17 + SDK/NDK `26.1.10909125`、iOS は macOS + Xcode + XcodeGen が必要です。

```powershell
# 1. Rust コアテストと静的検査
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Windows デスクトップ（任意で YSP_MPV を指定）
$env:YSP_MPV = 'C:\path\to\mpv.exe'
powershell -ExecutionPolicy Bypass -File .\scripts\run-desktop.ps1 -Channel CCTV1 -Visible -RunSeconds 30
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1

# 3. Android（standard / kiosk）
$env:ANDROID_HOME = 'C:\Android\Sdk'
$env:ANDROID_NDK_HOME = 'C:\Android\Sdk\ndk\26.1.10909125'
$env:JAVA_HOME = 'C:\Program Files\Java\jdk-17'
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-android-natives.ps1 -Abi arm64-v8a
powershell -ExecutionPolicy Bypass -File .\scripts\build-android-rust.ps1 -Abi arm64-v8a
Push-Location android
.\gradlew.bat :app:assembleStandardDebug -PyspAbi=arm64-v8a
.\gradlew.bat :app:assembleKioskRelease -PyspAbi=arm64-v8a
Pop-Location
```

```bash
# 4. iOS（XcodeGen）
cd ios && brew install xcodegen && xcodegen generate && open YspLive.xcodeproj

# 5. macOS / Linux デスクトップ（Ubuntu/Debian では事前に GTK3 と WebKit2GTK 4.1 開発パッケージが必要）
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 機能詳細

<details>
<summary><b>全機能一覧・環境変数・ログパス・ブリッジ規約を表示</b></summary>

#### 主な機能

- **マルチソース一覧**：85 シード（CCTV 40・衛星 24・広東荔枝網 18・鳳凰秀 3）を内蔵し、VIP/有料枠を除いた 72 局を表示。
- **Android 2 形態**：スマホは `LAUNCHER` + `TextureView`、TV は `LEANBACK_LAUNCHER` + `SurfaceView`。D-pad 操作と 5 秒自動格納に対応。
- **当日 EPG & CCTV 代替ルート**：protobuf をネイティブ解析・キャッシュ。主要 CCTV は 10 秒未開始または失敗時に CCTV Web ライブページへ切替可能。
- **バックグラウンド再生**：Android は `mediaPlayback` フォアグラウンドサービス + メディア通知、iOS はバックグラウンド音声モード、`kiosk` バリアントは HOME activity-alias を追加。
- **多言語 UI**：Android / iOS は 10 言語のシステム言語に追従（Android 13+ ではアプリ別言語に対応）。
- **Windows 操作と方針**：マウス移動で左ドロワー・右上ウィンドウボタン・右下画質メニューを表示。切替時フルスクリーン遷移画面、ウィンドウ移動へのリアルタイム追従、ネイティブ mpv 4 局 + 公式 WebView2 46 局。

#### 主な環境変数とログパス

| 変数 | 対象 | 説明 |
|---|---|---|
| `YSP_MPV` | Windows デスクトップ | `mpv.exe` の絶対パスを指定（設定時は自動検索を停止） |
| `LOCALAPPDATA` / `HOME` | デスクトップログ | Windows：`%LOCALAPPDATA%\ysp-live\ysp-live.log` / macOS・Linux：`$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | ローカルビルド | `%LOCALAPPDATA%\ysp-live\cargo-target` を推奨 |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android ビルド | Android SDK、NDK（`26.1.10909125`）、JDK 17 のパス |

Android / iOS では再生 URL をプロセスメモリ内のみに保持し、SharedPreferences・通知・クラッシュレポートへは書き込みません。

#### ブリッジプロトコル（`assets/auth_bridge.js`）

| 方向 | メッセージ / 関数 | 説明 |
|---|---|---|
| ページ → ホスト | `bridge_ready` | 注入スクリプト準備完了 |
| ページ → ホスト | `live_info` | 取得した `playurl`（HTTPS `.m3u8`）、`defn`、`livepid`、`formats`、`backupurls` |
| ページ → ホスト | `playing` / `buffering` / `video_progress` | 解像度・バッファ状態・iOS の 2 秒ハートビート |
| ページ → ホスト | `playback_error` / `error` | 再生エラーやページエラー通知（認証ヘッダーや完全 URL は除外） |
| ホスト → ページ | `window.__yspApplyLiveQuality(fn)` | 画質切替を要求 |
| ホスト → ページ | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | 公式 `backurl_list` 代替 CDN の再生開始・停止 |

詳細は [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) を参照してください。

</details>

---

<a id="verification"></a>

## 🧪 検証と制限

<details>
<summary><b>検証済み範囲・現在の制限・サイズ参考値を表示</b></summary>

- **Android**：Redmi K30S Ultra（`M2007J3SC`、Android 12、arm64）で CCTV1/CCTV5・北京衛視・江蘇衛視の公式再生、CCTV1 代替ページ、天津衛視の libmpv MediaCodec ハードウェアデコードを検証済み。13 パターンの模擬ビューポートで表示マトリクスを確認済み。
- **iOS**：Actions で未署名 IPA を構築し、Sideloadly 経由で iPhone Air 上の一部チャンネルを 120 秒間再検証済み。
- **Windows**：無料 51 チャンネル中 50 局が再生可能（公式 WebView2 46 + ネイティブ mpv 4）。CCTV10 は著作権制限により `code=12`。
- **現在の制限**：Android のネイティブ許可リストは現在天津衛視のみ。一部の上流 TS/H.264 ストリームはデスクトップのソフトデコードでブロックノイズが発生し公式プレイヤーへフォールバック。Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` は追加検証が必要。iOS の CCTV 代替 Web ページは既定で無効。

| 成果物（2026-11-19 arm64） | バイト数 | 目安 |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32.1 / 31.6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32.1 MB |
| `standard` arm64 AAB | 15,203,349 | 15.2 MB |
| `standard` universal debug（arm64 + x86_64） | 68,120,196 | 68.1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 MB |

</details>

---

<a id="faq"></a>

## ❓ よくある質問

<details>
<summary><b>なぜパケットを解析して <code>cKey</code> / <code>token</code> を固定化しないのですか？</b></summary>
公式の認証パラメータは頻繁に変更され、風控（アンチボット判定）も存在します。非表示 WebView 上で公式 JS に処理させる方が安定しており、署名偽装をしない設計境界も守れます。
</details>

<details>
<summary><b>なぜ CCTV10 が再生できませんか？</b></summary>
公式 API が `code=12`（「著作権者の要請によりライブ配信を一時停止中」）を返すためで、クライアントの不具合ではありません。
</details>

<details>
<summary><b>なぜ Android デバッグ署名 APK は上書きインストールできませんか？</b></summary>
異なるデバッグ証明書同士は署名が互換ではありません。旧アプリをアンインストールしてから再インストールするか、配布時は独自のリリース署名を設定してください。
</details>

<details>
<summary><b>iOS 未署名 IPA のインストール方法と Windows で mpv が見つからない場合は？</b></summary>
iOS は Sideloadly / AltStore / Xcode で自己署名して導入してください（詳細は [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)）。Windows は mpv を `PATH` に追加するか `YSP_MPV` を指定できます。未導入でも公式 WebView プレイヤーへ自動フォールバックします。
</details>

---

<a id="compliance"></a>

## 🔐 セキュリティとコンプライアンス

- DRM 復号、課金回避、広告除去、地域制限回避、署名偽装は実装しません。完全な URL・token・Cookie は保存もログ出力も行いません。
- Android APK 同梱の libmpv/FFmpeg は GPL-3.0-or-later ビルドです（配布時はライセンス義務の遵守が必要です）。iOS パッケージには libmpv を含みません。
- コンテンツの再配布許諾は保有していません。商用配布前に必要な許諾取得と mpv/FFmpeg のライセンス・特許確認を行ってください。詳細は [docs/COMPLIANCE.md](docs/COMPLIANCE.md) および [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md)。

<details>
<summary><b>📚 ドキュメント一覧を表示</b></summary>

| ファイル | 内容 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 言語・モジュール選定 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | アーキテクチャと実行境界 |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 実行計画 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 自動起動と優先度制御 |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | ブリッジプロトコル仕様 |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | パッケージサイズ比較 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | テスト計画 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | コンプライアンスとコンテンツ許諾 |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 実現性・プラットフォーム選定・サイズ方針 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv 実装とサイズ |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | サードパーティライセンスと配布境界 |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | iOS ビルド・Windows サイドロードガイド |

</details>

---

<a id="community"></a>

## 🤝 コントリビュートとフィードバック

投稿前に [フィードバックガイド](docs/FEEDBACK.md) を読み、完全な HLS URL・token・Cookie・Apple ID・端末識別子を取り除いてください。

- 🐞 [バグ / 再生問題](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [機能提案](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [質問](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [脆弱性の非公開報告](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [更新履歴](CHANGELOG.md) · 🤝 [コントリビュートガイド](CONTRIBUTING.md) · 🔐 [セキュリティポリシー](SECURITY.md) · ⚖️ [行動規範](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 コントリビューターとトレンド

<a href="https://github.com/shuying-code/ysp-live/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/ysp-live" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/ysp-live&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/ysp-live&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/ysp-live&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/ysp-live&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ <b>YSP Live</b> が役に立ったら、ぜひ Star で開発を応援してください！</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">他のオープンソース (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ トップへ戻る</a>)</p>
