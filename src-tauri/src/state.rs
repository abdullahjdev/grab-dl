//! Shared application state.

use std::path::PathBuf;
use std::sync::Mutex;

use crate::queue::Queue;
use crate::settings::Settings;
use crate::tools::ToolDirs;

pub struct Paths {
    pub settings_file: PathBuf,
    /// Downloaded tool updates and name links for bundled tools.
    pub tools: ToolDirs,
    /// Bundled license texts of third-party components.
    pub licenses_dir: Option<PathBuf>,
    /// Used when no download folder has been chosen.
    pub default_download_dir: PathBuf,
}

pub struct AppState {
    pub paths: Paths,
    pub queue: Queue,
    settings: Mutex<Settings>,
    /// Serializes tool installs so two clicks never download twice.
    pub install_lock: tokio::sync::Mutex<()>,
}

impl AppState {
    pub fn new(paths: Paths, settings: Settings, queue: Queue) -> Self {
        Self {
            paths,
            queue,
            settings: Mutex::new(settings),
            install_lock: tokio::sync::Mutex::new(()),
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn set_settings(&self, s: Settings) {
        *self.settings.lock().unwrap_or_else(|e| e.into_inner()) = s;
    }
}
