import { FolderOpen, RefreshCw } from "lucide-react";
import type { TranslationDict } from "../i18n/locales/zhCN";
import type { SystemProbeReport } from "../types";

interface DiagnosticsViewProps {
  probe: SystemProbeReport | null;
  loading: boolean;
  onRescan: () => void;
  onOpenPath: (path: string) => void;
  t: TranslationDict;
}

export function DiagnosticsView({
  probe,
  loading,
  onRescan,
  onOpenPath,
  t,
}: DiagnosticsViewProps) {
  const bgKey =
    probe?.background_type !== null && probe?.background_type !== undefined
      ? String(probe.background_type)
      : null;

  const bgLabel =
    bgKey && bgKey in t.diagnostics.bgTypes
      ? t.diagnostics.bgTypes[bgKey as keyof typeof t.diagnostics.bgTypes]
      : "-";

  return (
    <div className="page-container">
      <header className="page-header">
        <div>
          <h1>{t.diagnostics.title}</h1>
          <p className="page-subtitle">{t.diagnostics.summary}</p>
        </div>
        <button
          type="button"
          className="btn btn-secondary"
          onClick={onRescan}
          disabled={loading}
        >
          <RefreshCw size={15} className={loading ? "spin" : ""} />
          <span>{t.discover.refresh}</span>
        </button>
      </header>

      <div className="summary-strip">
        <div className="summary-cell">
          <span className="summary-label">{t.diagnostics.bgTypeNote}</span>
          <span className="summary-value">{bgLabel}</span>
        </div>
        <div className="summary-cell">
          <span className="summary-label">{t.styles.label}</span>
          <span className="summary-value">
            {probe ? t.styles[probe.current_desktop_style] : "-"}
          </span>
        </div>
        <div className="summary-cell">
          <span className="summary-label">{t.settings.autoStartLabel}</span>
          <span className="summary-value">
            {probe?.auto_start_enabled ? t.diagnostics.statusReady : "-"}
          </span>
        </div>
      </div>

      <div className="table-sheet">
        <table className="diag-table">
          <thead>
            <tr>
              <th>{t.diagnostics.colSource}</th>
              <th>{t.diagnostics.colPath}</th>
              <th>{t.diagnostics.colStatus}</th>
              <th>{t.diagnostics.colDetail}</th>
              <th className="col-right">{t.diagnostics.colAction}</th>
            </tr>
          </thead>
          <tbody>
            {(probe?.sources ?? []).map((src) => {
              const name =
                t.diagnostics.sourceNames[
                  src.key as keyof typeof t.diagnostics.sourceNames
                ] ?? src.key;
              return (
                <tr key={src.key}>
                  <td className="td-name">{name}</td>
                  <td className="td-path">
                    <code>{src.path_or_reg || "-"}</code>
                  </td>
                  <td>
                    <span
                      className={`status-dot ${
                        src.exists ? "is-ok" : "is-missing"
                      }`}
                    >
                      {src.exists
                        ? t.diagnostics.statusReady
                        : t.diagnostics.statusMissing}
                    </span>
                  </td>
                  <td className="td-detail">{src.detail || "-"}</td>
                  <td className="col-right">
                    {src.kind === "directory" && src.exists && (
                      <button
                        type="button"
                        className="btn-inline"
                        onClick={() => onOpenPath(src.path_or_reg)}
                      >
                        <FolderOpen size={13} />
                        <span>{t.diagnostics.openDir}</span>
                      </button>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
