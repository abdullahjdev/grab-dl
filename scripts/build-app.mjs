#!/usr/bin/env node
// Builds the installers with every tool bundled:
//   1. fetches + verifies the sidecars for the target (scripts/fetch-sidecars.mjs)
//   2. runs `tauri build` with the matching sidecar config
//
//   npm run build:app                                    # this machine
//   npm run build:app -- --target universal-apple-darwin # extra args go to `tauri build`

import { execFileSync, spawnSync } from "node:child_process";

const args = process.argv.slice(2);
const i = args.indexOf("--target");
const target = i >= 0 ? args[i + 1] : execFileSync("rustc", ["-vV"], { encoding: "utf8" }).match(/^host: (.+)$/m)[1].trim();
const config = target.includes("linux") ? "src-tauri/tauri.sidecars.linux.conf.json" : "src-tauri/tauri.sidecars.conf.json";

function run(cmd, cmdArgs) {
  const r = spawnSync(cmd, cmdArgs, { stdio: "inherit", shell: process.platform === "win32" });
  if (r.status !== 0) process.exit(r.status ?? 1);
}

run("node", ["scripts/fetch-sidecars.mjs", "--target", target]);
run("npx", ["tauri", "build", "--config", config, ...args]);
