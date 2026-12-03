import { AnimatePresence, motion } from "motion/react";
import { Copy, Download, Film, Sparkles, TriangleAlert } from "lucide-react";
import { useState } from "react";
import { cx } from "../lib/cx";
import { formatBytes } from "../lib/format";
import type { ToolProgress } from "../lib/types";
import { useApp } from "../store";
import { Button, IconButton, ProgressBar } from "./ui";
import s from "./Misc.module.css";

const motionProps = {
  initial: { opacity: 0, height: 0, marginBottom: 0 },
  animate: { opacity: 1, height: "auto", marginBottom: 16 },
  exit: { opacity: 0, height: 0, marginBottom: 0 },
  transition: { type: "spring" as const, stiffness: 420, damping: 38 },
};

export function stageText(p: ToolProgress): string {
  switch (p.stage) {
    case "checking":
      return "Finding the latest release…";
    case "downloading":
      return p.total ? `Downloading… ${formatBytes(p.downloaded)} of ${formatBytes(p.total)}` : `Downloading… ${formatBytes(p.downloaded)}`;
    case "verifying":
      return "Verifying checksum…";
    case "extracting":
      return "Unpacking…";
    case "installing":
      return "Installing…";
    default:
      return "Done";
  }
}

export function Banners() {
  const tools = useApp((st) => st.tools);
  const progress = useApp((st) => st.toolProgress);
  const errors = useApp((st) => st.toolErrors);
  const installTool = useApp((st) => st.installTool);
  const toast = useApp((st) => st.toast);
  const [ffDismissed, setFfDismissed] = useState(false);
  if (!tools) return null;

  const yt = progress.ytdlp;
  const ff = progress.ffmpeg;
  const showYt = !tools.ytdlp.found || !!yt;
  const showFf = !ffDismissed && tools.ytdlp.found && (!tools.ffmpeg.found || !!ff);
  const ffManual = !tools.ffmpegInstallable && !tools.brewAvailable;

  return (
    <AnimatePresence initial={false}>
      {showYt && (
        <motion.div key="yt" {...motionProps} style={{ overflow: "hidden" }}>
          <div className={s.banner} style={{ marginBottom: 0 }}>
            <div className={cx(s.bannerIcon, errors.ytdlp ? s.iconRed : s.iconBlue)}>
              {errors.ytdlp ? <TriangleAlert size={18} /> : <Sparkles size={18} />}
            </div>
            <div className={s.bannerBody}>
              <p className={s.bannerTitle}>{errors.ytdlp ? "Couldn't set up yt-dlp" : yt ? "Setting up yt-dlp" : "yt-dlp is missing"}</p>
              <p className={s.bannerText}>
                {errors.ytdlp
                  ? errors.ytdlp.message
                  : yt
                    ? stageText(yt)
                    : "This installation doesn't include yt-dlp. Grab can fetch the official release and verify it."}
              </p>
              {yt && (
                <ProgressBar
                  className={s.bannerProgress}
                  value={yt.total ? yt.downloaded / yt.total : 0}
                  indeterminate={!yt.total || yt.stage !== "downloading"}
                />
              )}
            </div>
            {!yt && (
              <div className={s.bannerActions}>
                <Button variant="primary" size="sm" icon={<Download size={13} />} onClick={() => void installTool("ytdlp")}>
                  {errors.ytdlp ? "Try again" : "Install"}
                </Button>
              </div>
            )}
          </div>
        </motion.div>
      )}
      {showFf && (
        <motion.div key="ff" {...motionProps} style={{ overflow: "hidden" }}>
          <div className={s.banner} style={{ marginBottom: 0 }}>
            <div className={cx(s.bannerIcon, errors.ffmpeg ? s.iconRed : s.iconOrange)}>
              {errors.ffmpeg ? <TriangleAlert size={18} /> : <Film size={18} />}
            </div>
            <div className={s.bannerBody}>
              <p className={s.bannerTitle}>{errors.ffmpeg ? "FFmpeg couldn't be installed" : "FFmpeg is missing from this installation"}</p>
              <p className={s.bannerText}>
                {errors.ffmpeg ? (
                  errors.ffmpeg.message
                ) : ff ? (
                  stageText(ff)
                ) : ffManual ? (
                  <>
                    Needed for 1080p+, MP3 and embedded artwork. Install it with <code>brew install ffmpeg</code>, then reopen Grab.
                  </>
                ) : (
                  "It's needed for 1080p and higher, MP3 and embedded artwork. Single-file downloads still work."
                )}
              </p>
              {ff && (
                <ProgressBar
                  className={s.bannerProgress}
                  value={ff.total ? ff.downloaded / ff.total : 0}
                  indeterminate={!ff.total || ff.stage !== "downloading"}
                />
              )}
            </div>
            {!ff && (
              <div className={s.bannerActions}>
                <Button variant="plain" size="sm" onClick={() => setFfDismissed(true)}>
                  Not now
                </Button>
                {ffManual ? (
                  <IconButton
                    label="Copy command"
                    onClick={() => {
                      void navigator.clipboard?.writeText("brew install ffmpeg");
                      toast("Copied “brew install ffmpeg”", "success");
                    }}
                  >
                    <Copy size={15} />
                  </IconButton>
                ) : (
                  <Button variant="primary" size="sm" icon={<Download size={13} />} onClick={() => void installTool("ffmpeg")}>
                    {errors.ffmpeg ? "Try again" : "Repair"}
                  </Button>
                )}
              </div>
            )}
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
