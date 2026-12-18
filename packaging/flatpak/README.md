# KaalChakra on Flathub

App id `io.github.saumilp.kaalchakra` (matches the Tauri bundle identifier). Why Flatpak: the app ships its own WebKitGTK from
the GNOME runtime instead of using the one in the distribution. A distribution WebKit can crash on older CPUs (Ubuntu 26.04's
WebKit 2.52.6 JIT dies with "invalid opcode" on an AMD Phenom II), which shows as a blank window.

| File | Purpose |
| --- | --- |
| `io.github.saumilp.kaalchakra.yml` | The Flathub manifest template (pinned git tag, release payload, cargo sources). |
| `io.github.saumilp.kaalchakra.local.yml` | Same build from this checkout, used by `build-local.sh` and CI. |
| `*.desktop`, `*.metainfo.xml` | Launcher entry and AppStream listing (screenshots point at `docs/assets/screens` on `main`). |
| `gen-cargo-sources.sh` | Generates `cargo-sources.json` (all crates, offline build) with a checksum-pinned generator in a private virtualenv. Never committed here. |
| `release-manifest.sh <tag>` | Fills tag, commit and payload checksum into the Flathub manifest. |

How the build works: the release workflow attaches `kaalchakra-desktop-dist-<tag>.tar.gz` (web app and offline data, built once by
`apps/desktop/prepare.sh`). Flatpak extracts it to `./dist`, compiles `apps/desktop/src-tauri` offline with
`--features tauri/custom-protocol` (needed when not using `cargo tauri build`), and installs the binary, icons, desktop file
and metainfo. Sandbox: Wayland and X11, GPU, notifications; no network, no file access. There is no tray inside the sandbox (the
tray library is not in the GNOME runtime), so closing the window quits and reminders fire only while the app is open.

## Try it locally
```bash
sudo apt install flatpak flatpak-builder python3 python3-venv curl
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
apps/desktop/prepare.sh                      # or a small payload: KC_FROM=2026 KC_TO=2027 KC_CITIES=ahmedabad apps/desktop/prepare.sh
packaging/flatpak/build-local.sh --run
```
The `flatpak.yml` workflow does the same on pull requests and uploads `kaalchakra.flatpak`; install it with
`flatpak install --user kaalchakra.flatpak`.

## Slow or blank window on an old CPU
The app sets its own rendering workarounds at start (see `linux_render_workarounds` in `src-tauri/src/lib.rs`), and the same
code runs inside the Flatpak. If a machine still shows a blank window, run this once (it only affects this app):
```bash
flatpak override --user --env=JSC_useJIT=false --env=WEBKIT_DISABLE_COMPOSITING_MODE=1 io.github.saumilp.kaalchakra
```
Undo with `flatpak override --user --reset io.github.saumilp.kaalchakra`. The Flatpak runtime is built for generic x86-64, so
the JIT crash seen with Ubuntu's WebKit is not expected, but nobody has tested it on that Phenom II yet.
Inside the sandbox the app's config folder is `~/.var/app/io.github.saumilp.kaalchakra/config/kaalchakra/`.

## Submit to Flathub (owner steps, in order)
Nothing here can be done by a thread: it needs your GitHub account.
1. **Release first.** Merge this PR, then tag a release (for example `v0.2.1`). Confirm the release has
   `kaalchakra-desktop-dist-<tag>.tar.gz`, and that the `Flatpak` workflow passed on `main`. Install the `kaalchakra.flatpak`
   artifact on your Ubuntu PC and check the window renders.
2. **Check names.** `io.github.saumilp.kaalchakra` is valid because the repository owner is `SaumilP`. Do not rename later.
3. **Prepare the files** from a checkout of `main` that includes the tag (replace `v0.2.1` with your tag):
   ```bash
   cd KaalChakra && git pull
   packaging/flatpak/gen-cargo-sources.sh
   packaging/flatpak/release-manifest.sh v0.2.1 > /tmp/io.github.saumilp.kaalchakra.yml
   grep -nE "tag:|commit:|sha256: " /tmp/io.github.saumilp.kaalchakra.yml     # no TAG/COMMIT/SHA256 placeholders left
   ```
4. **Clone your fork on the `new-pr` branch** and put the files in the repository root (no sub-folder):
   ```bash
   git clone --branch=new-pr git@github.com:SaumilP/flathub.git && cd flathub
   git config user.name "finder_16-s4m" && git config user.email "email2saumil2024@gmail.com"
   git checkout -b add-kaalchakra new-pr
   cp /tmp/io.github.saumilp.kaalchakra.yml . && cp ../KaalChakra/packaging/flatpak/cargo-sources.json .
   git add io.github.saumilp.kaalchakra.yml cargo-sources.json
   git commit -m "Add io.github.saumilp.kaalchakra" && git push -u origin add-kaalchakra
   ```
5. **Open a pull request** from `add-kaalchakra` to `flathub/flathub`, base branch `new-pr`, titled `Add io.github.saumilp.kaalchakra`. Fill the
   checklist honestly (open source AGPL-3.0-or-later, no ads or tracking, you are the author).
6. Reviewers comment on the PR; answer there and push fixes to the same branch. A bot test-builds it; comment `bot, build` to rebuild.
   Typical requests: runtime version, screenshots, metainfo wording, permissions.
7. When merged, Flathub creates `github.com/flathub/io.github.saumilp.kaalchakra` and invites you. Accept it, and turn on
   two-factor authentication on GitHub (required). The first build then publishes within an hour or so.
8. **Each later release:** run steps 3 again for the new tag and open a PR on that Flathub repository (or let the Flathub
   `flatpak-external-data-checker` bot propose it).

Metadata checks before step 5 (from the `flathub` clone): `flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest io.github.saumilp.kaalchakra.yml`
and `... lint repo repo` (the `org.flatpak.Builder` app from Flathub). Expect to fix a few findings.

## Contact details in the listing
The metainfo names the developer as `finder_16-s4m` and gives `email2saumil2024@gmail.com` as the update contact (AppStream
writes it obfuscated, `_at_`). Your GitHub email is not used. Flathub commits and the Flathub PR use your git author email,
so set `git config user.email email2saumil2024@gmail.com` in the checkout you submit from, or use GitHub's no-reply address.

## Known gaps
- Not built or run in the authoring environment (no Flatpak tooling there): the CI workflow is the first real build.
- GNOME runtime branch `51` was the newest when Flathub linted the first submission; bump it when the linter says a newer one exists.
- The distribution tray and "closing keeps reminders alive" behaviour need `libayatana-appindicator` and its helper libraries
  bundled as extra modules; a follow-up.
