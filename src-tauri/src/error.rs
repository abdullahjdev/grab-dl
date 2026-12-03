//! Errors returned to the frontend, and translation of raw yt-dlp output into
//! friendly, actionable messages.

use serde::{Deserialize, Serialize};

/// Suggested action the UI can offer next to an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Hint {
    UpdateYtdlp,
    InstallFfmpeg,
    InstallYtdlp,
    InstallPhantomjs,
    Retry,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorInfo {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<Hint>,
    /// The raw error text, shown in a "Details" disclosure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ErrorInfo {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            hint: None,
            detail: None,
        }
    }

    pub fn with_hint(mut self, hint: Hint) -> Self {
        self.hint = Some(hint);
        self
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        let d = detail.into();
        if !d.trim().is_empty() {
            self.detail = Some(d);
        }
        self
    }
}

impl std::fmt::Display for ErrorInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ErrorInfo {}

impl From<std::io::Error> for ErrorInfo {
    fn from(e: std::io::Error) -> Self {
        ErrorInfo::new(format!("File system error: {e}"))
    }
}

impl From<reqwest::Error> for ErrorInfo {
    fn from(e: reqwest::Error) -> Self {
        ErrorInfo::new("Couldn't reach the server. Check your internet connection and try again.")
            .with_hint(Hint::Retry)
            .with_detail(e.to_string())
    }
}

impl From<serde_json::Error> for ErrorInfo {
    fn from(e: serde_json::Error) -> Self {
        ErrorInfo::new("Received data Grab couldn't understand.").with_detail(e.to_string())
    }
}

pub type AppResult<T> = Result<T, ErrorInfo>;

/// Extracts the meaningful error lines (`ERROR: ...`) from yt-dlp stderr.
pub fn error_lines(output: &str) -> Vec<&str> {
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("ERROR:"))
        .collect();
    lines
}

/// Turns yt-dlp's stderr into a friendly message with an optional suggested action.
pub fn classify(output: &str) -> ErrorInfo {
    let errors = error_lines(output);
    let primary = errors
        .last()
        .copied()
        .or_else(|| output.lines().map(str::trim).rfind(|l| !l.is_empty()))
        .unwrap_or("");
    let detail = if errors.is_empty() {
        output.trim().to_string()
    } else {
        errors.join("\n")
    };
    let lower = primary.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));

    let info = if output.to_lowercase().contains("phantomjs not found") {
        crate::phantomjs::missing_error()
    } else if has(&["private video", "this video is private"]) {
        ErrorInfo::new("This video is private.")
    } else if has(&[
        "sign in to confirm your age",
        "age-restricted",
        "age restricted",
        "inappropriate for some users",
    ]) {
        ErrorInfo::new("This video is age-restricted and needs a signed-in account.")
    } else if has(&["not a bot", "sign in to confirm you"]) {
        ErrorInfo::new(
            "The site wants to confirm you're not a bot. Wait a bit, then retry or update yt-dlp.",
        )
        .with_hint(Hint::UpdateYtdlp)
    } else if has(&["members-only", "join this channel", "members only"]) {
        ErrorInfo::new("This video is only available to channel members.")
    } else if has(&[
        "premieres in",
        "live event will begin",
        "this live event",
        "is upcoming",
    ]) {
        ErrorInfo::new("This video hasn't started yet. Try again once it's live or published.")
    } else if has(&[
        "not available in your country",
        "geo restrict",
        "geo-restrict",
        "blocked it in your country",
    ]) {
        ErrorInfo::new("This video isn't available in your region.")
    } else if has(&[
        "copyright",
        "account associated with this video has been terminated",
        "removed by the uploader",
    ]) {
        ErrorInfo::new("This video has been removed.")
    } else if has(&[
        "video unavailable",
        "this video is unavailable",
        "does not exist",
        "http error 404",
    ]) {
        ErrorInfo::new("This video is unavailable. It may have been removed or the link is wrong.")
    } else if has(&["unsupported url"]) {
        ErrorInfo::new("This website isn't supported, or the link doesn't point to a video.")
    } else if has(&["is not a valid url"]) {
        ErrorInfo::new("That doesn't look like a valid link.")
    } else if has(&[
        "ffmpeg is not installed",
        "phantomjs not found",
        "ffprobe and ffmpeg not found",
        "ffmpeg not found",
        "you have requested merging",
    ]) {
        ErrorInfo::new("This download needs ffmpeg, which isn't installed yet.")
            .with_hint(Hint::InstallFfmpeg)
    } else if has(&[
        "requested format is not available",
        "no video formats found",
    ]) {
        ErrorInfo::new("The selected quality isn't available for this video. Try another one.")
    } else if has(&["http error 403", "forbidden"]) {
        ErrorInfo::new("The server refused the download (403). Updating yt-dlp usually fixes this.")
            .with_hint(Hint::UpdateYtdlp)
    } else if has(&["http error 429", "too many requests"]) {
        ErrorInfo::new("The site is rate-limiting requests. Wait a few minutes and retry.")
            .with_hint(Hint::Retry)
    } else if has(&[
        "unable to extract",
        "nsig extraction failed",
        "signature extraction failed",
        "please report this issue",
        "unable to download api page",
        "confirm you are on the latest version",
    ]) {
        ErrorInfo::new("yt-dlp couldn't read this page. The site probably changed; update yt-dlp.")
            .with_hint(Hint::UpdateYtdlp)
    } else if has(&[
        "getaddrinfo failed",
        "name or service not known",
        "nodename nor servname",
        "temporary failure in name resolution",
        "network is unreachable",
        "timed out",
        "connection reset",
        "connection refused",
        "unable to download webpage",
        "failed to resolve",
    ]) {
        ErrorInfo::new("Network problem. Check your connection and retry.").with_hint(Hint::Retry)
    } else if has(&["no space left on device", "disk full"]) {
        ErrorInfo::new("Your disk is full. Free up some space and retry.").with_hint(Hint::Retry)
    } else if has(&["permission denied", "access is denied"]) {
        ErrorInfo::new(
            "Grab can't write to the download folder. Choose another folder in Settings.",
        )
    } else {
        let msg = primary.trim_start_matches("ERROR:").trim();
        let msg = strip_extractor_prefix(msg);
        if msg.is_empty() {
            ErrorInfo::new("Something went wrong.").with_hint(Hint::Retry)
        } else {
            ErrorInfo::new(capitalize(msg)).with_hint(Hint::Retry)
        }
    };
    info.with_detail(detail)
}

/// True when the failure is about the video itself (private, removed, unsupported, …)
/// rather than about transferring it, so retrying with another downloader won't help.
pub fn is_content_error(output: &str) -> bool {
    let lower = output.to_lowercase();
    [
        "private video",
        "this video is private",
        "sign in to confirm your age",
        "age-restricted",
        "members-only",
        "join this channel",
        "premieres in",
        "live event will begin",
        "not available in your country",
        "geo restrict",
        "video unavailable",
        "this video is unavailable",
        "has been removed",
        "account associated with this video has been terminated",
        "unsupported url",
        "is not a valid url",
        "requested format is not available",
        "no space left on device",
        "permission denied",
        "ffmpeg is not installed",
        "phantomjs not found",
    ]
    .iter()
    .any(|n| lower.contains(n))
}

/// `[youtube] abc123: Message` → `Message`
fn strip_extractor_prefix(msg: &str) -> &str {
    if msg.starts_with('[') {
        if let Some(end) = msg.find("] ") {
            let rest = &msg[end + 2..];
            if let Some(colon) = rest.find(": ") {
                if !rest[..colon].contains(' ') {
                    return &rest[colon + 2..];
                }
            }
            return rest;
        }
    }
    msg
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_video() {
        let e = classify("WARNING: x\nERROR: [youtube] abc: Private video. Sign in if you've been granted access");
        assert_eq!(e.message, "This video is private.");
        assert_eq!(e.hint, None);
        assert!(e.detail.unwrap().contains("Private video"));
    }

    #[test]
    fn suggests_update_when_extractor_breaks() {
        let e =
            classify("ERROR: [youtube] abc: nsig extraction failed: Some formats may be missing");
        assert_eq!(e.hint, Some(Hint::UpdateYtdlp));
        let e = classify("ERROR: unable to download video data: HTTP Error 403: Forbidden");
        assert_eq!(e.hint, Some(Hint::UpdateYtdlp));
    }

    #[test]
    fn ffmpeg_missing() {
        let e = classify(
            "ERROR: You have requested merging of multiple formats but ffmpeg is not installed.",
        );
        assert_eq!(e.hint, Some(Hint::InstallFfmpeg));
    }

    #[test]
    fn unsupported_and_unavailable() {
        assert!(classify("ERROR: Unsupported URL: https://example.com")
            .message
            .contains("isn't supported"));
        assert!(classify("ERROR: [youtube] xyz: Video unavailable")
            .message
            .contains("unavailable"));
        assert!(classify("ERROR: [Errno -2] Name or service not known")
            .message
            .starts_with("Network"));
    }

    #[test]
    fn phantomjs_missing_offers_install() {
        let raw = "ERROR: [SomeSite] abc123: PhantomJS not found, Please download it from https://phantomjs.org/download.html";
        let e = classify(raw);
        assert_eq!(e.hint, Some(Hint::InstallPhantomjs));
        assert!(e.message.contains("PhantomJS"));
        // The site name from the raw error stays out of the friendly message.
        assert!(!e.message.contains("SomeSite"));
        assert!(e.detail.unwrap().contains("PhantomJS not found"));
        // Also when the line isn't the last one.
        let e = classify(&format!("{raw}\nERROR: something else"));
        assert_eq!(e.hint, Some(Hint::InstallPhantomjs));
    }

    #[test]
    fn unknown_error_is_cleaned_up() {
        let e = classify("ERROR: [vimeo] 12345: something odd happened");
        assert_eq!(e.message, "Something odd happened");
        assert_eq!(e.hint, Some(Hint::Retry));
    }

    #[test]
    fn uses_last_line_without_error_prefix() {
        let e = classify("Traceback...\nKeyError: 'foo'\n");
        assert_eq!(e.message, "KeyError: 'foo'");
        assert!(classify("").message.contains("Something went wrong"));
    }
}
