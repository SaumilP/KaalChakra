// Minimal static server for a built dist/ folder, used by Playwright and Lighthouse CI.
// Applies the same security headers as vercel.json so tests also exercise the real CSP.
// Usage: node serve.mjs <dist> [port]
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize, resolve } from "node:path";

const root = resolve(process.argv[2] ?? "../../dist");
const port = Number(process.argv[3] ?? process.env.PORT ?? 4173);
const types = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2", ".webmanifest": "application/manifest+json", ".ics": "text/calendar", ".txt": "text/plain" };

const vercel = JSON.parse(await readFile(resolve(root, "../vercel.json"), "utf8").catch(() => "{}"));
const headers = {};
for (const rule of vercel.headers ?? []) for (const h of rule.headers) headers[h.key] = h.value;

createServer(async (req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^(\.\.[/\\])+/, "");
  const file = join(root, path.endsWith("/") ? path + "index.html" : path);
  try {
    const body = await readFile(file);
    res.writeHead(200, { ...headers, "content-type": types[extname(file)] ?? "application/octet-stream" });
    res.end(body);
  } catch {
    res.writeHead(404, headers).end("not found");
  }
}).listen(port, () => console.log(`serving ${root} on http://localhost:${port}`));
