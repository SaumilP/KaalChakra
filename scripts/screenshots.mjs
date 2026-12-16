// Deterministic store screenshots: serves a built dist/ folder and captures the month view and the day sheet in
// both languages and both themes, on a phone and a desktop viewport. Pixels depend on the build and fonts, not on the clock.
// Usage: node scripts/screenshots.mjs [dist] [outDir]        (needs `playwright`, as scripts/smoke.mjs does)
//   dist    built site (trunk build + gen), default "dist"
//   outDir  default "docs/launch/screenshots" (git-ignored; regenerate, do not commit)
// Output: <outDir>/<theme>-<lang>-<device>-<scene>.png  (2 themes x 2 languages x 2 devices x 2 scenes = 16 files)
import { createServer } from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

const root = process.argv[2] ?? "dist";
const out = process.argv[3] ?? "docs/launch/screenshots";
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2", ".webmanifest": "application/manifest+json", ".ics": "text/calendar", ".txt": "text/plain" };
const server = createServer(async (req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^(\.\.[/\\])+/, "");
  try {
    const file = join(root, path.endsWith("/") ? path + "index.html" : path);
    res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" });
    res.end(await readFile(file));
  } catch { res.writeHead(404).end("not found"); }
}).listen(0);
const base = `http://localhost:${server.address().port}/`;

// Fixed date so the month view never depends on today's date; the app reads the real clock, so freeze it.
const FROZEN = new Date("2026-11-09T06:00:00+05:30").getTime(); // Diwali week 2026, Ahmedabad morning
const devices = {
  phone: { viewport: { width: 360, height: 640 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true }, // 1080x1920
  desktop: { viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 },
};
await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const failures = [];
let count = 0;
for (const theme of ["light", "dark"]) for (const lang of ["gu", "en"]) for (const [device, opts] of Object.entries(devices)) {
  const ctx = await browser.newContext({ ...opts, colorScheme: theme, reducedMotion: "reduce", locale: lang === "gu" ? "gu-IN" : "en-IN", timezoneId: "Asia/Kolkata" });
  await ctx.addInitScript(([l, now]) => {
    localStorage.setItem("kc_lang", l);
    localStorage.setItem("kc_city", "ahmedabad");
    const RealDate = Date; // freeze "now" but let timers run
    const offset = now - RealDate.now();
    globalThis.Date = class extends RealDate {
      constructor(...a) { a.length ? super(...a) : super(RealDate.now() + offset); }
      static now() { return RealDate.now() + offset; }
    };
  }, [lang, FROZEN]);
  const page = await ctx.newPage();
  page.on("pageerror", (e) => failures.push(`${theme}-${lang}-${device}: ${e.message}`));
  await page.goto(base);
  await page.waitForSelector(".grid .cell", { timeout: 20000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(500);
  await page.screenshot({ path: join(out, `${theme}-${lang}-${device}-month.png`) }); count++;
  await page.click("button.today"); // selects the frozen "today" and opens its day sheet
  await page.waitForSelector(".sheet");
  await page.waitForTimeout(500);
  await page.screenshot({ path: join(out, `${theme}-${lang}-${device}-day.png`) }); count++;
  await ctx.close();
}
await browser.close(); server.close();
if (failures.length) { console.error(failures.join("\n")); process.exit(1); }
console.log(`wrote ${count} screenshots to ${out}`);
