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

  <p><b>Client TV en direct pour Android TV · Android · iPhone / iPad · Windows · macOS · Linux</b><br />
  Une WebView masquée effectue l'authentification officielle, le lecteur natif lit les flux vérifiés et le lecteur officiel intégré assure un repli fluide.</p>

  <p>🌐 <b>Language</b> : <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>Points forts</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#platforms"><b>Plateformes et builds</b></a> ·
    <a href="#quick-start"><b>Démarrage rapide</b></a> ·
    <a href="#features"><b>Fonctionnalités</b></a> ·
    <a href="#verification"><b>Tests et limites</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>Sécurité et conformité</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 Télécharger</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 Signaler un problème</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 Choix des modules</a> ·
    <a href="CHANGELOG.md">📜 Journal des modifications</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sommaire</kbd></summary>
  <ul>
  <li><a href="#highlights">Points forts</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#platforms">Plateformes et builds</a></li>
  <li><a href="#quick-start">Démarrage rapide</a></li>
  <li><a href="#features">Fonctionnalités</a></li>
  <li><a href="#verification">Tests et limites</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">Sécurité et conformité</a></li>
  <li><a href="#contributors-trends">Contributeurs et tendances</a></li>
  </ul>
</details>

---

> [!NOTE]
> **État réel des tests (2026-11-22 / 2026-11-28)**  
> - **Android** : lecture, changement de chaîne, EPG, pages de secours CCTV et libmpv natif vérifiés sur Redmi K30S Ultra (Android 12 / arm64). Android TV, Kiosk, 4K/8K/HDR/AVS3 et l'ensemble des chaînes nécessitent encore des tests étendus.  
> - **iOS** : GitHub Actions génère un IPA non signé ; quelques chaînes ont été vérifiées sur iPhone Air.  
> - **Windows** : **50/51** chaînes gratuites vérifiées (4 via mpv natif + 46 via WebView2 officiel ; CCTV10 renvoie `code=12` en raison de restrictions de droits d'auteur en amont).

> [!IMPORTANT]
> **Avis de conformité**  
> Ce projet fournit uniquement un adaptateur technique entre le lecteur et les pages officielles : il **ne fournit aucune source de contenu et ne contourne ni DRM, ni paiements, ni abonnements, ni restrictions géographiques**, et ne détient aucune licence de redistribution de CCTV, Yangshipin ou des chaînes régionales. Obtenez les autorisations requises et vérifiez les licences tierces avant toute diffusion publique ou usage commercial.

---

<a id="highlights"></a>

## ✨ Points forts

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 Aucune falsification d'authentification</h3>
      <p>Une WebView masquée charge les pages officielles de Yangshipin afin que le JavaScript officiel gère la logique évolutive de <code>cKey</code>, <code>signature</code>, <code>token</code> et <code>ysign</code>, sans rétro-ingénierie ni paramètres figés.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 Lecture native + repli officiel</h3>
      <p>Les chaînes vérifiées transmettent le flux HLS à <b>libmpv</b> (Android) / <b>AVPlayer</b> (iOS) / <b>mpv</b> (bureau), tandis que les autres basculent en douceur vers le lecteur officiel intégré pour allier fluidité et compatibilité.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 chaînes sources / 72 gratuites</h3>
      <p>Intègre 40 chaînes CCTV, 24 chaînes satellites, 18 Guangdong Litchi TV et 3 Phoenix Show. Après filtrage VIP, 72 chaînes gratuites sont affichées avec EPG du jour (analyse protobuf) et flux de secours CCTV.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 Multiplateforme natif + UI en 10 langues</h3>
      <p>Double mode Android téléphone/TV (tiroir D-pad pour télécommande, Kiosk optionnel), SwiftUI natif sur iOS et client de bureau sans bordures (Windows / macOS / Linux) suivant automatiquement 10 langues système.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Architecture

**Architecture polyglotte assumée** : les API plateforme sont écrites en Kotlin / Swift, les règles partagées et validations en Rust (workspace de 5 crates) et l'interception de page en JavaScript sans framework.

```mermaid
flowchart TB
    JS["JS de page officielle (assets/auth_bridge.js)"] -->|"Messages JSON du pont (HLS / qualité / état)"| CORE["crates/ysp-core (Noyau · validation / EPG / états)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / Pipe IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (Contrôles superposés / EPG)"]
    JNI --> AND["Kotlin : Android téléphone / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / hôte bureau)"]
    UI --> DESK
    JS -.->|"Même protocole"| IOS["SwiftUI : iOS (WKWebView + AVPlayer)"]
```

**Flux d'authentification et de lecture**

```mermaid
flowchart LR
    Pick["Sélection de chaîne"] --> Pause["Enregistrer pid et pauser l'ancien lecteur"]
    Pause --> WV["WebView masquée charge la page officielle"]
    WV --> XHR["Interception de /v1/player/get_live_info"]
    XHR --> Check["Rust / Kotlin / Swift valident HTTPS / host / .m3u8"]
    Check -->|"Chaîne native vérifiée"| Native["Lecture native libmpv / AVPlayer / mpv"]
    Check -->|"Autres ou flux instables"| Fallback["Repli sur le lecteur WebView officiel"]
```

**Contraintes de sécurité clés** : ne jamais coder en dur `cKey`/`token`/`ysign` ; ne pas passer d'URL `blob:` au lecteur natif ; ne conserver qu'une seule piste audio une fois la lecture native stabilisée ; limiter la liste blanche de navigation à `yangshipin.cn`, `cctv.com`, `cctv.cn`, `cntv.cn` et leurs sous-domaines ; ne jamais écrire les URL complètes, jetons ou cookies dans les journaux, notifications ou stockages persistants.

<details>
<summary><b>🧩 Afficher la répartition des modules, le graphe de build parallèle (5 crates) et l'arborescence</b></summary>

| Langage / couche | Module principal | Responsabilité |
|---|---|---|
| **Rust (noyau partagé)** | `crates/ysp-core` | Modèle de chaînes, validation PID/date et URL HLS, pont, bail, URL EPG, états de transition |
| **Rust (mpv bureau)** | `crates/ysp-desktop-mpv` | Cycle de vie mpv, Win32 JobObject, IPC par tube nommé et journaux masqués |
| **Rust (UI bureau)** | `crates/ysp-desktop-ui` | Modèles de superposition, tiroir EPG, suivi des clics et boîtes d'erreur |
| **Rust (hôte bureau)** | `crates/ysp-desktop` | WebView2 masquée (`tao 0.37.3` + `wry 0.57.3`), scripts d'init, IPC et plein écran |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Exporte `libysp_core_android.so` (`jni 0.21`) pour Kotlin |
| **Kotlin (Android)** | `android/app/src/main/java` | Entrées téléphone/TV, auth WebView, service libmpv, D-pad, EPG, service de premier plan, démarrage auto, Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, WKWebView masquée, AVPlayer, EPG, reprise en arrière-plan (sans libmpv) |
| **JavaScript (pont)** | `assets/auth_bridge.js` | Interception XHR/fetch, transfert HLS, pause média officiel, utilitaires de changement/secours |

```mermaid
flowchart BT
    subgraph L0["L0 : Noyau multiplateforme (zéro UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1 : Couches bureau parallèles"]
        MPV["ysp-desktop-mpv (zéro wry/tao)"]
        UI["ysp-desktop-ui (zéro mpv)"]
    end

    subgraph L2["L2 : Artefacts ciblés (default-members exclut Android JNI)"]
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

#### Arborescence

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 Noyau partagé (DDD 4 couches) : chaînes, pont, validation URL, EPG, transitions et tests
│  ├─ ysp-desktop-mpv/          Infrastructure bureau : gestion mpv, Win32 JobObject, IPC et journaux masqués
│  ├─ ysp-desktop-ui/           Interface bureau : modèles superposés, tiroir EPG, clics et erreurs
│  ├─ ysp-desktop/              Hôte Windows : WebView2 masquée (tao/wry), pont d'auth et orchestration
│  └─ ysp-android-jni/          Façade JNI Android (libysp_core_android.so)
├─ android/                     Hôte Kotlin Android téléphone/TV, variantes standard/kiosk
├─ ios/                         Client natif SwiftUI + WKWebView + AVPlayer (XcodeGen et guide sideload)
├─ assets/                      channels.json et auth_bridge.js
├─ docs/                        Architecture, frontières de langages, démarrage auto, pont, tailles, tests et conformité
├─ scripts/                     Build, exécution, téléchargement des libs natives, matrice d'affichage et vérifications
├─ .github/workflows/           Workflow de release unifié (release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> Les fichiers `.so` dans `android/app/src/main/jniLibs` sont ignorés par `.gitignore` ; exécutez `scripts/fetch-android-natives.ps1` après le clonage.

</details>

---

<a id="platforms"></a>

## 💻 Plateformes prises en charge et artefacts

Téléchargez depuis la [dernière release](https://github.com/shuying-code/ysp-live/releases/latest) (inclut `SHA256SUMS.txt`) :

| Plateforme | Architecture / entrée | Artefacts précompilés | État actuel |
|---|---|---|---|
| **Android téléphone / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk` (signature debug) | ✅ Vérifié sur téléphone ; matrice TV à compléter |
| **Android Kiosk** | `arm64-v8a` (avec HOME alias) | `ysp-live-android-kiosk-arm64.apk` | 🧪 Variante optionnelle |
| **iPhone / iPad** | `arm64` (SwiftUI + AVPlayer) | `ysp-live-ios-unsigned.ipa` (non signé, sideload requis) | ✅ Build OK ; vérif. partielle sur iPhone Air |
| **Windows** | x64 (`ysp-desktop`) | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 chaînes gratuites vérifiées |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` (ad-hoc) | 🧪 Empaquetage CI automatique |
| **Linux** | x64 (WebKit2GTK 4.1) | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 Empaquetage CI automatique |

> Sur bureau, `mpv` est optionnel : s'il est absent (et si `YSP_MPV` n'est pas défini), le client bascule automatiquement vers le lecteur WebView officiel intégré. Les APK debug signés avec des certificats différents ne peuvent pas se mettre à jour l'un par-dessus l'autre ; les signatures iOS via Apple ID gratuit expirent généralement au bout de 7 jours (voir [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)).

---

<a id="quick-start"></a>

## 🚀 Démarrage rapide

- **Android** : installez l'APK correspondant à votre architecture. Sur téléphone, touchez pour ouvrir le tiroir ; sur TV, utilisez le pavé directionnel pour afficher la liste, haut/bas pour zapper, droite pour l'EPG et gauche pour revenir.
- **Bureau** : lancez l'installateur ou l'exécutable (supporte `--channel CCTV1`, `--pid <pid>`, `--list-channels`). Déplacez la souris pour afficher le tiroir gauche, les contrôles de fenêtre et le menu qualité ; <kbd>Esc</kbd> referme et <kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> quitte.
- **iOS** : suivez [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) ou signez et installez avec Xcode.

<details>
<summary><b>🛠️ Afficher les commandes de compilation depuis les sources (Rust / Windows / Android / iOS / macOS / Linux)</b></summary>

Requiert **Rust 1.85+** (`edition = "2021"`). Android nécessite JDK 17 + SDK/NDK `26.1.10909125` ; iOS nécessite macOS + Xcode + XcodeGen.

```powershell
# 1. Tests du noyau Rust et vérifications statiques
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Bureau Windows (YSP_MPV optionnel)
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

# 5. Bureau macOS / Linux (installer d'abord GTK3 et WebKit2GTK 4.1 dev sur Ubuntu/Debian)
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 Fonctionnalités

<details>
<summary><b>Afficher toutes les fonctionnalités, variables d'environnement, journaux et protocole du pont</b></summary>

#### Fonctionnalités principales

- **Catalogue multi-sources** : 85 graines intégrées (40 CCTV, 24 satellites, 18 Guangdong Litchi TV, 3 Phoenix Show) ; affiche 72 chaînes gratuites après filtrage VIP.
- **Double mode Android** : téléphone `LAUNCHER` + `TextureView`, TV `LEANBACK_LAUNCHER` + `SurfaceView` ; navigation D-pad avec masquage automatique après 5 secondes.
- **EPG du jour et secours CCTV** : analyse protobuf native avec cache ; les principales chaînes CCTV peuvent basculer vers la page web CCTV après 10 s sans démarrage.
- **Lecture en arrière-plan** : service de premier plan `mediaPlayback` avec notification sur Android, mode audio arrière-plan sur iOS et `activity-alias` HOME sur la variante `kiosk`.
- **Interface multilingue** : Android et iOS suivent la langue système sur 10 langues (langue par application sur Android 13+).
- **Ergonomie Windows** : un mouvement de souris affiche le tiroir chaînes/EPG à gauche, les boutons fenêtre en haut à droite et la qualité en bas à droite ; transition plein écran ; contrôles synchronisés lors du déplacement de fenêtre ; 4 mpv natifs + 46 WebView2 officiels.

#### Variables d'environnement et chemins des journaux

| Variable | Portée | Description |
|---|---|---|
| `YSP_MPV` | Windows bureau | Chemin absolu vers `mpv.exe` (désactive la recherche automatique) |
| `LOCALAPPDATA` / `HOME` | Journaux bureau | Windows : `%LOCALAPPDATA%\ysp-live\ysp-live.log` ; macOS/Linux : `$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | Build local | Chemin recommandé : `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Build Android | Chemins vers Android SDK, NDK (`26.1.10909125`) et JDK 17 |

Sur Android / iOS, les URL de lecture résident uniquement en mémoire du processus et ne sont jamais enregistrées dans SharedPreferences, les notifications ou les rapports de plantage.

#### Protocole du pont (`assets/auth_bridge.js`)

| Direction | Message / fonction | Description |
|---|---|---|
| Page → hôte | `bridge_ready` | Script injecté prêt |
| Page → hôte | `live_info` | `playurl` (HTTPS `.m3u8`), `defn`, `livepid`, `formats` et `backupurls` capturés |
| Page → hôte | `playing` / `buffering` / `video_progress` | Dimensions vidéo, mise en mémoire tampon et battement iOS toutes les 2 s |
| Page → hôte | `playback_error` / `error` | Échec de lecture ou erreur de page (sans en-tête d'auth ni URL complète) |
| Hôte → page | `window.__yspApplyLiveQuality(fn)` | Demande de changement de qualité |
| Hôte → page | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | Lance ou arrête le CDN de secours officiel `backurl_list` |

Spécification complète : [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

</details>

---

<a id="verification"></a>

## 🧪 Tests et limites

<details>
<summary><b>Afficher le périmètre vérifié, les limites actuelles et les tailles de référence</b></summary>

- **Android** : vérifié sur Redmi K30S Ultra (`M2007J3SC`, Android 12, arm64) pour CCTV1/CCTV5, Beijing TV, Jiangsu TV, la page de secours CCTV1 et le décodage matériel libmpv MediaCodec sur Tianjin TV ; matrice validée sur 13 viewports simulés.
- **iOS** : IPA non signé compilé sur Actions et installé via Sideloadly sur iPhone Air pour un test de 120 s sur certaines chaînes.
- **Windows** : 50 chaînes gratuites sur 51 fonctionnent (46 WebView2 + 4 mpv natif) ; CCTV10 renvoie `code=12`.
- **Limites actuelles** : la liste blanche native Android ne couvre actuellement que Tianjin TV ; certains flux TS/H.264 présentent des artefacts en décodage logiciel sur bureau et reviennent au lecteur officiel ; Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` nécessitent davantage de tests ; la page web de secours CCTV sur iOS est désactivée par défaut.

| Artefact (2026-11-19 arm64) | Octets | Env. |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32,1 / 31,6 Mo |
| `kiosk` arm64 debug | 32,120,410 | 32,1 Mo |
| `standard` arm64 AAB | 15,203,349 | 15,2 Mo |
| `standard` universal debug (arm64 + x86_64) | 68,120,196 | 68,1 Mo |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0,57 Mo |

</details>

---

<a id="faq"></a>

## ❓ Foire aux questions

<details>
<summary><b>Pourquoi ne pas capturer les paquets et figer <code>cKey</code> / <code>token</code> ?</b></summary>
Les paramètres officiels évoluent souvent et font l'objet de contrôles anti-abus. Laisser le JS officiel s'authentifier dans une WebView masquée est plus fiable et respecte la règle interdisant la falsification de signatures.
</details>

<details>
<summary><b>Pourquoi CCTV10 ne fonctionne-t-il pas ?</b></summary>
L'API officielle renvoie `code=12` (« Diffusion suspendue à la demande de l'ayant droit »). C'est une restriction en amont et non un bug client.
</details>

<details>
<summary><b>Pourquoi l'APK Android debug ne peut-il pas s'installer par-dessus l'ancien ?</b></summary>
Des certificats de débogage différents sont incompatibles. Désinstallez l'ancien paquet avant de réinstaller ; utilisez votre propre signature de release pour une distribution officielle.
</details>

<details>
<summary><b>Comment installer l'IPA non signé ? Que faire si Windows ne trouve pas mpv ?</b></summary>
Signez et installez l'IPA avec Sideloadly, AltStore ou Xcode (voir [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)). Sous Windows, ajoutez mpv au `PATH` ou définissez `YSP_MPV` ; sans mpv, le lecteur WebView officiel est utilisé automatiquement.
</details>

---

<a id="compliance"></a>

## 🔐 Sécurité et conformité

- Ne met en œuvre ni déchiffrement DRM, ni contournement de paiement, ni blocage de publicité, ni contournement géographique, ni falsification de signature ; les URL complètes, jetons et cookies ne sont ni enregistrés ni persistés.
- Les bibliothèques natives libmpv/FFmpeg incluses dans l'APK Android sont compilées sous GPL-3.0-or-later (leur redistribution impose de respecter ces obligations) ; les paquets iOS n'incluent pas libmpv.
- Ce projet ne détient aucun droit de diffusion de contenu. Obtenez les autorisations requises et vérifiez les licences et brevets de mpv/FFmpeg avant toute distribution commerciale. Voir [docs/COMPLIANCE.md](docs/COMPLIANCE.md) et [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md).

<details>
<summary><b>📚 Afficher l'index complet de la documentation</b></summary>

| Fichier | Contenu |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Choix des langages et modules |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Architecture et limites d'exécution |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Plan d'exécution |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Démarrage automatique et priorité Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Spécification du protocole de pont |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Comparaison des tailles d'empaquetage |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Plan de test |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de retour d'expérience |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Conformité et autorisation de contenu |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Faisabilité, choix de plateformes et tailles |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Implémentation et taille libmpv Android |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Licences tierces et limites de distribution |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Guide de compilation iOS et sideload Windows |

</details>

---

<a id="community"></a>

## 🤝 Contribution et retours

Avant d'ouvrir une issue, lisez le [guide de retour](docs/FEEDBACK.md) et retirez les URL HLS complètes, jetons, cookies, Apple ID et identifiants d'appareil.

- 🐞 [Bug / problème de lecture](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [Suggestion](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [Question](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [Signaler une faille de sécurité](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuer](CONTRIBUTING.md) · 🔐 [Politique de sécurité](SECURITY.md) · ⚖️ [Code de conduite](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributeurs et tendances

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
  <p>⭐ Si <b>YSP Live</b> vous est utile, mettez une étoile pour soutenir le projet open source !</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Autres projets (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Retour en haut</a>)</p>
