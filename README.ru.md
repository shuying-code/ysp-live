# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Клиент прямых трансляций для Android TV · Android · iPhone / iPad · Windows</b><br>
  Скрытый WebView выполняет официальную аутентификацию, нативные плееры воспроизводят проверенные потоки, а официальный веб-плеер служит резервом.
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

> **Уведомление о соответствии**: проект обеспечивает только техническую интеграцию между плеерами и официальными страницами, не обходит DRM/платный доступ и не предоставляет прав на распространение контента.

---

## Почему ysp-live

- **Без подделки аутентификации**: официальный JS в скрытом WebView сам генерирует `cKey`, `signature`, `token`, `ysign`.
- **Нативное воспроизведение + резерв**: libmpv / AVPlayer / mpv для проверенных каналов и официальный плеер для остальных.
- **Четкие границы языков**: Kotlin / Swift (платформа), Rust 5-crate workspace (общая логика), JS (перехват).
- **Минимум чувствительных данных**: полные URL, token и Cookie не логируются и не сохраняются.

---

## Возможности и платформы

- 64 канала (51 бесплатный после фильтрации VIP), EPG на сегодня, D-pad, фоновое воспроизведение, 10 языков UI.
- **Android** (✅ Redmi K30S Ultra), **Android TV** (🧪), **Android Kiosk** (🧪), **iPhone / iPad** (✅ CI / iPhone Air), **Windows x64** (🧪 50/51 каналов, CCTV10 ограничен правообладателем `code=12`).

---

## Архитектура и структура

**5-Crate Cargo Workspace & DDD (4 слоя)**: `ysp-core`, `ysp-desktop-mpv`, `ysp-desktop-ui`, `ysp-desktop`, `ysp-android-jni`, а также `android/`, `ios/`, `assets/`, `docs/`, `scripts/`, `.github/workflows/release.yml`.

### Зачем делить на Crate — параллельная сборка Cargo Workspace

Единица параллелизма и инкрементального кэша в Cargo — это **Crate** (а не отдельные `.rs`-файлы). В одном Crate фронтенд-проверки идут в один поток, и любая правка пересобирает весь Crate целиком. В широком плоском DAG **Cargo Workspace** нижележащие Crate начинают собираться параллельно сразу после генерации метаданных `.rmeta` вышележащих (не дожидаясь кодогенерации LLVM). В сочетании с `default-members`, `[target.'cfg(...)'.dependencies]` и многоуровневыми профилями (`[profile.dev]` с `debug = "line-tables-only"` и `opt-level = 1` для зависимостей, `[profile.release-fast]` и `[profile.release]` с `lto = "thin"` / thin LTO) это даёт максимальную отдачу по скорости сборки.

В прежней 3-Crate схеме ~81% Rust-кода находилось внутри `ysp-desktop` (`webview_bridge.rs` на 62 КБ связывал `mpv` IPC, Win32-оверлей UI и `wry`/`tao` WebView2), а отсутствие `default-members` заставляло десктопные сборки впустую компилировать Android `cdylib` `ysp-android-jni`. Текущее разделение на 5 Crate (`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`):

```mermaid
flowchart BT
    subgraph L0["L0: Кроссплатформенное ядро (ноль UI/WebView/JNI, ~1 с .rmeta)"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: Двухпоточный ортогональный параллельный слой десктопа"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC (ноль wry/tao)"]
        UI["ysp-desktop-ui<br/>панель / программа / контролы / click-through (ноль mpv)"]
    end

    subgraph L2["L2: Целевые артефакты (default-members пропускает Android JNI)"]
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

| Слой / Crate | Изолированные тяжёлые зависимости / граница развязки | Прямой эффект |
|---|---|---|
| `crates/ysp-core` | Общий список каналов, парсинг EPG, протокол моста, валидация URL и машина состояний переключения `transition.rs`; ноль UI / WebView / JNI | Генерирует `.rmeta` за ~1 с и обслуживает десктоп и Android |
| `crates/ysp-desktop-mpv` | Изолирует жизненный цикл `mpv`, Win32 JobObject, JSON IPC по named pipe и санитизированные логи; ноль `wry` / `tao` / `ureq` | Собирается параллельно с `ysp-desktop-ui` |
| `crates/ysp-desktop-ui` | Изолирует оверлей-контролы, панель каналов, EPG, click-through и диалоги ошибок; ноль зависимостей `mpv` | Собирается параллельно с `ysp-desktop-mpv` |
| `crates/ysp-desktop` (bin: `ysp-desktop`) | Тонкий скрытый WebView2-хост (`tao` / `wry`), координирующий `ysp-desktop-mpv` и `ysp-desktop-ui` | Минимизирует тяжёлый WebView2-хост и ускоряет линковку |
| `crates/ysp-android-jni` (cdylib: `ysp_core_android` → `libysp_core_android.so`) | Отдельный JNI-фасад Android `NativeCore` (`cdylib`) | Пропускается при десктопных сборках через `default-members` с полной совместимостью `build-android-rust.ps1`, `build-desktop.ps1`, `check.ps1` и Gradle |

**Преимущества инкрементальной и кроссплатформенной сборки**:
- Правки оверлей-UI (`ysp-desktop-ui`) не перекомпилируют `mpv` IPC и привязки WebView2.
- `cargo test -p ysp-core` / `cargo test -p ysp-desktop-mpv` выполняются в headless-режиме за ~1 с.
- Десктопный `default-members` пропускает сборку Android JNI `cdylib` (`ysp-android-jni`).

---

## Сборка и релизы

```powershell
cargo test -p ysp-core
cargo build --release -p ysp-desktop
```

- **Releases**: <https://github.com/shuying-code/ysp-live/releases/latest> (`ysp-live-android-arm64.apk`, `ysp-live-android-armv7.apk`, `ysp-live-ios-unsigned.ipa`, `SHA256SUMS.txt`).
- **Единый workflow**: `.github/workflows/release.yml` (`Release Build`).
- Переменные окружения: `YSP_MPV`, `LOCALAPPDATA`/`HOME`, `CARGO_TARGET_DIR`, `ANDROID_HOME`/`ANDROID_NDK_HOME`/`JAVA_HOME`.
- Логи Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log`.
- Протокол моста: [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

---

## FAQ / Обратная связь / Обновления

- Установка IPA на iOS: [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).
- Отзывы: [docs/FEEDBACK.md](docs/FEEDBACK.md), уязвимости: [SECURITY.md](SECURITY.md).
- **5-Crate архитектура (v0.2.0)**, единый `release.yml`, комментарии на китайском во всех файлах Rust, README на 10 языках. См. [CHANGELOG.md](CHANGELOG.md).

---

## Документация

| Файл | Описание |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Языки и модули |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Архитектура |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | План выполнения |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Автозапуск Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Протокол моста |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Размеры пакетов |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | План тестирования |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Руководство по отзывам |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Соответствие |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Оценка реализуемости |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | libmpv для Android |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Сторонние лицензии |
| [ios/README.md](ios/README.md) | Сборка iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloadly на Windows |
| [CHANGELOG.md](CHANGELOG.md) | Журнал изменений |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Участие |
| [SECURITY.md](SECURITY.md) | Безопасность |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Кодекс поведения |

---

## Лицензия

Код: [MIT License](LICENSE). Подробности: [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) и [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

© 2026 shuying-code
