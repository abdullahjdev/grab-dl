import { CircleArrowDown, CircleCheck, FolderOpen, Settings2 } from "lucide-react";
import { cx } from "../lib/cx";
import { useApp, type View } from "../store";
import s from "./App.module.css";
import { FakeTrafficLights } from "./WindowChrome";

export function Sidebar() {
  const view = useApp((st) => st.view);
  const setView = useApp((st) => st.setView);
  const items = useApp((st) => st.items);
  const backend = useApp((st) => st.backend);
  const platform = useApp((st) => st.app?.platform);
  const openSettings = useApp((st) => st.openSettings);
  const isMac = platform === "macos";

  const active = items.filter((i) => i.status === "queued" || i.status === "downloading" || i.status === "processing").length;
  const downloads = items.filter((i) => i.status !== "done").length;
  const completed = items.length - downloads;

  const nav: { id: View; label: string; icon: typeof CircleArrowDown; count: number; highlight: boolean }[] = [
    { id: "downloads", label: "Downloads", icon: CircleArrowDown, count: active || downloads, highlight: active > 0 },
    { id: "completed", label: "Completed", icon: CircleCheck, count: completed, highlight: false },
  ];

  return (
    <aside className={s.sidebar}>
      <div className={s.sidebarTop} data-tauri-drag-region>
        {platform === "macos" ? (
          backend?.isMock ? <FakeTrafficLights /> : null
        ) : (
          <div className={s.brand} data-tauri-drag-region>
            <img src="/icon.svg" alt="" draggable={false} />
            Grab
          </div>
        )}
      </div>

      <div className={s.sectionLabel}>Library</div>
      <nav aria-label="Library">
        {nav.map(({ id, label, icon: Icon, count, highlight }) => (
          <button
            key={id}
            className={cx(s.navItem, view === id && s.navItemActive)}
            aria-current={view === id ? "page" : undefined}
            onClick={() => setView(id)}
          >
            <Icon size={17} strokeWidth={2} />
            <span className={s.navLabel}>{label}</span>
            {count > 0 && <span className={cx(s.navCount, highlight && s.navCountActive)}>{count}</span>}
          </button>
        ))}
      </nav>

      <div className={s.sectionLabel}>Locations</div>
      <button className={s.navItem} onClick={() => void backend?.openDownloadDir()}>
        <FolderOpen size={17} strokeWidth={2} />
        <span className={s.navLabel}>Download Folder</span>
      </button>

      <div className={s.sidebarSpacer} />

      <ToolStatusCard />

      <button className={s.navItem} onClick={() => openSettings()}>
        <Settings2 size={17} strokeWidth={2} />
        <span className={s.navLabel}>Settings</span>
        <span className={s.shortcut}>{isMac ? "⌘," : "Ctrl+,"}</span>
      </button>
    </aside>
  );
}

function ToolStatusCard() {
  const tools = useApp((st) => st.tools);
  const progress = useApp((st) => st.toolProgress);
  const openSettings = useApp((st) => st.openSettings);
  if (!tools) return null;
  const rows = [
    { name: "yt-dlp", info: tools.ytdlp, busy: !!progress.ytdlp },
    { name: "ffmpeg", info: tools.ffmpeg, busy: !!progress.ffmpeg },
    { name: "aria2", info: tools.aria2, busy: false },
  ];
  return (
    <button
      className={s.toolCard}
      style={{ border: "none", textAlign: "left" }}
      onClick={() => openSettings("tools")}
      aria-label="Tool status"
    >
      {rows.map((r) => (
        <div className={s.toolRow} key={r.name}>
          <span className={cx(s.dot, r.busy ? s.dotBusy : !r.info.found && s.dotWarn)} />
          <b>{r.name}</b>
          <span>{r.busy ? "Installing…" : r.info.found ? (r.info.version?.replace(/^nightly /, "") ?? "Ready") : "Not installed"}</span>
        </div>
      ))}
    </button>
  );
}
