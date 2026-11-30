# RPC Server & Daemon Layer

The `transmission-daemon` crate (`crates/transmission-daemon/`) owns HTTP/1.1 JSON-RPC serving, CLI (`47+4`),
pure-Rust container `entrypoint` / `--healthcheck` modes, `watchdir`, and POSIX signal/hook process management
over `tr-engine` and `tr-codec`.

## 1. HTTP/1.1 RPC Server (`hyper`) & `unix:` Bind

- **Stack (`rpc/server.rs`, `rpc/mod.rs`)**: `hyper 1.12.0` (`server, http1`), `hyper-util 0.1.21`
  (`tokio, server, http1`), `http 1.5.0`, and `http-body-util 0.1.5`. No `axum`, `tower*`, or `public_html` WebUI.
  `rpc/gate.rs` wraps `Mutex<GateState>` inside a `SharedGate(Arc<Mutex<GateState>>)` `Clone` newtype so `'static`
  `tokio::spawn` connection tasks share gate state without exposing `Arc` to callers.
- **Transport & `unix:` Hardening (`A05-B12`)**: Binds IPv4/IPv6 `SocketAddr` or `unix:/path`
  (`upstream/libtransmission/rpc-server.cc:68,657-698`). `unix:` rejects paths `>= 108` bytes (`sun_path` cap,
  `port:crates/libtransmission/src/rpc_server.rs:2063`), opens with `CLOEXEC`, and honors `rpc_socket_mode`
  (`0o750` default).
- **Fail-Closed Bind (`DIFF-08`, `DIFF-48`)**: Unparsable `rpc_bind_address` fails closed instead of falling back to
  `0.0.0.0` (`upstream/libtransmission/rpc-server.cc:994-1000`, `DIFF-08`); unavailable bind fails closed at startup
  instead of upstream's `10`x`5s` retry up to `60s` then running without RPC (`rpc-server.cc:653-655,704-713`,
  `DIFF-48`). Profile-gated RPC bind seeds (`"0.0.0.0"` vs `"127.0.0.1"`) live in
  [privacy-hardening.md](./privacy-hardening.md).
- **Ceilings & Framing (`rpc/codec.rs`, `rpc/dispatch.rs`)**:
  - `16 KiB` request header cap -> `431`; `32 MiB` request body cap -> `413`; `64` concurrent connection limit
    (`DIFF-49`); `30s` header deadline and `15s` body deadline.
  - Every response sets `Server: Transmission`, `X-Frame-Options: SAMEORIGIN`,
    `Content-Security-Policy: frame-ancestors 'self'` (`upstream/libtransmission/rpc-server.cc:182-186`), and UTC
    `Date` (`gmtime` in upstream `serve_file` web-file path `rpc-server.cc:274-278,298-300`; rewrite emits UTC `Date`
    on RPC responses too).
  - Response-only `miniz_oxide 0.9.1` `gzip` runs only when `Accept-Encoding` includes `gzip` and compressed size is
    strictly smaller than uncompressed (`upstream/libtransmission/rpc-server.cc:238-269`).
  - JSON-RPC 2.0 batch arrays cap at `256` items; empty batch `[]` returns `-32600` (`Invalid Request`);
    notifications (omitting `id`) return `204 No Content`. Translates Tr4/Tr5 via `tr-codec::compat`
    (`Style::{Tr4, Tr5}`) and `serde_json` (`float_roundtrip`, mapping non-finite floats to `null`).

## 2. Exact 5-Stage HTTP Security Gate (`rpc/gate.rs`)

Requests traverse the exact upstream gate order (`upstream/libtransmission/rpc-server.cc:538-649`) after common
security headers are attached:

| Stage | Status | Rule & Hardening | Upstream / Port Citation |
|---:|---:|---|---|
| 1a | `403` | Anti-brute-force: per-IP `4,096`-IP LRU (`300s` decay) vs global counter | `rpc-server.cc:541,575` |
| 1b | `403` | IP `wildmat` + v4-mapped IPv6->IPv4; bypassed on `unix:` | `rpc-server.cc:409-419,1005-1009` |
| 2a | `200` | `OPTIONS` CORS preflight short-circuit | `rpc-server.cc:560-564` |
| 2b | `401` | Basic Auth; `subtle` const-time `{<40-hex><salt>}` | `crypto-utils.cc:99`, `crypto_utils.rs:736` |
| 3a | `301` | `""`, `"web"`, or outside `rpc_url` prefix -> `Location: {url}web/` | `rpc-server.cc:586-592` |
| 3b | `404` | `"web/"` -> HTML-escaped `404` (WebUI omitted) | `rpc-server.cc:594-596` |
| 4 | `421` | Host `wildmat` (bypass: auth, IP literal, `localhost`, `unix:`) | `rpc-server.cc:434-477,598-614` |
| 5a | `409` | CSRF `X-Transmission-Session-Id` (`48`-char, `3600s` rotation) | `session-id.h:46-47`, `:616-636` |
| 5b | `200` | `POST {url}rpc*` -> `24` methods; else `404` escaped (`A05-B10`) | `:638-649`, `rpc_server.rs:1200` |

- **Gate Details & Auth (`rpc/auth.rs`, `rpc/acl.rs`, `rpc/csrf.rs`)**:
  - Anti-brute-force resets the caller's per-IP LRU failure counter upon successful auth.
  - IP and Host whitelists parse `,` and `;` separators when their `*_enabled` flags are true
    (`rpc-server.cc:867-883`), normalizing IPv4-mapped IPv6 (`::ffff:a.b.c.d`) to IPv4 before `wildmat` evaluation
    (`:409-419`); `unix:` sockets bypass both IP and Host whitelists (`:1005-1009`).
  - Basic Auth sends `WWW-Authenticate: Basic realm="Transmission"`. Per
    `upstream/libtransmission/crypto-utils.cc:46-99`, `tests/libtransmission/crypto-test.cc:174-175`, and
    `port:crates/libtransmission/src/crypto_utils.rs:666-682`, salted RPC passwords use `{<40-hex><salt>}`: literal `{`
    + 40 lowercase hex chars of `SHA-1(plaintext || salt)` + variable-length `salt` (`8` chars from `0-9a-zA-Z./` on new
    writes; any salt length `>= 0` accepted on verify).
    Verified with `subtle` constant-time equality (`A12-B8`, `port:crates/libtransmission/src/crypto_utils.rs:736-746`)
    and never logged (`A05-B11`, unlike `upstream/libtransmission/rpc-server.cc:944`).
  - Unknown URIs return `404` with HTML-escaped URI echo (`A05-B10`,
    `port:crates/libtransmission/src/rpc_server.rs:1200,1265`, vs `upstream/libtransmission/rpc-server.cc:649`).
    HTTP methods outside `GET|POST|OPTIONS` (`upstream/libtransmission/rpc-server.cc:785`, `http.c:3484`) return
    **`501 Not Implemented`**, whereas **`405 Method Not Allowed`** is strictly for non-`POST` on `{url}rpc*`
    (`:399`) or non-`GET` on web files (`:282`).
- **Methods & Always-`200` `torrent_get`**: `rpc/dispatch.rs` routes all `24` methods (`20` sync + `4` async:
  `blocklist_update`, `port_test`, `torrent_add`, `torrent_rename_path` per
  `upstream/libtransmission/rpcimpl.cc:2780-2810`). A saturated `EngineHandle` `mpsc(64)` inbox (`try_send` full)
  returns **HTTP `503`** (`DIFF-50`). In `VpnStrict` ONLY (`DIFF-60..63`), `ValidatedRootPath` confines
  `AddSource::Path`, `torrent_add.download_dir` across **all** `AddSource` variants (`Metainfo`/`Magnet`/`Url`/`Path`),
  `set_location`, `free_space`, and `session_set.{download_dir, incomplete_dir}` inside immutable startup `StorageRoots`
  (blocking `/config` writes/escapes; see [privacy-hardening.md](./privacy-hardening.md)).
  `tr-engine/src/view/mod.rs` performs a synchronous snapshot on attempt 3 of its revision cursor so `torrent_get`
  **always** returns HTTP `200`. See [../01-upstream/rpc-catalog.md](../01-upstream/rpc-catalog.md) for full
  `24`/`80`/`62`/`15`/`25`/`212`/`139` schemas.

## 3. CLI (`47+4`), Entrypoint & `--healthcheck`

- **CLI Parser (`cli.rs`)**: Supports all `47` upstream flags (`upstream/daemon/daemon.cc:84-163`, incl.
  `-d`/`--dump-settings` JSON schema dump) plus `4` hardening flags. Invoking `transmission-daemon` directly with
  positional arguments exits `1` (`upstream/daemon/daemon.cc:774-778`). See
  [../01-upstream/settings-cli.md](../01-upstream/settings-cli.md) for the `47` flags and `87` settings, and
  [privacy-hardening.md](./privacy-hardening.md) for the `4` new CLI flags and `4` new env vars.
- **Pure-Rust `entrypoint` (`entrypoint.rs`)**: Replaces `port:docker/daemon/entrypoint.sh` and `jq`:
  - Subcommand `transmission-daemon entrypoint` passes non-flag `$1` directly via `execvp`; otherwise validates
    `nix::unistd::{getuid, getgid}` against `PUID`/`PGID` (mismatch exits `1` pointing to `--user <uid>:<gid>`) and
    checks writable `/config`.
  - Creates missing `/config/settings.json` with mode `0o600` and the exact `10` container keys (`rpc-bind-address`
    seeded per active `PrivacyProfile`).
  - Applies `TR_SETTING_<UPPER>` overrides validated against `-d` output unioned with
    `tr_codec::settings_schema::SettingsSchema` (`87` keys, recognizing `preferred_transports` as `array` despite
    `upstream/libtransmission/session.cc:489` erasing it from `-d`), removing `snake_case`, `kebab-case`, and legacy
    `cache-size-mb` / `peer-socket-tos` aliases (`tr_setting_*` mixed-case warns and skips).
  - Validates paired `TRANSMISSION_RPC_USERNAME`/`PASSWORD` (`0` `*_FILE` env vars, matching `port:docker/`),
    pre-salts `{<40-hex><salt>}` in memory before writing, enforces `0o600` on container start AND on daemon
    `settings.json` rewrites (`config_load.rs`) whenever holding RPC credentials or `proxy_url` secrets, and
    delegates atomic writes/recovery under `ConfigLock` to
    `tr_engine::{ConfigLock, acquire_config_lock, recover_settings_backup, write_settings_atomic}` (`EBUSY`-safe
    pinned-inode `.bak` + `dirfd` `fsync`). Full contract in
    [../03-current-port/image-rpc-contract.md](../03-current-port/image-rpc-contract.md).
- **Locked Config Restore & `F_OFD_SETLK` Ownership (`entrypoint.rs`, `config_load.rs`, `run.rs`)**:
  - **One `recover_settings_backup` caller per process**: `entrypoint.rs` (`W6-B3`) acquires `ConfigLock`, runs
    `recover_settings_backup`, passes `&ConfigLock` to `config_load(&lock)` / `write_settings_atomic`, and drops
    `ConfigLock` BEFORE `execvp`; in the daemon process, `run.rs` (`W6-B5`) owns `acquire_config_lock ->`
    `recover_settings_backup -> config_load(&lock) -> Engine::start(..., lock) -> Engine::close ->`
    `runtime.shutdown_timeout -> drop(ConfigLock)`.
  - `config_load.rs` (`W6-B3`) accepts caller-held `&ConfigLock` and NEVER calls `acquire_config_lock` or
    `recover_settings_backup` (avoiding Linux `F_OFD_SETLK` self-contention and duplicate recovery). `0`-byte
    `settings.json` without `.bak` is a fresh/no-settings bind-mount seed, whereas non-empty corrupt `settings.json`
    without valid `.bak` fails closed (`EngineError::ConfigCorrupt`, exit `1`, `DIFF-77`; zero defaults/RPC bind).
- **Pure-Rust `--healthcheck` (`healthcheck.rs`)**: Replaces `port:docker/daemon/healthcheck.sh` and
  `transmission-remote` under `HEALTHCHECK` (`30s` interval, `10s` timeout, `20s` start-period, `3` retries):
  - Reads `rpc-port`/`rpc_port`, `rpc-url`/`rpc_url`, `rpc-bind-address`/`rpc_bind_address`
    (`port:docker/daemon/healthcheck.sh:13-17`), maps wildcard addresses to `127.0.0.1`, brackets IPv6 literals,
    adds `unix:` socket probing, and sends JSON-RPC `session_get` (with 1 `409` CSRF retry).
  - Resolves `TR_AUTH` or `TRANSMISSION_RPC_*`; HTTP `401` exits `0` **only** when env credentials are absent (`exit 1`
    when supplied).

## 4. Watchdir, Signals & Process Hardening

- **Watchdir (`watchdir.rs`)**: `watch_dir_force_generic` (`upstream/daemon/daemon.cc:963,975-976`) selects generic
  `1000ms` polling vs `#[cfg(target_os = "linux")]` `nix::sys::inotify`
  (`IN_CLOSE_WRITE | IN_MOVED_TO | IN_CREATE | IN_ONLYDIR`, `upstream/libtransmission/watchdir-inotify.cc:44,94`), with
  generic `1000ms` polling as the non-Linux fallback. Processes regular non-dot files ending case-insensitively in
  `.torrent` or `.magnet`, returns `Retry` on transient parse/read failure, renames `.added` or deletes per
  `trash_original_torrent_files` (`upstream/daemon/daemon.cc:189-270`), and skips symlinks in `VpnStrict` (vs upstream
  `stat` following in `upstream/libtransmission/watchdir.cc:43-48`).
- **Signals & Hooks (`signals.rs`, `run.rs`)**:
  - `SIGHUP` reloads `settings.json`, blocklist, and logfile; `SIGINT`/`SIGTERM` triggers the `<=8.0s` save-first
    shutdown barrier.
  - `SIGCHLD` / hook reaping runs per-child `std::process::Child::wait()` inside `tr-engine`'s `DnsProcPool(2)`
    (`session/scripts.rs`), eliminating upstream's multithreaded `signal()` / `waitpid(-1)` race at
    `upstream/libtransmission/subprocess-posix.cc:35,126` without needing `tokio/process`.
  - `run.rs` sets `#[cfg(target_os = "linux")]` `prctl(PR_SET_DUMPABLE, 0)`, manages pidfile lifecycle, and emits
    `sd_notify` readiness. Hook scripts run via `env_clear()` + direct `execvp` (no `/bin/sh` wrapper, while the
    runtime image retains `/bin/sh` for `#!/bin/sh` user scripts).
