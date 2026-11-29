//! Download options chosen in the UI and their translation into yt-dlp arguments.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::progress;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Video,
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    #[serde(rename = "best")]
    Best,
    #[serde(rename = "2160")]
    P2160,
    #[serde(rename = "1440")]
    P1440,
    #[serde(rename = "1080")]
    P1080,
    #[serde(rename = "720")]
    P720,
    #[serde(rename = "480")]
    P480,
}

impl Quality {
    pub fn max_height(self) -> Option<u32> {
        match self {
            Quality::Best => None,
            Quality::P2160 => Some(2160),
            Quality::P1440 => Some(1440),
            Quality::P1080 => Some(1080),
            Quality::P720 => Some(720),
            Quality::P480 => Some(480),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Container {
    Mp4,
    Mkv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioFormat {
    Best,
    Mp3,
    M4a,
    Opus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DownloadOptions {
    pub mode: Mode,
    pub quality: Quality,
    pub container: Container,
    pub audio_format: AudioFormat,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub subtitles: bool,
}

impl Default for DownloadOptions {
    fn default() -> Self {
        Self {
            mode: Mode::Video,
            quality: Quality::Best,
            container: Container::Mp4,
            audio_format: AudioFormat::Mp3,
            embed_thumbnail: true,
            embed_metadata: true,
            subtitles: false,
        }
    }
}

/// Which program transfers the bytes.
#[derive(Debug, Clone, PartialEq)]
pub enum Downloader {
    /// yt-dlp's built-in downloader (`-N` parallel fragments).
    Native,
    /// aria2c with several connections per file ("Turbo mode").
    Aria2 { path: PathBuf },
}

/// Everything besides the options that influences the command line.
#[derive(Debug, Clone)]
pub struct ArgContext {
    pub downloader: Downloader,
    /// Connections per download (1–16): aria2c `-x/-s`, and yt-dlp `-N` for fragments.
    pub connections: u8,
    /// Bytes per second, or `None` for no limit.
    pub rate_limit: Option<u64>,
    /// Directory containing ffmpeg/ffprobe, when ffmpeg is available.
    pub ffmpeg_dir: Option<PathBuf>,
    pub output_dir: PathBuf,
    pub filename_template: String,
    pub subtitle_langs: String,
}

impl ArgContext {
    pub fn has_ffmpeg(&self) -> bool {
        self.ffmpeg_dir.is_some()
    }
}

/// The `-f` format selector for the given options.
pub fn format_selector(opts: &DownloadOptions, has_ffmpeg: bool) -> String {
    match opts.mode {
        Mode::Video => {
            let h = opts
                .quality
                .max_height()
                .map(|h| format!("[height<={h}]"))
                .unwrap_or_default();
            if has_ffmpeg {
                // Separate video + audio streams, merged by ffmpeg; fall back to a single file.
                format!("bv*{h}+ba/b{h}/bv*+ba/b")
            } else {
                // Without ffmpeg only pre-merged (progressive) files can be used.
                let ext = match opts.container {
                    Container::Mp4 => "[ext=mp4]",
                    Container::Mkv => "",
                };
                if ext.is_empty() {
                    format!("b{h}/b")
                } else {
                    format!("b{ext}{h}/b{h}/b")
                }
            }
        }
        Mode::Audio => match opts.audio_format {
            AudioFormat::Best | AudioFormat::Mp3 => "ba/b".into(),
            AudioFormat::M4a => "ba[ext=m4a]/ba/b".into(),
            AudioFormat::Opus => "ba[acodec^=opus]/ba/b".into(),
        },
    }
}

/// How many separate media streams yt-dlp is expected to download for one item.
/// Used to turn per-stream progress into one overall progress value.
pub fn expected_streams(opts: &DownloadOptions, has_ffmpeg: bool) -> u32 {
    if opts.mode == Mode::Video && has_ffmpeg {
        2
    } else {
        1
    }
}

/// Arguments yt-dlp passes on to aria2c.
pub fn aria2_args(connections: u8, rate_limit: Option<u64>) -> String {
    let n = connections.clamp(1, 16);
    let mut args = format!(
        "-x{n} -s{n} -k1M --summary-interval=1 --console-log-level=warn --file-allocation=none --auto-file-renaming=false"
    );
    if let Some(rate) = rate_limit.filter(|r| *r > 0) {
        args.push_str(&format!(" --max-download-limit={rate}"));
    }
    args
}

/// Builds the complete yt-dlp argument list (without the program itself).
pub fn build_args(opts: &DownloadOptions, ctx: &ArgContext, url: &str) -> Vec<String> {
    let ffmpeg = ctx.has_ffmpeg();
    let mut a: Vec<String> = Vec::new();
    let mut push = |items: &[&str]| a.extend(items.iter().map(|s| s.to_string()));

    push(&[
        "--newline",
        "--no-colors",
        "--no-playlist",
        "--progress",
        "--no-simulate",
    ]);
    push(&["--progress-template", &progress::download_template()]);
    push(&["--progress-template", &progress::postprocess_template()]);
    push(&["--print", &progress::before_download_print()]);
    push(&["--print", &progress::after_move_print()]);
    push(&["-f", &format_selector(opts, ffmpeg)]);

    match opts.mode {
        Mode::Video => {
            let mut sort: Vec<String> = Vec::new();
            if let Some(h) = opts.quality.max_height() {
                sort.push(format!("res:{h}"));
            }
            if ffmpeg && opts.container == Container::Mp4 {
                // Prefer codecs that play everywhere when the resolution ties.
                sort.push("ext:mp4:m4a".into());
            }
            if !sort.is_empty() {
                push(&["-S", &sort.join(",")]);
            }
            if ffmpeg {
                let c = match opts.container {
                    Container::Mp4 => "mp4",
                    Container::Mkv => "mkv",
                };
                push(&["--merge-output-format", c]);
            }
            if opts.subtitles {
                push(&["--write-subs", "--sub-langs", &ctx.subtitle_langs]);
                if ffmpeg {
                    push(&["--embed-subs"]);
                }
            }
        }
        Mode::Audio => {
            if ffmpeg {
                push(&["-x"]);
                match opts.audio_format {
                    AudioFormat::Best => {}
                    AudioFormat::Mp3 => push(&["--audio-format", "mp3", "--audio-quality", "0"]),
                    AudioFormat::M4a => push(&["--audio-format", "m4a"]),
                    AudioFormat::Opus => push(&["--audio-format", "opus"]),
                }
            }
        }
    }

    if ffmpeg && opts.embed_thumbnail {
        push(&["--embed-thumbnail"]);
        if opts.mode == Mode::Audio {
            push(&["--convert-thumbnails", "jpg"]);
        }
    }
    if ffmpeg && opts.embed_metadata {
        push(&["--embed-metadata"]);
    }
    if let Some(dir) = &ctx.ffmpeg_dir {
        push(&["--ffmpeg-location", &dir.to_string_lossy()]);
    }

    let connections = ctx.connections.clamp(1, 16);
    if connections > 1 {
        push(&["-N", &connections.to_string()]);
    }
    if let Some(rate) = ctx.rate_limit.filter(|r| *r > 0) {
        push(&["--limit-rate", &rate.to_string()]);
    }
    if let Downloader::Aria2 { path } = &ctx.downloader {
        push(&["--downloader", &path.to_string_lossy()]);
        // HLS streams stay with the native downloader, which handles them best.
        push(&["--downloader", "m3u8:native"]);
        push(&[
            "--downloader-args",
            &format!("aria2c:{}", aria2_args(connections, ctx.rate_limit)),
        ]);
    }

    push(&["-P", &ctx.output_dir.to_string_lossy()]);
    push(&["-o", &ctx.filename_template]);
    push(&["--", url]);
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(ffmpeg: bool) -> ArgContext {
        ArgContext {
            downloader: Downloader::Native,
            connections: 1,
            rate_limit: None,
            ffmpeg_dir: ffmpeg.then(|| PathBuf::from("/opt/ff")),
            output_dir: PathBuf::from("/home/me/Downloads"),
            filename_template: "%(title)s [%(id)s].%(ext)s".into(),
            subtitle_langs: "en.*,en".into(),
        }
    }

    fn value_after<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map(String::as_str)
    }

    fn all_after<'a>(args: &'a [String], flag: &str) -> Vec<&'a str> {
        args.windows(2)
            .filter(|w| w[0] == flag)
            .map(|w| w[1].as_str())
            .collect()
    }

    #[test]
    fn best_video_mp4_with_ffmpeg() {
        let opts = DownloadOptions::default();
        let args = build_args(&opts, &ctx(true), "https://example.com/v");
        assert_eq!(value_after(&args, "-f"), Some("bv*+ba/b/bv*+ba/b"));
        assert_eq!(value_after(&args, "--merge-output-format"), Some("mp4"));
        assert_eq!(all_after(&args, "-S"), vec!["ext:mp4:m4a"]);
        assert!(args.contains(&"--embed-thumbnail".to_string()));
        assert!(args.contains(&"--embed-metadata".to_string()));
        assert_eq!(value_after(&args, "--ffmpeg-location"), Some("/opt/ff"));
        assert_eq!(value_after(&args, "-P"), Some("/home/me/Downloads"));
        // URL is always last and protected by `--`.
        assert_eq!(
            &args[args.len() - 2..],
            &["--".to_string(), "https://example.com/v".to_string()]
        );
    }

    #[test]
    fn capped_video_quality() {
        let opts = DownloadOptions {
            quality: Quality::P1080,
            container: Container::Mkv,
            ..Default::default()
        };
        let args = build_args(&opts, &ctx(true), "u");
        assert_eq!(
            value_after(&args, "-f"),
            Some("bv*[height<=1080]+ba/b[height<=1080]/bv*+ba/b")
        );
        assert_eq!(all_after(&args, "-S"), vec!["res:1080"]);
        let mp4 = DownloadOptions {
            container: Container::Mp4,
            ..opts
        };
        assert_eq!(
            all_after(&build_args(&mp4, &ctx(true), "u"), "-S"),
            vec!["res:1080,ext:mp4:m4a"]
        );
        assert_eq!(value_after(&args, "--merge-output-format"), Some("mkv"));
    }

    #[test]
    fn video_without_ffmpeg_uses_single_file_formats() {
        let opts = DownloadOptions {
            quality: Quality::P720,
            ..Default::default()
        };
        let args = build_args(&opts, &ctx(false), "u");
        assert_eq!(
            value_after(&args, "-f"),
            Some("b[ext=mp4][height<=720]/b[height<=720]/b")
        );
        assert!(!args.iter().any(|a| a == "--merge-output-format"));
        assert!(!args
            .iter()
            .any(|a| a == "--embed-thumbnail" || a == "--embed-metadata"));
        assert!(!args.iter().any(|a| a == "--ffmpeg-location"));
        assert_eq!(expected_streams(&opts, false), 1);
        assert_eq!(expected_streams(&opts, true), 2);
    }

    #[test]
    fn audio_mp3() {
        let opts = DownloadOptions {
            mode: Mode::Audio,
            audio_format: AudioFormat::Mp3,
            ..Default::default()
        };
        let args = build_args(&opts, &ctx(true), "u");
        assert_eq!(value_after(&args, "-f"), Some("ba/b"));
        assert!(args.contains(&"-x".to_string()));
        assert_eq!(value_after(&args, "--audio-format"), Some("mp3"));
        assert_eq!(value_after(&args, "--audio-quality"), Some("0"));
        assert_eq!(value_after(&args, "--convert-thumbnails"), Some("jpg"));
        assert_eq!(expected_streams(&opts, true), 1);
    }

    #[test]
    fn audio_best_keeps_original_codec() {
        let opts = DownloadOptions {
            mode: Mode::Audio,
            audio_format: AudioFormat::Best,
            ..Default::default()
        };
        let args = build_args(&opts, &ctx(true), "u");
        assert!(args.contains(&"-x".to_string()));
        assert!(!args.iter().any(|a| a == "--audio-format"));
    }

    #[test]
    fn audio_opus_without_ffmpeg_downloads_stream_as_is() {
        let opts = DownloadOptions {
            mode: Mode::Audio,
            audio_format: AudioFormat::Opus,
            ..Default::default()
        };
        let args = build_args(&opts, &ctx(false), "u");
        assert_eq!(value_after(&args, "-f"), Some("ba[acodec^=opus]/ba/b"));
        assert!(!args.contains(&"-x".to_string()));
    }

    #[test]
    fn subtitles() {
        let opts = DownloadOptions {
            subtitles: true,
            ..Default::default()
        };
        let with = build_args(&opts, &ctx(true), "u");
        assert_eq!(value_after(&with, "--sub-langs"), Some("en.*,en"));
        assert!(with.contains(&"--embed-subs".to_string()));
        let without = build_args(&opts, &ctx(false), "u");
        assert!(without.contains(&"--write-subs".to_string()));
        assert!(!without.contains(&"--embed-subs".to_string()));
        // Subtitles are ignored for audio downloads.
        let audio = DownloadOptions {
            mode: Mode::Audio,
            ..opts
        };
        assert!(!build_args(&audio, &ctx(true), "u").contains(&"--write-subs".to_string()));
    }

    #[test]
    fn progress_templates_are_present() {
        let args = build_args(&DownloadOptions::default(), &ctx(true), "u");
        let templates = all_after(&args, "--progress-template");
        assert_eq!(templates.len(), 2);
        assert!(templates[0].starts_with("download:"));
        assert!(templates[1].starts_with("postprocess:"));
        assert!(args.contains(&"--newline".to_string()));
        let prints = all_after(&args, "--print");
        assert!(prints[0].starts_with("before_dl:"));
        assert!(prints[1].starts_with("after_move:"));
    }

    #[test]
    fn native_connections_and_rate_limit() {
        let c = ArgContext {
            connections: 4,
            rate_limit: Some(1_000_000),
            ..ctx(true)
        };
        let args = build_args(&DownloadOptions::default(), &c, "u");
        assert_eq!(value_after(&args, "-N"), Some("4"));
        assert_eq!(value_after(&args, "--limit-rate"), Some("1000000"));
        assert!(!args.iter().any(|a| a == "--downloader"));
        // A single connection adds no -N; out-of-range values are clamped.
        assert!(!build_args(&DownloadOptions::default(), &ctx(true), "u")
            .iter()
            .any(|a| a == "-N"));
        let c = ArgContext {
            connections: 99,
            ..ctx(true)
        };
        assert_eq!(
            value_after(&build_args(&DownloadOptions::default(), &c, "u"), "-N"),
            Some("16")
        );
    }

    #[test]
    fn turbo_mode_uses_aria2() {
        let c = ArgContext {
            downloader: Downloader::Aria2 {
                path: PathBuf::from("/app/aria2c"),
            },
            connections: 8,
            rate_limit: Some(2_000_000),
            ..ctx(true)
        };
        let args = build_args(&DownloadOptions::default(), &c, "https://example.com/v");
        assert_eq!(
            all_after(&args, "--downloader"),
            vec!["/app/aria2c", "m3u8:native"]
        );
        let da = value_after(&args, "--downloader-args").unwrap();
        assert!(da.starts_with("aria2c:-x8 -s8 -k1M --summary-interval=1"));
        assert!(da.ends_with("--max-download-limit=2000000"));
        // Fragmented formats still use parallel fragments.
        assert_eq!(value_after(&args, "-N"), Some("8"));
        // The URL stays last.
        assert_eq!(
            args.last().map(String::as_str),
            Some("https://example.com/v")
        );
        assert!(!aria2_args(4, None).contains("max-download-limit"));
    }

    #[test]
    fn options_deserialize_from_frontend_shape() {
        let json = r#"{"mode":"audio","quality":"1440","container":"mkv","audioFormat":"m4a",
                       "embedThumbnail":false,"embedMetadata":true,"subtitles":true}"#;
        let o: DownloadOptions = serde_json::from_str(json).unwrap();
        assert_eq!(o.mode, Mode::Audio);
        assert_eq!(o.quality, Quality::P1440);
        assert_eq!(o.audio_format, AudioFormat::M4a);
        // Missing fields fall back to defaults.
        let o: DownloadOptions = serde_json::from_str(r#"{"mode":"video"}"#).unwrap();
        assert_eq!(o, DownloadOptions::default());
    }
}
