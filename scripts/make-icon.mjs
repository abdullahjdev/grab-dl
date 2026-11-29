// Renders assets/app-icon.svg to assets/app-icon.png (1024x1024) for `tauri icon`.
// Requires `rsvg-convert` (librsvg) on PATH.
import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";

execFileSync("rsvg-convert", ["-w", "1024", "-h", "1024", "assets/app-icon.svg", "-o", "assets/app-icon.png"], {
  stdio: "inherit",
});
copyFileSync("assets/app-icon.svg", "public/icon.svg");
console.log("assets/app-icon.png written");
