# Wave 2 (`W2`): `crates/tr-engine` Core (`error`/`log`/`seams`/`disk`/`bandwidth`/`torrent`)

## Wave Summary

- **Goal**: Implement `ENGINE_RULES` `#1..#6`, `#8`, `#9` in `crates/tr-engine` (concrete `EngineSeams`, single
  `LogRing`, `spawner` sole spawn site + `DiskPool(3)`/`DnsProcPool(2)`, `openat`-confined `disk`, `bandwidth`, and
  `torrent` aggregate), setting full `tr-engine/Cargo.toml` deps upfront so `W3..W5` never touch `Cargo.toml`/
  `Cargo.lock`.
- **Depends On**: `W1-C2`.
- **Totals**: `36` `.rs` (`6,585`L), `1` non-Rust (`crates/tr-engine/Cargo.toml`), `7` cards (`1A + 5B + 1C`).
- **Concurrency / Sub-Layers (`MaxW = 3`)**:
  - `Layer 0`: `W2-A1` -> `Layer 1`: `W2-B1`, `W2-B3` -> `Layer 2`: `W2-B2`, `W2-B4` (`W2-B4` depends on `W2-A1, W2-B1`)
    -> `Layer 3`: `W2-B5` -> `Layer 4`: `W2-C1` (up to `3` concurrent Phase-B cards: `W2-B2`, `W2-B3`, `W2-B4`).
- **Wave Exit Gates**:
  - `T0`: `cargo xtask tier t0 --card <ID>` (`--locked --offline` after `W2-A1`).
  - `T1`: `cargo xtask tier t1` (`--lib --bins` + `tr-codec --tests`, `engine-dag`, `engine-boundary`,
    `check-dag --through-card W2-C1`, `audit`, `clippy`).
  - `T2`: `cargo test -p tr-engine --test disk_cross_open --locked --offline` (`W2-C1`; `T2` owns `disk_cross_open`,
    `0` overlap with `T1`).
- **Main Risks**: [R-05](../07-decisions-risks/risks-questions.md) (`openat`, `F_OFD_SETLK`, `quotactl`,
  `EBUSY` `.bak`), [R-06](../07-decisions-risks/risks-questions.md) (`DiskPool(3)` drain barrier),
  [R-07](../07-decisions-risks/risks-questions.md) (`arm64` `#[cfg(linux)]` syscall parity).

---

### `W2-A1` (`W2` / Phase A | Role: `Arch` | LoE: `high`)
- **Depends On**: `W1-C2`
- **Owns (.rs)**: `crates/tr-engine/src/{lib.rs (90), error.rs (135), log.rs (175), stats.rs (155), spawner.rs (210)}`,
  `crates/tr-engine/src/seams_tests.rs` (`170`L), `seams/{mod.rs (185), privacy.rs (155)}`,
  `disk/{mod.rs (120), confined_fs.rs (220), lock.rs (240)}`, `{bandwidth,torrent}/mod.rs` (`145/155`) (`2,155`L)
- **Owns (non-Rust)**: `crates/tr-engine/Cargo.toml`
- **Modifies**: `Cargo.toml`, `Cargo.lock`
- **Read-Only Inputs**: [02-architecture.md](../02-architecture.md),
  [tree-engine.md](../02-architecture/tree-engine.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [seams-errors-logs.md](../02-architecture/seams-errors-logs.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md), [04-dependencies.md](../04-dependencies.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md)
- **Objective & Edge Cases**: Set **all** `tr-engine/Cargo.toml` dependencies upfront (zero `W3..W5`
  `Cargo.toml`/`Cargo.lock` edits) and re-resolve `Cargo.lock` offline. Register `#1..#6, #8, #9` as
  `#[doc(hidden)] pub mod` in `lib.rs` (zero stubs / zero `allow(dead_code)`) and re-export
  `tr_engine::{ConfigLock, acquire_config_lock, recover_settings_backup, write_settings_atomic}` at top level so
  `transmission-daemon` obeys `engine-boundary` (`disk/lock.rs`, `0` new `.rs` files). Encapsulate `Arc` inside `Clone`
  newtypes (`LogRing` implementing `log::Log`, `ManualClock`, `HookRecorder`). Implement `0`-generic `EngineSeams`,
  `PrivacyProfile::{UpstreamCompat, VpnStrict}`, `spawner.rs` (`JoinSet` + `DiskPool(3)`/`DnsProcPool(2)`). `openat`
  `ConfinedDir` enforces `O_DIRECTORY|O_CLOEXEC` (plus `O_NOFOLLOW` on dirs/files in `VpnStrict`; NO `st_nlink` on
  dirs) and opened regular files enforce `S_ISREG` + `st_nlink <= 1` in `VpnStrict` only. `ConfigLock(OwnedFd)` uses
  `#[cfg(linux)]` `F_OFD_SETLK`. `write_settings_atomic` + `recover_settings_backup` enforce `DIFF-77` fail-closed
  `EngineError::ConfigCorrupt` and the 6-case `settings.json`/`.bak`/`.tmp` state machine: (1) `0`-byte
  `settings.json` without `.bak` = fresh/no-settings seed (NOT corrupt); (2) non-empty corrupt `settings.json`
  without valid `.bak` (or dual-corrupt) -> `EngineError::ConfigCorrupt`; (3) `ENOENT` or corrupt `settings.json` +
  valid `.bak` -> restore `.bak` into pinned inode + unlink `.bak`; (4) valid `settings.json` + stale
  `.bak`/`.tmp`/`.bak.tmp` -> stale cleanup; (5) `EBUSY` save w/ valid prior JSON snapshots prior JSON into `0o600`
  `.bak.tmp` -> `fsync` -> `renameat` `.bak` -> `fsync` `config_dir` `dirfd` before `O_WRONLY|O_TRUNC` pinned
  `settings.json` -> `fsync` -> unlink `.bak`/`.tmp`; (6) `EBUSY` save w/ empty or corrupt existing `settings.json`
  snapshots the new payload to `.bak.tmp` before overwrite.
- **Verify (T0)**: `cargo test -p tr-engine seams_tests --offline`

### `W2-B1` (`W2` / Phase B | Role: `Engine` | LoE: `high`)
- **Depends On**: `W2-A1`
- **Owns (.rs)**: `crates/tr-engine/src/disk/{open_files.rs (195), inout.rs (195), prealloc.rs (165)}`,
  `crates/tr-engine/src/disk/disk_confine_tests.rs` (`200`L) (`755`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-engine/src/disk/mod.rs`
- **Read-Only Inputs**: [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement `32`-FD `OpenFiles` LRU returning `SharedFd(Arc<File>)` `Clone` newtype
  (keeping `Arc` inside `open_files.rs`), short-I/O `FileExt::{read_at, write_at}` loop (`inout.rs`, no `nix/uio`,
  fixes `UB-utils-114`/`UB-inout-001`), sparse/full `prealloc.rs` (`#[cfg(linux)]` `min(quotactl USRQUOTA, fstatvfs)`),
  and `disk_confine_tests.rs` (explicitly testing: ordinary nested directory `st_nlink >= 2` accepted in `VpnStrict`,
  multiply linked regular file `st_nlink > 1` rejected with `EngineError::PathEscape` in `VpnStrict` / permitted in
  `UpstreamCompat`, interrupted `EBUSY` write recovery across all 6 `settings.json`/`.bak`/`.tmp` states (`0`-byte
  without `.bak` = fresh/no-settings seed, NOT corrupt; corrupt existing `settings.json` on `EBUSY` save snapshots new
  payload to `.bak.tmp`; `ENOENT` + `.bak` restore into same pinned `(st_dev, st_ino)` preserving auth; stale
  `.bak`/`.tmp`/`.bak.tmp` cleanup; and `DIFF-77` dual-corrupt / unrecoverable corrupt fail-closed
  `EngineError::ConfigCorrupt`).
- **Verify (T0)**: `cargo test -p tr-engine disk_confine_tests --offline`

### `W2-B2` (`W2` / Phase B | Role: `Engine` | LoE: `high`)
- **Depends On**: `W2-B1`
- **Owns (.rs)**: `crates/tr-engine/src/disk/{cache.rs (220), relocate.rs (200), disk_cache_tests.rs (185)}` (`605`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-engine/src/disk/mod.rs`
- **Read-Only Inputs**: [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement `4 MiB` active write-back block cache inside the `64 MiB` shared `BlockPool`
  burst ceiling (90% watermark, zero-copy `Bytes`), cross-FS `relocate.rs` (`<hash>.move.pending` journal + atomic
  `dirfd` `renameat`, allowlisted `sync_all`/`sync_data`), and `disk_cache_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-engine disk_cache_tests --offline`

### `W2-B3` (`W2` / Phase B | Role: `Engine` | LoE: `med`)
- **Depends On**: `W2-A1`
- **Owns (.rs)**: `crates/tr-engine/src/bandwidth/{limiter.rs (205), groups.rs (165), alt_speeds.rs (180)}`,
  `crates/tr-engine/src/bandwidth/bandwidth_tests.rs` (`180`L) (`730`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-engine/src/bandwidth/mod.rs`
- **Read-Only Inputs**: [01-upstream.md](../01-upstream.md), [settings-cli.md](../01-upstream/settings-cli.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement `500ms` hierarchical bandwidth allocator
  (`session -> group -> torrent -> peer`), named groups (`UB-rpcimpl-groupset-001` negative limit guards), and
  `alt_speeds.rs` using `tr_codec::tzif` + `EnvMode` local time (`UB-rpc-400` midnight-crossing schedule), plus
  `bandwidth_tests.rs`. Runs in parallel with `W2-B1`, `W2-B2`, and `W2-B4`.
- **Verify (T0)**: `cargo test -p tr-engine bandwidth_tests --offline`

### `W2-B4` (`W2` / Phase B | Role: `Engine` | LoE: `high`)
- **Depends On**: `W2-A1`, `W2-B1`
- **Owns (.rs)**: `crates/tr-engine/src/torrent/{state.rs (210), lifecycle.rs (215), queue.rs (190), verify.rs (215)}`,
  `crates/tr-engine/src/torrent/torrent_core_tests.rs` (`185`L) (`1,015`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-engine/src/torrent/mod.rs`
- **Read-Only Inputs**: [workflows.md](../01-upstream/workflows.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Explicitly depends on `W2-A1, W2-B1` so `verify.rs` uses `disk/{inout,open_files}`
  directly (`256 KiB` sequential SHA-1, `100ms/s` throttle, monotonic `verify_gen` barrier fixing `UB-verify-001`).
  Implement `TorrentState` typestate, legacy `.resume` sans usable `blocks` loading as status `0` paused
  (`torrent.cc:1031-1043`), single-owner `lifecycle` (`UB-torrent-002/003`), `queue.json`, and `torrent_core_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-engine torrent_core_tests --offline`

### `W2-B5` (`W2` / Phase B | Role: `Engine` | LoE: `med`)
- **Depends On**: `W2-B2`, `W2-B3`, `W2-B4`
- **Owns (.rs)**: `crates/tr-engine/src/torrent/{storage_loc.rs (205), limits.rs (185), peers_stats.rs (180)}`,
  `crates/tr-engine/src/torrent/{completion.rs (195), magnet_dl.rs (180), torrent_tests.rs (200)}` (`1,145`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-engine/src/torrent/mod.rs`
- **Read-Only Inputs**: [workflows.md](../01-upstream/workflows.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement `storage_loc` (`set_location`, `rename_path`, `.part` cleanup), `limits.rs`
  (imports `seams, stats, disk, bandwidth` only per `ENGINE_RULES`), `peers_stats`, `completion` (atomic `.part` strip),
  BEP 9 `magnet_dl`, and `torrent_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-engine torrent_tests --offline`

### `W2-C1` (`W2` / Phase C | Role: `QA` | LoE: `med`)
- **Depends On**: `W2-B5`
- **Owns (.rs)**: `crates/tr-engine/tests/disk_cross_open.rs` (`180`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: *(none)*
- **Read-Only Inputs**: [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [06-verification.md](../06-verification.md), [ci-gates.md](../06-verification/ci-gates.md)
- **Objective & Edge Cases**: Land `tests/disk_cross_open.rs` exercising real confined `openat` (`UpstreamCompat`
  symlinks and `st_nlink > 1` vs `VpnStrict` `O_NOFOLLOW`, ordinary nested directory `st_nlink >= 2` accepted, multiply
  linked regular file `st_nlink > 1` -> `EngineError::PathEscape`), `F_OFD_SETLK` contention, `<hash>.move.pending`
  cross-FS moves, and all 6 `settings.json`/`.bak`/`.tmp` states (`0`-byte without `.bak` = fresh/no-settings seed, NOT
  corrupt; corrupt existing `settings.json` on `EBUSY` save snapshots new payload to `.bak.tmp`; `ENOENT` + `.bak`
  restore into same pinned `(st_dev, st_ino)` preserving auth; stale `.bak`/`.tmp`/`.bak.tmp` cleanup; and `DIFF-77`
  fail-closed `EngineError::ConfigCorrupt`); pass `W2` `T1` + `T2` exit gates.
- **Verify (T0)**: `cargo test -p tr-engine --test disk_cross_open --offline`
