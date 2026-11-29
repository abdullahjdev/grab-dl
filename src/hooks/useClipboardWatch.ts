import { useEffect, useRef } from "react";
import { findMediaUrl } from "../lib/url";
import { useApp } from "../store";

/** When the window gains focus, offers a media link found on the clipboard (once per link). */
export function useClipboardWatch(enabled: boolean) {
  const backend = useApp((s) => s.backend);
  const setClipboardUrl = useApp((s) => s.setClipboardUrl);
  const seen = useRef<Set<string>>(new Set());

  useEffect(() => {
    if (!backend || !enabled) {
      setClipboardUrl(null);
      return;
    }
    let alive = true;
    const check = async () => {
      const text = await backend.readClipboard();
      if (!alive) return;
      const url = findMediaUrl(text);
      const { fetch } = useApp.getState();
      const current = fetch.state === "idle" ? null : fetch.url;
      if (url && url !== current && !seen.current.has(url)) setClipboardUrl(url);
    };
    const onFocus = () => void check();
    void check();
    window.addEventListener("focus", onFocus);
    return () => {
      alive = false;
      window.removeEventListener("focus", onFocus);
    };
  }, [backend, enabled, setClipboardUrl]);

  return {
    dismiss(url: string) {
      seen.current.add(url);
      if (useApp.getState().clipboardUrl === url) setClipboardUrl(null);
    },
  };
}
