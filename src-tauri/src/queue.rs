//! The download queue: runs yt-dlp processes with a concurrency limit, turns their
//! output into progress events and keeps a persistent history.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::oneshot;

use crate::aria2;
use crate::error::{classify, is_content_error, ErrorInfo, Hint};
use crate::options::{build_args, expected_streams, ArgContext, DownloadOptions, Downloader, Mode};
use crate::progress::{parse_line, postprocessor_label, Line, Tracker};
use crate::settings::save_json;
use crate::state::AppState;
use crate::{process, tools};

pub const EVENT_ITEM: &str = "queue://item";
pub const EVENT_REMOVED: &str = "queue://removed";
const HISTORY_LIMIT: usize = 500;
const EMIT_INTERVAL: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Queued,
    Downloading,
    Processing,
    Done,
    Error,
    Canceled,
}

impl Status {
    pub fn is_active(self) -> bool {
        matches!(
            self,
            Status::Queued | Status::Downloading | Status::Processing
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    pub id: String,
    pub url: String,
    pub title: String,
    pub channel: Option<String>,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
    pub options: DownloadOptions,
    pub status: Status,
    pub progress: f64,
    pub downloaded: Option<u64>,
    pub total: Option<u64>,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
    pub stage: Option<String>,
    pub file_path: Option<String>,
    pub error: Option<ErrorInfo>,
    pub created_at: u64,
    pub finished_at: Option<u64>,
    /// The current attempt runs through aria2c ("Turbo mode").
    #[serde(default)]
    pub turbo: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRequest {
    pub id: String,
    pub url: String,
    pub title: String,
    pub channel: Option<String>,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
    pub options: DownloadOptions,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl QueueItem {
    fn from_request(r: DownloadRequest) -> Self {
        Self {
            id: r.id,
            url: r.url,
            title: r.title,
            channel: r.channel,
            thumbnail: r.thumbnail,
            duration: r.duration,
            options: r.options,
            status: Status::Queued,
            progress: 0.0,
            downloaded: None,
            total: None,
            speed: None,
            eta: None,
            stage: None,
            file_path: None,
            error: None,
            created_at: now_ms(),
            finished_at: None,
            turbo: false,
        }
    }

    fn reset(&mut self) {
        self.status = Status::Queued;
        self.progress = 0.0;
        self.downloaded = None;
        self.total = None;
        self.speed = None;
        self.eta = None;
        self.stage = None;
        self.error = None;
        self.finished_at = None;
        self.turbo = false;
    }
}

#[derive(Default)]
struct Inner {
    items: Vec<QueueItem>,
    running: HashMap<String, Option<oneshot::Sender<()>>>,
}

pub struct Queue {
    inner: Mutex<Inner>,
    history_path: PathBuf,
}

impl Queue {
    /// Loads the history. Downloads that were still running when the app quit are marked
    /// as interrupted so they can be retried (yt-dlp resumes partial files).
    pub fn load(history_path: PathBuf) -> Self {
        let mut items: Vec<QueueItem> = crate::settings::load_json(&history_path);
        for it in items.iter_mut().filter(|i| i.status.is_active()) {
            it.status = Status::Error;
            it.speed = None;
            it.eta = None;
            it.stage = None;
            it.error =
                Some(ErrorInfo::new("Interrupted when Grab was closed.").with_hint(Hint::Retry));
        }
        Self {
            inner: Mutex::new(Inner {
                items,
                running: HashMap::new(),
            }),
            history_path,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn items(&self) -> Vec<QueueItem> {
        self.lock().items.clone()
    }

    pub fn get(&self, id: &str) -> Option<QueueItem> {
        self.lock().items.iter().find(|i| i.id == id).cloned()
    }

    fn persist(&self) {
        let items = {
            let inner = self.lock();
            let mut items = inner.items.clone();
            if items.len() > HISTORY_LIMIT {
                items.drain(..items.len() - HISTORY_LIMIT);
            }
            items
        };
        if let Err(e) = save_json(&self.history_path, &items) {
            log::warn!("couldn't save history: {e}");
        }
    }

    /// Mutates one item and returns a copy of it.
    fn update<F: FnOnce(&mut QueueItem)>(&self, id: &str, f: F) -> Option<QueueItem> {
        let mut inner = self.lock();
        let item = inner.items.iter_mut().find(|i| i.id == id)?;
        f(item);
        Some(item.clone())
    }

    pub fn enqueue(&self, app: &AppHandle, req: DownloadRequest) -> QueueItem {
        let item = {
            let mut inner = self.lock();
            if let Some(existing) = inner.items.iter_mut().find(|i| i.id == req.id) {
                // Same id again: treat as a retry with (possibly) new options.
                existing.options = req.options;
                existing.reset();
                existing.clone()
            } else {
                let item = QueueItem::from_request(req);
                inner.items.push(item.clone());
                item
            }
        };
        emit_item(app, &item);
        self.persist();
        self.pump(app);
        item
    }

    pub fn cancel(&self, app: &AppHandle, id: &str) {
        let (item, sender) = {
            let mut inner = self.lock();
            let sender = inner.running.get_mut(id).and_then(Option::take);
            let running = inner.running.contains_key(id);
            let Some(item) = inner.items.iter_mut().find(|i| i.id == id) else {
                return;
            };
            if running {
                item.stage = Some("Canceling".into());
            } else if item.status == Status::Queued {
                item.status = Status::Canceled;
                item.finished_at = Some(now_ms());
            }
            (item.clone(), sender)
        };
        if let Some(tx) = sender {
            let _ = tx.send(());
        }
        emit_item(app, &item);
        self.persist();
    }

    pub fn retry(&self, app: &AppHandle, id: &str) {
        let item = self.update(id, |it| {
            if !it.status.is_active() {
                it.reset();
            }
        });
        if let Some(item) = item {
            emit_item(app, &item);
            self.persist();
            self.pump(app);
        }
    }

    pub fn remove(&self, app: &AppHandle, id: &str) {
        self.cancel(app, id);
        self.lock().items.retain(|i| i.id != id);
        let _ = app.emit(EVENT_REMOVED, id);
        self.persist();
    }

    pub fn clear(&self, app: &AppHandle, statuses: &[Status]) {
        let removed: Vec<String> = {
            let mut inner = self.lock();
            let removed = inner
                .items
                .iter()
                .filter(|i| statuses.contains(&i.status) && !i.status.is_active())
                .map(|i| i.id.clone())
                .collect();
            inner
                .items
                .retain(|i| !(statuses.contains(&i.status) && !i.status.is_active()));
            removed
        };
        for id in removed {
            let _ = app.emit(EVENT_REMOVED, id);
        }
        self.persist();
    }

    /// Starts queued items until the concurrency limit is reached.
    pub fn pump(&self, app: &AppHandle) {
        let state = app.state::<AppState>();
        let limit = state.settings().concurrency.max(1) as usize;
        let mut to_start = Vec::new();
        {
            let mut inner = self.lock();
            let free = limit.saturating_sub(inner.running.len());
            let ids: Vec<String> = inner
                .items
                .iter()
                .filter(|i| i.status == Status::Queued && !inner.running.contains_key(&i.id))
                .map(|i| i.id.clone())
                .take(free)
                .collect();
            for id in ids {
                let (tx, rx) = oneshot::channel();
                inner.running.insert(id.clone(), Some(tx));
                if let Some(item) = inner.items.iter_mut().find(|i| i.id == id) {
                    item.status = Status::Downloading;
                    item.stage = Some("Starting".into());
                    to_start.push((item.clone(), rx));
                }
            }
        }
        for (item, rx) in to_start {
            emit_item(app, &item);
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let id = item.id.clone();
                let outcome = run_job(&app, item, rx).await;
                finish(&app, &id, outcome);
            });
        }
    }
}

fn emit_item(app: &AppHandle, item: &QueueItem) {
    let _ = app.emit(EVENT_ITEM, item);
}

enum Outcome {
    Done(Option<String>),
    Failed(ErrorInfo),
    Canceled,
}

fn finish(app: &AppHandle, id: &str, outcome: Outcome) {
    let state = app.state::<AppState>();
    let queue = &state.queue;
    queue.lock().running.remove(id);
    let item = queue.update(id, |it| {
        it.speed = None;
        it.eta = None;
        it.finished_at = Some(now_ms());
        match &outcome {
            Outcome::Done(path) => {
                it.status = Status::Done;
                it.progress = 1.0;
                it.stage = None;
                if path.is_some() {
                    it.file_path = path.clone();
                }
                if let (Some(d), None) = (it.downloaded, it.total) {
                    it.total = Some(d);
                }
                if let Some(size) = it
                    .file_path
                    .as_deref()
                    .and_then(|p| std::fs::metadata(p).ok())
                    .map(|m| m.len())
                {
                    it.total = Some(size);
                    it.downloaded = Some(size);
                }
            }
            Outcome::Failed(e) => {
                it.status = Status::Error;
                it.stage = None;
                it.error = Some(e.clone());
            }
            Outcome::Canceled => {
                it.status = Status::Canceled;
                it.stage = None;
            }
        }
    });
    if let Some(item) = &item {
        emit_item(app, item);
        if item.status == Status::Done && state.settings().notify {
            notify_done(app, item);
        }
    }
    queue.persist();
    queue.pump(app);
}

fn notify_done(app: &AppHandle, item: &QueueItem) {
    use tauri_plugin_notification::NotificationExt;
    // Only notify when the window isn't in front; otherwise the UI already shows it.
    let focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);
    if focused {
        return;
    }
    let _ = app
        .notification()
        .builder()
        .title("Download complete")
        .body(&item.title)
        .show();
}

fn stage_label(opts: &DownloadOptions, expected: u32, stream: u32) -> &'static str {
    match (opts.mode, expected, stream) {
        (Mode::Audio, _, _) => "Downloading audio",
        (Mode::Video, 2, 0) => "Downloading video",
        (Mode::Video, 2, _) => "Downloading audio",
        _ => "Downloading",
    }
}

fn remove_partials(files: &[String], output_dir: &Path) {
    for f in files {
        let p = PathBuf::from(f);
        let p = if p.is_absolute() {
            p
        } else {
            output_dir.join(p)
        };
        let base = p.display().to_string();
        let stripped = base.strip_suffix(".part").unwrap_or(&base).to_string();
        for candidate in [
            stripped.clone(),
            format!("{stripped}.part"),
            format!("{stripped}.ytdl"),
            format!("{stripped}.aria2"),
            format!("{stripped}.part.aria2"),
        ] {
            let _ = std::fs::remove_file(candidate);
        }
    }
}

/// Result of one yt-dlp run.
enum Attempt {
    Done(Option<String>),
    Failed { output: String, files: Vec<String> },
    Canceled,
}

async fn run_job(app: &AppHandle, item: QueueItem, mut cancel: oneshot::Receiver<()>) -> Outcome {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let dirs = state.paths.tools.clone();

    let Some((ytdlp, _)) = tools::resolve_ytdlp(settings.ytdlp_path.as_deref(), &dirs).await else {
        return Outcome::Failed(
            ErrorInfo::new(
                "yt-dlp is missing from this installation. Install it from Settings → Tools.",
            )
            .with_hint(Hint::InstallYtdlp),
        );
    };
    let ffmpeg_dir =
        tools::locate_ffmpeg(&dirs).and_then(|(p, _)| p.parent().map(Path::to_path_buf));
    let aria2 = if settings.turbo {
        tools::locate_aria2(&dirs).map(|(p, _)| p)
    } else {
        None
    };
    let output_dir = PathBuf::from(&settings.download_dir);
    if let Err(e) = std::fs::create_dir_all(&output_dir) {
        return Outcome::Failed(
            ErrorInfo::new(
                "Grab can't create the download folder. Choose another one in Settings.",
            )
            .with_detail(e.to_string()),
        );
    }

    let mut turbo = aria2.is_some();
    let mut retried = false;
    loop {
        let ctx = ArgContext {
            downloader: match (&aria2, turbo) {
                (Some(path), true) => Downloader::Aria2 { path: path.clone() },
                _ => Downloader::Native,
            },
            connections: settings.connections,
            rate_limit: settings.speed_limit,
            ffmpeg_dir: ffmpeg_dir.clone(),
            output_dir: output_dir.clone(),
            filename_template: settings.filename_template.clone(),
            subtitle_langs: settings.subtitle_langs.clone(),
        };
        if let Some(it) = state.queue.update(&item.id, |it| it.turbo = turbo) {
            emit_item(app, &it);
        }
        match run_attempt(app, &item, &ytdlp, &ctx, &mut cancel).await {
            Attempt::Done(path) => return Outcome::Done(path),
            Attempt::Canceled => return Outcome::Canceled,
            Attempt::Failed { output, files } => {
                if should_retry_native(turbo, retried, &output) {
                    // aria2c leaves sparse partial files that the native downloader can't resume.
                    remove_partials(&files, &output_dir);
                    turbo = false;
                    retried = true;
                    if let Some(it) = state.queue.update(&item.id, |it| {
                        it.turbo = false;
                        it.status = Status::Downloading;
                        it.stage = Some(RETRY_STAGE.into());
                        it.progress = 0.0;
                        it.downloaded = None;
                        it.speed = None;
                        it.eta = None;
                    }) {
                        emit_item(app, &it);
                    }
                    continue;
                }
                return Outcome::Failed(classify(&output));
            }
        }
    }
}

pub const RETRY_STAGE: &str = "Retrying without Turbo";

/// Whether a failed Turbo (aria2c) download should be retried once with yt-dlp's own
/// downloader. Problems with the video itself (private, removed, unsupported…) are not
/// retried; transfer problems (403, throttling, aria2c errors) are.
pub fn should_retry_native(turbo: bool, already_retried: bool, output: &str) -> bool {
    turbo && !already_retried && !is_content_error(output)
}

async fn run_attempt(
    app: &AppHandle,
    item: &QueueItem,
    ytdlp: &Path,
    ctx: &ArgContext,
    cancel: &mut oneshot::Receiver<()>,
) -> Attempt {
    let queue = &app.state::<AppState>().queue;
    let expected = expected_streams(&item.options, ctx.has_ffmpeg());
    let args = build_args(&item.options, ctx, &item.url);
    let turbo = matches!(ctx.downloader, Downloader::Aria2 { .. });

    let mut cmd = process::command(ytdlp);
    crate::phantomjs::apply_path(&mut cmd, &app.state::<AppState>().paths.tools);
    cmd.args(&args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    process::isolate(&mut cmd);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return Attempt::Failed {
                output: format!("ERROR: Couldn't start yt-dlp: {e}"),
                files: Vec::new(),
            }
        }
    };
    let pid = child.id();

    // Collect stderr in the background (errors and warnings).
    let stderr = child.stderr.take();
    let stderr_task = tokio::spawn(async move {
        let mut lines = Vec::new();
        if let Some(err) = stderr {
            let mut reader = BufReader::new(err);
            let mut buf = Vec::new();
            while reader.read_until(b'\n', &mut buf).await.unwrap_or(0) > 0 {
                lines.push(String::from_utf8_lossy(&buf).trim_end().to_string());
                if lines.len() > 200 {
                    lines.remove(0);
                }
                buf.clear();
            }
        }
        lines.join("\n")
    });

    let mut tracker = Tracker::new(expected);
    let mut files: Vec<String> = Vec::new();
    let mut aria2_file: Option<String> = None;
    let mut final_path: Option<String> = None;
    let mut stdout_errors: Vec<String> = Vec::new();
    let mut last_emit = Instant::now() - EMIT_INTERVAL;
    let mut canceled = false;

    if let Some(out) = child.stdout.take() {
        let mut reader = BufReader::new(out);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            tokio::select! {
                _ = &mut *cancel => {
                    canceled = true;
                    if let Some(pid) = pid {
                        process::kill_tree(pid).await;
                    }
                    let _ = child.start_kill();
                    break;
                }
                read = reader.read_until(b'\n', &mut buf) => {
                    match read {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                    let text = String::from_utf8_lossy(&buf);
                    let progress = match parse_line(&text) {
                        Line::Download(p) => Some(p),
                        Line::PostProcess(p) => {
                            if p.status.as_deref() == Some("started") {
                                let label = postprocessor_label(p.postprocessor.as_deref().unwrap_or(""));
                                if let Some(it) = queue.update(&item.id, |it| {
                                    it.status = Status::Processing;
                                    it.progress = 1.0;
                                    it.speed = None;
                                    it.eta = None;
                                    if it.stage.as_deref() != Some("Canceling") {
                                        it.stage = Some(label.into());
                                    }
                                }) {
                                    emit_item(app, &it);
                                }
                            }
                            None
                        }
                        Line::File(path) => {
                            final_path = Some(path);
                            None
                        }
                        Line::Format(id) => {
                            tracker.set_expected_streams(crate::progress::streams_in_format(&id));
                            None
                        }
                        Line::Other(line) => {
                            if line.starts_with("ERROR:") {
                                stdout_errors.push(line);
                                None
                            } else if let Some(f) = aria2::parse_file_line(&line) {
                                aria2_file = Some(f);
                                None
                            } else if let Some(mut p) = aria2::parse_readout(&line) {
                                p.filename = aria2_file.clone();
                                Some(p)
                            } else {
                                None
                            }
                        }
                    };
                    let Some(p) = progress else { continue };
                    if let Some(f) = &p.filename {
                        if !files.contains(f) {
                            files.push(f.clone());
                        }
                    }
                    let snap = tracker.update(&p);
                    let label = stage_label(&item.options, tracker.expected_streams(), snap.stream);
                    let updated = queue.update(&item.id, |it| {
                        it.status = Status::Downloading;
                        if it.stage.as_deref() != Some("Canceling") {
                            it.stage = Some(label.into());
                        }
                        it.progress = snap.progress;
                        it.downloaded = snap.downloaded.or(it.downloaded);
                        it.total = snap.total.or(it.total);
                        it.speed = snap.speed;
                        it.eta = snap.eta;
                        it.turbo = turbo;
                    });
                    if last_emit.elapsed() >= EMIT_INTERVAL || p.status.as_deref() == Some("finished") {
                        last_emit = Instant::now();
                        if let Some(it) = updated {
                            emit_item(app, &it);
                        }
                    }
                }
            }
        }
    }

    let status = child.wait().await;
    let stderr_text = stderr_task.await.unwrap_or_default();

    if canceled {
        remove_partials(&files, &ctx.output_dir);
        return Attempt::Canceled;
    }
    match status {
        Ok(s) if s.success() => Attempt::Done(final_path),
        _ => {
            let mut output = stderr_text;
            for l in stdout_errors {
                output.push('\n');
                output.push_str(&l);
            }
            Attempt::Failed { output, files }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_items_become_retryable_errors() {
        let dir = std::env::temp_dir().join(format!("grab-queue-{}", std::process::id()));
        let path = dir.join("history.json");
        let mut a = QueueItem::from_request(DownloadRequest {
            id: "a".into(),
            url: "u".into(),
            title: "A".into(),
            channel: None,
            thumbnail: None,
            duration: None,
            options: DownloadOptions::default(),
        });
        a.status = Status::Downloading;
        let mut b = a.clone();
        b.id = "b".into();
        b.status = Status::Done;
        save_json(&path, &vec![a, b]).unwrap();

        let q = Queue::load(path);
        let items = q.items();
        assert_eq!(items[0].status, Status::Error);
        assert_eq!(items[0].error.as_ref().unwrap().hint, Some(Hint::Retry));
        assert_eq!(items[1].status, Status::Done);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn turbo_failures_fall_back_once() {
        let forbidden = "ERROR: aria2c exited with code 22\nERROR: unable to download video data: HTTP Error 403: Forbidden";
        assert!(should_retry_native(true, false, forbidden));
        assert!(should_retry_native(
            true,
            false,
            "ERROR: aria2c exited with code 1"
        ));
        assert!(should_retry_native(
            true,
            false,
            "ERROR: HTTP Error 429: Too Many Requests"
        ));
        // Only once, and only for Turbo attempts.
        assert!(!should_retry_native(true, true, forbidden));
        assert!(!should_retry_native(false, false, forbidden));
        // Problems with the video itself don't change with another downloader.
        assert!(!should_retry_native(
            true,
            false,
            "ERROR: [youtube] x: Private video. Sign in"
        ));
        assert!(!should_retry_native(
            true,
            false,
            "ERROR: Unsupported URL: https://example.com"
        ));
        assert!(!should_retry_native(
            true,
            false,
            "ERROR: [youtube] x: Video unavailable"
        ));
    }

    #[test]
    fn partial_cleanup_covers_aria2_files() {
        let dir = std::env::temp_dir().join(format!("grab-partials-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let names = [
            "v.mp4.part",
            "v.mp4.part.aria2",
            "v.mp4.aria2",
            "v.mp4.ytdl",
            "keep.mp4",
        ];
        for n in names {
            std::fs::write(dir.join(n), b"x").unwrap();
        }
        remove_partials(&[format!("{}/./v.mp4.part", dir.display())], &dir);
        let left: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, vec!["keep.mp4".to_string()]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn stage_labels() {
        let video = DownloadOptions::default();
        assert_eq!(stage_label(&video, 2, 0), "Downloading video");
        assert_eq!(stage_label(&video, 2, 1), "Downloading audio");
        assert_eq!(stage_label(&video, 1, 0), "Downloading");
        let audio = DownloadOptions {
            mode: Mode::Audio,
            ..video
        };
        assert_eq!(stage_label(&audio, 1, 0), "Downloading audio");
    }

    #[test]
    fn status_serializes_lowercase() {
        assert_eq!(
            serde_json::to_string(&Status::Processing).unwrap(),
            "\"processing\""
        );
    }
}
