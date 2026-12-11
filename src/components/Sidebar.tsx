import {
  Activity,
  Bookmark,
  Compass,
  Globe,
  Languages,
  Monitor,
  Moon,
  Settings,
  Smartphone,
  Sun,
} from "lucide-react";
import { wallImgUrl } from "../api";
import type { TranslationDict } from "../i18n/locales/zhCN";
import type { NavTab, SystemProbeReport } from "../types";

interface SidebarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  uncollectedCount: number;
  collectedCount: number;
  probe: SystemProbeReport | null;
  lang: string;
  onToggleLanguage: () => void;
  effectiveTheme: "light" | "dark";
  onToggleTheme: () => void;
  t: TranslationDict;
}

export function Sidebar({
  activeTab,
  onSelectTab,
  uncollectedCount,
  collectedCount,
  probe,
  lang,
  onToggleLanguage,
  effectiveTheme,
  onToggleTheme,
  t,
}: SidebarProps) {
  const navItems: Array<{
    id: NavTab;
    label: string;
    icon: typeof Compass;
    badge?: number;
    badgeMuted?: boolean;
  }> = [
    {
      id: "discover",
      label: t.nav.discover,
      icon: Compass,
      badge: uncollectedCount > 0 ? uncollectedCount : undefined,
    },
    {
      id: "online",
      label: t.nav.online,
      icon: Globe,
    },
    {
      id: "collection",
      label: t.nav.collection,
      icon: Bookmark,
      badge: collectedCount > 0 ? collectedCount : undefined,
      badgeMuted: true,
    },
    {
      id: "diagnostics",
      label: t.nav.diagnostics,
      icon: Activity,
    },
    {
      id: "settings",
      label: t.nav.settings,
      icon: Settings,
    },
  ];

  return (
    <aside className="sidebar">
      <div className="brand-header">
        <div className="brand-mark" aria-hidden="true">
          <svg viewBox="0 0 32 32" width="28" height="28">
            <rect width="32" height="32" rx="7" fill="var(--ink)" />
            <rect
              x="5"
              y="7"
              width="22"
              height="15"
              rx="2.5"
              fill="var(--surface)"
              opacity="0.14"
            />
            <path
              d="M6.5 21 L12 14.2 L16.5 19 L20.5 15 L25.5 21 Z"
              fill="var(--accent)"
            />
            <circle cx="21.5" cy="11.5" r="2" fill="var(--bg)" />
          </svg>
        </div>
        <div className="brand-text">
          <div className="brand-title-row">
            <span className="brand-title">{t.appName}</span>
            <span className="brand-cn">{t.appCnName}</span>
          </div>
          <p className="brand-sub">{t.appSubtitle}</p>
        </div>
      </div>

      <nav className="sidebar-nav" aria-label="Main navigation">
        {navItems.map((item) => {
          const Icon = item.icon;
          const active = activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              className={`nav-item ${active ? "is-active" : ""}`}
              onClick={() => onSelectTab(item.id)}
            >
              <Icon size={16} strokeWidth={1.75} />
              <span className="nav-label">{item.label}</span>
              {item.badge !== undefined && (
                <span
                  className={`nav-badge ${item.badgeMuted ? "is-muted" : ""}`}
                >
                  {item.badge}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      <div className="sidebar-footer">
        <div className="active-preview-box">
          <div className="active-preview-heading">{t.sidebar.activeTitle}</div>
          <div className="active-pair">
            <div className="active-slot">
              <div className="active-thumb-frame">
                {probe?.current_desktop_thumb ? (
                  <img
                    src={wallImgUrl(probe.current_desktop_thumb)}
                    alt={t.sidebar.desktop}
                    loading="lazy"
                  />
                ) : (
                  <Monitor size={14} className="slot-fallback-icon" />
                )}
              </div>
              <span className="slot-label">{t.sidebar.desktop}</span>
            </div>
            <div className="active-slot">
              <div className="active-thumb-frame">
                {probe?.current_lockscreen_thumb ? (
                  <img
                    src={wallImgUrl(probe.current_lockscreen_thumb)}
                    alt={t.sidebar.lockscreen}
                    loading="lazy"
                  />
                ) : (
                  <Smartphone size={14} className="slot-fallback-icon" />
                )}
              </div>
              <span className="slot-label">{t.sidebar.lockscreen}</span>
            </div>
          </div>
        </div>

        <div className="quick-toggles">
          <button
            type="button"
            className="quick-btn"
            onClick={onToggleLanguage}
            title={t.sidebar.language}
          >
            <Languages size={14} />
            <span>{lang === "zh-CN" ? "EN" : "中文"}</span>
          </button>
          <button
            type="button"
            className="quick-btn"
            onClick={onToggleTheme}
            title={
              effectiveTheme === "dark"
                ? t.sidebar.themeLight
                : t.sidebar.themeDark
            }
          >
            {effectiveTheme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
            <span>
              {effectiveTheme === "dark"
                ? t.sidebar.themeLight
                : t.sidebar.themeDark}
            </span>
          </button>
        </div>
      </div>
    </aside>
  );
}
