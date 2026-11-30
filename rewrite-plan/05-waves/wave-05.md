# Wave 5: `tr-engine` Views, `SessionActor`, Shutdown Barrier & Privacy Audit (`view` || `session`)

## Wave Summary

- **Goal**: Complete `ENGINE_RULES` `#12` (`view`) and `#13` (`session`) in `crates/tr-engine`: revision-checked RPC
  projections (always `200` on attempt 3), `Engine`/`EngineHandle` (`mpsc(64)`, `20` commands), `ConfigLock` handoff,
  `<=8.0s` save-first shutdown (`Engine::close` + caller `runtime.shutdown_timeout`), `env_clear()` + `execvp`
  hooks, and single-owner `SessionActor`.
- **Depends On**: `W4-C1` (see [wave-04.md](wave-04.md), [task-dag.json](task-dag.json)).
- **Totals**: `6` cards (`1A + 4B + 1C`), `22` `.rs` files (`4,155` LOC), `0` non-Rust files, MaxWidth = `2`
  (`W5-B1` `view` || `W5-B2` `session/init..scripts`, joining at `W5-B3`).
- **`ENGINE_RULES` & `Cargo.toml`**: `view` (`#12`, imports `seams, stats, bandwidth, torrent, discovery, peer`, zero
  `tokio`) and `session` (`#13`, all `#1..#12`); `W2-A1` already declared full `tr-engine/Cargo.toml` deps, so NO
  `W3..W5` card edits `Cargo.toml` or `Cargo.lock`.
- **Wave Exit Gates**:
  - `T0` (per card): `cargo xtask tier t0 --card <ID>` (`fmt`, `clippy --all-targets -D warnings`, card test, `check`,
    `check-dag --through-card <ID>`).
  - `T1` (wave exit): `cargo xtask tier t1 [--card <ID>]` (or `--card W5-C1` mid-stream `W0..W8-B4`; omit `--card` at
    `W8-C1+`; workspace `--lib --bins` + `tr-codec --tests`, `xtask check`, `check-dag --through-card W5-C1`, `audit`;
    zero overlap with `T2`).
  - `T2` (`W5-C1`): `cargo xtask tier t2` ->
    `cargo test -p tr-engine --test verify_resume --test shutdown_barrier --test privacy_profiles --locked --offline`.
- **Main Risks**: `R-04` (`8`-vector `UpstreamCompat` vs `VpnStrict`), `R-05` (`openat`/`F_OFD_SETLK`/`EBUSY`), and
  `R-06` (`<=8.0s` shutdown barrier with stalled `DnsProcPool(2)`) in
  [risks-questions.md](../07-decisions-risks/risks-questions.md).

---

## Task Cards (`W5-A1`..`W5-C1`)

### `W5-A1` — `view` Cursor & `Engine` / `EngineHandle` Contracts

- **Wave / Phase / Role / LoE**: `W5` / `A` / `Arch` / `med` | **Depends On**: `W4-C1`
- **Modifies**: `crates/tr-engine/src/lib.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [02-architecture.md](../02-architecture.md),
  [tree-engine.md](../02-architecture/tree-engine.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md)
- **Owns (.rs)** (`2` files, `285`L):
  - `crates/tr-engine/src/view/mod.rs` (`145`L)
  - `crates/tr-engine/src/session/mod.rs` (`140`L)
- **Objective & Edge Cases**: Register `#[doc(hidden)] pub mod {view, session};` and public `Engine`, `EngineHandle`,
  `EngineEvent`, and `CloseReport` exports (`Engine::close(deadline) -> (CloseReport, ConfigLock)`) in
  `tr-engine/src/lib.rs`, preserving top-level
  `tr_engine::{ConfigLock, acquire_config_lock, recover_settings_backup, write_settings_atomic}` re-exports for
  `transmission-daemon` (`engine-boundary`).
  `view/mod.rs` defines the revision-checked RPC projection cursor: retries on concurrent revision change and falls
  back on attempt `3` to a synchronous snapshot so `torrent_get` **always** returns HTTP `200`. `session/mod.rs`
  defines `EngineHandle` (`cap=64` bounded `mpsc`, `20` `EngineCommand`s).
- **Verify (T0)**: `cargo check -p tr-engine --tests --offline`

### `W5-B1` — `62`-Key `SessionSnapshot` & `80`-Field `torrent_get` Projections

- **Wave / Phase / Role / LoE**: `W5` / `B` / `Engine` / `med` | **Depends On**: `W5-A1`
- **Modifies**: `crates/tr-engine/src/view/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [rpc-catalog.md](../01-upstream/rpc-catalog.md),
  [enums-and-rpc-wire.md](../01-upstream/enums-and-rpc-wire.md),
  [rpc-daemon.md](../02-architecture/rpc-daemon.md)
- **Owns (.rs)** (`4` files, `805`L):
  - `crates/tr-engine/src/view/session_view.rs` (`205`L)
  - `crates/tr-engine/src/view/torrent_scalars.rs` (`215`L)
  - `crates/tr-engine/src/view/torrent_nested.rs` (`215`L)
  - `crates/tr-engine/src/view/view_tests.rs` (`170`L)
- **Objective & Edge Cases**: Runs in parallel with `W5-B2` (disjoint `view/` subtree, zero `tokio`). Projects all `62`
  `session_get` keys + `session_stats` (`session_view.rs`), scalar `torrent_get` fields (`torrent_scalars.rs`), and
  nested `files`, `file_stats`, `peers`, `peers_from`, `trackers`, and `tracker_stats` (`torrent_nested.rs`) matching
  `80`-field schema (citing `upstream/libtransmission/rpcimpl.cc:988-1003`,
  `upstream/libtransmission/transmission.h:1436-1442`). `view_tests.rs`
  tests attempt-3 synchronous snapshot (`200`) and full `62` + `80` field projections.
- **Verify (T0)**: `cargo test -p tr-engine view_tests --offline`

### `W5-B2` — `init`, `<=8.0s` `shutdown`, Live `settings`, Coalesced `timers` & `execvp` `scripts`

- **Wave / Phase / Role / LoE**: `W5` / `B` / `Engine` / `high` | **Depends On**: `W5-A1`
- **Modifies**: `crates/tr-engine/src/session/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md),
  [settings-cli.md](../01-upstream/settings-cli.md), [protocols.md](../01-upstream/protocols.md),
  [enums-and-rpc-wire.md](../01-upstream/enums-and-rpc-wire.md)
- **Owns (.rs)** (`5` files, `965`L):
  - `crates/tr-engine/src/session/init.rs` (`205`L)
  - `crates/tr-engine/src/session/shutdown.rs` (`185`L)
  - `crates/tr-engine/src/session/settings.rs` (`205`L)
  - `crates/tr-engine/src/session/timers.rs` (`185`L)
  - `crates/tr-engine/src/session/scripts.rs` (`185`L)
- **Objective & Edge Cases**: `init.rs` verifies `settings.json` parses cleanly (never silently defaulting non-empty
  corrupt JSON, failing closed `EngineError::ConfigCorrupt` per `DIFF-77`; `recover_settings_backup` already ran once
  in `run.rs` under `ConfigLock` before `Engine::start`), loads groups/queue/`.resume`, and recovers
  `<hash>.move.pending`.
  `shutdown.rs` runs `<=8.0s` save-first `Engine::close(deadline) -> (CloseReport, ConfigLock)` (`DIFF-01`): flushes
  `4 MiB` cache, stops torrents in descending downloaded-byte order, saves `dht.dat` (`ready>=40`) + `stats.json`
  (`tr_codec::json::state_files`), emits `stopped` announces, runs `<=2.0s` portmap unmap, drains `DiskPool(3)`,
  evicts `32`-FD `OpenFiles` LRU, drops queued `DnsProcPool(2)` tasks, and records stalled `DnsProcPool(2)` count in
  `CloseReport` (single-owner `ConfigLock` + `runtime.shutdown_timeout(remaining)` lifecycle per
  [concurrency-storage.md](../02-architecture/concurrency-storage.md) §5.2). `settings.rs` saves `settings.json` via
  `write_settings_atomic` (`disk/lock.rs`) using `tr_codec::json::state_files` + `tr_codec::compat` (`Style::Tr4` unless
  `TR_SAVE_VERSION_FORMAT=5`), confines `session_set.{download_dir, incomplete_dir}` to startup `StorageRoots`, and
  locks discovery, blocklist, and scripts
  in `VpnStrict` (`DIFF-60..63`/`72..73`/`75..76`). `timers.rs` coalesces `25..75ms` uTP (`UtpInterval * 0.5..1.5`) +
  `500ms`/`10s`/`1m` ticks. `scripts.rs` runs `env_clear()` + direct `execvp` (no `/bin/sh`) + `Child::wait()` in
  `DnsProcPool(2)` with `PATH`/`TZ`/`10` `TR_*` + `TR_TORRENT_HOOK_ROOT` (`DIFF-05`/`06`/`75..76`; cites
  `upstream/libtransmission/session.cc:470-547`, `upstream/libtransmission/stats.cc:63-71`,
  `upstream/libtransmission/platform.cc:113-146`).
- **Verify (T0)**: `cargo check -p tr-engine --tests --offline`

### `W5-B3` — `on_io`, `on_peer`, Discovery `mediators`, `listeners` & `session_core_tests`

- **Wave / Phase / Role / LoE**: `W5` / `B` / `Engine` / `high` | **Depends On**: `W5-B1`, `W5-B2`
- **Modifies**: `crates/tr-engine/src/session/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [workflows.md](../01-upstream/workflows.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [seams-errors-logs.md](../02-architecture/seams-errors-logs.md)
- **Owns (.rs)** (`5` files, `930`L):
  - `crates/tr-engine/src/session/on_io.rs` (`195`L)
  - `crates/tr-engine/src/session/on_peer.rs` (`205`L)
  - `crates/tr-engine/src/session/mediators.rs` (`175`L)
  - `crates/tr-engine/src/session/listeners.rs` (`170`L)
  - `crates/tr-engine/src/session/session_core_tests.rs` (`185`L)
- **Objective & Edge Cases**: `on_io.rs` dispatches `DiskPool(3)` read/write/verify/relocate completions
  (`UB-completion-001` + `verify_gen` barrier). `on_peer.rs` attaches handshakes, handles piece/metadata completions,
  and disconnects slow peers on full outbound queues. `mediators.rs` bridges the `DhtEvent` found-peer channel
  (`mpsc::Sender<DhtEvent>`) alongside bounded discovery channels (DHT, LPD, trackers, portmap, blocklist).
  `listeners.rs` binds fail-closed TCP/UDP peer listeners. `session_core_tests.rs`
  tests `init`, the `<=8.0s` `Engine::close` + stalled-DNS shutdown lifecycle in
  [concurrency-storage.md](../02-architecture/concurrency-storage.md) §5.2, settings, timers, and `env_clear` hooks.
- **Verify (T0)**: `cargo test -p tr-engine session_core_tests --offline`

### `W5-B4` — Single-Owner `SessionActor` Loop & Torrent Command Handlers

- **Wave / Phase / Role / LoE**: `W5` / `B` / `Engine` / `high` | **Depends On**: `W5-B3`
- **Modifies**: `crates/tr-engine/src/session/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [workflows.md](../01-upstream/workflows.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md)
- **Owns (.rs)** (`3` files, `630`L):
  - `crates/tr-engine/src/session/actor.rs` (`215`L)
  - `crates/tr-engine/src/session/cmd_torrent.rs` (`215`L)
  - `crates/tr-engine/src/session/session_tests.rs` (`200`L)
- **Objective & Edge Cases**: `actor.rs` runs the `current_thread` `select!` loop enforcing all **4 no-await rules**:
  (1) await ONLY `select!` inboxes/timers (never channel sends, `JoinHandle`, `Mutex`, files, sockets, or `oneshot`);
  (2) exclusive `PeerIo` socket ownership + non-blocking `try_send_to` UDP; (3) bounded inbound channels; (4) `try_send`
  only on outbound actor sends (full peer channel triggers clean disconnect). `cmd_torrent.rs` implements add,
  duplicate `TorrentId` dedup (`UB-rpcimpl-remove-001`/`start-001`), verify, rename, and `set_location`
  (`PathEscape` in `VpnStrict`, `DIFF-60..63`). `session_tests.rs` exercises actor inbox, `cmd_torrent`, and
  `on_io`/`on_peer` mediators via `EngineSeams`.
- **Verify (T0)**: `cargo test -p tr-engine session_tests --offline`

### `W5-C1` — Wave 5 `T2` Integration Suites (Verify/Resume, Shutdown Barrier & Privacy Audit)

- **Wave / Phase / Role / LoE**: `W5` / `C` / `QA` / `med` | **Depends On**: `W5-B4`
- **Modifies**: *(none)* | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md), [06-verification.md](../06-verification.md),
  [ci-gates.md](../06-verification/ci-gates.md)
- **Owns (.rs)** (`3` files, `540`L):
  - `crates/tr-engine/tests/verify_resume.rs` (`175`L)
  - `crates/tr-engine/tests/shutdown_barrier.rs` (`160`L)
  - `crates/tr-engine/tests/privacy_profiles.rs` (`205`L)
- **Objective & Edge Cases**: `verify_resume.rs` tests multi-file `256 KiB` SHA-1 verify, `.part` atomic rename, and
  legacy status `0` resume reload. `shutdown_barrier.rs` runs a synchronous `#[test]` with `current_thread` `Runtime`
  (`max_blocking_threads(5)`, `<=6` OS threads), verifying `DiskPool(3)` drain, deterministic stalled-DNS
  `DnsProcPool(2)` `CloseReport` count, and the `<=8.0s` shutdown lifecycle in
  [concurrency-storage.md](../02-architecture/concurrency-storage.md) §5.2. `privacy_profiles.rs` executes the
  8-vector `UpstreamCompat` vs `VpnStrict` leak audit across `tr-engine`.
- **Verify (T0)**:
```sh
cargo test -p tr-engine --test verify_resume --test shutdown_barrier --test privacy_profiles --offline
```
