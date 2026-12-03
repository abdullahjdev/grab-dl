//! Tauri commands invoked by the frontend.

use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;

use crate::error::{classify, AppResult, ErrorInfo, Hint};
use crate::info::{parse_media, MediaInfo};
use crate::process;
use crate::queue::{DownloadRequest, QueueItem, Status};
use crate::settings::{save_json, Settings};
use crate::state::AppState;
use crate::tools::{self, ToolProgress, ToolsStatus, UpdateCheck, UpdateResult};

const EVENT_TOOLS: &str = "tools://progress";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub platform: &'static str,
    pub arch: &'static str,
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        platform: match std::env::consts::OS {
            "macos" => "macos",
            "windows" => "windows",
            _ => "linux",
        },
        arch: std::env::consts::ARCH,
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> AppResult<Settings> {
    let s = settings.sanitized(&state.paths.default_download_dir);
    save_json(&state.paths.settings_file, &s)?;
    state.set_settings(s.clone());
    // A higher concurrency limit may allow more downloads to start right away.
    state.queue.pump(&app);
    Ok(s)
}

#[tauri::command]
pub async fn tools_status(state: State<'_, AppState>) -> AppResult<ToolsStatus> {
    let custom = state.settings().ytdlp_path;
    Ok(tools::status(custom.as_deref(), &state.paths.tools).await)
}

fn emitter(app: &AppHandle) -> impl Fn(ToolProgress) + Send + Sync {
    let app = app.clone();
    move |p| {
        let _ = app.emit(EVENT_TOOLS, p);
    }
}

#[tauri::command]
pub async fn install_ytdlp(app: AppHandle, state: State<'_, AppState>) -> AppResult<ToolsStatus> {
    let _guard = state.install_lock.lock().await;
    tools::install_ytdlp(&state.paths.tools.bin, None, &emitter(&app)).await?;
    let custom = state.settings().ytdlp_path;
    Ok(tools::status(custom.as_deref(), &state.paths.tools).await)
}

#[tauri::command]
pub async fn check_ytdlp_update(state: State<'_, AppState>) -> AppResult<UpdateCheck> {
    let custom = state.settings().ytdlp_path;
    tools::check_ytdlp_update(custom.as_deref(), &state.paths.tools).await
}

#[tauri::command]
pub async fn update_ytdlp(app: AppHandle, state: State<'_, AppState>) -> AppResult<UpdateResult> {
    let _guard = state.install_lock.lock().await;
    let custom = state.settings().ytdlp_path;
    tools::update_ytdlp(custom.as_deref(), &state.paths.tools, &emitter(&app)).await
}

#[tauri::command]
pub async fn install_ffmpeg(app: AppHandle, state: State<'_, AppState>) -> AppResult<ToolsStatus> {
    let _guard = state.install_lock.lock().await;
    tools::install_ffmpeg(&state.paths.tools.bin, &emitter(&app)).await?;
    let custom = state.settings().ytdlp_path;
    Ok(tools::status(custom.as_deref(), &state.paths.tools).await)
}

/// Fetches metadata. Playlists come back flat (fast); single videos include formats.
/// `playlist`: when a link points at both a video and a playlist, return the playlist.
#[tauri::command]
pub async fn fetch_info(
    state: State<'_, AppState>,
    url: String,
    playlist: Option<bool>,
) -> AppResult<MediaInfo> {
    let url = url.trim().to_string();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(ErrorInfo::new(
            "That doesn't look like a link. Paste a full URL starting with https://",
        ));
    }
    let settings = state.settings();
    let Some((ytdlp, _)) =
        tools::resolve_ytdlp(settings.ytdlp_path.as_deref(), &state.paths.tools).await
    else {
        return Err(ErrorInfo::new("yt-dlp isn't installed yet.").with_hint(Hint::InstallYtdlp));
    };
    let mut cmd = process::command(&ytdlp);
    crate::phantomjs::apply_path(&mut cmd, &state.paths.tools);
    cmd.args(["-J", "--flat-playlist", "--no-warnings"]);
    if !playlist.unwrap_or(false) {
        cmd.arg("--no-playlist");
    }
    cmd.args(["--", &url]).kill_on_drop(true);
    let out = tokio::time::timeout(Duration::from_secs(120), cmd.output())
        .await
        .map_err(|_| ErrorInfo::new("The site took too long to respond.").with_hint(Hint::Retry))?
        .map_err(|e| {
            ErrorInfo::new("Couldn't start yt-dlp.")
                .with_hint(Hint::InstallYtdlp)
                .with_detail(e.to_string())
        })?;
    if !out.status.success() {
        return Err(classify(&String::from_utf8_lossy(&out.stderr)));
    }
    let value: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    Ok(parse_media(&value))
}

#[tauri::command]
pub fn get_queue(state: State<'_, AppState>) -> Vec<QueueItem> {
    state.queue.items()
}

#[tauri::command]
pub fn start_download(
    app: AppHandle,
    state: State<'_, AppState>,
    request: DownloadRequest,
) -> QueueItem {
    state.queue.enqueue(&app, request)
}

#[tauri::command]
pub fn cancel_download(app: AppHandle, state: State<'_, AppState>, id: String) {
    state.queue.cancel(&app, &id);
}

#[tauri::command]
pub fn retry_download(app: AppHandle, state: State<'_, AppState>, id: String) {
    state.queue.retry(&app, &id);
}

#[tauri::command]
pub fn remove_download(app: AppHandle, state: State<'_, AppState>, id: String) {
    state.queue.remove(&app, &id);
}

#[tauri::command]
pub fn clear_downloads(app: AppHandle, state: State<'_, AppState>, statuses: Vec<Status>) {
    state.queue.clear(&app, &statuses);
}

fn existing_file(state: &AppState, id: &str) -> AppResult<PathBuf> {
    let item = state
        .queue
        .get(id)
        .ok_or_else(|| ErrorInfo::new("Download not found."))?;
    let path = item
        .file_path
        .map(PathBuf::from)
        .ok_or_else(|| ErrorInfo::new("This download has no file yet."))?;
    if !path.exists() {
        return Err(ErrorInfo::new("The file was moved or deleted."));
    }
    Ok(path)
}

#[tauri::command]
pub fn reveal_download(app: AppHandle, state: State<'_, AppState>, id: String) -> AppResult<()> {
    let path = existing_file(&state, &id)?;
    app.opener()
        .reveal_item_in_dir(&path)
        .map_err(|e| ErrorInfo::new("Couldn't open the folder.").with_detail(e.to_string()))
}

#[tauri::command]
pub fn open_download(app: AppHandle, state: State<'_, AppState>, id: String) -> AppResult<()> {
    let path = existing_file(&state, &id)?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|e| ErrorInfo::new("Couldn't open the file.").with_detail(e.to_string()))
}

#[tauri::command]
pub fn open_download_dir(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    let dir = state.settings().download_dir;
    std::fs::create_dir_all(&dir)?;
    app.opener()
        .open_path(dir, None::<&str>)
        .map_err(|e| ErrorInfo::new("Couldn't open the folder.").with_detail(e.to_string()))
}

/// Opens the folder with the license texts of bundled third-party tools.
#[tauri::command]
pub fn open_licenses(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    let dir = state
        .paths
        .licenses_dir
        .clone()
        .filter(|d| d.exists())
        .ok_or_else(|| ErrorInfo::new("License files aren't included in this build."))?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| ErrorInfo::new("Couldn't open the folder.").with_detail(e.to_string()))
}

/// One-click install of PhantomJS for the few sites that need it.
#[tauri::command]
pub async fn install_phantomjs(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<ToolsStatus> {
    let _guard = state.install_lock.lock().await;
    crate::phantomjs::install(&state.paths.tools, &emitter(&app)).await?;
    let custom = state.settings().ytdlp_path;
    Ok(tools::status(custom.as_deref(), &state.paths.tools).await)
}

#[tauri::command]
pub async fn remove_phantomjs(state: State<'_, AppState>) -> AppResult<ToolsStatus> {
    crate::phantomjs::remove(&state.paths.tools)?;
    let custom = state.settings().ytdlp_path;
    Ok(tools::status(custom.as_deref(), &state.paths.tools).await)
}
