//! End-to-end check of the progress templates against a real yt-dlp.
//! Ignored by default; run with:
//!   GRAB_TEST_YTDLP=/path/to/yt-dlp GRAB_TEST_URL=http://127.0.0.1:8000/sample.mp4 \
//!     cargo test real_ytdlp -- --ignored

use crate::options::{build_args, ArgContext, DownloadOptions, Downloader};
use crate::progress::{parse_line, Line};
use std::path::PathBuf;

#[test]
#[ignore]
fn real_ytdlp_progress_output_parses() {
    let (Ok(bin), Ok(url)) = (
        std::env::var("GRAB_TEST_YTDLP"),
        std::env::var("GRAB_TEST_URL"),
    ) else {
        eprintln!("GRAB_TEST_YTDLP / GRAB_TEST_URL not set; skipping");
        return;
    };
    let out_dir = std::env::temp_dir().join(format!("grab-it-{}", std::process::id()));
    let ctx = ArgContext {
        downloader: Downloader::Native,
        connections: 4,
        rate_limit: None,
        ffmpeg_dir: crate::tools::search_path("ffmpeg").and_then(|p| p.parent().map(PathBuf::from)),
        output_dir: out_dir.clone(),
        filename_template: "%(title)s [%(id)s].%(ext)s".into(),
        subtitle_langs: "en".into(),
    };
    let args = build_args(
        &DownloadOptions {
            embed_thumbnail: false,
            ..Default::default()
        },
        &ctx,
        &url,
    );
    let out = std::process::Command::new(bin)
        .args(&args)
        .output()
        .expect("run yt-dlp");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "yt-dlp failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lines: Vec<Line> = stdout.lines().map(parse_line).collect();
    let downloads: Vec<_> = lines
        .iter()
        .filter_map(|l| {
            if let Line::Download(p) = l {
                Some(p)
            } else {
                None
            }
        })
        .collect();
    assert!(!downloads.is_empty(), "no progress lines in:\n{stdout}");
    assert!(downloads
        .iter()
        .any(|p| p.status.as_deref() == Some("finished")));
    assert!(downloads.iter().any(|p| p.downloaded.is_some()));
    let file = lines.iter().find_map(|l| {
        if let Line::File(f) = l {
            Some(f.clone())
        } else {
            None
        }
    });
    let file = file.expect("final file path");
    assert!(std::path::Path::new(&file).exists(), "{file} missing");
    println!("{stdout}");
    let _ = std::fs::remove_dir_all(out_dir);
}
