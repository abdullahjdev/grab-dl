# Third-party notices

Grab itself is released under the [MIT License](LICENSE). Its installers also ship three
separate command-line programs that Grab runs as independent processes. They are
distributed alongside Grab ("mere aggregation") under their own licenses, which are
unaffected by Grab's license. Their full license texts are included in every installer
(`licenses/` next to the app's resources) and can be opened from
**Settings → Tools → Open-source components → View License Texts**.

The exact versions, download URLs and SHA-256 checksums are pinned in
[`scripts/sidecars.json`](scripts/sidecars.json); [`scripts/fetch-sidecars.mjs`](scripts/fetch-sidecars.mjs)
refuses any file whose checksum doesn't match.

## yt-dlp

- **Version:** 2026.11.23
- **License:** [The Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE) (public domain)
- **Source code:** https://github.com/yt-dlp/yt-dlp/tree/2026.11.23
- **Binaries:** official standalone builds from the
  [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.11.23)
  (`yt-dlp_linux`, `yt-dlp.exe`, `yt-dlp_macos`), verified against the release's `SHA2-256SUMS`.
- The standalone builds embed a Python runtime and other libraries; see the yt-dlp
  repository for their notices.
- Grab can download newer yt-dlp releases at runtime (Settings → Tools → Check for Updates).
  These come from the same official release page and are verified the same way.

## FFmpeg (ffmpeg and ffprobe)

- **License:** GNU General Public License v3.0 or later (GPL build), see `licenses/ffmpeg-LICENSE.txt`
- **Windows and Linux:** static GPL builds by [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds),
  release `autobuild-2026-11-28-21-46`, FFmpeg `N-129351-gcf5dd2e0b9`.
  - FFmpeg source for this exact commit: https://github.com/FFmpeg/FFmpeg/tree/cf5dd2e0b9
  - Build scripts and the sources of every bundled library:
    https://github.com/yt-dlp/FFmpeg-Builds (each library's version is pinned in its `scripts.d/` file)
- **macOS:** static release builds from [Martin Riedl's FFmpeg build server](https://ffmpeg.martin-riedl.de),
  which publishes the source code and build configuration for every build on its site.

## aria2

- **Version:** 1.37.0
- **License:** GNU General Public License v2.0 or later, with an exception that permits linking
  with OpenSSL. See `licenses/aria2-COPYING.txt` and `licenses/aria2-LICENSE.OpenSSL.txt`.
- **Source code:** https://github.com/aria2/aria2/releases/tag/release-1.37.0
  (`aria2-1.37.0.tar.xz`, SHA-256 `60a420ad7085eb616cb6e2bdf0a7206d68ff3d37fb5a956dc44242eb2f79b66b`)
- **Windows:** the official build from the aria2 project (`aria2-1.37.0-win-64bit-build1.zip`).
- **Linux:** fully static build by [abcfy2/aria2-static-build](https://github.com/abcfy2/aria2-static-build),
  made in public GitHub Actions from the official 1.37.0 source.
- **macOS:** compiled by Grab's release workflow from the official source tarball above with
  [`scripts/build-aria2-macos.sh`](scripts/build-aria2-macos.sh) (unmodified source, system libraries only).

## PhantomJS (optional, downloaded on demand)

- **Version:** 2.1.1
- **License:** BSD 3-Clause
- **Source code:** https://github.com/ariya/phantomjs (tag `2.1.1`)
- **Not bundled.** A few sites' yt-dlp extractors need it; when one does, Grab offers a
  one-click install into its own tools folder (Settings → Tools → Optional also has it).
- **Binaries:** the official 2.1.1 builds published at https://phantomjs.org/download
  (hosted at `bitbucket.org/ariya/phantomjs/downloads`), with a byte-identical mirror at
  `github.com/Medium/phantomjs/releases/tag/v2.1.1` as a fallback. Both are verified against
  the official SHA-256 checksums pinned in `src-tauri/src/phantomjs.rs`:
  - `phantomjs-2.1.1-linux-x86_64.tar.bz2` `86dd9a4bf4aee45f1a84c9f61cf1947c1d6dce9b9e8d2a907105da7852460d2f`
  - `phantomjs-2.1.1-macosx.zip` `538cf488219ab27e309eafc629e2bcee9976990fe90b1ec334f541779150f8c1`
  - `phantomjs-2.1.1-windows.zip` `d9fb05623d6b26d3654d008eab3adafd1f6350433dfd16138c46161f42c7dcc8`
- The macOS build is x86_64 and runs through Rosetta 2 on Apple Silicon.

## Written offer

For the GPL-licensed programs above, the corresponding source code is available at the
links listed. If any link stops working, open an issue at
https://github.com/abdullahjdev/grab-dl/issues and a copy of the complete corresponding source
for any version shipped with Grab will be provided, for at least three years after that
version's release.

## Libraries used by Grab itself

Grab's own code depends on open-source packages from npm and crates.io (Tauri, React, Motion,
Lucide, Zustand, Inter, reqwest, serde, tokio and others), all under permissive licenses (MIT,
Apache-2.0, ISC or OFL-1.1 for the Inter font). Their license files are distributed with the
packages; see `package-lock.json` and `src-tauri/Cargo.lock` for exact versions.
