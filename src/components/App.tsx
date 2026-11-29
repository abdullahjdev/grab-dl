import { useEffect, useState } from "react";
import { useAppearance } from "../hooks/useAppearance";
import { useApp } from "../store";
import s from "./App.module.css";
import { Banners } from "./Banners";
import { Preview } from "./Preview";
import { CompletedView, DownloadsView } from "./Queue";
import { SettingsSheet } from "./SettingsSheet";
import { Sidebar } from "./Sidebar";
import { Toasts } from "./Toasts";
import { Toolbar } from "./Toolbar";
import { UrlBar } from "./UrlBar";

export function App() {
  const init = useApp((st) => st.init);
  const settings = useApp((st) => st.settings);
  const platform = useApp((st) => st.app?.platform);
  const view = useApp((st) => st.view);
  const openSettings = useApp((st) => st.openSettings);
  const [scrolled, setScrolled] = useState(false);
  const [query, setQuery] = useState("");

  useAppearance(settings?.theme, settings?.accent, platform);

  useEffect(() => {
    void init();
  }, [init]);

  // ⌘, / Ctrl+, opens Settings; ⌘1 / ⌘2 switch views.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey)) return;
      if (e.key === ",") {
        e.preventDefault();
        openSettings();
      } else if (e.key === "1" || e.key === "2") {
        e.preventDefault();
        useApp.getState().setView(e.key === "1" ? "downloads" : "completed");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [openSettings]);

  if (!settings) return <div className={s.app} />;

  return (
    <div className={s.app}>
      <Sidebar />
      <main className={s.main}>
        <Toolbar scrolled={scrolled} query={query} onQuery={setQuery} />
        <div className={s.scroll} onScroll={(e) => setScrolled(e.currentTarget.scrollTop > 4)}>
          <div className={s.content}>
            <UrlBar />
            <Banners />
            <Preview />
            {view === "downloads" ? <DownloadsView /> : <CompletedView query={query} />}
          </div>
        </div>
      </main>
      <SettingsSheet />
      <Toasts />
    </div>
  );
}
