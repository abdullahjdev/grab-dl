<div align="center">

<img src="assets/app-icon.svg" width="112" alt="Grab app icon" />

# Grab

**A beautiful, native-feeling desktop app for [yt-dlp](https://github.com/yt-dlp/yt-dlp).**
Paste a link, pick a quality, done.

[![CI](https://github.com/abdullahjdev/grab-dl/actions/workflows/ci.yml/badge.svg)](https://github.com/abdullahjdev/grab-dl/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/abdullahjdev/grab-dl?include_prereleases&sort=semver)](https://github.com/abdullahjdev/grab-dl/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-lightgrey)

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/hero-dark.png" />
  <img src="docs/screenshots/hero-light.png" alt="Grab showing a video preview with quality options above the download queue" width="880" />
</picture>

</div>

## Why Grab?

yt-dlp is the best downloader there is, but it lives in the terminal. Grab wraps it in a
calm, modern interface inspired by macOS Sonoma and Sequoia, without hiding what makes
yt-dlp great.

- **Paste and go.** Press <kbd>⌘V</kbd> / <kbd>Ctrl+V</kbd> anywhere, or click the
  suggestion when Grab spots a link on your clipboard.
- **See before you save.** Thumbnail, title, channel, length and views, plus estimated
  file sizes for every quality.
- **Pick exactly what you want.** Video up to 4K (MP4 or MKV) or audio only
  (MP3, M4A, Opus or the original stream). Embed thumbnails, metadata and subtitles.
- **Whole playlists.** Choose which videos to keep with checkboxes.
- **A real queue.** Live progress, speed and time left, with cancel, retry, open and
  "show in folder". Run 1–6 downloads at once.
- **Zero setup.** On first launch Grab fetches the official yt-dlp build for your system
  and verifies its SHA-256 checksum. ffmpeg is one click away.
- **Friendly errors.** "This video is private" instead of a stack trace, with a one-click
  "Update yt-dlp" when a site changes.
- **Light and dark**, seven accent colors, and it follows your system by default.

<table>
  <tr>
    <td><img src="docs/screenshots/queue-dark.png" alt="Download queue in dark mode" /></td>
    <td><img src="docs/screenshots/playlist-light.png" alt="Selecting videos from a playlist" /></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/settings-appearance-dark.png" alt="Appearance settings" /></td>
    <td><img src="docs/screenshots/empty-light.png" alt="Empty state" /></td>
  </tr>
</table>

## Install

Grab is in early development. When a release is published, download the installer for your
platform from the [**Releases**](https://github.com/abdullahjdev/grab-dl/releases) page:

| Platform | File |
| --- | --- |
| macOS 11+ (Apple Silicon and Intel) | `Grab_x.y.z_universal.dmg` |
| Windows 10/11 | `Grab_x.y.z_x64-setup.exe` or `.msi` |
| Linux | `Grab_x.y.z_amd64.AppImage` or `.deb` |

> **First launch on macOS:** builds aren't notarized yet, so macOS may say the app
> "can't be opened". Right-click Grab in Applications → **Open** → **Open**.
> On Windows, SmartScreen may ask you to click **More info → Run anyway**.

### yt-dlp and ffmpeg

- **yt-dlp** is downloaded automatically into Grab's data folder on first launch, from the
  [official yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases), and checked against
  the release's `SHA2-256SUMS`. Prefer your own build? Choose it in **Settings → Tools**.
- **ffmpeg** is needed to merge HD video with audio, convert to MP3 and embed artwork.
  If it isn't installed, Grab shows a banner:
  - **Windows / Linux**: one click downloads a static build from
    [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds) (checksum verified).
  - **macOS**: Grab runs `brew install ffmpeg` if you use [Homebrew](https://brew.sh),
    or links to [ffmpeg.org](https://ffmpeg.org/download.html).

  Without ffmpeg, downloads still work using single-file formats (often up to 720p).

## Build from source

You need [Node.js 20+](https://nodejs.org), [Rust](https://rustup.rs) (stable) and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. On Debian/Ubuntu:

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

Then:

```bash
git clone https://github.com/abdullahjdev/grab-dl.git
cd grab-dl
npm install
npm run tauri dev       # run the desktop app with hot reload
npm run tauri build     # build installers into src-tauri/target/release/bundle
```

### Working on the UI in a browser

`npm run dev` starts the interface at http://localhost:1420 with a **mock backend** (fake
videos and simulated progress), so you can work on the design without Rust or network access.
URL parameters set up demo scenes:

| Parameter | Effect |
| --- | --- |
| `?scene=queue` | Queue with items in every state |
| `?theme=dark` / `light` | Force a theme |
| `?accent=purple` | Accent color (`blue`, `purple`, `pink`, `red`, `orange`, `green`, `graphite`) |
| `?platform=windows` / `linux` | Show that platform's title bar |
| `?ffmpeg=missing`, `?ytdlp=missing` | Show the setup banners |
| `?clipboard=<url>` | Pretend a link is on the clipboard |

Paste any link to see a preview; links containing `playlist` show a playlist and links
containing `private` show an error. `npm run screenshots` regenerates everything in
`docs/screenshots/` with headless Chromium (set `CHROME_PATH` to use a local Chrome).

### Checks

```bash
npm run lint && npm run typecheck && npm run build
cd src-tauri && cargo test && cargo clippy --all-targets
```

## How it works

```
React UI ──invoke/events──▶ Rust (Tauri 2) ──spawns──▶ yt-dlp ──▶ ffmpeg
```

- **`fetch_info`** runs `yt-dlp -J --flat-playlist` and turns the JSON into a compact preview
  (available qualities with size estimates, or the playlist's entries).
- **`start_download`** adds an item to a queue that runs up to *N* yt-dlp processes. Each one
  is started with `--newline` and custom `--progress-template`s that print one JSON object per
  line, so progress, speed, ETA and post-processing steps are parsed reliably and streamed to
  the UI as events.
- **`cancel_download`** stops the whole process tree (yt-dlp and any ffmpeg it started) and
  removes partial files.
- Settings and download history are stored as JSON in the app data folder.

| Layer | Tech |
| --- | --- |
| Shell | [Tauri 2](https://tauri.app) (Rust) |
| UI | React 19, TypeScript (strict), Vite, CSS Modules |
| Motion & icons | [Motion](https://motion.dev), [Lucide](https://lucide.dev) |
| State | [Zustand](https://zustand.docs.pmnd.rs) |
| Font | System font (SF Pro on macOS), [Inter](https://rsms.me/inter/) as fallback |

## Contributing

Contributions are very welcome, from typo fixes to new features. Read
[CONTRIBUTING.md](CONTRIBUTING.md) to get started, and look for issues labelled
**good first issue**.

## Legal

Grab is a graphical interface for yt-dlp and does not host or distribute any media.
Only download content you own or have permission to download, and respect the terms of
service of the sites you use. You are responsible for how you use this software.

## Credits

- [yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense), which does all the heavy lifting
- [FFmpeg](https://ffmpeg.org) (LGPL/GPL) and the static builds from
  [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds)
- [Tauri](https://tauri.app), [React](https://react.dev), [Motion](https://motion.dev),
  [Lucide](https://lucide.dev), [Inter](https://rsms.me/inter/)

Grab is not affiliated with yt-dlp, FFmpeg or any website it can download from.

## License

[MIT](LICENSE) © 2026 Muhammad Abdullah
