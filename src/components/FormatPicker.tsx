import { AudioLines, CircleCheck, Clapperboard, TriangleAlert } from "lucide-react";
import { cx } from "../lib/cx";
import { formatBytes } from "../lib/format";
import type { AudioFormat, DownloadOptions, Quality, QualityOption } from "../lib/types";
import { Segmented, Toggle } from "./ui";
import s from "./Preview.module.css";

export const DEFAULT_QUALITIES: QualityOption[] = [
  { id: "best", label: "Best" },
  { id: "2160", label: "4K" },
  { id: "1440", label: "1440p" },
  { id: "1080", label: "1080p" },
  { id: "720", label: "720p" },
  { id: "480", label: "480p" },
];

const AUDIO: { id: AudioFormat; label: string; sub: string; needsFfmpeg: boolean }[] = [
  { id: "mp3", label: "MP3", sub: "Plays anywhere", needsFfmpeg: true },
  { id: "m4a", label: "M4A", sub: "AAC · Apple", needsFfmpeg: false },
  { id: "opus", label: "Opus", sub: "Smallest", needsFfmpeg: false },
  { id: "best", label: "Original", sub: "No re-encode", needsFfmpeg: false },
];

interface Props {
  value: DownloadOptions;
  onChange: (v: DownloadOptions) => void;
  qualities?: QualityOption[];
  hasFfmpeg: boolean;
  hasSubtitles?: boolean;
  audioSize?: number | null;
  /** Drop the top separator (when the picker isn't inside a card with a header). */
  flush?: boolean;
}

function tileSub(q: QualityOption): string {
  if (q.id === "best") {
    const res = q.label.match(/\(([^)]+)\)/)?.[1];
    return res ? `Up to ${res}` : "Highest";
  }
  return q.sizeEstimate ? `≈ ${formatBytes(q.sizeEstimate)}` : "If available";
}

export function FormatPicker({ value, onChange, qualities = DEFAULT_QUALITIES, hasFfmpeg, hasSubtitles = true, audioSize, flush }: Props) {
  const set = (patch: Partial<DownloadOptions>) => onChange({ ...value, ...patch });
  const video = value.mode === "video";
  const available = new Set<Quality>(qualities.map((q) => q.id));
  const quality: Quality = available.has(value.quality) ? value.quality : "best";

  return (
    <div className={s.picker} style={flush ? { borderTop: "none" } : undefined}>
      <span className={cx(s.label, s.labelCenter)}>Download</span>
      <div>
        <Segmented
          label="Download type"
          value={value.mode}
          onChange={(mode) => set({ mode })}
          options={[
            { value: "video", label: <><Clapperboard size={14} /> Video</> },
            { value: "audio", label: <><AudioLines size={14} /> Audio only</> },
          ]}
        />
      </div>

      {video ? (
        <>
          <span className={s.label}>Quality</span>
          <div className={s.tiles} role="radiogroup" aria-label="Quality">
            {qualities.map((q) => {
              const active = q.id === quality;
              return (
                <button
                  key={q.id}
                  role="radio"
                  aria-checked={active}
                  className={cx(s.tile, active && s.tileActive)}
                  onClick={() => set({ quality: q.id })}
                >
                  <span className={s.tileTitle}>{q.id === "best" ? "Best" : q.label}</span>
                  <span className={s.tileSub}>
                    {tileSub(q)}
                  </span>
                  {active && <CircleCheck size={14} className={s.tileCheck} />}
                </button>
              );
            })}
          </div>
          {!hasFfmpeg && (
            <div className={s.warn}>
              <TriangleAlert size={13} /> Without ffmpeg, only single-file formats are available (often up to 720p).
            </div>
          )}

          <span className={cx(s.label, s.labelCenter)}>Container</span>
          <div className={s.row}>
            <Segmented
              label="Container"
              value={value.container}
              onChange={(container) => set({ container })}
              options={[
                { value: "mp4", label: "MP4" },
                { value: "mkv", label: "MKV" },
              ]}
            />
            <span className={s.hint}>{value.container === "mp4" ? "Best compatibility" : "Keeps every codec and track"}</span>
          </div>
        </>
      ) : (
        <>
          <span className={s.label}>Format</span>
          <div className={s.tiles} role="radiogroup" aria-label="Audio format">
            {AUDIO.map((a) => {
              const disabled = a.needsFfmpeg && !hasFfmpeg;
              const active = a.id === value.audioFormat && !disabled;
              return (
                <button
                  key={a.id}
                  role="radio"
                  aria-checked={active}
                  disabled={disabled}
                  title={disabled ? "Needs ffmpeg" : undefined}
                  className={cx(s.tile, active && s.tileActive)}
                  onClick={() => set({ audioFormat: a.id })}
                >
                  <span className={s.tileTitle}>{a.label}</span>
                  <span className={s.tileSub}>{disabled ? "Needs ffmpeg" : a.id === "best" && audioSize ? `≈ ${formatBytes(audioSize)}` : a.sub}</span>
                  {active && <CircleCheck size={14} className={s.tileCheck} />}
                </button>
              );
            })}
          </div>
        </>
      )}

      <span className={cx(s.label, s.labelCenter)}>Extras</span>
      <div className={s.row}>
        <Extra label="Embed thumbnail" checked={value.embedThumbnail && hasFfmpeg} disabled={!hasFfmpeg} onChange={(embedThumbnail) => set({ embedThumbnail })} />
        <Extra label="Metadata" checked={value.embedMetadata && hasFfmpeg} disabled={!hasFfmpeg} onChange={(embedMetadata) => set({ embedMetadata })} />
        {video && (
          <Extra label="Subtitles" checked={value.subtitles && hasSubtitles} disabled={!hasSubtitles} onChange={(subtitles) => set({ subtitles })} />
        )}
      </div>
    </div>
  );
}

function Extra({ label, checked, disabled, onChange }: { label: string; checked: boolean; disabled?: boolean; onChange: (v: boolean) => void }) {
  return (
    <label className={cx(s.option, disabled && s.optionDisabled)}>
      <Toggle small checked={checked} disabled={disabled} onChange={onChange} label={label} />
      {label}
    </label>
  );
}

/** Size estimate for the chosen options, if known. */
export function estimateSize(opts: DownloadOptions, qualities: QualityOption[] | undefined, audioSize: number | null | undefined): number | null {
  if (opts.mode === "audio") return audioSize ?? null;
  return qualities?.find((q) => q.id === opts.quality)?.sizeEstimate ?? qualities?.[0]?.sizeEstimate ?? null;
}
