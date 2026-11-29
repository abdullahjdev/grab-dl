/** Returns the first http(s) URL in `text` that looks like it points at media, or null. */
export function findMediaUrl(text: string | null | undefined): string | null {
  if (!text) return null;
  const trimmed = text.trim();
  if (trimmed.length > 2048) return null;
  const match = trimmed.match(/https?:\/\/[^\s<>"']+/i);
  if (!match) return null;
  let url: URL;
  try {
    url = new URL(match[0]);
  } catch {
    return null;
  }
  const host = url.hostname.replace(/^(www|m|music)\./, "");
  if (KNOWN_HOSTS.some((h) => host === h || host.endsWith(`.${h}`))) return url.toString();
  // Unknown sites: accept links that look like a media page rather than a homepage.
  if (url.pathname.length > 1 && /\/(watch|video|videos|v|embed|clip|clips|reel|reels|status|track|playlist|shorts)\b/i.test(url.pathname)) {
    return url.toString();
  }
  return null;
}

/** True when a link points at a single video that also belongs to a playlist. */
export function hasPlaylistParam(url: string): boolean {
  try {
    const u = new URL(url);
    return u.searchParams.has("list") && (u.searchParams.has("v") || u.pathname.startsWith("/watch"));
  } catch {
    return false;
  }
}

export function isHttpUrl(text: string): boolean {
  try {
    const u = new URL(text.trim());
    return u.protocol === "http:" || u.protocol === "https:";
  } catch {
    return false;
  }
}

const KNOWN_HOSTS = [
  "youtube.com",
  "youtu.be",
  "vimeo.com",
  "soundcloud.com",
  "twitch.tv",
  "dailymotion.com",
  "x.com",
  "twitter.com",
  "tiktok.com",
  "instagram.com",
  "facebook.com",
  "reddit.com",
  "bandcamp.com",
  "bilibili.com",
  "archive.org",
  "ted.com",
  "streamable.com",
  "mixcloud.com",
  "nicovideo.jp",
  "rumble.com",
  "odysee.com",
  "kick.com",
];
