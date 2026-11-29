import { motion } from "motion/react";
import { Check, Film, Loader2, Minus } from "lucide-react";
import { useId, useState, type ButtonHTMLAttributes, type CSSProperties, type ReactNode } from "react";
import { cx } from "../../lib/cx";
import { formatDuration } from "../../lib/format";
import s from "./ui.module.css";

type Variant = "primary" | "secondary" | "tinted" | "plain" | "danger";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: "sm" | "md" | "lg";
  icon?: ReactNode;
  loading?: boolean;
}

export function Button({ variant = "secondary", size = "md", icon, loading, children, className, disabled, ...rest }: ButtonProps) {
  return (
    <button
      type="button"
      className={cx(s.btn, s[variant], size !== "md" && s[size], className)}
      disabled={disabled || loading}
      {...rest}
    >
      {loading ? <Spinner size={size === "lg" ? 16 : 14} /> : icon}
      {children}
    </button>
  );
}

interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  label: string;
  round?: boolean;
}

export function IconButton({ label, round, className, children, ...rest }: IconButtonProps) {
  return (
    <button type="button" aria-label={label} title={label} className={cx(s.iconBtn, round && s.round, className)} {...rest}>
      {children}
    </button>
  );
}

export interface SegmentOption<T extends string> {
  value: T;
  label: ReactNode;
  disabled?: boolean;
  title?: string;
}

interface SegmentedProps<T extends string> {
  value: T;
  options: SegmentOption<T>[];
  onChange: (v: T) => void;
  full?: boolean;
  large?: boolean;
  label?: string;
}

export function Segmented<T extends string>({ value, options, onChange, full, large, label }: SegmentedProps<T>) {
  const id = useId();
  return (
    <div role="radiogroup" aria-label={label} className={cx(s.segmented, full && s.full, large && s.segmentLarge)}>
      {options.map((o) => {
        const active = o.value === value;
        return (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={active}
            disabled={o.disabled}
            title={o.title}
            className={cx(s.segment, active && s.segmentActive)}
            onClick={() => onChange(o.value)}
          >
            {active && (
              <motion.span
                layoutId={`seg-${id}`}
                className={s.segmentThumb}
                transition={{ type: "spring", stiffness: 520, damping: 38 }}
              />
            )}
            <span className={s.segmentLabel}>{o.label}</span>
          </button>
        );
      })}
    </div>
  );
}

interface ToggleProps {
  checked: boolean;
  onChange: (v: boolean) => void;
  label?: string;
  disabled?: boolean;
  small?: boolean;
}

export function Toggle({ checked, onChange, label, disabled, small }: ToggleProps) {
  const travel = small ? 13 : 16;
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      className={cx(s.toggle, small && s.toggleSm)}
      onClick={() => onChange(!checked)}
    >
      <motion.span
        className={s.toggleKnob}
        initial={false}
        animate={{ x: checked ? travel : 0 }}
        transition={{ type: "spring", stiffness: 600, damping: 34 }}
      />
    </button>
  );
}

interface CheckboxProps {
  checked: boolean | "mixed";
  onChange: (v: boolean) => void;
  label: string;
}

export function Checkbox({ checked, onChange, label }: CheckboxProps) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={checked}
      aria-label={label}
      className={s.checkbox}
      onClick={(e) => {
        e.stopPropagation();
        onChange(checked !== true);
      }}
    >
      {checked === true && <Check size={12} strokeWidth={3.5} />}
      {checked === "mixed" && <Minus size={12} strokeWidth={3.5} />}
    </button>
  );
}

interface ProgressProps {
  value: number;
  indeterminate?: boolean;
  tone?: "accent" | "paused" | "error";
  className?: string;
}

export function ProgressBar({ value, indeterminate, tone = "accent", className }: ProgressProps) {
  const pct = Math.max(0, Math.min(1, value)) * 100;
  return (
    <div
      role="progressbar"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={indeterminate ? undefined : Math.round(pct)}
      className={cx(
        s.progress,
        indeterminate && s.progressIndeterminate,
        tone === "paused" && s.progressPaused,
        tone === "error" && s.progressError,
        className,
      )}
    >
      <div className={s.progressFill} style={{ width: `${pct}%` }} />
    </div>
  );
}

interface ThumbProps {
  src: string | null | undefined;
  width: number;
  duration?: number | null;
  radius?: number;
  className?: string;
}

export function Thumb({ src, width, duration, radius, className }: ThumbProps) {
  const [failed, setFailed] = useState(false);
  return (
    <div className={cx(s.thumb, className)} style={{ width, borderRadius: radius }}>
      {src && !failed ? (
        <img src={src} alt="" loading="lazy" referrerPolicy="no-referrer" onError={() => setFailed(true)} draggable={false} />
      ) : (
        <div className={s.thumbFallback}>
          <Film size={Math.max(14, width / 6)} strokeWidth={1.5} />
        </div>
      )}
      {duration ? <span className={s.thumbBadge}>{formatDuration(duration)}</span> : null}
    </div>
  );
}

export function Spinner({ size = 14 }: { size?: number }) {
  return <Loader2 size={size} className={s.spinner} aria-hidden />;
}

export function Skeleton({ width, height, radius, style }: { width?: number | string; height: number; radius?: number; style?: CSSProperties }) {
  return <div className={s.skeleton} style={{ width, height, borderRadius: radius, ...style }} />;
}

type BadgeTone = "accent" | "green" | "red" | "orange" | "gray";
const BADGE: Record<BadgeTone, string | undefined> = {
  accent: s.badgeAccent,
  green: s.badgeGreen,
  red: s.badgeRed,
  orange: s.badgeOrange,
  gray: s.badgeGray,
};

export function Badge({ tone = "gray", children, icon }: { tone?: BadgeTone; children: ReactNode; icon?: ReactNode }) {
  return (
    <span className={cx(s.badge, BADGE[tone])}>
      {icon}
      {children}
    </span>
  );
}

export function Kbd({ children }: { children: ReactNode }) {
  return <kbd className={s.kbd}>{children}</kbd>;
}

export const fieldClass = s.field;
export const monoFieldClass = cx(s.field, s.mono);
