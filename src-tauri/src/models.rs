use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    DesktopCurrent,
    LockScreenCurrent,
    IrisSpotlight,
    SpotlightAssets,
    ThemeCache,
    ExplorerHistory,
    SystemWeb,
    Imported,
    OnlineIris,
    OnlineArcLock,
    OnlineBing,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    Landscape,
    Portrait,
    Square,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum WallpaperStyle {
    #[default]
    Fill,
    Fit,
    Stretch,
    Tile,
    Center,
    Span,
}

impl WallpaperStyle {
    pub fn from_registry(style: &str, tile: &str) -> Self {
        if tile == "1" {
            return Self::Tile;
        }
        match style {
            "10" => Self::Fill,
            "6" => Self::Fit,
            "2" => Self::Stretch,
            "0" => Self::Center,
            "22" => Self::Span,
            _ => Self::Fill,
        }
    }

    pub fn to_registry_pair(self) -> (&'static str, &'static str) {
        match self {
            Self::Fill => ("10", "0"),
            Self::Fit => ("6", "0"),
            Self::Stretch => ("2", "0"),
            Self::Tile => ("0", "1"),
            Self::Center => ("0", "0"),
            Self::Span => ("22", "0"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredItem {
    pub id: String,
    pub sha256: String,
    pub source_path: String,
    pub thumb_path: String,
    pub filename: String,
    pub source_kind: SourceKind,
    pub width: u32,
    pub height: u32,
    pub file_size: u64,
    pub format: String,
    pub orientation: Orientation,
    pub modified_at: String,
    pub is_collected: bool,
    pub collected_id: Option<String>,
    pub is_current_desktop: bool,
    pub is_current_lockscreen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectedItem {
    pub id: String,
    pub sha256: String,
    pub stored_path: String,
    pub thumb_path: String,
    pub filename: String,
    pub original_source: String,
    pub source_kind: SourceKind,
    pub width: u32,
    pub height: u32,
    pub file_size: u64,
    pub format: String,
    pub orientation: Orientation,
    pub favorite: bool,
    pub tags: Vec<String>,
    pub collected_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceStatus {
    pub key: String,
    pub kind: String,
    pub path_or_reg: String,
    pub exists: bool,
    pub item_count: usize,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemProbeReport {
    pub current_desktop_path: Option<String>,
    pub current_desktop_thumb: Option<String>,
    pub current_desktop_style: WallpaperStyle,
    pub current_lockscreen_path: Option<String>,
    pub current_lockscreen_thumb: Option<String>,
    pub background_type: Option<u32>,
    pub auto_start_enabled: bool,
    pub sources: Vec<SourceStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub language: String,
    pub theme: String,
    pub vault_dir: String,
    pub default_style: WallpaperStyle,
    pub auto_start: bool,
    pub min_edge_px: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub probe: SystemProbeReport,
    pub discovered: Vec<DiscoveredItem>,
    pub collection: Vec<CollectedItem>,
    pub settings: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectTarget {
    pub source_path: String,
    pub source_kind: SourceKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectBatchResult {
    pub added: usize,
    pub skipped_existing: usize,
    pub failed: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OnlineFeedFilter {
    All,
    IrisDesktop,
    ArcLockscreen,
    BingUhd,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineWallpaperItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub copyright: String,
    pub image_url: String,
    pub preview_url: String,
    pub source_kind: SourceKind,
    pub width: u32,
    pub height: u32,
    pub orientation: Orientation,
    pub is_collected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineCollectTarget {
    pub url: String,
    pub source_kind: SourceKind,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallpaper_style_registry_roundtrip() {
        let cases = [
            (WallpaperStyle::Fill, "10", "0"),
            (WallpaperStyle::Fit, "6", "0"),
            (WallpaperStyle::Stretch, "2", "0"),
            (WallpaperStyle::Tile, "0", "1"),
            (WallpaperStyle::Center, "0", "0"),
            (WallpaperStyle::Span, "22", "0"),
        ];
        for (variant, style_val, tile_val) in cases {
            assert_eq!(variant.to_registry_pair(), (style_val, tile_val));
            assert_eq!(WallpaperStyle::from_registry(style_val, tile_val), variant);
        }
    }
}
