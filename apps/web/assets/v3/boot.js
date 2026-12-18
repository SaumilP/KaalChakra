// Loads the v3 WebGL hero on demand. Leptos renders `canvas.v3-gl` on the Today page; when it appears this script fetches
// hero.js (same origin, CSP-safe) and mounts it, and unmounts when the canvas leaves the page. Other pages never load Three.js.
(function () {
  var loading = false, mounted = new WeakMap();
  function ensure(cb) {
    if (window.__kcV3) return cb();
    if (loading) return;
    loading = true;
    var s = document.createElement("script");
    s.src = "/v3/hero.js?v=1"; s.async = true;
    s.onload = function () { loading = false; cb(); };
    s.onerror = function () { loading = false; };
    document.head.appendChild(s);
  }
  function scan() {
    var cs = document.querySelectorAll("canvas.v3-gl");
    for (var i = 0; i < cs.length; i++) {
      (function (c) {
        if (mounted.has(c)) return;
        mounted.set(c, null);
        ensure(function () { try { mounted.set(c, window.__kcV3.mount(c)); } catch (e) { /* keep the SVG wheel */ } });
      })(cs[i]);
    }
  }
  new MutationObserver(scan).observe(document.documentElement, { childList: true, subtree: true });
  scan();
})();
