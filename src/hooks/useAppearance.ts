import { useEffect } from "react";
import { isTauri } from "../lib/backend";
import type { Accent, Platform, Theme } from "../lib/types";

/** Applies theme, accent and platform classes to <html>. */
export function useAppearance(theme: Theme | undefined, accent: Accent | undefined, platform: Platform | undefined) {
  useEffect(() => {
    const root = document.documentElement;
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const dark = theme === "dark" || ((theme ?? "system") === "system" && media.matches);
      root.dataset.theme = dark ? "dark" : "light";
    };
    apply();
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [theme]);

  useEffect(() => {
    document.documentElement.dataset.accent = accent ?? "blue";
  }, [accent]);

  useEffect(() => {
    if (!platform) return;
    const root = document.documentElement;
    root.dataset.platform = platform;
    // Real vibrancy only exists in the native macOS window.
    root.classList.toggle("vibrant", platform === "macos" && isTauri());
  }, [platform]);
}
