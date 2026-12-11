import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  CollectBatchResult,
  CollectTarget,
  CollectedItem,
  OnlineCollectTarget,
  OnlineFeedFilter,
  OnlineWallpaperItem,
  ScanResult,
  SourceKind,
  WallpaperStyle,
} from "./types";

export function wallImgUrl(
  filePath: string | null | undefined,
  thumbSha256?: string,
): string {
  if (!filePath) return "";
  // On Windows WebView2, custom schemes resolve under http://<scheme>.localhost/
  const base = `http://wallimg.localhost/?path=${encodeURIComponent(filePath)}`;
  return thumbSha256 ? `${base}&thumb=${encodeURIComponent(thumbSha256)}` : base;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export async function scanWallpapers(): Promise<ScanResult> {
  return invoke<ScanResult>("scan_wallpapers");
}

export async function collectWallpaper(
  sourcePath: string,
  sourceKind: SourceKind,
): Promise<CollectedItem> {
  return invoke<CollectedItem>("collect_wallpaper", { sourcePath, sourceKind });
}

export async function collectWallpapersBatch(
  targets: CollectTarget[],
): Promise<CollectBatchResult> {
  return invoke<CollectBatchResult>("collect_wallpapers_batch", { targets });
}

export async function importLocalImages(
  paths: string[],
): Promise<CollectBatchResult> {
  return invoke<CollectBatchResult>("import_local_images", { paths });
}

export async function toggleFavorite(id: string): Promise<CollectedItem> {
  return invoke<CollectedItem>("toggle_favorite", { id });
}

export async function updateItemTags(
  id: string,
  tags: string[],
): Promise<CollectedItem> {
  return invoke<CollectedItem>("update_item_tags", { id, tags });
}

export async function removeCollectedItem(
  id: string,
  deleteFile: boolean,
): Promise<void> {
  return invoke<void>("remove_collected_item", { id, deleteFile });
}

export async function exportWallpaper(
  sourcePath: string,
  destPath: string,
): Promise<void> {
  return invoke<void>("export_wallpaper", { sourcePath, destPath });
}

export async function setDesktopWallpaper(
  path: string,
  style?: WallpaperStyle,
): Promise<void> {
  return invoke<void>("set_desktop_wallpaper", { path, style: style ?? null });
}

export async function setLockScreen(path: string): Promise<void> {
  return invoke<void>("set_lock_screen", { path });
}

export async function openInExplorer(path: string): Promise<void> {
  return invoke<void>("open_in_explorer", { path });
}

export async function updateSettings(
  settings: AppSettings,
): Promise<AppSettings> {
  return invoke<AppSettings>("update_settings", { settings });
}

export async function fetchOnlineWallpapers(
  feed: OnlineFeedFilter,
  market: string,
): Promise<OnlineWallpaperItem[]> {
  return invoke<OnlineWallpaperItem[]>("fetch_online_wallpapers", {
    feed,
    market,
  });
}

export async function collectOnlineWallpaper(
  url: string,
  sourceKind: SourceKind,
): Promise<CollectedItem> {
  return invoke<CollectedItem>("collect_online_wallpaper", {
    url,
    sourceKind,
  });
}

export async function collectOnlineBatch(
  targets: OnlineCollectTarget[],
): Promise<CollectBatchResult> {
  return invoke<CollectBatchResult>("collect_online_batch", { targets });
}

export async function applyOnlineWallpaper(
  url: string,
  sourceKind: SourceKind,
  target: "desktop" | "lockscreen",
  style?: WallpaperStyle,
): Promise<CollectedItem> {
  return invoke<CollectedItem>("apply_online_wallpaper", {
    url,
    sourceKind,
    target,
    style: style ?? null,
  });
}
