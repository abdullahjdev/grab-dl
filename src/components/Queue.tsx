import { AnimatePresence, motion } from "motion/react";
import {
  Check,
  CirclePause,
  Clock3,
  FolderSearch,
  Inbox,
  Play,
  RotateCw,
  SearchX,
  Trash2,
  X,
  Zap,
} from "lucide-react";
import { useMemo, type ReactNode } from "react";
import { cx } from "../lib/cx";
import { formatBytes, formatEta, formatRelativeDay, formatSpeed, formatTime } from "../lib/format";
import type { DownloadOptions, QueueItem, Status } from "../lib/types";
import { DEVELOPER_HANDLE, DEVELOPER_URL } from "../config";
import { useApp } from "../store";
import { EmptyIllustration } from "./EmptyIllustration";
import { Badge, Button, IconButton, Kbd, ProgressBar, Thumb } from "./ui";
import s from "./Queue.module.css";

const ACTIVE: Status[] = ["downloading", "processing", "queued"];
const RETRY_STAGE = "Retrying without Turbo";

function startOfToday() {
  const d = new Date();
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
}

export function formatSummary(o: DownloadOptions): string {
  if (o.mode === "audio") return o.audioFormat === "best" ? "Audio" : `${o.audioFormat.toUpperCase()} audio`;
  const q = o.quality === "best" ? "Best" : o.quality === "2160" ? "4K" : `${o.quality}p`;
  return `${o.container.toUpperCase()} · ${q}`;
}

export function DownloadsView() {
  const items = useApp((st) => st.items);
  const fetchState = useApp((st) => st.fetch.state);
  const backend = useApp((st) => st.backend);
  const setView = useApp((st) => st.setView);

  const { active, stopped, finished, finishedTotal } = useMemo(() => {
    const today = startOfToday();
    const rank = (i: QueueItem) => (i.status === "queued" ? 1 : 0);
    const active = items.filter((i) => ACTIVE.includes(i.status)).sort((a, b) => rank(a) - rank(b) || a.createdAt - b.createdAt);
    const stopped = items
      .filter((i) => i.status === "error" || i.status === "canceled")
      .sort((a, b) => (b.finishedAt ?? 0) - (a.finishedAt ?? 0));
    const doneToday = items
      .filter((i) => i.status === "done" && (i.finishedAt ?? 0) >= today)
      .sort((a, b) => (b.finishedAt ?? 0) - (a.finishedAt ?? 0));
    return { active, stopped, finished: doneToday.slice(0, 5), finishedTotal: doneToday.length };
  }, [items]);

  if (!active.length && !stopped.length && !finished.length) {
    return fetchState === "idle" ? <EmptyState /> : null;
  }

  return (
    <>
      <Section title="In Progress" count={active.length} items={active} />
      <Section
        title="Stopped"
        count={stopped.length}
        items={stopped}
        action={
          <Button size="sm" variant="plain" onClick={() => void backend?.clearDownloads(["error", "canceled"])}>
            Clear
          </Button>
        }
      />
      <Section
        title="Finished Today"
        count={finishedTotal}
        items={finished}
        action={
          finishedTotal > 0 ? (
            <Button size="sm" variant="plain" onClick={() => setView("completed")}>
              Show All
            </Button>
          ) : null
        }
      />
    </>
  );
}

export function CompletedView({ query }: { query: string }) {
  const items = useApp((st) => st.items);
  const groups = useMemo(() => {
    const q = query.trim().toLowerCase();
    const done = items
      .filter((i) => i.status === "done")
      .filter((i) => !q || i.title.toLowerCase().includes(q) || (i.channel ?? "").toLowerCase().includes(q))
      .sort((a, b) => (b.finishedAt ?? 0) - (a.finishedAt ?? 0));
    const map = new Map<string, QueueItem[]>();
    for (const it of done) {
      const key = formatRelativeDay(it.finishedAt ?? it.createdAt);
      map.set(key, [...(map.get(key) ?? []), it]);
    }
    return [...map.entries()];
  }, [items, query]);

  if (!groups.length) {
    return query ? (
      <div className={s.smallEmpty}>
        <SearchX size={36} strokeWidth={1.5} />
        <b>No results for “{query}”</b>
        <span>Try a different title or channel name.</span>
      </div>
    ) : (
      <div className={s.smallEmpty}>
        <Inbox size={40} strokeWidth={1.4} />
        <b>No finished downloads yet</b>
        <span>Everything you download shows up here.</span>
      </div>
    );
  }
  return (
    <>
      {groups.map(([day, list]) => (
        <Section key={day} title={day} count={list.length} items={list} />
      ))}
    </>
  );
}

function Section({ title, count, items, action }: { title: string; count: number; items: QueueItem[]; action?: ReactNode }) {
  if (!items.length) return null;
  return (
    <motion.section className={s.section} layout="position" transition={{ type: "spring", stiffness: 500, damping: 42 }}>
      <div className={s.sectionHead}>
        <h3>{title}</h3>
        <span>{count}</span>
        {action && <div className={s.sectionAction}>{action}</div>}
      </div>
      <div className={s.group}>
        <AnimatePresence initial={false}>
          {items.map((it) => (
            <motion.div
              key={it.id}
              layout="position"
              initial={{ opacity: 0, height: 0 }}
              animate={{ opacity: 1, height: "auto" }}
              exit={{ opacity: 0, height: 0 }}
              transition={{ type: "spring", stiffness: 500, damping: 42 }}
              style={{ overflow: "hidden" }}
            >
              <Row item={it} />
            </motion.div>
          ))}
        </AnimatePresence>
      </div>
    </motion.section>
  );
}

function Row({ item }: { item: QueueItem }) {
  const backend = useApp((st) => st.backend);
  const installTool = useApp((st) => st.installTool);
  const installingPhantomjs = useApp((st) => !!st.toolProgress.phantomjs);
  const toast = useApp((st) => st.toast);
  const updateYtdlp = async () => {
    if (!backend) return;
    try {
      const r = await backend.updateYtdlp();
      toast(r.message, "success");
      await backend.retryDownload(item.id);
    } catch (e) {
      toast((e as { message?: string }).message ?? "Update failed", "error");
    }
  };
  const run = (fn: () => Promise<void>) => () => void fn().catch((e: { message?: string }) => toast(e.message ?? "Something went wrong", "error"));

  const { status } = item;
  const dim = status === "canceled" || status === "error";

  return (
    <div className={s.row} onDoubleClick={status === "done" ? run(() => backend!.openDownload(item.id)) : undefined}>
      <div className={cx(s.thumbWrap, dim && s.dim)}>
        <Thumb src={item.thumbnail} width={112} radius={7} />
        {status === "queued" && (
          <div className={s.thumbOverlay}>
            <Clock3 size={20} />
          </div>
        )}
        {status === "done" && (
          <span className={s.thumbDone}>
            <Check size={12} strokeWidth={3.5} />
          </span>
        )}
      </div>

      <div className={s.body}>
        <div className={cx(s.title, dim && s.titleDim)} title={item.title}>
          {item.title}
        </div>
        <StatusLine item={item} />
        {(status === "downloading" || status === "processing" || status === "queued") && (
          <ProgressBar
            className={s.bar}
            value={item.progress}
            indeterminate={status === "processing" || (status === "downloading" && item.stage === "Starting")}
            tone={status === "queued" ? "paused" : "accent"}
          />
        )}
      </div>

      <div className={s.actions}>
        {status === "error" && item.error?.hint === "installPhantomjs" && (
          <Button
            size="sm"
            variant="tinted"
            loading={installingPhantomjs}
            onClick={async () => {
              if (await installTool("phantomjs")) await backend?.retryDownload(item.id);
            }}
          >
            Install PhantomJS
          </Button>
        )}
        {status === "error" && item.error?.hint === "updateYtdlp" && (
          <Button size="sm" variant="tinted" onClick={() => void updateYtdlp()}>
            Update yt-dlp
          </Button>
        )}
        {(status === "error" || status === "canceled") && (
          <IconButton label="Retry" className={s.actionPrimary} onClick={run(() => backend!.retryDownload(item.id))}>
            <RotateCw size={16} />
          </IconButton>
        )}
        {status === "done" && (
          <>
            <IconButton label="Open" className={s.actionPrimary} onClick={run(() => backend!.openDownload(item.id))}>
              <Play size={16} />
            </IconButton>
            <IconButton label="Show in folder" onClick={run(() => backend!.revealDownload(item.id))}>
              <FolderSearch size={16} />
            </IconButton>
          </>
        )}
        {ACTIVE.includes(status) ? (
          <IconButton label="Cancel" onClick={run(() => backend!.cancelDownload(item.id))}>
            <X size={17} />
          </IconButton>
        ) : (
          <IconButton label="Remove from list" onClick={run(() => backend!.removeDownload(item.id))}>
            <Trash2 size={15} />
          </IconButton>
        )}
      </div>
    </div>
  );
}

function StatusLine({ item }: { item: QueueItem }) {
  const sep = <span className={s.sep}>·</span>;
  switch (item.status) {
    case "queued":
      return (
        <div className={s.status}>
          <Badge tone="gray">Waiting</Badge>
          <span>{formatSummary(item.options)}</span>
        </div>
      );
    case "downloading": {
      const retrying = item.stage === RETRY_STAGE;
      const starting = retrying || item.stage === "Starting" || item.downloaded == null;
      return (
        <div className={s.status}>
          {item.turbo && (
            <span className={s.turbo} title="Turbo mode: several connections via aria2">
              <Zap size={11} />
            </span>
          )}
          <Badge tone={retrying ? "orange" : "accent"}>{item.stage ?? "Downloading"}</Badge>
          {starting ? (
            <span>{retrying ? "The site refused Turbo mode, using a single connection" : "Connecting…"}</span>
          ) : (
            <span>
              {formatBytes(item.downloaded)}
              {item.total ? ` of ${formatBytes(item.total)}` : ""}
              {item.speed ? <> {sep} {formatSpeed(item.speed)}</> : null}
              {item.eta != null ? <> {sep} {formatEta(item.eta)}</> : null}
            </span>
          )}
          {!starting && <b className={s.pct}>{Math.floor(item.progress * 100)}%</b>}
        </div>
      );
    }
    case "processing":
      return (
        <div className={s.status}>
          <Badge tone="orange">{item.stage ?? "Processing"}…</Badge>
          <span>{item.total ? formatBytes(item.total) : formatSummary(item.options)}</span>
        </div>
      );
    case "done":
      return (
        <div className={s.status}>
          <span>
            {formatSummary(item.options)}
            {item.total ? <> {sep} {formatBytes(item.total)}</> : null}
            {item.finishedAt ? <> {sep} {formatTime(item.finishedAt)}</> : null}
          </span>
        </div>
      );
    case "error":
      return (
        <div className={cx(s.status, s.statusError)} title={item.error?.detail ?? undefined}>
          <span>{item.error?.message ?? "Download failed."}</span>
        </div>
      );
    case "canceled":
      return (
        <div className={s.status}>
          <Badge tone="gray" icon={<CirclePause size={11} />}>
            Canceled
          </Badge>
          <span>{formatSummary(item.options)}</span>
        </div>
      );
  }
}

function EmptyState() {
  const backend = useApp((st) => st.backend);
  const isMac = useApp((st) => st.app?.platform) === "macos";
  return (
    <motion.div className={s.empty} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.4 }}>
      <EmptyIllustration className={s.illustration} />
      <h2>Ready when you are</h2>
      <p>Paste a link to a video, a playlist or a song. Grab fetches the details so you can pick exactly what to save.</p>
      <div className={s.emptyHints}>
        <span>
          <Kbd>{isMac ? "⌘" : "Ctrl"}</Kbd>
          <Kbd>V</Kbd> to paste anywhere
        </span>
        <span>
          <Kbd>↵</Kbd> to fetch
        </span>
      </div>
      <div className={s.sites}>
        {["YouTube", "Vimeo", "SoundCloud", "Twitch", "Bandcamp", "Dailymotion", "Reddit", "+ 1,800 more"].map((n) => (
          <span key={n} className={s.site}>
            {n}
          </span>
        ))}
      </div>
      <button className={s.credit} onClick={() => void backend?.openUrl(DEVELOPER_URL)}>
        Made by @{DEVELOPER_HANDLE}
      </button>
    </motion.div>
  );
}
