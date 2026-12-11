import { useCallback, useEffect, useMemo, useState } from "react";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import {
  BookmarkPlus,
  FolderOpen,
  ImagePlus,
  RefreshCw,
  Search,
} from "lucide-react";
import {
  applyOnlineWallpaper,
  collectOnlineBatch,
  collectOnlineWallpaper,
  collectWallpaper,
  collectWallpapersBatch,
  exportWallpaper,
  fetchOnlineWallpapers,
  importLocalImages,
  openInExplorer,
  removeCollectedItem,
  scanWallpapers,
  setDesktopWallpaper,
  setLockScreen,
  toggleFavorite,
  updateItemTags,
  updateSettings,
} from "./api";
import { DetailModal } from "./components/DetailModal";
import { DiagnosticsView } from "./components/DiagnosticsView";
import { OnlineView } from "./components/OnlineView";
import { SettingsView } from "./components/SettingsView";
import { Sidebar } from "./components/Sidebar";
import {
  WallpaperGrid,
  type GalleryCardItem,
} from "./components/WallpaperGrid";
import { formatMsg, getDict } from "./i18n";
import type {
  AppSettings,
  CollectedItem,
  DiscoveredItem,
  NavTab,
  OnlineFeedFilter,
  OnlineWallpaperItem,
  Orientation,
  SystemProbeReport,
  WallpaperStyle,
} from "./types";

type DiscoverSourceFilter =
  | "all"
  | "current"
  | "iris"
  | "assets"
  | "themes"
  | "other";

export function App() {
  const [activeTab, setActiveTab] = useState<NavTab>("discover");
  const [loading, setLoading] = useState(true);
  const [probe, setProbe] = useState<SystemProbeReport | null>(null);
  const [discovered, setDiscovered] = useState<DiscoveredItem[]>([]);
  const [collection, setCollection] = useState<CollectedItem[]>([]);
  const [settings, setSettings] = useState<AppSettings>({
    language: "zh-CN",
    theme: "system",
    vault_dir: "",
    default_style: "fill",
    auto_start: false,
    min_edge_px: 800,
  });

  const [sourceFilter, setSourceFilter] = useState<DiscoverSourceFilter>("all");
  const [onlineFeed, setOnlineFeed] = useState<OnlineFeedFilter>("all");
  const [onlineMarket, setOnlineMarket] = useState("zh-CN");
  const [onlineItems, setOnlineItems] = useState<OnlineWallpaperItem[]>([]);
  const [onlineLoading, setOnlineLoading] = useState(false);
  const [collectionScope, setCollectionScope] = useState<"all" | "favorites">(
    "all",
  );
  const [orientationFilter, setOrientationFilter] = useState<
    "all" | Orientation
  >("all");
  const [searchQuery, setSearchQuery] = useState("");
  const [selectedItem, setSelectedItem] = useState<GalleryCardItem | null>(
    null,
  );
  const [toast, setToast] = useState<{
    text: string;
    tone: "ok" | "err";
  } | null>(null);

  const [systemDark, setSystemDark] = useState(() =>
    window.matchMedia("(prefers-color-scheme: dark)").matches,
  );

  useEffect(() => {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener("change", listener);
    return () => mq.removeEventListener("change", listener);
  }, []);

  const effectiveTheme: "light" | "dark" =
    settings.theme === "system"
      ? systemDark
        ? "dark"
        : "light"
      : settings.theme === "dark"
        ? "dark"
        : "light";

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", effectiveTheme);
  }, [effectiveTheme]);

  const t = useMemo(() => getDict(settings.language), [settings.language]);

  const showToast = useCallback((text: string, tone: "ok" | "err" = "ok") => {
    setToast({ text, tone });
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => setToast(null), 3200);
    return () => window.clearTimeout(timer);
  }, [toast]);

  const refreshAll = useCallback(async () => {
    setLoading(true);
    try {
      const res = await scanWallpapers();
      setProbe(res.probe);
      setDiscovered(res.discovered);
      setCollection(res.collection);
      setSettings(res.settings);
    } catch (err) {
      showToast(String(err), "err");
    } finally {
      setLoading(false);
    }
  }, [showToast]);

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  const uncollectedItems = useMemo(
    () => discovered.filter((d) => !d.is_collected),
    [discovered],
  );

  const filteredDiscovered = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return discovered
      .filter((item) => {
        if (sourceFilter === "current") {
          if (!item.is_current_desktop && !item.is_current_lockscreen) {
            return false;
          }
        } else if (sourceFilter === "iris") {
          if (item.source_kind !== "iris_spotlight") return false;
        } else if (sourceFilter === "assets") {
          if (item.source_kind !== "spotlight_assets") return false;
        } else if (sourceFilter === "themes") {
          if (item.source_kind !== "theme_cache") return false;
        } else if (sourceFilter === "other") {
          if (
            item.source_kind !== "explorer_history" &&
            item.source_kind !== "system_web"
          ) {
            return false;
          }
        }

        if (
          orientationFilter !== "all" &&
          item.orientation !== orientationFilter
        ) {
          return false;
        }

        if (q) {
          const hay =
            `${item.filename} ${item.width}x${item.height} ${item.format} ${item.source_path}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }
        return true;
      })
      .map(
        (d): GalleryCardItem => ({
          id: d.id,
          sha256: d.sha256,
          filePath: d.source_path,
          thumbPath: d.thumb_path,
          filename: d.filename,
          sourceKind: d.source_kind,
          width: d.width,
          height: d.height,
          fileSize: d.file_size,
          format: d.format,
          isCollected: d.is_collected,
          isCurrentDesktop: d.is_current_desktop,
          isCurrentLockscreen: d.is_current_lockscreen,
        }),
      );
  }, [discovered, orientationFilter, searchQuery, sourceFilter]);

  const filteredCollection = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return collection
      .filter((item) => {
        if (collectionScope === "favorites" && !item.favorite) return false;
        if (
          orientationFilter !== "all" &&
          item.orientation !== orientationFilter
        ) {
          return false;
        }
        if (q) {
          const hay =
            `${item.filename} ${item.width}x${item.height} ${item.format} ${item.tags.join(" ")}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }
        return true;
      })
      .map(
        (c): GalleryCardItem => ({
          id: c.id,
          sha256: c.sha256,
          filePath: c.stored_path,
          thumbPath: c.thumb_path,
          filename: c.filename,
          sourceKind: c.source_kind,
          width: c.width,
          height: c.height,
          fileSize: c.file_size,
          format: c.format,
          isCollected: true,
          isFavorite: c.favorite,
          tags: c.tags,
          isCurrentDesktop: probe?.current_desktop_path === c.stored_path,
          isCurrentLockscreen: probe?.current_lockscreen_path === c.stored_path,
        }),
      );
  }, [collection, collectionScope, orientationFilter, probe, searchQuery]);

  const handleCollectOne = async (item: GalleryCardItem) => {
    try {
      await collectWallpaper(item.filePath, item.sourceKind);
      showToast(t.toast.collectedOne);
      await refreshAll();
      if (selectedItem?.id === item.id) {
        setSelectedItem((prev) =>
          prev ? { ...prev, isCollected: true } : null,
        );
      }
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleCollectAllNew = async () => {
    if (uncollectedItems.length === 0) return;
    try {
      const targets = uncollectedItems.map((item) => ({
        source_path: item.source_path,
        source_kind: item.source_kind,
      }));
      const res = await collectWallpapersBatch(targets);
      showToast(
        formatMsg(t.toast.collectedBatch, {
          added: res.added,
          skipped: res.skipped_existing,
        }),
      );
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleImportFiles = async () => {
    try {
      const chosen = await openDialog({
        multiple: true,
        filters: [
          {
            name: "Images",
            extensions: ["jpg", "jpeg", "png", "webp", "bmp"],
          },
        ],
      });
      if (!chosen) return;
      const paths = Array.isArray(chosen) ? chosen : [chosen];
      if (paths.length === 0) return;
      const res = await importLocalImages(paths);
      showToast(
        formatMsg(t.toast.importedBatch, {
          added: res.added,
          skipped: res.skipped_existing,
        }),
      );
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleSetDesktop = async (
    item: GalleryCardItem,
    style?: WallpaperStyle,
  ) => {
    try {
      await setDesktopWallpaper(item.filePath, style);
      showToast(t.toast.desktopApplied);
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleSetLockScreen = async (item: GalleryCardItem) => {
    try {
      await setLockScreen(item.filePath);
      showToast(t.toast.lockApplied);
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleToggleFavorite = async (item: GalleryCardItem) => {
    try {
      const updated = await toggleFavorite(item.id);
      setCollection((prev) =>
        prev.map((c) => (c.id === updated.id ? updated : c)),
      );
      if (selectedItem?.id === item.id) {
        setSelectedItem((prev) =>
          prev ? { ...prev, isFavorite: updated.favorite } : null,
        );
      }
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleUpdateTags = async (id: string, tags: string[]) => {
    try {
      const updated = await updateItemTags(id, tags);
      setCollection((prev) =>
        prev.map((c) => (c.id === updated.id ? updated : c)),
      );
      if (selectedItem?.id === id) {
        setSelectedItem((prev) => (prev ? { ...prev, tags: updated.tags } : null));
      }
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleDeleteCollected = async (id: string, deleteFile: boolean) => {
    try {
      await removeCollectedItem(id, deleteFile);
      setSelectedItem(null);
      showToast(t.toast.removed);
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleExport = async (item: GalleryCardItem) => {
    try {
      const dest = await saveDialog({
        defaultPath: item.filename,
      });
      if (!dest) return;
      await exportWallpaper(item.filePath, dest);
      showToast(t.toast.exported);
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleCopyPath = async (path: string) => {
    try {
      await navigator.clipboard.writeText(path);
      showToast(t.toast.pathCopied);
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleReveal = async (path: string) => {
    try {
      await openInExplorer(path);
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleUpdateSettings = async (next: AppSettings) => {
    try {
      const saved = await updateSettings(next);
      setSettings(saved);
      showToast(getDict(saved.language).settings.saveSuccess);
      if (next.min_edge_px !== settings.min_edge_px) {
        await refreshAll();
      }
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleChooseVaultDir = async () => {
    try {
      const dir = await openDialog({
        directory: true,
        multiple: false,
        defaultPath: settings.vault_dir || undefined,
      });
      if (typeof dir === "string" && dir.trim()) {
        await handleUpdateSettings({ ...settings, vault_dir: dir });
      }
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleToggleLanguage = () => {
    const nextLang = settings.language === "zh-CN" ? "en-US" : "zh-CN";
    void handleUpdateSettings({ ...settings, language: nextLang });
  };

  const handleToggleTheme = () => {
    const nextTheme = effectiveTheme === "dark" ? "light" : "dark";
    void handleUpdateSettings({ ...settings, theme: nextTheme });
  };

  const favoriteCount = useMemo(
    () => collection.filter((c) => c.favorite).length,
    [collection],
  );

  const loadOnlineFeed = useCallback(
    async (nextFeed: OnlineFeedFilter, nextMarket: string) => {
      setOnlineLoading(true);
      try {
        const res = await fetchOnlineWallpapers(nextFeed, nextMarket);
        setOnlineItems(res);
      } catch (err) {
        showToast(String(err), "err");
      } finally {
        setOnlineLoading(false);
      }
    },
    [showToast],
  );

  useEffect(() => {
    if (activeTab === "online" && onlineItems.length === 0 && !onlineLoading) {
      void loadOnlineFeed(onlineFeed, onlineMarket);
    }
  }, [activeTab, loadOnlineFeed, onlineFeed, onlineItems.length, onlineLoading, onlineMarket]);

  const handleCollectOnlineOne = async (item: OnlineWallpaperItem) => {
    try {
      await collectOnlineWallpaper(item.image_url, item.source_kind);
      setOnlineItems((prev) =>
        prev.map((it) =>
          it.image_url === item.image_url ? { ...it, is_collected: true } : it,
        ),
      );
      showToast(t.toast.collectedOne);
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleCollectOnlineAll = async (itemsToSave: OnlineWallpaperItem[]) => {
    try {
      const res = await collectOnlineBatch(
        itemsToSave.map((it) => ({
          url: it.image_url,
          source_kind: it.source_kind,
        })),
      );
      const savedSet = new Set(itemsToSave.map((i) => i.image_url));
      setOnlineItems((prev) =>
        prev.map((it) =>
          savedSet.has(it.image_url) ? { ...it, is_collected: true } : it,
        ),
      );
      showToast(
        formatMsg(t.toast.collectedBatch, {
          added: res.added,
          skipped: res.skipped_existing,
        }),
      );
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  const handleApplyOnline = async (
    item: OnlineWallpaperItem,
    target: "desktop" | "lockscreen",
  ) => {
    try {
      await applyOnlineWallpaper(
        item.image_url,
        item.source_kind,
        target,
        settings.default_style,
      );
      setOnlineItems((prev) =>
        prev.map((it) =>
          it.image_url === item.image_url ? { ...it, is_collected: true } : it,
        ),
      );
      showToast(
        target === "desktop" ? t.toast.desktopApplied : t.toast.lockApplied,
      );
      await refreshAll();
    } catch (err) {
      showToast(String(err), "err");
    }
  };

  return (
    <div className="app-shell">
      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        uncollectedCount={uncollectedItems.length}
        collectedCount={collection.length}
        probe={probe}
        lang={settings.language}
        onToggleLanguage={handleToggleLanguage}
        effectiveTheme={effectiveTheme}
        onToggleTheme={handleToggleTheme}
        t={t}
      />

      <main className="main-canvas">
        {activeTab === "discover" && (
          <div className="page-container">
            <header className="page-header">
              <div>
                <h1>{t.discover.title}</h1>
                <p className="page-subtitle tabular">
                  {uncollectedItems.length > 0
                    ? formatMsg(t.discover.summary, {
                        total: discovered.length,
                        pending: uncollectedItems.length,
                      })
                    : formatMsg(t.discover.allCollected, {
                        total: discovered.length,
                      })}
                </p>
              </div>
              <div className="header-actions">
                <button
                  type="button"
                  className="btn btn-secondary"
                  onClick={() => void refreshAll()}
                  disabled={loading}
                >
                  <RefreshCw size={15} className={loading ? "spin" : ""} />
                  <span>{t.discover.refresh}</span>
                </button>
                <button
                  type="button"
                  className="btn btn-primary"
                  disabled={uncollectedItems.length === 0}
                  onClick={() => void handleCollectAllNew()}
                >
                  <BookmarkPlus size={15} />
                  <span>
                    {formatMsg(t.discover.collectAll, {
                      count: uncollectedItems.length,
                    })}
                  </span>
                </button>
              </div>
            </header>

            <div className="toolbar-row">
              <div className="segmented-tabs">
                {(
                  [
                    ["all", t.discover.filters.all],
                    ["current", t.discover.filters.current],
                    ["iris", t.discover.filters.iris],
                    ["assets", t.discover.filters.assets],
                    ["themes", t.discover.filters.themes],
                    ["other", t.discover.filters.other],
                  ] as const
                ).map(([key, label]) => (
                  <button
                    key={key}
                    type="button"
                    className={`seg-btn ${sourceFilter === key ? "is-active" : ""}`}
                    onClick={() => setSourceFilter(key)}
                  >
                    {label}
                  </button>
                ))}
              </div>

              <div className="toolbar-right">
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
                  <option value="square">{t.common.square}</option>
                </select>

                <div className="search-box">
                  <Search size={14} className="search-icon" />
                  <input
                    type="search"
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                    placeholder={t.common.searchPlaceholder}
                  />
                </div>
              </div>
            </div>

            {loading && discovered.length === 0 ? (
              <div className="empty-panel">{t.common.scanning}</div>
            ) : filteredDiscovered.length === 0 ? (
              <div className="empty-panel">
                <div className="empty-title">{t.discover.emptyTitle}</div>
                <p className="empty-desc">{t.discover.emptyDesc}</p>
              </div>
            ) : (
              <WallpaperGrid
                items={filteredDiscovered}
                onSelect={setSelectedItem}
                onCollect={(item) => void handleCollectOne(item)}
                onSetDesktop={(item) => void handleSetDesktop(item)}
                onSetLockScreen={(item) => void handleSetLockScreen(item)}
                t={t}
              />
            )}
          </div>
        )}

        {activeTab === "online" && (
          <OnlineView
            items={onlineItems}
            loading={onlineLoading}
            feed={onlineFeed}
            market={onlineMarket}
            onChangeFeed={(nextFeed) => {
              setOnlineFeed(nextFeed);
              void loadOnlineFeed(nextFeed, onlineMarket);
            }}
            onChangeMarket={(nextMarket) => {
              setOnlineMarket(nextMarket);
              void loadOnlineFeed(onlineFeed, nextMarket);
            }}
            onFetchMore={() => void loadOnlineFeed(onlineFeed, onlineMarket)}
            onCollectOne={(item) => void handleCollectOnlineOne(item)}
            onCollectAll={(itemsToSave) =>
              void handleCollectOnlineAll(itemsToSave)
            }
            onApplyDesktop={(item) => void handleApplyOnline(item, "desktop")}
            onApplyLockScreen={(item) =>
              void handleApplyOnline(item, "lockscreen")
            }
            t={t}
          />
        )}

        {activeTab === "collection" && (
          <div className="page-container">
            <header className="page-header">
              <div>
                <h1>{t.collection.title}</h1>
                <p className="page-subtitle tabular">
                  {formatMsg(t.collection.summary, {
                    total: collection.length,
                    favorites: favoriteCount,
                  })}
                </p>
              </div>
              <div className="header-actions">
                <button
                  type="button"
                  className="btn btn-secondary"
                  onClick={() => void handleReveal(settings.vault_dir)}
                >
                  <FolderOpen size={15} />
                  <span>{t.collection.openVault}</span>
                </button>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => void handleImportFiles()}
                >
                  <ImagePlus size={15} />
                  <span>{t.collection.importFiles}</span>
                </button>
              </div>
            </header>

            <div className="toolbar-row">
              <div className="segmented-tabs">
                <button
                  type="button"
                  className={`seg-btn ${collectionScope === "all" ? "is-active" : ""}`}
                  onClick={() => setCollectionScope("all")}
                >
                  {t.collection.filters.all}
                </button>
                <button
                  type="button"
                  className={`seg-btn ${collectionScope === "favorites" ? "is-active" : ""}`}
                  onClick={() => setCollectionScope("favorites")}
                >
                  {t.collection.filters.favorites}
                </button>
              </div>

              <div className="toolbar-right">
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
                  <option value="square">{t.common.square}</option>
                </select>

                <div className="search-box">
                  <Search size={14} className="search-icon" />
                  <input
                    type="search"
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                    placeholder={t.common.searchPlaceholder}
                  />
                </div>
              </div>
            </div>

            {filteredCollection.length === 0 ? (
              <div className="empty-panel">
                <div className="empty-title">{t.collection.emptyTitle}</div>
                <p className="empty-desc">{t.collection.emptyDesc}</p>
              </div>
            ) : (
              <WallpaperGrid
                items={filteredCollection}
                onSelect={setSelectedItem}
                onToggleFavorite={(item) => void handleToggleFavorite(item)}
                onSetDesktop={(item) => void handleSetDesktop(item)}
                onSetLockScreen={(item) => void handleSetLockScreen(item)}
                t={t}
              />
            )}
          </div>
        )}

        {activeTab === "diagnostics" && (
          <DiagnosticsView
            probe={probe}
            loading={loading}
            onRescan={() => void refreshAll()}
            onOpenPath={(p) => void handleReveal(p)}
            t={t}
          />
        )}

        {activeTab === "settings" && (
          <SettingsView
            settings={settings}
            onUpdate={(next) => void handleUpdateSettings(next)}
            onChooseVaultDir={() => void handleChooseVaultDir()}
            onOpenVaultDir={() => void handleReveal(settings.vault_dir)}
            t={t}
          />
        )}
      </main>

      {selectedItem && (
        <DetailModal
          item={selectedItem}
          defaultStyle={settings.default_style}
          onClose={() => setSelectedItem(null)}
          onCollect={
            activeTab === "discover"
              ? (item) => void handleCollectOne(item)
              : undefined
          }
          onToggleFavorite={
            activeTab === "collection"
              ? (item) => void handleToggleFavorite(item)
              : undefined
          }
          onUpdateTags={
            activeTab === "collection"
              ? (id, tags) => void handleUpdateTags(id, tags)
              : undefined
          }
          onSetDesktop={(item, style) => void handleSetDesktop(item, style)}
          onSetLockScreen={(item) => void handleSetLockScreen(item)}
          onReveal={(p) => void handleReveal(p)}
          onCopyPath={(p) => void handleCopyPath(p)}
          onExport={(item) => void handleExport(item)}
          onDelete={
            activeTab === "collection"
              ? (id, delFile) => void handleDeleteCollected(id, delFile)
              : undefined
          }
          t={t}
        />
      )}

      {toast && (
        <div
          className={`toast-pill ${toast.tone === "err" ? "is-err" : ""}`}
          role="status"
        >
          {toast.text}
        </div>
      )}
    </div>
  );
}
export default App;
