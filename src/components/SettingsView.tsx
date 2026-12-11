import { FolderOpen } from "lucide-react";
import { LOCALES } from "../i18n";
import type { TranslationDict } from "../i18n/locales/zhCN";
import type { AppSettings, WallpaperStyle } from "../types";

interface SettingsViewProps {
  settings: AppSettings;
  onUpdate: (next: AppSettings) => void;
  onChooseVaultDir: () => void;
  onOpenVaultDir: () => void;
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

export function SettingsView({
  settings,
  onUpdate,
  onChooseVaultDir,
  onOpenVaultDir,
  t,
}: SettingsViewProps) {
  return (
    <div className="page-container settings-narrow">
      <header className="page-header">
        <div>
          <h1>{t.settings.title}</h1>
          <p className="page-subtitle">{t.settings.summary}</p>
        </div>
      </header>

      <div className="settings-sheet">
        <div className="setting-row">
          <div className="setting-info">
            <div className="setting-title">{t.settings.languageLabel}</div>
            <div className="setting-desc">{t.settings.languageDesc}</div>
          </div>
          <select
            className="select-control"
            value={settings.language}
            onChange={(e) =>
              onUpdate({ ...settings, language: e.target.value })
            }
          >
            {Object.entries(LOCALES).map(([code, meta]) => (
              <option key={code} value={code}>
                {meta.label}
              </option>
            ))}
          </select>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <div className="setting-title">{t.settings.themeLabel}</div>
            <div className="setting-desc">{t.settings.themeDesc}</div>
          </div>
          <select
            className="select-control"
            value={settings.theme}
            onChange={(e) => onUpdate({ ...settings, theme: e.target.value })}
          >
            <option value="system">{t.settings.themeOptions.system}</option>
            <option value="light">{t.settings.themeOptions.light}</option>
            <option value="dark">{t.settings.themeOptions.dark}</option>
          </select>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <div className="setting-title">{t.settings.vaultLabel}</div>
            <div className="setting-desc">{t.settings.vaultDesc}</div>
            <code className="setting-path-pill">{settings.vault_dir}</code>
          </div>
          <div className="setting-actions">
            <button
              type="button"
              className="btn btn-secondary"
              onClick={onChooseVaultDir}
            >
              {t.settings.chooseDir}
            </button>
            <button
              type="button"
              className="btn btn-secondary"
              onClick={onOpenVaultDir}
            >
              <FolderOpen size={14} />
              <span>{t.diagnostics.openDir}</span>
            </button>
          </div>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <div className="setting-title">{t.settings.defaultStyleLabel}</div>
            <div className="setting-desc">{t.settings.defaultStyleDesc}</div>
          </div>
          <select
            className="select-control"
            value={settings.default_style}
            onChange={(e) =>
              onUpdate({
                ...settings,
                default_style: e.target.value as WallpaperStyle,
              })
            }
          >
            {STYLE_OPTIONS.map((opt) => (
              <option key={opt} value={opt}>
                {t.styles[opt]}
              </option>
            ))}
          </select>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <div className="setting-title">{t.settings.minEdgeLabel}</div>
            <div className="setting-desc">{t.settings.minEdgeDesc}</div>
          </div>
          <select
            className="select-control"
            value={settings.min_edge_px}
            onChange={(e) =>
              onUpdate({
                ...settings,
                min_edge_px: Number(e.target.value),
              })
            }
          >
            <option value={400}>400 px</option>
            <option value={800}>800 px</option>
            <option value={1080}>1080 px</option>
            <option value={1440}>1440 px</option>
          </select>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <div className="setting-title">{t.settings.autoStartLabel}</div>
            <div className="setting-desc">{t.settings.autoStartDesc}</div>
          </div>
          <label className="switch">
            <input
              type="checkbox"
              checked={settings.auto_start}
              onChange={(e) =>
                onUpdate({ ...settings, auto_start: e.target.checked })
              }
            />
            <span className="switch-track" />
          </label>
        </div>
      </div>
    </div>
  );
}
