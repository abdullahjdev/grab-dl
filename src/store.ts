import { create } from "zustand";
import { getBackend, toErrorInfo, type Backend } from "./lib/backend";
import type {
  AppInfo,
  DownloadOptions,
  ErrorInfo,
  MediaInfo,
  QueueItem,
  Settings,
  ToolKind,
  ToolProgress,
  ToolsStatus,
} from "./lib/types";

export type View = "downloads" | "completed";
export type SettingsTab = "general" | "speed" | "formats" | "appearance" | "tools" | "about";

type FetchState =
  | { state: "idle" }
  | { state: "loading"; url: string; token: number }
  | { state: "ready"; url: string; info: MediaInfo; token: number }
  | { state: "error"; url: string; error: ErrorInfo; token: number };

export interface Toast {
  id: number;
  message: string;
  tone?: "default" | "success" | "error";
}

interface AppState {
  backend: Backend | null;
  app: AppInfo | null;
  settings: Settings | null;
  tools: ToolsStatus | null;
  toolProgress: Partial<Record<ToolKind, ToolProgress>>;
  toolErrors: Partial<Record<ToolKind, ErrorInfo>>;
  items: QueueItem[];
  view: View;
  settingsOpen: boolean;
  settingsTab: SettingsTab;
  fetch: FetchState;
  clipboardUrl: string | null;
  toasts: Toast[];

  init(): Promise<void>;
  setView(v: View): void;
  openSettings(tab?: SettingsTab): void;
  closeSettings(): void;
  updateSettings(patch: Partial<Settings>): Promise<void>;
  refreshTools(): Promise<void>;
  /** Resolves true when the tool was installed. */
  installTool(tool: ToolKind): Promise<boolean>;
  fetchInfo(url: string, playlist?: boolean): Promise<void>;
  clearPreview(): void;
  setClipboardUrl(url: string | null): void;
  enqueue(entries: { url: string; title: string; channel: string | null; thumbnail: string | null; duration: number | null; id: string }[], options: DownloadOptions): Promise<void>;
  toast(message: string, tone?: Toast["tone"]): void;
}

const TOOL_READY: Record<ToolKind, string> = {
  ytdlp: "yt-dlp is ready",
  ffmpeg: "FFmpeg installed",
  phantomjs: "PhantomJS installed",
};

let fetchToken = 0;
let toastId = 0;

function upsert(items: QueueItem[], item: QueueItem): QueueItem[] {
  const i = items.findIndex((x) => x.id === item.id);
  if (i < 0) return [...items, item];
  const next = items.slice();
  next[i] = item;
  return next;
}

function randomId(): string {
  return typeof crypto !== "undefined" && "randomUUID" in crypto
    ? crypto.randomUUID()
    : `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
}

export const useApp = create<AppState>((set, get) => ({
  backend: null,
  app: null,
  settings: null,
  tools: null,
  toolProgress: {},
  toolErrors: {},
  items: [],
  view: "downloads",
  settingsOpen: false,
  settingsTab: "general",
  fetch: { state: "idle" },
  clipboardUrl: null,
  toasts: [],

  async init() {
    if (get().backend) return;
    const backend = await getBackend();
    set({ backend });
    backend.onItem((item) => set((s) => ({ items: upsert(s.items, item) })));
    backend.onRemoved((id) => set((s) => ({ items: s.items.filter((i) => i.id !== id) })));
    backend.onToolProgress((p) =>
      set((s) => ({ toolProgress: { ...s.toolProgress, [p.tool]: p.stage === "done" ? undefined : p } })),
    );
    const [app, settings, items] = await Promise.all([backend.appInfo(), backend.getSettings(), backend.getQueue()]);
    set({ app, settings, items });
    // yt-dlp, ffmpeg and aria2 ship inside the app; nothing to download on first launch.
    await get().refreshTools();
  },

  setView: (view) => set({ view }),
  openSettings: (tab) => set((s) => ({ settingsOpen: true, settingsTab: tab ?? s.settingsTab })),
  closeSettings: () => set({ settingsOpen: false }),

  async updateSettings(patch) {
    const { backend, settings } = get();
    if (!backend || !settings) return;
    const optimistic = { ...settings, ...patch };
    set({ settings: optimistic });
    try {
      set({ settings: await backend.saveSettings(optimistic) });
    } catch (e) {
      set({ settings });
      get().toast(toErrorInfo(e).message, "error");
    }
  },

  async refreshTools() {
    const backend = get().backend;
    if (!backend) return;
    try {
      set({ tools: await backend.toolsStatus() });
    } catch (e) {
      get().toast(toErrorInfo(e).message, "error");
    }
  },

  async installTool(tool) {
    const backend = get().backend;
    if (!backend) return false;
    set((s) => ({
      toolErrors: { ...s.toolErrors, [tool]: undefined },
      toolProgress: { ...s.toolProgress, [tool]: { tool, stage: "checking", downloaded: 0, total: null } },
    }));
    try {
      const tools =
        tool === "ytdlp"
          ? await backend.installYtdlp()
          : tool === "ffmpeg"
            ? await backend.installFfmpeg()
            : await backend.installPhantomjs();
      set({ tools });
      get().toast(TOOL_READY[tool], "success");
      return true;
    } catch (e) {
      set((s) => ({ toolErrors: { ...s.toolErrors, [tool]: toErrorInfo(e) } }));
      return false;
    } finally {
      set((s) => ({ toolProgress: { ...s.toolProgress, [tool]: undefined } }));
    }
  },

  async fetchInfo(url, playlist) {
    const backend = get().backend;
    if (!backend) return;
    const token = ++fetchToken;
    set({ fetch: { state: "loading", url, token } });
    try {
      const info = await backend.fetchInfo(url, playlist);
      if (get().fetch.state === "loading" && token === fetchToken) set({ fetch: { state: "ready", url, info, token } });
    } catch (e) {
      if (token === fetchToken) set({ fetch: { state: "error", url, error: toErrorInfo(e), token } });
    }
  },

  clearPreview: () => {
    fetchToken++;
    set({ fetch: { state: "idle" } });
  },

  setClipboardUrl: (clipboardUrl) => set({ clipboardUrl }),

  async enqueue(entries, options) {
    const backend = get().backend;
    if (!backend) return;
    for (const e of entries) {
      try {
        const item = await backend.startDownload({
          id: `${e.id}-${randomId().slice(0, 8)}`,
          url: e.url,
          title: e.title,
          channel: e.channel,
          thumbnail: e.thumbnail,
          duration: e.duration,
          options,
        });
        set((s) => ({ items: upsert(s.items, item) }));
      } catch (err) {
        get().toast(toErrorInfo(err).message, "error");
      }
    }
    set({ view: "downloads" });
  },

  toast(message, tone = "default") {
    const id = ++toastId;
    set((s) => ({ toasts: [...s.toasts.slice(-2), { id, message, tone }] }));
    setTimeout(() => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })), 3200);
  },
}));
