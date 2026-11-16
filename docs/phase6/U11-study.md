# Phase 6 U11: `shim::Global` and Z4 design study

Analysis only, no code changed. Sources: `crates/libtransmission/src/shim/global.rs`, grep over `crates/`, `docs/phase6/U0-inventory.md`, `docs/upstream-watch/worklist-4.1.x.md`. Counts are from grep at branch `port` and are approximate.

## Verdicts

| Q | Topic | Verdict | Size |
|---|---|---|---|
| 1 | Make `Global::get` safe | **GO** (split into safe lazy / atomic / mutex forms; delete `unsafe fn get`) | ~34 statics, ~63 access sites, ~300 changed lines; 3 worklist files at a few lines each, 2 of them deferrable |
| 2 | `Result` errors | **PILOT** `tr_spawn_async` and `tr_sys_path_get_capacity`; no-go for the `file.rs` / `file_posix.rs` family | ~100 changed lines |
| 3 | Concurrency / API | **NO-GO** for restructuring; one micro-change rides on Q1 (`current_time` becomes an atomic) | 0 |
| 4 | Replace a C library | **NO-GO** for libevent, curl, libutp, dht, miniupnpc, libnatpmp, libpsl, libdeflate; **optional pilot** for crc32c, libb64, wildmat (own pure-Rust code, no new crate) | ~150 lines each, only if the owner wants it |

## Q1. `shim::Global`

### What it is

`Global<T>` (`shim/global.rs:9`) is `OnceLock<UnsafeCell<T>>` plus an init fn, with `unsafe impl Sync/Send` (`:15`, `:17`). `unsafe fn get(&self) -> &mut T` (`:37`) hands out an unchecked `&mut`; `get_ptr` (`:28`) has no callers outside the file (grep) and can go.

It stands only for C++ namespace-scope and function-local statics. It does **not** hold session state: the session, torrents and peers are reached through raw `*mut tr_session` pointers, a separate problem (the large `raw-deref` column of U0) that this study does not touch. The U0 `global` kind (214) is an over-count, because the classifier matches any `.get()`. Real `Global` access sites: 63 (about 48 production, 15 in tests) on 34 statics (31 production).

### Map of every global (statics, access sites, threads)

Threads in the port: the session thread (libevent loop, `session_thread.rs:448`; timers, RPC via evhttp, DHT, uTP and LPD callbacks all run on it), the curl thread (`web.rs:778`), the verify thread (`verify.rs:624`), a detached UPnP discovery thread (`port_forwarding_upnp.rs:566`), and the caller/main thread (daemon `main`, session init). DHT and uTP callbacks are libevent-driven on the session thread; they are not separate threads.

| Global | File:line | Sites | Threads touching it | Kind | Safe form |
|---|---|---|---|---|---|
| `current_time` | utils.rs:383 (read 402, write 412) | 2 | written by the session timer (session.rs:4795, 4873); read by `tr_time()` from any thread, so a non-atomic cross-thread read today (the curl thread uses `tr_time_msec`, not this) | counter | `AtomicI64`, Relaxed (removes a latent data race) |
| `tr_tier__next_key` | announcer.rs:1467 (use 1100) | 1 | session thread | counter | `AtomicUsize` |
| `id` (`next_unique_id`) | announce_list.rs:586 (worklist) | 1 | session thread (UB-announce_list-001 notes a latent race) | counter | `AtomicU64` |
| `tr_peer_info__n_known_connectable` | peer_mgr.rs:981 (worklist) | 4 | session thread | counter | `AtomicUsize` |
| `buf_logged` | net.rs:1752 | 2 | session thread (socket setup) | once-flag | `AtomicBool` |
| `strings_loaded` | crypto_utils_openssl.rs:83 | 2 | any thread formatting a crypto error | once-flag | `AtomicBool` or `Once` |
| `sigchld_handler_set` | subprocess_posix.rs:220 | 2 | session thread (script runner) | once-flag | `AtomicBool` or `Once` |
| `Watchdir__generic_rescan_interval_` | watchdir.rs:108 | 2 | session thread / tests | scalar | `AtomicI64` (ms) |
| `tr_optind` | tr_getopt.rs:175 | 6 | main thread only (CLI parsing) | scalar | `AtomicI32` |
| `verbose`, `use_curl_workaround` | announcer_http.rs:93, 590 | 2 | session thread | write-once | `LazyLock<bool>` |
| `ver`, `in_range` (x2) | web.rs:1210, 1223, 1236 | 3 | curl thread and session thread (both ask the curl version) | write-once | `LazyLock` |
| `style` | api_compat.rs:1979 | 1 | session thread | write-once (env) | `LazyLock` |
| `Generator`, `Prime` | peer_mse.rs:395, 400 | 3 | session thread (handshake) | write-once bignum | `LazyLock<key_t>` (needs `key_t: Sync`) |
| `Msec` | peer_mgr.rs:6278 (worklist) | 1 | session thread | constant | `const` or `LazyLock` |
| `Config__memory/speed/storage` | utils.rs:566-570 (use values.rs:657-677) | 3 | every thread that formats values; never mutated after init | write-once | `LazyLock<Config__Units<_>>` (`values.rs` already returns `&'static`, no API change) |
| `session_id_header`, `rpc_version_header` | utils/src/remote.rs:1609, 1611 | 2 | remote main thread | write-once | `LazyLock<Vec<u8>>` |
| `sync_handlers`, `async_handlers` | rpcimpl.rs:4969, 5018 (worklist) | 2 | session thread (dispatch at :5175, :5198); the handler **runs while the lookup reference is live** | read-only tables | `LazyLock`, no lock (see re-entrancy) |
| `MAP_STORAGE` | rpcimpl.rs:3674 (worklist) | 1 | session thread; filled on first call (:3676), iterated at :4790 | lazy-filled, then read-only | `LazyLock` fed by the existing fill code |
| `my_runtime` (quark table) | quark.rs:2989 | 5 | any thread calling `tr_quark_new` / `tr_quark_get_string`: session (RPC), main (settings load); upstream is unlocked, a latent race | mutable, append-only | `Mutex<Vec<&'static [u8]>>` |
| `tr_handshake__dh_pool` + `_mutex` | handshake.rs:518, 520 | 4 | session thread; already mutex-guarded in upstream | mutable under mutex | `std::sync::Mutex<Vec<DH>>`, drop the separate mutex global |
| `tr_net_init_mgr__instance` | utils.rs:1698 | 2 | `tr_lib_init` under `call_once` | once | `OnceLock<Box<_>>` |
| test statics: `DhtTest__ArbitraryPeerPort`, `BootstrapNodePort`, session_test `value` | tests/ | 13 | test thread | scalar | atomics |

(The `G`/`R`/`V` statics in `macro_probe_a.rs` and the `shim/global.rs` tests are probes.)

### Re-entrancy: would a Mutex or RefCell design deadlock or panic?

- **Where it would.** `sync_handlers` and `async_handlers` (rpcimpl.rs:5175, 5198): the `&mut` from `get()` stays live while the handler runs, and a handler can call back into RPC dispatch (nested request execution, tests). A `Mutex` there deadlocks, a `RefCell` panics (already borrowed). `MAP_STORAGE` has the same shape (iterated at rpcimpl.rs:4790 while accessors may call `session_accessors()` again). `Config__*` is handed out as `&'static` for the life of every `Value`.
- **Rule that avoids it.** Any global whose reference can outlive the access call is read-only after init and becomes a **shared** `&'static T` from `LazyLock`/`OnceLock` (no lock, no borrow flag, re-entrant by construction). Only globals mutated in place get a lock, and only where the critical section is a leaf with no callbacks: `my_runtime` (push and lookup only; `tr_quark_get_string` returns a `&'static [u8]` element, so the guard is dropped before it returns) and `dh_pool` (push/pop only, already mutex-held upstream, handshake.rs:530-558). Counters and flags are atomics, so there is no re-entrancy question.
- **Result.** No deadlock or panic path in the proposed design. A `RefCell`-based design is rejected (it panics on the handler path).

### Smallest safe design

1. Use std types directly (`Atomic*`, `LazyLock`, `OnceLock`, `Mutex`); no new wrapper is needed. `shim::Global` stays only until its last user is migrated.
2. Migrate in this order: (a) atomics and flags (11 statics), (b) write-once `LazyLock` (14), (c) `my_runtime`, `dh_pool`, `net_init_mgr`, (d) the three rpcimpl tables last.
3. `LazyLock<T>` in a `static` needs `T: Sync + Send`; this is a compile-time audit that the old `unsafe impl Sync` hid. Known gaps: `key_t` (peer_mse), `Config__Units`, and the boxed closures behind `SessionAccessors` / `SyncHandler` / `AsyncHandler` in rpcimpl.rs (add `+ Send + Sync` to the type aliases; non-capturing closures satisfy it; about 5 alias lines in a worklist file). If a `T` cannot be made `Sync` cheaply, leave that single static on the old type (renamed `UnsafeGlobal`, `get` stays `unsafe`) rather than adding an `unsafe impl Sync` in the user file.
4. When the last user is gone, delete `Global`, `get_ptr` and its two `unsafe impl`s. Effect on the Phase 6 metric: about -48 production `unsafe` blocks plus 5 in the shim.

### Modules and the 1:1 mapping

| Module | On worklist | Change |
|---|---|---|
| utils.rs, values.rs, quark.rs, net.rs, handshake.rs, peer_mse.rs, web.rs, announcer.rs, announcer_http.rs, api_compat.rs, crypto_utils_openssl.rs, subprocess_posix.rs, watchdir.rs, tr_getopt.rs, `crates/utils/src/remote.rs`, `shim/global.rs`, `shim/mod.rs` | no | free to refactor; each changed construct gets a `[deviation: ...]` row |
| announce_list.rs (:586) | **yes** | 1 static and 3 access lines (counter becomes atomic). Do it, and note in the worklist entry that upstream hunks around `next_unique_id` need a manual merge |
| peer_mgr.rs (:981 with 4 sites, :6278) | **yes** | small, but peer_mgr is the most active upstream file: **defer** these two statics (leave on `UnsafeGlobal`) until the worklist for the next release is clear |
| rpcimpl.rs (:3674, :4969, :5018, :5175, :5198) | **yes** | type-alias `Send + Sync` edits plus 3 static and access lines. **Defer**; do last, or leave on `UnsafeGlobal` |

Estimate: about 300 changed lines (about 63 sites at 2-4 lines, 34 statics, the shim file), one worker. Guard: existing unit tests and the Phase 4 suite, plus two new tests (concurrent `tr_quark_new` from 4 threads; `tr_time` read while a writer thread calls `tr_timeUpdate`).

**Recommendation: GO**, as one unit after the Phase 6 refactors that touch these files are closed. Skip the peer_mgr and rpcimpl statics unless the worklist is empty for those files.

## Q2. `Result`-based errors (Z4)

C-style errors here are `Option<&mut tr_error>` out-params (`error.rs`, 176 lines) plus a `bool` or `Option` return. `tr_error` appears in 33 non-test files; the heavy cluster is `file_posix.rs` (58 mentions), `file.rs` (40), `torrent.rs` (21), `utils.rs` (18), `makemeta.rs` and `torrent_ctor.rs` (17 each). The `file*.rs` API is called from about 15 modules, including worklist files (`torrent.rs`, `open_files.rs`, `torrent_metainfo.rs`): **no-go** there (hundreds of caller edits, large churn, worklist modules lose their mapping).

### Pilot (go)

| # | Function | Today | After | Callers to update | Tests |
|---|---|---|---|---|---|
| 1 | `tr_spawn_async` (subprocess_posix.rs:213, plus helpers at :82 and :155; 323-line file) | `-> bool` with `Option<&mut tr_error>` | `-> Result<(), tr_error>` | torrent.rs:3722 (worklist, 1 site, about 5 lines); `tests/subprocess_test.rs` (12 call sites, test not on the worklist) | subprocess_test covers it |
| 2 | `tr_sys_path_get_capacity` (file_capacity.rs:744) | `-> Option<tr_sys_path_capacity>` with `Option<&mut tr_error>` | `-> Result<tr_sys_path_capacity, tr_error>`; the `local_error` workaround (`file_capacity.001`) goes away | rpcimpl.rs:4020 and :4921 (worklist, 2 sites); re-export at file.rs:259 | none exists today (only exercised through RPC): add a small test |

Size about 100 changed lines in 5 files. Upstream churn: `subprocess-posix.cc` and `file-capacity.cc` are stable; the 3 worklist call sites are hand-ported. Each function gets a `[deviation: ...]` row. Behaviour guard: the `Result` carries the same `tr_error` (code and message unchanged), checked by the existing subprocess tests and the Phase 4 `free-space` RPC differential.

Stop after the pilot and decide on a wider rollout at the next review. `lock_file.rs` and `session_id.rs` only use `tr_error` as a local variable and need no change.

## Q3. Concurrency / API changes (Z4)

| Mechanism | Where | Replace with a channel? |
|---|---|---|
| Session work queue: `Mutex` + queue + `event_active` wakeup | session_thread.rs:533 | No. The session thread blocks in the libevent loop; a channel cannot wake an event base without an eventfd bridge, so it would keep the same wakeup call and add a channel. No gain |
| curl thread: `tasks_mutex_` + `Condvar` + `LinkedList` | web.rs:667-669, :770 | Possible in principle (`mpsc`), but the thread also owns the `curl_multi` poll loop and shutdown protocol, inside a 2222-line closely mapped file. Not worth the divergence |
| Verify thread: `Locked<VerifyState>` | verify.rs:224-282 | Already a mutex that owns its data; a redesign removes no `unsafe` |
| UPnP discovery: detached thread + `Promise` | port_forwarding_upnp.rs:566 | Could become an `mpsc::channel` (about 15 lines); no behavioural benefit |
| `shim::Mutex` (flag + Condvar) | shim/conc.rs | Needed for `lock_raw`/`unlock_raw` used by libevent lock callbacks (session_thread.rs:189-229); keep |

**NO-GO** for channels or API restructuring in Phase 6: the gain is nil or negative, every candidate sits on the libevent or libcurl wakeup model, and changes to web.rs or the session thread would cost line mapping for no `unsafe` reduction. The only worthwhile change is the atomic `current_time` and `next_unique_id` in Q1, which fixes real latent races without a redesign.

## Q4. Kept C libraries

All are built from `upstream/third-party/*` by `cc` or `cmake` in `crates/tr-*-sys/build.rs`, except curl and OpenSSL (system, `pkg-config`). `libtransmission` depends on `libc` and `paste` only: no other crates.io dependencies, which is a project asset (offline build, no supply-chain surface). Adding a crate needs a concrete benefit.

| Library | Linked how | Rust use | Pure-Rust replacement now? | Behaviour-diff risk | Recommendation |
|---|---|---|---|---|---|
| libevent (+evhttp) | vendored, CMake static | 40 `tr_libevent_sys` references in 15 files (session, session_thread, timer_ev, rpc_server, peer_io, net, tr_udp, tr_lpd, watchdir_inotify, daemon) | mio/tokio: a new runtime, not a drop-in | Very high: the whole threading model and the evhttp RPC server hang on it | **No-go** |
| libcurl | system, `pkg-config` | web.rs (curl-version statics and workarounds), announcer_http.rs, utils.rs, utils/src/remote.rs | ureq / reqwest / hyper | High: redirects, proxies, HTTP/2, cookies, interface and IP binding, `Range` webseeds, timeouts, CA handling, curl-version-gated workarounds (web.rs:1223-1239) | **No-go** |
| libutp | vendored C++ | session.rs, peer_io.rs, peer_socket.rs, tr_utp.rs | none that is wire-compatible and maintained | High: must interoperate with every other client | **No-go** |
| dht (jech) | vendored C | tr_dht.rs (27 sites) | `mainline` crate: different API and async model | High: callback ABI, `dht.dat` state format, bootstrap | **No-go** |
| libnatpmp | vendored C | port_forwarding_natpmp.rs only | `natpmp` crate | Medium; cannot be tested without a gateway in Docker | **No-go** (no concrete benefit) |
| miniupnpc | vendored C | port_forwarding_upnp.rs only | `igd-next` | Medium-high (SSDP and XML quirks of real routers, untestable in CI) | **No-go** |
| libpsl (builtin list) | vendored, builtin data | web_utils.rs:630-680 (`psl_registrable_domain`, `psl_str_to_utf8lower`) | `psl` / `publicsuffix` crates | Medium: the list snapshot differs from the vendored one, so tracker site grouping can change | **No-go** |
| libdeflate | vendored | rpc_server.rs:1115, 1131 (gzip of RPC responses) | `miniz_oxide` / `flate2` (Rust backend) | Low functional (still valid gzip), but compressed bytes and ratio change, and high levels are slower | **No-go for now** (the benefit is one fewer C build; revisit if the owner wants fewer C dependencies) |
| libb64 | vendored, 282 lines | crypto_utils.rs:582 (`tr_base64_*`) | `base64` crate, or about 60 lines of own Rust | Medium: libb64 decode tolerates invalid and whitespace bytes, strict crates do not | **Optional pilot**: own Rust, differential test against the sys crate (kept as a test oracle) |
| crcany crc32c | vendored, 463 lines | crypto_utils.rs:988 (`tr_crc32c`, one function) | `crc32c` crate or own table loop | Very low (pure function, exhaustively testable against C) | **Optional pilot**, the smallest; benefit is one fewer `unsafe` |
| wildmat | vendored, 109 lines | utils.rs:863 (`tr_wildmat`) | own port (about 80 lines), no crate | Low-medium: corner cases (`[`, `\`, `*` backtracking); needs differential fuzzing against C | **Optional pilot** |
| OpenSSL | system, `pkg-config` | crypto_utils*.rs | n/a | n/a | **Stays** (owner decision) |
| fast_float, utf8, rapidjson, fmt | already pure-Rust shims (`shim/fast_float.rs`, `utf8.rs`, `rapidjson.rs`, `fmt.rs`); no C linked | many | done | already in the deviation log | nothing to do |

Net: **no-go on everything with a protocol or runtime role**. The three small pure functions (crc32c, libb64, wildmat) are the only items that could be done safely, and only if the owner wants less C code: each about 150 lines including a differential test, one module each, none on the worklist, with the `-sys` crates kept as test oracles. Not recommended before Q1.
