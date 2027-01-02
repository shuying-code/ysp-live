# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Android TV · Android スマホ · iPhone / iPad · Windows ライブクライアント</b><br>
  非表示 WebView で公式認証を実行し、検証済みストリームはネイティブプレイヤーで再生、その他は公式プレイヤーへフォールバック。
</p>

<p align="center">
  <img alt="Release Build" src="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Android%20%7C%20iOS%20%7C%20Windows-2f6fed">
  <img alt="Android" src="https://img.shields.io/badge/Android-6.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="iOS" src="https://img.shields.io/badge/iOS-17.0%2B-000000?logo=apple&logoColor=white">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/ysp-live/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/ysp-live?color=blue"></a>
</p>

> **コンプライアンス声明**：本プロジェクトはプレイヤーと公式ページ間の技術的アダプテーションのみを提供し、DRM 回避やコンテンツ再配布の権利は含みません。

---

## ysp-live を選ぶ理由

- **公式認証を偽装しない**：非表示 WebView で公式 JS に `cKey` / `signature` / `token` / `ysign` を処理させます。
- **ネイティブ再生 + 公式フォールバック**：libmpv / AVPlayer / mpv と公式ページ再生を適切に使い分けます。
- **明確な多言語設計**：プラットフォーム API は Kotlin / Swift、共通ロジックは Rust（5-crate 構成）、ページ内橋渡しは JS。
- **最小限のデータ保持**：再生 URL・token・Cookie はログ出力・永続化しません。

---

## 機能

- 64 チャンネルシード（VIP 除外後 51 無料チャンネル）。
- Android スマホ（`TextureView`）/ TV（`SurfaceView` + D-pad）、当日 EPG、バックグラウンド再生、`kiosk` バリアント。
- iOS SwiftUI + WKWebView + AVPlayer（libmpv 同梱なし）。
- Windows WebView2 + mpv（50/51 無料チャンネル動作確認済、CCTV10 は上流 `code=12` 著作権制限）。
- 10 言語のシステム言語追従 UI。

---

## 技術スタックとアーキテクチャ

**5-Crate 並列 Cargo Workspace & DDD 4層アーキテクチャ**：`ysp-core`、`ysp-desktop-mpv`、`ysp-desktop-ui`、`ysp-desktop`、`ysp-android-jni`、および `android/`（Kotlin）、`ios/`（Swift）、`assets/auth_bridge.js`。

### なぜ Crate 単位で分割するのか —— Cargo Workspace マルチ Crate 並列ビルド

Cargo の並列実行とインクリメンタルキャッシュの単位は **Crate**（個別の `.rs` ファイルではない）です。単一 Crate ではフロントエンド解析がシングルスレッドで走り、1 箇所の編集で Crate 全体が再ビルドされます。広くフラットな DAG の **Cargo Workspace** に分割すると、上流 Crate が `.rmeta` メタデータを出力した時点で（LLVM コード生成の完了を待たずに）下流 Crate を並列コンパイルできます。さらに `default-members`、`[target.'cfg(...)'.dependencies]`、および段階的プロファイル（`[profile.dev]` の `debug = "line-tables-only"` と依存 `opt-level = 1`、`[profile.release-fast]`、`[profile.release]` の `lto = "thin"` / thin LTO）を組み合わせることで、最も高い投資対効果でビルド時間を短縮できます。

旧 3-Crate 構成では Rust コードの約 81% が `ysp-desktop` に集中し（62 KB の `webview_bridge.rs` が `mpv` IPC・Win32 オーバーレイ UI・`wry`/`tao` WebView2 を密結合）、`default-members` 未設定のためデスクトップビルドでも Android 用 `ysp-android-jni` `cdylib` を無駄にコンパイルしていました。現行の 5-Crate 構成（`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`）：

```mermaid
flowchart BT
    subgraph L0["L0: クロスプラットフォームコア（UI/WebView/JNI ゼロ・約 1s で .rmeta）"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: デスクトップ二軌直交並列レイヤー"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC（wry/tao ゼロ）"]
        UI["ysp-desktop-ui<br/>ドロワー / 番組表 / コントロール / クリックスルー（mpv ゼロ）"]
    end

    subgraph L2["L2: ターゲット別成果物（default-members で Android JNI をスキップ）"]
        DESKTOP["ysp-desktop<br/>bin: ysp-desktop · wry/tao WebView2"]
        JNI["ysp-android-jni<br/>cdylib: libysp_core_android.so"]
    end

    CORE --> MPV
    CORE --> UI
    CORE --> DESKTOP
    CORE --> JNI
    MPV --> DESKTOP
    UI --> DESKTOP
```

| レイヤー / Crate | 分離された重い依存 / 疎結合境界 | 直接的な効果 |
|---|---|---|
| `crates/ysp-core` | チャンネル種データ、EPG 解析、ブリッジ規約・URL 検証、および切替状態機械 `transition.rs` を集約（UI / WebView / JNI 依存ゼロ） | 約 1 秒で `.rmeta` を出力し、デスクトップと Android の両方を駆動 |
| `crates/ysp-desktop-mpv` | `mpv` プロセス管理、Win32 JobObject、名前付きパイプ JSON IPC、サニタイズ済みログを分離（`wry` / `tao` / `ureq` ゼロ） | `ysp-desktop-ui` と並列コンパイル可能 |
| `crates/ysp-desktop-ui` | オーバーレイ UI、チャンネルドロワー、EPG ガイド、クリックスルー・エラーダイアログを分離（`mpv` 依存ゼロ） | `ysp-desktop-mpv` と並列コンパイル可能 |
| `crates/ysp-desktop`（bin: `ysp-desktop`） | 薄い隠し WebView2（`tao` / `wry`）認証ブリッジホストとして `ysp-desktop-mpv` と `ysp-desktop-ui` を調停 | 重い WebView2 ホストを軽量化し再リンクを高速化 |
| `crates/ysp-android-jni`（cdylib: `ysp_core_android` → `libysp_core_android.so`） | 独立した Android `NativeCore` JNI ファサード `cdylib` | 通常のデスクトップビルドでは `default-members` でスキップしつつ、`build-android-rust.ps1`、`build-desktop.ps1`、`check.ps1`、Gradle を変更なしで維持 |

**インクリメンタル / クロスプラットフォームの利点**：
- オーバーレイ UI（`ysp-desktop-ui`）を編集しても `mpv` IPC や WebView2 バインディングは再コンパイルされません。
- `cargo test -p ysp-core` / `cargo test -p ysp-desktop-mpv` はヘッドレス環境で約 1 秒で完了します。
- デスクトップ側の `default-members` により Android JNI `cdylib`（`ysp-android-jni`）のコンパイルがスキップされます。

---

## 対応プラットフォーム

| プラットフォーム | エントリー | バックエンド | 状態 |
|---|---|---|---|
| Android スマホ | `PhoneMainActivity` | WebView + libmpv / 公式 | ✅ Redmi K30S Ultra 検証済 |
| Android TV | `TvMainActivity` | WebView + libmpv / 公式 | 🧪 ビルド済・実機検証待ち |
| Android Kiosk | `kiosk` | Android と同様 | 🧪 オプション |
| iPhone / iPad | SwiftUI + WKWebView | AVPlayer / 公式 | ✅ CI ビルド済・一部検証済 |
| Windows x64 | `ysp-desktop` | WebView2 + mpv | 🧪 50/51 チャンネル検証済 |

---

## ビルド・配布

**Rust 1.85+**（`edition = "2021"`）。

```powershell
cargo test -p ysp-core
cargo build --release -p ysp-desktop
```

- **Releases**：<https://github.com/shuying-code/ysp-live/releases/latest>（`ysp-live-android-arm64.apk`、`ysp-live-android-armv7.apk`、`ysp-live-ios-unsigned.ipa`、`SHA256SUMS.txt`）
- **統一ワークフロー**：`.github/workflows/release.yml`（`Release Build`）で自動インクリメント `vXX.XX.XX` タグと各プラットフォーム成果物を生成。

---

## 設定・データディレクトリ・ブリッジ

- 環境変数：`YSP_MPV`、`LOCALAPPDATA` / `HOME`、`CARGO_TARGET_DIR`、`ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME`。
- Windows ログ：`%LOCALAPPDATA%\ysp-live\ysp-live.log`（ホスト名と結果のみ）。
- ブリッジメッセージ：`bridge_ready`、`live_info`、`playing`、`buffering`、`video_progress`、`playback_error`、`error` → [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md)。

---

## プロジェクト構成

```text
ysp-live/
├─ crates/ (ysp-core / ysp-desktop-mpv / ysp-desktop-ui / ysp-desktop / ysp-android-jni)
├─ android/   ios/   assets/   docs/   scripts/
├─ .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## 検証・FAQ・フィードバック

- iOS 未署名 IPA のインストール手順：[ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。
- フィードバック：[docs/FEEDBACK.md](docs/FEEDBACK.md)、セキュリティ報告：[SECURITY.md](SECURITY.md)。

---

## 更新概要

- **5-Crate 並列アーキテクチャ（v0.2.0）**、`.github/workflows/release.yml` 統合、全 Rust ソースの中国語行コメント追加、10 言語 README。詳細：[CHANGELOG.md](CHANGELOG.md)。

---

## ドキュメント

| ファイル | 内容 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 言語とモジュール境界 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | アーキテクチャ |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 実行計画 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 自動起動 |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | ブリッジプロトコル |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | パッケージサイズ比較 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | テスト計画 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | コンプライアンス |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 実現性検討 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | サードパーティライセンス |
| [ios/README.md](ios/README.md) | iOS ビルド |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows サイドロード |
| [CHANGELOG.md](CHANGELOG.md) | 変更履歴 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | コントリビュート |
| [SECURITY.md](SECURITY.md) | セキュリティ |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行動規範 |

---

## ライセンス

コード：[MIT License](LICENSE)。詳細：[docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) / [docs/COMPLIANCE.md](docs/COMPLIANCE.md)。

© 2026 shuying-code
