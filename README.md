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
- **Everything included.** One installer per platform ships yt-dlp, FFmpeg and aria2.
  Nothing to install, nothing downloaded on first launch.
- **Turbo mode.** aria2 fetches each file over several connections (1–16, default 4), with
  an automatic fallback to yt-dlp's own downloader if a site refuses it. Optional speed limit.
- **Friendly errors.** "This video is private" instead of a stack trace, with a one-click
  "Update yt-dlp" when a site changes.
- **A few sites need PhantomJS**; Grab offers a one-click install when needed (verified
  against the official checksums, and removable from Settings → Tools).
- **Light and dark**, seven accent colors, and it follows your system by default.

<table>
  <tr>
    <td><img src="docs/screenshots/queue-dark.png" alt="Download queue in dark mode" /></td>
    <td><img src="docs/screenshots/playlist-light.png" alt="Selecting videos from a playlist" /></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/settings-speed-dark.png" alt="Speed settings with Turbo mode" /></td>
    <td><img src="docs/screenshots/empty-light.png" alt="Empty state" /></td>
  </tr>
</table>

## Install

Grab is in early development. When a release is published, download **one file** for your
platform from the [**Releases**](https://github.com/abdullahjdev/grab-dl/releases) page.
yt-dlp, FFmpeg (with ffprobe) and aria2 are already inside.

| Platform | File | Size |
| --- | --- | --- |
| macOS 11+ (Apple Silicon and Intel) | `Grab_x.y.z_universal.dmg` | not measured yet |
| Windows 10/11 | `Grab_x.y.z_x64-setup.exe` or `.msi` | not measured yet |
| Linux (any distro, incl. Arch) | `Grab_x.y.z_amd64.AppImage` | 248 MB |
| Debian / Ubuntu | `Grab_x.y.z_amd64.deb` | 188 MB |

Most of that is FFmpeg, which is built with every codec so any site's formats can be merged
and converted. Linux sizes are from a local build of v0.1.0; macOS and Windows will be filled in after
the first release build.

> **Linux AppImage:** `chmod +x Grab_*.AppImage` and run it. If your distro lacks FUSE 2
> (`fuse2` on Arch), run it with `--appimage-extract-and-run`.
>
> **First launch on macOS:** builds aren't notarized yet, so macOS may say the app
> "can't be opened". Right-click Grab in Applications → **Open** → **Open**.
> On Windows, SmartScreen may ask you to click **More info → Run anyway**.

### What's inside

| Tool | Version | Used for |
| --- | --- | --- |
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | 2026.11.23 | Reading pages and downloading |
| [FFmpeg](https://ffmpeg.org) + ffprobe | static GPL build | Merging HD video and audio, MP3, artwork |
| [aria2](https://aria2.github.io) | 1.37.0 | Turbo mode (several connections per file) |

Sites change all the time, so **yt-dlp can update itself**: Settings → Tools → Check for
Updates downloads the newest official release (SHA-256 verified) next to the bundled one and
uses whichever is newer. You can also point Grab at your own yt-dlp build there. Licenses and
exact sources: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

### About speed

Your internet connection sets the ceiling; no app can go faster than that. Many sites,
though, slow down *each connection* on purpose. That's where **Turbo mode** helps: aria2
opens several connections to the same file and downloads its parts in parallel. If a site
rejects that (for example with HTTP 403), Grab retries once with a single connection
automatically, and you'll see "Retrying without Turbo" in the queue. Items downloading in
Turbo mode show a ⚡ badge.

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
npm run sidecars        # download + verify yt-dlp, FFmpeg and aria2 for your machine (optional for dev)
npm run tauri dev       # run the desktop app with hot reload
npm run build:app       # self-contained installers in src-tauri/target/release/bundle
```

`npm run sidecars` puts the tools in `src-tauri/binaries/` (git-ignored), where debug builds
find them. Without them, `tauri dev` falls back to yt-dlp / ffmpeg / aria2c on your `PATH`.
`npm run build:app` fetches the tools for the target and runs `tauri build` with the sidecar
config; extra arguments are passed through (e.g. `-- --bundles appimage`).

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
| `?ffmpeg=missing`, `?ytdlp=missing` | Show the repair banners |
| `?aria2=missing` | Turbo mode unavailable |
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
  the UI as events. In Turbo mode yt-dlp hands the transfer to aria2c
  (`--downloader aria2c -x N -s N`), whose own readout lines are parsed instead.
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
- [FFmpeg](https://ffmpeg.org) (GPL build), static builds from
  [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds) and
  [Martin Riedl's build server](https://ffmpeg.martin-riedl.de) (macOS)
- [aria2](https://aria2.github.io) (GPL-2.0), Linux build by
  [abcfy2/aria2-static-build](https://github.com/abcfy2/aria2-static-build)
- [Tauri](https://tauri.app), [React](https://react.dev), [Motion](https://motion.dev),
  [Lucide](https://lucide.dev), [Inter](https://rsms.me/inter/)

Grab is not affiliated with yt-dlp, FFmpeg or any website it can download from.

## License

Grab is [MIT](LICENSE) © 2026 Muhammad Abdullah. The bundled tools keep their own licenses
(Unlicense, GPL-3.0, GPL-2.0); see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
