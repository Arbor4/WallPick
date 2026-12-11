use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use chrono::{DateTime, Utc};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
use winreg::RegKey;

use crate::image_meta::{inspect_image, inspect_image_bytes};
use crate::models::{DiscoveredItem, SourceKind, SourceStatus, SystemProbeReport, WallpaperStyle};

#[derive(Debug, Clone)]
pub struct RawCandidate {
    pub path: PathBuf,
    pub source_kind: SourceKind,
    pub is_current_desktop: bool,
    pub is_current_lockscreen: bool,
}

fn env_path(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

fn format_modified(path: &Path) -> String {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .and_then(|d| DateTime::<Utc>::from_timestamp(d.as_secs() as i64, 0))
        .map(|dt| dt.to_rfc3339())
        .unwrap_or_else(|| Utc::now().to_rfc3339())
}

fn collect_files_recursive(dir: &Path, out: &mut Vec<PathBuf>, max_depth: usize) {
    if max_depth == 0 || !dir.exists() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files_recursive(&path, out, max_depth - 1);
        } else if path.is_file() {
            // Skip Windows theme metadata sidecars
            if path.extension().and_then(|e| e.to_str()) == Some("meta")
                || path.file_name().and_then(|n| n.to_str()) == Some("slideshow.ini")
            {
                continue;
            }
            out.push(path);
        }
    }
}

#[cfg(windows)]
fn read_winrt_lockscreen_snapshot(cache_dir: &Path) -> (Option<String>, Option<PathBuf>) {
    let cache_dir = cache_dir.to_path_buf();
    let handle = std::thread::spawn(move || {
        use windows::Storage::Streams::DataReader;
        use windows::System::UserProfile::LockScreen;
        use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }

        let original_uri = LockScreen::OriginalImageFile()
            .ok()
            .and_then(|u| u.ToString().ok())
            .map(|s| s.to_string());

        let local_from_uri = original_uri.as_ref().and_then(|uri| {
            if let Some(stripped) = uri.strip_prefix("file:///") {
                let decoded = urlencoding::decode(stripped).ok()?.into_owned();
                let win_path = decoded.replace('/', "\\");
                let p = PathBuf::from(&win_path);
                if p.exists() {
                    return Some(p);
                }
            }
            None
        });

        if let Some(p) = local_from_uri {
            return (original_uri, Some(p));
        }

        // Fallback: read the active lock screen stream (works even for Spotlight lock screens)
        if let Ok(stream) = LockScreen::GetImageStream() {
            if let Ok(size) = stream.Size() {
                if size > 4096 && size < 64 * 1024 * 1024 {
                    if let Ok(input) = stream.GetInputStreamAt(0) {
                        if let Ok(reader) = DataReader::CreateDataReader(&input) {
                            if let Ok(load_op) = reader.LoadAsync(size as u32) {
                                if load_op.get().is_ok() {
                                    let mut buf = vec![0u8; size as usize];
                                    if reader.ReadBytes(&mut buf).is_ok() {
                                        if let Ok(meta) = inspect_image_bytes(buf.clone()) {
                                            let _ = fs::create_dir_all(&cache_dir);
                                            let dest = cache_dir
                                                .join(format!("current_lockscreen.{}", meta.ext));
                                            if fs::write(&dest, &buf).is_ok() {
                                                return (
                                                    original_uri.or_else(|| {
                                                        Some(
                                                            "WinRT::LockScreen::GetImageStream"
                                                                .to_string(),
                                                        )
                                                    }),
                                                    Some(dest),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        (original_uri, None)
    });

    handle.join().unwrap_or((None, None))
}

#[cfg(not(windows))]
fn read_winrt_lockscreen_snapshot(_cache_dir: &Path) -> (Option<String>, Option<PathBuf>) {
    (None, None)
}

#[derive(Debug, Default)]
struct RegistryProbe {
    desktop_reg_path: Option<String>,
    desktop_style: WallpaperStyle,
    explorer_current: Option<String>,
    background_type: Option<u32>,
    history_paths: Vec<String>,
    explorer_exists: bool,
    auto_start_enabled: bool,
}

#[cfg(windows)]
fn read_registry_probe() -> RegistryProbe {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let mut desktop_reg_path = None;
    let mut desktop_style = WallpaperStyle::Fill;
    if let Ok(key) = hkcu.open_subkey_with_flags("Control Panel\\Desktop", KEY_READ) {
        desktop_reg_path = key
            .get_value::<String, _>("WallPaper")
            .ok()
            .filter(|s| !s.is_empty());
        let ws = key
            .get_value::<String, _>("WallpaperStyle")
            .unwrap_or_else(|_| "10".into());
        let tile = key
            .get_value::<String, _>("TileWallpaper")
            .unwrap_or_else(|_| "0".into());
        desktop_style = WallpaperStyle::from_registry(&ws, &tile);
    }

    let mut explorer_current = None;
    let mut background_type = None;
    let mut history_paths = Vec::new();
    let mut explorer_exists = false;
    if let Ok(key) = hkcu.open_subkey_with_flags(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Wallpapers",
        KEY_READ,
    ) {
        explorer_exists = true;
        explorer_current = key
            .get_value::<String, _>("CurrentWallpaperPath")
            .ok()
            .filter(|s| !s.is_empty());
        background_type = key.get_value::<u32, _>("BackgroundType").ok();
        for idx in 0..=4 {
            let val_name = format!("BackgroundHistoryPath{idx}");
            if let Ok(p) = key.get_value::<String, _>(&val_name) {
                if !p.trim().is_empty() {
                    history_paths.push(p);
                }
            }
        }
    }

    let auto_start_enabled = hkcu
        .open_subkey_with_flags(
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run",
            KEY_READ,
        )
        .ok()
        .and_then(|k| k.get_value::<String, _>("WallPick").ok())
        .is_some();

    RegistryProbe {
        desktop_reg_path,
        desktop_style,
        explorer_current,
        background_type,
        history_paths,
        explorer_exists,
        auto_start_enabled,
    }
}

#[cfg(not(windows))]
fn read_registry_probe() -> RegistryProbe {
    RegistryProbe::default()
}

pub fn probe_and_scan(
    _thumbs_dir: &Path,
    cache_dir: &Path,
    collected_map: &HashMap<String, String>,
    min_edge_px: u32,
) -> (SystemProbeReport, Vec<DiscoveredItem>) {
    let RegistryProbe {
        desktop_reg_path,
        desktop_style,
        explorer_current,
        background_type,
        history_paths,
        explorer_exists,
        auto_start_enabled,
    } = read_registry_probe();

    let (lock_uri, lock_snapshot_path) = read_winrt_lockscreen_snapshot(cache_dir);

    let appdata = env_path("APPDATA");
    let localappdata = env_path("LOCALAPPDATA");
    let windir = env_path("WINDIR").unwrap_or_else(|| PathBuf::from(r"C:\Windows"));

    let themes_dir = appdata
        .as_ref()
        .map(|p| p.join("Microsoft").join("Windows").join("Themes"));
    let transcoded_path = themes_dir.as_ref().map(|d| d.join("TranscodedWallpaper"));
    let transcoded_cache_dir = themes_dir
        .as_ref()
        .map(|d| d.join("TranscodedWallpaperCache"));
    let cached_files_dir = themes_dir.as_ref().map(|d| d.join("CachedFiles"));

    let iris_dir = localappdata.as_ref().map(|p| {
        p.join("Packages")
            .join("MicrosoftWindows.Client.CBS_cw5n1h2txyewy")
            .join("LocalCache")
            .join("Microsoft")
            .join("IrisService")
    });

    let assets_dir = localappdata.as_ref().map(|p| {
        p.join("Packages")
            .join("Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy")
            .join("LocalState")
            .join("Assets")
    });

    let web_screen_dir = windir.join("Web").join("Screen");
    let web_wallpaper_dir = windir.join("Web").join("Wallpaper");

    let mut candidates: Vec<RawCandidate> = Vec::new();
    let mut source_counts: HashMap<&'static str, usize> = HashMap::new();

    // 1. Current Desktop Wallpaper
    let active_desktop_file = desktop_reg_path
        .as_ref()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .or_else(|| {
            explorer_current
                .as_ref()
                .map(PathBuf::from)
                .filter(|p| p.exists())
        })
        .or_else(|| transcoded_path.clone().filter(|p| p.exists()));

    if let Some(ref p) = active_desktop_file {
        candidates.push(RawCandidate {
            path: p.clone(),
            source_kind: SourceKind::DesktopCurrent,
            is_current_desktop: true,
            is_current_lockscreen: false,
        });
    }
    if let Some(ref tp) = transcoded_path {
        if tp.exists() && active_desktop_file.as_ref() != Some(tp) {
            candidates.push(RawCandidate {
                path: tp.clone(),
                source_kind: SourceKind::ThemeCache,
                is_current_desktop: false,
                is_current_lockscreen: false,
            });
        }
    }

    // 2. Current Lock Screen
    if let Some(ref lp) = lock_snapshot_path {
        if lp.exists() {
            candidates.push(RawCandidate {
                path: lp.clone(),
                source_kind: SourceKind::LockScreenCurrent,
                is_current_desktop: false,
                is_current_lockscreen: true,
            });
        }
    }

    // 3. Windows 11 Desktop Spotlight (IrisService)
    let mut iris_raw_files = Vec::new();
    if let Some(ref d) = iris_dir {
        collect_files_recursive(d, &mut iris_raw_files, 3);
        for p in &iris_raw_files {
            candidates.push(RawCandidate {
                path: p.clone(),
                source_kind: SourceKind::IrisSpotlight,
                is_current_desktop: false,
                is_current_lockscreen: false,
            });
        }
    }

    // 4. Windows Spotlight Lock Screen Assets (ContentDeliveryManager)
    let mut assets_raw_files = Vec::new();
    if let Some(ref d) = assets_dir {
        collect_files_recursive(d, &mut assets_raw_files, 2);
        for p in &assets_raw_files {
            candidates.push(RawCandidate {
                path: p.clone(),
                source_kind: SourceKind::SpotlightAssets,
                is_current_desktop: false,
                is_current_lockscreen: false,
            });
        }
    }

    // 5. Windows Themes Cache (TranscodedWallpaperCache + CachedFiles)
    let mut theme_cache_files = Vec::new();
    if let Some(ref d) = transcoded_cache_dir {
        collect_files_recursive(d, &mut theme_cache_files, 2);
    }
    if let Some(ref d) = cached_files_dir {
        collect_files_recursive(d, &mut theme_cache_files, 2);
    }
    for p in &theme_cache_files {
        candidates.push(RawCandidate {
            path: p.clone(),
            source_kind: SourceKind::ThemeCache,
            is_current_desktop: false,
            is_current_lockscreen: false,
        });
    }

    // 6. Explorer BackgroundHistoryPath0..4
    for hp in &history_paths {
        let p = PathBuf::from(hp);
        if p.exists() {
            candidates.push(RawCandidate {
                path: p,
                source_kind: SourceKind::ExplorerHistory,
                is_current_desktop: false,
                is_current_lockscreen: false,
            });
        }
    }

    // 7. System Web Screen & Wallpapers
    let mut web_files = Vec::new();
    collect_files_recursive(&web_screen_dir, &mut web_files, 2);
    collect_files_recursive(&web_wallpaper_dir, &mut web_files, 3);
    for p in &web_files {
        candidates.push(RawCandidate {
            path: p.clone(),
            source_kind: SourceKind::SystemWeb,
            is_current_desktop: false,
            is_current_lockscreen: false,
        });
    }

    // Inspect, filter small thumbnails/placeholders, deduplicate by sha256
    let mut by_sha: HashMap<String, DiscoveredItem> = HashMap::new();
    let mut desktop_thumb: Option<String> = None;
    let mut lockscreen_thumb: Option<String> = None;
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();

    for cand in candidates {
        if !seen_paths.insert(cand.path.clone())
            && !cand.is_current_desktop
            && !cand.is_current_lockscreen
        {
            continue;
        }
        let Ok(meta) = inspect_image(&cand.path) else {
            continue;
        };

        let is_current = cand.is_current_desktop || cand.is_current_lockscreen;
        let long_edge = meta.width.max(meta.height);
        if !is_current && (long_edge < min_edge_px || meta.width < 400 || meta.height < 300) {
            continue;
        }

        let thumb = cand.path.to_string_lossy().into_owned();

        if cand.is_current_desktop {
            desktop_thumb = Some(thumb.clone());
        }
        if cand.is_current_lockscreen {
            lockscreen_thumb = Some(thumb.clone());
        }

        let count_key = match cand.source_kind {
            SourceKind::IrisSpotlight => "iris",
            SourceKind::SpotlightAssets => "assets",
            SourceKind::ThemeCache => "themes",
            SourceKind::ExplorerHistory => "history",
            SourceKind::SystemWeb => "web",
            SourceKind::DesktopCurrent => "desktop",
            SourceKind::LockScreenCurrent => "lockscreen",
            SourceKind::Imported
            | SourceKind::OnlineIris
            | SourceKind::OnlineArcLock
            | SourceKind::OnlineBing => "imported",
        };
        *source_counts.entry(count_key).or_insert(0) += 1;

        let filename = cand
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("wallpick_{}.{}", &meta.sha256[..8], meta.ext));

        let collected_id = collected_map.get(&meta.sha256).cloned();

        by_sha
            .entry(meta.sha256.clone())
            .and_modify(|existing| {
                if cand.is_current_desktop {
                    existing.is_current_desktop = true;
                }
                if cand.is_current_lockscreen {
                    existing.is_current_lockscreen = true;
                }
                if cand.source_kind < existing.source_kind {
                    existing.source_kind = cand.source_kind;
                    existing.source_path = cand.path.to_string_lossy().into_owned();
                    existing.filename = filename.clone();
                }
            })
            .or_insert_with(|| DiscoveredItem {
                id: meta.sha256.clone(),
                sha256: meta.sha256.clone(),
                source_path: cand.path.to_string_lossy().into_owned(),
                thumb_path: thumb,
                filename,
                source_kind: cand.source_kind,
                width: meta.width,
                height: meta.height,
                file_size: meta.file_size,
                format: meta.format,
                orientation: meta.orientation,
                modified_at: format_modified(&cand.path),
                is_collected: collected_id.is_some(),
                collected_id,
                is_current_desktop: cand.is_current_desktop,
                is_current_lockscreen: cand.is_current_lockscreen,
            });
    }

    let mut discovered: Vec<DiscoveredItem> = by_sha.into_values().collect();
    discovered.sort_by(|a, b| {
        b.is_current_desktop
            .cmp(&a.is_current_desktop)
            .then_with(|| b.is_current_lockscreen.cmp(&a.is_current_lockscreen))
            .then_with(|| a.source_kind.cmp(&b.source_kind))
            .then_with(|| b.modified_at.cmp(&a.modified_at))
    });

    let sources = vec![
        SourceStatus {
            key: "desktop_reg".into(),
            kind: "registry".into(),
            path_or_reg: r"HKCU\Control Panel\Desktop\WallPaper".into(),
            exists: desktop_reg_path.is_some(),
            item_count: usize::from(desktop_reg_path.is_some()),
            detail: desktop_reg_path.clone().unwrap_or_default(),
        },
        SourceStatus {
            key: "explorer_wallpapers".into(),
            kind: "registry".into(),
            path_or_reg: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers"
                .into(),
            exists: explorer_exists,
            item_count: history_paths.len(),
            detail: format!(
                "BackgroundType={} · History={}",
                background_type
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "-".into()),
                history_paths.len()
            ),
        },
        SourceStatus {
            key: "iris_service".into(),
            kind: "directory".into(),
            path_or_reg: iris_dir
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            exists: iris_dir.as_ref().is_some_and(|p| p.exists()),
            item_count: *source_counts.get("iris").unwrap_or(&0),
            detail: format!(
                "{} raw files -> {} valid wallpapers",
                iris_raw_files.len(),
                source_counts.get("iris").unwrap_or(&0)
            ),
        },
        SourceStatus {
            key: "themes_dir".into(),
            kind: "directory".into(),
            path_or_reg: themes_dir
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            exists: themes_dir.as_ref().is_some_and(|p| p.exists()),
            item_count: *source_counts.get("themes").unwrap_or(&0),
            detail: format!(
                "TranscodedWallpaper={} · Cache={}",
                transcoded_path.as_ref().is_some_and(|p| p.exists()),
                source_counts.get("themes").unwrap_or(&0)
            ),
        },
        SourceStatus {
            key: "spotlight_assets".into(),
            kind: "directory".into(),
            path_or_reg: assets_dir
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            exists: assets_dir.as_ref().is_some_and(|p| p.exists()),
            item_count: *source_counts.get("assets").unwrap_or(&0),
            detail: format!(
                "{} raw assets -> {} valid wallpapers",
                assets_raw_files.len(),
                source_counts.get("assets").unwrap_or(&0)
            ),
        },
        SourceStatus {
            key: "winrt_lockscreen".into(),
            kind: "api".into(),
            path_or_reg: "Windows.System.UserProfile.LockScreen".into(),
            exists: lock_snapshot_path.is_some(),
            item_count: usize::from(lock_snapshot_path.is_some()),
            detail: lock_uri.unwrap_or_else(|| "Stream snapshot".into()),
        },
        SourceStatus {
            key: "windows_run".into(),
            kind: "registry".into(),
            path_or_reg: r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run".into(),
            exists: true,
            item_count: usize::from(auto_start_enabled),
            detail: if auto_start_enabled {
                "WallPick auto-start enabled".into()
            } else {
                "WallPick auto-start disabled".into()
            },
        },
    ];

    let probe = SystemProbeReport {
        current_desktop_path: active_desktop_file.map(|p| p.to_string_lossy().into_owned()),
        current_desktop_thumb: desktop_thumb,
        current_desktop_style: desktop_style,
        current_lockscreen_path: lock_snapshot_path.map(|p| p.to_string_lossy().into_owned()),
        current_lockscreen_thumb: lockscreen_thumb,
        background_type,
        auto_start_enabled,
        sources,
    };

    (probe, discovered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_probe_and_scan_does_not_panic() {
        let base = std::env::temp_dir().join("wallpick_probe_test");
        let thumbs = base.join("thumbs");
        let cache = base.join("cache");
        let _ = fs::remove_dir_all(&base);
        let collected = HashMap::new();

        let (probe, discovered) = probe_and_scan(&thumbs, &cache, &collected, 800);
        assert_eq!(probe.sources.len(), 7);
        // On Windows, C:\Windows\Web\Wallpaper or Screen normally provides at least one wallpaper
        #[cfg(windows)]
        assert!(
            !discovered.is_empty(),
            "expected at least one Windows wallpaper"
        );

        let _ = fs::remove_dir_all(&base);
    }
}
