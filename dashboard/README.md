# XRFD Dashboard (Rust + Svelte)

Central web dashboard for the XR-FreeD device. A Rust binary, `xrfd-dashboard`
(`dashboard/server/`), runs a UDP bridge thread that receives the device's diag
broadcast (UDP 50999) and relays control commands (UDP 50998); it serves a
Svelte/Vite frontend with live updates over SSE.

Runs as one always-on service on a PC that is **on the device's LAN segment**
(broadcasts do not cross routers/subnets). Other PCs/tablets browse to it over the LAN.

The target is **Linux** (`server-manager` supervises it via `server.toml`). A Windows
PC that has to host it runs these scripts under WSL2, in its mirrored networking mode so
the broadcast reaches the guest; that route is not tried.

## Install

A host installs a release's package through `server-manager`, which writes the unit and
runs it as the managing account's own; nothing is built there. What the host must have
already, root's one step and what outlives a version are in the repository's
[`README.md`](../README.md), under "대시보드 서버 설치".

## Release

A pushed tag `vMAJOR.MINOR.PATCH` starts `.github/workflows/release.yml`, which builds the
server and the page, packs them with `scripts/package.sh` and publishes the package as the
one file of that tag's GitHub release. The tag is `v` and the version of
`dashboard/server/Cargo.toml`, and `CHANGELOG.md` has a section for it; otherwise the run
ends before it builds. A pull request that changes what a release is made of, and a start by
hand, build the same package and keep it as the run's artifact `package`:

```
gh run download <run id> -n package -D <empty folder>
```

## Run

An unpacked package starts with `bash dashboard/setup/run.sh` from its top folder, on the
port of its `server.toml`; `--port <n>` takes another. It listens for devices on every
interface and asks each one it hears for its targets, so a trial on a network with a device
in use reaches that device.

## Develop

Needs Rust (the floor is `rust-version` in `dashboard/server/Cargo.toml`) and Node.js.

```
# the page, built to dist/, which the server serves
(cd dashboard/frontend && npm ci && npm run build)
# the server, from the repository's root: http://localhost:10000
cargo run --manifest-path dashboard/server/Cargo.toml
# the page's dev server (proxies /api and /events to the running server on :10000)
(cd dashboard/frontend && npm run dev)
# the page's test: the rules of its look, below
(cd dashboard/frontend && npm test)
# the server's tests, lint and format
(cd dashboard/server && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check)
```

## Endpoints

- `GET /` — Svelte dashboard
- `GET /api/status` — current state snapshot (JSON)
- `GET /events` — SSE stream of state snapshots
- `POST /api/cmd` `{ "cmd": "target 1 on" }` — relay a control command, returns the reply
- `GET /health` — `{status, pid, uptime_seconds, device}` (server.toml contract)

## No-signal alarm

The page shows a red band when the selected device's status lines stop for more than
`DEVICE_LIVE_S` (12 s), with the time of the last line and how long ago it was, and takes
the colours out of the panels below it: they hold the last values received, not the
present. A second band appears when the page loses its own stream from this server.
`dashboard/server/src/bridge.rs::Bridge::watch_silence` logs the silence once and
republishes every `SILENT_REPUBLISH_S` while it lasts, so a page that was already open
learns of it.

## The page's look

The page is worn in one of three themes, picked in the menu at its head and kept by the
browser: white and dark, which follow Supabase's look as the pages of the other services do,
and Solarized. A browser that has kept none shows the dark one. A theme is one block of
colours in `dashboard/frontend/src/app.css` and one line in `src/lib/theme.js::THEMES`; a
part names what a colour is for and never the colour. `test/look.test.js` holds both to
that, and the letters of white and dark to a contrast of 4.5 to 1.

## History on disk

`dashboard/server/src/history.rs::History` appends to two text files per local day under
`data/history/`, one record per line, fields joined by ` | `:

- `events-YYYY-MM-DD.txt` — time, kind, message: the page's event log. Kept, and the
  newest `LOG_MAXLEN` are loaded back into the page when the service starts.
- `status-YYYY-MM-DD.txt` — time, device address, the status line as received, for
  every device heard (about 3 MB a day per device). Files older than `STATUS_KEEP_DAYS`
  (30) are deleted on the first line of each day.

A write the disk refuses is reported once on stderr and dropped; the bridge keeps running.

## Device control (CLI)

From any PC on the device LAN:
```
tools/xrfd_ctl.sh "target 1 on"      # Linux/macOS — auto-discovers the device via diag broadcast
tools/xrfd_ctl.sh "status"
```
The Windows `target1_on.bat` / `status.bat` / `send.bat` are thin double-click wrappers
over the same UDP control; `xrfd_ctl.sh` covers them all.

## Legacy

`tools/xrfd_dashboard.ps1` (single-file PowerShell dashboard) remains as a lightweight
per-PC fallback. This service is the primary dashboard.
