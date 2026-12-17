// Applies the saved appearance choices before first paint so a chosen theme never flashes the other one.
// Only reads kc_theme, kc_motion and kc_text (see the privacy page); no data leaves the device.
(function () {
  try {
    var r = document.documentElement;
    var t = localStorage.getItem("kc_theme");
    if (t === "light" || t === "dark") r.setAttribute("data-theme", t);
    var x = localStorage.getItem("kc_text");
    if (x === "large" || x === "xl") r.setAttribute("data-text", x);
    if (localStorage.getItem("kc_motion") === "reduce") r.setAttribute("data-motion", "reduce");
  } catch (e) {}
})();
