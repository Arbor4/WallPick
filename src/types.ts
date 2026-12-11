export type SourceKind =
  | "desktop_current"
  | "lockscreen_current"
  | "iris_spotlight"
  | "spotlight_assets"
  | "theme_cache"
  | "explorer_history"
  | "system_web"
  | "imported"
  | "online_iris"
  | "online_arc_lock"
  | "online_bing";

export type Orientation = "landscape" | "portrait" | "square";

export type WallpaperStyle =
  | "fill"
  | "fit"
  | "stretch"
  | "tile"
  | "center"
  | "span";

export interface DiscoveredItem {
  id: string;
  sha256: string;
  source_path: string;
  thumb_path: string;
  filename: string;
  source_kind: SourceKind;
  width: number;
  height: number;
  file_size: number;
  format: string;
  orientation: Orientation;
  modified_at: string;
  is_collected: boolean;
  collected_id: string | null;
  is_current_desktop: boolean;
  is_current_lockscreen: boolean;
}

export interface CollectedItem {
  id: string;
  sha256: string;
  stored_path: string;
  thumb_path: string;
  filename: string;
  original_source: string;
  source_kind: SourceKind;
  width: number;
  height: number;
  file_size: number;
  format: string;
  orientation: Orientation;
  favorite: boolean;
  tags: string[];
  collected_at: string;
}

export interface SourceStatus {
  key: string;
  kind: string;
  path_or_reg: string;
  exists: boolean;
  item_count: number;
  detail: string;
}

export interface SystemProbeReport {
  current_desktop_path: string | null;
  current_desktop_thumb: string | null;
  current_desktop_style: WallpaperStyle;
  current_lockscreen_path: string | null;
  current_lockscreen_thumb: string | null;
  background_type: number | null;
  auto_start_enabled: boolean;
  sources: SourceStatus[];
}

export interface AppSettings {
  language: string;
  theme: string;
  vault_dir: string;
  default_style: WallpaperStyle;
  auto_start: boolean;
  min_edge_px: number;
}

export interface ScanResult {
  probe: SystemProbeReport;
  discovered: DiscoveredItem[];
  collection: CollectedItem[];
  settings: AppSettings;
}

export interface CollectTarget {
  source_path: string;
  source_kind: SourceKind;
}

export interface CollectBatchResult {
  added: number;
  skipped_existing: number;
  failed: number;
}

export type OnlineFeedFilter =
  | "all"
  | "iris_desktop"
  | "arc_lockscreen"
  | "bing_uhd";

export interface OnlineWallpaperItem {
  id: string;
  title: string;
  description: string;
  copyright: string;
  image_url: string;
  preview_url: string;
  source_kind: SourceKind;
  width: number;
  height: number;
  orientation: Orientation;
  is_collected: boolean;
}

export interface OnlineCollectTarget {
  url: string;
  source_kind: SourceKind;
}

export type NavTab =
  | "discover"
  | "online"
  | "collection"
  | "diagnostics"
  | "settings";
