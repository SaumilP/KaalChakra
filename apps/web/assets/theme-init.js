// Applies the saved appearance choices before first paint so a chosen theme never flashes the other one.
// Only reads kc_theme and kc_motion (see the privacy page); no data leaves the device.
(function () {
  try {
    var r = document.documentElement;
    var t = localStorage.getItem("kc_theme");
    if (t === "light" || t === "dark") r.setAttribute("data-theme", t);
    if (localStorage.getItem("kc_motion") === "reduce") r.setAttribute("data-motion", "reduce");
  } catch (e) {}
})();
