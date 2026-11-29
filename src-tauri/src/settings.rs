//! User settings, persisted as JSON in the app data directory.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::options::DownloadOptions;

pub const DEFAULT_TEMPLATE: &str = "%(title)s [%(id)s].%(ext)s";
pub const MAX_CONCURRENCY: u8 = 6;
pub const MAX_CONNECTIONS: u8 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub download_dir: String,
    pub default_options: DownloadOptions,
    pub filename_template: String,
    pub concurrency: u8,
    /// Connections per download (aria2c -x/-s, yt-dlp -N).
    pub connections: u8,
    /// Use aria2c when available ("Turbo mode").
    pub turbo: bool,
    /// Download speed limit in bytes per second; `None` means no limit.
    pub speed_limit: Option<u64>,
    pub theme: Theme,
    pub accent: String,
    /// A user-chosen yt-dlp binary. When set, it is preferred over everything else.
    pub ytdlp_path: Option<String>,
    pub notify: bool,
    pub subtitle_langs: String,
    pub watch_clipboard: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            download_dir: String::new(),
            default_options: DownloadOptions::default(),
            filename_template: DEFAULT_TEMPLATE.into(),
            concurrency: 2,
            connections: 4,
            turbo: true,
            speed_limit: None,
            theme: Theme::System,
            accent: "blue".into(),
            ytdlp_path: None,
            notify: true,
            subtitle_langs: "en.*,en".into(),
            watch_clipboard: true,
        }
    }
}

impl Settings {
    /// Fixes values that would break downloads.
    pub fn sanitized(mut self, fallback_dir: &Path) -> Self {
        if self.download_dir.trim().is_empty() {
            self.download_dir = fallback_dir.to_string_lossy().into_owned();
        }
        if self.filename_template.trim().is_empty() || !self.filename_template.contains("%(") {
            self.filename_template = DEFAULT_TEMPLATE.into();
        }
        self.concurrency = self.concurrency.clamp(1, MAX_CONCURRENCY);
        self.connections = self.connections.clamp(1, MAX_CONNECTIONS);
        if self.speed_limit == Some(0) {
            self.speed_limit = None;
        }
        if self.subtitle_langs.trim().is_empty() {
            self.subtitle_langs = "en.*,en".into();
        }
        if self
            .ytdlp_path
            .as_deref()
            .is_some_and(|p| p.trim().is_empty())
        {
            self.ytdlp_path = None;
        }
        self
    }
}

/// Reads a JSON file, returning the default when it is missing or corrupt.
pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            log::warn!("ignoring unreadable {}: {e}", path.display());
            T::default()
        }),
        Err(_) => T::default(),
    }
}

/// Writes JSON atomically (temp file + rename) so a crash never leaves a half-written file.
pub fn save_json<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp: PathBuf = path.with_extension("json.tmp");
    let data = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_bad_values() {
        let s = Settings {
            download_dir: " ".into(),
            filename_template: "plain".into(),
            concurrency: 99,
            connections: 0,
            speed_limit: Some(0),
            ytdlp_path: Some("".into()),
            ..Default::default()
        }
        .sanitized(Path::new("/home/me/Downloads"));
        assert_eq!(s.download_dir, "/home/me/Downloads");
        assert_eq!(s.filename_template, DEFAULT_TEMPLATE);
        assert_eq!(s.concurrency, MAX_CONCURRENCY);
        assert_eq!(s.ytdlp_path, None);
        assert_eq!(s.connections, 1);
        assert_eq!(s.speed_limit, None);
    }

    #[test]
    fn roundtrip_and_partial_files() {
        let dir = std::env::temp_dir().join(format!("grab-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let s = Settings {
            concurrency: 3,
            ..Default::default()
        };
        save_json(&path, &s).unwrap();
        let back: Settings = load_json(&path);
        assert_eq!(back, s);
        std::fs::write(&path, r#"{"theme":"dark"}"#).unwrap();
        let partial: Settings = load_json(&path);
        assert_eq!(partial.theme, Theme::Dark);
        assert_eq!(partial.concurrency, 2);
        assert_eq!(partial.connections, 4);
        assert!(partial.turbo);
        std::fs::write(&path, "garbage").unwrap();
        let bad: Settings = load_json(&path);
        assert_eq!(bad, Settings::default());
        let _ = std::fs::remove_dir_all(dir);
    }
}
