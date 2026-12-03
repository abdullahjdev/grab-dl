// Captures README screenshots from the browser preview (mock backend).
//
//   npm run screenshots                 # all scenes
//   npm run screenshots -- queue-dark   # only scenes whose name contains "queue-dark"
//
// Uses Playwright's Chromium, or a local Chrome via CHROME_PATH.

import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";
import { createServer } from "vite";

const OUT = "docs/screenshots";
const VIDEO_URL = "https://www.youtube.com/watch?v=fj0rd4k";
const PLAYLIST_URL = "https://www.youtube.com/playlist?list=PLn0rd1c";

async function fetchUrl(page, url) {
  await page.fill('input[aria-label="Video link"]', url);
  await page.keyboard.press("Enter");
}

async function waitForPreview(page) {
  await page.waitForSelector('section button:has-text("Download")', { timeout: 8000 });
  await page.waitForTimeout(700);
}

const scenes = [
  { name: "empty-light", query: "theme=light" },
  { name: "empty-dark", query: "theme=dark" },
  {
    name: "preview-light",
    query: "theme=light",
    run: async (p) => {
      await fetchUrl(p, VIDEO_URL);
      await waitForPreview(p);
    },
  },
  {
    name: "preview-dark",
    query: "theme=dark",
    run: async (p) => {
      await fetchUrl(p, VIDEO_URL);
      await waitForPreview(p);
    },
  },
  {
    name: "loading-light",
    query: "theme=light&slow=1",
    run: async (p) => {
      await fetchUrl(p, VIDEO_URL);
      await p.waitForTimeout(600);
    },
  },
  {
    name: "playlist-light",
    query: "theme=light",
    run: async (p) => {
      await fetchUrl(p, PLAYLIST_URL);
      await waitForPreview(p);
      await p.click("text=Episode 4: Fishermen of the North");
      await p.click("text=Episode 9: Storm Season");
      await p.waitForTimeout(300);
    },
  },
  { name: "queue-light", query: "theme=light&scene=queue" },
  { name: "queue-dark", query: "theme=dark&scene=queue" },
  {
    name: "completed-dark",
    query: "theme=dark&scene=queue",
    run: async (p) => {
      await p.click('nav button:has-text("Completed")');
      await p.waitForTimeout(500);
    },
  },
  {
    name: "hero-light",
    query: "theme=light&scene=queue&clipboard=https%3A%2F%2Fvimeo.com%2F76979871",
    run: async (p) => {
      await fetchUrl(p, VIDEO_URL);
      await waitForPreview(p);
    },
  },
  {
    name: "hero-dark",
    query: "theme=dark&scene=queue",
    run: async (p) => {
      await fetchUrl(p, VIDEO_URL);
      await waitForPreview(p);
    },
  },
  {
    name: "settings-light",
    query: "theme=light&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.waitForTimeout(600);
    },
  },
  {
    name: "settings-appearance-dark",
    query: "theme=dark&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.click('[role="dialog"] button:has-text("Appearance")');
      await p.waitForTimeout(600);
    },
  },
  {
    name: "settings-speed-light",
    query: "theme=light&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.click('[role="dialog"] button:has-text("Speed")');
      await p.waitForTimeout(600);
    },
  },
  {
    name: "settings-speed-dark",
    query: "theme=dark&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.click('[role="dialog"] button:has-text("Speed")');
      await p.waitForTimeout(600);
    },
  },
  {
    name: "settings-about-light",
    query: "theme=light&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.click('[role="dialog"] button:has-text("About")');
      await p.waitForTimeout(600);
    },
  },
  {
    name: "settings-about-dark",
    query: "theme=dark&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.click('[role="dialog"] button:has-text("About")');
      await p.waitForTimeout(600);
    },
  },
  {
    name: "settings-tools-light",
    query: "theme=light&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.click('[role="dialog"] button:has-text("Tools")');
      await p.waitForTimeout(600);
    },
  },
  {
    name: "ffmpeg-missing-light",
    query: "theme=light&ffmpeg=missing&clipboard=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3Dalp5un",
    run: async (p) => p.waitForTimeout(400),
  },
  {
    name: "error-light",
    query: "theme=light",
    run: async (p) => {
      await fetchUrl(p, "https://www.youtube.com/watch?v=private123");
      await p.waitForSelector("text=Couldn't load this link");
      await p.click("text=Show details");
      await p.waitForTimeout(500);
    },
  },
  {
    name: "phantomjs-needed-light",
    query: "theme=light",
    run: async (p) => {
      await fetchUrl(p, "https://example.com/watch/phantom-demo");
      await p.waitForSelector("text=This site needs an extra component");
      await p.waitForTimeout(500);
    },
  },
  {
    name: "phantomjs-needed-dark",
    query: "theme=dark",
    run: async (p) => {
      await fetchUrl(p, "https://example.com/watch/phantom-demo");
      await p.waitForSelector("text=This site needs an extra component");
      await p.waitForTimeout(500);
    },
  },
  {
    name: "phantomjs-installing-light",
    query: "theme=light",
    run: async (p) => {
      await fetchUrl(p, "https://example.com/watch/phantom-demo");
      await p.click('button:has-text("Install PhantomJS")');
      await p.waitForTimeout(1300);
    },
  },
  {
    name: "settings-tools-dark",
    query: "theme=dark&scene=queue",
    run: async (p) => {
      await p.keyboard.press("Control+Comma");
      await p.click('[role="dialog"] button:has-text("Tools")');
      await p.waitForTimeout(600);
    },
  },
  {
    name: "windows-dark",
    query: "theme=dark&scene=queue&platform=windows&accent=purple",
  },
  {
    name: "narrow-light",
    query: "theme=light&scene=queue",
    viewport: { width: 900, height: 600 },
    run: async (p) => {
      await fetchUrl(p, VIDEO_URL);
      await waitForPreview(p);
    },
  },
];

const filter = process.argv[2];
const server = await createServer({ server: { port: 4173, strictPort: false }, logLevel: "error" });
await server.listen();
const base = server.resolvedUrls.local[0];

const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || undefined });
await mkdir(OUT, { recursive: true });

try {
  for (const scene of scenes) {
    if (filter && !scene.name.includes(filter)) continue;
    const context = await browser.newContext({
      viewport: scene.viewport ?? { width: 1180, height: 760 },
      deviceScaleFactor: 2,
      colorScheme: scene.query.includes("theme=dark") ? "dark" : "light",
    });
    const page = await context.newPage();
    page.on("pageerror", (e) => console.error(`[${scene.name}]`, e.message));
    await page.goto(`${base}?${scene.query}`);
    await page.waitForSelector("aside");
    await page.waitForTimeout(500);
    if (scene.run) await scene.run(page);
    await page.screenshot({ path: `${OUT}/${scene.name}.png` });
    console.log(`✓ ${scene.name}`);
    await context.close();
  }
} finally {
  await browser.close();
  await server.close();
}
