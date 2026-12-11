import {
  Bookmark,
  Check,
  Lock,
  Monitor,
  Star,
} from "lucide-react";
import { formatBytes, wallImgUrl } from "../api";
import type { TranslationDict } from "../i18n/locales/zhCN";
import type { SourceKind } from "../types";

export interface GalleryCardItem {
  id: string;
  sha256: string;
  filePath: string;
  thumbPath: string;
  filename: string;
  sourceKind: SourceKind;
  width: number;
  height: number;
  fileSize: number;
  format: string;
  isCollected: boolean;
  isFavorite?: boolean;
  isCurrentDesktop?: boolean;
  isCurrentLockscreen?: boolean;
  tags?: string[];
}

interface WallpaperGridProps {
  items: GalleryCardItem[];
  onSelect: (item: GalleryCardItem) => void;
  onCollect?: (item: GalleryCardItem) => void;
  onToggleFavorite?: (item: GalleryCardItem) => void;
  onSetDesktop: (item: GalleryCardItem) => void;
  onSetLockScreen: (item: GalleryCardItem) => void;
  t: TranslationDict;
}

export function WallpaperGrid({
  items,
  onSelect,
  onCollect,
  onToggleFavorite,
  onSetDesktop,
  onSetLockScreen,
  t,
}: WallpaperGridProps) {
  return (
    <div className="gallery-grid">
      {items.map((item) => {
        const badgeText = t.badges[item.sourceKind];
        return (
          <article key={item.id} className="wall-card">
            <div
              className="wall-thumb-wrap"
              onClick={() => onSelect(item)}
              role="button"
              tabIndex={0}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  onSelect(item);
                }
              }}
            >
              <img
                src={wallImgUrl(item.filePath, item.sha256)}
                alt={item.filename}
                loading="lazy"
                className="wall-thumb"
              />

              <div className="wall-top-badges">
                {item.isCurrentDesktop && (
                  <span className="pill pill-accent">
                    {t.badges.desktop_current}
                  </span>
                )}
                {item.isCurrentLockscreen && (
                  <span className="pill pill-ink">
                    {t.badges.lockscreen_current}
                  </span>
                )}
                {!item.isCurrentDesktop && !item.isCurrentLockscreen && (
                  <span className="pill pill-subtle">{badgeText}</span>
                )}
              </div>

              {onToggleFavorite && (
                <button
                  type="button"
                  className={`fav-btn ${item.isFavorite ? "is-fav" : ""}`}
                  onClick={(e) => {
                    e.stopPropagation();
                    onToggleFavorite(item);
                  }}
                  title={item.isFavorite ? t.common.unfavorite : t.common.favorite}
                >
                  <Star
                    size={14}
                    fill={item.isFavorite ? "currentColor" : "none"}
                  />
                </button>
              )}

              <div
                className="wall-hover-bar"
                onClick={(e) => e.stopPropagation()}
              >
                <button
                  type="button"
                  className="card-action-btn"
                  onClick={() => onSetDesktop(item)}
                  title={t.common.setDesktop}
                >
                  <Monitor size={13} />
                  <span>{t.common.setDesktop}</span>
                </button>
                <button
                  type="button"
                  className="card-action-btn"
                  onClick={() => onSetLockScreen(item)}
                  title={t.common.setLock}
                >
                  <Lock size={13} />
                  <span>{t.common.setLock}</span>
                </button>
                {onCollect && (
                  <button
                    type="button"
                    className={`card-action-btn ${
                      item.isCollected ? "is-saved" : "is-primary"
                    }`}
                    onClick={() => !item.isCollected && onCollect(item)}
                    disabled={item.isCollected}
                    title={
                      item.isCollected ? t.common.collected : t.common.collect
                    }
                  >
                    {item.isCollected ? (
                      <Check size={13} />
                    ) : (
                      <Bookmark size={13} />
                    )}
                    <span>
                      {item.isCollected ? t.common.collected : t.common.collect}
                    </span>
                  </button>
                )}
              </div>
            </div>

            <div className="wall-meta" onClick={() => onSelect(item)}>
              <div className="wall-meta-primary">
                <span className="wall-dims tabular">
                  {item.width} × {item.height}
                </span>
                <span className="wall-format tabular">
                  {item.format} · {formatBytes(item.fileSize)}
                </span>
              </div>
              <div className="wall-meta-sub" title={item.filename}>
                {item.filename}
              </div>
            </div>
          </article>
        );
      })}
    </div>
  );
}
