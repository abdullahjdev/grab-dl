import type {
  AppInfo,
  DownloadRequest,
  ErrorInfo,
  MediaInfo,
  QueueItem,
  Settings,
  Status,
  ToolProgress,
  ToolsStatus,
  UpdateCheck,
  UpdateResult,
} from "./types";

export type Unlisten = () => void;

/** Everything the UI needs from the native side. Implemented by Tauri and by a browser mock. */
export interface Backend {
  readonly isMock: boolean;
  appInfo(): Promise<AppInfo>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<Settings>;

  toolsStatus(): Promise<ToolsStatus>;
  installYtdlp(): Promise<ToolsStatus>;
  checkYtdlpUpdate(): Promise<UpdateCheck>;
  updateYtdlp(): Promise<UpdateResult>;
  installFfmpeg(): Promise<ToolsStatus>;
  installPhantomjs(): Promise<ToolsStatus>;
  removePhantomjs(): Promise<ToolsStatus>;

  fetchInfo(url: string, playlist?: boolean): Promise<MediaInfo>;

  getQueue(): Promise<QueueItem[]>;
  startDownload(request: DownloadRequest): Promise<QueueItem>;
  cancelDownload(id: string): Promise<void>;
  retryDownload(id: string): Promise<void>;
  removeDownload(id: string): Promise<void>;
  clearDownloads(statuses: Status[]): Promise<void>;
  revealDownload(id: string): Promise<void>;
  openDownload(id: string): Promise<void>;
  openDownloadDir(): Promise<void>;
  openLicenses(): Promise<void>;

  pickFolder(current?: string): Promise<string | null>;
  pickFile(): Promise<string | null>;
  readClipboard(): Promise<string | null>;
  openUrl(url: string): Promise<void>;

  onItem(cb: (item: QueueItem) => void): Unlisten;
  onRemoved(cb: (id: string) => void): Unlisten;
  onToolProgress(cb: (p: ToolProgress) => void): Unlisten;

  window: {
    minimize(): Promise<void>;
    toggleMaximize(): Promise<void>;
    close(): Promise<void>;
  };
}

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** Normalizes anything thrown by the backend into an ErrorInfo. */
export function toErrorInfo(e: unknown): ErrorInfo {
  if (e && typeof e === "object" && "message" in e && typeof (e as ErrorInfo).message === "string") {
    return e as ErrorInfo;
  }
  if (typeof e === "string") return { message: e };
  return { message: "Something went wrong." };
}

let instance: Promise<Backend> | null = null;

export function getBackend(): Promise<Backend> {
  if (!instance) {
    instance = isTauri()
      ? import("./tauriBackend").then((m) => m.createTauriBackend())
      : import("../mock/mockBackend").then((m) => m.createMockBackend());
  }
  return instance;
}
