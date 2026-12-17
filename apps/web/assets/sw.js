// KaalChakra service worker: the app shell works offline; data files are cached as they are used.
// Pages and data go to the network first (with a short wait) so a deploy shows up on the next open and a stalled
// mobile connection falls back to the cache instead of hanging. Hashed js/wasm/css are immutable, so cache first.
const SHELL = "kc-shell-v3";
const DATA = "kc-data-v3";
const WAIT_MS = 4000;
const HASHED = /-[0-9a-f]{16}[\w.-]*\.(?:js|wasm|css)$/;

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(SHELL).then((c) => c.addAll(["/", "/manifest.webmanifest", "/icons/icon.svg?v=2"])));
  self.skipWaiting();
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => ![SHELL, DATA].includes(k)).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

// Resolve with `cached` if the network has not answered after WAIT_MS; otherwise with the network answer.
// With nothing cached, wait for the network (the page itself times out and offers a retry).
function networkFirst(req, cacheName, key, after) {
  const net = fetch(req).then((res) => {
    if (res.ok) {
      // Clone synchronously: cloning later fails once the page has consumed the body.
      const copy = res.clone();
      caches
        .open(cacheName)
        .then((c) => c.put(key, copy))
        .then(() => after && after())
        .catch(() => {});
    }
    return res;
  });
  return caches.match(key).then((hit) => {
    if (!hit) return net;
    const slow = new Promise((resolve) => setTimeout(() => resolve(hit), WAIT_MS));
    return Promise.race([net.catch(() => hit), slow]);
  });
}

// Drop cached js/wasm/css that the newest page no longer references, so old builds do not pile up. The page names
// its scripts and the loader script names the wasm and the rest, so read both.
const REF = /\/[\w.-]+-[0-9a-f]{16}[\w.-]*\.(?:js|wasm|css)/g;
async function prune() {
  const c = await caches.open(SHELL);
  const page = await c.match("/");
  if (!page) return;
  const live = new Set((await page.text()).match(REF) || []);
  if (!live.size) return;
  for (const p of [...live].filter((p) => p.endsWith(".js"))) {
    const js = await c.match(p);
    if (js) for (const m of (await js.text()).match(REF) || []) live.add(m);
  }
  for (const r of await c.keys()) {
    const p = new URL(r.url).pathname;
    if (HASHED.test(p) && !live.has(p)) await c.delete(r);
  }
}

self.addEventListener("fetch", (e) => {
  const req = e.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== location.origin) return;
  if (url.pathname.startsWith("/api/")) {
    e.respondWith(networkFirst(req, DATA, req, null));
    return;
  }
  if (req.mode === "navigate") {
    // The app is one page behind a hash router, so every route shares the "/" entry; other pages cache by URL.
    const key = url.pathname === "/" || url.pathname === "/index.html" ? "/" : req;
    e.respondWith(networkFirst(req, SHELL, key, key === "/" ? prune : null));
    return;
  }
  // Fonts, icons, hashed js/wasm/css: cache first, refresh in the background.
  e.respondWith(
    caches.match(req).then((hit) => {
      const net = fetch(req).then((res) => {
        if (res.ok) {
          const copy = res.clone();
          caches.open(SHELL).then((c) => c.put(req, copy));
        }
        return res;
      });
      if (hit) {
        net.catch(() => {});
        return hit;
      }
      return net;
    }),
  );
});
