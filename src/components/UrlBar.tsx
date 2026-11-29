import { AnimatePresence, motion } from "motion/react";
import { ArrowRight, ClipboardPaste, Link2, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useClipboardWatch } from "../hooks/useClipboardWatch";
import { hostOf } from "../lib/format";
import { findMediaUrl, isHttpUrl } from "../lib/url";
import { useApp } from "../store";
import { Button, IconButton } from "./ui";
import s from "./UrlBar.module.css";

function shortUrl(url: string): string {
  try {
    const u = new URL(url);
    const rest = `${u.pathname}${u.search}`;
    const tail = rest.length > 1 ? rest : "";
    return `${hostOf(url)}${tail.length > 32 ? `${tail.slice(0, 31)}…` : tail}`;
  } catch {
    return url;
  }
}

export function UrlBar() {
  const fetchState = useApp((st) => st.fetch);
  const fetchInfo = useApp((st) => st.fetchInfo);
  const clearPreview = useApp((st) => st.clearPreview);
  const backend = useApp((st) => st.backend);
  const toast = useApp((st) => st.toast);
  const clipboardUrl = useApp((st) => st.clipboardUrl);
  const watch = useApp((st) => st.settings?.watchClipboard ?? true);
  const { dismiss } = useClipboardWatch(watch);
  const [value, setValue] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);
  const loading = fetchState.state === "loading";

  // Keep the field in sync when a fetch starts from elsewhere (clipboard chip, shortcut).
  const activeUrl = fetchState.state === "idle" ? null : fetchState.url;
  const [lastUrl, setLastUrl] = useState<string | null>(null);
  if (activeUrl !== lastUrl) {
    setLastUrl(activeUrl);
    // A finished preview (download started / closed) clears the field for the next link.
    setValue(activeUrl ?? "");
  }

  const submit = (raw = value) => {
    const text = raw.trim();
    if (!text) return;
    const url = findMediaUrl(text) ?? (isHttpUrl(text) ? text : null);
    if (!url) {
      toast("That doesn't look like a link. Paste a full URL starting with https://", "error");
      return;
    }
    dismiss(url);
    setValue(url);
    void fetchInfo(url);
  };

  const pasteFromClipboard = async () => {
    const text = (await backend?.readClipboard()) ?? (await navigator.clipboard?.readText().catch(() => null));
    if (text) submit(text);
    else inputRef.current?.focus();
  };

  // ⌘V / Ctrl+V anywhere (outside text fields) pastes and fetches.
  useEffect(() => {
    const onPaste = (e: ClipboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA")) return;
      const text = e.clipboardData?.getData("text") ?? "";
      if (findMediaUrl(text) || isHttpUrl(text)) {
        e.preventDefault();
        submit(text);
      }
    };
    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  });

  const hasText = value.trim().length > 0;

  return (
    <div className={s.wrap}>
      <form
        className={s.bar}
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <Link2 size={19} className={s.icon} />
        <input
          ref={inputRef}
          className={s.input}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          placeholder="Paste a video or playlist link"
          spellCheck={false}
          autoCorrect="off"
          autoCapitalize="off"
          aria-label="Video link"
          onKeyDown={(e) => {
            if (e.key === "Escape") {
              setValue("");
              clearPreview();
            }
          }}
        />
        {hasText && !loading && (
          <IconButton
            label="Clear"
            round
            className={s.clear}
            onClick={() => {
              setValue("");
              clearPreview();
              inputRef.current?.focus();
            }}
          >
            <X size={15} />
          </IconButton>
        )}
        {hasText ? (
          <Button type="submit" variant="primary" className={s.go} loading={loading} icon={<ArrowRight size={15} strokeWidth={2.4} />}>
            {loading ? "Fetching" : "Fetch"}
          </Button>
        ) : (
          <Button variant="tinted" className={s.go} icon={<ClipboardPaste size={15} />} onClick={() => void pasteFromClipboard()}>
            Paste
          </Button>
        )}
      </form>

      <AnimatePresence>
        {clipboardUrl && clipboardUrl !== activeUrl && (
          <motion.div
            className={s.chipRow}
            initial={{ opacity: 0, y: -6, height: 0 }}
            animate={{ opacity: 1, y: 0, height: "auto" }}
            exit={{ opacity: 0, y: -6, height: 0 }}
            transition={{ type: "spring", stiffness: 500, damping: 40 }}
          >
            <button className={s.chip} onClick={() => submit(clipboardUrl)}>
              <ClipboardPaste size={14} />
              Paste link from clipboard
              <span className={s.chipUrl}>
                {shortUrl(clipboardUrl)}
              </span>
              <span
                className={s.chipClose}
                role="button"
                aria-label="Dismiss"
                onClick={(e) => {
                  e.stopPropagation();
                  dismiss(clipboardUrl);
                }}
              >
                <X size={12} strokeWidth={2.6} />
              </span>
            </button>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
