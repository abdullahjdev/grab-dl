//! Progress parsing for aria2c ("Turbo mode").
//!
//! When yt-dlp hands a download to aria2c, its own progress template only fires once
//! the file is finished. aria2c prints a readout every `--summary-interval` instead:
//!
//! ```text
//! [#181b67 15MiB/38MiB(39%) CN:8 DL:15MiB ETA:1s]
//! FILE: /home/me/Downloads/video.f137.mp4.part
//! ```
//!
//! These lines are turned into the same `DownloadProgress` the native path produces.

use crate::progress::DownloadProgress;

/// Parses an aria2c readout line such as `[#2089b0 400.0KiB/33.2MiB(1%) CN:1 DL:115.7KiB ETA:4m51s]`.
pub fn parse_readout(line: &str) -> Option<DownloadProgress> {
    let line = line.trim();
    // A readout may be prefixed by a global "[DL:...]" block when several downloads run.
    let start = line.find("[#")?;
    let body = &line[start + 2..];
    let body = &body[..body.find(']')?];
    let mut parts = body.split_whitespace();
    let _gid = parts.next()?;
    let sizes = parts.next()?;

    let (done, rest) = sizes.split_once('/')?;
    let (total, percent) = match rest.split_once('(') {
        Some((t, p)) => (
            t,
            p.trim_end_matches(')')
                .trim_end_matches('%')
                .parse::<f64>()
                .ok(),
        ),
        None => (rest, None),
    };
    let downloaded = parse_size(done)?;
    let total = parse_size(total).filter(|t| *t > 0.0);

    let mut speed = None;
    let mut eta = None;
    for p in parts {
        if let Some(v) = p.strip_prefix("DL:") {
            speed = parse_size(v);
        } else if let Some(v) = p.strip_prefix("ETA:") {
            eta = parse_duration(v);
        }
    }

    // Sizes are rounded by aria2 (e.g. "15MiB"); prefer the exact percentage when given.
    let downloaded = match (percent, total) {
        (Some(pct), Some(t)) if pct > 0.0 => t * pct / 100.0,
        _ => downloaded,
    };

    Some(DownloadProgress {
        status: Some("downloading".into()),
        downloaded: Some(downloaded),
        total,
        estimate: None,
        speed,
        eta,
        filename: None,
        frag_index: None,
        frag_count: None,
    })
}

/// `FILE: /path/video.mp4.part` → the file being downloaded.
pub fn parse_file_line(line: &str) -> Option<String> {
    let path = line.trim().strip_prefix("FILE:")?.trim();
    (!path.is_empty()).then(|| path.to_string())
}

/// `12.5MiB` → bytes. Accepts B, KiB, MiB, GiB, TiB (and the SI spellings).
pub fn parse_size(s: &str) -> Option<f64> {
    let s = s.trim();
    let split = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let (num, unit) = s.split_at(split);
    let n: f64 = num.parse().ok()?;
    let mult = match unit {
        "" | "B" => 1.0,
        "KiB" | "K" | "KB" => 1024.0,
        "MiB" | "M" | "MB" => 1024.0 * 1024.0,
        "GiB" | "G" | "GB" => 1024.0 * 1024.0 * 1024.0,
        "TiB" | "T" | "TB" => 1024.0_f64.powi(4),
        _ => return None,
    };
    Some(n * mult)
}

/// `1h2m3s` / `4m51s` / `17s` → seconds.
pub fn parse_duration(s: &str) -> Option<f64> {
    let mut total = 0.0;
    let mut num = String::new();
    let mut any = false;
    for c in s.trim().chars() {
        if c.is_ascii_digit() || c == '.' {
            num.push(c);
            continue;
        }
        let n: f64 = num.parse().ok()?;
        num.clear();
        total += n * match c {
            'h' => 3600.0,
            'm' => 60.0,
            's' => 1.0,
            _ => return None,
        };
        any = true;
    }
    if !num.is_empty() {
        return None;
    }
    any.then_some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: f64 = 1024.0 * 1024.0;

    #[test]
    fn parses_typical_readout() {
        let p = parse_readout("[#181b67 15MiB/38MiB(39%) CN:8 DL:15MiB ETA:1s]").unwrap();
        assert_eq!(p.status.as_deref(), Some("downloading"));
        assert_eq!(p.total, Some(38.0 * MIB));
        // 39% of the total is more precise than the rounded "15MiB".
        assert!((p.downloaded.unwrap() - 38.0 * MIB * 0.39).abs() < 1.0);
        assert_eq!(p.speed, Some(15.0 * MIB));
        assert_eq!(p.eta, Some(1.0));
        assert!((p.fraction().unwrap() - 0.39).abs() < 1e-9);
    }

    #[test]
    fn parses_fractional_units_and_long_eta() {
        let p = parse_readout("[#2089b0 400.0KiB/33.2MiB(1%) CN:1 DL:115.7KiB ETA:4m51s]").unwrap();
        assert_eq!(p.total, Some(33.2 * MIB));
        assert_eq!(p.speed, Some(115.7 * 1024.0));
        assert_eq!(p.eta, Some(291.0));
        let p = parse_readout("[#a1 1.2GiB/3.0GiB(40%) CN:16 DL:42MiB ETA:1h2m3s]").unwrap();
        assert_eq!(p.eta, Some(3723.0));
    }

    #[test]
    fn readout_without_eta_or_total() {
        // Near the end aria2 drops the ETA; with an unknown size it shows 0B.
        let p = parse_readout("[#181b67 30MiB/38MiB(79%) CN:8 DL:15MiB]").unwrap();
        assert_eq!(p.eta, None);
        let p = parse_readout("[#9f 2.5MiB/0B CN:1 DL:1.1MiB]").unwrap();
        assert_eq!(p.total, None);
        assert_eq!(p.downloaded, Some(2.5 * MIB));
        assert_eq!(p.fraction(), None);
    }

    #[test]
    fn readout_with_global_prefix() {
        let p = parse_readout("[DL:20MiB][#7c0e 10MiB/20MiB(50%) CN:4 DL:20MiB ETA:1s]").unwrap();
        assert!((p.fraction().unwrap() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn ignores_other_lines() {
        for l in [
            " *** Download Progress Summary as of Sun Nov 29 06:47:43 2026 *** ",
            "===============================================================================",
            "-------------------------------------------------------------------------------",
            "[download] Destination: video.mp4",
            "[#abc]",
            "",
        ] {
            assert!(parse_readout(l).is_none(), "{l}");
        }
        assert_eq!(
            parse_file_line("FILE: /tmp/out//./big.mp4.part").as_deref(),
            Some("/tmp/out//./big.mp4.part")
        );
        assert_eq!(parse_file_line("FILES: x"), None);
    }

    #[test]
    fn sizes_and_durations() {
        assert_eq!(parse_size("0B"), Some(0.0));
        assert_eq!(parse_size("512B"), Some(512.0));
        assert_eq!(parse_size("1KiB"), Some(1024.0));
        assert_eq!(parse_size("abc"), None);
        assert_eq!(parse_size("5XiB"), None);
        assert_eq!(parse_duration("17s"), Some(17.0));
        assert_eq!(parse_duration("2m"), Some(120.0));
        assert_eq!(parse_duration("12"), None);
        assert_eq!(parse_duration(""), None);
    }
}
