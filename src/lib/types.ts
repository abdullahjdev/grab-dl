// Types shared with the Rust backend (serde camelCase).

export type Platform = "macos" | "windows" | "linux";

export interface AppInfo {
  version: string;
  platform: Platform;
  arch: string;
}

export type Mode = "video" | "audio";
export type Quality = "best" | "2160" | "1440" | "1080" | "720" | "480";
export type Container = "mp4" | "mkv";
export type AudioFormat = "best" | "mp3" | "m4a" | "opus";

export interface DownloadOptions {
  mode: Mode;
  quality: Quality;
  container: Container;
  audioFormat: AudioFormat;
  embedThumbnail: boolean;
  embedMetadata: boolean;
  subtitles: boolean;
}

export type Theme = "system" | "light" | "dark";
export type Accent = "blue" | "purple" | "pink" | "red" | "orange" | "green" | "graphite";

export interface Settings {
  downloadDir: string;
  defaultOptions: DownloadOptions;
  filenameTemplate: string;
  concurrency: number;
  /** Connections per download (1–16). */
  connections: number;
  /** Use aria2c when available. */
  turbo: boolean;
  /** Bytes per second, or null for no limit. */
  speedLimit: number | null;
  theme: Theme;
  accent: Accent;
  ytdlpPath: string | null;
  notify: boolean;
  subtitleLangs: string;
  watchClipboard: boolean;
}

export type Hint = "updateYtdlp" | "installFfmpeg" | "installYtdlp" | "installPhantomjs" | "retry";

export interface ErrorInfo {
  message: string;
  hint?: Hint;
  detail?: string;
}

export interface QualityOption {
  id: Quality;
  label: string;
  sizeEstimate?: number;
}

export interface VideoInfo {
  kind: "video";
  id: string;
  url: string;
  title: string;
  channel: string | null;
  duration: number | null;
  viewCount: number | null;
  thumbnail: string | null;
  uploadDate: string | null;
  extractor: string | null;
  isLive: boolean;
  hasSubtitles: boolean;
  qualities: QualityOption[];
  audioSizeEstimate: number | null;
}

export interface PlaylistEntry {
  id: string;
  url: string;
  title: string;
  channel: string | null;
  duration: number | null;
  thumbnail: string | null;
  index: number;
}

export interface PlaylistInfo {
  kind: "playlist";
  id: string;
  url: string;
  title: string;
  channel: string | null;
  thumbnail: string | null;
  entryCount: number;
  entries: PlaylistEntry[];
}

export type MediaInfo = VideoInfo | PlaylistInfo;

export type Status = "queued" | "downloading" | "processing" | "done" | "error" | "canceled";

export interface QueueItem {
  id: string;
  url: string;
  title: string;
  channel: string | null;
  thumbnail: string | null;
  duration: number | null;
  options: DownloadOptions;
  status: Status;
  progress: number;
  downloaded: number | null;
  total: number | null;
  speed: number | null;
  eta: number | null;
  stage: string | null;
  filePath: string | null;
  error: ErrorInfo | null;
  createdAt: number;
  finishedAt: number | null;
  /** The current attempt runs through aria2c (Turbo mode). */
  turbo: boolean;
}

export interface DownloadRequest {
  id: string;
  url: string;
  title: string;
  channel: string | null;
  thumbnail: string | null;
  duration: number | null;
  options: DownloadOptions;
}

export type ToolSource = "bundled" | "custom" | "managed" | "system" | "missing";

export interface ToolInfo {
  found: boolean;
  path: string | null;
  version: string | null;
  source: ToolSource;
}

export interface ToolsStatus {
  ytdlp: ToolInfo;
  ffmpeg: ToolInfo;
  aria2: ToolInfo;
  /** Optional; installed on demand for the few sites that need it. */
  phantomjs: ToolInfo;
  ffmpegInstallable: boolean;
  brewAvailable: boolean;
}

export type ToolKind = "ytdlp" | "ffmpeg" | "phantomjs";

export interface ToolProgress {
  tool: ToolKind;
  stage: "checking" | "downloading" | "verifying" | "extracting" | "installing" | "done";
  downloaded: number;
  total: number | null;
}

export interface UpdateCheck {
  current: string | null;
  latest: string;
  updateAvailable: boolean;
  source: ToolSource;
}

export interface UpdateResult {
  updated: boolean;
  version: string | null;
  message: string;
}
