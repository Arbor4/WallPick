# WallPick · 拾壁

**Windows 壁纸与锁屏收藏工具**  
*简短、好记，“拾”有收集保存的意思，“壁”直指壁纸；中英文界面可自由切换与扩展。*

[English README](./README.md)

WallPick（**拾壁**）是一款基于 **Rust + React + Tauri v2** 构建的轻量级开源 Windows 桌面工具。它可以自动扫描并发现 Windows 10/11 当前桌面壁纸、当前锁屏、Windows 聚焦（Spotlight）缓存及主题缓存中的高清图片，在你切换或系统清理缓存前一键去重保存到本地收藏库，并支持一键更换桌面壁纸与锁屏壁纸。

---

## 核心功能

- **多来源自动发现**：自动读取 Windows 注册表、Win11 桌面聚焦（`IrisService`）、锁屏聚焦（`ContentDeliveryManager\LocalState\Assets`）、主题缓存（`Themes`）以及 WinRT 当前锁屏数据流（支持无扩展名缓存文件）。
- **直连微软官方在线图库**：内置「在线拉取更多」视图，可直接从微软 Win11 桌面聚焦接口（`fd.api.iris.microsoft.com`）、锁屏聚焦接口（`arc.msn.com`）与 Bing 每日超清归档（`bing.com/HPImageArchive.aspx`，支持切换地区拉取近 16 天 4K 壁纸）拉取更多高清图片。
- **智能过滤占位图**：通过解析真实图片文件头与宽高尺寸，自动过滤 `IrisService` 中的 736B 占位缩略图以及 `Assets` 中的小尺寸系统图标。
- **去重永久收藏库**：支持 **一键拾取全部新壁纸**，基于 SHA-256 自动去重保存至本地目录（默认 `图片\WallPick`，可在设置中修改），支持星标收藏、自定义标签、另存为与资源管理器定位。
- **一键更换桌面与锁屏**：
  - **桌面壁纸**：调用 Win32 `SystemParametersInfoW(SPI_SETDESKWALLPAPER)` 并同步写入 `WallpaperStyle` / `TileWallpaper`（支持填充、适应、拉伸、平铺、居中、跨区）。
  - **锁屏壁纸**：调用 WinRT `Windows.System.UserProfile.LockScreen::SetImageFileAsync`，普通用户权限即可直接生效。
- **系统路径实时检验**：内置诊断面板，直观展示本机各项 Windows 注册表键与缓存目录的真实存在状态及有效壁纸数量。
- **中英文双语与深浅色主题**：开箱即支持 `简体中文` / `English` 切换与浅色/深色/跟随系统外观，词典结构位于 [`src/i18n/`](./src/i18n)，方便扩展更多语言。

---

## 已验证的 Windows 10 / 11 路径与注册表说明

WallPick 使用环境变量与 `HKEY_CURRENT_USER`（`HKCU`），不硬编码特定用户 SID，可在任意 Windows 账户下通用运行：

| 用途 | 注册表项 / 目录路径 | 实测说明 |
| --- | --- | --- |
| **当前桌面壁纸** | `HKCU\Control Panel\Desktop` (`WallPaper`, `WallpaperStyle`, `TileWallpaper`) | 对应当前登录用户 `HKU\<SID>\Control Panel\Desktop`，记录当前桌面壁纸路径与适配模式 |
| **壁纸历史与模式** | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers` | 读取 `CurrentWallpaperPath`、`BackgroundType`（`3` 代表 Windows 聚焦）及 `BackgroundHistoryPath0..4` |
| **Windows 主题缓存** | `%APPDATA%\Microsoft\Windows\Themes` | 读取当前解码壁纸 `TranscodedWallpaper`，以及 `TranscodedWallpaperCache`（Win11 24H2）与 `CachedFiles` |
| **Win11 桌面聚焦缓存** | `%LOCALAPPDATA%\Packages\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\LocalCache\Microsoft\IrisService` | 存放 Windows 11 桌面聚焦 `.jpg` 壁纸（含少量 736B 占位文件，程序会自动按尺寸过滤） |
| **锁屏聚焦缓存** | `%LOCALAPPDATA%\Packages\Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy\LocalState\Assets` | 存放无扩展名的锁屏聚焦缓存，通过文件魔数识别图片格式并按分辨率筛选 |
| **当前锁屏 API** | `Windows.System.UserProfile.LockScreen` (WinRT) | 通过 `OriginalImageFile()` / `GetImageStream()` 读取当前锁屏，通过 `SetImageFileAsync()` 更换锁屏 |
| **开机自启动** | `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` | 用于管理 WallPick 开机自启（默认关闭，可在设置中开关） |

---

## 本地开发与编译（仅 Windows）

### 环境要求

- **Windows 10 / 11**
- **Rust**（`1.77+`，MSVC 工具链 `x86_64-pc-windows-msvc`）
- **Node.js**（`22+`）与 **pnpm**（`9+`）

### 常用命令

```powershell
# 安装前端依赖
pnpm install

# 启动开发模式
pnpm tauri dev

# 前端类型检查与打包
pnpm run build

# Rust 格式检查、Clippy 与单元测试
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# 打包 Windows 安装包 (.exe / .msi)
pnpm tauri build
```

---

## GitHub Actions CI

[`.github/workflows/ci.yml`](./.github/workflows/ci.yml) **仅在 `windows-latest` 上编译与测试**：
- 检查前端 TypeScript / Vite 构建、Rust `fmt`、`clippy` 与单元测试；
- 构建 Windows 安装包（NSIS `.exe` 与 `.msi`）并上传为构建产物；推送 `v*` 标签时自动创建 GitHub Release 并附带安装包。

---

## 开源协议

[MIT](./LICENSE)
