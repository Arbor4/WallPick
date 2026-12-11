import { useState } from "react";
import {
  Bookmark,
  BookmarkPlus,
  Check,
  Globe,
  Lock,
  Monitor,
  RefreshCw,
  X,
} from "lucide-react";
import { formatMsg } from "../i18n";
import type { TranslationDict } from "../i18n/locales/zhCN";
import type {
  OnlineFeedFilter,
  OnlineWallpaperItem,
  Orientation,
} from "../types";

interface OnlineViewProps {
  items: OnlineWallpaperItem[];
  loading: boolean;
  feed: OnlineFeedFilter;
  market: string;
  onChangeFeed: (feed: OnlineFeedFilter) => void;
  onChangeMarket: (market: string) => void;
  onFetchMore: () => void;
  onCollectOne: (item: OnlineWallpaperItem) => void;
  onCollectAll: (items: OnlineWallpaperItem[]) => void;
  onApplyDesktop: (item: OnlineWallpaperItem) => void;
  onApplyLockScreen: (item: OnlineWallpaperItem) => void;
  t: TranslationDict;
}

export function OnlineView({
  items,
  loading,
  feed,
  market,
  onChangeFeed,
  onChangeMarket,
  onFetchMore,
  onCollectOne,
  onCollectAll,
  onApplyDesktop,
  onApplyLockScreen,
  t,
}: OnlineViewProps) {
  const [orientationFilter, setOrientationFilter] = useState<
    "all" | Orientation
  >("all");
  const [previewItem, setPreviewItem] = useState<OnlineWallpaperItem | null>(
    null,
  );

  const filtered = items.filter((it) =>
    orientationFilter === "all" ? true : it.orientation === orientationFilter,
  );
  const uncollected = filtered.filter((it) => !it.is_collected);

  return (
    <div className="page-container">
      <header className="page-header">
        <div>
          <h1>{t.online.title}</h1>
          <p className="page-subtitle tabular">
            {formatMsg(t.online.summary, { total: items.length })}
          </p>
        </div>
        <div className="header-actions">
          <button
            type="button"
            className="btn btn-secondary"
            onClick={onFetchMore}
            disabled={loading}
          >
            <RefreshCw size={15} className={loading ? "spin" : ""} />
            <span>{loading ? t.online.fetching : t.online.fetchMore}</span>
          </button>
          <button
            type="button"
            className="btn btn-primary"
            disabled={uncollected.length === 0 || loading}
            onClick={() => onCollectAll(uncollected)}
          >
            <BookmarkPlus size={15} />
            <span>
              {formatMsg(t.online.collectAll, { count: uncollected.length })}
            </span>
          </button>
        </div>
      </header>

      <div className="toolbar-row">
        <div className="segmented-tabs">
          {(
            [
              ["all", t.online.feeds.all],
              ["iris_desktop", t.online.feeds.iris_desktop],
              ["arc_lockscreen", t.online.feeds.arc_lockscreen],
              ["bing_uhd", t.online.feeds.bing_uhd],
            ] as const
          ).map(([key, label]) => (
            <button
              key={key}
              type="button"
              className={`seg-btn ${feed === key ? "is-active" : ""}`}
              onClick={() => onChangeFeed(key)}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="toolbar-right">
          <select
            className="select-control"
            value={market}
            onChange={(e) => onChangeMarket(e.target.value)}
          >
            {Object.entries(t.online.markets).map(([code, label]) => (
              <option key={code} value={code}>
                {label}
              </option>
            ))}
          </select>

          <select
            className="select-control"
            value={orientationFilter}
            onChange={(e) =>
              setOrientationFilter(e.target.value as "all" | Orientation)
            }
          >
            <option value="all">{t.common.orientationAll}</option>
            <option value="landscape">{t.common.landscape}</option>
            <option value="portrait">{t.common.portrait}</option>
          </select>
        </div>
      </div>

      {loading && items.length === 0 ? (
        <div className="empty-panel">{t.online.fetching}</div>
      ) : filtered.length === 0 ? (
        <div className="empty-panel">
          <Globe size={24} style={{ marginBottom: 8, opacity: 0.6 }} />
          <div className="empty-title">{t.online.emptyTitle}</div>
          <p className="empty-desc">{t.online.emptyDesc}</p>
        </div>
      ) : (
        <div className="gallery-grid">
          {filtered.map((item) => (
            <article key={item.id} className="wall-card">
              <div
                className="wall-thumb-wrap"
                onClick={() => setPreviewItem(item)}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    setPreviewItem(item);
                  }
                }}
              >
                <img
                  src={item.preview_url}
                  alt={item.title}
                  loading="lazy"
                  className="wall-thumb"
                />

                <div className="wall-top-badges">
                  <span className="pill pill-subtle">
                    {t.badges[item.source_kind]}
                  </span>
                </div>

                <div
                  className="wall-hover-bar"
                  onClick={(e) => e.stopPropagation()}
                >
                  <button
                    type="button"
                    className="card-action-btn"
                    onClick={() => onApplyDesktop(item)}
                  >
                    <Monitor size={13} />
                    <span>{t.common.setDesktop}</span>
                  </button>
                  <button
                    type="button"
                    className="card-action-btn"
                    onClick={() => onApplyLockScreen(item)}
                  >
                    <Lock size={13} />
                    <span>{t.common.setLock}</span>
                  </button>
                  <button
                    type="button"
                    className={`card-action-btn ${
                      item.is_collected ? "is-saved" : "is-primary"
                    }`}
                    disabled={item.is_collected}
                    onClick={() => !item.is_collected && onCollectOne(item)}
                  >
                    {item.is_collected ? (
                      <Check size={13} />
                    ) : (
                      <Bookmark size={13} />
                    )}
                    <span>
                      {item.is_collected ? t.common.collected : t.common.collect}
                    </span>
                  </button>
                </div>
              </div>

              <div className="wall-meta" onClick={() => setPreviewItem(item)}>
                <div className="wall-meta-primary">
                  <span className="wall-dims" style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                    {item.title}
                  </span>
                  <span className="wall-format tabular">
                    {item.width}×{item.height}
                  </span>
                </div>
                <div className="wall-meta-sub" title={item.copyright || item.description}>
                  {item.copyright || item.description || item.image_url}
                </div>
              </div>
            </article>
          ))}
        </div>
      )}

      {previewItem && (
        <div className="modal-backdrop" onClick={() => setPreviewItem(null)}>
          <div
            className="detail-dialog"
            role="dialog"
            aria-modal="true"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="detail-preview-pane">
              <img
                src={previewItem.image_url}
                alt={previewItem.title}
                className="detail-full-img"
              />
            </div>

            <div className="detail-inspector-pane">
              <div className="detail-header">
                <div className="detail-title-group">
                  <h2 className="detail-title">{previewItem.title}</h2>
                  <span className="pill pill-subtle">
                    {t.badges[previewItem.source_kind]}
                  </span>
                </div>
                <button
                  type="button"
                  className="icon-close-btn"
                  onClick={() => setPreviewItem(null)}
                  aria-label={t.common.close}
                >
                  <X size={16} />
                </button>
              </div>

              <div className="detail-specs">
                <div className="spec-row">
                  <span className="spec-label">{t.detail.resolution}</span>
                  <span className="spec-value tabular">
                    {previewItem.width} × {previewItem.height}
                  </span>
                </div>
                {previewItem.copyright && (
                  <div className="spec-row spec-row-col">
                    <span className="spec-label">Copyright</span>
                    <span className="spec-value">{previewItem.copyright}</span>
                  </div>
                )}
                {previewItem.description && (
                  <div className="spec-row spec-row-col">
                    <span className="spec-path-text">{previewItem.description}</span>
                  </div>
                )}
              </div>

              <div className="detail-section">
                <div className="section-label">{t.detail.applyGroup}</div>
                <div className="detail-btn-pair">
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => onApplyDesktop(previewItem)}
                  >
                    <Monitor size={15} />
                    <span>{t.common.setDesktop}</span>
                  </button>
                  <button
                    type="button"
                    className="btn btn-secondary"
                    onClick={() => onApplyLockScreen(previewItem)}
                  >
                    <Lock size={15} />
                    <span>{t.common.setLock}</span>
                  </button>
                </div>
                <button
                  type="button"
                  className="btn btn-secondary"
                  disabled={previewItem.is_collected}
                  onClick={() => onCollectOne(previewItem)}
                >
                  {previewItem.is_collected ? (
                    <Check size={14} />
                  ) : (
                    <Bookmark size={14} />
                  )}
                  <span>
                    {previewItem.is_collected
                      ? t.common.collected
                      : t.common.collect}
                  </span>
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
