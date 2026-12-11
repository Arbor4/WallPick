mod collection;
mod image_meta;
mod models;
mod online_feeds;
mod windows_apply;
mod windows_sources;

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use tauri::http::{header, Response, StatusCode};
use tauri::State;

use crate::collection::VaultStore;
use crate::image_meta::{get_or_create_thumbnail_bytes, sniff_mime_type};
use crate::models::{
    AppSettings, CollectBatchResult, CollectTarget, CollectedItem, OnlineCollectTarget,
    OnlineFeedFilter, OnlineWallpaperItem, ScanResult, SourceKind, WallpaperStyle,
};
use crate::online_feeds::{download_image_bytes, fetch_online_feed};
use crate::windows_apply::{apply_desktop_wallpaper, apply_lock_screen, reveal_in_explorer};

struct AppState {
    store: Arc<Mutex<VaultStore>>,
}

#[tauri::command]
fn scan_wallpapers(state: State<'_, AppState>) -> Result<ScanResult, String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    Ok(store.scan_all())
}

#[tauri::command]
fn collect_wallpaper(
    state: State<'_, AppState>,
    source_path: String,
    source_kind: SourceKind,
) -> Result<CollectedItem, String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    let (item, _) = store.collect_single(Path::new(&source_path), source_kind)?;
    Ok(item)
}

#[tauri::command]
fn collect_wallpapers_batch(
    state: State<'_, AppState>,
    targets: Vec<CollectTarget>,
) -> Result<CollectBatchResult, String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    Ok(store.collect_many(targets))
}

#[tauri::command]
fn import_local_images(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<CollectBatchResult, String> {
    let targets = paths
        .into_iter()
        .map(|p| CollectTarget {
            source_path: p,
            source_kind: SourceKind::Imported,
        })
        .collect();
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    Ok(store.collect_many(targets))
}

#[tauri::command]
fn toggle_favorite(state: State<'_, AppState>, id: String) -> Result<CollectedItem, String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    store.toggle_favorite(&id)
}

#[tauri::command]
fn update_item_tags(
    state: State<'_, AppState>,
    id: String,
    tags: Vec<String>,
) -> Result<CollectedItem, String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    store.update_tags(&id, tags)
}

#[tauri::command]
fn remove_collected_item(
    state: State<'_, AppState>,
    id: String,
    delete_file: bool,
) -> Result<(), String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    store.remove_item(&id, delete_file)
}

#[tauri::command]
fn export_wallpaper(
    state: State<'_, AppState>,
    source_path: String,
    dest_path: String,
) -> Result<(), String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    store.export_item(&source_path, &dest_path)
}

#[tauri::command]
fn set_desktop_wallpaper(
    state: State<'_, AppState>,
    path: String,
    style: Option<WallpaperStyle>,
) -> Result<(), String> {
    let (default_style, cache_dir) = {
        let store = state
            .store
            .lock()
            .map_err(|_| "State lock poisoned".to_string())?;
        (store.settings.default_style, store.paths.cache_dir.clone())
    };
    apply_desktop_wallpaper(Path::new(&path), style.unwrap_or(default_style), &cache_dir)
}

#[tauri::command]
fn set_lock_screen(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let cache_dir = {
        let store = state
            .store
            .lock()
            .map_err(|_| "State lock poisoned".to_string())?;
        store.paths.cache_dir.clone()
    };
    apply_lock_screen(Path::new(&path), &cache_dir)
}

#[tauri::command]
fn open_in_explorer(path: String) -> Result<(), String> {
    reveal_in_explorer(&path)
}

#[tauri::command]
fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "State lock poisoned".to_string())?;
    store.update_settings(settings)
}

#[tauri::command]
async fn fetch_online_wallpapers(
    state: State<'_, AppState>,
    feed: OnlineFeedFilter,
    market: String,
) -> Result<Vec<OnlineWallpaperItem>, String> {
    let collected_urls = {
        let store = state
            .store
            .lock()
            .map_err(|_| "State lock poisoned".to_string())?;
        store.collected_source_urls()
    };
    tauri::async_runtime::spawn_blocking(move || fetch_online_feed(feed, &market, &collected_urls))
        .await
        .map_err(|e| format!("Online fetch task failed: {e}"))?
}

#[tauri::command]
async fn collect_online_wallpaper(
    state: State<'_, AppState>,
    url: String,
    source_kind: SourceKind,
) -> Result<CollectedItem, String> {
    let store_arc = Arc::clone(&state.store);
    tauri::async_runtime::spawn_blocking(move || {
        let bytes = download_image_bytes(&url)?;
        let mut store = store_arc
            .lock()
            .map_err(|_| "State lock poisoned".to_string())?;
        let (item, _) = store.collect_from_bytes(bytes, url, source_kind)?;
        Ok(item)
    })
    .await
    .map_err(|e| format!("Online collect task failed: {e}"))?
}

#[tauri::command]
async fn collect_online_batch(
    state: State<'_, AppState>,
    targets: Vec<OnlineCollectTarget>,
) -> Result<CollectBatchResult, String> {
    let store_arc = Arc::clone(&state.store);
    tauri::async_runtime::spawn_blocking(move || {
        let mut added = 0;
        let mut skipped_existing = 0;
        let mut failed = 0;

        for target in targets {
            match download_image_bytes(&target.url) {
                Ok(bytes) => {
                    let mut store = store_arc
                        .lock()
                        .map_err(|_| "State lock poisoned".to_string())?;
                    match store.collect_from_bytes(bytes, target.url, target.source_kind) {
                        Ok((_, true)) => added += 1,
                        Ok((_, false)) => skipped_existing += 1,
                        Err(_) => failed += 1,
                    }
                }
                Err(_) => failed += 1,
            }
        }

        Ok(CollectBatchResult {
            added,
            skipped_existing,
            failed,
        })
    })
    .await
    .map_err(|e| format!("Online batch task failed: {e}"))?
}

#[tauri::command]
async fn apply_online_wallpaper(
    state: State<'_, AppState>,
    url: String,
    source_kind: SourceKind,
    target: String,
    style: Option<WallpaperStyle>,
) -> Result<CollectedItem, String> {
    let store_arc = Arc::clone(&state.store);
    tauri::async_runtime::spawn_blocking(move || {
        let bytes = download_image_bytes(&url)?;
        let (item, default_style, cache_dir) = {
            let mut store = store_arc
                .lock()
                .map_err(|_| "State lock poisoned".to_string())?;
            let (item, _) = store.collect_from_bytes(bytes, url, source_kind)?;
            (
                item,
                store.settings.default_style,
                store.paths.cache_dir.clone(),
            )
        };
        if target == "lockscreen" {
            apply_lock_screen(Path::new(&item.stored_path), &cache_dir)?;
        } else {
            apply_desktop_wallpaper(
                Path::new(&item.stored_path),
                style.unwrap_or(default_style),
                &cache_dir,
            )?;
        }
        Ok(item)
    })
    .await
    .map_err(|e| format!("Online apply task failed: {e}"))?
}

fn build_wallimg_response(uri: &str, thumbs_dir: &Path) -> Response<Vec<u8>> {
    let query = uri.split('?').nth(1).unwrap_or("");
    let mut encoded_path = "";
    let mut thumb_sha: Option<&str> = None;
    for kv in query.split('&') {
        if let Some(v) = kv.strip_prefix("path=") {
            encoded_path = v;
        } else if let Some(v) = kv.strip_prefix("thumb=") {
            if !v.is_empty() {
                thumb_sha = Some(v);
            }
        }
    }

    let Ok(decoded) = urlencoding::decode(encoded_path) else {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Vec::new())
            .unwrap();
    };

    let path = Path::new(decoded.as_ref());
    if let Some(sha) = thumb_sha {
        if let Ok(thumb_bytes) = get_or_create_thumbnail_bytes(path, sha, thumbs_dir) {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/jpeg")
                .header(header::CACHE_CONTROL, "public, max-age=86400")
                .body(thumb_bytes)
                .unwrap();
        }
    }

    let Ok(bytes) = fs::read(path) else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new())
            .unwrap();
    };

    let mime = sniff_mime_type(&bytes);
    if mime == "application/octet-stream" {
        return Response::builder()
            .status(StatusCode::UNSUPPORTED_MEDIA_TYPE)
            .body(Vec::new())
            .unwrap();
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "public, max-age=3600")
        .body(bytes)
        .unwrap()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = VaultStore::load_or_init();
    let proto_thumbs_dir = store.paths.thumbs_dir.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            store: Arc::new(Mutex::new(store)),
        })
        .register_uri_scheme_protocol("wallimg", move |_ctx, req| {
            build_wallimg_response(&req.uri().to_string(), &proto_thumbs_dir)
        })
        .invoke_handler(tauri::generate_handler![
            scan_wallpapers,
            collect_wallpaper,
            collect_wallpapers_batch,
            import_local_images,
            toggle_favorite,
            update_item_tags,
            remove_collected_item,
            export_wallpaper,
            set_desktop_wallpaper,
            set_lock_screen,
            open_in_explorer,
            update_settings,
            fetch_online_wallpapers,
            collect_online_wallpaper,
            collect_online_batch,
            apply_online_wallpaper,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WallPick");
}
