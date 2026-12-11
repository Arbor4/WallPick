use std::collections::HashSet;
use std::time::Duration;

use serde_json::Value;

use crate::image_meta::sha256_hex;
use crate::models::{OnlineFeedFilter, OnlineWallpaperItem, Orientation, SourceKind};

fn build_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) WallPick/0.1")
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {e}"))
}

fn split_market(market: &str) -> (&str, &str) {
    let trimmed = market.trim();
    if let Some((_, country)) = trimmed.split_once('-') {
        (trimmed, country)
    } else {
        ("zh-CN", "CN")
    }
}

fn parse_dims_from_url(url: &str, default_w: u32, default_h: u32) -> (u32, u32) {
    if url.contains("1080x1920") {
        (1080, 1920)
    } else if url.contains("3840x2160") {
        (3840, 2160)
    } else if url.contains("1920x1080") {
        (1920, 1080)
    } else {
        (default_w, default_h)
    }
}

pub fn parse_iris_v4_json(
    body: &Value,
    collected_urls: &HashSet<String>,
) -> Vec<OnlineWallpaperItem> {
    let mut out = Vec::new();
    let Some(items) = body
        .get("batchrsp")
        .and_then(|b| b.get("items"))
        .and_then(|v| v.as_array())
    else {
        return out;
    };

    for entry in items {
        let Some(raw_item) = entry.get("item").and_then(|v| v.as_str()) else {
            continue;
        };
        let Ok(parsed) = serde_json::from_str::<Value>(raw_item) else {
            continue;
        };
        let Some(ad) = parsed.get("ad") else {
            continue;
        };

        let title = ad
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Windows Spotlight")
            .to_string();
        let description = ad
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let copyright = ad
            .get("copyright")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        for (field, orient, def_w, def_h) in [
            ("landscapeImage", Orientation::Landscape, 3840, 2160),
            ("portraitImage", Orientation::Portrait, 1080, 1920),
        ] {
            if let Some(asset_url) = ad
                .get(field)
                .and_then(|o| o.get("asset"))
                .and_then(|u| u.as_str())
            {
                if asset_url.is_empty() || asset_url.contains("_empty.jpg") {
                    continue;
                }
                let (w, h) = parse_dims_from_url(asset_url, def_w, def_h);
                out.push(OnlineWallpaperItem {
                    id: sha256_hex(asset_url.as_bytes()),
                    title: title.clone(),
                    description: description.clone(),
                    copyright: copyright.clone(),
                    image_url: asset_url.to_string(),
                    preview_url: asset_url.to_string(),
                    source_kind: SourceKind::OnlineIris,
                    width: w,
                    height: h,
                    orientation: orient,
                    is_collected: collected_urls.contains(asset_url),
                });
            }
        }
    }

    out
}

pub fn parse_arc_lock_json(
    body: &Value,
    collected_urls: &HashSet<String>,
) -> Vec<OnlineWallpaperItem> {
    let mut out = Vec::new();
    let Some(items) = body
        .get("batchrsp")
        .and_then(|b| b.get("items"))
        .and_then(|v| v.as_array())
    else {
        return out;
    };

    for entry in items {
        let Some(raw_item) = entry.get("item").and_then(|v| v.as_str()) else {
            continue;
        };
        let Ok(parsed) = serde_json::from_str::<Value>(raw_item) else {
            continue;
        };
        let Some(ad) = parsed.get("ad") else {
            continue;
        };

        let title = ad
            .get("title_text")
            .and_then(|o| o.get("tx"))
            .and_then(|v| v.as_str())
            .unwrap_or("Windows Lock Screen")
            .to_string();
        let description = ad
            .get("hs1_title_text")
            .and_then(|o| o.get("tx"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let copyright = ad
            .get("copyright_text")
            .and_then(|o| o.get("tx"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        for (field, orient, def_w, def_h) in [
            (
                "image_fullscreen_001_landscape",
                Orientation::Landscape,
                1920,
                1080,
            ),
            (
                "image_fullscreen_001_portrait",
                Orientation::Portrait,
                1080,
                1920,
            ),
        ] {
            let Some(img_obj) = ad.get(field) else {
                continue;
            };
            let Some(asset_url) = img_obj.get("u").and_then(|u| u.as_str()) else {
                continue;
            };
            let file_size = img_obj
                .get("fileSize")
                .and_then(|s| s.as_str())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            if asset_url.is_empty() || asset_url.contains("_empty.jpg") || file_size <= 4096 {
                continue;
            }

            let w = img_obj
                .get("w")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(def_w);
            let h = img_obj
                .get("h")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(def_h);

            out.push(OnlineWallpaperItem {
                id: sha256_hex(asset_url.as_bytes()),
                title: title.clone(),
                description: description.clone(),
                copyright: copyright.clone(),
                image_url: asset_url.to_string(),
                preview_url: asset_url.to_string(),
                source_kind: SourceKind::OnlineArcLock,
                width: w,
                height: h,
                orientation: orient,
                is_collected: collected_urls.contains(asset_url),
            });
        }
    }

    out
}

pub fn parse_bing_archive_json(
    body: &Value,
    collected_urls: &HashSet<String>,
) -> Vec<OnlineWallpaperItem> {
    let mut out = Vec::new();
    let Some(images) = body.get("images").and_then(|v| v.as_array()) else {
        return out;
    };

    for img in images {
        let Some(urlbase) = img.get("urlbase").and_then(|v| v.as_str()) else {
            continue;
        };
        let image_url = format!("https://www.bing.com{urlbase}_UHD.jpg");
        let preview_url = format!("https://www.bing.com{urlbase}_800x480.jpg");
        let title = img
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Bing Daily")
            .to_string();
        let copyright = img
            .get("copyright")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let startdate = img
            .get("startdate")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        out.push(OnlineWallpaperItem {
            id: sha256_hex(image_url.as_bytes()),
            title,
            description: startdate,
            copyright,
            preview_url,
            is_collected: collected_urls.contains(&image_url),
            image_url,
            source_kind: SourceKind::OnlineBing,
            width: 3840,
            height: 2160,
            orientation: Orientation::Landscape,
        });
    }

    out
}

pub fn fetch_online_feed(
    filter: OnlineFeedFilter,
    market: &str,
    collected_urls: &HashSet<String>,
) -> Result<Vec<OnlineWallpaperItem>, String> {
    let client = build_client()?;
    let (locale, country) = split_market(market);
    let mut results = Vec::new();
    let mut errors = Vec::new();

    if matches!(
        filter,
        OnlineFeedFilter::All | OnlineFeedFilter::IrisDesktop
    ) {
        let url = format!(
            "https://fd.api.iris.microsoft.com/v4/api/selection?placement=88000820&bcnt=4&country={country}&locale={locale}&fmt=json"
        );
        match client.get(&url).send().and_then(|r| r.json::<Value>()) {
            Ok(json) => results.extend(parse_iris_v4_json(&json, collected_urls)),
            Err(e) => errors.push(format!("Iris Spotlight: {e}")),
        }
    }

    if matches!(
        filter,
        OnlineFeedFilter::All | OnlineFeedFilter::ArcLockscreen
    ) {
        let url = format!(
            "https://arc.msn.com/v3/Delivery/Placement?pid=338387&fmt=json&cdm=1&lc={locale}&ctry={country}"
        );
        match client.get(&url).send().and_then(|r| r.json::<Value>()) {
            Ok(json) => results.extend(parse_arc_lock_json(&json, collected_urls)),
            Err(e) => errors.push(format!("Lock Spotlight: {e}")),
        }
    }

    if matches!(filter, OnlineFeedFilter::All | OnlineFeedFilter::BingUhd) {
        for idx in [0, 8] {
            let url = format!(
                "https://www.bing.com/HPImageArchive.aspx?format=js&idx={idx}&n=8&uhd=1&mkt={locale}"
            );
            match client.get(&url).send().and_then(|r| r.json::<Value>()) {
                Ok(json) => results.extend(parse_bing_archive_json(&json, collected_urls)),
                Err(e) => errors.push(format!("Bing Daily (idx={idx}): {e}")),
            }
        }
    }

    if results.is_empty() && !errors.is_empty() {
        return Err(errors.join(" | "));
    }

    // Deduplicate by image_url while keeping order
    let mut seen = HashSet::new();
    results.retain(|item| seen.insert(item.image_url.clone()));

    Ok(results)
}

pub fn download_image_bytes(url: &str) -> Result<Vec<u8>, String> {
    let client = build_client()?;
    let resp = client
        .get(url)
        .send()
        .map_err(|e| format!("Network request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {} while downloading {url}", resp.status()));
    }
    let bytes = resp
        .bytes()
        .map_err(|e| format!("Failed to read response bytes: {e}"))?;
    Ok(bytes.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_iris_v4_and_skip_empty() {
        let sample = serde_json::json!({
            "batchrsp": {
                "items": [
                    {
                        "item": serde_json::json!({
                            "ad": {
                                "title": "Whitehaven Beach",
                                "description": "Coral Sea",
                                "copyright": "Getty Images",
                                "landscapeImage": { "asset": "https://res.public.onecdn.static.microsoft/creativeservice/sample_3840x2160.jpg" },
                                "portraitImage": { "asset": "https://res.public.onecdn.static.microsoft/creativeservice/sample_1080x1920.jpg" }
                            }
                        }).to_string()
                    }
                ]
            }
        });
        let collected = HashSet::new();
        let items = parse_iris_v4_json(&sample, &collected);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].width, 3840);
        assert_eq!(items[0].orientation, Orientation::Landscape);
        assert_eq!(items[1].width, 1080);
        assert_eq!(items[1].orientation, Orientation::Portrait);
    }

    #[test]
    fn test_parse_arc_lock_skips_736b_empty_slots() {
        let sample = serde_json::json!({
            "batchrsp": {
                "items": [
                    {
                        "item": serde_json::json!({
                            "ad": {
                                "title_text": { "tx": "Gadisar Lake" },
                                "copyright_text": { "tx": "Getty" },
                                "image_fullscreen_001_landscape": {
                                    "w": "1920", "h": "1080", "fileSize": "942941",
                                    "u": "https://res.public.onecdn.static.microsoft/creativeservice/real_1920x1080.jpg"
                                },
                                "image_fullscreen_002_landscape": {
                                    "w": "1920", "h": "1200", "fileSize": "736",
                                    "u": "https://res.public.onecdn.static.microsoft/creativeservice/stub_empty.jpg"
                                }
                            }
                        }).to_string()
                    }
                ]
            }
        });
        let items = parse_arc_lock_json(&sample, &HashSet::new());
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Gadisar Lake");
        assert_eq!(items[0].source_kind, SourceKind::OnlineArcLock);
    }

    #[test]
    fn test_parse_bing_archive() {
        let sample = serde_json::json!({
            "images": [
                {
                    "startdate": "20261211",
                    "title": "Poinsettia",
                    "copyright": "Getty Images",
                    "urlbase": "/th?id=OHR.Poinsettia_ZH-CN123"
                }
            ]
        });
        let items = parse_bing_archive_json(&sample, &HashSet::new());
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].image_url,
            "https://www.bing.com/th?id=OHR.Poinsettia_ZH-CN123_UHD.jpg"
        );
    }
}
