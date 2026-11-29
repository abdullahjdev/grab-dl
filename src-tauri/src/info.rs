//! Converts yt-dlp's `-J` JSON into the compact structures the UI needs.

use serde::Serialize;
use serde_json::Value;

const TIERS: [u32; 5] = [2160, 1440, 1080, 720, 480];

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QualityOption {
    /// "best" or a height like "1080".
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_estimate: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    pub id: String,
    pub url: String,
    pub title: String,
    pub channel: Option<String>,
    pub duration: Option<f64>,
    pub view_count: Option<u64>,
    pub thumbnail: Option<String>,
    pub upload_date: Option<String>,
    pub extractor: Option<String>,
    pub is_live: bool,
    pub has_subtitles: bool,
    pub qualities: Vec<QualityOption>,
    /// Size estimate of the best audio-only stream.
    pub audio_size_estimate: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub channel: Option<String>,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
    pub index: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistInfo {
    pub id: String,
    pub url: String,
    pub title: String,
    pub channel: Option<String>,
    pub thumbnail: Option<String>,
    pub entry_count: u32,
    pub entries: Vec<PlaylistEntry>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MediaInfo {
    Video(VideoInfo),
    Playlist(PlaylistInfo),
}

fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
}

fn f(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

fn u(v: &Value, key: &str) -> Option<u64> {
    v.get(key)
        .and_then(|x| x.as_u64().or_else(|| x.as_f64().map(|f| f as u64)))
}

fn channel(v: &Value) -> Option<String> {
    s(v, "channel")
        .or_else(|| s(v, "uploader"))
        .or_else(|| s(v, "creator"))
}

/// Picks a reasonably sized thumbnail (not the 4K one) from `thumbnails`, else `thumbnail`.
fn thumbnail(v: &Value) -> Option<String> {
    if let Some(list) = v.get("thumbnails").and_then(Value::as_array) {
        let with_url: Vec<&Value> = list.iter().filter(|t| s(t, "url").is_some()).collect();
        let sized = with_url
            .iter()
            .filter(|t| u(t, "width").is_some_and(|w| (320..=1280).contains(&w)))
            .max_by_key(|t| u(t, "width").unwrap_or(0));
        if let Some(t) = sized.or(with_url.last()) {
            return s(t, "url");
        }
    }
    s(v, "thumbnail")
}

fn format_size(fmt: &Value, duration: Option<f64>) -> Option<f64> {
    f(fmt, "filesize")
        .or_else(|| f(fmt, "filesize_approx"))
        .or_else(|| {
            let tbr = f(fmt, "tbr")?;
            Some(tbr * 1000.0 / 8.0 * duration?)
        })
}

fn is_none_codec(fmt: &Value, key: &str) -> bool {
    fmt.get(key).and_then(Value::as_str) == Some("none")
}

/// Height a format "counts as" — wide cinema formats (e.g. 1920x800) count as 1080p.
fn effective_height(fmt: &Value) -> Option<u32> {
    let h = u(fmt, "height")? as f64;
    let w = u(fmt, "width")
        .map(|w| w as f64 * 9.0 / 16.0)
        .unwrap_or(0.0);
    Some(h.max(w).round() as u32)
}

/// A tier is offered when a stream of roughly that size exists.
fn tier_matches(height: u32, tier: u32) -> bool {
    let h = height as f64;
    let t = tier as f64;
    h >= t * 0.95 && h <= t * 1.05
}

pub fn parse_video(v: &Value) -> VideoInfo {
    let duration = f(v, "duration");
    let formats: Vec<&Value> = v
        .get("formats")
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default();

    let videos: Vec<(&Value, u32)> = formats
        .iter()
        .filter(|fm| !is_none_codec(fm, "vcodec"))
        .filter_map(|fm| effective_height(fm).map(|h| (*fm, h)))
        .collect();
    let best_audio = formats
        .iter()
        .filter(|fm| is_none_codec(fm, "vcodec") && !is_none_codec(fm, "acodec"))
        .filter_map(|fm| format_size(fm, duration).map(|sz| (f(fm, "abr").unwrap_or(0.0), sz)))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, sz)| sz);

    let best_video_size = |max_h: Option<u32>| -> Option<u64> {
        let (fm, _) = videos
            .iter()
            .filter(|(_, h)| max_h.is_none_or(|m| *h <= m + m / 20))
            .max_by(|a, b| {
                a.1.cmp(&b.1).then(
                    f(a.0, "tbr")
                        .unwrap_or(0.0)
                        .total_cmp(&f(b.0, "tbr").unwrap_or(0.0)),
                )
            })?;
        let video = format_size(fm, duration)?;
        let audio = if is_none_codec(fm, "acodec") {
            best_audio.unwrap_or(0.0)
        } else {
            0.0
        };
        Some((video + audio) as u64)
    };

    let max_height = videos.iter().map(|(_, h)| *h).max();
    let mut qualities = vec![QualityOption {
        id: "best".into(),
        label: match max_height {
            Some(h) => format!("Best ({})", height_label(h)),
            None => "Best".into(),
        },
        size_estimate: best_video_size(None),
    }];
    for tier in TIERS {
        if videos.iter().any(|(_, h)| tier_matches(*h, tier)) {
            qualities.push(QualityOption {
                id: tier.to_string(),
                label: height_label(tier),
                size_estimate: best_video_size(Some(tier)),
            });
        }
    }

    let has_subtitles = v
        .get("subtitles")
        .and_then(Value::as_object)
        .is_some_and(|o| !o.is_empty());

    VideoInfo {
        id: s(v, "id").unwrap_or_default(),
        url: s(v, "webpage_url")
            .or_else(|| s(v, "original_url"))
            .or_else(|| s(v, "url"))
            .unwrap_or_default(),
        title: s(v, "title")
            .or_else(|| s(v, "fulltitle"))
            .unwrap_or_else(|| "Untitled".into()),
        channel: channel(v),
        duration,
        view_count: u(v, "view_count"),
        thumbnail: thumbnail(v),
        upload_date: s(v, "upload_date"),
        extractor: s(v, "extractor_key").or_else(|| s(v, "extractor")),
        is_live: v.get("is_live").and_then(Value::as_bool).unwrap_or(false),
        has_subtitles,
        qualities,
        audio_size_estimate: best_audio.map(|a| a as u64),
    }
}

fn height_label(h: u32) -> String {
    match h {
        h if h >= 2052 => "4K".into(),
        h if h >= 1368 => "1440p".into(),
        h if h >= 1026 => "1080p".into(),
        h if h >= 684 => "720p".into(),
        h if h >= 456 => "480p".into(),
        h => format!("{h}p"),
    }
}

pub fn parse_playlist(v: &Value) -> PlaylistInfo {
    let entries: Vec<PlaylistEntry> = v
        .get("entries")
        .and_then(Value::as_array)
        .map(|a| a.as_slice())
        .unwrap_or_default()
        .iter()
        .filter(|e| !e.is_null())
        .enumerate()
        .filter_map(|(i, e)| {
            let url = s(e, "webpage_url")
                .or_else(|| s(e, "url"))
                .or_else(|| s(e, "original_url"))?;
            Some(PlaylistEntry {
                id: s(e, "id").unwrap_or_else(|| format!("entry-{i}")),
                url,
                title: s(e, "title").unwrap_or_else(|| format!("Item {}", i + 1)),
                channel: channel(e).or_else(|| channel(v)),
                duration: f(e, "duration"),
                thumbnail: thumbnail(e),
                index: (i + 1) as u32,
            })
        })
        .collect();
    PlaylistInfo {
        id: s(v, "id").unwrap_or_default(),
        url: s(v, "webpage_url")
            .or_else(|| s(v, "original_url"))
            .unwrap_or_default(),
        title: s(v, "title").unwrap_or_else(|| "Playlist".into()),
        channel: channel(v),
        thumbnail: thumbnail(v).or_else(|| entries.first().and_then(|e| e.thumbnail.clone())),
        entry_count: u(v, "playlist_count")
            .map(|c| c as u32)
            .unwrap_or(entries.len() as u32),
        entries,
    }
}

pub fn parse_media(v: &Value) -> MediaInfo {
    let kind = v.get("_type").and_then(Value::as_str);
    if matches!(kind, Some("playlist") | Some("multi_video")) && v.get("entries").is_some() {
        MediaInfo::Playlist(parse_playlist(v))
    } else {
        MediaInfo::Video(parse_video(v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn video_with_formats() {
        let v = json!({
            "id": "abc", "title": "A video", "channel": "Chan", "duration": 100.0,
            "view_count": 12345, "webpage_url": "https://example.com/watch?v=abc",
            "thumbnails": [
                {"url": "https://i/small.jpg", "width": 120},
                {"url": "https://i/medium.jpg", "width": 640},
                {"url": "https://i/huge.jpg", "width": 3840}
            ],
            "subtitles": {"en": []},
            "formats": [
                {"format_id": "140", "vcodec": "none", "acodec": "mp4a", "abr": 128.0, "filesize": 1_000_000},
                {"format_id": "251", "vcodec": "none", "acodec": "opus", "abr": 160.0, "filesize": 1_200_000},
                {"format_id": "137", "vcodec": "avc1", "acodec": "none", "height": 1080, "width": 1920, "filesize": 50_000_000},
                {"format_id": "136", "vcodec": "avc1", "acodec": "none", "height": 720, "width": 1280, "filesize_approx": 20_000_000},
                {"format_id": "18", "vcodec": "avc1", "acodec": "mp4a", "height": 360, "width": 640, "tbr": 500.0}
            ]
        });
        let info = parse_video(&v);
        assert_eq!(info.title, "A video");
        assert_eq!(info.channel.as_deref(), Some("Chan"));
        assert_eq!(info.thumbnail.as_deref(), Some("https://i/medium.jpg"));
        assert!(info.has_subtitles);
        let ids: Vec<&str> = info.qualities.iter().map(|q| q.id.as_str()).collect();
        assert_eq!(ids, vec!["best", "1080", "720"]);
        assert_eq!(info.qualities[0].label, "Best (1080p)");
        // 1080 video + best (opus) audio
        assert_eq!(info.qualities[1].size_estimate, Some(51_200_000));
        assert_eq!(info.qualities[2].size_estimate, Some(21_200_000));
        assert_eq!(info.audio_size_estimate, Some(1_200_000));
    }

    #[test]
    fn widescreen_counts_as_its_width_tier() {
        let v = json!({"id": "w", "title": "Movie", "formats": [
            {"vcodec": "vp9", "acodec": "none", "width": 3840, "height": 1600},
            {"vcodec": "vp9", "acodec": "none", "width": 1920, "height": 800},
            {"vcodec": "vp9", "acodec": "none", "width": 640, "height": 266}
        ]});
        let q = parse_video(&v).qualities;
        let ids: Vec<&str> = q.iter().map(|q| q.id.as_str()).collect();
        assert_eq!(ids, vec!["best", "2160", "1080"]);
        assert_eq!(q[0].label, "Best (4K)");
    }

    #[test]
    fn flat_playlist() {
        let v = json!({
            "_type": "playlist", "id": "PL1", "title": "Mix", "uploader": "Someone",
            "playlist_count": 3,
            "entries": [
                {"id": "a", "url": "https://example.com/watch?v=a", "title": "First", "duration": 61.0,
                 "thumbnails": [{"url": "https://i/a.jpg", "width": 336}]},
                null,
                {"id": "b", "url": "https://example.com/watch?v=b"},
                {"id": "c", "title": "No url"}
            ]
        });
        match parse_media(&v) {
            MediaInfo::Playlist(p) => {
                assert_eq!(p.entry_count, 3);
                assert_eq!(p.entries.len(), 2);
                assert_eq!(p.entries[0].thumbnail.as_deref(), Some("https://i/a.jpg"));
                assert_eq!(p.entries[0].channel.as_deref(), Some("Someone"));
                assert_eq!(p.entries[1].title, "Item 2");
                assert_eq!(p.thumbnail.as_deref(), Some("https://i/a.jpg"));
            }
            _ => panic!("expected playlist"),
        }
    }

    #[test]
    fn serializes_with_kind_tag() {
        let v = json!({"id": "x", "title": "T"});
        let out = serde_json::to_value(parse_media(&v)).unwrap();
        assert_eq!(out["kind"], "video");
        assert_eq!(out["qualities"][0]["id"], "best");
    }
}
