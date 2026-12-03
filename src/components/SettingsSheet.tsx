import { AnimatePresence, motion } from "motion/react";
import { CircleCheck, ArrowUpRight, CircleDashed, Code2, Coffee, Download, ExternalLink, FileText, Gauge, Minus, Plus, RefreshCw, TriangleAlert, Zap } from "lucide-react";
import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { toErrorInfo } from "../lib/backend";
import { cx } from "../lib/cx";
import { prettyPath } from "../lib/format";
import type { Accent, Settings, Theme, ToolInfo } from "../lib/types";
import { DEVELOPER, DEVELOPER_HANDLE, DEVELOPER_URL, REPO_URL, SUPPORT_URL } from "../config";
import { useApp, type SettingsTab } from "../store";
import { FormatPicker } from "./FormatPicker";
import { Button, monoFieldClass, Segmented, Toggle } from "./ui";
import s from "./Sheet.module.css";


const COMPONENTS = [
  { name: "yt-dlp", license: "Unlicense", role: "Video extraction", source: "https://github.com/yt-dlp/yt-dlp" },
  {
    name: "FFmpeg",
    license: "GPL-3.0",
    role: "Merging and conversion",
    source: "https://ffmpeg.org/download.html#get-sources",
  },
  { name: "aria2", license: "GPL-2.0", role: "Turbo downloads", source: "https://github.com/aria2/aria2" },
  {
    name: "PhantomJS",
    license: "BSD-3-Clause",
    role: "Optional, downloaded on demand for a few sites",
    source: "https://github.com/ariya/phantomjs",
  },
];

export function SettingsSheet() {
  const open = useApp((st) => st.settingsOpen);
  const close = useApp((st) => st.closeSettings);
  const tab = useApp((st) => st.settingsTab);
  const openSettings = useApp((st) => st.openSettings);
  const settings = useApp((st) => st.settings);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, close]);

  return (
    <AnimatePresence>
      {open && settings && (
        <motion.div
          className={s.overlay}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0, transition: { duration: 0.18 } }}
          onMouseDown={(e) => {
            if (e.target === e.currentTarget) close();
          }}
        >
          <motion.div
            role="dialog"
            aria-modal="true"
            aria-label="Settings"
            className={s.sheet}
            initial={{ opacity: 0, y: -24, scale: 0.97 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -16, scale: 0.98, transition: { duration: 0.16 } }}
            transition={{ type: "spring", stiffness: 420, damping: 34 }}
          >
            <header className={s.header}>
              <h2>Settings</h2>
              <div className={s.tabs}>
                <Segmented<SettingsTab>
                  label="Settings section"
                  value={tab}
                  onChange={(t) => openSettings(t)}
                  options={[
                    { value: "general", label: "General" },
                    { value: "speed", label: "Speed" },
                    { value: "formats", label: "Formats" },
                    { value: "appearance", label: "Appearance" },
                    { value: "tools", label: "Tools" },
                    { value: "about", label: "About" },
                  ]}
                />
              </div>
              <Button variant="primary" size="sm" onClick={close}>
                Done
              </Button>
            </header>
            <div className={s.body}>
              {tab === "general" && <General settings={settings} />}
              {tab === "speed" && <Speed settings={settings} />}
              {tab === "formats" && <Formats settings={settings} />}
              {tab === "appearance" && <Appearance settings={settings} />}
              {tab === "tools" && <Tools />}
              {tab === "about" && <About />}
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}

function Row({ label, hint, children, stack }: { label: ReactNode; hint?: ReactNode; children?: ReactNode; stack?: boolean }) {
  return (
    <div className={cx(s.row, stack && s.rowStack)}>
      <div className={s.rowLabel}>
        <b>{label}</b>
        {hint && <small>{hint}</small>}
      </div>
      {children && (stack ? children : <div className={s.rowValue}>{children}</div>)}
    </div>
  );
}

const TOKENS = ["%(title)s", "%(id)s", "%(uploader)s", "%(upload_date)s", "%(playlist_index)s", "%(ext)s"];

function renderExample(template: string): string {
  const values: Record<string, string> = {
    title: "Sunrise Timelapse Over the Alps",
    id: "alp5un",
    uploader: "Altitude Films",
    channel: "Altitude Films",
    upload_date: "20261019",
    playlist_index: "03",
    ext: "mp4",
  };
  return template.replace(/%\((\w+)[^)]*\)\w/g, (_, k: string) => values[k] ?? "NA");
}

function General({ settings }: { settings: Settings }) {
  const update = useApp((st) => st.updateSettings);
  const backend = useApp((st) => st.backend);
  const [template, setTemplate] = useState(settings.filenameTemplate);
  const inputRef = useRef<HTMLInputElement>(null);

  const insert = (token: string) => {
    const el = inputRef.current;
    const start = el?.selectionStart ?? template.length;
    const end = el?.selectionEnd ?? template.length;
    const next = template.slice(0, start) + token + template.slice(end);
    setTemplate(next);
    void update({ filenameTemplate: next });
    requestAnimationFrame(() => {
      el?.focus();
      el?.setSelectionRange(start + token.length, start + token.length);
    });
  };

  return (
    <>
      <div className={s.groupTitle}>Downloads</div>
      <div className={s.group}>
        <Row label="Save to" hint="Where finished downloads go">
          <span className={s.path} title={settings.downloadDir}>
            {prettyPath(settings.downloadDir)}
          </span>
          <Button
            size="sm"
            onClick={async () => {
              const dir = await backend?.pickFolder(settings.downloadDir);
              if (dir) void update({ downloadDir: dir });
            }}
          >
            Choose…
          </Button>
        </Row>
        <Row label="File names" hint="yt-dlp output template" stack>
          <input
            ref={inputRef}
            className={monoFieldClass}
            value={template}
            spellCheck={false}
            onChange={(e) => setTemplate(e.target.value)}
            onBlur={() => template !== settings.filenameTemplate && void update({ filenameTemplate: template })}
            onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()}
          />
          <div className={s.tokens}>
            {TOKENS.map((t) => (
              <button key={t} className={s.token} onClick={() => insert(t)}>
                {t.replace(/%\((\w+)\)s/, "$1")}
              </button>
            ))}
          </div>
          <div className={s.example}>
            Example: <b>{renderExample(template)}</b>
          </div>
        </Row>
      </div>

      <div className={s.groupTitle}>Behavior</div>
      <div className={s.group}>
        <Row label="Notify when a download finishes" hint="Only while Grab is in the background">
          <Toggle checked={settings.notify} onChange={(notify) => void update({ notify })} label="Notifications" />
        </Row>
        <Row label="Suggest links from the clipboard" hint="Checked only when you switch to Grab">
          <Toggle checked={settings.watchClipboard} onChange={(watchClipboard) => void update({ watchClipboard })} label="Clipboard suggestions" />
        </Row>
      </div>
    </>
  );
}

const MB = 1_000_000;
type LimitChoice = "none" | "1" | "5" | "custom";

function limitChoice(limit: number | null): LimitChoice {
  if (!limit) return "none";
  if (limit === MB) return "1";
  if (limit === 5 * MB) return "5";
  return "custom";
}

function Speed({ settings }: { settings: Settings }) {
  const update = useApp((st) => st.updateSettings);
  const aria2 = useApp((st) => st.tools?.aria2);
  const [choice, setChoice] = useState<LimitChoice>(limitChoice(settings.speedLimit));
  const [custom, setCustom] = useState(
    settings.speedLimit && limitChoice(settings.speedLimit) === "custom" ? String(+(settings.speedLimit / MB).toFixed(2)) : "2",
  );
  const n = settings.connections;
  const turboReady = !!aria2?.found;

  const applyCustom = (text: string) => {
    const mbps = parseFloat(text.replace(",", "."));
    if (mbps > 0) void update({ speedLimit: Math.round(mbps * MB) });
  };

  return (
    <>
      <div className={s.groupTitle}>Speed</div>
      <div className={s.group}>
        <Row
          label={
            <span className={s.toolStatus}>
              <Zap size={14} className={s.zap} /> Turbo mode
            </span>
          }
          hint={
            turboReady
              ? `Downloads each file over several connections with aria2 ${aria2?.version ?? ""}${aria2?.source === "bundled" ? " (included)" : ""}. Falls back automatically if a site refuses it.`
              : "aria2 isn't available, so Grab uses its built-in downloader."
          }
        >
          <Toggle checked={settings.turbo && turboReady} disabled={!turboReady} onChange={(turbo) => void update({ turbo })} label="Turbo mode" />
        </Row>
        <Row label="Connections per download" hint="4 is a good default. Some sites limit connections per visitor." stack>
          <div className={s.sliderRow}>
            <input
              type="range"
              min={1}
              max={16}
              step={1}
              value={n}
              className={s.slider}
              style={{ "--fill": `${((n - 1) / 15) * 100}%` } as CSSProperties}
              aria-label="Connections per download"
              onChange={(e) => void update({ connections: Number(e.target.value) })}
            />
            <output className={s.sliderValue}>{n}</output>
          </div>
          <div className={s.sliderTicks} aria-hidden>
            <span>1</span>
            <span>4</span>
            <span>8</span>
            <span>16</span>
          </div>
        </Row>
        <Row label="Parallel downloads" hint="How many videos download at the same time">
          <div className={s.stepper}>
            <button aria-label="Fewer" disabled={settings.concurrency <= 1} onClick={() => void update({ concurrency: settings.concurrency - 1 })}>
              <Minus size={13} />
            </button>
            <output>{settings.concurrency}</output>
            <button aria-label="More" disabled={settings.concurrency >= 6} onClick={() => void update({ concurrency: settings.concurrency + 1 })}>
              <Plus size={13} />
            </button>
          </div>
        </Row>
      </div>

      <div className={s.groupTitle}>Bandwidth</div>
      <div className={s.group}>
        <Row label="Speed limit" hint="Keeps some bandwidth free for everything else" stack>
          <div className={s.limitRow}>
            <Segmented<LimitChoice>
              label="Speed limit"
              value={choice}
              onChange={(c) => {
                setChoice(c);
                if (c === "none") void update({ speedLimit: null });
                else if (c === "1") void update({ speedLimit: MB });
                else if (c === "5") void update({ speedLimit: 5 * MB });
                else applyCustom(custom);
              }}
              options={[
                { value: "none", label: "No limit" },
                { value: "1", label: "1 MB/s" },
                { value: "5", label: "5 MB/s" },
                { value: "custom", label: "Custom" },
              ]}
            />
            {choice === "custom" && (
              <label className={s.customLimit}>
                <input
                  className={monoFieldClass}
                  inputMode="decimal"
                  value={custom}
                  aria-label="Custom limit in MB/s"
                  onChange={(e) => setCustom(e.target.value)}
                  onBlur={() => applyCustom(custom)}
                  onKeyDown={(e) => e.key === "Enter" && applyCustom(custom)}
                />
                MB/s
              </label>
            )}
          </div>
        </Row>
      </div>
      <p className={s.footnote}>
        <Gauge size={13} />
        Your internet connection sets the top speed. Turbo mode helps most when a site slows down each single connection.
      </p>
    </>
  );
}

function Formats({ settings }: { settings: Settings }) {
  const update = useApp((st) => st.updateSettings);
  const hasFfmpeg = useApp((st) => st.tools?.ffmpeg.found ?? false);
  const [langs, setLangs] = useState(settings.subtitleLangs);
  return (
    <>
      <div className={s.groupTitle}>Defaults for new downloads</div>
      <div className={s.group}>
        <FormatPicker flush value={settings.defaultOptions} onChange={(defaultOptions) => void update({ defaultOptions })} hasFfmpeg={hasFfmpeg} />
      </div>
      <div className={s.groupTitle}>Subtitles</div>
      <div className={s.group}>
        <Row label="Languages" hint="Comma-separated codes, regex allowed (en.*, es, de)">
          <input
            className={monoFieldClass}
            style={{ width: 180 }}
            value={langs}
            spellCheck={false}
            onChange={(e) => setLangs(e.target.value)}
            onBlur={() => langs !== settings.subtitleLangs && void update({ subtitleLangs: langs })}
          />
        </Row>
      </div>
    </>
  );
}

const ACCENTS: { id: Accent; color: string; name: string }[] = [
  { id: "blue", color: "#0A84FF", name: "Blue" },
  { id: "purple", color: "#AF52DE", name: "Purple" },
  { id: "pink", color: "#FF2D55", name: "Pink" },
  { id: "red", color: "#FF3B30", name: "Red" },
  { id: "orange", color: "#FF9500", name: "Orange" },
  { id: "green", color: "#34C759", name: "Green" },
  { id: "graphite", color: "#8E8E93", name: "Graphite" },
];

function ThemePreview({ kind }: { kind: Theme }) {
  const light = { bg: "#F4F4F7", side: "#E4E4EA", card: "#FFFFFF", line: "#D8D8DE" };
  const dark = { bg: "#1C1C1F", side: "#2A2A2E", card: "#2E2E33", line: "#45454B" };
  const half = (c: typeof light, clip?: string) => (
    <svg viewBox="0 0 160 100" style={{ position: "absolute", inset: 0, width: "100%", height: "100%", clipPath: clip }}>
      <rect width="160" height="100" fill={c.bg} />
      <rect width="44" height="100" fill={c.side} />
      <circle cx="9" cy="9" r="3" fill="#FF5F57" />
      <circle cx="18" cy="9" r="3" fill="#FEBC2E" />
      <circle cx="27" cy="9" r="3" fill="#28C840" />
      <rect x="8" y="24" width="28" height="6" rx="3" fill="var(--accent)" opacity="0.85" />
      <rect x="8" y="36" width="22" height="5" rx="2.5" fill={c.line} />
      <rect x="56" y="14" width="92" height="14" rx="5" fill={c.card} />
      <rect x="56" y="36" width="92" height="50" rx="6" fill={c.card} />
      <rect x="62" y="42" width="26" height="15" rx="3" fill={c.line} />
      <rect x="93" y="44" width="46" height="4" rx="2" fill={c.line} />
      <rect x="93" y="51" width="30" height="4" rx="2" fill={c.line} />
      <rect x="62" y="64" width="26" height="15" rx="3" fill={c.line} />
      <rect x="93" y="66" width="40" height="4" rx="2" fill={c.line} />
      <rect x="93" y="73" width="28" height="3" rx="1.5" fill="var(--accent)" />
    </svg>
  );
  if (kind === "light") return half(light);
  if (kind === "dark") return half(dark);
  return (
    <>
      {half(light)}
      {half(dark, "polygon(55% 0, 100% 0, 100% 100%, 45% 100%)")}
    </>
  );
}

function Appearance({ settings }: { settings: Settings }) {
  const update = useApp((st) => st.updateSettings);
  return (
    <>
      <div className={s.groupTitle}>Appearance</div>
      <div className={s.group}>
        <div className={s.themes} role="radiogroup" aria-label="Theme">
          {(["system", "light", "dark"] as Theme[]).map((t) => (
            <button
              key={t}
              role="radio"
              aria-checked={settings.theme === t}
              className={cx(s.themeOption, settings.theme === t && s.themeOptionActive)}
              onClick={() => void update({ theme: t })}
            >
              <div className={s.themePreview}>
                <ThemePreview kind={t} />
              </div>
              {t === "system" ? "Automatic" : t === "light" ? "Light" : "Dark"}
            </button>
          ))}
        </div>
        <Row label="Accent color">
          <div className={s.swatches} role="radiogroup" aria-label="Accent color">
            {ACCENTS.map((a) => (
              <button
                key={a.id}
                role="radio"
                aria-checked={settings.accent === a.id}
                aria-label={a.name}
                title={a.name}
                className={cx(s.swatch, settings.accent === a.id && s.swatchActive)}
                style={{ background: a.color }}
                onClick={() => void update({ accent: a.id })}
              />
            ))}
          </div>
        </Row>
      </div>
    </>
  );
}

function sourceLabel(t: ToolInfo): string {
  switch (t.source) {
    case "bundled":
      return "Included with Grab";
    case "managed":
      return "Updated by Grab";
    case "custom":
      return "Custom binary";
    case "system":
      return "Installed on this system";
    default:
      return "Not installed";
  }
}

function Tools() {
  const tools = useApp((st) => st.tools);
  const backend = useApp((st) => st.backend);
  const settings = useApp((st) => st.settings);
  const update = useApp((st) => st.updateSettings);
  const refresh = useApp((st) => st.refreshTools);
  const installTool = useApp((st) => st.installTool);
  const progress = useApp((st) => st.toolProgress);
  const toolErrors = useApp((st) => st.toolErrors);
  const toast = useApp((st) => st.toast);
  const [checking, setChecking] = useState(false);
  const [updating, setUpdating] = useState(false);
  const [latest, setLatest] = useState<{ latest: string; available: boolean } | null>(null);

  if (!tools || !backend || !settings) return null;

  const check = async () => {
    setChecking(true);
    try {
      const r = await backend.checkYtdlpUpdate();
      setLatest({ latest: r.latest, available: r.updateAvailable });
      if (!r.updateAvailable) toast(`yt-dlp ${r.latest} is the latest version`, "success");
    } catch (e) {
      toast(toErrorInfo(e).message, "error");
    } finally {
      setChecking(false);
    }
  };

  const runUpdate = async () => {
    setUpdating(true);
    try {
      const r = await backend.updateYtdlp();
      toast(r.message, "success");
      setLatest(null);
      await refresh();
    } catch (e) {
      toast(toErrorInfo(e).message, "error");
    } finally {
      setUpdating(false);
    }
  };

  const yt = tools.ytdlp;
  const ff = tools.ffmpeg;
  const a2 = tools.aria2;
  const pj = tools.phantomjs;
  const status = (t: ToolInfo, label: string, optional = false) => (
    <span className={s.toolStatus}>
      {t.found ? (
        <CircleCheck size={15} className={s.ok} />
      ) : optional ? (
        <CircleDashed size={15} className={s.optional} />
      ) : (
        <TriangleAlert size={15} className={s.warn} />
      )}
      {label}
      <span className={s.version}>{t.found ? (t.version ?? "unknown version") : optional ? "Not installed" : "Not available"}</span>
    </span>
  );
  const removePhantomjs = async () => {
    try {
      useApp.setState({ tools: await backend.removePhantomjs() });
      toast("PhantomJS removed", "success");
    } catch (e) {
      toast(toErrorInfo(e).message, "error");
    }
  };

  return (
    <>
      <div className={s.groupTitle}>Included tools</div>
      <div className={s.group}>
        <Row label={status(yt, "yt-dlp")} hint={yt.found ? `${sourceLabel(yt)} · Sites change often, so keep it current` : "Needed for every download"}>
          {!yt.found ? (
            <Button size="sm" variant="primary" icon={<Download size={13} />} loading={!!progress.ytdlp} onClick={() => void installTool("ytdlp")}>
              Install
            </Button>
          ) : latest?.available ? (
            <Button size="sm" variant="primary" loading={updating} onClick={() => void runUpdate()}>
              Update to {latest.latest}
            </Button>
          ) : (
            <Button size="sm" icon={<RefreshCw size={13} />} loading={checking || updating} onClick={() => void check()}>
              Check for Updates
            </Button>
          )}
        </Row>
        <Row label={status(ff, "FFmpeg")} hint={ff.found ? `${sourceLabel(ff)} · Merges HD video, converts audio, embeds artwork` : "Needed for HD video, MP3 and artwork"}>
          {!ff.found &&
            (tools.ffmpegInstallable || tools.brewAvailable ? (
              <Button size="sm" variant="primary" icon={<Download size={13} />} loading={!!progress.ffmpeg} onClick={() => void installTool("ffmpeg")}>
                Repair
              </Button>
            ) : (
              <Button size="sm" icon={<ExternalLink size={13} />} onClick={() => void backend.openUrl("https://ffmpeg.org/download.html")}>
                Get FFmpeg
              </Button>
            ))}
        </Row>
        <Row label={status(a2, "aria2")} hint={a2.found ? `${sourceLabel(a2)} · Powers Turbo mode` : "Turbo mode is off; downloads use the built-in downloader"} />
      </div>

      <div className={s.groupTitle}>Optional</div>
      <div className={s.group}>
        <Row
          label={status(pj, "PhantomJS", true)}
          hint={
            toolErrors.phantomjs && !progress.phantomjs
              ? toolErrors.phantomjs.message
              : pj.found
                ? "Installed by Grab · Used by a few sites"
                : "Needed by a few sites · Grab offers it when a link requires it"
          }
        >
          {pj.found ? (
            <Button size="sm" variant="plain" onClick={() => void removePhantomjs()}>
              Remove
            </Button>
          ) : (
            <Button size="sm" icon={<Download size={13} />} loading={!!progress.phantomjs} onClick={() => void installTool("phantomjs")}>
              Install
            </Button>
          )}
        </Row>
      </div>

      <div className={s.groupTitle}>Advanced</div>
      <div className={s.group}>
        <Row label="Use a specific yt-dlp" hint={settings.ytdlpPath ? prettyPath(settings.ytdlpPath) : "Point Grab at your own build (e.g. a nightly)"}>
          {settings.ytdlpPath && (
            <Button
              size="sm"
              variant="plain"
              onClick={async () => {
                await update({ ytdlpPath: null });
                await refresh();
              }}
            >
              Reset
            </Button>
          )}
          <Button
            size="sm"
            onClick={async () => {
              const file = await backend.pickFile();
              if (file) {
                await update({ ytdlpPath: file });
                await refresh();
              }
            }}
          >
            Choose…
          </Button>
        </Row>
        {yt.path && (
          <Row label="yt-dlp in use">
            <span className={cx(s.path, s.mono)} title={yt.path}>
              {prettyPath(yt.path)}
            </span>
          </Row>
        )}
      </div>

    </>
  );
}

function About() {
  const app = useApp((st) => st.app);
  const backend = useApp((st) => st.backend);
  const toast = useApp((st) => st.toast);
  if (!backend) return null;
  const open = (url: string) => () => void backend.openUrl(url);

  return (
    <>
      <div className={s.hero}>
        <img src="/icon.svg" alt="" className={s.heroIcon} />
        <h3 className={s.heroName}>Grab</h3>
        <p className={s.heroVersion}>Version {app?.version ?? "0.1.0"}</p>
        <p className={s.heroBy}>
          Developed by <b>{DEVELOPER}</b>
        </p>
        <button className={s.handle} onClick={open(DEVELOPER_URL)}>
          @{DEVELOPER_HANDLE}
          <ArrowUpRight size={13} />
        </button>
        <div className={s.heroActions}>
          <Button size="sm" icon={<Code2 size={13} />} onClick={open(REPO_URL)}>
            Source code on GitHub
          </Button>
          {SUPPORT_URL && (
            <Button size="sm" variant="tinted" icon={<Coffee size={13} />} onClick={open(SUPPORT_URL)}>
              Support Grab
            </Button>
          )}
        </div>
        <p className={s.heroLegal}>Free and open source under the MIT License · © 2026 {DEVELOPER}</p>
      </div>

      <div className={s.groupTitle}>Open-source components</div>
      <div className={s.group}>
        {COMPONENTS.map((c) => (
          <Row key={c.name} label={c.name} hint={`${c.license} · ${c.role}`}>
            <Button size="sm" variant="plain" icon={<ExternalLink size={12} />} onClick={open(c.source)}>
              Source
            </Button>
          </Row>
        ))}
        <Row label="License texts" hint="Full licenses of the tools shipped with Grab">
          <Button
            size="sm"
            icon={<FileText size={13} />}
            onClick={() => void backend.openLicenses().catch((e) => toast(toErrorInfo(e).message, "error"))}
          >
            View
          </Button>
        </Row>
      </div>
      <p className={s.aboutNote}>
        These programs are separate works shipped alongside Grab under their own licenses; versions and sources are listed in{" "}
        <a href="#" className={s.inlineLink} onClick={(e) => { e.preventDefault(); void backend.openUrl(`${REPO_URL}/blob/main/THIRD_PARTY_NOTICES.md`); }}>
          THIRD_PARTY_NOTICES
        </a>
        . Only download content you have the right to download, and respect each site's terms.
      </p>
    </>
  );
}
