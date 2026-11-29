import { AnimatePresence, motion } from "motion/react";
import { CircleAlert, CircleCheck, Info } from "lucide-react";
import { cx } from "../lib/cx";
import { useApp } from "../store";
import s from "./Misc.module.css";

export function Toasts() {
  const toasts = useApp((st) => st.toasts);
  return (
    <div className={s.toasts} role="status" aria-live="polite">
      <AnimatePresence>
        {toasts.map((t) => (
          <motion.div
            key={t.id}
            layout
            className={cx(s.toast, t.tone === "success" && s.toastSuccess, t.tone === "error" && s.toastError)}
            initial={{ opacity: 0, y: 16, scale: 0.96 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: 8, scale: 0.98, transition: { duration: 0.15 } }}
            transition={{ type: "spring", stiffness: 480, damping: 32 }}
          >
            {t.tone === "success" ? <CircleCheck size={16} /> : t.tone === "error" ? <CircleAlert size={16} /> : <Info size={16} />}
            {t.message}
          </motion.div>
        ))}
      </AnimatePresence>
    </div>
  );
}
