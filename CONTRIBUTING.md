# Contributing to Grab

Thanks for helping make Grab better! This guide gets you from zero to a pull request.

## Ways to help

- **Report a bug** or **suggest a feature** with the issue templates.
- **Pick up an issue.** Ones labelled `good first issue` are small and well described.
- **Improve the docs**, translations of wording, or screenshots.
- **Polish the design.** Spacing, contrast and motion details matter here.

If you plan a bigger change, open an issue first so we can agree on the approach.

## Setup

1. Install [Node.js 20+](https://nodejs.org), [Rust](https://rustup.rs) and the
   [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
2. Clone and install:

   ```bash
   git clone https://github.com/abdullahjdev/grab-dl.git
   cd grab-dl
   npm install
   ```

3. Get the bundled tools (optional, but recommended for testing downloads):

   ```bash
   npm run sidecars    # yt-dlp, FFmpeg + ffprobe, aria2c → src-tauri/binaries/ (git-ignored)
   ```

   The script reads pinned URLs and SHA-256 checksums from `scripts/sidecars.json`, verifies
   every download and names the files the way Tauri expects (`<name>-<target triple>`). Pass
   `--target <triple>` to fetch for another platform and `--force` to re-download. Debug builds
   use these files; without them Grab falls back to tools on your `PATH`.

4. Run it:

   ```bash
   npm run tauri dev   # full desktop app
   npm run dev         # UI only, in the browser, with a mock backend
   npm run build:app   # installers with everything bundled
   ```

The browser mode is the fastest way to work on the interface. See the README for the URL
parameters that set up demo scenes.

## Project layout

```
src/                     React + TypeScript UI
  components/            screens and building blocks (CSS Modules next to each file)
  components/ui/         primitives: buttons, segmented control, toggle, progress…
  lib/                   backend interface, Tauri implementation, formatting helpers
  mock/                  browser mock backend and generated thumbnails
  store.ts               app state (Zustand)
  styles/global.css      design tokens (colors, radii, shadows) for light and dark
src-tauri/               Rust backend (Tauri 2)
  src/commands.rs        commands called from the UI
  src/queue.rs           download queue, process handling, progress events
  src/options.rs         download options → yt-dlp arguments (unit-tested)
  src/progress.rs        progress template + line parser (unit-tested)
  src/info.rs            yt-dlp JSON → preview data (unit-tested)
  src/tools.rs           finding bundled tools, yt-dlp self-update, checksums
  src/aria2.rs           aria2c progress parser for Turbo mode (unit-tested)
  src/error.rs           friendly error messages (unit-tested)
scripts/                 sidecar fetching (sidecars.json), aria2 macOS build, icon, screenshots
src-tauri/licenses/      license texts of the bundled tools (shipped in the installers)
```

## Before you open a pull request

```bash
npm run lint
npm run typecheck
npm run build
cd src-tauri && cargo fmt && cargo clippy --all-targets && cargo test
```

- Keep pull requests focused: one fix or feature per PR.
- For UI changes, check **light and dark** mode and a **small window** (900×600), and add
  before/after screenshots (`npm run screenshots` helps).
- Use design tokens from `src/styles/global.css` instead of hard-coded colors.
- New backend logic should come with unit tests where practical.
- Write clear commit messages in the imperative mood ("Add playlist range picker").

### Optional integration tests

Two ignored Rust tests exercise the real tools:

```bash
cd src-tauri
# Downloads and verifies the real yt-dlp release (needs network):
cargo test network_install_ytdlp -- --ignored
# Runs yt-dlp against a URL and checks the progress output parses:
GRAB_TEST_YTDLP=$(which yt-dlp) GRAB_TEST_URL=https://example.com/video.mp4 \
  cargo test real_ytdlp -- --ignored
```

## Updating the bundled tools (maintainers)

Edit `scripts/sidecars.json`: new version, URLs and SHA-256 of each artifact (take them from
the publisher's checksum file, e.g. yt-dlp's `SHA2-256SUMS` or FFmpeg-Builds'
`checksums.sha256`). FFmpeg-Builds only keeps recent `autobuild-*` releases, so bump FFmpeg
before each release. Run `npm run sidecars -- --force`, test, and update
`THIRD_PARTY_NOTICES.md` and the license texts in `src-tauri/licenses/` if they changed.

## Releasing (maintainers)

Bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`,
then push a tag such as `v0.2.0`. The Release workflow fetches the bundled tools for each
target (compiling aria2 on macOS), builds every platform and opens a draft GitHub release to
review and publish.

## Code of conduct

Be kind and assume good intent. Harassment or disrespect of any kind isn't welcome.
