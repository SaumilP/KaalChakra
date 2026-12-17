// Registers the service worker and rescues a page that never started (for example a stale cached shell whose
// hashed files are gone, or a wasm download that stalled): after a while with no app on screen, drop the service
// worker and caches and load fresh, once. Touches no personal data and stores nothing.
(function () {
  var RECOVER = "kc_recover=1";
  var retried = location.search.indexOf(RECOVER) !== -1;
  if ("serviceWorker" in navigator) {
    window.addEventListener("load", function () {
      navigator.serviceWorker.register("/sw.js").catch(function () {});
    });
  }
  function started() {
    return !!document.getElementById("main");
  }
  function rescue() {
    if (started() || retried) return;
    var wipe = [];
    if ("serviceWorker" in navigator) {
      wipe.push(
        navigator.serviceWorker.getRegistrations().then(function (rs) {
          return Promise.all(rs.map(function (r) { return r.unregister(); }));
        }),
      );
    }
    if (window.caches) {
      wipe.push(caches.keys().then(function (ks) { return Promise.all(ks.map(function (k) { return caches.delete(k); })); }));
    }
    Promise.all(wipe).catch(function () {}).then(function () {
      location.replace(location.pathname + "?" + RECOVER + location.hash);
    });
  }
  if (retried) {
    var tidy = function () {
      if (started()) history.replaceState(null, "", location.pathname + location.hash);
      else setTimeout(tidy, 1000);
    };
    setTimeout(tidy, 1000);
  }
  setTimeout(rescue, 15000);
})();
