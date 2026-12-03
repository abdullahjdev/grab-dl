import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { readText } from "@tauri-apps/plugin-clipboard-manager";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Backend, Unlisten } from "./backend";
import type { QueueItem, ToolProgress } from "./types";

function subscribe<T>(event: string, cb: (payload: T) => void): Unlisten {
  let unlisten: UnlistenFn | null = null;
  let disposed = false;
  void listen<T>(event, (e) => cb(e.payload)).then((fn) => {
    if (disposed) fn();
    else unlisten = fn;
  });
  return () => {
    disposed = true;
    unlisten?.();
  };
}

export function createTauriBackend(): Backend {
  const win = getCurrentWindow();
  return {
    isMock: false,
    appInfo: () => invoke("app_info"),
    getSettings: () => invoke("get_settings"),
    saveSettings: (settings) => invoke("save_settings", { settings }),

    toolsStatus: () => invoke("tools_status"),
    installYtdlp: () => invoke("install_ytdlp"),
    checkYtdlpUpdate: () => invoke("check_ytdlp_update"),
    updateYtdlp: () => invoke("update_ytdlp"),
    installFfmpeg: () => invoke("install_ffmpeg"),
    installPhantomjs: () => invoke("install_phantomjs"),
    removePhantomjs: () => invoke("remove_phantomjs"),

    fetchInfo: (url, playlist) => invoke("fetch_info", { url, playlist: playlist ?? false }),

    getQueue: () => invoke("get_queue"),
    startDownload: (request) => invoke("start_download", { request }),
    cancelDownload: (id) => invoke("cancel_download", { id }),
    retryDownload: (id) => invoke("retry_download", { id }),
    removeDownload: (id) => invoke("remove_download", { id }),
    clearDownloads: (statuses) => invoke("clear_downloads", { statuses }),
    revealDownload: (id) => invoke("reveal_download", { id }),
    openDownload: (id) => invoke("open_download", { id }),
    openDownloadDir: () => invoke("open_download_dir"),
    openLicenses: () => invoke("open_licenses"),

    pickFolder: async (current) => {
      const res = await open({ directory: true, multiple: false, defaultPath: current });
      return typeof res === "string" ? res : null;
    },
    pickFile: async () => {
      const res = await open({ directory: false, multiple: false, title: "Choose a yt-dlp executable" });
      return typeof res === "string" ? res : null;
    },
    readClipboard: async () => {
      try {
        return await readText();
      } catch {
        return null;
      }
    },
    openUrl: (url) => openUrl(url),

    onItem: (cb) => subscribe<QueueItem>("queue://item", cb),
    onRemoved: (cb) => subscribe<string>("queue://removed", cb),
    onToolProgress: (cb) => subscribe<ToolProgress>("tools://progress", cb),

    window: {
      minimize: () => win.minimize(),
      toggleMaximize: () => win.toggleMaximize(),
      close: () => win.close(),
    },
  };
}
