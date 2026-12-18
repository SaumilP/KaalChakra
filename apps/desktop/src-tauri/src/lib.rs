//! KaalChakra desktop shell. The window shows the same web UI as the site (bundled, so it works offline); this crate adds
//! the tray "today" menu, local notifications, deep links and single-instance behaviour. All decisions live in
//! `app-core` (tested without a display); this file only wires them to Tauri.

use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use app_core::{
    due_reminders, load, parse_deep_link, tray_summary, years_around, DataSet, DesktopPrefs,
    TraySummary,
};
use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_notification::NotificationExt;

/// Runs inside the page before the app starts. It reports the two settings the web UI already stores (`kc_city`,
/// `kc_lang`) to the shell so the tray and the notifications follow the UI. Nothing else leaves the page.
const INIT_SCRIPT: &str = r#"
(function () {
  var send = function () {
    try {
      window.__TAURI_INTERNALS__.invoke("sync_prefs", {
        city: window.localStorage.getItem("kc_city"),
        lang: window.localStorage.getItem("kc_lang"),
      });
    } catch (e) {}
  };
  var original = Storage.prototype.setItem;
  Storage.prototype.setItem = function (key) {
    var r = original.apply(this, arguments);
    if (key === "kc_city" || key === "kc_lang") send();
    return r;
  };
  window.addEventListener("DOMContentLoaded", send);
})();
"#;

const TICK: Duration = Duration::from_secs(30);

/// What the tray currently shows, to avoid rebuilding the menu when nothing changed.
#[derive(PartialEq)]
struct Shown {
    lang: String,
    notifications: bool,
    summary: Option<TraySummary>,
}

struct Shell {
    prefs: DesktopPrefs,
    data: Option<DataSet>,
    /// City and first year the data was loaded for.
    loaded: Option<(String, i32)>,
    last_checked: i64,
    tray: Option<TrayIcon>,
    shown: Option<Shown>,
}

struct State(Mutex<Shell>);

fn now_minutes() -> i64 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    (secs / 60) as i64
}

fn prefs_file(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join("desktop.json"))
}

fn save_prefs(app: &AppHandle, prefs: &DesktopPrefs) {
    if let Some(path) = prefs_file(app) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // Write then rename, so a crash never leaves a truncated settings file.
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, prefs.to_json()).is_ok() {
            let _ = std::fs::rename(tmp, path);
        }
    }
}

/// Read a file of the bundled static API (the same files the web UI fetches). Tauri answers an unknown path with the
/// app's `index.html` (single-page fallback), so anything that is not JSON counts as missing.
fn read_asset(app: &AppHandle, path: &str) -> Option<Vec<u8>> {
    app.asset_resolver()
        .get(format!("/{path}"))
        .map(|a| a.bytes.to_vec())
        .filter(|b| b.first().is_some_and(|c| matches!(c, b'{' | b'[')))
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Open a `kaalchakra://` link. The route is validated by `app-core`; it is JSON-encoded before it reaches the page.
fn open_link(app: &AppHandle, url: &str) {
    let Some(route) = parse_deep_link(url) else {
        return;
    };
    show_main(app);
    if let (Some(w), Ok(hash)) = (
        app.get_webview_window("main"),
        serde_json::to_string(&route.hash()),
    ) {
        let _ = w.eval(format!("window.location.hash = {hash};"));
    }
}

fn build_and_set_menu(app: &AppHandle, tray: &TrayIcon, shown: &Shown, prefs: &DesktopPrefs) {
    let l = |k| prefs.label(k);
    let build = || -> tauri::Result<()> {
        let mut menu = MenuBuilder::new(app);
        let line =
            |id: &str, text: &str| MenuItemBuilder::with_id(id, text).enabled(false).build(app);
        let title = match &shown.summary {
            Some(s) => s.title.clone(),
            None => l("app_name").to_string(),
        };
        menu = menu.item(&line("title", &title)?);
        if let Some(s) = &shown.summary {
            menu = menu.item(&line("panchang", &s.panchang_line)?);
            if let Some(f) = &s.festival_line {
                menu = menu.item(&line("festival", f)?);
            }
            menu = menu
                .item(&line("rahu", &s.rahu_line)?)
                .item(&line("sun", &s.sun_line)?);
        }
        let open = MenuItemBuilder::with_id("open", l("open_app")).build(app)?;
        let notif = CheckMenuItemBuilder::with_id("notifications", l("notifications_on"))
            .checked(shown.notifications)
            .build(app)?;
        let quit = MenuItemBuilder::with_id("quit", l("quit")).build(app)?;
        let menu = menu
            .separator()
            .item(&open)
            .item(&notif)
            .separator()
            .item(&quit)
            .build()?;
        tray.set_menu(Some(menu))?;
        tray.set_tooltip(Some(title))?;
        Ok(())
    };
    let _ = build();
}

/// One pass: reload data when the city or year changed, refresh the tray, fire due notifications.
fn tick(app: &AppHandle) {
    let state = app.state::<State>();
    let now = now_minutes();
    let (due, prefs) = {
        let mut sh = state.0.lock().unwrap_or_else(|e| e.into_inner());
        let years = years_around(now);
        let key = (sh.prefs.city.clone(), years[0]);
        if sh.loaded.as_ref() != Some(&key) {
            let read = |p: &str| read_asset(app, p);
            sh.data = load(&read, &sh.prefs.city, &years)
                .map_err(|e| eprintln!("data: {e}"))
                .ok();
            sh.loaded = Some(key);
        }
        let due = sh
            .data
            .as_ref()
            .map(|d| due_reminders(&sh.prefs, d, sh.last_checked, now))
            .unwrap_or_default();
        sh.last_checked = now;
        let shown = Shown {
            lang: sh.prefs.lang.clone(),
            notifications: sh.prefs.notifications,
            summary: sh
                .data
                .as_ref()
                .and_then(|d| tray_summary(&sh.prefs, d, now)),
        };
        if sh.shown.as_ref() != Some(&shown) {
            if let Some(tray) = sh.tray.clone() {
                let (h, p) = (app.clone(), sh.prefs.clone());
                let _ = app.run_on_main_thread({
                    let shown = Shown {
                        lang: shown.lang.clone(),
                        notifications: shown.notifications,
                        summary: shown.summary.clone(),
                    };
                    move || build_and_set_menu(&h, &tray, &shown, &p)
                });
            }
            sh.shown = Some(shown);
        }
        (due, sh.prefs.clone())
    };
    if prefs.notifications {
        for r in due {
            let _ = app
                .notification()
                .builder()
                .title(&r.title)
                .body(&r.body)
                .show();
        }
    }
}

/// Called by the page (see `INIT_SCRIPT`) with the values of `kc_city` and `kc_lang`.
#[tauri::command]
fn sync_prefs(app: AppHandle, city: Option<String>, lang: Option<String>) {
    let changed = {
        let state = app.state::<State>();
        let mut sh = state.0.lock().unwrap_or_else(|e| e.into_inner());
        let changed = sh.prefs.update_from_web(city.as_deref(), lang.as_deref());
        if changed {
            save_prefs(&app, &sh.prefs);
        }
        changed
    };
    if changed {
        tick(&app);
    }
}

fn toggle_notifications(app: &AppHandle) {
    {
        let state = app.state::<State>();
        let mut sh = state.0.lock().unwrap_or_else(|e| e.into_inner());
        sh.prefs.notifications = !sh.prefs.notifications;
        save_prefs(app, &sh.prefs);
    }
    tick(app);
}

/// Linux: choose WebKitGTK environment variables before the web view exists (see `app_core::render` for the rules and
/// their order). Covers the blank window from the DMA-BUF renderer and the web-process crash on old x86 CPUs under
/// distro WebKit builds that need `x86-64-v2`. Users can override with `~/.config/kaalchakra/render.env` or real
/// environment variables; `KAALCHAKRA_SAFE_RENDER=1` forces software compositing.
#[cfg(target_os = "linux")]
fn linux_render_workarounds() {
    let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let flags = cpuinfo
        .lines()
        .find(|l| l.starts_with("flags"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, f)| f.trim());
    let machine = app_core::render::Machine {
        cpu_flags: flags,
        appimage: std::env::var_os("APPIMAGE").is_some(),
    };
    let config_dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")));
    let user_file = config_dir
        .map(|d| d.join("kaalchakra").join("render.env"))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    for (k, v) in app_core::render::plan(&machine, &user_file, |k| std::env::var_os(k).is_some()) {
        if std::env::var_os("KAALCHAKRA_DEBUG").is_some() {
            eprintln!("render: {k}={v}");
        }
        std::env::set_var(k, v);
    }
}

/// The Linux tray loads libayatana-appindicator at run time and panics (the release profile aborts) when it is missing.
/// The Flatpak does not bundle it, so inside a Flatpak sandbox there is no tray: closing the window quits.
fn tray_supported() -> bool {
    !(cfg!(target_os = "linux") && std::path::Path::new("/.flatpak-info").exists())
}

pub fn run() {
    #[cfg(target_os = "linux")]
    linux_render_workarounds();
    tauri::Builder::default()
        // Must be the first plugin: a second launch (or a deep link on Windows and Linux) goes to the running app.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            show_main(app);
            for a in argv.iter().skip(1) {
                open_link(app, a);
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![sync_prefs])
        .setup(|app| {
            let handle = app.handle().clone();
            let prefs = prefs_file(&handle)
                .and_then(|p| std::fs::read_to_string(p).ok())
                .map(|s| DesktopPrefs::from_json(&s))
                .unwrap_or_default();

            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title(app_core::window_title())
                .inner_size(1100.0, 780.0)
                .min_inner_size(360.0, 560.0)
                .initialization_script(INIT_SCRIPT)
                // The window only ever shows the bundled app. Links to other origins (the footer's GitHub link) are
                // refused instead of replacing the app with a page outside its CSP.
                .on_navigation(|url| {
                    matches!(url.scheme(), "tauri" | "about" | "data")
                        || url.host_str() == Some("tauri.localhost")
                        || url.host_str() == Some("localhost")
                })
                .on_page_load(|_, payload| {
                    if std::env::var_os("KAALCHAKRA_DEBUG").is_some() {
                        eprintln!("page {:?}: {}", payload.event(), payload.url());
                    }
                })
                .build()?;
            // Diagnostics for blank-window reports: KAALCHAKRA_DEBUG=1 opens the web inspector (Console tab shows page errors).
            if std::env::var_os("KAALCHAKRA_DEBUG").is_some() {
                window.open_devtools();
            }

            // The tray keeps reminders alive after the window is closed. Without a working tray (some Linux desktops)
            // closing the window really quits, so the app can never become unreachable.
            let tray = app
                .default_window_icon()
                .cloned()
                .filter(|_| tray_supported())
                .and_then(|icon| {
                    TrayIconBuilder::with_id("main")
                        .icon(icon)
                        .on_menu_event(|app, event| match event.id().as_ref() {
                            "open" => show_main(app),
                            "notifications" => toggle_notifications(app),
                            "quit" => app.exit(0),
                            _ => {}
                        })
                        .build(app)
                        .ok()
                });
            let has_tray = tray.is_some();
            let w = window.clone();
            window.on_window_event(move |e| {
                if let WindowEvent::CloseRequested { api, .. } = e {
                    if has_tray {
                        api.prevent_close();
                        let _ = w.hide();
                    }
                }
            });

            app.manage(State(Mutex::new(Shell {
                prefs,
                data: None,
                loaded: None,
                last_checked: now_minutes(),
                tray,
                shown: None,
            })));

            // Deep links: registered at install time by the bundles; AppImage and development builds register at run time.
            #[cfg(any(target_os = "linux", all(debug_assertions, windows)))]
            let _ = app.deep_link().register_all();
            let h = handle.clone();
            app.deep_link().on_open_url(move |event| {
                for u in event.urls() {
                    open_link(&h, u.as_str());
                }
            });
            if let Ok(Some(urls)) = app.deep_link().get_current() {
                for u in urls {
                    open_link(&handle, u.as_str());
                }
            }

            tick(&handle);
            // CI smoke test: prove the bundled data loads and the tray summary builds, then quit.
            if std::env::var_os("KAALCHAKRA_SMOKE").is_some() {
                let ok = {
                    let state = handle.state::<State>();
                    let sh = state.0.lock().unwrap_or_else(|e| e.into_inner());
                    let summary = sh
                        .data
                        .as_ref()
                        .and_then(|d| tray_summary(&sh.prefs, d, now_minutes()));
                    println!("smoke: {summary:?}");
                    summary.is_some()
                };
                handle.exit(if ok { 0 } else { 1 });
            }
            std::thread::spawn(move || loop {
                std::thread::sleep(TICK);
                tick(&handle);
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running KaalChakra");
}
