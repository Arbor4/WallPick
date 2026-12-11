# WallPick · 拾壁

**Windows Wallpaper & Lock Screen Collector**  
*Windows 壁纸与锁屏收藏工具*

[简体中文说明](./README.zh-CN.md)

[![Windows CI](https://github.com/OWNER/WallPick/actions/workflows/ci.yml/badge.svg)](https://github.com/OWNER/WallPick/actions/workflows/ci.yml)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4)
![Stack](https://img.shields.io/badge/stack-Rust%20%2B%20React%20%2B%20Tauri%20v2-orange)
![License](https://img.shields.io/badge/license-MIT-green)

WallPick (**拾壁**) is a lightweight, open-source Windows desktop utility built with **Rust + React + Tauri v2**. It automatically discovers active and cached Windows desktop wallpapers and lock screen Spotlight images, saves them permanently with SHA-256 deduplication before Windows rotates or purges its caches, and lets you switch your desktop wallpaper or lock screen in one click.

---

## Key Features

- **Multi-Source Windows Discovery**: Automatically inspects live Windows 10/11 registry keys, Spotlight caches (`IrisService` & `ContentDeliveryManager`), Windows Theme caches, and active WinRT lock screen streams—even for extensionless cache files.
- **Official Microsoft Online Feeds**: Directly fetches additional 4K wallpapers from Microsoft's upstream Windows Desktop Spotlight (`fd.api.iris.microsoft.com`), Lock Screen Spotlight (`arc.msn.com`), and Bing Daily UHD (`bing.com/HPImageArchive.aspx`, 16-day archive across multiple regions).
- **Smart Filtering**: Inspects actual image headers and dimensions (`image` crate) to filter out tiny 736-byte placeholder stubs in `IrisService` and small app icons in `Assets`.
- **Permanent Deduplicated Vault**: One-click **Collect All New** copies discovered images into your chosen collection folder (defaults to `Pictures\WallPick`) with SHA-256 deduplication, tags, favorites, and fast JPEG thumbnails.
- **One-Click Apply (Desktop & Lock Screen)**:
  - Sets **Desktop Wallpaper** via Win32 `SystemParametersInfoW(SPI_SETDESKWALLPAPER)` and updates `WallpaperStyle` / `TileWallpaper` (`Fill`, `Fit`, `Stretch`, `Tile`, `Center`, `Span`).
  - Sets **Lock Screen** via WinRT `Windows.System.UserProfile.LockScreen::SetImageFileAsync` without requiring administrator privileges.
- **Live System Path Inspector**: Built-in diagnostics view showing the real-time status of all Windows registry keys and cache directories on your machine.
- **Bilingual & Extensible UI (`zh-CN` / `en-US`)**: Instant Chinese/English switching with light/dark themes and an easy-to-extend dictionary structure in [`src/i18n/`](./src/i18n).

---

## Verified Windows 10 / 11 Paths & Registry Keys

WallPick uses standard user-scoped environment variables and `HKEY_CURRENT_USER` (`HKCU`) rather than hardcoded user SIDs, so it works out of the box on any Windows account:

| Purpose | Registry Key / File Path | Notes |
| --- | --- | --- |
| **Current Desktop Wallpaper** | `HKCU\Control Panel\Desktop` (`WallPaper`, `WallpaperStyle`, `TileWallpaper`) | Active desktop image path & fit mode (`HKCU` maps to the logged-in user's `HKU\<SID>`) |
| **Wallpaper History & Mode** | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers` | Reads `CurrentWallpaperPath`, `BackgroundType` (`3` = Windows Spotlight), and `BackgroundHistoryPath0..4` |
| **Themes Cache** | `%APPDATA%\Microsoft\Windows\Themes` | Reads `TranscodedWallpaper`, `TranscodedWallpaperCache\TranscodedWallpaper_*` (Win11 24H2), and `CachedFiles` (Win10/11) |
| **Win11 Desktop Spotlight** | `%LOCALAPPDATA%\Packages\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\LocalCache\Microsoft\IrisService` | Stores Windows 11 Desktop Spotlight `.jpg` assets (filters out small placeholder stubs) |
| **Lock Screen Spotlight** | `%LOCALAPPDATA%\Packages\Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy\LocalState\Assets` | Extensionless image cache; sniffed via magic bytes & filtered by resolution |
| **Active Lock Screen API** | `Windows.System.UserProfile.LockScreen` (WinRT) | Reads `OriginalImageFile()` / `GetImageStream()` and applies lock screen via `SetImageFileAsync()` |
| **Auto-Start on Boot** | `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` | Optional `"WallPick"` startup entry managed from Settings (off by default) |

---

## Architecture

```text
WallPick/
├── src/                        # React 19 + TypeScript frontend
│   ├── i18n/                   # Extensible localization (zh-CN, en-US)
│   ├── components/             # Sidebar, WallpaperGrid, DetailModal, DiagnosticsView, SettingsView
│   ├── api.ts                  # Typed Tauri IPC + wallimg:// protocol helper
│   └── styles.css              # Light/dark archival gallery theme
├── src-tauri/                  # Rust + Tauri v2 backend (Windows-native)
│   ├── src/
│   │   ├── windows_sources.rs  # Registry, WinRT LockScreen, Spotlight & Themes scanner
│   │   ├── windows_apply.rs    # Win32 SPI_SETDESKWALLPAPER, WinRT SetImageFileAsync, Run key
│   │   ├── image_meta.rs       # Magic-byte format detection, dimensions, SHA-256, thumbnails
│   │   ├── collection.rs       # Vault persistence (library.json, settings.json)
│   │   └── lib.rs              # Tauri commands + custom `wallimg` URI protocol
│   └── tauri.conf.json         # Windows NSIS / MSI bundle config
└── .github/workflows/ci.yml    # Windows-only GitHub Actions CI & release build
```

---

## Local Development & Build (Windows)

### Prerequisites

- **Windows 10 / 11** (WebView2 Runtime is pre-installed on Windows 11 and modern Windows 10)
- **Rust** (`1.77+`, `x86_64-pc-windows-msvc` + Visual Studio C++ Build Tools)
- **Node.js** (`22+`) and **pnpm** (`9+`)

### Commands

```powershell
# 1. Install frontend dependencies
pnpm install

# 2. Run in development mode (launches Vite + Tauri window)
pnpm tauri dev

# 3. Typecheck & build frontend only
pnpm run build

# 4. Run Rust checks & tests
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# 5. Build Windows installers (.exe NSIS & .msi)
pnpm tauri build
```

---

## Extending Languages (i18n)

1. Copy [`src/i18n/locales/enUS.ts`](./src/i18n/locales/enUS.ts) to a new locale file (e.g. `jaJP.ts`).
2. Register the new locale in [`src/i18n/index.ts`](./src/i18n/index.ts).

---

## CI / Release

GitHub Actions (`.github/workflows/ci.yml`) runs exclusively on `windows-latest`:
- Verifies TypeScript + Vite build, `cargo fmt`, `cargo clippy`, and `cargo test`.
- Compiles the Tauri Windows bundle (`nsis` and `msi`) and uploads installer artifacts on every run (and attaches them to GitHub Releases when pushing a `v*` tag).

---

## License

[MIT](./LICENSE)
