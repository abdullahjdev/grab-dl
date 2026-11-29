//! Machine-readable progress output from yt-dlp.
//!
//! yt-dlp is started with `--newline` and custom `--progress-template`s that print one
//! JSON object per line behind a unique prefix. Fields are rendered with yt-dlp's `j`
//! (JSON) conversion and a `null` default, so every line is valid JSON. Older yt-dlp
//! builds may print `NA` for missing values; the parser tolerates that as well.

use serde::Deserialize;

pub const DOWNLOAD_PREFIX: &str = "[grab:dl]";
pub const POSTPROCESS_PREFIX: &str = "[grab:pp]";
pub const FILE_PREFIX: &str = "[grab:file]";
pub const FORMAT_PREFIX: &str = "[grab:fmt]";

pub fn download_template() -> String {
    let fields = [
        ("status", "progress.status"),
        ("downloaded", "progress.downloaded_bytes"),
        ("total", "progress.total_bytes"),
        ("estimate", "progress.total_bytes_estimate"),
        ("speed", "progress.speed"),
        ("eta", "progress.eta"),
        ("filename", "progress.filename"),
        ("fragIndex", "progress.fragment_index"),
        ("fragCount", "progress.fragment_count"),
    ];
    format!("download:{DOWNLOAD_PREFIX}{}", json_object(&fields))
}

pub fn postprocess_template() -> String {
    let fields = [
        ("status", "progress.status"),
        ("postprocessor", "progress.postprocessor"),
    ];
    format!("postprocess:{POSTPROCESS_PREFIX}{}", json_object(&fields))
}

/// `--print` template that reports the chosen format (e.g. `137+140`) before downloading,
/// which tells how many streams will be downloaded and merged.
pub fn before_download_print() -> String {
    format!("before_dl:{FORMAT_PREFIX}%(format_id)s")
}

/// `137+140` → 2 streams.
pub fn streams_in_format(format_id: &str) -> u32 {
    format_id
        .split('+')
        .filter(|p| !p.trim().is_empty())
        .count()
        .max(1) as u32
}

/// `--print` template that reports the final file path once it has been moved into place.
pub fn after_move_print() -> String {
    format!("after_move:{FILE_PREFIX}%(filepath)s")
}

fn json_object(fields: &[(&str, &str)]) -> String {
    let body: Vec<String> = fields
        .iter()
        .map(|(k, f)| format!("\"{k}\":%({f}|null)j"))
        .collect();
    format!("{{{}}}", body.join(","))
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub status: Option<String>,
    pub downloaded: Option<f64>,
    pub total: Option<f64>,
    pub estimate: Option<f64>,
    pub speed: Option<f64>,
    pub eta: Option<f64>,
    pub filename: Option<String>,
    pub frag_index: Option<f64>,
    pub frag_count: Option<f64>,
}

impl DownloadProgress {
    /// Best known total size of the current stream.
    pub fn total_bytes(&self) -> Option<f64> {
        self.total.or(self.estimate).filter(|t| *t > 0.0)
    }

    /// Fraction (0..=1) of the current stream.
    pub fn fraction(&self) -> Option<f64> {
        if self.status.as_deref() == Some("finished") {
            return Some(1.0);
        }
        if let (Some(d), Some(t)) = (self.downloaded, self.total_bytes()) {
            return Some((d / t).clamp(0.0, 1.0));
        }
        // HLS/DASH downloads without a size: use fragment counts.
        match (self.frag_index, self.frag_count) {
            (Some(i), Some(c)) if c > 0.0 => Some((i / c).clamp(0.0, 1.0)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct PostProcessProgress {
    pub status: Option<String>,
    pub postprocessor: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    Download(DownloadProgress),
    PostProcess(PostProcessProgress),
    File(String),
    /// The format yt-dlp selected (`137+140`).
    Format(String),
    /// Any other line (warnings, info). Kept for the error log.
    Other(String),
}

pub fn parse_line(raw: &str) -> Line {
    let line = raw.trim_end_matches(['\r', '\n']);
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix(DOWNLOAD_PREFIX) {
        if let Some(p) = parse_json::<DownloadProgress>(rest) {
            return Line::Download(p);
        }
    } else if let Some(rest) = trimmed.strip_prefix(POSTPROCESS_PREFIX) {
        if let Some(p) = parse_json::<PostProcessProgress>(rest) {
            return Line::PostProcess(p);
        }
    } else if let Some(rest) = trimmed.strip_prefix(FORMAT_PREFIX) {
        let id = rest.trim();
        if !id.is_empty() && id != "NA" {
            return Line::Format(id.to_string());
        }
    } else if let Some(rest) = trimmed.strip_prefix(FILE_PREFIX) {
        let path = rest.trim();
        if !path.is_empty() && path != "NA" {
            return Line::File(path.to_string());
        }
    }
    Line::Other(line.to_string())
}

fn parse_json<T: for<'de> Deserialize<'de>>(s: &str) -> Option<T> {
    let s = s.trim();
    serde_json::from_str(s)
        .ok()
        .or_else(|| serde_json::from_str(&replace_bare_na(s)).ok())
}

/// Replaces unquoted `NA` values (yt-dlp's default placeholder) with `null`.
fn replace_bare_na(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    let mut in_string = false;
    let mut escaped = false;
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push(c);
            continue;
        }
        let rest = &s[i..];
        let after = rest.get(2..).and_then(|r| r.chars().next());
        if rest.starts_with("NA") && matches!(after, Some(',') | Some('}') | Some(' ') | None) {
            out.push_str("null");
            chars.next(); // skip the 'A'
        } else {
            out.push(c);
        }
    }
    out
}

/// Human label for a yt-dlp post-processor.
pub fn postprocessor_label(name: &str) -> &'static str {
    match name {
        "Merger" | "FFmpegMerger" => "Merging",
        "ExtractAudio" | "FFmpegExtractAudio" => "Converting audio",
        "EmbedThumbnail" => "Embedding thumbnail",
        "FFmpegMetadata" | "Metadata" => "Writing metadata",
        "FFmpegEmbedSubtitle" | "EmbedSubtitle" => "Embedding subtitles",
        "FFmpegVideoRemuxer" | "VideoRemuxer" | "FFmpegVideoConvertor" | "VideoConvertor" => {
            "Converting video"
        }
        "FFmpegThumbnailsConvertor" | "ThumbnailsConvertor" => "Preparing thumbnail",
        "FixupM3u8"
        | "FFmpegFixupM3u8"
        | "FFmpegFixupM4a"
        | "FFmpegFixupStretched"
        | "FFmpegFixupDuration"
        | "FFmpegFixupTimestamp"
        | "FFmpegFixupDuplicateMoov" => "Fixing up file",
        "MoveFiles" | "MoveFilesAfterDownload" => "Finishing",
        _ => "Processing",
    }
}

/// Canonical form of a file name for comparisons: aria2c reports `dir//./v.mp4.part`
/// while yt-dlp reports `dir/v.mp4` for the same file.
pub fn normalize_name(name: &str) -> String {
    let mut s = name.replace("/./", "/").replace("\\.\\", "\\");
    while s.contains("//") {
        s = s.replace("//", "/");
    }
    s.strip_suffix(".part").map(str::to_string).unwrap_or(s)
}

/// Overall progress across several streams (e.g. video + audio that get merged).
#[derive(Debug, Clone)]
pub struct Tracker {
    expected_streams: u32,
    stream: u32,
    current_file: Option<String>,
    current_total: f64,
    done_bytes: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub progress: f64,
    pub downloaded: Option<u64>,
    pub total: Option<u64>,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
    pub stream: u32,
}

impl Tracker {
    pub fn new(expected_streams: u32) -> Self {
        Self {
            expected_streams: expected_streams.max(1),
            stream: 0,
            current_file: None,
            current_total: 0.0,
            done_bytes: 0.0,
        }
    }

    pub fn expected_streams(&self) -> u32 {
        self.expected_streams
    }

    /// Corrects the expected stream count once yt-dlp reports the chosen format.
    pub fn set_expected_streams(&mut self, n: u32) {
        self.expected_streams = n.max(1);
    }

    pub fn update(&mut self, p: &DownloadProgress) -> Snapshot {
        if let Some(name) = p.filename.as_deref().map(normalize_name) {
            let name = &name;
            match &self.current_file {
                Some(prev) if prev != name => {
                    self.stream += 1;
                    self.done_bytes += self.current_total;
                    self.current_total = 0.0;
                    self.current_file = Some(name.clone());
                }
                None => self.current_file = Some(name.clone()),
                _ => {}
            }
        }
        if let Some(t) = p.total_bytes() {
            self.current_total = t;
        } else if p.status.as_deref() == Some("finished") {
            if let Some(d) = p.downloaded {
                self.current_total = d;
            }
        }

        let streams = self.expected_streams.max(self.stream + 1) as f64;
        let frac = p.fraction().unwrap_or(0.0);
        let progress = ((self.stream as f64 + frac) / streams).clamp(0.0, 1.0);
        let downloaded = p.downloaded.map(|d| (self.done_bytes + d) as u64);
        let total =
            (self.current_total > 0.0).then_some((self.done_bytes + self.current_total) as u64);
        let finished = p.status.as_deref() == Some("finished");

        Snapshot {
            progress,
            downloaded,
            total,
            speed: if finished {
                None
            } else {
                p.speed.filter(|s| *s > 0.0)
            },
            eta: if finished {
                None
            } else {
                p.eta.filter(|e| *e >= 0.0).map(|e| e as u64)
            },
            stream: self.stream,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_have_expected_shape() {
        let t = download_template();
        assert!(t.starts_with("download:[grab:dl]{\"status\":%(progress.status|null)j,"));
        assert!(t.ends_with("\"fragCount\":%(progress.fragment_count|null)j}"));
        assert_eq!(
            postprocess_template(),
            "postprocess:[grab:pp]{\"status\":%(progress.status|null)j,\"postprocessor\":%(progress.postprocessor|null)j}"
        );
    }

    #[test]
    fn parses_download_line() {
        let line = r#"[grab:dl]{"status":"downloading","downloaded":1048576,"total":4194304,"estimate":null,"speed":524288.5,"eta":6,"filename":"/tmp/a.f137.mp4","fragIndex":null,"fragCount":null}"#;
        match parse_line(line) {
            Line::Download(p) => {
                assert_eq!(p.status.as_deref(), Some("downloading"));
                assert_eq!(p.downloaded, Some(1048576.0));
                assert_eq!(p.fraction(), Some(0.25));
                assert_eq!(p.filename.as_deref(), Some("/tmp/a.f137.mp4"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn tolerates_na_values_and_crlf() {
        let line = "[grab:dl]{\"status\":\"downloading\",\"downloaded\":10,\"total\":NA,\"estimate\":40,\"speed\":NA,\"eta\":NA,\"filename\":\"NA video.mp4\",\"fragIndex\":NA,\"fragCount\":NA}\r\n";
        match parse_line(line) {
            Line::Download(p) => {
                assert_eq!(p.total, None);
                assert_eq!(p.total_bytes(), Some(40.0));
                assert_eq!(p.fraction(), Some(0.25));
                // "NA" inside a string must survive untouched.
                assert_eq!(p.filename.as_deref(), Some("NA video.mp4"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn fragment_progress_when_size_unknown() {
        let p = DownloadProgress {
            status: Some("downloading".into()),
            frag_index: Some(30.0),
            frag_count: Some(120.0),
            ..Default::default()
        };
        assert_eq!(p.fraction(), Some(0.25));
    }

    #[test]
    fn parses_postprocess_and_file_lines() {
        assert_eq!(
            parse_line(r#"[grab:pp]{"status":"started","postprocessor":"Merger"}"#),
            Line::PostProcess(PostProcessProgress {
                status: Some("started".into()),
                postprocessor: Some("Merger".into()),
            })
        );
        assert_eq!(postprocessor_label("Merger"), "Merging");
        assert_eq!(
            postprocessor_label("FFmpegExtractAudio"),
            "Converting audio"
        );
        assert_eq!(postprocessor_label("SomethingNew"), "Processing");
        assert_eq!(
            parse_line("[grab:file]/home/me/Downloads/Café ☕ [abc].mp4"),
            Line::File("/home/me/Downloads/Café ☕ [abc].mp4".into())
        );
        assert!(matches!(parse_line("[grab:file]NA"), Line::Other(_)));
    }

    #[test]
    fn other_lines_and_garbage_are_kept() {
        assert_eq!(
            parse_line("WARNING: [youtube] something"),
            Line::Other("WARNING: [youtube] something".into())
        );
        assert!(matches!(parse_line("[grab:dl]{not json"), Line::Other(_)));
    }

    fn dl(file: &str, d: f64, t: f64, status: &str) -> DownloadProgress {
        DownloadProgress {
            status: Some(status.into()),
            downloaded: Some(d),
            total: Some(t),
            speed: Some(100.0),
            eta: Some(3.0),
            filename: Some(file.into()),
            ..Default::default()
        }
    }

    #[test]
    fn tracker_combines_video_and_audio_streams() {
        let mut t = Tracker::new(2);
        let s = t.update(&dl("v.f137.mp4", 50.0, 100.0, "downloading"));
        assert!((s.progress - 0.25).abs() < 1e-9);
        assert_eq!(s.total, Some(100));
        let s = t.update(&dl("v.f137.mp4", 100.0, 100.0, "finished"));
        assert!((s.progress - 0.5).abs() < 1e-9);
        assert_eq!(s.speed, None);
        // Audio stream starts: progress continues from 50%, sizes accumulate.
        let s = t.update(&dl("v.f140.m4a", 10.0, 20.0, "downloading"));
        assert!((s.progress - 0.75).abs() < 1e-9);
        assert_eq!(s.downloaded, Some(110));
        assert_eq!(s.total, Some(120));
        assert_eq!(s.stream, 1);
    }

    #[test]
    fn tracker_treats_aria2_and_ytdlp_names_as_one_file() {
        assert_eq!(
            normalize_name("/tmp/out//./v.f137.mp4.part"),
            "/tmp/out/v.f137.mp4"
        );
        let mut t = Tracker::new(2);
        t.update(&dl(
            "/tmp/out//./v.f137.mp4.part",
            50.0,
            100.0,
            "downloading",
        ));
        let s = t.update(&dl("/tmp/out/v.f137.mp4", 100.0, 100.0, "finished"));
        assert_eq!(s.stream, 0);
        assert!((s.progress - 0.5).abs() < 1e-9);
        let s = t.update(&dl(
            "/tmp/out//./v.f140.m4a.part",
            10.0,
            20.0,
            "downloading",
        ));
        assert_eq!(s.stream, 1);
        assert!((s.progress - 0.75).abs() < 1e-9);
    }

    #[test]
    fn format_line_sets_stream_count() {
        assert_eq!(
            parse_line("[grab:fmt]137+140"),
            Line::Format("137+140".into())
        );
        assert!(matches!(parse_line("[grab:fmt]NA"), Line::Other(_)));
        assert_eq!(streams_in_format("137+140"), 2);
        assert_eq!(streams_in_format("18"), 1);
        assert_eq!(before_download_print(), "before_dl:[grab:fmt]%(format_id)s");
        // A progressive file picked by "bv*+ba/b" is one stream, not two.
        let mut t = Tracker::new(2);
        t.set_expected_streams(streams_in_format("18"));
        let s = t.update(&dl("v.mp4", 50.0, 100.0, "downloading"));
        assert!((s.progress - 0.5).abs() < 1e-9);
    }

    #[test]
    fn tracker_single_stream_and_unexpected_extra_stream() {
        let mut t = Tracker::new(1);
        let s = t.update(&dl("a.webm", 30.0, 60.0, "downloading"));
        assert!((s.progress - 0.5).abs() < 1e-9);
        // A surprise second stream never makes progress go backwards past 50%.
        let s = t.update(&dl("b.webm", 0.0, 60.0, "downloading"));
        assert!((s.progress - 0.5).abs() < 1e-9);
        let s = t.update(&dl("b.webm", 60.0, 60.0, "finished"));
        assert!((s.progress - 1.0).abs() < 1e-9);
    }
}
