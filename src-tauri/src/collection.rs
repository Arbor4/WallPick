use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use directories::{ProjectDirs, UserDirs};

use crate::image_meta::{inspect_image, inspect_image_bytes, ImageMeta};
use crate::models::{
    AppSettings, CollectBatchResult, CollectTarget, CollectedItem, ScanResult, SourceKind,
    WallpaperStyle,
};
use crate::windows_apply::set_auto_start;
use crate::windows_sources::probe_and_scan;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub thumbs_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub default_vault_dir: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Self {
        let data_dir = ProjectDirs::from("io.github", "wallpick", "WallPick")
            .map(|d| d.data_local_dir().to_path_buf())
            .unwrap_or_else(|| {
                std::env::var_os("LOCALAPPDATA")
                    .map(PathBuf::from)
                    .unwrap_or_else(std::env::temp_dir)
                    .join("WallPick")
            });

        let default_vault_dir = UserDirs::new()
            .and_then(|u| u.picture_dir().map(|p| p.join("WallPick")))
            .unwrap_or_else(|| data_dir.join("collection"));

        Self {
            thumbs_dir: data_dir.join("thumbs"),
            cache_dir: data_dir.join("cache"),
            data_dir,
            default_vault_dir,
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }

    pub fn library_file(&self) -> PathBuf {
        self.data_dir.join("library.json")
    }
}

pub struct VaultStore {
    pub paths: AppPaths,
    pub settings: AppSettings,
    pub collection: Vec<CollectedItem>,
}

impl VaultStore {
    pub fn load_or_init() -> Self {
        let paths = AppPaths::resolve();
        let _ = fs::create_dir_all(&paths.data_dir);
        let _ = fs::create_dir_all(&paths.thumbs_dir);
        let _ = fs::create_dir_all(&paths.cache_dir);

        let settings = fs::read_to_string(paths.settings_file())
            .ok()
            .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
            .unwrap_or_else(|| AppSettings {
                language: "zh-CN".to_string(),
                theme: "system".to_string(),
                vault_dir: paths.default_vault_dir.to_string_lossy().into_owned(),
                default_style: WallpaperStyle::Fill,
                auto_start: false,
                min_edge_px: 800,
            });

        let _ = fs::create_dir_all(&settings.vault_dir);

        let mut collection: Vec<CollectedItem> = fs::read_to_string(paths.library_file())
            .ok()
            .and_then(|raw| serde_json::from_str::<Vec<CollectedItem>>(&raw).ok())
            .unwrap_or_default();

        // Keep only entries whose stored file still exists on disk
        collection.retain(|item| Path::new(&item.stored_path).exists());

        let store = Self {
            paths,
            settings,
            collection,
        };
        let _ = store.save_settings();
        let _ = store.save_library();
        store
    }

    pub fn save_settings(&self) -> Result<(), String> {
        fs::create_dir_all(&self.paths.data_dir)
            .map_err(|e| format!("Failed to create data dir: {e}"))?;
        let data = serde_json::to_string_pretty(&self.settings)
            .map_err(|e| format!("Failed to serialize settings: {e}"))?;
        fs::write(self.paths.settings_file(), data)
            .map_err(|e| format!("Failed to write settings.json: {e}"))
    }

    pub fn save_library(&self) -> Result<(), String> {
        fs::create_dir_all(&self.paths.data_dir)
            .map_err(|e| format!("Failed to create data dir: {e}"))?;
        let data = serde_json::to_string_pretty(&self.collection)
            .map_err(|e| format!("Failed to serialize library: {e}"))?;
        fs::write(self.paths.library_file(), data)
            .map_err(|e| format!("Failed to write library.json: {e}"))
    }

    pub fn collected_sha_map(&self) -> HashMap<String, String> {
        self.collection
            .iter()
            .map(|c| (c.sha256.clone(), c.id.clone()))
            .collect()
    }

    pub fn collected_source_urls(&self) -> HashSet<String> {
        self.collection
            .iter()
            .map(|c| c.original_source.clone())
            .collect()
    }

    pub fn scan_all(&mut self) -> ScanResult {
        // Reconcile missing files before scanning
        self.collection
            .retain(|item| Path::new(&item.stored_path).exists());
        let sha_map = self.collected_sha_map();
        let (probe, discovered) = probe_and_scan(
            &self.paths.thumbs_dir,
            &self.paths.cache_dir,
            &sha_map,
            self.settings.min_edge_px,
        );
        self.settings.auto_start = probe.auto_start_enabled;

        ScanResult {
            probe,
            discovered,
            collection: self.collection.clone(),
            settings: self.settings.clone(),
        }
    }

    pub fn collect_single(
        &mut self,
        source_path: &Path,
        source_kind: SourceKind,
    ) -> Result<(CollectedItem, bool), String> {
        let meta = inspect_image(source_path)?;
        self.collect_from_meta(
            meta,
            source_path.to_string_lossy().into_owned(),
            source_kind,
        )
    }

    pub fn collect_from_bytes(
        &mut self,
        bytes: Vec<u8>,
        original_source: String,
        source_kind: SourceKind,
    ) -> Result<(CollectedItem, bool), String> {
        let meta = inspect_image_bytes(bytes)?;
        self.collect_from_meta(meta, original_source, source_kind)
    }

    fn collect_from_meta(
        &mut self,
        meta: ImageMeta,
        original_source: String,
        source_kind: SourceKind,
    ) -> Result<(CollectedItem, bool), String> {
        if let Some(existing) = self.collection.iter().find(|c| c.sha256 == meta.sha256) {
            return Ok((existing.clone(), false));
        }

        let vault_dir = PathBuf::from(&self.settings.vault_dir);
        fs::create_dir_all(&vault_dir)
            .map_err(|e| format!("Failed to create vault dir {}: {e}", vault_dir.display()))?;

        let prefix = match source_kind {
            SourceKind::LockScreenCurrent | SourceKind::SpotlightAssets => "lockscreen",
            SourceKind::IrisSpotlight | SourceKind::OnlineIris => "spotlight",
            SourceKind::OnlineArcLock => "lockspot",
            SourceKind::OnlineBing => "bing",
            SourceKind::DesktopCurrent => "desktop",
            SourceKind::ThemeCache => "theme",
            SourceKind::ExplorerHistory => "history",
            SourceKind::SystemWeb => "windows",
            SourceKind::Imported => "import",
        };
        let target_name = format!(
            "{prefix}_{}_{}x{}.{}",
            &meta.sha256[..10],
            meta.width,
            meta.height,
            meta.ext
        );
        let dest_path = vault_dir.join(&target_name);
        if !dest_path.exists() {
            fs::write(&dest_path, &meta.bytes)
                .map_err(|e| format!("Failed to write {}: {e}", dest_path.display()))?;
        }

        let thumb_path = dest_path.to_string_lossy().into_owned();

        let item = CollectedItem {
            id: meta.sha256.clone(),
            sha256: meta.sha256,
            stored_path: dest_path.to_string_lossy().into_owned(),
            thumb_path,
            filename: target_name,
            original_source,
            source_kind,
            width: meta.width,
            height: meta.height,
            file_size: meta.file_size,
            format: meta.format,
            orientation: meta.orientation,
            favorite: false,
            tags: Vec::new(),
            collected_at: Utc::now().to_rfc3339(),
        };

        self.collection.insert(0, item.clone());
        self.save_library()?;
        Ok((item, true))
    }

    pub fn collect_many(&mut self, targets: Vec<CollectTarget>) -> CollectBatchResult {
        let mut added = 0;
        let mut skipped_existing = 0;
        let mut failed = 0;

        for target in targets {
            match self.collect_single(Path::new(&target.source_path), target.source_kind) {
                Ok((_, true)) => added += 1,
                Ok((_, false)) => skipped_existing += 1,
                Err(_) => failed += 1,
            }
        }

        CollectBatchResult {
            added,
            skipped_existing,
            failed,
        }
    }

    pub fn toggle_favorite(&mut self, id: &str) -> Result<CollectedItem, String> {
        let idx = self
            .collection
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| "Item not found in collection".to_string())?;
        self.collection[idx].favorite = !self.collection[idx].favorite;
        let updated = self.collection[idx].clone();
        self.save_library()?;
        Ok(updated)
    }

    pub fn update_tags(&mut self, id: &str, tags: Vec<String>) -> Result<CollectedItem, String> {
        let idx = self
            .collection
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| "Item not found in collection".to_string())?;
        let cleaned: Vec<String> = tags
            .into_iter()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        self.collection[idx].tags = cleaned;
        let updated = self.collection[idx].clone();
        self.save_library()?;
        Ok(updated)
    }

    pub fn remove_item(&mut self, id: &str, delete_file: bool) -> Result<(), String> {
        let idx = self
            .collection
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| "Item not found in collection".to_string())?;
        let removed = self.collection.remove(idx);
        if delete_file {
            let p = Path::new(&removed.stored_path);
            if p.exists() {
                fs::remove_file(p)
                    .map_err(|e| format!("Failed to delete file {}: {e}", p.display()))?;
            }
        }
        self.save_library()
    }

    pub fn export_item(&self, source_path: &str, dest_path: &str) -> Result<(), String> {
        fs::copy(source_path, dest_path)
            .map_err(|e| format!("Failed to export image to {dest_path}: {e}"))?;
        Ok(())
    }

    pub fn update_settings(&mut self, mut next: AppSettings) -> Result<AppSettings, String> {
        if next.vault_dir.trim().is_empty() {
            next.vault_dir = self.paths.default_vault_dir.to_string_lossy().into_owned();
        }
        fs::create_dir_all(&next.vault_dir)
            .map_err(|e| format!("Invalid vault directory {}: {e}", next.vault_dir))?;

        if next.auto_start != self.settings.auto_start {
            next.auto_start = set_auto_start(next.auto_start)?;
        }

        if next.min_edge_px < 200 {
            next.min_edge_px = 200;
        }

        self.settings = next.clone();
        self.save_settings()?;
        Ok(next)
    }
}
