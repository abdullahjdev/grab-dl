// A fake backend so the UI runs in a normal browser (`npm run dev`) with realistic data.
// URL parameters set up demo scenes, e.g. `?scene=queue&theme=dark&platform=windows`.

import type { Backend } from "../lib/backend";
import type {
  DownloadOptions,
  MediaInfo,
  PlaylistInfo,
  QueueItem,
  Settings,
  Status,
  ToolProgress,
  ToolsStatus,
  VideoInfo,
} from "../lib/types";
import { THUMBS, type ThumbName } from "./thumbs";

const params = new URLSearchParams(typeof location !== "undefined" ? location.search : "");
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

interface CatalogEntry {
  id: string;
  title: string;
  channel: string;
  duration: number;
  views: number;
  thumb: ThumbName;
  date: string;
  maxHeight: number;
}

const CATALOG: CatalogEntry[] = [
  { id: "fj0rd4k", title: "Exploring the Hidden Fjords of Norway in 4K", channel: "Nordic Drift", duration: 1312, views: 2_418_330, thumb: "fjord", date: "20260912", maxHeight: 2160 },
  { id: "l0f1mix", title: "Late Night Lo-fi Mix · 3 Hours of Beats to Focus, Study and Code", channel: "Midnight Tapes", duration: 10_854, views: 8_120_004, thumb: "lofi", date: "20260704", maxHeight: 1080 },
  { id: "b0rr0w", title: "How the Borrow Checker Actually Works", channel: "Code Atlas", duration: 1874, views: 412_908, thumb: "code", date: "20261102", maxHeight: 1440 },
  { id: "k3yb0ard", title: "I Built a Mechanical Keyboard From Scratch (Hand-Wired, No PCB)", channel: "Keeb Workshop", duration: 1542, views: 1_093_221, thumb: "keys", date: "20260821", maxHeight: 2160 },
  { id: "alp5un", title: "Sunrise Timelapse Over the Alps", channel: "Altitude Films", duration: 245, views: 96_512, thumb: "alps", date: "20261019", maxHeight: 2160 },
  { id: "bl4ckh0le", title: "What Happens at the Edge of a Black Hole?", channel: "Cosmos Explained", duration: 1128, views: 5_602_117, thumb: "space", date: "20260530", maxHeight: 1080 },
  { id: "0c34nw4v", title: "Ocean Waves for Deep Sleep", channel: "Calm Sounds", duration: 3600 * 2, views: 3_310_440, thumb: "ocean", date: "20250311", maxHeight: 1080 },
  { id: "d3s3rt", title: "Crossing the Desert on Foot: 400 km in 12 Days", channel: "Long Way Round", duration: 2410, views: 742_055, thumb: "desert", date: "20261108", maxHeight: 1440 },
];

function hash(s: string): number {
  let h = 0;
  for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0;
  return h;
}

const TIERS = [2160, 1440, 1080, 720, 480] as const;
const LABEL: Record<number, string> = { 2160: "4K", 1440: "1440p", 1080: "1080p", 720: "720p", 480: "480p" };
// Rough bitrates (bytes/s) for size estimates.
const RATE: Record<number, number> = { 2160: 2_600_000, 1440: 1_300_000, 1080: 560_000, 720: 300_000, 480: 150_000 };
const AUDIO_RATE = 16_000;

function videoInfo(e: CatalogEntry): VideoInfo {
  const tiers = TIERS.filter((t) => t <= e.maxHeight);
  return {
    kind: "video",
    id: e.id,
    url: `https://www.youtube.com/watch?v=${e.id}`,
    title: e.title,
    channel: e.channel,
    duration: e.duration,
    viewCount: e.views,
    thumbnail: THUMBS[e.thumb],
    uploadDate: e.date,
    extractor: "Youtube",
    isLive: false,
    hasSubtitles: true,
    qualities: [
      { id: "best", label: `Best (${LABEL[e.maxHeight]})`, sizeEstimate: (RATE[e.maxHeight]! + AUDIO_RATE) * e.duration },
      ...tiers.map((t) => ({
        id: String(t) as VideoInfo["qualities"][number]["id"],
        label: LABEL[t]!,
        sizeEstimate: (RATE[t]! + AUDIO_RATE) * e.duration,
      })),
    ],
    audioSizeEstimate: AUDIO_RATE * e.duration,
  };
}

function playlistInfo(): PlaylistInfo {
  const titles = [
    "Episode 1: Why We Explore",
    "Episode 2: The Coldest Coastline",
    "Episode 3: Living With the Midnight Sun",
    "Episode 4: Fishermen of the North",
    "Episode 5: Into the Ice Caves",
    "Episode 6: The Last Lighthouse Keeper",
    "Episode 7: Chasing the Northern Lights",
    "Episode 8: A Village Without Roads",
    "Episode 9: Storm Season",
    "Episode 10: Islands at the Edge of the Map",
    "Episode 11: The Long Winter",
    "Episode 12: Coming Home",
  ];
  const thumbs: ThumbName[] = ["fjord", "ocean", "alps", "desert", "space", "fjord", "lofi", "alps", "ocean", "fjord", "alps", "desert"];
  return {
    kind: "playlist",
    id: "PLn0rd1c",
    url: "https://www.youtube.com/playlist?list=PLn0rd1c",
    title: "Edge of the Map: The Complete Series",
    channel: "Nordic Drift",
    thumbnail: THUMBS.fjord,
    entryCount: titles.length,
    entries: titles.map((title, i) => ({
      id: `n0rd${i}`,
      url: `https://www.youtube.com/watch?v=n0rd${i}`,
      title,
      channel: "Nordic Drift",
      duration: 1500 + ((i * 377) % 900),
      thumbnail: THUMBS[thumbs[i]!],
      index: i + 1,
    })),
  };
}

const DEFAULT_OPTIONS: DownloadOptions = {
  mode: "video",
  quality: "best",
  container: "mp4",
  audioFormat: "mp3",
  embedThumbnail: true,
  embedMetadata: true,
  subtitles: false,
};

function isTheme(v: string | null): v is Settings["theme"] {
  return v === "light" || v === "dark" || v === "system";
}

function makeItem(e: CatalogEntry, status: Status, extra: Partial<QueueItem> = {}): QueueItem {
  const total = (RATE[Math.min(e.maxHeight, 1080)]! + AUDIO_RATE) * e.duration;
  const now = Date.now();
  return {
    id: `${e.id}-${status}`,
    url: `https://www.youtube.com/watch?v=${e.id}`,
    title: e.title,
    channel: e.channel,
    thumbnail: THUMBS[e.thumb],
    duration: e.duration,
    options: { ...DEFAULT_OPTIONS, quality: "1080" },
    status,
    progress: status === "done" ? 1 : 0,
    downloaded: status === "done" ? total : null,
    total,
    speed: null,
    eta: null,
    stage: null,
    filePath: status === "done" ? `/Users/me/Downloads/${e.title} [${e.id}].mp4` : null,
    error: null,
    createdAt: now - 60_000,
    finishedAt: status === "done" ? now - 30_000 : null,
    turbo: false,
    ...extra,
  };
}

function demoQueue(): QueueItem[] {
  const [fjord, lofi, code, keys, alps, space, ocean, desert] = CATALOG as [
    CatalogEntry, CatalogEntry, CatalogEntry, CatalogEntry, CatalogEntry, CatalogEntry, CatalogEntry, CatalogEntry,
  ];
  const day = 86_400_000;
  const now = Date.now();
  const fjTotal = 912_400_000;
  return [
    makeItem(fjord, "downloading", {
      options: { ...DEFAULT_OPTIONS, quality: "2160" },
      progress: 0.62, downloaded: fjTotal * 0.62, total: fjTotal, speed: 38_400_000, eta: 9, stage: "Downloading video", turbo: true,
      createdAt: now - 50_000,
    }),
    makeItem(code, "processing", { progress: 1, downloaded: 241_000_000, total: 241_000_000, stage: "Merging", createdAt: now - 52_000 }),
    makeItem(lofi, "queued", { options: { ...DEFAULT_OPTIONS, mode: "audio", audioFormat: "mp3" }, total: null, createdAt: now - 40_000 }),
    makeItem(keys, "error", {
      error: { message: "The server refused the download (403). Updating yt-dlp usually fixes this.", hint: "updateYtdlp", detail: "ERROR: unable to download video data: HTTP Error 403: Forbidden" },
      progress: 0.18, createdAt: now - 70_000, finishedAt: now - 20_000,
    }),
    makeItem(alps, "done", { options: { ...DEFAULT_OPTIONS, quality: "2160" }, total: 132_500_000, downloaded: 132_500_000, finishedAt: now - 5 * 60_000, createdAt: now - 6 * 60_000 }),
    makeItem(space, "done", { options: { ...DEFAULT_OPTIONS, mode: "audio", audioFormat: "m4a" }, total: 18_300_000, downloaded: 18_300_000, filePath: `/Users/me/Downloads/${space.title} [${space.id}].m4a`, finishedAt: now - 40 * 60_000, createdAt: now - 41 * 60_000 }),
    makeItem(ocean, "canceled", { progress: 0.08, finishedAt: now - 2 * 3600_000, createdAt: now - 2 * 3600_000 }),
    makeItem(desert, "done", { total: 1_350_000_000, downloaded: 1_350_000_000, finishedAt: now - day - 3600_000, createdAt: now - day - 3700_000 }),
  ];
}

export function createMockBackend(): Backend {
  const scene = params.get("scene");
  const themeParam = params.get("theme");
  const accent = params.get("accent") as Settings["accent"] | null;
  let settings: Settings = {
    downloadDir: "/Users/me/Downloads",
    defaultOptions: { ...DEFAULT_OPTIONS },
    filenameTemplate: "%(title)s [%(id)s].%(ext)s",
    concurrency: 2,
    theme: isTheme(themeParam) ? themeParam : "system",
    accent: accent ?? "blue",
    ytdlpPath: null,
    notify: true,
    subtitleLangs: "en.*,en",
    watchClipboard: true,
    connections: 4,
    turbo: true,
    speedLimit: null,
  };

  const noFfmpeg = params.get("ffmpeg") === "missing";
  const noYtdlp = params.get("ytdlp") === "missing";
  let tools: ToolsStatus = {
    ytdlp: noYtdlp
      ? { found: false, path: null, version: null, source: "missing" }
      : { found: true, path: "/Applications/Grab.app/Contents/MacOS/yt-dlp", version: "2026.11.23", source: "bundled" },
    ffmpeg: noFfmpeg
      ? { found: false, path: null, version: null, source: "missing" }
      : { found: true, path: "/Applications/Grab.app/Contents/MacOS/ffmpeg", version: "8.0.1", source: "bundled" },
    aria2:
      params.get("aria2") === "missing"
        ? { found: false, path: null, version: null, source: "missing" }
        : { found: true, path: "/Applications/Grab.app/Contents/MacOS/aria2c", version: "1.37.0", source: "bundled" },
    phantomjs:
      params.get("phantomjs") === "installed"
        ? { found: true, path: "~/Library/Application Support/dev.abdullahj.grab/tools/phantomjs", version: "2.1.1", source: "managed" }
        : { found: false, path: null, version: null, source: "missing" },
    ffmpegInstallable: true,
    brewAvailable: true,
  };

  let items: QueueItem[] = scene === "queue" || scene === "completed" ? demoQueue() : [];
  const itemListeners = new Set<(i: QueueItem) => void>();
  const removedListeners = new Set<(id: string) => void>();
  const toolListeners = new Set<(p: ToolProgress) => void>();
  const timers = new Map<string, ReturnType<typeof setInterval>>();

  const emit = (item: QueueItem) => itemListeners.forEach((cb) => cb({ ...item }));
  const update = (id: string, patch: Partial<QueueItem>) => {
    const i = items.findIndex((x) => x.id === id);
    if (i < 0) return;
    items[i] = { ...items[i]!, ...patch };
    emit(items[i]!);
  };

  const simulate = (id: string) => {
    const item = items.find((x) => x.id === id);
    if (!item) return;
    const audio = item.options.mode === "audio";
    const dur = item.duration ?? 600;
    const total = audio ? AUDIO_RATE * dur : (RATE[Number(item.options.quality) || 1080] ?? RATE[1080]!) * dur;
    let done = 0;
    let stream = 0;
    const streams = audio ? 1 : 2;
    const sizes = audio ? [total] : [total * 0.92, total * 0.08];
    update(id, { status: "downloading", stage: "Starting", total, downloaded: 0 });
    const t = setInterval(() => {
      const cur = items.find((x) => x.id === id);
      if (!cur || cur.status !== "downloading") return;
      const turbo = settings.turbo && tools.aria2.found;
      const speed = (turbo ? 4_500_000 * Math.min(settings.connections, 8) : 6_000_000) * (0.8 + Math.random() * 0.4);
      done += speed * 0.25;
      const streamSize = sizes[stream]!;
      const before = sizes.slice(0, stream).reduce((a, b) => a + b, 0);
      if (done >= streamSize) {
        if (stream + 1 < streams) {
          stream++;
          done = 0;
        } else {
          clearInterval(t);
          timers.delete(id);
          update(id, { status: "processing", stage: audio ? "Converting audio" : "Merging", progress: 1, speed: null, eta: null, downloaded: total });
          setTimeout(() => {
            const ext = audio ? (item.options.audioFormat === "best" ? "opus" : item.options.audioFormat) : item.options.container;
            update(id, {
              status: "done",
              stage: null,
              finishedAt: Date.now(),
              filePath: `${settings.downloadDir}/${item.title}.${ext}`,
            });
            pump();
          }, 1400);
          return;
        }
      }
      const downloaded = before + Math.min(done, sizes[stream]!);
      update(id, {
        progress: Math.min(1, (stream + Math.min(1, done / sizes[stream]!)) / streams),
        downloaded,
        total,
        speed,
        eta: Math.max(1, (total - downloaded) / speed),
        stage: audio ? "Downloading audio" : stream === 0 ? "Downloading video" : "Downloading audio",
        turbo,
      });
    }, 250);
    timers.set(id, t);
  };

  const pump = () => {
    const running = items.filter((i) => i.status === "downloading" || i.status === "processing").length;
    let slots = settings.concurrency - running;
    for (const it of items) {
      if (slots <= 0) break;
      if (it.status === "queued") {
        simulate(it.id);
        slots--;
      }
    }
  };

  const toolInstall = async (tool: ToolProgress["tool"], total: number) => {
    const emitT = (p: ToolProgress) => toolListeners.forEach((cb) => cb(p));
    emitT({ tool, stage: "checking", downloaded: 0, total: null });
    await sleep(500);
    for (let d = 0; d <= total; d += total / 20) {
      emitT({ tool, stage: "downloading", downloaded: d, total });
      await sleep(90);
    }
    emitT({ tool, stage: "verifying", downloaded: total, total });
    await sleep(400);
    if (tool !== "ytdlp") {
      emitT({ tool, stage: "extracting", downloaded: total, total });
      await sleep(600);
    }
    emitT({ tool, stage: "done", downloaded: total, total });
  };

  return {
    isMock: true,
    appInfo: async () => {
      const p = params.get("platform");
      return { version: "0.1.2", platform: p === "windows" || p === "linux" ? p : "macos", arch: "aarch64" };
    },
    getSettings: async () => ({ ...settings }),
    saveSettings: async (s) => {
      settings = { ...s, concurrency: Math.min(6, Math.max(1, s.concurrency)) };
      pump();
      return { ...settings };
    },

    toolsStatus: async () => {
      await sleep(150);
      return structuredClone(tools);
    },
    installYtdlp: async () => {
      await toolInstall("ytdlp", 36_000_000);
      tools = { ...tools, ytdlp: { found: true, path: "~/.grab/bin/yt-dlp", version: "2026.11.23", source: "managed" } };
      return structuredClone(tools);
    },
    checkYtdlpUpdate: async () => {
      await sleep(900);
      return { current: tools.ytdlp.version, latest: "2026.11.23", updateAvailable: false, source: tools.ytdlp.source };
    },
    updateYtdlp: async () => {
      await sleep(1200);
      return { updated: false, version: tools.ytdlp.version, message: "yt-dlp is up to date." };
    },
    installPhantomjs: async () => {
      await toolInstall("phantomjs", 17_148_816);
      tools = {
        ...tools,
        phantomjs: { found: true, path: "~/Library/Application Support/dev.abdullahj.grab/tools/phantomjs", version: "2.1.1", source: "managed" },
      };
      return structuredClone(tools);
    },
    removePhantomjs: async () => {
      tools = { ...tools, phantomjs: { found: false, path: null, version: null, source: "missing" } };
      return structuredClone(tools);
    },
    installFfmpeg: async () => {
      await toolInstall("ffmpeg", 84_000_000);
      tools = { ...tools, ffmpeg: { found: true, path: "~/.grab/bin/ffmpeg", version: "nightly 2026-11-20", source: "managed" } };
      return structuredClone(tools);
    },

    fetchInfo: async (url, playlist): Promise<MediaInfo> => {
      await sleep(params.has("slow") ? 60_000 : 1100);
      const u = url.toLowerCase();
      if (u.includes("phantom") && !tools.phantomjs.found) {
        throw {
          message: "Grab needs PhantomJS (about 17 MB) to open links from this site. It's installed once into Grab's own folder.",
          hint: "installPhantomjs",
          detail: "ERROR: [Example] x1: PhantomJS not found, Please download it from https://phantomjs.org/download.html",
        };
      }
      if (u.includes("private")) {
        throw { message: "This video is private.", detail: "ERROR: [youtube] abc: Private video. Sign in if you've been granted access to this video" };
      }
      if (u.includes("/playlist") || (u.includes("list=") && (playlist || !u.includes("v=")))) {
        return playlistInfo();
      }
      const byId = CATALOG.find((c) => url.includes(c.id));
      return videoInfo(byId ?? CATALOG[hash(url) % CATALOG.length]!);
    },

    getQueue: async () => items.map((i) => ({ ...i })),
    startDownload: async (req) => {
      const existing = items.find((i) => i.id === req.id);
      const base: QueueItem = {
        ...req,
        status: "queued",
        progress: 0,
        downloaded: null,
        total: null,
        speed: null,
        eta: null,
        stage: null,
        filePath: null,
        error: null,
        createdAt: Date.now(),
        finishedAt: null,
        turbo: false,
      };
      if (existing) items = items.map((i) => (i.id === req.id ? base : i));
      else items.push(base);
      emit(base);
      pump();
      return base;
    },
    cancelDownload: async (id) => {
      const t = timers.get(id);
      if (t) clearInterval(t);
      timers.delete(id);
      update(id, { status: "canceled", speed: null, eta: null, stage: null, finishedAt: Date.now() });
      pump();
    },
    retryDownload: async (id) => {
      update(id, { status: "queued", progress: 0, error: null, downloaded: null, finishedAt: null });
      pump();
    },
    removeDownload: async (id) => {
      const t = timers.get(id);
      if (t) clearInterval(t);
      items = items.filter((i) => i.id !== id);
      removedListeners.forEach((cb) => cb(id));
      pump();
    },
    clearDownloads: async (statuses) => {
      const gone = items.filter((i) => statuses.includes(i.status));
      items = items.filter((i) => !statuses.includes(i.status));
      gone.forEach((g) => removedListeners.forEach((cb) => cb(g.id)));
    },
    revealDownload: async () => {},
    openDownload: async () => {},
    openDownloadDir: async () => {},
    openLicenses: async () => {},

    pickFolder: async () => "/Users/me/Movies/Grab",
    pickFile: async () => "/opt/homebrew/bin/yt-dlp",
    readClipboard: async () => params.get("clipboard"),
    openUrl: async (url) => {
      window.open(url, "_blank", "noopener");
    },

    onItem: (cb) => {
      itemListeners.add(cb);
      return () => itemListeners.delete(cb);
    },
    onRemoved: (cb) => {
      removedListeners.add(cb);
      return () => removedListeners.delete(cb);
    },
    onToolProgress: (cb) => {
      toolListeners.add(cb);
      return () => toolListeners.delete(cb);
    },
    window: { minimize: async () => {}, toggleMaximize: async () => {}, close: async () => {} },
  };
}
