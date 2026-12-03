//! Locating, installing and updating the external tools Grab drives: yt-dlp and ffmpeg.
//!
//! Managed copies live in `<app data>/bin`. Every binary downloaded by Grab comes from
//! the official GitHub releases and is verified against the release's SHA-256 checksums
//! before it is made executable.

use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;

use crate::error::{AppResult, ErrorInfo, Hint};
use crate::process;

const USER_AGENT: &str = concat!("grab-dl/", env!("CARGO_PKG_VERSION"));
const YTDLP_REPO: &str = "yt-dlp/yt-dlp";
const FFMPEG_BUILDS: &str = "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Shipped inside the app.
    Bundled,
    Custom,
    Managed,
    System,
    Missing,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolInfo {
    pub found: bool,
    pub path: Option<String>,
    pub version: Option<String>,
    pub source: Source,
}

impl ToolInfo {
    fn missing() -> Self {
        Self {
            found: false,
            path: None,
            version: None,
            source: Source::Missing,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsStatus {
    pub ytdlp: ToolInfo,
    pub ffmpeg: ToolInfo,
    pub aria2: ToolInfo,
    /// Optional, installed on demand for the few sites that need it.
    pub phantomjs: ToolInfo,
    /// Whether Grab can download ffmpeg itself on this platform.
    pub ffmpeg_installable: bool,
    /// macOS only: Homebrew is available to install ffmpeg.
    pub brew_available: bool,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolKind {
    Ytdlp,
    Ffmpeg,
    Phantomjs,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Checking,
    Downloading,
    Verifying,
    Extracting,
    Installing,
    Done,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolProgress {
    pub tool: ToolKind,
    pub stage: Stage,
    pub downloaded: u64,
    pub total: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    pub current: Option<String>,
    pub latest: String,
    pub update_available: bool,
    pub source: Source,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateResult {
    pub updated: bool,
    pub version: Option<String>,
    pub message: String,
}

pub fn exe_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// Directories searched besides PATH. GUI apps on macOS start with a minimal PATH that
/// doesn't include Homebrew, so look there explicitly.
fn extra_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(unix) {
        dirs.extend(
            [
                "/opt/homebrew/bin",
                "/usr/local/bin",
                "/usr/bin",
                "/snap/bin",
            ]
            .map(PathBuf::from),
        );
        if let Some(home) = std::env::var_os("HOME") {
            dirs.push(PathBuf::from(home).join(".local/bin"));
        }
    }
    dirs
}

pub fn search_path(name: &str) -> Option<PathBuf> {
    let file = exe_name(name);
    let path_dirs = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default();
    path_dirs
        .into_iter()
        .chain(extra_dirs())
        .map(|d| d.join(&file))
        .find(|p| is_executable(p))
}

fn is_executable(p: &Path) -> bool {
    match std::fs::metadata(p) {
        Ok(m) if m.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                m.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            {
                true
            }
        }
        _ => false,
    }
}

/// Grab's own tool folders inside the app data directory.
#[derive(Debug, Clone)]
pub struct ToolDirs {
    /// Downloaded tools (yt-dlp updates; ffmpeg installs from older versions).
    pub bin: PathBuf,
    /// Links that give bundled tools the exact names yt-dlp expects.
    pub links: PathBuf,
}

pub fn managed_ytdlp(bin_dir: &Path) -> PathBuf {
    bin_dir.join(exe_name("yt-dlp"))
}

pub fn managed_ffmpeg(bin_dir: &Path) -> PathBuf {
    bin_dir.join(exe_name("ffmpeg"))
}

/// A tool shipped next to the app executable (Tauri sidecar).
///
/// Linux packages install sidecars into `/usr/bin`, so they are shipped as
/// `grab-<name>` there to avoid clashing with system packages. Debug builds also look
/// in `src-tauri/binaries/` where `scripts/fetch-sidecars.mjs` puts them.
pub fn sidecar(name: &str) -> Option<PathBuf> {
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        for file in [exe_name(&format!("grab-{name}")), exe_name(name)] {
            let p = dir.join(file);
            if is_executable(&p) {
                return Some(p);
            }
        }
    }
    if cfg!(debug_assertions) {
        let triple = env!("GRAB_TARGET_TRIPLE");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("binaries");
        for file in [format!("grab-{name}-{triple}"), format!("{name}-{triple}")] {
            let p = dir.join(exe_name(&file));
            if is_executable(&p) {
                return Some(p);
            }
        }
    }
    None
}

/// Returns a path to `target` whose file name is exactly `name` (yt-dlp identifies
/// ffmpeg, ffprobe and aria2c by file name), creating a link in `links` when needed.
pub fn with_exact_name(target: &Path, name: &str, links: &Path) -> PathBuf {
    let wanted = exe_name(name);
    if target.file_name().and_then(|f| f.to_str()) == Some(wanted.as_str()) {
        return target.to_path_buf();
    }
    let link = links.join(&wanted);
    if link_points_to(&link, target) {
        return link;
    }
    let _ = std::fs::create_dir_all(links);
    let _ = std::fs::remove_file(&link);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, &link).is_ok();
    #[cfg(not(unix))]
    let made = std::fs::hard_link(target, &link).is_ok() || std::fs::copy(target, &link).is_ok();
    if made {
        link
    } else {
        target.to_path_buf()
    }
}

fn link_points_to(link: &Path, target: &Path) -> bool {
    #[cfg(unix)]
    {
        std::fs::read_link(link).is_ok_and(|t| t == target)
    }
    #[cfg(not(unix))]
    {
        match (std::fs::metadata(link), std::fs::metadata(target)) {
            (Ok(a), Ok(b)) => a.len() == b.len(),
            _ => false,
        }
    }
}

/// yt-dlp to use. Order: user-chosen binary → the newer of the bundled copy and a
/// self-updated copy → yt-dlp on PATH.
pub async fn resolve_ytdlp(custom: Option<&str>, dirs: &ToolDirs) -> Option<(PathBuf, Source)> {
    if let Some(c) = custom.map(PathBuf::from).filter(|p| is_executable(p)) {
        return Some((c, Source::Custom));
    }
    let managed = Some(managed_ytdlp(&dirs.bin)).filter(|p| is_executable(p));
    match (sidecar("yt-dlp"), managed) {
        (Some(bundled), Some(managed)) => {
            let (b, m) = tokio::join!(ytdlp_version(&bundled), ytdlp_version(&managed));
            match (b, m) {
                (Some(b), Some(m)) if is_newer(&m, &b) => Some((managed, Source::Managed)),
                (None, Some(_)) => Some((managed, Source::Managed)),
                _ => Some((bundled, Source::Bundled)),
            }
        }
        (Some(bundled), None) => Some((bundled, Source::Bundled)),
        (None, Some(managed)) => Some((managed, Source::Managed)),
        (None, None) => search_path("yt-dlp").map(|p| (p, Source::System)),
    }
}

/// ffmpeg to use (with ffprobe next to it). Order: bundled → downloaded → PATH.
pub fn locate_ffmpeg(dirs: &ToolDirs) -> Option<(PathBuf, Source)> {
    if let Some(ff) = sidecar("ffmpeg") {
        let named = with_exact_name(&ff, "ffmpeg", &dirs.links);
        if let Some(probe) = sidecar("ffprobe") {
            with_exact_name(&probe, "ffprobe", &dirs.links);
        }
        return Some((named, Source::Bundled));
    }
    let managed = managed_ffmpeg(&dirs.bin);
    if is_executable(&managed) {
        return Some((managed, Source::Managed));
    }
    search_path("ffmpeg").map(|p| (p, Source::System))
}

/// aria2c for Turbo mode. Order: bundled → PATH.
pub fn locate_aria2(dirs: &ToolDirs) -> Option<(PathBuf, Source)> {
    if let Some(a) = sidecar("aria2c") {
        return Some((with_exact_name(&a, "aria2c", &dirs.links), Source::Bundled));
    }
    search_path("aria2c").map(|p| (p, Source::System))
}

pub async fn aria2_version(path: &Path) -> Option<String> {
    let out = process::output_of(path, &["--version"]).await?;
    out.lines()
        .next()?
        .strip_prefix("aria2 version ")
        .map(|v| v.trim().to_string())
}

pub async fn ytdlp_version(path: &Path) -> Option<String> {
    process::output_of(path, &["--version"])
        .await
        .filter(|v| !v.is_empty())
}

pub async fn ffmpeg_version(path: &Path) -> Option<String> {
    let out = process::output_of(path, &["-version"]).await?;
    parse_ffmpeg_version(&out)
}

/// `ffmpeg version 7.1-static Copyright...` → `7.1-static`;
/// long git snapshot names (`N-118000-g1234abcd-20250101`) are shortened.
pub fn parse_ffmpeg_version(out: &str) -> Option<String> {
    let first = out.lines().next()?;
    let v = first
        .strip_prefix("ffmpeg version ")?
        .split_whitespace()
        .next()?;
    if v.starts_with("N-") {
        let parts: Vec<&str> = v.split('-').collect();
        return Some(match parts.last() {
            Some(date) if date.len() == 8 && date.chars().all(|c| c.is_ascii_digit()) => {
                format!("nightly {}-{}-{}", &date[..4], &date[4..6], &date[6..])
            }
            _ => "nightly".into(),
        });
    }
    Some(v.to_string())
}

fn info(found: Option<(PathBuf, Source)>, version: Option<String>) -> ToolInfo {
    match found {
        Some((p, source)) => ToolInfo {
            found: true,
            version,
            path: Some(p.to_string_lossy().into_owned()),
            source,
        },
        None => ToolInfo::missing(),
    }
}

pub async fn status(custom_ytdlp: Option<&str>, dirs: &ToolDirs) -> ToolsStatus {
    let yt = resolve_ytdlp(custom_ytdlp, dirs).await;
    let ff = locate_ffmpeg(dirs);
    let a2 = locate_aria2(dirs);
    let (ytv, ffv, a2v) = tokio::join!(
        async {
            match &yt {
                Some((p, _)) => ytdlp_version(p).await,
                None => None,
            }
        },
        async {
            match &ff {
                Some((p, _)) => ffmpeg_version(p).await,
                None => None,
            }
        },
        async {
            match &a2 {
                Some((p, _)) => aria2_version(p).await,
                None => None,
            }
        },
    );
    ToolsStatus {
        ytdlp: info(yt, ytv),
        ffmpeg: info(ff, ffv),
        aria2: info(a2, a2v),
        phantomjs: match crate::phantomjs::version(dirs).await {
            Some(v) => ToolInfo {
                found: true,
                path: Some(crate::phantomjs::path(dirs).to_string_lossy().into_owned()),
                version: Some(v),
                source: Source::Managed,
            },
            None => ToolInfo::missing(),
        },
        ffmpeg_installable: ffmpeg_asset().is_some(),
        brew_available: cfg!(target_os = "macos") && brew_path().is_some(),
    }
}

/// Name of the official standalone yt-dlp build for this OS/architecture.
pub fn ytdlp_asset() -> Option<&'static str> {
    use std::env::consts::{ARCH, OS};
    match (OS, ARCH) {
        ("windows", "x86_64") => Some("yt-dlp.exe"),
        ("windows", "x86") => Some("yt-dlp_x86.exe"),
        ("windows", "aarch64") => Some("yt-dlp_arm64.exe"),
        ("macos", _) => Some("yt-dlp_macos"),
        ("linux", "x86_64") => Some("yt-dlp_linux"),
        ("linux", "aarch64") => Some("yt-dlp_linux_aarch64"),
        // Other platforms: the zipapp needs a system Python 3.
        _ => Some("yt-dlp"),
    }
}

/// Static ffmpeg build from yt-dlp/FFmpeg-Builds for this OS/architecture.
pub fn ffmpeg_asset() -> Option<&'static str> {
    use std::env::consts::{ARCH, OS};
    match (OS, ARCH) {
        ("windows", "x86_64") => Some("ffmpeg-master-latest-win64-gpl.zip"),
        ("windows", "aarch64") => Some("ffmpeg-master-latest-winarm64-gpl.zip"),
        ("linux", "x86_64") => Some("ffmpeg-master-latest-linux64-gpl.tar.xz"),
        ("linux", "aarch64") => Some("ffmpeg-master-latest-linuxarm64-gpl.tar.xz"),
        _ => None,
    }
}

pub fn brew_path() -> Option<PathBuf> {
    ["/opt/homebrew/bin/brew", "/usr/local/bin/brew"]
        .iter()
        .map(PathBuf::from)
        .find(|p| is_executable(p))
}

fn client() -> AppResult<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .build()?)
}

/// Latest yt-dlp release tag, e.g. `2025.06.30`. Uses the GitHub API and falls back to
/// the `/releases/latest` redirect when the API is rate limited.
pub async fn latest_ytdlp_tag() -> AppResult<String> {
    let c = client()?;
    let api = format!("https://api.github.com/repos/{YTDLP_REPO}/releases/latest");
    if let Ok(resp) = c
        .get(&api)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(v) = resp.json::<serde_json::Value>().await {
                if let Some(tag) = v.get("tag_name").and_then(|t| t.as_str()) {
                    return Ok(tag.to_string());
                }
            }
        }
    }
    let no_redirect = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let resp = no_redirect
        .get(format!("https://github.com/{YTDLP_REPO}/releases/latest"))
        .send()
        .await?;
    resp.headers()
        .get(reqwest::header::LOCATION)
        .and_then(|l| l.to_str().ok())
        .and_then(|l| l.rsplit('/').next())
        .filter(|t| !t.is_empty())
        .map(String::from)
        .ok_or_else(|| {
            ErrorInfo::new("Couldn't find the latest yt-dlp release.").with_hint(Hint::Retry)
        })
}

/// Finds the checksum for `name` in a `sha256sum`-style listing.
pub fn parse_sums(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

/// Compares yt-dlp style versions (`2025.06.30`, `2025.06.30.123456`) numerically.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        v.trim()
            .trim_start_matches('v')
            .split(['.', '-'])
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let (a, b) = (parse(latest), parse(current));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
        if x != y {
            return x > y;
        }
    }
    false
}

/// Streams `url` into `dest`, returning the SHA-256 of the content.
async fn download_to(
    url: &str,
    dest: &Path,
    tool: ToolKind,
    emit: &(dyn Fn(ToolProgress) + Send + Sync),
) -> AppResult<String> {
    let resp = client()?.get(url).send().await?;
    if !resp.status().is_success() {
        return Err(
            ErrorInfo::new(format!("Download failed ({}).", resp.status())).with_hint(Hint::Retry),
        );
    }
    let total = resp.content_length();
    let mut file = tokio::fs::File::create(dest).await?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut last = Instant::now() - Duration::from_secs(1);
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
        downloaded += chunk.len() as u64;
        if last.elapsed() > Duration::from_millis(120) {
            last = Instant::now();
            emit(ToolProgress {
                tool,
                stage: Stage::Downloading,
                downloaded,
                total,
            });
        }
    }
    file.flush().await?;
    drop(file);
    emit(ToolProgress {
        tool,
        stage: Stage::Verifying,
        downloaded,
        total,
    });
    Ok(hex::encode(hasher.finalize()))
}

async fn fetch_text(url: &str) -> AppResult<String> {
    let resp = client()?.get(url).send().await?;
    if !resp.status().is_success() {
        return Err(
            ErrorInfo::new(format!("Couldn't download checksums ({}).", resp.status()))
                .with_hint(Hint::Retry),
        );
    }
    Ok(resp.text().await?)
}

/// Downloads `url` to `dest` and checks its SHA-256; the file is removed on mismatch.
pub async fn download_verified(
    url: &str,
    dest: &Path,
    sha256: &str,
    tool: ToolKind,
    emit: &(dyn Fn(ToolProgress) + Send + Sync),
) -> AppResult<()> {
    let result = download_to(url, dest, tool, emit).await;
    match result {
        Ok(actual) if verify_checksum(&actual, sha256) => Ok(()),
        Ok(_) => {
            let _ = std::fs::remove_file(dest);
            Err(checksum_mismatch())
        }
        Err(e) => {
            let _ = std::fs::remove_file(dest);
            Err(e)
        }
    }
}

/// Compares hex digests case-insensitively.
pub fn verify_checksum(actual: &str, expected: &str) -> bool {
    !expected.is_empty() && actual.eq_ignore_ascii_case(expected.trim())
}

fn checksum_mismatch() -> ErrorInfo {
    ErrorInfo::new(
        "The download didn't match its published checksum, so it was discarded. Try again.",
    )
    .with_hint(Hint::Retry)
}

#[cfg(unix)]
fn make_executable(p: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_p: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Downloads the official yt-dlp binary for `tag` (or the latest release) into `bin_dir`.
pub async fn install_ytdlp(
    bin_dir: &Path,
    tag: Option<String>,
    emit: &(dyn Fn(ToolProgress) + Send + Sync),
) -> AppResult<PathBuf> {
    let asset = ytdlp_asset()
        .ok_or_else(|| ErrorInfo::new("No yt-dlp build is published for this platform."))?;
    emit(ToolProgress {
        tool: ToolKind::Ytdlp,
        stage: Stage::Checking,
        downloaded: 0,
        total: None,
    });
    // Pin the exact release when we know it; otherwise GitHub's "latest" alias serves the
    // same release for both the checksums and the binary.
    let tag = match tag {
        Some(t) => Some(t),
        None => latest_ytdlp_tag().await.ok(),
    };
    let base = match &tag {
        Some(t) => format!("https://github.com/{YTDLP_REPO}/releases/download/{t}"),
        None => format!("https://github.com/{YTDLP_REPO}/releases/latest/download"),
    };
    let sums = fetch_text(&format!("{base}/SHA2-256SUMS")).await?;
    let expected = parse_sums(&sums, asset)
        .ok_or_else(|| ErrorInfo::new("The yt-dlp release has no checksum for this platform."))?;

    std::fs::create_dir_all(bin_dir)?;
    let dest = managed_ytdlp(bin_dir);
    let tmp = dest.with_extension("download");
    let actual = download_to(&format!("{base}/{asset}"), &tmp, ToolKind::Ytdlp, emit).await;
    let actual = match actual {
        Ok(a) => a,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    };
    if actual != expected {
        let _ = std::fs::remove_file(&tmp);
        return Err(checksum_mismatch());
    }
    make_executable(&tmp)?;
    std::fs::rename(&tmp, &dest)?;
    emit(ToolProgress {
        tool: ToolKind::Ytdlp,
        stage: Stage::Done,
        downloaded: 0,
        total: None,
    });
    Ok(dest)
}

/// Installs ffmpeg + ffprobe. Windows/Linux: static build from yt-dlp/FFmpeg-Builds.
/// macOS: `brew install ffmpeg` when Homebrew is available.
pub async fn install_ffmpeg(
    bin_dir: &Path,
    emit: &(dyn Fn(ToolProgress) + Send + Sync),
) -> AppResult<PathBuf> {
    let Some(asset) = ffmpeg_asset() else {
        return install_ffmpeg_brew(emit).await;
    };
    emit(ToolProgress {
        tool: ToolKind::Ffmpeg,
        stage: Stage::Checking,
        downloaded: 0,
        total: None,
    });
    let sums = fetch_text(&format!("{FFMPEG_BUILDS}/checksums.sha256")).await?;
    let expected = parse_sums(&sums, asset).ok_or_else(|| {
        ErrorInfo::new("The ffmpeg release has no checksum for this platform.")
            .with_hint(Hint::Retry)
    })?;

    std::fs::create_dir_all(bin_dir)?;
    let archive = bin_dir.join(asset);
    let actual = match download_to(
        &format!("{FFMPEG_BUILDS}/{asset}"),
        &archive,
        ToolKind::Ffmpeg,
        emit,
    )
    .await
    {
        Ok(a) => a,
        Err(e) => {
            let _ = std::fs::remove_file(&archive);
            return Err(e);
        }
    };
    if actual != expected {
        let _ = std::fs::remove_file(&archive);
        // The "latest" release is rebuilt daily; a mismatch can mean a rebuild is in progress.
        return Err(checksum_mismatch());
    }
    emit(ToolProgress {
        tool: ToolKind::Ffmpeg,
        stage: Stage::Extracting,
        downloaded: 0,
        total: None,
    });
    let dir = bin_dir.to_path_buf();
    let arc = archive.clone();
    let result = tokio::task::spawn_blocking(move || extract_ffmpeg(&arc, &dir))
        .await
        .map_err(|e| ErrorInfo::new(format!("Extraction failed: {e}")))?;
    let _ = std::fs::remove_file(&archive);
    result?;
    emit(ToolProgress {
        tool: ToolKind::Ffmpeg,
        stage: Stage::Done,
        downloaded: 0,
        total: None,
    });
    Ok(managed_ffmpeg(bin_dir))
}

async fn install_ffmpeg_brew(emit: &(dyn Fn(ToolProgress) + Send + Sync)) -> AppResult<PathBuf> {
    let brew = brew_path().ok_or_else(|| {
        ErrorInfo::new("Install ffmpeg with Homebrew (brew install ffmpeg) or download it from ffmpeg.org, then restart Grab.")
    })?;
    emit(ToolProgress {
        tool: ToolKind::Ffmpeg,
        stage: Stage::Installing,
        downloaded: 0,
        total: None,
    });
    let mut cmd = process::command(&brew);
    cmd.args(["install", "ffmpeg"])
        .env("HOMEBREW_NO_AUTO_UPDATE", "1");
    let out = cmd.output().await?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(
            ErrorInfo::new("Homebrew couldn't install ffmpeg.").with_detail(err.trim().to_string())
        );
    }
    emit(ToolProgress {
        tool: ToolKind::Ffmpeg,
        stage: Stage::Done,
        downloaded: 0,
        total: None,
    });
    search_path("ffmpeg")
        .ok_or_else(|| ErrorInfo::new("ffmpeg was installed but couldn't be found."))
}

fn wanted(name: &str) -> bool {
    matches!(name, "ffmpeg" | "ffprobe" | "ffmpeg.exe" | "ffprobe.exe")
}

/// Pulls `bin/ffmpeg` and `bin/ffprobe` out of a FFmpeg-Builds archive.
pub fn extract_ffmpeg(archive: &Path, bin_dir: &Path) -> AppResult<()> {
    let name = archive.to_string_lossy();
    let mut found = 0;
    if name.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(std::fs::File::open(archive)?)
            .map_err(|e| ErrorInfo::new(format!("Corrupt archive: {e}")))?;
        for i in 0..zip.len() {
            let mut entry = zip
                .by_index(i)
                .map_err(|e| ErrorInfo::new(format!("Corrupt archive: {e}")))?;
            let Some(path) = entry.enclosed_name() else {
                continue;
            };
            let Some(file) = path.file_name().and_then(|f| f.to_str()).map(String::from) else {
                continue;
            };
            if entry.is_file() && wanted(&file) && path.parent().is_some_and(|p| p.ends_with("bin"))
            {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf)?;
                write_binary(&bin_dir.join(&file), &buf)?;
                found += 1;
            }
        }
    } else {
        let xz = xz2::read::XzDecoder::new(std::fs::File::open(archive)?);
        let mut tar = tar::Archive::new(xz);
        for entry in tar.entries()? {
            let mut entry = entry?;
            let path = entry.path()?.into_owned();
            let Some(file) = path.file_name().and_then(|f| f.to_str()).map(String::from) else {
                continue;
            };
            if entry.header().entry_type().is_file()
                && wanted(&file)
                && path.parent().is_some_and(|p| p.ends_with("bin"))
            {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf)?;
                write_binary(&bin_dir.join(&file), &buf)?;
                found += 1;
            }
        }
    }
    if found == 0 {
        return Err(ErrorInfo::new(
            "ffmpeg wasn't found inside the downloaded archive.",
        ));
    }
    Ok(())
}

pub fn write_executable(dest: &Path, data: &[u8]) -> std::io::Result<()> {
    write_binary(dest, data)
}

fn write_binary(dest: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = dest.with_extension("tmp");
    std::fs::write(&tmp, data)?;
    make_executable(&tmp)?;
    std::fs::rename(&tmp, dest)
}

/// Updates yt-dlp. The bundled copy can't be modified, so a newer release is downloaded
/// next to it (checksum verified) and preferred from then on. Custom and system installs
/// use yt-dlp's own `-U`, which works for the standalone release binaries.
pub async fn update_ytdlp(
    custom: Option<&str>,
    dirs: &ToolDirs,
    emit: &(dyn Fn(ToolProgress) + Send + Sync),
) -> AppResult<UpdateResult> {
    let bin_dir = dirs.bin.as_path();
    match resolve_ytdlp(custom, dirs).await {
        None => {
            let p = install_ytdlp(bin_dir, None, emit).await?;
            Ok(UpdateResult {
                updated: true,
                version: ytdlp_version(&p).await,
                message: "yt-dlp installed.".into(),
            })
        }
        Some((path, Source::Managed | Source::Bundled)) => {
            let current = ytdlp_version(&path).await;
            let latest = latest_ytdlp_tag().await?;
            if current.as_deref().is_some_and(|c| !is_newer(&latest, c)) {
                return Ok(UpdateResult {
                    updated: false,
                    version: current,
                    message: "yt-dlp is up to date.".into(),
                });
            }
            let p = install_ytdlp(bin_dir, Some(latest), emit).await?;
            Ok(UpdateResult {
                updated: true,
                version: ytdlp_version(&p).await,
                message: "yt-dlp updated.".into(),
            })
        }
        Some((path, _)) => {
            emit(ToolProgress {
                tool: ToolKind::Ytdlp,
                stage: Stage::Installing,
                downloaded: 0,
                total: None,
            });
            let mut cmd = process::command(&path);
            cmd.arg("-U");
            let out = cmd.output().await?;
            let text = format!(
                "{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            emit(ToolProgress {
                tool: ToolKind::Ytdlp,
                stage: Stage::Done,
                downloaded: 0,
                total: None,
            });
            let version = ytdlp_version(&path).await;
            if out.status.success() {
                let updated = text.contains("Updated yt-dlp");
                Ok(UpdateResult {
                    updated,
                    version,
                    message: if updated {
                        "yt-dlp updated.".into()
                    } else {
                        "yt-dlp is up to date.".into()
                    },
                })
            } else {
                Err(ErrorInfo::new(
                    "This copy of yt-dlp can't update itself (it was probably installed with a package manager). Update it there, or switch to Grab's built-in copy.",
                )
                .with_detail(text.trim().to_string()))
            }
        }
    }
}

pub async fn check_ytdlp_update(custom: Option<&str>, dirs: &ToolDirs) -> AppResult<UpdateCheck> {
    let located = resolve_ytdlp(custom, dirs).await;
    let current = match &located {
        Some((p, _)) => ytdlp_version(p).await,
        None => None,
    };
    let latest = latest_ytdlp_tag().await?;
    let update_available = current.as_deref().is_none_or(|c| is_newer(&latest, c));
    Ok(UpdateCheck {
        current,
        latest,
        update_available,
        source: located.map(|(_, s)| s).unwrap_or(Source::Missing),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_checksum_listing() {
        let text = "\
e8665ed64d6b9172773e812f891fb707a0cb1ee8d9ef4fc1acb00cabee4c5256  yt-dlp
622ED48023CAC1DAA52A3BF3A6AC38F03514DE214B5F0FA069389FD0F6D17E5C *yt-dlp.exe
249ddb  yt-dlp_linux
";
        assert_eq!(
            parse_sums(text, "yt-dlp.exe").as_deref(),
            Some("622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c")
        );
        assert!(parse_sums(text, "yt-dlp").is_some());
        // Malformed hash and unknown names are rejected.
        assert_eq!(parse_sums(text, "yt-dlp_linux"), None);
        assert_eq!(parse_sums(text, "yt-dlp_macos"), None);
    }

    #[cfg(unix)]
    #[test]
    fn links_give_tools_their_expected_names() {
        let dir = std::env::temp_dir().join(format!("grab-links-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("grab-ffmpeg");
        std::fs::write(&target, b"#!/bin/sh\n").unwrap();
        make_executable(&target).unwrap();
        let links = dir.join("links");
        let named = with_exact_name(&target, "ffmpeg", &links);
        assert_eq!(named, links.join("ffmpeg"));
        assert_eq!(std::fs::read_link(&named).unwrap(), target);
        // Idempotent, and a correctly named file is used as is.
        assert_eq!(with_exact_name(&target, "ffmpeg", &links), named);
        assert_eq!(with_exact_name(&named, "ffmpeg", &links), named);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn checksum_verification() {
        let h = "86dd9a4bf4aee45f1a84c9f61cf1947c1d6dce9b9e8d2a907105da7852460d2f";
        assert!(verify_checksum(h, h));
        assert!(verify_checksum(&h.to_uppercase(), h));
        assert!(!verify_checksum(h, "00"));
        assert!(!verify_checksum(h, ""));
    }

    #[test]
    fn version_comparison() {
        assert!(is_newer("2025.06.30", "2025.06.09"));
        assert!(is_newer("2025.10.01", "2025.9.30"));
        assert!(is_newer("2025.06.30.123", "2025.06.30"));
        assert!(!is_newer("2025.06.30", "2025.06.30"));
        assert!(!is_newer("2024.12.31", "2025.01.01"));
    }

    #[test]
    fn ffmpeg_version_strings() {
        assert_eq!(
            parse_ffmpeg_version(
                "ffmpeg version 7.1-static https://johnvansickle.com Copyright (c)"
            )
            .as_deref(),
            Some("7.1-static")
        );
        assert_eq!(
            parse_ffmpeg_version("ffmpeg version N-118447-g1a2b3c4d5e-20250210 Copyright")
                .as_deref(),
            Some("nightly 2025-02-10")
        );
        assert_eq!(parse_ffmpeg_version("garbage"), None);
    }

    #[test]
    fn assets_exist_for_this_platform() {
        assert!(ytdlp_asset().is_some());
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            assert_eq!(
                ffmpeg_asset(),
                Some("ffmpeg-master-latest-linux64-gpl.tar.xz")
            );
        }
    }

    /// Downloads the real yt-dlp release (network). Run with `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn network_install_ytdlp() {
        let dir = std::env::temp_dir().join(format!("grab-net-{}", std::process::id()));
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let path = rt
            .block_on(install_ytdlp(&dir, None, &|p| eprintln!("{p:?}")))
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert!(is_executable(&path));
        let version = rt.block_on(ytdlp_version(&path));
        eprintln!("installed yt-dlp {version:?}");
        assert!(version.is_some());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn extracts_ffmpeg_from_tar_xz() {
        let dir = std::env::temp_dir().join(format!("grab-ff-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("ff.tar.xz");
        {
            let f = std::fs::File::create(&archive).unwrap();
            let xz = xz2::write::XzEncoder::new(f, 1);
            let mut b = tar::Builder::new(xz);
            for (name, body) in [
                ("ff/bin/ffmpeg", b"ff" as &[u8]),
                ("ff/bin/ffprobe", b"fp"),
                ("ff/doc/ffmpeg", b"no"),
            ] {
                let mut h = tar::Header::new_gnu();
                h.set_size(body.len() as u64);
                h.set_mode(0o644);
                h.set_cksum();
                b.append_data(&mut h, name, body).unwrap();
            }
            b.into_inner().unwrap().finish().unwrap();
        }
        let out = dir.join("bin");
        std::fs::create_dir_all(&out).unwrap();
        extract_ffmpeg(&archive, &out).unwrap();
        assert_eq!(std::fs::read(out.join("ffmpeg")).unwrap(), b"ff");
        assert_eq!(std::fs::read(out.join("ffprobe")).unwrap(), b"fp");
        #[cfg(unix)]
        assert!(is_executable(&out.join("ffmpeg")));
        let _ = std::fs::remove_dir_all(dir);
    }
}
