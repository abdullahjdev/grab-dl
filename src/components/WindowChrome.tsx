import { Copy, Minus, Square, X } from "lucide-react";
import { useApp } from "../store";
import s from "./App.module.css";

/** Minimize / maximize / close for the frameless window on Windows and Linux. */
export function WindowControls() {
  const platform = useApp((st) => st.app?.platform);
  const backend = useApp((st) => st.backend);
  if (!backend || !platform || platform === "macos") return null;
  const w = backend.window;
  if (platform === "windows") {
    return (
      <div className={s.winControls}>
        <button className={s.winBtn} aria-label="Minimize" onClick={() => void w.minimize()}>
          <Minus size={15} strokeWidth={1.5} />
        </button>
        <button className={s.winBtn} aria-label="Maximize" onClick={() => void w.toggleMaximize()}>
          <Square size={12} strokeWidth={1.5} />
        </button>
        <button className={`${s.winBtn} ${s.winClose}`} aria-label="Close" onClick={() => void w.close()}>
          <X size={16} strokeWidth={1.5} />
        </button>
      </div>
    );
  }
  return (
    <div className={s.linuxControls}>
      <button className={s.linuxBtn} aria-label="Minimize" onClick={() => void w.minimize()}>
        <Minus size={13} strokeWidth={2.2} />
      </button>
      <button className={s.linuxBtn} aria-label="Maximize" onClick={() => void w.toggleMaximize()}>
        <Copy size={11} strokeWidth={2.2} />
      </button>
      <button className={s.linuxBtn} aria-label="Close" onClick={() => void w.close()}>
        <X size={13} strokeWidth={2.2} />
      </button>
    </div>
  );
}

/** Painted traffic lights, only used when previewing the macOS layout in a browser. */
export function FakeTrafficLights() {
  return (
    <div className={s.traffic} aria-hidden>
      <span />
      <span />
      <span />
    </div>
  );
}
