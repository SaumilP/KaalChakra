// Renders the English-only info pages (about, help, privacy, ...) into static HTML.
//   node apps/web/pages/build.mjs dist            writes dist/<slug>/index.html, 404.html, sitemap.xml, robots.txt, pages.css
//   node apps/web/pages/build.mjs --check         builds into a temp folder and validates it (used by scripts/check.sh)
// No dependencies; runs on any Node 18+ (Vercel has one). SITE_URL overrides the canonical origin from pages.json.
import { readFileSync, writeFileSync, mkdirSync, mkdtempSync, rmSync, existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const cfg = JSON.parse(readFileSync(join(here, "pages.json"), "utf8"));
const site = (process.env.SITE_URL || cfg.site).replace(/\/$/, "");
const REPO = "https://github.com/SaumilP/KaalChakra";
const arg = process.argv[2] ?? "dist";
const check = arg === "--check";
const out = check ? mkdtempSync(join(tmpdir(), "kc-pages-")) : arg;

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;");
const read = (slug) => readFileSync(join(here, "content", `${slug}.html`), "utf8");
// Hashed file name: vercel.json serves *.css as immutable for a year, so the name must change with the content.
const cssText = readFileSync(join(here, "pages.css"));
const cssName = `pages.${createHash("sha256").update(cssText).digest("hex").slice(0, 10)}.css`;
const updated = readFileSync(join(here, "content", "UPDATED"), "utf8").trim();

function layout({ slug, title, description, body, noindex = false }) {
  const path = slug ? `/${slug}` : "";
  const url = `${site}${path}`;
  const fullTitle = `${title} · KaalChakra`;
  const footerLinks = [`<a href="/learn">Learn</a>`, ...cfg.pages.map((p) => `<a href="/${p.slug}">${esc(p.footer)}</a>`)].join("\n        ");
  return `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <title>${esc(fullTitle)}</title>
  <meta name="description" content="${esc(description)}">
  ${noindex ? '<meta name="robots" content="noindex">' : `<link rel="canonical" href="${url}">`}
  <meta name="theme-color" content="#FAF7F0" media="(prefers-color-scheme: light)">
  <meta name="theme-color" content="#141A22" media="(prefers-color-scheme: dark)">
  <meta property="og:type" content="website">
  <meta property="og:site_name" content="KaalChakra">
  <meta property="og:title" content="${esc(fullTitle)}">
  <meta property="og:description" content="${esc(description)}">
  <meta property="og:url" content="${url}">
  <meta property="og:image" content="${site}/icons/icon-512.png">
  <meta name="twitter:card" content="summary">
  <meta name="twitter:title" content="${esc(fullTitle)}">
  <meta name="twitter:description" content="${esc(description)}">
  <meta name="twitter:image" content="${site}/icons/icon-512.png">
  <link rel="icon" type="image/svg+xml" href="/icons/icon.svg">
  <link rel="apple-touch-icon" href="/icons/apple-touch-icon.png">
  <link rel="manifest" href="/manifest.webmanifest">
  <link rel="stylesheet" href="/${cssName}">
</head>
<body>
  <a class="skip" href="#main">Skip to content</a>
  <header class="top">
    <a class="brand" href="/"><img src="/icons/icon.svg" width="36" height="36" alt=""><span><strong>KaalChakra</strong> <span class="gu" lang="gu">કાળચક્ર</span></span></a>
    <nav aria-label="Primary"><a href="/">Open calendar</a><a href="/learn">Learn</a><a href="/help">Help</a><a href="/about">About</a></nav>
  </header>
  <main id="main" class="page">
${body}
  </main>
  <footer class="foot">
    <nav aria-label="Footer">
        ${footerLinks}
        <a href="${REPO}" rel="noopener">Source code</a>
    </nav>
    <p>KaalChakra is free, open-source (AGPL-3.0-or-later) and non-commercial. No ads, no tracking.</p>
  </footer>
</body>
</html>
`;
}

const write = (rel, text) => { const f = join(out, rel); mkdirSync(dirname(f), { recursive: true }); writeFileSync(f, text); };

for (const p of cfg.pages) {
  const body = `    <h1>${esc(p.title)}</h1>\n    <p class="meta">Last updated ${updated}</p>\n${read(p.slug)}`;
  write(`${p.slug}/index.html`, layout({ ...p, body }));
}
write("404.html", layout({ slug: "", title: "Page not found", description: "This page does not exist on KaalChakra. Use the links below to find the calendar, help and about pages.", noindex: true,
  body: `    <h1>Page not found</h1>\n    <p>That address does not exist. Try the <a href="/">calendar</a>, the <a href="/help">help page</a> or the links below.</p>` }));


// ---- knowledge library: /learn and /learn/<slug>, plus learn/index.json for the app's search ----
const learn = cfg.learn;
const readLearn = (slug) => readFileSync(join(here, "content", "learn", `${slug}.html`), "utf8");
const minutes = (html) => Math.max(1, Math.round(html.replace(/<[^>]+>/g, " ").split(/\s+/).filter(Boolean).length / 200));
const topicSlug = (t) => t.toLowerCase().replace(/[^a-z]+/g, "-").replace(/^-|-$/g, "");
const learnIndexBody = `    <h1>${esc(learn.title)}</h1>
    <p class="meta">Last updated ${updated}</p>
    <p>Short, plain-language guides to the ideas behind the calendar. They describe the common conventions; for religious use, confirm with your family priest or almanac.</p>
    <ul class="toc">${learn.topics.map((t) => `<li><a href="#${topicSlug(t)}">${esc(t)}</a></li>`).join("")}</ul>
${learn.topics.map((t) => `    <h2 id="${topicSlug(t)}">${esc(t)}</h2>
    <ul class="guides">
${learn.articles.filter((a) => a.topic === t).map((a) => `      <li><a href="/learn/${a.slug}"><strong>${esc(a.title)}</strong></a><br><span>${esc(a.summary)}</span></li>`).join("\n")}
    </ul>`).join("\n")}`;
write("learn/index.html", layout({ slug: "learn", title: learn.title, description: learn.description, body: learnIndexBody }));
learn.articles.forEach((a, i) => {
  const html = readLearn(a.slug);
  const heads = [...html.matchAll(/<h2 id="([^"]+)">([^<]+)<\/h2>/g)];
  const toc = heads.length ? `    <ul class="toc" aria-label="In this guide">${heads.map(([, id, t]) => `<li><a href="#${id}">${t}</a></li>`).join("")}</ul>\n` : "";
  const prev = learn.articles[i - 1], next = learn.articles[i + 1];
  const pager = `    <nav class="pager" aria-label="More guides">${prev ? `<a href="/learn/${prev.slug}">&larr; ${esc(prev.title)}</a>` : "<span></span>"}${next ? `<a href="/learn/${next.slug}">${esc(next.title)} &rarr;</a>` : "<span></span>"}</nav>`;
  const body = `    <p class="crumbs"><a href="/learn">Learn</a> &rsaquo; ${esc(a.topic)}</p>
    <h1>${esc(a.title)}</h1>
    <p class="meta">${esc(a.topic)} &middot; ${minutes(html)} min read &middot; Last updated ${updated}</p>
${toc}${html}
    <p class="callout">Written for KaalChakra from standard Panchang conventions. Traditions differ; confirm with your family priest or almanac for religious use. Spotted a mistake? <a href="/contact">Tell us</a>.</p>
${pager}`;
  write(`learn/${a.slug}/index.html`, layout({ slug: `learn/${a.slug}`, title: a.title, description: a.description, body }));
});
write("learn/index.json", JSON.stringify(learn.articles.map(({ slug, title, summary, topic }) => ({ slug, title, summary, topic }))));

const urls = ["", "/learn", ...learn.articles.map((a) => `/learn/${a.slug}`), ...cfg.pages.map((p) => `/${p.slug}`)];
write("sitemap.xml", `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.map((u) => `  <url><loc>${site}${u || "/"}</loc><lastmod>${updated}</lastmod></url>`).join("\n")}\n</urlset>\n`);
write("robots.txt", `User-agent: *\nAllow: /\nDisallow: /api/\nDisallow: /ics/\n\nSitemap: ${site}/sitemap.xml\n`);
write(cssName, cssText.toString());

if (!check) { console.log(`pages: wrote ${cfg.pages.length + 1 + learn.articles.length} pages + 404, sitemap.xml, robots.txt to ${out}/`); process.exit(0); }

// ---- validation (fast gate) ----
const problems = [];
const known = new Set(["/", "/learn", ...learn.articles.map((a) => `/learn/${a.slug}`), ...cfg.pages.map((p) => `/${p.slug}`)]);
const passthrough = [`/${cssName}`, "/learn/index.json", "/api/", "/ics/", "/icons/", "/fonts/", "/manifest.webmanifest", "/sitemap.xml", "/robots.txt"];
const allowedExternal = [REPO];
const files = [...cfg.pages.map((p) => `${p.slug}/index.html`), "learn/index.html", ...learn.articles.map((a) => `learn/${a.slug}/index.html`), "404.html"];
const titles = new Set();
for (const f of files) {
  const html = readFileSync(join(out, f), "utf8");
  const bad = (m) => problems.push(`${f}: ${m}`);
  if (/\sstyle\s*=/i.test(html)) bad("inline style attribute (CSP forbids it)");
  if (/<script[\s>]/i.test(html)) bad("script tag (pages are script-free)");
  for (const [tag] of html.matchAll(/<(link|img|iframe|source)\b[^>]*>/gi)) {
    if (/(src|href)="https?:/i.test(tag) && !/rel="canonical"/.test(tag)) bad(`third-party resource: ${tag}`);
  }
  if (!/<title>[^<]{10,}/.test(html)) bad("missing title");
  const t = html.match(/<title>([^<]*)/)?.[1]; if (titles.has(t)) bad("duplicate title"); titles.add(t);
  const d = html.match(/name="description" content="([^"]*)"/)?.[1] ?? "";
  if (d.length < 50 || d.length > 175) bad(`description length ${d.length} (want 50-175)`);
  if ((html.match(/<h1[\s>]/g) || []).length !== 1) bad("need exactly one h1");
  if (f !== "404.html" && !html.includes('rel="canonical"')) bad("missing canonical");
  for (const [, href] of html.matchAll(/<a [^>]*href="([^"]+)"/g)) {
    if (href.startsWith("#") || href.startsWith("mailto:")) continue;
    if (/^https?:/.test(href)) { if (!allowedExternal.some((a) => href.startsWith(a))) bad(`external link not on allow-list: ${href}`); continue; }
    const p = href.split("#")[0].split("?")[0];
    if (!known.has(p) && !passthrough.some((x) => p.startsWith(x))) bad(`broken internal link ${href}`);
  }
  for (const [, id] of html.matchAll(/href="#([^"]+)"/g)) if (!html.includes(`id="${id}"`)) bad(`missing anchor #${id}`);
  if (/\b(TODO|FIXME|lorem)\b/i.test(html)) bad("placeholder text");
}
const css = cssText.toString();
if (/url\(\s*["']?https?:|@import/i.test(css)) problems.push("pages.css: remote import or url()");
rmSync(out, { recursive: true, force: true });
if (problems.length) { console.error(problems.join("\n")); process.exit(1); }
console.log(`ok: ${files.length} pages valid`);
