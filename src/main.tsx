import "@fontsource-variable/inter";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./components/App";
import "./styles/global.css";

// Block the browser's own context menu and reload shortcuts in the desktop app.
if ("__TAURI_INTERNALS__" in window && !import.meta.env.DEV) {
  window.addEventListener("contextmenu", (e) => {
    const t = e.target as HTMLElement;
    if (t.tagName !== "INPUT" && t.tagName !== "TEXTAREA") e.preventDefault();
  });
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
