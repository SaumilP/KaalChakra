# KaalChakra desktop (Tauri v2): Linux, macOS, Windows

Workstream J. The desktop app is the same Leptos web UI in a native window, with the data bundled so it works offline, plus a tray
"today" menu, local notifications, `kaalchakra://` deep links and single-instance behaviour.

```
apps/web          Leptos UI (unchanged, built by trunk into dist/)
apps/app-core     pure Rust, in the root workspace: preferences, data loading, tray summary, due reminders, deep-link parsing
apps/desktop      prepare.sh (offline payload) and src-tauri/ (the Tauri shell; its own Cargo workspace)
```

`app-core` has no windowing, clock or network and is tested by `scripts/check.sh` on every machine. The Android and iOS shells (K, M)
depend on it too. `src-tauri` is deliberately **not** a member of the root workspace: it needs the system WebView libraries, and the
root gate must keep passing without them. `.github/workflows/desktop.yml` lints and builds it.

## Develop and build

```bash
# Linux only: sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libsoup-3.0-dev libxdo-dev patchelf
cargo install tauri-cli --version 2.13.1 --locked          # once
apps/desktop/prepare.sh                                    # trunk build + data into ./dist (all cities, 2025-2029, about 40 MB raw)
cd apps/desktop/src-tauri
cargo tauri dev                                            # run
cargo tauri build --bundles deb,appimage                   # Linux; dmg on macOS; msi,nsis on Windows
KAALCHAKRA_SMOKE=1 target/release/kaalchakra-desktop       # headless check: prints today's tray summary and exits 0 (use xvfb-run on Linux)
```

`KC_FROM`, `KC_TO` and `KC_CITIES` shrink the payload (see `prepare.sh`). The web UI offers years 2016-2036, so a year outside the
bundled range shows the normal "could not load" state; widening the range costs about 0.7 MB per city-year before compression.

## How it works

| Piece | Behaviour |
| --- | --- |
| Offline data | `dist/` (web app, `api/v1/festivals.json`, `api/v1/<city>/<year>.json`) is embedded in the binary and served from `tauri://localhost`, so the UI fetches exactly what it fetches on the web. The Rust side reads the same files through Tauri's asset resolver. Files carry `schema`; `app_core::load` rejects another schema version, so a newer app never reads old data. Download-on-first-run was not chosen: it needs an HTTP client and a remote origin, which the privacy rules forbid for now. |
| City and language | The web UI keeps them in `kc_city` and `kc_lang`. A small init script reports changes to the shell (`sync_prefs`), which validates them against the city list and stores `desktop.json` in the app config directory (city, language, notifications on or off). Nothing else is stored; nothing leaves the machine. |
| Tray | Today's tithi and month, nakshatra, festivals, Rahu kaal, sunrise and sunset in the UI language (from `reminders::snapshot`), plus Open, a Notifications checkbox and Quit. Rebuilt when the day, language or setting changes. |
| Notifications | A 30-second timer asks `app_core::due_reminders` what became due and shows it through the OS notification service. Schedule rules (festival eve and day, vrats, quiet hours) are `crates/reminders`; the shell uses its default preferences. A reminder missed during sleep is dropped after 15 minutes instead of replayed. Notifications work only while the app runs, so closing the window hides it to the tray; if the tray cannot be created (some Linux desktops) closing quits. |
| Deep links | `kaalchakra://day/2026-11-08`, `month/2026-11`, `week/<date>`, `year/2027`, `festivals`, `today`. `app_core::parse_deep_link` accepts only these shapes; the validated hash is JSON-encoded before it is set on the page. |
| Single instance | A second launch (or a link opened on Windows and Linux) focuses the running window and forwards the link. |

## Security

- CSP is the site's (`vercel.json`) plus `connect-src ipc: http://ipc.localhost` for Tauri's IPC. No remote origins, no `unsafe-inline`, no `unsafe-eval`; `freezePrototype` is on.
- Capabilities (`capabilities/default.json`): main window, **no permissions**. The notification, tray and deep-link plugins are used from Rust only, so the page cannot call them. The page has one IPC call, the app command `sync_prefs`, which validates its input.
- The page can read nothing outside `dist/`; there is no filesystem, shell, HTTP or opener permission.
- Navigation to any origin other than the bundled app is refused (`on_navigation`), so the footer's GitHub link does nothing on desktop; the link is a known gap until an opener is approved.
- `window.eval` is used once, from Rust, to set the hash for a validated deep link (it is not subject to the page CSP and takes no page input).

## Packaging and signing

CI (`desktop.yml`) builds **unsigned** artefacts: `.deb` and AppImage (Linux), `.dmg` (macOS), `.msi` and NSIS `.exe` (Windows), and runs the smoke test on each.
Unsigned builds work but show OS warnings. Owner actions (nothing here can be done by a thread):

1. **macOS:** Apple Developer Program membership, a "Developer ID Application" certificate, then notarisation with an app-specific password or an App Store Connect API key. Tauri reads `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` and `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` (or the API-key variables) from CI secrets. See the Tauri macOS signing guide.
2. **Windows:** a code-signing certificate (an OV/EV certificate or Azure Trusted Signing). Set `bundle.windows.signCommand` or the certificate thumbprint in a release-only config, with the secrets in CI. SmartScreen reputation builds slowly with OV certificates.
3. **Linux:** no signing is needed for `.deb` and AppImage; publish SHA-256 sums with the release. Flathub: see `packaging/flatpak/README.md` (manifest, CI build and the submission steps only the owner can do).
4. Add the secrets in GitHub Actions and ask a thread to extend the workflow with a tag-triggered signed release job. Never commit certificates or keys (`scripts/check.sh` scans for them).

## Auto-update design (not enabled)

Not implemented, because it needs owner decisions and a key. Plan:

- Use `tauri-plugin-updater`. Generate a key pair with `cargo tauri signer generate`; the **public** key goes into `plugins.updater.pubkey` in `tauri.conf.json`, the private key and its password live only in GitHub Actions secrets (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). The updater refuses any update whose signature does not verify against the embedded key, and the endpoint must be HTTPS.
- Endpoint: the `latest.json` that `tauri-action` attaches to a GitHub Release. This is a **new network origin for the app** (`github.com`), so it needs the owner's approval and a privacy-page update first (an update check sends the app version and platform, no identifier).
- UX: check at start and once a day, show "update available" in the tray, install only on the user's click.

## Not verified / owner items

- `desktop.json` is a new local file (city, language, notifications flag). The site privacy page is owned by workstream B and still says only `kc_lang` and `kc_city`; the owner should add one sentence for the desktop app.
- `cargo deny` is not run on `src-tauri/Cargo.lock` (separate workspace); run `cargo deny --manifest-path apps/desktop/src-tauri/Cargo.toml check licenses` on a networked machine.

- Built and smoke-tested on Linux only (deb bundle and headless run). macOS and Windows builds are defined in CI but had never run when this was written; read the first CI run.
- Linux web view start-up profile (`app_core::render`, applied in `linux_render_workarounds`): defaults, then rules from the CPU, then the optional user file `~/.config/kaalchakra/render.env` (`KEY=VALUE` lines; only `WEBKIT_*`, `JSC_*`, `KAALCHAKRA_*`, `GSK_*`, `GDK_BACKEND`, `LIBGL_ALWAYS_SOFTWARE`, `GALLIUM_DRIVER` are read), then real environment variables, which always win. Rules today: `WEBKIT_DISABLE_DMABUF_RENDERER=1` (blank window on some GPU/driver setups); `JSC_useJIT=0` when the CPU lacks `x86-64-v2` (ssse3, sse4_1, sse4_2, popcnt, cx16) and this is not an AppImage, because Ubuntu 26.04's WebKitGTK 2.52.6 crashes its page process with "invalid opcode" in `libjavascriptcoregtk` on such CPUs (seen on an AMD Phenom II; the page blanks as soon as it repaints). `KAALCHAKRA_SAFE_RENDER=1` adds software compositing. `KAALCHAKRA_DEBUG=1` prints the chosen variables and page loads and opens the web inspector. The installed binary is `/usr/bin/kaalchakra-desktop` (apt package `kaal-chakra`). The AppImage bundles its own WebKit and was verified to render on that CPU. With the JIT off, WebAssembly and scripts run in the interpreter, so animation is slower on old hardware; Settings → Motion → reduce helps.
- The tray icon needs an AppIndicator host on Linux (GNOME needs the AppIndicator extension); without one the app falls back to quit-on-close.
- Desktop notification clicks cannot open a deep link (the plugin has no desktop click callback), so reminders only inform.
- The new Gujarati strings (`open_app`, `quit`, `notifications_on`) need a native reader; listed in `docs/REVIEW.md`.
- Notification and tray behaviour on macOS and Windows, deep-link registration from MSI/NSIS/dmg installs, and AppImage registration are untested.
- The bundle identifier `io.github.saumilp.kaalchakra` is a placeholder until a domain is chosen; changing it later makes OS notification and deep-link registrations start over.
