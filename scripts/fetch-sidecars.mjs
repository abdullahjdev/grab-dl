#!/usr/bin/env node
// Downloads the tools Grab bundles (yt-dlp, ffmpeg + ffprobe, aria2c) for one target,
// verifies their SHA-256 checksums and places them in src-tauri/binaries/ with the
// names Tauri expects for sidecars (<name>-<target triple>[.exe]).
//
//   node scripts/fetch-sidecars.mjs                         # for this machine
//   node scripts/fetch-sidecars.mjs --target universal-apple-darwin
//   node scripts/fetch-sidecars.mjs --force                 # re-download everything
//
// Sources and pinned hashes live in scripts/sidecars.json. Needs curl, plus tar/unzip
// (and lipo + a C++ toolchain on macOS, where aria2 is compiled from source).

import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const manifest = JSON.parse(readFileSync(join(root, "scripts/sidecars.json"), "utf8"));
const outDir = join(root, "src-tauri/binaries");
const cacheDir = join(outDir, ".cache");

const args = process.argv.slice(2);
const force = args.includes("--force");
const targetArg = args[args.indexOf("--target") + 1];
const target = args.includes("--target") && targetArg ? targetArg : hostTriple();

/** Platform keys tried in order for each target triple. */
const PLATFORMS = {
  "x86_64-unknown-linux-gnu": [["linux-x64"]],
  "x86_64-pc-windows-msvc": [["windows-x64"]],
  "aarch64-apple-darwin": [["macos-arm64", "macos-universal"]],
  "x86_64-apple-darwin": [["macos-x64", "macos-universal"]],
  // Universal: one universal artifact, or arm64 + x64 artifacts merged with lipo.
  "universal-apple-darwin": [["macos-universal"], ["macos-arm64", "macos-x64"]],
};

// Linux packages install sidecars into /usr/bin, so they get a prefix there to avoid
// clashing with system packages (see src-tauri/tauri.sidecars.linux.conf.json).
const PREFIX = target.includes("linux") ? "grab-" : "";
const EXE = target.includes("windows") ? ".exe" : "";
const OUTPUTS = { "yt-dlp": ["yt-dlp"], ffmpeg: ["ffmpeg", "ffprobe"], aria2: ["aria2c"] };

function hostTriple() {
  const out = execFileSync("rustc", ["-vV"], { encoding: "utf8" });
  return out.match(/^host: (.+)$/m)[1].trim();
}

function log(msg) {
  console.log(`[sidecars] ${msg}`);
}

function run(cmd, cmdArgs, opts = {}) {
  const r = spawnSync(cmd, cmdArgs, { stdio: "inherit", ...opts });
  if (r.status !== 0) throw new Error(`${cmd} ${cmdArgs.join(" ")} failed (${r.status ?? r.error})`);
}

function sha256(file) {
  return createHash("sha256").update(readFileSync(file)).digest("hex");
}

/** Downloads with curl (honours HTTPS_PROXY) and returns the final URL after redirects. */
function download(url, dest) {
  mkdirSync(dirname(dest), { recursive: true });
  const tmp = `${dest}.tmp`;
  const finalUrl = execFileSync(
    "curl",
    ["-fsSL", "--retry", "3", "--connect-timeout", "20", "-o", tmp, "-w", "%{url_effective}", url],
    { encoding: "utf8" },
  ).trim();
  renameSync(tmp, dest);
  return finalUrl;
}

function fetchText(url) {
  return execFileSync("curl", ["-fsSL", "--retry", "3", url], { encoding: "utf8" });
}

function expectedHash(artifact, finalUrl) {
  if (artifact.sha256) return artifact.sha256.toLowerCase();
  if (artifact.sha256Url) {
    const text = fetchText(artifact.sha256Url.replace("{resolved}", finalUrl));
    const hash = text.trim().split(/\s+/)[0]?.toLowerCase();
    if (!/^[0-9a-f]{64}$/.test(hash ?? "")) throw new Error(`No checksum found at ${artifact.sha256Url}`);
    log(`  checksum from publisher: ${hash}`);
    return hash;
  }
  throw new Error(`No checksum configured for ${artifact.url}`);
}

/** Fetches + verifies an artifact and returns { output name → extracted file path }. */
function materialize(tool, platform, artifact, index) {
  const name = artifact.url.split("/").pop();
  const work = join(cacheDir, tool, platform, String(index));
  const file = join(work, name);
  let finalUrl = artifact.url;
  if (force || !existsSync(file) || (artifact.sha256 && sha256(file) !== artifact.sha256)) {
    rmSync(work, { recursive: true, force: true });
    log(`  downloading ${artifact.url}`);
    finalUrl = download(artifact.url, file);
  }
  const want = expectedHash(artifact, finalUrl);
  const got = sha256(file);
  if (got !== want) {
    rmSync(file, { force: true });
    throw new Error(`Checksum mismatch for ${name}\n  expected ${want}\n  got      ${got}`);
  }
  log(`  verified ${name}`);

  const extracted = join(work, "x");
  const outputs = {};
  switch (artifact.kind) {
    case "raw":
      for (const out of Object.keys(artifact.outputs)) outputs[out] = file;
      return outputs;
    case "tar.xz":
      rmSync(extracted, { recursive: true, force: true });
      mkdirSync(extracted, { recursive: true });
      run("tar", ["-xJf", file, "-C", extracted]);
      break;
    case "zip":
      rmSync(extracted, { recursive: true, force: true });
      mkdirSync(extracted, { recursive: true });
      if (process.platform === "win32") run("tar", ["-xf", file, "-C", extracted]);
      else run("unzip", ["-o", "-q", file, "-d", extracted]);
      break;
    case "build-aria2-macos": {
      const arch = platform === "macos-arm64" ? "arm64" : "x86_64";
      const built = join(work, `aria2c-${arch}`);
      if (force || !existsSync(built)) run("bash", [join(root, "scripts/build-aria2-macos.sh"), file, arch, built]);
      for (const out of Object.keys(artifact.outputs)) outputs[out] = built;
      return outputs;
    }
    default:
      throw new Error(`Unknown artifact kind ${artifact.kind}`);
  }
  for (const [out, inner] of Object.entries(artifact.outputs)) {
    const p = join(extracted, inner);
    if (!existsSync(p)) throw new Error(`${inner} not found in ${name}`);
    outputs[out] = p;
  }
  return outputs;
}

function collect(tool, platform) {
  const artifacts = manifest.tools[tool].platforms[platform];
  if (!artifacts) return null;
  const outputs = {};
  artifacts.forEach((a, i) => Object.assign(outputs, materialize(tool, platform, a, i)));
  return outputs;
}

// A universal macOS build compiles each architecture separately, and each half looks for
// sidecars under its own triple. Universal (fat) binaries run on both, so place them under
// all three names.
const PLACE_TRIPLES =
  target === "universal-apple-darwin"
    ? ["universal-apple-darwin", "aarch64-apple-darwin", "x86_64-apple-darwin"]
    : [target];

function place(src, out) {
  mkdirSync(outDir, { recursive: true });
  for (const triple of PLACE_TRIPLES) {
    const dest = join(outDir, `${PREFIX}${out}-${triple}${EXE}`);
    copyFileSync(src, dest);
    if (process.platform !== "win32") chmodSync(dest, 0o755);
    log(`  → ${dest.replace(root + "/", "")} (${(statSync(dest).size / 1e6).toFixed(1)} MB)`);
  }
}

const plans = PLATFORMS[target];
if (!plans) {
  console.error(`Unsupported target ${target}. Supported: ${Object.keys(PLATFORMS).join(", ")}`);
  process.exit(1);
}
log(`target ${target}`);

const versions = {};
for (const tool of Object.keys(manifest.tools)) {
  log(`${tool} ${manifest.tools[tool].version}`);
  versions[tool] = manifest.tools[tool].version;
  let done = false;
  for (const keys of plans) {
    if (keys.length === 2 && target === "universal-apple-darwin") {
      // Merge per-architecture builds into one universal binary.
      const [arm, x64] = keys.map((k) => collect(tool, k));
      if (!arm || !x64) continue;
      for (const out of OUTPUTS[tool]) {
        const merged = join(cacheDir, tool, `universal-${out}`);
        run("lipo", ["-create", "-output", merged, arm[out], x64[out]]);
        place(merged, out);
      }
      done = true;
      break;
    }
    const key = keys.find((k) => manifest.tools[tool].platforms[k]);
    if (!key) continue;
    const outputs = collect(tool, key);
    for (const out of OUTPUTS[tool]) {
      if (!outputs[out]) throw new Error(`${tool}: ${out} missing for ${key}`);
      place(outputs[out], out);
    }
    done = true;
    break;
  }
  if (!done) throw new Error(`${tool}: no build configured for ${target}`);
}

writeFileSync(join(outDir, `versions-${target}.json`), JSON.stringify(versions, null, 2) + "\n");
log("done");
