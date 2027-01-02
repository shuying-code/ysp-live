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

  <p><b>Клиент прямых трансляций для Android TV · Android · iPhone / iPad · Windows · macOS · Linux</b><br />
  Скрытый WebView выполняет официальную аутентификацию, нативный плеер воспроизводит проверенные потоки, а встроенный официальный плеер служит плавным резервом.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>Ключевые плюсы</b></a> ·
    <a href="#architecture"><b>Архитектура</b></a> ·
    <a href="#platforms"><b>Платформы и сборки</b></a> ·
    <a href="#quick-start"><b>Быстрый старт</b></a> ·
    <a href="#features"><b>Возможности</b></a> ·
    <a href="#verification"><b>Проверки и ограничения</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>Безопасность и соответствие</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 Скачать последнюю версию</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 Сообщить о проблеме</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 Выбор модулей</a> ·
    <a href="CHANGELOG.md">📜 История изменений</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Содержание</kbd></summary>
  <ul>
  <li><a href="#highlights">Ключевые плюсы</a></li>
  <li><a href="#architecture">Архитектура</a></li>
  <li><a href="#platforms">Платформы и сборки</a></li>
  <li><a href="#quick-start">Быстрый старт</a></li>
  <li><a href="#features">Возможности</a></li>
  <li><a href="#verification">Проверки и ограничения</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">Безопасность и соответствие</a></li>
  <li><a href="#contributors-trends">Участники и динамика</a></li>
  </ul>
</details>

---

> [!NOTE]
> **Статус тестирования (2026-11-22 / 2026-11-28)**  
> - **Android**: на Redmi K30S Ultra (Android 12 / arm64) проверены воспроизведение, переключение каналов, EPG, резервные страницы CCTV и нативный libmpv. Android TV, Kiosk, 4K/8K/HDR/AVS3 и все каналы требуют дополнительного тестирования.  
> - **iOS**: GitHub Actions собирает неподписанный IPA; выборочная проверка каналов выполнена на iPhone Air.  
> - **Windows**: **50/51** бесплатных каналов успешно работают (4 через нативный mpv + 46 через официальный WebView2; CCTV10 возвращает `code=12` из-за правовых ограничений на стороне источника).

> [!IMPORTANT]
> **Заявление о соответствии**  
> Проект реализует только техническую прослойку между плеером и официальными страницами: он **не предоставляет источники контента и не обходит DRM, платную подписку, членство или географические ограничения**. Прав на ретрансляцию CCTV, Yangshipin или региональных каналов у проекта нет. Перед публичным распространением или коммерческим использованием получите разрешения и проверьте лицензии сторонних компонентов.

---

<a id="highlights"></a>

## ✨ Ключевые плюсы

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 Без подделки официальной авторизации</h3>
      <p>Скрытый WebView открывает официальные страницы Yangshipin, позволяя официальному JavaScript самостоятельно выполнять изменчивую логику <code>cKey</code>, <code>signature</code>, <code>token</code> и <code>ysign</code> без реверс-инжиниринга и жёстко зашитых параметров.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 Нативный плеер + официальный резерв</h3>
      <p>Проверенные каналы передают HLS-поток в <b>libmpv</b> (Android) / <b>AVPlayer</b> (iOS) / <b>mpv</b> (ПК), а остальные плавно переключаются на официальный веб-плеер для баланса скорости и совместимости.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 каналов в базе / 72 бесплатных</h3>
      <p>Встроено 40 каналов CCTV, 24 спутниковых, 18 Guangdong Litchi TV и 3 Phoenix Show. После фильтрации VIP доступны 72 бесплатных канала, EPG на текущий день (разбор protobuf) и резервные маршруты CCTV.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 Кроссплатформенность + 10 языков UI</h3>
      <p>Два режима Android для телефона и ТВ (D-pad меню, опциональный Kiosk), нативный SwiftUI для iOS и безрамочный клиент для Windows / macOS / Linux с автоматическим выбором одного из 10 системных языков.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Архитектура

**Осознанно многоязычная архитектура**: платформенные API вынесены в Kotlin / Swift, общие правила и валидация — в Rust (воркспейс из 5 крейтов), а перехват внутри страницы — в чистый JavaScript без фреймворков.

```mermaid
flowchart TB
    JS["JS официальной страницы (assets/auth_bridge.js)"] -->|"JSON-сообщения моста (HLS / качество / статус)"| CORE["crates/ysp-core (Общее ядро · проверки / EPG / автомат)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / Pipe IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (Оверлей / панель EPG)"]
    JNI --> AND["Kotlin: Android телефон / ТВ (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / десктоп-хост)"]
    UI --> DESK
    JS -.->|"Тот же протокол"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**Поток авторизации и воспроизведения**

```mermaid
flowchart LR
    Pick["Выбор канала"] --> Pause["Сохранение pid и пауза старого плеера"]
    Pause --> WV["Скрытый WebView открывает страницу"]
    WV --> XHR["Перехват /v1/player/get_live_info"]
    XHR --> Check["Проверка HTTPS / host / .m3u8 (Rust / Kotlin / Swift)"]
    Check -->|"Проверенный нативный канал"| Native["Нативный libmpv / AVPlayer / mpv"]
    Check -->|"Прочие или проблемные потоки"| Fallback["Резерв: официальный WebView-плеер"]
```

**Ключевые ограничения безопасности**: не хардкодить `cKey`/`token`/`ysign`; не передавать `blob:` нативным плеерам; после стабилизации нативного воспроизведения оставлять только одну аудиодорожку; белый список навигации ограничен доменами `yangshipin.cn`, `cctv.com`, `cctv.cn`, `cntv.cn` и их поддоменами; полные URL потоков, токены и cookie не пишутся в логи, уведомления и постоянное хранилище.

<details>
<summary><b>🧩 Разделение модулей, граф параллельной сборки 5 крейтов и структура каталогов</b></summary>

| Язык / слой | Основной модуль | Ответственность |
|---|---|---|
| **Rust (ядро)** | `crates/ysp-core` | Модель каналов, валидация PID/дат и HLS URL, разбор моста, аренда, EPG URL, переходы между каналами |
| **Rust (mpv для ПК)** | `crates/ysp-desktop-mpv` | Жизненный цикл процесса mpv, Win32 JobObject, IPC через именованные каналы, редактируемые логи |
| **Rust (UI для ПК)** | `crates/ysp-desktop-ui` | Шаблоны оверлея, панель EPG, отслеживание кликов и диалоги ошибок |
| **Rust (хост ПК)** | `crates/ysp-desktop` | Скрытый WebView2 (`tao 0.37.3` + `wry 0.57.3`), скрипты инициализации, IPC и полноэкранное воспроизведение |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Экспорт `libysp_core_android.so` (`jni 0.21`) для вызова из Kotlin |
| **Kotlin (Android)** | `android/app/src/main/java` | Входы телефон/ТВ, авторизация WebView, сервис libmpv, D-pad, EPG, foreground service, автозапуск, Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, скрытый WKWebView, AVPlayer, EPG, восстановление из фона (без libmpv) |
| **JavaScript (мост)** | `assets/auth_bridge.js` | Перехват XHR/fetch, передача HLS, пауза официального медиа, переключение/резерв (без фреймворков) |

```mermaid
flowchart BT
    subgraph L0["L0: Кроссплатформенное ядро (без UI/WebView/JNI, ~1с .rmeta)"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: Параллельные слои десктопа"]
        MPV["ysp-desktop-mpv (без wry/tao)"]
        UI["ysp-desktop-ui (без mpv)"]
    end

    subgraph L2["L2: Целевые артефакты (default-members пропускает Android JNI)"]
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

#### Структура каталогов

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 Общее ядро (4-слойный DDD): каналы, протокол моста, проверка URL, EPG, переходы, тесты
│  ├─ ysp-desktop-mpv/          Инфраструктура ПК: управление mpv, Win32 JobObject, IPC, обезличенные логи
│  ├─ ysp-desktop-ui/           Интерфейс ПК: шаблоны оверлея, панель EPG, мониторинг кликов, диалоги ошибок
│  ├─ ysp-desktop/              Хост Windows: скрытый WebView2 (tao/wry), мост авторизации и оркестрация
│  └─ ysp-android-jni/          JNI-фасад для Android (libysp_core_android.so)
├─ android/                     Хост Kotlin для Android (телефон/ТВ), варианты standard/kiosk
├─ ios/                         Нативный клиент SwiftUI + WKWebView + AVPlayer (XcodeGen и инструкции по sideload)
├─ assets/                      channels.json и auth_bridge.js
├─ docs/                        Архитектура, границы языков, автозапуск, мост, размеры, тесты, соответствие, отзывы
├─ scripts/                     Скрипты сборки, запуска, загрузки нативных библиотек, тестов матрицы и проверок
├─ .github/workflows/           Единый релизный рабочий процесс (release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> Файлы `.so` в `android/app/src/main/jniLibs` игнорируются `.gitignore`; после клонирования запустите `scripts/fetch-android-natives.ps1`.

</details>

---

<a id="platforms"></a>

## 💻 Поддерживаемые платформы и сборки

Загрузить можно из [последнего релиза](https://github.com/shuying-code/ysp-live/releases/latest) (в комплекте `SHA256SUMS.txt`):

| Платформа | Архитектура / вход | Готовые артефакты | Статус |
|---|---|---|---|
| **Android телефон / ТВ** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk` (отладочная подпись) | ✅ Проверено на телефоне; матрица ТВ ожидается |
| **Android Kiosk** | `arm64-v8a` (с HOME alias) | `ysp-live-android-kiosk-arm64.apk` | 🧪 Опциональный вариант |
| **iPhone / iPad** | `arm64` (SwiftUI + AVPlayer) | `ysp-live-ios-unsigned.ipa` (не подписан, требуется sideload) | ✅ Собирается; частично проверен на iPhone Air |
| **Windows** | x64 (`ysp-desktop`) | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 бесплатных каналов работают |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` (ad-hoc) | 🧪 Автоматическая сборка CI |
| **Linux** | x64 (WebKit2GTK 4.1) | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 Автоматическая сборка CI |

> На ПК `mpv` необязателен: если он не найден (и не задан `YSP_MPV`), включается встроенный официальный WebView-плеер. Android APK с разными отладочными сертификатами не устанавливаются поверх друг друга; подпись бесплатным Apple ID обычно действует 7 дней (подробнее см. [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)).

---

<a id="quick-start"></a>

## 🚀 Быстрый старт

- **Android**: установите APK нужной архитектуры через sideload. На телефоне касание открывает список каналов; на ТВ используйте стрелки пульта для списка, вверх/вниз для переключения, вправо для EPG и влево для возврата.
- **ПК**: запустите установщик или бинарник (поддерживаются `--channel CCTV1`, `--pid <pid>`, `--list-channels`). Движение мыши открывает левую панель, управление окном и меню качества; <kbd>Esc</kbd> скрывает, <kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> завершает работу.
- **iOS**: следуйте [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) или подпишите и установите через Xcode.

<details>
<summary><b>🛠️ Команды сборки из исходников (Rust / Windows / Android / iOS / macOS / Linux)</b></summary>

Требуется **Rust 1.85+** (`edition = "2021"`). Для Android нужны JDK 17 + SDK/NDK `26.1.10909125`; для iOS — macOS + Xcode + XcodeGen.

```powershell
# 1. Тесты ядра Rust и статические проверки
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Windows десктоп (опционально YSP_MPV)
$env:YSP_MPV = 'C:\path\to\mpv.exe'
powershell -ExecutionPolicy Bypass -File .\scripts\run-desktop.ps1 -Channel CCTV1 -Visible -RunSeconds 30
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1

# 3. Android (standard / kiosk)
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
# 4. iOS (XcodeGen)
cd ios && brew install xcodegen && xcodegen generate && open YspLive.xcodeproj

# 5. macOS / Linux (на Ubuntu/Debian предварительно установите dev-пакеты GTK3 и WebKit2GTK 4.1)
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 Возможности

<details>
<summary><b>Полный список функций, переменные окружения, логи и протокол моста</b></summary>

#### Основные функции

- **Мультиисточник каналов**: 85 записей в базе (40 CCTV, 24 спутниковых, 18 Guangdong Litchi TV, 3 Phoenix Show); после фильтрации VIP отображаются 72 бесплатных канала.
- **Два режима Android**: телефон `LAUNCHER` + `TextureView`, ТВ `LEANBACK_LAUNCHER` + `SurfaceView`; управление D-pad и автоскрытие через 5 секунд.
- **EPG на сегодня и резерв CCTV**: нативный разбор protobuf и кэширование; для основных каналов CCTV при сбое за 10 секунд доступно переключение на веб-страницу CCTV.
- **Фоновое воспроизведение**: сервис `mediaPlayback` с медиа-уведомлением на Android, фоновый аудиорежим на iOS, HOME activity-alias в варианте `kiosk`.
- **10 языков интерфейса**: Android и iOS следуют системной локали (на Android 13+ поддерживается язык для отдельного приложения).
- **Интерфейс Windows**: при движении мыши открываются панель каналов/EPG слева, кнопки окна справа сверху и качество справа снизу; полноэкранная заставка при переключении; привязка контролов при перетаскивании окна; 4 нативных mpv + 46 официальных WebView2.

#### Переменные окружения и пути к логам

| Переменная | Область | Описание |
|---|---|---|
| `YSP_MPV` | Windows десктоп | Абсолютный путь к `mpv.exe` (отключает автоматический поиск) |
| `LOCALAPPDATA` / `HOME` | Логи ПК | Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log`; macOS/Linux: `$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | Локальная сборка | Рекомендуемый путь: `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Сборка Android | Пути к Android SDK, NDK (`26.1.10909125`) и JDK 17 |

На Android / iOS URL потоков хранятся только в оперативной памяти процесса и не записываются в SharedPreferences, уведомления или отчёты о сбоях.

#### Протокол моста (`assets/auth_bridge.js`)

| Направление | Сообщение / функция | Описание |
|---|---|---|
| Страница → хост | `bridge_ready` | Скрипт инициализирован |
| Страница → хост | `live_info` | Перехваченные `playurl` (HTTPS `.m3u8`), `defn`, `livepid`, `formats`, `backupurls` |
| Страница → хост | `playing` / `buffering` / `video_progress` | Размер видео, буферизация и 2-секундный пульс iOS |
| Страница → хост | `playback_error` / `error` | Уведомление об ошибке воспроизведения или страницы (без заголовков авторизации и полных URL) |
| Хост → страница | `window.__yspApplyLiveQuality(fn)` | Запрос смены качества |
| Хост → страница | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | Запуск/остановка резервного CDN из `backurl_list` |

Полная спецификация: [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

</details>

---

<a id="verification"></a>

## 🧪 Проверки и ограничения

<details>
<summary><b>Проверенный охват, текущие ограничения и размеры артефактов</b></summary>

- **Android**: на Redmi K30S Ultra (`M2007J3SC`, Android 12, arm64) проверены CCTV1/CCTV5, Beijing TV, Jiangsu TV, резервная страница CCTV1 и аппаратное декодирование libmpv MediaCodec для Tianjin TV; проверена матрица на 13 виртуальных экранах.
- **iOS**: неподписанный IPA собран в Actions и установлен через Sideloadly на iPhone Air для 120-секундного повторного теста части каналов.
- **Windows**: работают 50 из 51 бесплатных каналов (46 WebView2 + 4 нативный mpv); CCTV10 возвращает `code=12`.
- **Текущие ограничения**: нативный белый список Android пока включает только Tianjin TV; некоторые TS/H.264 потоки при программном декодировании на ПК дают артефакты и переключаются на официальный плеер; Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` требуют расширенной проверки; веб-резерв CCTV на iOS выключен по умолчанию.

| Артефакт (2026-11-19 arm64) | Байты | Прибл. |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32.1 / 31.6 МБ |
| `kiosk` arm64 debug | 32,120,410 | 32.1 МБ |
| `standard` arm64 AAB | 15,203,349 | 15.2 МБ |
| `standard` universal debug (arm64 + x86_64) | 68,120,196 | 68.1 МБ |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 МБ |

</details>

---

<a id="faq"></a>

## ❓ Частые вопросы

<details>
<summary><b>Почему нельзя перехватить трафик и зашить <code>cKey</code> / <code>token</code>?</b></summary>
Официальные параметры часто меняются и защищены проверками. Выполнение официального JS в скрытом WebView гораздо устойчивее и не нарушает принцип отказа от подделки подписей.
</details>

<details>
<summary><b>Почему не воспроизводится CCTV10?</b></summary>
Официальный API возвращает `code=12` («трансляция приостановлена по требованию правообладателя»). Это ограничение источника, а не ошибка клиента.
</details>

<details>
<summary><b>Почему отладочный APK не ставится поверх предыдущей версии?</b></summary>
Разные отладочные сертификаты несовместимы. Удалите старый пакет перед установкой; для официальной дистрибуции настройте собственную релизную подпись.
</details>

<details>
<summary><b>Как установить неподписанный IPA и что делать, если Windows не находит mpv?</b></summary>
Подпишите IPA через Sideloadly, AltStore или Xcode (см. [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)). На Windows добавьте mpv в `PATH` или укажите `YSP_MPV`; без него клиент автоматически использует встроенный WebView-плеер.
</details>

---

<a id="compliance"></a>

## 🔐 Безопасность и соответствие

- Не реализует расшифровку DRM, обход оплаты, вырезание рекламы, обход геоблоков или подделку подписей; полные URL, токены и cookie не сохраняются и не логируются.
- Встроенные в Android APK библиотеки libmpv/FFmpeg собраны под лицензией GPL-3.0-or-later (при распространении необходимо соблюдать её условия); пакеты iOS не содержат libmpv.
- Проект не обладает правами на распространение контента. Перед коммерческим релизом получите разрешения и проверьте лицензии/патенты mpv и FFmpeg. См. [docs/COMPLIANCE.md](docs/COMPLIANCE.md) и [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md).

<details>
<summary><b>📚 Полный указатель документации</b></summary>

| Файл | Содержание |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Выбор языков и модулей |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Архитектура и границы выполнения |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | План реализации |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Автозапуск и приоритет на Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Спецификация протокола моста |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Сравнение размеров сборок |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | План тестирования |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Руководство по обратной связи |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Соответствие и права на контент |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Реализуемость, выбор платформ и размеры |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Реализация и размер libmpv для Android |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Лицензии третьих сторон |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Сборка iOS и sideload из Windows |

</details>

---

<a id="community"></a>

## 🤝 Участие и обратная связь

Перед отправкой отчёта прочитайте [руководство по обратной связи](docs/FEEDBACK.md) и удалите полные HLS-ссылки, токены, cookie, Apple ID и идентификаторы устройств.

- 🐞 [Баг / проблема воспроизведения](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [Идея функции](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [Вопрос](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [Уязвимость (приватно)](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [История изменений](CHANGELOG.md) · 🤝 [Вклад в проект](CONTRIBUTING.md) · 🔐 [Политика безопасности](SECURITY.md) · ⚖️ [Кодекс поведения](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Участники и динамика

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
  <p>⭐ Если <b>YSP Live</b> оказался полезен, поставьте Star и поддержите разработку!</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Другие проекты (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Наверх</a>)</p>
