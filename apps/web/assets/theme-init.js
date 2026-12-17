// Applies the saved appearance choices before first paint so a chosen theme never flashes the other one.
// Shared by the app (index.html) and every static page (apps/web/pages/build.mjs). It must stay a plain external
// script: the CSP forbids inline scripts. Only reads the kc_theme, kc_motion and kc_text keys listed in PREFS (see the
// privacy page); no data leaves the device. To add a preference, add one line to PREFS.
(function () {
  var r = document.documentElement;
  var PREFS = [
    // [localStorage key, html attribute, allowed values]
    ["kc_theme", "data-theme", ["light", "dark"]],
    ["kc_motion", "data-motion", ["reduce"]],
    ["kc_text", "data-text", ["large", "xl"]]
  ];
  try {
    PREFS.forEach(function (p) {
      var v = localStorage.getItem(p[0]);
      if (v && p[2].indexOf(v) >= 0) r.setAttribute(p[1], v);
    });
  } catch (e) {}
  // Match the browser chrome colour to an explicit choice (otherwise the media-query metas follow the device).
  var t = r.getAttribute("data-theme");
  if (t) {
    var c = t === "dark" ? "#141A22" : "#FAF7F0";
    var m = document.querySelectorAll('meta[name="theme-color"]');
    for (var i = 0; i < m.length; i++) m[i].setAttribute("content", c);
  }
})();
