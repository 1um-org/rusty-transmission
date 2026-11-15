# P3 U2: web UI, RPC and transmission-remote smoke (Docker)

Command: `scripts/smoke-webui.sh` (re-executes in the dev container via `scripts/dev.sh`; `PROFILE=release` optional). Log: `ci-logs/smoke-p3-U2.log` (29 PASS, 0 FAIL).

## Checks (all PASS)
- Daemon `-f -g <tmp> -p 9091 -T --no-auth`, `TRANSMISSION_WEB_HOME` = copy of `upstream/web/public_html`; build of `-p daemon -p utils`.
- `GET /transmission/web/` 200 text/html, bytes equal upstream index.html.
- Each asset in index.html (apple-touch-icon.png, favicon.ico, favicon.svg, transmission-app.css, transmission-app.js): 200, bytes equal, Content-Type image/png, image/vnd.microsoft.icon, image/svg+xml, text/css, application/javascript.
- `POST /transmission/rpc` without id: 409 with `X-Transmission-Session-Id`; retry with it: `session-get` `"result":"success"`.
- `transmission-remote` `-si`, `-l`, `--start-paused -a <Inner_Sanctum torrent>`, `-l` (listed, Stopped), `-t 1 -i`, `-t 1 -r`, `-l` (empty): all exit 0.
- SIGTERM: daemon exits 0.

## Browser (manual, not in the script)
Network `tr-smoke`; daemon container (`-i 0.0.0.0 -a "*.*.*.*"`) plus `debian:stable-slim` with chromium: `chromium --no-sandbox --headless --virtual-time-budget=15000 --screenshot=docs/phase3/U2-webui.png http://<container-ip>:9091/transmission/web/`. Screenshot shows the UI rendered with torrent `Inner_Sanctum_movie` (progress, peers), so the page fetched it via RPC; `--dump-dom` contained the name. Using the hostname `tr-d` gave RPC 421 (host whitelist, as upstream; first screenshot "Connection failed"); using the IP works.

## Findings (no defects, no code changes)
- `-a T --start-paused` in that order adds the torrent started: upstream maps `--start-paused` to a MODE_SESSION_SET (start-added-torrents), which only affects adds sent after it. `--start-paused -a T` gives Stopped. The script uses the latter order.
- 301 for `/transmission/web` (no slash), informational.
- No `docker/daemon/Dockerfile` made: Phase 5 item (runtime image with daemon, remote, web assets at `TRANSMISSION_WEB_HOME`).
