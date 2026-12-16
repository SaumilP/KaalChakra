// Browser smoke test: serves a built dist/ folder, loads it in headless Chromium (light and dark, Gujarati and
// English, phone and desktop) and fails on console errors, missing elements or horizontal overflow.
// Usage: node scripts/smoke.mjs dist      (needs `playwright`, already present in the dev container)
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright"); // CommonJS resolution honours NODE_PATH and global installs

const root = process.argv[2] ?? "dist";
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2", ".webmanifest": "application/manifest+json", ".ics": "text/calendar", ".txt": "text/plain" };
// Serve with the production CSP from vercel.json so any inline script or style (a CSP violation) fails the run.
const vercel = JSON.parse(readFileSync("vercel.json", "utf8"));
const csp = vercel.headers.flatMap((r) => r.headers).find((h) => h.key === "Content-Security-Policy").value
  .replace(/;?\s*upgrade-insecure-requests/, ""); // localhost is plain http
const server = createServer(async (req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^(\.\.[/\\])+/, "");
  try {
    const file = join(root, path.endsWith("/") ? path + "index.html" : path);
    const body = await readFile(file); // read first so a missing file gets a clean 404, not a 200 header
    res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream", "content-security-policy": csp });
    res.end(body);
  } catch { res.writeHead(404).end("not found"); }
}).listen(0);
const base = `http://localhost:${server.address().port}/`;

const browser = await chromium.launch();
const failures = [];
for (const [name, viewport, colorScheme, lang] of [
  ["phone-dark-gu", { width: 390, height: 844 }, "dark", "gu"],
  ["desktop-light-en", { width: 1280, height: 900 }, "light", "en"],
]) {
  const ctx = await browser.newContext({ viewport, colorScheme });
  await ctx.addInitScript((l) => localStorage.setItem("kc_lang", l), lang);
  const page = await ctx.newPage();
  page.on("pageerror", (e) => failures.push(`${name}: page error ${e.message}`));
  page.on("console", (m) => m.type() === "error" && failures.push(`${name}: console error ${m.text()}`));
  await page.goto(base + "#/month");
  try {
    await page.waitForSelector(".grid .cell", { timeout: 15000 });
    await page.click(".cell:not(.blank)");
    await page.waitForSelector(".sheet");
  } catch (e) { failures.push(`${name}: app did not render (${e.message.split("\n")[0]})`); }
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
  if (overflow) failures.push(`${name}: horizontal overflow`);
  await ctx.close();
}
await browser.close(); server.close();
if (failures.length) { console.error(failures.join("\n")); process.exit(1); }
console.log("smoke ok");
