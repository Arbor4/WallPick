import { useState, type KeyboardEvent } from "react";
import {
  Bookmark,
  Check,
  Copy,
  Download,
  FolderOpen,
  Lock,
  Monitor,
  Star,
  Trash2,
  X,
} from "lucide-react";
import { formatBytes, wallImgUrl } from "../api";
import type { TranslationDict } from "../i18n/locales/zhCN";
import type { WallpaperStyle } from "../types";
import type { GalleryCardItem } from "./WallpaperGrid";

interface DetailModalProps {
  item: GalleryCardItem;
  defaultStyle: WallpaperStyle;
  onClose: () => void;
  onCollect?: (item: GalleryCardItem) => void;
  onToggleFavorite?: (item: GalleryCardItem) => void;
  onUpdateTags?: (id: string, tags: string[]) => void;
  onSetDesktop: (item: GalleryCardItem, style: WallpaperStyle) => void;
  onSetLockScreen: (item: GalleryCardItem) => void;
  onReveal: (path: string) => void;
  onCopyPath: (path: string) => void;
  onExport: (item: GalleryCardItem) => void;
  onDelete?: (id: string, deleteFile: boolean) => void;
  t: TranslationDict;
}

const STYLE_OPTIONS: WallpaperStyle[] = [
  "fill",
  "fit",
  "stretch",
  "tile",
  "center",
  "span",
];

export function DetailModal({
  item,
  defaultStyle,
  onClose,
  onCollect,
  onToggleFavorite,
  onUpdateTags,
  onSetDesktop,
  onSetLockScreen,
  onReveal,
  onCopyPath,
  onExport,
  onDelete,
  t,
}: DetailModalProps) {
  const [fitStyle, setFitStyle] = useState<WallpaperStyle>(defaultStyle);
  const [tagInput, setTagInput] = useState("");
  const [deleteFile, setDeleteFile] = useState(false);

  const handleAddTag = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key !== "Enter" || !onUpdateTags) return;
    e.preventDefault();
    const cleaned = tagInput.trim();
    if (!cleaned) return;
    const current = item.tags ?? [];
    if (!current.includes(cleaned)) {
      onUpdateTags(item.id, [...current, cleaned]);
    }
    setTagInput("");
  };

  const handleRemoveTag = (tag: string) => {
    if (!onUpdateTags) return;
    const current = item.tags ?? [];
    onUpdateTags(
      item.id,
      current.filter((tg) => tg !== tag),
    );
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="detail-dialog"
        role="dialog"
        aria-modal="true"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="detail-preview-pane">
          <img
            src={wallImgUrl(item.filePath)}
            alt={item.filename}
            className="detail-full-img"
          />
        </div>

        <div className="detail-inspector-pane">
          <div className="detail-header">
            <div className="detail-title-group">
              <h2 className="detail-title" title={item.filename}>
                {item.filename}
              </h2>
              <span className="pill pill-subtle">
                {t.badges[item.sourceKind]}
              </span>
            </div>
            <button
              type="button"
              className="icon-close-btn"
              onClick={onClose}
              aria-label={t.common.close}
            >
              <X size={16} />
            </button>
          </div>

          <div className="detail-specs">
            <div className="spec-row">
              <span className="spec-label">{t.detail.resolution}</span>
              <span className="spec-value tabular">
                {item.width} × {item.height}
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-label">{t.detail.size}</span>
              <span className="spec-value tabular">
                {formatBytes(item.fileSize)}
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-label">{t.detail.format}</span>
              <span className="spec-value">{item.format}</span>
            </div>
            <div className="spec-row">
              <span className="spec-label">{t.detail.sha256}</span>
              <span className="spec-value mono">{item.sha256.slice(0, 16)}</span>
            </div>
            <div className="spec-row spec-row-col">
              <span className="spec-label">{t.detail.path}</span>
              <div className="spec-path-box">
                <code className="spec-path-text">{item.filePath}</code>
                <button
                  type="button"
                  className="mini-icon-btn"
                  onClick={() => onCopyPath(item.filePath)}
                  title={t.common.copyPath}
                >
                  <Copy size={13} />
                </button>
              </div>
            </div>
          </div>

          {onUpdateTags && (
            <div className="detail-section">
              <div className="section-label">{t.detail.tags}</div>
              <div className="tags-wrap">
                {(item.tags ?? []).map((tag) => (
                  <span key={tag} className="tag-chip">
                    {tag}
                    <button
                      type="button"
                      className="tag-remove"
                      onClick={() => handleRemoveTag(tag)}
                    >
                      ×
                    </button>
                  </span>
                ))}
                <input
                  type="text"
                  className="tag-input"
                  value={tagInput}
                  onChange={(e) => setTagInput(e.target.value)}
                  onKeyDown={handleAddTag}
                  placeholder={t.detail.tagsPlaceholder}
                />
              </div>
            </div>
          )}

          <div className="detail-section">
            <div className="section-label">{t.detail.applyGroup}</div>
            <div className="style-select-row">
              <label htmlFor="fit-style-select" className="spec-label">
                {t.styles.label}
              </label>
              <select
                id="fit-style-select"
                className="select-control"
                value={fitStyle}
                onChange={(e) => setFitStyle(e.target.value as WallpaperStyle)}
              >
                {STYLE_OPTIONS.map((opt) => (
                  <option key={opt} value={opt}>
                    {t.styles[opt]}
                  </option>
                ))}
              </select>
            </div>
            <div className="detail-btn-pair">
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => onSetDesktop(item, fitStyle)}
              >
                <Monitor size={15} />
                <span>{t.common.setDesktop}</span>
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={() => onSetLockScreen(item)}
              >
                <Lock size={15} />
                <span>{t.common.setLock}</span>
              </button>
            </div>
          </div>

          <div className="detail-section">
            <div className="section-label">{t.detail.vaultGroup}</div>
            <div className="detail-action-list">
              {onCollect && (
                <button
                  type="button"
                  className="btn btn-secondary"
                  disabled={item.isCollected}
                  onClick={() => onCollect(item)}
                >
                  {item.isCollected ? <Check size={14} /> : <Bookmark size={14} />}
                  <span>
                    {item.isCollected ? t.common.collected : t.common.collect}
                  </span>
                </button>
              )}
              {onToggleFavorite && (
                <button
                  type="button"
                  className="btn btn-secondary"
                  onClick={() => onToggleFavorite(item)}
                >
                  <Star
                    size={14}
                    fill={item.isFavorite ? "currentColor" : "none"}
                  />
                  <span>
                    {item.isFavorite ? t.common.unfavorite : t.common.favorite}
                  </span>
                </button>
              )}
              <button
                type="button"
                className="btn btn-secondary"
                onClick={() => onExport(item)}
              >
                <Download size={14} />
                <span>{t.common.exportAs}</span>
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={() => onReveal(item.filePath)}
              >
                <FolderOpen size={14} />
                <span>{t.common.reveal}</span>
              </button>
            </div>

            {onDelete && (
              <div className="delete-zone">
                <label className="checkbox-row">
                  <input
                    type="checkbox"
                    checked={deleteFile}
                    onChange={(e) => setDeleteFile(e.target.checked)}
                  />
                  <span>{t.detail.alsoDeleteDisk}</span>
                </label>
                <button
                  type="button"
                  className="btn btn-danger"
                  onClick={() => onDelete(item.id, deleteFile)}
                >
                  <Trash2 size={14} />
                  <span>{t.detail.removeFromVault}</span>
                </button>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
