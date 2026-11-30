# Concurrency Model & Confined Storage (`tr-engine`)

Defines the single-owner async reactor, bounded pools, `<=8.0s` save-first shutdown barrier, and `openat`-confined
storage for `crates/tr-engine`. See [architecture overview](../02-architecture.md) for `ENGINE_RULES`,
[`tree-engine.md`](./tree-engine.md) for `.rs` paths/LOC, [`seams-errors-logs.md`](./seams-errors-logs.md) for
`EngineSeams`/`ConfigLock`/`ConfinedDir`/`TorrentState`, and [`privacy-hardening.md`](./privacy-hardening.md) for
`PrivacyProfile`.

---

## 1. Single-Owner `current_thread` Reactor & Bounded Channels

- **Runtime flavor**: `tokio 1.54.1` (`rt`, `net`, `time`, `sync`, `io-util`, `signal`, `macros`; **no**
  `rt-multi-thread`). `clippy.toml` and `xtask check` ban `std::thread`, `LocalSet`, `Semaphore`,
  `unbounded_channel`, and `Arc`/`Mutex`/`RwLock` outside allowlisted files (see
  [enforcement-budgets.md](./enforcement-budgets.md)).
- **Single-owner `SessionActor`** (`src/session/actor.rs`): Owns all `Torrent` aggregates, `BandwidthTree`,
  `PeerMgr`, queues, and `ViewCursor` exclusively on the reactor thread, eliminating upstream `~tr_session` /
  `tr_torrentNew` shutdown races (`UB-torrent-002`, `UB-torrent-003`; see
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)).
- **`EngineHandle` (`src/session/mod.rs`)**: Exposes `20` bounded `mpsc(64)` async commands (`load_torrents`,
  `torrent_{add,get,set,action,remove,set_location,rename_path}`, `session_{get,set,stats}`, `group_{get,set}`,
  `blocklist_update`, `port_test`, `free_space`, `reload`, `settings`, `save_state`, `drain_log`), plus
  `Engine::events()`, `Engine::died()`, and `Engine::close(deadline) -> (CloseReport, ConfigLock)`.

### Four Mandatory No-Await Rules (`SessionActor` `select!` Loop)

1. **Inbox & timer awaits only**: `SessionActor` awaits ONLY `select!` inboxes and timers—never awaits channel sends,
   `JoinHandle`, `Mutex`, files, sockets, or `oneshot` replies.
2. **Exclusive socket ownership & non-blocking UDP**: Each `PeerIo` task exclusively owns its stream; `DualUdpSockets`
   (`src/net/udp_mux.rs`) uses non-blocking `try_send_to`, dropping packets on `WouldBlock` with zero `.await`.
3. **Bounded inbound senders & saturation policy**: Every channel into `SessionActor` is bounded (see table); RPC
   callers use `try_send` and return HTTP `503` when full, peers/fetch tasks `.await`, and UDP drops on `Full`.
4. **Non-blocking outbound sends**: `SessionActor` sends to peers, pools, and mediators ONLY via `try_send`—never
   blocks or `.await`s a slow consumer (full peer channels trigger clean disconnect).

| Channel / Bridge | Bound | Direction & Saturation Policy |
|---|---:|---|
| `EngineHandle` cmd inbox | `64` | RPC/app -> `SessionActor`: `try_send` -> HTTP `503` on `Full` (`DIFF-50`) |
| `DiskPool` / `DnsProcPool` | Bounded `mpsc` | `SessionActor` `try_send`; pools reply on bounded inbox (`await`) |
| `PeerIo` / `http_fetch` | Bounded `mpsc` | Tasks `.await` to actor; actor uses `try_send` (drop/disconnect) |
| `DualUdpSockets` / discovery | Bounded `mpsc` | Inbound drops `Full`; outbound `try_send_to` drops `WouldBlock` |

---

## 2. `spawner.rs` Sole Spawn Site & Bounded Blocking Pools

`crates/tr-engine/src/spawner.rs` is the **sole** allowed site for `tokio::spawn`, `JoinSet`, and
`tokio::task::spawn_blocking` inside `tr-engine` (`<=6` OS threads total: `1` reactor + `3` disk + `2` DNS/proc; the
sync caller—`DaemonApp::run`, `tr-harness`, or sync `#[test]` in `crates/tr-engine/tests/shutdown_barrier.rs`—builds
`tokio::runtime::Builder::new_current_thread().enable_all().max_blocking_threads(5)`):

| Executor / Pool | Cap | Owned Work | Reaping / Drain |
|---|---:|---|---|
| Reactor `JoinSet` | Async | `PeerIo`, `hyper` fetch, `UdpMux`, discovery | Tracked in `JoinSet`; drained on close |
| `DiskPool(3)` | `3` OS | `openat`, `FileExt`, `fsync`, verify, move, quota | Drained pre-`shutdown_timeout` |
| `DnsProcPool(2)` | `2` OS | `ToSocketAddrs` (V4 if v6 off; proxy skips), `execvp` | `child.wait()`; drop queued |

- **Zero `/bin/sh` & zero `SIGCHLD` stealing**: `src/session/scripts.rs` runs hooks via `DnsProcPool(2)` with
  `env_clear()` + direct `execvp` (allowlisted `PATH`, `TZ`, `10` `TR_*` vars only) and reaps each child via
  `child.wait()`, avoiding global `SIGCHLD` conflicts with `transmission-daemon`.
- **Non-abortable `spawn_blocking` caveat**: `tokio::task::spawn_blocking` tasks cannot be aborted once started.
  On shutdown, `Engine::close(deadline)` drops queued (unstarted) `DnsProcPool(2)` tasks and records any active
  stalled count in `CloseReport`; the synchronous caller then calls `runtime.shutdown_timeout(remaining)` outside
  `block_on` before dropping `ConfigLock` (see §4).

---

## 3. Coalesced Reactor Timers

`crates/tr-engine/src/session/timers.rs` coalesces periodic work onto four reactor intervals:

- **`25..75ms` random single-shot** (`UtpInterval * 0.5..1.5`, `upstream/libtransmission/tr-utp.cc:76,143-169`): uTP
  congestion, retransmits, `utp_read_drained`.
- **`500ms`** (`BandwidthTimerPeriod`, `upstream/libtransmission/peer-mgr.cc:1151`): `BandwidthTree`, dials, chokes.
- **`10s`** (`RechokePeriod`, `peer-mgr.cc:1153`): upload rechoke; `OptimisticUnchokeMultiplier = 4`
  (`peer-mgr.cc:2081`) keeps the optimistic peer immune for `4` passes and rotates on the `5th` pass (`~50s`).
- **`1m`** (`PeerInfoPeriod`, `peer-mgr.cc:1152`): swarm stats refresh and dirty `.resume` / `stats.json` / `queue.json`
  saves.

---

## 4. `<=8.0s` Save-First Shutdown Barrier (`DIFF-01`)

`Engine::close(deadline)` (`src/session/shutdown.rs`) runs inside Docker's `10s` `stop_grace_period`, replacing the
`15s` upstream `tr_sessionClose` default (`upstream/libtransmission/transmission.h:258`) with a `<=8.0s` save-first
sequence:

1. **Save session metadata & flush cache**: Reject new RPC mutations/handshakes, save `settings.json`,
   `bandwidth-groups.json`, and `queue.json`, and flush dirty `4 MiB` write-back cache blocks through `DiskPool(3)`.
2. **Stop torrents & save `.resume`**: Stop active torrents in **descending order of downloaded bytes** so largest
   state transfers flush `.resume` first under tight shutdown deadlines.
3. **Conditional `dht.dat` & `stats.json`**: Overwrite `dht.dat` ONLY if `may_write_config_dir && (ready_v4 ||
   ready_v6)` (`good >= 40`, `upstream/libtransmission/tr-dht.cc:169-172,415-461`; see
   [protocols.md](../01-upstream/protocols.md) for `id`, `id_timestamp`, `nodes`, `nodes6`, `MaxNodes = 300`), then
   persist `stats.json`.
4. **Network drain & `<=2.0s` unmap**: Emit bounded `stopped` tracker announces, close TCP/uTP peers, abort/drain
   reactor `JoinSet`, and run UPnP/NAT-PMP unmap (`src/discovery/portmap.rs`, `<=2.0s` cap).
5. **`DiskPool` drain & bounded shutdown**: Because `tokio::task::spawn_blocking` tasks cannot be aborted once started,
   `Engine::close(deadline)` drains `DiskPool(3)` durable saves first within `<=8.0s` (aborting active verify
   generation), evicts all `32`-FD LRU handles, drops queued (unstarted) `DnsProcPool(2)` work, logs/records any active
   stalled `DnsProcPool(2)` count in `CloseReport`, and hands `ConfigLock` back per §5.2.

---

## 5. Confined Storage, Locking & Atomic Persistence

### 5.1 `openat` Confinement (`src/disk/confined_fs.rs`)

- **Directory roots & segment walk (`ConfinedDir(OwnedFd)`)**: Roots and walked directory segments open via
  `nix::fcntl::openat` with `O_DIRECTORY | O_CLOEXEC` (plus `O_NOFOLLOW` on the root and every walked segment in
  `VpnStrict` ONLY; `UpstreamCompat` follows symlinks). **No `st_nlink` check** runs on directories, since POSIX/ext4
  directories have `st_nlink >= 2` (see [privacy-hardening.md](./privacy-hardening.md)).
- **Opened regular files & inode tracking**: Subpaths pre-validated by `tr_codec::metainfo::sanitize_subpath` are
  walked segment-by-segment from the parent `dirfd`. Opened regular files enforce `O_CLOEXEC` (plus `O_NOFOLLOW` in
  `VpnStrict`) and `fstat` checking `S_ISREG` + **`st_nlink <= 1` in `VpnStrict` ONLY** (`UpstreamCompat` follows
  symlinks and permits `nlink > 1`). Any `..`, leading `/`, NUL, `ELOOP`, non-regular file, or `VpnStrict` `nlink > 1`
  returns `EngineError::PathEscape`; `fstat` records `(st_dev, st_ino)` across open, verify, rename, and relocate.

### 5.2 Single-Owner `ConfigLock` (`src/disk/lock.rs`)

- **`F_OFD_SETLK` & public re-exports**: `crates/tr-engine/src/lib.rs` re-exports
  `tr_engine::{ConfigLock, acquire_config_lock, recover_settings_backup, write_settings_atomic}` backed by
  `disk/lock.rs` (obeying `engine-boundary`, zero new `.rs` files). Locks `<config_dir>/lock`
  (`upstream/libtransmission/config-dir-lock.cc:19`) on Linux (`#[cfg(target_os = "linux")]`) using `F_OFD_SETLK`
  (`upstream/libtransmission/file-posix.cc:919,940`; non-Linux dev builds use `flock`). Polls up to `15s` (`1s`
  interval per `upstream/daemon/daemon.cc:867-884`) before returning `EngineError::ConfigLockContended`.
- **Single caller of `recover_settings_backup` per process**:
  - **Entrypoint (`entrypoint.rs`, before `execvp`)**: `acquire_config_lock` (`&ConfigLock`) ->
    `recover_settings_backup` -> `config_load` / `write_settings_atomic` -> drop `ConfigLock` BEFORE `execvp`.
  - **Daemon (`run.rs`)**: `acquire_config_lock -> recover_settings_backup -> config_load(&lock) ->`
    `Engine::start(..., lock) -> Engine::close -> runtime.shutdown_timeout -> drop(ConfigLock)`.
  - **`config_load.rs` and `session/init.rs` NEVER call `recover_settings_backup`** (and `config_load.rs` accepts
    caller-held `&ConfigLock`, never calling `acquire_config_lock`).

### 5.3 Atomic `fsync`, Bind-Mount `EBUSY` `.bak` & Cross-FS Move Journal

- **Atomic writes (`write_settings_atomic`, `src/disk/lock.rs`)**: Standard state files write `<name>.tmp`, call
  `sync_all`/`sync_data` (`fsync`, `clippy-allow-audit` allowlisted in `disk/{lock,relocate}.rs`), `renameat` inside
  `config_dir` `ConfinedDir`, and `fsync` `config_dir` `dirfd`.
- **`EBUSY` pinned-inode rewrite (`settings.json`)**: Single-file bind mounts return `EBUSY` on `renameat`. On
  `EBUSY`, `write_settings_atomic` snapshots prior valid JSON bytes into `settings.json.bak.tmp` (`0o600`, **Case 7**),
  or—if existing `settings.json` is empty or corrupt (**Case 8**)—snapshots the new validated payload (NEVER corrupt
  bytes). It runs `fsync` -> `renameat` to `settings.json.bak` -> **`fsync` `config_dir` `dirfd`** BEFORE
  `O_WRONLY | O_TRUNC` write + `fsync` on pinned `settings.json` (preserving `(st_dev, st_ino)` and `0o600`, tolerating
  RO bind-mount `chmod`), then unlinks `.bak`/`.tmp` and `fsync`s `config_dir`.
- **Startup/save state matrix (`recover_settings_backup` & `write_settings_atomic`, under `ConfigLock` pre-RPC)**:

| Case | `settings.json` & `.bak`/`.tmp` | Action & Outcome |
|---:|---|---|
| 1 | `ENOENT` + NO `.bak` | First start (no settings): seed `10`-key `0o600` (`entrypoint`) or defaults (`daemon`) |
| 2 | `0`-byte + NO `.bak` | Fresh empty bind-mount (no settings yet): seed/defaults, NOT corrupt |
| 3 | 0-B/corrupt + valid `.bak` | Restore `.bak`->pinned `(st_dev,st_ino)` (0o600, fsync), unlink `.bak`, dir fsync |
| 4 | `ENOENT` + valid `.bak` | Interrupted write: restore `.bak` -> `settings.json` (`0o600`, `fsync`, dir `fsync`) |
| 5 | Valid + stale `.bak`/`.tmp`/`.bak.tmp` | Unlink stale `.bak`/`.tmp`/`.bak.tmp` + dir `fsync` (keep valid) |
| 6 | Corrupt+no/bad `.bak`; 0-B/ENOENT+bad `.bak` | `ConfigCorrupt` (`exit 1`,`DIFF-77`); keep files, no defaults/RPC |
| 7 | `EBUSY` (valid) | Prior->`.bak.tmp` (`0o600`) fsync -> `.bak`+dir fsync -> `O_TRUNC`+fsync -> unlink+dir fsync |
| 8 | `EBUSY` (empty/corrupt) | New->`.bak.tmp` (`0o600`) fsync->`.bak`+dir fsync->`O_TRUNC`+fsync->unlink+dir fsync |

  **Case 3** preserves the pinned `(st_dev, st_ino)` inode and unlinks `.bak`; **Case 6** fails closed
  (`EngineError::ConfigCorrupt`) and never applies defaults or binds RPC.
- **Cross-FS relocation (`src/disk/relocate.rs`)**: Same `st_dev` uses atomic `dirfd` `renameat` after cache flush
  and FD eviction. Cross-FS moves persist `<hash>.move.pending` in `config_dir` (`.tmp` + `fsync` + `renameat`),
  copy via confined `openat` + `fsync`, verify destination sizes, unlink sources, and remove `<hash>.move.pending`.
  `session/init.rs` detects `<hash>.move.pending` on startup and recovers or rolls back cleanly.

---

## 6. Short-I/O, FD LRU, Block Cache, Quota, Verify & Resume Parity

- **Short-I/O safe loop (`src/disk/inout.rs`)**: Uses `std::os::unix::fs::FileExt::{read_at, write_at}` (no `nix/uio`,
  no `pwritev`) in a loop advancing offset and slice across partial transfers and `EINTR`
  (`upstream/libtransmission/inout.cc:35-71`), fixing `UB-utils-114` (`file-posix.cc:503-508,629`) / `UB-inout-001`.
- **`OpenFiles` `32`-FD LRU (`src/disk/open_files.rs`)**: Caches up to `32` handles (`MaxOpenFiles = 32U`,
  `upstream/libtransmission/open-files.h:77`), returning `SharedFd(Arc<File>)` `Clone` newtypes (confining `Arc`
  strictly inside `open_files.rs`) keyed by `(TorrentId, FileIndex, writable)`; evicts on LRU, stop, or relocate.
- **`4 MiB` cache & `64 MiB` `BlockPool` (`src/disk/cache.rs`)**: Default `4 MiB` write-back cache (`cache_size_mbytes
  = 4U`, `upstream/libtransmission/session.h:455`) bounded by a shared `64 MiB` `BlockPool` ceiling (90% flush
  watermark) to stay within `44/66 MiB` RSS budgets.
- **Preallocation & quota (`src/disk/prealloc.rs`)**: Supports sparse (`ftruncate`) and full (`posix_fallocate` /
  zero-fill) preallocation. Computes `min(nix::sys::quota::quotactl_get USRQUOTA, fstatvfs)` under
  `#[cfg(target_os = "linux")]` (`fstatvfs` fallback on XFS, unsupported FS, or non-Linux dev hosts).
- **State serialization & `.part` completion**: `settings.json` uses **`tr_codec::json::state_files` +
  `tr_codec::compat`** (`Style::Tr4` key conversion on save unless `TR_SAVE_VERSION_FORMAT=5`, 4-space sorted output;
  see [settings-cli.md](../01-upstream/settings-cli.md) for all `87` keys). Piece completion
  (`src/torrent/completion.rs`) strips `.part` suffixes atomically via confined `dirfd` `renameat`.
- **Sequential `256 KiB` SHA-1 verify (`src/torrent/verify.rs`)**: Hashes `256 KiB` chunks (`1024 * 256`,
  `upstream/libtransmission/verify.cc:47`) with `100ms/s` sleep throttle (`session.h:470`, `verify.cc:93-100`). Uses a
  monotonic `verify_gen: u64` generation barrier + `DiskPool` drain instead of unlocked thread-ID polling
  (`UB-verify-001`, `verify.cc:202`, and `UB-completion-001`).
- **Status `0` paused load parity (`src/torrent/state.rs`)**: Legacy `.resume` files lacking usable `blocks` load as
  paused (status `0`), matching `upstream/libtransmission/torrent.cc:1031-1043`.
