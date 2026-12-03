import { AnimatePresence, motion } from "motion/react";
import { ArrowDownToLine, Captions, CircleAlert, Download, Eye, Folder, ListVideo, Puzzle, Radio, RotateCw, X } from "lucide-react";
import { useMemo, useState, type ReactNode } from "react";
import { cx } from "../lib/cx";
import { formatBytes, formatCount, formatDuration, formatUploadDate, prettyPath } from "../lib/format";
import type { DownloadOptions, ErrorInfo, PlaylistInfo, VideoInfo } from "../lib/types";
import { hasPlaylistParam } from "../lib/url";
import { useApp } from "../store";
import { estimateSize, FormatPicker } from "./FormatPicker";
import { stageText } from "./Banners";
import { Badge, Button, Checkbox, IconButton, ProgressBar, Skeleton, Thumb } from "./ui";
import s from "./Preview.module.css";

const SITE_NAMES: Record<string, string> = {
  youtube: "YouTube",
  youtubetab: "YouTube",
  soundcloud: "SoundCloud",
  vimeo: "Vimeo",
  twitch: "Twitch",
  tiktok: "TikTok",
  bandcamp: "Bandcamp",
  dailymotion: "Dailymotion",
  twitter: "X",
  reddit: "Reddit",
  instagram: "Instagram",
};

function siteName(extractor: string): string {
  return SITE_NAMES[extractor.toLowerCase().replace(/[^a-z]/g, "")] ?? extractor;
}

const cardMotion = {
  initial: { opacity: 0, y: 10, scale: 0.985 },
  animate: { opacity: 1, y: 0, scale: 1 },
  exit: { opacity: 0, y: -6, scale: 0.985, transition: { duration: 0.15 } },
  transition: { type: "spring" as const, stiffness: 420, damping: 34 },
};

export function Preview() {
  const fetch = useApp((st) => st.fetch);
  let content: ReactNode = null;
  let key = "none";
  if (fetch.state === "loading") {
    content = <PreviewSkeleton />;
    key = `loading-${fetch.token}`;
  } else if (fetch.state === "error") {
    content = <PreviewError error={fetch.error} url={fetch.url} />;
    key = `error-${fetch.token}`;
  } else if (fetch.state === "ready") {
    key = `ready-${fetch.token}`;
    content = fetch.info.kind === "video" ? <VideoPreview info={fetch.info} url={fetch.url} /> : <PlaylistPreview info={fetch.info} />;
  }
  return (
    <AnimatePresence mode="popLayout" initial={false}>
      {content && (
        <motion.section key={key} className={s.card} {...cardMotion} layout>
          {content}
        </motion.section>
      )}
    </AnimatePresence>
  );
}

function useOptions(): [DownloadOptions, (o: DownloadOptions) => void, boolean] {
  const defaults = useApp((st) => st.settings?.defaultOptions);
  const hasFfmpeg = useApp((st) => st.tools?.ffmpeg.found ?? false);
  const [opts, setOpts] = useState<DownloadOptions>(
    () =>
      defaults ?? {
        mode: "video",
        quality: "best",
        container: "mp4",
        audioFormat: "mp3",
        embedThumbnail: true,
        embedMetadata: true,
        subtitles: false,
      },
  );
  // MP3 needs ffmpeg; fall back to a format that downloads as-is.
  const effective = !hasFfmpeg && opts.mode === "audio" && opts.audioFormat === "mp3" ? { ...opts, audioFormat: "m4a" as const } : opts;
  return [effective, setOpts, hasFfmpeg];
}

function Byline({ parts }: { parts: ReactNode[] }) {
  const visible = parts.filter(Boolean);
  if (!visible.length) return null;
  return (
    <div className={s.byline}>
      {visible.flatMap((p, i) => (i === 0 ? [p] : [<span key={`sep${i}`} className={s.sep}>·</span>, p]))}
    </div>
  );
}

function CloseButton() {
  const clear = useApp((st) => st.clearPreview);
  return (
    <IconButton label="Close preview" round className={s.close} onClick={clear}>
      <X size={16} />
    </IconButton>
  );
}

function SaveTo() {
  const dir = useApp((st) => st.settings?.downloadDir ?? "");
  const backend = useApp((st) => st.backend);
  const update = useApp((st) => st.updateSettings);
  return (
    <button
      className={s.saveTo}
      title="Change download folder"
      onClick={async () => {
        const picked = await backend?.pickFolder(dir);
        if (picked) void update({ downloadDir: picked });
      }}
    >
      <Folder size={14} />
      <span>{prettyPath(dir)}</span>
    </button>
  );
}

function VideoPreview({ info, url }: { info: VideoInfo; url: string }) {
  const [opts, setOpts, hasFfmpeg] = useOptions();
  const enqueue = useApp((st) => st.enqueue);
  const clear = useApp((st) => st.clearPreview);
  const fetchInfo = useApp((st) => st.fetchInfo);
  const size = estimateSize(opts, info.qualities, info.audioSizeEstimate);
  const date = formatUploadDate(info.uploadDate);

  const download = () => {
    void enqueue(
      [{ id: info.id || "video", url: info.url || url, title: info.title, channel: info.channel, thumbnail: info.thumbnail, duration: info.duration }],
      opts,
    );
    clear();
  };

  return (
    <>
      <div className={s.head}>
        <Thumb src={info.thumbnail} width={248} duration={info.duration} radius={10} />
        <div className={s.meta}>
          <h2 className={s.title} title={info.title}>
            {info.title}
          </h2>
          <Byline
            parts={[
              info.channel ? <b key="c">{info.channel}</b> : null,
              info.viewCount != null ? <span key="v">{formatCount(info.viewCount)} views</span> : null,
              date ? <span key="d">{date}</span> : null,
            ]}
          />
          {hasPlaylistParam(url) && (
            <Button size="sm" variant="tinted" className={s.playlistLink} icon={<ListVideo size={13} />} onClick={() => void fetchInfo(url, true)}>
              Show the whole playlist
            </Button>
          )}
          <div className={s.tags}>
            {info.extractor && info.extractor !== "Generic" && <Badge tone="gray">{siteName(info.extractor)}</Badge>}
            {info.isLive && (
              <Badge tone="red" icon={<Radio size={11} />}>
                Live
              </Badge>
            )}
            {info.hasSubtitles && (
              <Badge tone="gray" icon={<Captions size={12} />}>
                Subtitles
              </Badge>
            )}
            {info.duration != null && <Badge tone="gray">{formatDuration(info.duration)}</Badge>}
            {info.viewCount != null && info.viewCount > 1_000_000 && (
              <Badge tone="accent" icon={<Eye size={11} />}>
                Popular
              </Badge>
            )}
          </div>
        </div>
        <CloseButton />
      </div>
      <FormatPicker
        value={opts}
        onChange={setOpts}
        qualities={info.qualities.length ? info.qualities : undefined}
        hasFfmpeg={hasFfmpeg}
        hasSubtitles={info.hasSubtitles}
        audioSize={info.audioSizeEstimate}
      />
      <div className={s.footer}>
        <SaveTo />
        <div className={s.footerFill} />
        {size ? <span className={s.estimate}>≈ {formatBytes(size)}</span> : null}
        <Button variant="primary" size="lg" icon={<ArrowDownToLine size={16} strokeWidth={2.4} />} onClick={download}>
          Download
        </Button>
      </div>
    </>
  );
}

function PlaylistPreview({ info }: { info: PlaylistInfo }) {
  const [opts, setOpts, hasFfmpeg] = useOptions();
  const enqueue = useApp((st) => st.enqueue);
  const clear = useApp((st) => st.clearPreview);
  const [selected, setSelected] = useState<Set<string>>(() => new Set(info.entries.map((e) => e.id)));
  const total = useMemo(() => info.entries.reduce((a, e) => a + (e.duration ?? 0), 0), [info.entries]);
  const count = selected.size;
  const all = count === info.entries.length;

  const toggle = (id: string) =>
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  const download = () => {
    void enqueue(
      info.entries
        .filter((e) => selected.has(e.id))
        .map((e) => ({ id: e.id, url: e.url, title: e.title, channel: e.channel, thumbnail: e.thumbnail, duration: e.duration })),
      opts,
    );
    clear();
  };

  return (
    <>
      <div className={s.head}>
        <div className={s.stack}>
          <Thumb src={info.thumbnail} width={232} radius={10} />
        </div>
        <div className={s.meta}>
          <h2 className={s.title} title={info.title}>
            {info.title}
          </h2>
          <Byline
            parts={[
              info.channel ? <b key="c">{info.channel}</b> : null,
              <span key="n">{info.entryCount} videos</span>,
              total > 0 ? <span key="t">{formatDuration(total)} total</span> : null,
            ]}
          />
          <div className={s.tags}>
            <Badge tone="accent" icon={<ListVideo size={12} />}>
              Playlist
            </Badge>
          </div>
        </div>
        <CloseButton />
      </div>

      <div className={s.listHead}>
        <Checkbox
          checked={all ? true : count === 0 ? false : "mixed"}
          onChange={() => setSelected(all ? new Set() : new Set(info.entries.map((e) => e.id)))}
          label="Select all"
        />
        <span>
          <b>{count}</b> of {info.entries.length} selected
        </span>
      </div>
      <div className={s.list}>
        {info.entries.map((e) => {
          const on = selected.has(e.id);
          return (
            <div key={e.id} className={cx(s.entry, !on && s.entryOff)} onClick={() => toggle(e.id)}>
              <Checkbox checked={on} onChange={() => toggle(e.id)} label={e.title} />
              <span className={s.entryIndex}>{e.index}</span>
              <Thumb src={e.thumbnail} width={64} radius={5} />
              <span className={s.entryTitle}>{e.title}</span>
              <span className={s.entryDur}>{formatDuration(e.duration)}</span>
            </div>
          );
        })}
      </div>

      <FormatPicker value={opts} onChange={setOpts} hasFfmpeg={hasFfmpeg} />
      <div className={s.footer}>
        <SaveTo />
        <div className={s.footerFill} />
        <Button
          variant="primary"
          size="lg"
          disabled={count === 0}
          icon={<ArrowDownToLine size={16} strokeWidth={2.4} />}
          onClick={download}
        >
          {count === 1 ? "Download 1 video" : `Download ${count} videos`}
        </Button>
      </div>
    </>
  );
}

function PreviewSkeleton() {
  return (
    <div aria-busy="true" aria-label="Loading video details">
      <div className={s.head}>
        <Skeleton width={248} height={140} radius={10} />
        <div className={s.meta} style={{ flex: 1, gap: 10 }}>
          <Skeleton width="88%" height={18} />
          <Skeleton width="60%" height={18} />
          <Skeleton width="42%" height={12} style={{ marginTop: 4 }} />
          <div style={{ display: "flex", gap: 6, marginTop: "auto" }}>
            <Skeleton width={64} height={19} radius={99} />
            <Skeleton width={78} height={19} radius={99} />
            <Skeleton width={52} height={19} radius={99} />
          </div>
        </div>
      </div>
      <div className={s.picker}>
        <Skeleton width={60} height={12} />
        <Skeleton width={220} height={30} radius={9} />
        <Skeleton width={50} height={12} />
        <div className={s.tiles}>
          {Array.from({ length: 6 }, (_, i) => (
            <Skeleton key={i} height={48} radius={10} />
          ))}
        </div>
      </div>
    </div>
  );
}

/** A site needs PhantomJS: offer the one-click install, then retry the link. */
function NeedsPhantomjs({ error, url }: { error: ErrorInfo; url: string }) {
  const fetchInfo = useApp((st) => st.fetchInfo);
  const clear = useApp((st) => st.clearPreview);
  const installTool = useApp((st) => st.installTool);
  const progress = useApp((st) => st.toolProgress.phantomjs);
  const failure = useApp((st) => st.toolErrors.phantomjs);
  const installing = !!progress;

  const install = async () => {
    if (await installTool("phantomjs")) void fetchInfo(url);
  };

  return (
    <div className={s.error}>
      <div className={cx(s.errorIcon, s.componentIcon)}>
        <Puzzle size={19} />
      </div>
      <div className={s.errorBody}>
        <p className={s.errorTitle}>This site needs an extra component</p>
        <p className={s.errorMsg}>{failure && !installing ? failure.message : error.message}</p>
        {installing && (
          <div className={s.installProgress}>
            <ProgressBar
              value={progress.total ? progress.downloaded / progress.total : 0}
              indeterminate={!progress.total || progress.stage !== "downloading"}
            />
            <span>{stageText(progress)}</span>
          </div>
        )}
        <div className={s.errorActions}>
          <Button
            size="sm"
            variant="primary"
            loading={installing}
            icon={failure ? <RotateCw size={13} /> : <Download size={13} />}
            onClick={() => void install()}
          >
            {installing ? "Installing PhantomJS" : failure ? "Try again" : "Install PhantomJS"}
          </Button>
          <Button size="sm" disabled={installing} onClick={clear}>
            Cancel
          </Button>
        </div>
      </div>
    </div>
  );
}

function PreviewError({ error, url }: { error: ErrorInfo; url: string }) {
  const fetchInfo = useApp((st) => st.fetchInfo);
  const backend = useApp((st) => st.backend);
  const installTool = useApp((st) => st.installTool);
  const toast = useApp((st) => st.toast);
  const [showDetail, setShowDetail] = useState(false);
  const [updating, setUpdating] = useState(false);

  const update = async () => {
    if (!backend) return;
    setUpdating(true);
    try {
      const r = await backend.updateYtdlp();
      toast(r.message, "success");
      void fetchInfo(url);
    } catch (e) {
      toast((e as ErrorInfo).message ?? "Update failed", "error");
    } finally {
      setUpdating(false);
    }
  };

  if (error.hint === "installPhantomjs") return <NeedsPhantomjs error={error} url={url} />;

  return (
    <div className={s.error}>
      <div className={s.errorIcon}>
        <CircleAlert size={20} />
      </div>
      <div className={s.errorBody}>
        <p className={s.errorTitle}>Couldn't load this link</p>
        <p className={s.errorMsg}>{error.message}</p>
        <div className={s.errorActions}>
          <Button size="sm" icon={<RotateCw size={13} />} onClick={() => void fetchInfo(url)}>
            Try again
          </Button>
          {error.hint === "updateYtdlp" && (
            <Button size="sm" variant="tinted" loading={updating} onClick={() => void update()}>
              Update yt-dlp
            </Button>
          )}
          {error.hint === "installYtdlp" && (
            <Button size="sm" variant="tinted" onClick={() => void installTool("ytdlp")}>
              Install yt-dlp
            </Button>
          )}
          {error.detail && (
            <Button size="sm" variant="plain" onClick={() => setShowDetail((v) => !v)}>
              {showDetail ? "Hide details" : "Show details"}
            </Button>
          )}
        </div>
        <AnimatePresence initial={false}>
          {showDetail && error.detail && (
            <motion.pre
              className={s.detail}
              initial={{ opacity: 0, height: 0 }}
              animate={{ opacity: 1, height: "auto" }}
              exit={{ opacity: 0, height: 0 }}
            >
              {error.detail}
            </motion.pre>
          )}
        </AnimatePresence>
      </div>
      <CloseButton />
    </div>
  );
}
