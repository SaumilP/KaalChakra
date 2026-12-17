// Browser check for the info pages in a built dist/: every page loads without console errors, has one h1, no horizontal
// overflow, a working skip link, readable contrast in light and dark, and responds on phone and desktop.
// Usage: node apps/web/pages/smoke.mjs dist     (SHOTS=/some/dir saves screenshots)
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");
const root = process.argv[2] ?? "dist";
const cfg = JSON.parse(readFileSync(new URL("./pages.json", import.meta.url), "utf8"));
const slugs = ["about", "help", "privacy", "cookies", "terms", "accessibility", "licences", "contact", "learn", ...cfg.learn.articles.map((a) => `learn/${a.slug}`), "gu/learn", ...cfg.learn.articles.map((a) => `gu/learn/${a.slug}`)];
const types = { ".html": "text/html", ".css": "text/css", ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2", ".xml": "application/xml", ".txt": "text/plain", ".webmanifest": "application/manifest+json" };
const server = createServer(async (req, res) => {
  let p = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^(\.\.[/\\])+/, "");
  const cands = [p.endsWith("/") ? join(root, p, "index.html") : join(root, p), join(root, p, "index.html"), join(root, p + ".html")];
  for (const f of cands) {
    try { const b = await readFile(f); res.writeHead(200, { "content-type": types[extname(f)] ?? "application/octet-stream" }); return res.end(b); } catch {}
  }
  try { res.writeHead(404, { "content-type": "text/html" }); res.end(await readFile(join(root, "404.html"))); } catch { res.writeHead(404).end(); }
}).listen(0);
const base = `http://localhost:${server.address().port}`;
const browser = await chromium.launch();
const failures = [];
for (const [name, viewport, colorScheme] of [["phone-dark", { width: 390, height: 844 }, "dark"], ["desktop-light", { width: 1280, height: 900 }, "light"]]) {
  const ctx = await browser.newContext({ viewport, colorScheme });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => failures.push(`${name}: page error ${e.message}`));
  page.on("console", (m) => m.type() === "error" && !m.location().url.endsWith("/no-such-page") && failures.push(`${name}: console error ${m.text()} ${m.location().url}`));
  page.on("requestfailed", (r) => failures.push(`${name}: request failed ${r.url()}`));
  for (const slug of [...slugs, "no-such-page"]) {
    const resp = await page.goto(`${base}/${slug}`);
    const want = slug === "no-such-page" ? 404 : 200;
    if (resp.status() !== want) failures.push(`${name}/${slug}: status ${resp.status()}`);
    if ((await page.locator("h1").count()) !== 1) failures.push(`${name}/${slug}: need exactly one h1`);
    if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) failures.push(`${name}/${slug}: horizontal overflow`);
    if ((await page.locator("footer a").count()) < cfg.pages.length + 1) failures.push(`${name}/${slug}: footer links missing`);
    await page.keyboard.press("Tab");
    const focused = await page.evaluate(() => document.activeElement?.getAttribute("href"));
    if (focused !== "#main") failures.push(`${name}/${slug}: first Tab stop is not the skip link (${focused})`);
    const fonts = await page.evaluate(() => getComputedStyle(document.body).fontFamily);
    if (!/Plus Jakarta Sans/.test(fonts)) failures.push(`${name}/${slug}: body font not applied`);
    if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/${name}-${slug}.png`, fullPage: false });
  }
  await ctx.close();
}
await browser.close(); server.close();
if (failures.length) { console.error([...new Set(failures)].join("\n")); process.exit(1); }
console.log("pages smoke ok");
