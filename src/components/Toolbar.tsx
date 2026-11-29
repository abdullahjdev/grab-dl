import { Search, Trash2 } from "lucide-react";
import { cx } from "../lib/cx";
import { formatSpeed } from "../lib/format";
import { useApp } from "../store";
import s from "./App.module.css";
import { Button } from "./ui";
import { WindowControls } from "./WindowChrome";

interface Props {
  scrolled: boolean;
  query: string;
  onQuery: (q: string) => void;
}

export function Toolbar({ scrolled, query, onQuery }: Props) {
  const view = useApp((st) => st.view);
  const items = useApp((st) => st.items);
  const backend = useApp((st) => st.backend);

  const downloading = items.filter((i) => i.status === "downloading");
  const queued = items.filter((i) => i.status === "queued").length;
  const speed = downloading.reduce((a, i) => a + (i.speed ?? 0), 0);
  const done = items.filter((i) => i.status === "done");

  let subtitle: string;
  if (view === "downloads") {
    const parts: string[] = [];
    if (downloading.length) parts.push(`${downloading.length} downloading`);
    if (queued) parts.push(`${queued} waiting`);
    if (speed) parts.push(formatSpeed(speed));
    subtitle = parts.join(" · ") || "Nothing downloading";
  } else {
    subtitle = done.length === 1 ? "1 file" : `${done.length} files`;
  }

  return (
    <header className={cx(s.toolbar, scrolled && s.toolbarScrolled)} data-tauri-drag-region>
      <div className={s.toolbarTitle}>
        <h1>{view === "downloads" ? "Downloads" : "Completed"}</h1>
        <p>{subtitle}</p>
      </div>
      <div className={s.toolbarFill} data-tauri-drag-region />
      <div className={s.toolbarActions}>
        {view === "completed" && (
          <>
            <label className={s.search}>
              <Search size={14} />
              <input value={query} onChange={(e) => onQuery(e.target.value)} placeholder="Search" aria-label="Search completed downloads" />
            </label>
            {done.length > 0 && (
              <Button size="sm" variant="plain" icon={<Trash2 size={13} />} onClick={() => void backend?.clearDownloads(["done"])}>
                Clear List
              </Button>
            )}
          </>
        )}
      </div>
      <WindowControls />
    </header>
  );
}
