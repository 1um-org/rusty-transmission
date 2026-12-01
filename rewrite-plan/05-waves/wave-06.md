# Wave 6 (`W6`): `transmission-daemon`, `xtask/{sbom,image}` & Docker

## Wave Summary

- **Goal**: Implement `crates/transmission-daemon` (`47+4` CLI, pure-Rust `entrypoint`, `--healthcheck`, `hyper`
  HTTP/1.1 + `unix:` JSON-RPC 2.0 server with 5-stage gate & `24` methods, `watchdir`, `signals`, `run`),
  `xtask/{sbom,image}`, and `docker/daemon/` artifacts, closed by `6` integration suites + image/SBOM gates.
- **Depends On**: `W0..W5` (`W5-C1`).
- **Totals**: `7` cards (`1A + 5B + 1C`), `38` `.rs` (`6,860`L: `36` `transmission-daemon` `6,490`L + `2` `xtask`
  `370`L), `6` non-Rust (`crates/transmission-daemon/Cargo.toml` + `5` in `docker/daemon/`).
- **Sub-Layers & Concurrency**: `W6-A1` -> parallel `[W6-B1 || W6-B2 || W6-B3]` (max width `3`, `0` overlap) -> `W6-B4`
  (`W6-B2`, `W6-B3`) -> `W6-B5` (`W6-B3`, `W6-B4`) -> `W6-C1` (`W6-B1`, `W6-B5`).
- **Exit Gates**: `T0` (`W6-A1..C1`), `T1` (`--lib --bins` + `tr-codec --tests`, `xtask check`, `check-dag`, `audit`;
  zero overlap with `T2`), `T2` (`6` daemon integ suites + `cargo xtask image` `<=95M`/`<=8.5M` glibc `DT_NEEDED` +
  `cargo xtask sbom --check`).
- **Main Risks**: `R-04` (`VpnStrict` RPC bind/path checks), `R-05` (`EBUSY` `.bak`, `unix:` `<108B`/`CLOEXEC`),
  non-root image/SBOM determinism.

---

### `W6-A1` — `transmission-daemon` Crate Contract & CLI (`47+4`)

- **Wave/Phase**: `W6` / `A` | **Role**: `Arch` | **LoE**: `med` | **Depends On**: `W5-C1`
- **Owns (`.rs`)**: `crates/transmission-daemon/src/lib.rs` (`70`), `src/main.rs` (`85`), `src/cli.rs` (`220`),
  `src/cli_tests.rs` (`190`), `src/rpc/mod.rs` (`115`), `src/rpc/methods/mod.rs` (`110`)
- **Owns (non-Rust)**: `crates/transmission-daemon/Cargo.toml`
- **Modifies**: `Cargo.toml`, `Cargo.lock` (offline resolution against `vendor/`)
- **Read-Only Inputs**: [settings-cli.md](../01-upstream/settings-cli.md),
  [02-architecture.md](../02-architecture.md), [tree-codec-app.md](../02-architecture/tree-codec-app.md),
  [rpc-daemon.md](../02-architecture/rpc-daemon.md), [04-dependencies.md](../04-dependencies.md)
- **Objective & Edge Cases**: Bootstrap `transmission-daemon` (`#![forbid(unsafe_code)]`, public `{cli, rpc}`
  exports (`0` non-existent `#[doc(hidden)]` mods), `engine-boundary` compliant:
  top-level `tr_engine::*` imports only), exact `47` upstream flags (incl. `-d`
  JSON schema dump, positional arg `exit 1`) + `4` hardening flags (`--privacy-profile`, `--allow-private-fetch`,
  `--allow-any-fetch-target`, `--allow-scripts`), and real `RpcServer`/`RpcError`/`MethodCtx` contracts (`0` stubs).
- **Verify (`T0`)**: `cargo test -p transmission-daemon cli_tests --offline`

### `W6-B1` — `xtask/{sbom,image}` & `docker/daemon/` Artifacts

- **Wave/Phase**: `W6` / `B` | **Role**: `QA` | **LoE**: `med` | **Depends On**: `W6-A1`
- **Owns (`.rs`)**: `xtask/src/sbom.rs` (`180`), `xtask/src/image.rs` (`190`) (each w/ inline `#[cfg(test)] mod tests`,
  `<=225`L)
- **Owns (non-Rust)**: `docker/daemon/Dockerfile`, `docker/daemon/Dockerfile.dockerignore`,
  `docker/daemon/compose.yaml`, `docker/daemon/compose.vpn.yaml`, `docker/daemon/copy-sources.txt`
- **Modifies**: `xtask/src/main.rs`
- **Read-Only Inputs**: [image-rpc-contract.md](../03-current-port/image-rpc-contract.md),
  [supply-chain.md](../04-dependencies/supply-chain.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md), [ci-gates.md](../06-verification/ci-gates.md)
- **Objective & Edge Cases**: Build multi-stage `rust:1.100.0-trixie` -> `debian:trixie-slim` image (`USER 1000:1000`,
  `tzdata` + `ca-certificates` + `/bin/sh` for `#!/bin/sh` user scripts, `COPYING` + `PSL-LICENSE`, `0` WebUI/`utils/`/
  `.sh`/`jq`). `Dockerfile.dockerignore` retains `xtask/{Cargo.toml,src/main.rs}` and
  `crates/tr-harness/{Cargo.toml,src/main.rs,src/lib.rs}` in W7+. `xtask image` checks `<=95 MiB`/`<=8.5 MiB` & glibc
  `DT_NEEDED`, generates `source-hash.txt` from `copy-sources.txt`, and pipes runtime `dpkg-query` stdout into
  `xtask sbom` (CycloneDX 1.5 + `cargo metadata`, `--check`). Standalone `compose.vpn.yaml` uses
  `network_mode: "container:${VPN_SIDECAR_CONTAINER:-rusty-vpn-sidecar}"` (`rusty-vpn-sidecar` untouched), `0` `ports:`,
  `cap_drop: [ALL]`, `read_only: true`, `no-new-privileges: true`, `/tmp` tmpfs.
- **Verify (`T0`)**: `cargo test -p xtask sbom --offline && cargo test -p xtask image --offline`

### `W6-B2` — `24` JSON-RPC Methods & `VpnStrict` Policy Handlers

- **Wave/Phase**: `W6` / `B` | **Role**: `Daemon` | **LoE**: `high` | **Depends On**: `W6-A1`
- **Owns (`.rs`)**: `crates/transmission-daemon/src/rpc/methods/session.rs` (`220`), `torrent_get.rs` (`205`),
  `torrent_add.rs` (`210`), `torrent_set.rs` (`220`), `torrent_ops.rs` (`200`), `queue_group.rs` (`175`),
  `net_ops.rs` (`165`), `methods_tests.rs` (`200`)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/transmission-daemon/src/rpc/methods/mod.rs`
- **Read-Only Inputs**: [rpc-catalog.md](../01-upstream/rpc-catalog.md),
  [enums-and-rpc-wire.md](../01-upstream/enums-and-rpc-wire.md),
  [rpc-daemon.md](../02-architecture/rpc-daemon.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement all `24` methods (`20` sync + `4` async). `torrent_get` supports `80` fields,
  `table`/`object`, always `200`. `torrent_add` handles `15` args, rejects `ftp`/`sftp` (code `8`), and confines BOTH
  `AddSource::Path` AND `torrent_add.download_dir` across all `AddSource` variants (`Metainfo`/`Magnet`/`Url`/`Path`),
  while `session_set` confines `{download_dir, incomplete_dir}` inside startup `StorageRoots`
  (`[download, incomplete, watch]` + `TR_ALLOWED_FILE_ROOTS`) in `VpnStrict` ONLY (`DIFF-60..63`). `session_set` also
  locks `blocklist_url`/discovery/scripts in `VpnStrict`; `port_test` returns `PrivacyBlocked` in `VpnStrict`;
  `blocklist_update` enforces `256 MiB` gunzip cap; `group_set` rejects `< 0` limits (citing
  `upstream/libtransmission/rpcimpl.cc:988-1003,1169-1224,1507-1540,2816-2887`).
- **Verify (`T0`)**: `cargo test -p transmission-daemon methods_tests --offline`

### `W6-B3` — Pure-Rust `entrypoint`, `--healthcheck` & `config_load`

- **Wave/Phase**: `W6` / `B` | **Role**: `Daemon` | **LoE**: `high` | **Depends On**: `W6-A1`
- **Owns (`.rs`)**: `crates/transmission-daemon/src/entrypoint.rs` (`215`), `src/healthcheck.rs` (`175`),
  `src/config_load.rs` (`195`), `src/entrypoint_tests.rs` (`195`)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/transmission-daemon/src/lib.rs`
- **Read-Only Inputs**: [rpc-daemon.md](../02-architecture/rpc-daemon.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [image-rpc-contract.md](../03-current-port/image-rpc-contract.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: `entrypoint.rs` calls `acquire_config_lock -> recover_settings_backup ->`
  `config_load(&lock) -> write_settings_atomic -> drop(ConfigLock)` before `execvp`, passes non-flag `$1` via `execvp`,
  validates `nix` `getuid`/`getgid` vs `PUID`/`PGID` (`exit 1` pointing to `--user`), checks writable `/config`, seeds
  `0o600` `10`-key `settings.json` (`0.0.0.0` vs `VpnStrict` `127.0.0.1`), enforces `0o600` on start & secret rewrite
  (`DIFF-04`, tolerating RO bind mount), applies `TR_SETTING_<UPPER>` (accepting `str|null` for `proxy_url` and
  `TR_SETTING_PREFERRED_TRANSPORTS` `DIFF-55`, clearing aliases, warn-skipping `tr_setting_*`), converts `settings.json`
  keys via `tr_codec::json::state_files` + `tr_codec::compat`, rejects unpaired `TRANSMISSION_RPC_*` (`0` `*_FILE`),
  pre-salts `{<40-hex><salt>}` before write, and uses `write_settings_atomic` for `EBUSY`-safe pinned-inode `.bak`
  rewrites. `config_load.rs` accepts caller-held `&ConfigLock` (never calls `acquire_config_lock` or
  `recover_settings_backup` — process-entry `entrypoint.rs`/`run.rs` already ran `recover_settings_backup` once),
  enforces canonical `Cases 1..8` in [concurrency-storage.md](../02-architecture/concurrency-storage.md) §5.3
  (`Cases 1..2` fresh seed, `Case 5` stale cleanup, `Case 6` `DIFF-77` fail-closed `EngineError::ConfigCorrupt`),
  and uses `write_settings_atomic` (`Cases 7..8`) for secret rewrites; `entrypoint_tests.rs` covers `Cases 1..8`
  (`Cases 1..2` fresh seed, `Case 3` pinned-inode/`Case 4` `ENOENT` `.bak` restore before defaults/merges, `Case 5`
  stale cleanup, `Case 6` fail-closed `EngineError::ConfigCorrupt` `exit 1` with `0` defaults/RPC bind, `Cases 7..8`
  `EBUSY` snapshots). `--healthcheck` probes TCP/IPv6/`unix:` `session_get` (`<=1` `409` retry; `401` exits `0`
  ONLY when env creds absent), and exports `{entrypoint, healthcheck, #[doc(hidden)] config_load}` in `lib.rs`.
- **Verify (`T0`)**: `cargo test -p transmission-daemon entrypoint_tests --offline`

### `W6-B4` — `hyper` HTTP/1.1 + `unix:` RPC Server & 5-Stage Security Gate

- **Wave/Phase**: `W6` / `B` | **Role**: `Daemon` | **LoE**: `high` | **Depends On**: `W6-B2`, `W6-B3`
- **Owns (`.rs`)**: `crates/transmission-daemon/src/rpc/server.rs` (`215`), `src/rpc/auth.rs` (`205`),
  `src/rpc/acl.rs` (`175`), `src/rpc/csrf.rs` (`135`), `src/rpc/gate.rs` (`205`), `src/rpc/dispatch.rs` (`205`),
  `src/rpc/codec.rs` (`195`), `src/rpc/rpc_gate_tests.rs` (`205`)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/transmission-daemon/src/rpc/mod.rs`
- **Read-Only Inputs**: [rpc-catalog.md](../01-upstream/rpc-catalog.md),
  [enums-and-rpc-wire.md](../01-upstream/enums-and-rpc-wire.md),
  [rpc-daemon.md](../02-architecture/rpc-daemon.md), [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md)
- **Objective & Edge Cases**: `rpc/gate.rs` wraps `SharedGate(Arc<Mutex<GateState>>)` (`Clone` newtype for `server.rs`
  `tokio::spawn` tasks). `unix:` rejects paths `>=108`B, sets `CLOEXEC` (`A05-B12`), honors `rpc_socket_mode`
  (`0o750` default), and fails closed on bad bind (`DIFF-08`/`DIFF-48`). 5-stage gate: `64` conns (`DIFF-49`) ->
  `4096`-IP LRU `300s` decay (`403`) -> IP `wildmat` w/ IPv4-mapped normalization (`unix:` bypass, `403`) -> `501`
  outside `GET|POST|OPTIONS` (`http.c:3484`) -> `OPTIONS` (`200`) -> Basic Auth `subtle` `ct_eq` `{<40-hex><salt>}`
  (`A12-B8`, never logged `A05-B11`, `401`) -> `301` outside `rpc_url` (`""`/`"web"` -> `{url}web/`), `"web/"` `404` ->
  Host `wildmat` (`421`) -> CSRF 48-char `3600s` (`409`) -> `POST {url}rpc*` (`405` non-POST on `rpc*`, `503` inbox
  `DIFF-50`, HTML-escaped `404` URI `A05-B10`), CSP/SAMEORIGIN, `16K` (`431`)/`32M` (`413`), `256` batch
  (`[] -> -32600`), `204` notify, `miniz_oxide` response gzip, `Tr4`/`Tr5` compat (citing
  `upstream/libtransmission/rpc-server.cc:189-206,274-300,382,399,586-592,653-655,704-713,785,867-883`,
  `upstream/third-party/libevent/http.c:3484`).
- **Verify (`T0`)**: `cargo test -p transmission-daemon rpc_gate_tests --offline`

### `W6-B5` — `signals`, `watchdir` (`inotify`), & `DaemonApp` Lifecycle (`run.rs`)

- **Wave/Phase**: `W6` / `B` | **Role**: `Daemon` | **LoE**: `med` | **Depends On**: `W6-B3`, `W6-B4`
- **Owns (`.rs`)**: `crates/transmission-daemon/src/signals.rs` (`145`), `src/watchdir.rs` (`205`),
  `src/run.rs` (`220`), `src/watchdir_tests.rs` (`165`)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/transmission-daemon/src/lib.rs`, `crates/transmission-daemon/src/main.rs`
- **Read-Only Inputs**: [settings-cli.md](../01-upstream/settings-cli.md),
  [rpc-daemon.md](../02-architecture/rpc-daemon.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [seams-errors-logs.md](../02-architecture/seams-errors-logs.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: `watchdir.rs` honors `watch_dir_force_generic` (`1000ms` generic poll vs
  `#[cfg(target_os = "linux")]` `inotify`, `upstream/daemon/daemon.cc:963,975-976`), case-insensitive
  `.torrent`/`.magnet`, `Retry` on transient errors, `.added` or delete, symlink skip in `VpnStrict`, and exports
  `#[doc(hidden)]` `pub mod {signals, watchdir, run}` in `lib.rs`. `signals.rs` handles `SIGHUP` reload,
  `SIGINT`/`SIGTERM` `<=8.0s` stop, and safe child reaping. `run.rs` wires `DaemonApp::run` (`current_thread`
  `Runtime`, `max_blocking_threads(5)`), executing `acquire_config_lock -> recover_settings_backup ->
  config_load(&lock) -> Engine::start(..., lock) -> Engine::close -> runtime.shutdown_timeout -> drop(ConfigLock)`
  (never applies defaults or binds RPC on `ConfigCorrupt`; per
  [concurrency-storage.md](../02-architecture/concurrency-storage.md) §5.2 & `engine-boundary`), plus `LogRing`,
  `prctl(PR_SET_DUMPABLE, 0)`, pidfile, and `sd_notify`.
- **Verify (`T0`)**: `cargo test -p transmission-daemon watchdir_tests --offline`

### `W6-C1` — `transmission-daemon` Integration Suites & Container/SBOM Gates

- **Wave/Phase**: `W6` / `C` | **Role**: `QA` | **LoE**: `med` | **Depends On**: `W6-B1`, `W6-B5`
- **Owns (`.rs`)**: `crates/transmission-daemon/tests/cli_flags.rs` (`155`), `tests/entrypoint.rs` (`275`),
  `tests/healthcheck.rs` (`180`), `tests/rpc_compat.rs` (`195`), `tests/rpc_security.rs` (`195`),
  `tests/signals.rs` (`165`), `tests/common/mod.rs` (`250`)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: *(none)*
- **Read-Only Inputs**: [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [image-rpc-contract.md](../03-current-port/image-rpc-contract.md),
  [06-verification.md](../06-verification.md), [ci-gates.md](../06-verification/ci-gates.md)
- **Objective & Edge Cases**: Prove end-to-end `-d`/positional-arg `exit 1`, `PUID`/`PGID`, `TR_SETTING_*`, `0o600`,
  `tests/entrypoint.rs` canonical `Cases 1..8` in [concurrency-storage.md](../02-architecture/concurrency-storage.md)
  §5.3 (`Cases 1..2` fresh seed, `Case 3` pinned-inode/`Case 4` `ENOENT` `.bak` restore before defaults/RPC, `Case 5`
  stale cleanup, `Case 6` fail-closed `EngineError::ConfigCorrupt` `exit 1` with `0` defaults/RPC bind, `Cases 7..8`
  `EBUSY` snapshots), TCP/IPv6/`unix:` `401`/`409`/`200` healthcheck, Tr4/Tr5 batch/`gzip`, `unix:` `<108B`/per-IP
  LRU/`404` XSS, `SIGHUP`/`<=8.0s` `SIGTERM`, plus `T2` `cargo xtask image` (`<=95M`/`<=8.5M`, `DT_NEEDED`) and `sbom`.
- **Verify (`T0`)**:
```sh
cargo test -p transmission-daemon --test cli_flags --test entrypoint --test healthcheck --offline &&
cargo test -p transmission-daemon --test rpc_compat --test rpc_security --test signals --offline
```
