# Phase 4 U2: Miri on the carried list and AddressSanitizer on the daemon

Tool input for the coordinator. Sections 1 to 6 changed nothing in translated code; section 7 (U2b) records the fixes made afterwards. Run on 2026-11-15, aarch64 Docker, branch `port`.

## 1. Toolchain and how to run

- **Pinned nightly:** `nightly-2026-11-10` (`rustc 1.102.0-nightly (ac8310ba6 2026-11-09)`, `miri 0.1.0 (ac8310ba64 2026-11-09)`), components `miri`, `rust-src`, `rustfmt`, installed in `docker/dev/Dockerfile` (`ARG NIGHTLY`, env `NIGHTLY`). `cargo miri setup` runs at image build. `llvm-19` was added only for `llvm-symbolizer`.
- **Stable is unchanged:** `rustup default 1.100.0`; `rustc -V` in the image prints 1.100.0; `scripts/ci.sh` and `scripts/ci-inner.sh` are not modified (they call plain `cargo`). Nightly work uses separate target dirs: `target/linux-nightly` (Miri) and `target/linux-asan` (ASan). `target/linux` is untouched.
- **Miri:** `scripts/miri.sh [module ...]`. Env: `MIRI_TIMEOUT` (default 300 s per test), `MIRI_JOBS` (default 6 parallel processes), `MIRI_TREE=1` (add `-Zmiri-tree-borrows`), `MIRI_ONLY` / `MIRI_SKIP` (regex on test names). One Miri process per test (an unsupported foreign call aborts the process). Results: `target/linux-nightly/miri-results[-tb].tsv` (appended across runs), per-test output in `target/linux-nightly/miri-out/`, log `ci-logs/miri-p4.log` (UB outputs included). A foreground tool call is capped at 10 min, so the full pass was run in module chunks; a full pass is about 25 min with 6 jobs plus the slow `peer_mgr_wishlist_test`.
- **ASan:** `scripts/asan.sh build | smoke | test [group ...]` (groups are libtransmission modules such as `tests::buffer_test`, `shim`, `log`, `others`). Env `ASAN_JOBS` (default 4), `ASAN_TEST_TIMEOUT`. Leak classifier: `scripts/asan-leaks.py` (run in the container for `llvm-symbolizer`). Log `ci-logs/asan-p4.log`.
- **Flags used.**
  - Miri: `-Zmiri-disable-isolation` (tests use the real filesystem, clock, environment). `-Zmiri-native-lib=target/linux-nightly/native/libtrnative.so` (see 2). Stacked Borrows is the default and the main pass; `-Zmiri-tree-borrows` is a second pass.
  - ASan: `RUSTFLAGS="-Zsanitizer=address -Cforce-frame-pointers=yes -Cdebuginfo=1"` with explicit `--target aarch64-unknown-linux-gnu` (build scripts stay uninstrumented), `CFLAGS/CXXFLAGS="-fsanitize=address -fno-omit-frame-pointer -g"` so the vendored C libraries are instrumented too, `ASAN_OPTIONS=detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1`. `-Zbuild-std` was not needed.

## 2. How Miri was made to run anything (FFI)

Every libtransmission test goes through `TransmissionTest::SetUpTestSuite` -> `tr_lib_init` -> `curl_global_init`, so under plain Miri 100% of the listed tests stop on the first line with `can't call foreign function curl_global_init`. Two things were done, neither touches translated code:

1. `-Zmiri-native-lib` runs foreign calls natively. Miri takes ONE library and finds symbols only if the library itself defines them, so `scripts/miri.sh` builds `libtrnative.so` from the vendored sys-crate archives (libb64, libdeflate, crcany, wildmat, libpsl, libevent_core/extra, libutp, libdht, libnatpmp, miniupnpc) plus `scripts/miri-native/shims.c`: integer-register forwarders to libcurl (init, version, slist), libcrypto (digest, RAND_bytes, ERR) and libc functions Miri lacks (`mktime`, `mkdtemp`, `time`, `sync`, `access`, `remove`, ctype).
2. Limits that remain: native code cannot call back into Rust (`calling a function pointer through the FFI boundary`: libevent loop, libcurl callbacks, libutp, libdht); native pointers cannot be dereferenced (`localtime`, `curl_version_info`, `strtoul` etc.); Miri has no `fcntl` F_OFD_SETLK (cmd 0x25), which `tr_sys_file_lock` uses for the config-dir lock, so no test can build a `tr_session`; `inotify` is unsupported. A clean run with native-lib also carries Miri's warning that memory shared with native code is no longer tracked.

Miri's end-of-run leak check reports 633 leaks over all outputs; all are the gtest shim's intentional `Box::leak` of `TestInfo` (`shim/gtest.rs:605-607`). No other leak was seen.

## 3. Miri results

### 3.1 Test counts (the 28 modules the list names, 268 tests, 1 process each)

| Mode | clean | UB | timeout | unsupported (FFI callback / fcntl) | ffi (no shim possible) | ignored |
| --- | --- | --- | --- | --- | --- | --- |
| Stacked Borrows | 40 | 167 | 37 | 12 | 5 | 7 |
| Tree Borrows (227 tests, wishlist excluded) | 62 | 31 | 6 | 110 | 11 | 7 |

Timeouts: 35 of 41 `peer_mgr_wishlist_test` tests (budget 100 to 270 s, test needs longer; `--release` did not help), `CompletionTest_wantNone`, `Client_clientForIdFuzz`. TB has fewer UB because the `const_cast` pattern (F-01) and the narrow `first()` pointer (F-02) are SB-only; with them out of the way 110 tests reach the `fcntl` wall.

SB UB by site (167): `variant.rs:195` 104, `shim/slice.rs:24` 18 (origin `torrent_metainfo.rs:1434`), `variant.rs:736` 14, `announcer_udp.rs:1703` 12, `file_posix.rs:1858` 10, `completion_test.rs:56` 3, `web.rs:1210` 3, `conc.rs:275` 1, `ip_cache.rs:617` and `:734` 1 each. Each test stops at its first UB, so later UB is masked: after F-01 and F-02 are fixed, rerun `scripts/miri.sh` (and `MIRI_TREE=1`).

### 3.2 Per item

See the "Miri result (U2)" column in `docs/phase4/miri-list.md`. Totals over the 37 items: clean 3 (all partial: M-04, M-05, M-07), UB found 2 (M-02 SB-only, M-11), not runnable 30, closed in code 2 (M-28 `band_` is now a `RefCell`, M-37 `erase__2` now takes `*mut`). Every item that Miri cannot run is covered by the ASan run of the same tests.

### 3.3 Extra FFI-free sweep (not on the list)

To get repros without sessions, 19 further modules were run under SB (228 tests): 142 clean, 25 UB, 54 ffi (libc functions without a shim: `strcmp`, `newlocale`, `strtoul`, ...), 6 timeout, 1 test failure. UB sites: `variant.rs:195/736/853` (F-01), `net.rs:2637` (F-03), `file_piece_map_test.rs:280/614`, `variant_test.rs:1522` (F-07). The failure is F-09.

## 4. ASan results

- **Build:** daemon, utils, libtransmission bins and all 38 test binaries built with ASan (Rust and C).
- **(a) Smoke:** `scripts/asan.sh smoke` runs `scripts/smoke-webui.sh` (new env `BIN_DIR` selects prebuilt binaries) against the ASan daemon and `transmission-remote`: daemon up, web assets, RPC 409 and session-get, `-si`, `-l`, add, `-i`, `-r`, SIGTERM. 0 failures, exit 0 on SIGTERM with `detect_leaks=1`, no ASan or LSan report file. LSan was checked to work in the container (deliberate C leak is reported).
- **(b) Tests:** the full workspace ran: 76 groups (every libtransmission test module in its own process: 700 tests; plus each other package). 0 ASan errors, 0 test failures. `tests::subprocess_test` failed in the first run only because the `subprocess-test` helper binary was not built; `asan.sh build` now builds `--bins`, then 6/6 pass.
- **Leaks:** every libtransmission test process (58 of 76) exits 1 under LSan with small leaks (about 33 KB over all processes). Classification with `scripts/asan-leaks.py`: 100% harness (the gtest shim `Box::leak` of `TestInfo` in `begin`, `shim/gtest.rs:605-607`, and per-test allocations at `gtest.rs:655/680`); 0 C-library, 0 intentional-static, 0 real Rust project leaks. The daemon smoke run had no leak at exit.
- **Not covered:** UPnP/NAT-PMP (`port_forwarding`), inotify watch-dir with real events, long-running peer traffic (no network peers in the smoke), multi-thread race conditions (ASan is not TSan).

## 5. Findings

Class legend: REAL = Rust-side bug (UB under the cited model; usually benign in practice); TEST = test-side pattern mirrored from upstream; ARTEFACT = Miri/harness limit; UPSTREAM = faithful translation of an upstream behaviour.

| ID | Where | Error | Repro (inside `scripts/miri.sh`; every test needs the native-lib setup) | Class |
| --- | --- | --- | --- | --- |
| F-01 | `variant.rs:195` (`Map::find__2`), `:383`, `:736` (`get_if__2`), `:765`, `:853` (`value_if`) | `&self` cast to `*mut Self`, then a `&mut self` method: "retag for SharedReadWrite, tag only grants SharedReadOnly" (SB). over 120 tests reach it. TB is clean (only reads happen). Same R4.13 `const_cast` class as M-33 (`session.rs` `useScript__2`, not reached) | `MIRI_ONLY=VariantTest_mapContains scripts/miri.sh variant_test`; `MIRI_ONLY=SerializerTest_fieldLoadIgnoresMissingKeys scripts/miri.sh serializer_tests` | REAL (mirrors upstream `const_cast`; fix: give the const finders `&self` implementations). Masks later UB in 100+ tests |
| F-02 | `torrent_metainfo.rs:1434` (`finishInfoDict`), fails in `shim/slice.rs:24` | `(*info_dict_begin_).first().unwrap() as *const u8` has one-byte provenance, then `slice_from_raw_parts(begin, end - begin)` spans the info dict: "tag does not exist in the borrow stack" (SB only). 18 tests | `MIRI_ONLY=MakemetaTest_anonymizeFalse scripts/miri.sh makemeta_test` | REAL (use `.as_ptr()` of the slice) |
| F-03 | `net.rs:2604` / `:2637` (`tr_socket_address::from_sockaddr`) | A `&sockaddr` (16 bytes) cast to `*const sockaddr` and read as `sockaddr_in6` (28 bytes): "read access using <tag>, tag does not exist" (SB) | `scripts/miri.sh tr_peer_info_test` (`PeerInfoTest_updateCanonicalPriority`) | REAL (reinterpret_cast of a reference; take a pointer or a `sockaddr_storage`) |
| F-04 | `file_posix.rs:1858` (`tr_sys_dir_read_name`) | `(*entry).d_name.as_ptr()` makes a `&[u8; 256]` over Miri's shorter `dirent`: "dangling reference". SB and TB, 33 tests (fixture cleanup `Sandbox::rimraf`) | `scripts/miri.sh torrent_files_test` | ARTEFACT on glibc (full 256-byte `d_name`), benign; cheap fix `addr_of!((*entry).d_name)` as std does |
| F-05 | `log.rs:555` (`tr_logGetQueue`: `log_state.get().unique_lock()`), fails at `shim/conc.rs:275` (`RecursiveGuard::unlock`) | Guard's tag invalidated by `shim/global.rs:34` `&mut *c.get()` while the guard lives; TB: "write access through <tag> forbidden" in std futex mutex. SB and TB. This is M-11 (RS-3) confirmed | `MIRI_ONLY=invalidArgsAreLogged scripts/miri.sh torrents_test` | REAL (needs the COORD ruling VR4b-3 asked for) |
| F-06 | `announcer_udp.rs:1703` (`get_tracker_from_url`: `&mut *self.mediator_`) | "retag from <wildcard>, no exposed tags have suitable permission" (SB). 12 of 13 `announcer_udp_test` tests. TB passes this line and stops later at `event_base_loop`. Probably the D-103 class: the fixture keeps using its own `&mut` to the mediator after the raw pointer was taken; wildcard provenance comes from the native-lib (libevent timer `event_new`) | `scripts/miri.sh announcer_udp_test` | Unresolved: TEST or REAL; needs a look with F-01 and F-02 style fix-and-rerun, cannot be split from the native-lib effect |
| F-07 | `completion_test.rs:56` (3), `file_piece_map_test.rs:280/614`, `ip_cache_test.rs:274/544` with `ip_cache.rs:617/734` (SB), `variant_test.rs:1522` | Raw `this`/`&expected` captured, then a later `&mut` or write invalidates it; `*json_serde.end()` reads the byte after the slice | e.g. `scripts/miri.sh completion_test` | TEST (faithful mirror of C++ `this` capture and reference semantics) |
| F-08 | `web.rs:1210` (`curl_version_info`) | Deref of a native pointer returned by libcurl: "dangling pointer (no provenance)" (SB and TB) | `scripts/miri.sh web_test` | ARTEFACT (native-lib limit) |
| F-09 | `tests/net_test.rs:105-117` (`NetTest_compact4`) | `const Compact4` is materialised per use, so `Compact4.as_ptr().wrapping_add(len) == in` compares different objects (fails under Miri, passes in normal builds) | `scripts/miri.sh net_test` | TEST (fragile; a `static` would match upstream) |

No class-A (real Rust bug that changes behaviour in normal builds) was found by either tool. ASan found no memory error in any test or in the smoke run.

## 6. Suggestions for the coordinator

1. Assign fixes for F-01, F-02, F-03, F-05 (and F-04 as a one-liner), then rerun `scripts/miri.sh` and `MIRI_TREE=1 scripts/miri.sh`: F-01 hides further UB in over 120 tests.
2. Decide F-06 and the TEST-class items (F-07) as accepted-and-documented or fix them in the test code.
3. Make the session testable under Miri if more coverage is wanted: it needs `tr_sys_file_lock` and the libevent loop to be replaceable, which is outside U2.
4. `peer_mgr_wishlist_test` needs a long-running Miri job (not possible in 10 min foreground calls); `MIRI_ONLY=<test> MIRI_TIMEOUT=3000` outside a tool call.

## 7. U2b fixes

Run on 2026-11-15, same toolchain and scripts as sections 1 to 6. Two fix-and-rerun rounds were done; results below are from the last rerun. Raw results: `target/linux-nightly/miri-results[-tb].tsv` (previous U2 pass kept as `miri-results[-tb]-u2.tsv`), log `ci-logs/miri-p4.log`.

### 7.1 Per finding

| Finding | Change (file:line) | DEV | Miri SB / TB after |
| --- | --- | --- | --- |
| F-01 | `variant.rs`: `Map::find__2` (194) searches `vec_` through `&self`; `Map::find_if__2` (383) uses `find__2` and `get_if__2`; `tr_variant::get_if__2` (about 719) and `get_if__4` (about 758) call new trait methods `std_get_if__2(&val_)` on `tr_variant__Alt` and `tr_variant__AltAt` (one per alternative); `value_if__2` calls `Val::value_if(self)` directly because the `tr_variant__ValueIf` trait and its four specialisations now take `&tr_variant` (they only read) and use `get_if__4`, `value_if__2` and `std_get_if__2`. No `&self` to `*mut Self` cast is left. | variant.005 | SB: the `variant.rs:195/736/853` UB is gone in every test (`VariantTest_mapContains`, `rpc_test`, `resume_test`, `handshake_test`, ... now run to their next stop: clean or the fcntl wall). TB: unchanged (was clean) |
| F-02 | `torrent_metainfo.rs:700` and `:1433`: the `first()` fix asked for was not enough, because `info_dict_begin_` is `context.raw()` of the opening `d` token, a one-byte slice, so `as_ptr()` of it still has one-byte provenance (checked: 18 tests still failed). `info_dict_begin_` is now `ptr::slice_from_raw_parts(context.token_begin_, token_end_ - token_begin_)` and `end` is `context.token_end_`, both stream-derived raw pointers; `benc.rs:139` makes the two `Handler__Context` fields `pub(crate)`. | torrent_metainfo.012, benc.002 | SB: `makemeta_test` (11) and `torrent_metainfo_test` (13) no longer reach `slice.rs:24`: clean or fcntl wall. TB: clean/fcntl |
| F-03 | `net.rs:2601` `from_sockaddr` and `net.rs:1008` `to_compact__3` take `*const sockaddr` (upstream's `sockaddr const*`) instead of `Option<&sockaddr>`; null is `None`. Callers changed to pass the original pointer: `net.rs` (4 sites), `ip_cache.rs`, `announcer_udp.rs` (2), `tr_dht.rs`, `tr_lpd.rs`, `tr_udp.rs` (2), `tr_utp.rs`, tests `net_test.rs`, `announcer_udp_test.rs`, `dht_test.rs` (mechanics only). | net.024 | SB: `tr_peer_info_test` clean (was `net.rs:2637`). TB: clean |
| F-04 | `file_posix.rs:1857`: `addr_of!((*entry).d_name) as *const c_char`. | file_posix.102 | SB and TB: `torrent_files_test` 7 clean (was 33 tests stopping at `file_posix.rs:1858`); `watchdir_test` no longer reaches it |
| F-05 | `log.rs:299` `tr_log_state::unique_lock(this: *const tr_log_state) -> RecursiveRawGuard` (the D-080 form already used by `tr_session::unique_lock`), called with the new `Global::get_ptr()` (`shim/global.rs:29`, raw `*mut T`, no `&mut` retag) at the three call sites (`log.rs` 367, 558, 720). Found while rerunning: the self-pointer `queue_tail_` (`&mut s.queue_`) was invalidated the same way by the next `get()`; both assignments (`log.rs` 443-449, 570) now take `addr_of_mut!((*p).queue_)` from `get_ptr()`. | log.009, global.001 | SB and TB: `TorrentsTest_invalidArgsAreLogged` no longer reaches UB (stops at the fcntl wall) |
| F-06 | none | none | SB: unchanged, 12 of 13 `announcer_udp_test` tests stop at `announcer_udp.rs:1703:33`. TB: clean to `event_base_loop`. Classified ARTEFACT (native-lib), see 7.3 |
| F-07 | Test code, aliasing mechanics only. `completion_test.rs`: `makeCompletion(this: *const TestTorrent, ..)`, call sites pass `&raw const torrent`, and the four tests that mutate `dnd_pieces` take `torrent__p = &raw mut torrent` once and mutate through it. `file_piece_map_test.rs`: `compare_to_expected` takes the captured locals and `this` as parameters (25 call sites; the file already did this for `mark_file_endpoints_as_high_priority`). `ip_cache_test.rs`: the counters the mock mediators expose (`j_`; `address_type`, `http_code`, `k_`) are `Rc<Cell<..>>` shared with the test body, because writing `mediator.j_` through the local while the cache holds a pointer to the mediator invalidates that pointer. `variant_test.rs` (`serdeEnd`): `*serde.end()` is read through a pointer from the whole NUL-terminated literal (offset of `end()` in the trimmed view), same byte, same assertion. Same assertions and inputs everywhere. | completion_test.002, file_piece_map_test.001, ip_cache_test.008, variant_test.009 | SB: `completion_test`, `file_piece_map_test`, `variant_test::serdeEnd`, `ip_cache_test::bindAddr` clean; `CompletionTest_sizeWhenDone`/`wantNone` now run past the old stop and time out (slow). TB: clean. `ip_cache_test::onResponseIPQuery` still fails, see N-01 |
| F-08 | none (Miri native-lib limit) | none | SB and TB: unchanged, 3 `web_test` tests at `web.rs:1210` |
| F-09 | `net_test.rs:105` `static Compact4` (upstream's `static constexpr`), and the same for `Compact6` (`:222`), which failed the same way once Compact4 passed. Matches upstream, no DEV row. | none | SB: `net_test` all clean (was `NetTest_compact4` failing) |

### 7.2 New UB found by the reruns (previously masked)

| ID | Where | What | Class | Action |
| --- | --- | --- | --- | --- |
| N-02 | `clients.rs:243` (7 further `strint(&id[N], ..)` sites) | `&id[3] as *const u8` is a one-byte pointer, `strint` then builds a 2-byte view from it (`slice.rs:24`), `Client_clientForId` SB. Same kind as F-02 | REAL (provenance) | fixed: `id[N..].as_ptr()` (8 sites), DEV clients.014. SB clean after |
| N-03 | `api_compat.rs:1963` (`convert`), 3 tests (`canConvertRpc`, `canConvertBencDataFiles`, `canConvertJsonDataFiles`) | `top` is taken from `var.get_if::<Map>()`, then `convert_keys(var, ..)` takes `&mut var` (function-entry retag), which invalidates `top`; `&mut *top` afterwards is UB (the existing api_compat.003 comment says top stays valid) | REAL (aliasing, protector) | fixed: `top` looked up again after `convert_keys`, same map, DEV api_compat.005. SB clean after (`canConvertRpc` now only times out) |
| N-01 | `ip_cache.rs:826` (SB), `:718` (TB), `IPCacheTest_onResponseIPQuery` | `update_global_addr(&mut self)` calls `mediator_.fetch`, whose mock calls the done callback synchronously, which calls `on_response_ip_query(&mut self)` through `weak.lock()`: a second `&mut` to the object while the first (function-entry protected) is live. Upstream is a plain `this`. In production the callback runs later from the session thread, so only the mock re-enters | REAL in form (re-entrant protected `&mut self`; the M-01/M-02/RS class), no effect in a normal build | not fixed: it needs `update_global_addr` (and callers) to take a raw `this`, a design decision outside "smallest change" (R4.13 / D-081 form). Recorded for the coordinator |

### 7.3 F-06 and F-08

- **F-06** was investigated and not changed. The error is `retag from <wildcard>`: the pointer `self.mediator_` has wildcard provenance. Miri gives wildcard provenance to pointers read from memory that was shared with native code, and the first FFI call of every `announcer_udp_test` test is `event_new` in `timer_ev.rs:134` (each output carries the "sharing memory with a native function" warning just before the UB). With wildcard provenance Miri needs an exposed tag with write permission on the mediator, and none exists because Rust never exposed one. Tree Borrows passes this line. This is the most likely explanation, not a proof: it cannot be told apart from a real stale-pointer problem without running the test without native-lib, which is impossible (the test needs libevent). It is not the D-103 fixture pattern as far as read: the F-07-style fix (all later uses through the same pointer) does not apply because the failing pointer is read from the announcer's own field, not from a test local. Every test would continue to `event_base_loop`, which Miri cannot run anyway (M-01). Class: ARTEFACT (native-lib), unresolved.
- **F-08** is the documented native-lib limit (deref of the pointer returned by libcurl); unchanged.

### 7.4 Counts after the fixes (28 listed modules, 268 tests)

| Mode | clean | UB | timeout | unsupported (fcntl / FFI callback) | ffi | ignored |
| --- | --- | --- | --- | --- | --- | --- |
| Stacked Borrows, before (U2) | 40 | 167 | 37 | 12 | 5 | 7 |
| Stacked Borrows, after | 95 | 16 | 38 | 101 | 11 | 7 |
| Tree Borrows, before (227 tests) | 62 | 31 | 6 | 110 | 11 | 7 |
| Tree Borrows, after (227 tests) | 88 | 4 | 4 | 113 | 11 | 7 |

SB UB after: 12 F-06 (`announcer_udp.rs:1703`), 3 F-08 (`web.rs:1210`), 1 N-01 (`ip_cache.rs:826`). TB UB after: 3 F-08, 1 N-01 (`ip_cache.rs:718`). SB timeouts: 35 `peer_mgr_wishlist_test` (not rerun, unchanged since U2: 6 clean, 35 timeout; the F-01 fix does not apply to it, but its masked UB is still unknown), `Client_clientForIdFuzz`, `ApiCompatTest_canConvertRpc`, `CompletionTest_sizeWhenDone`. The rise in unsupported is the point of the exercise: tests that used to stop at F-01 now reach the `fcntl` wall (session). The extra FFI-free modules (200 tests: variant_test, net_test, file_piece_map_test, serializer_tests, tr_peer_info_test, utils, strbuf, bitfield, ...) are clean (169), ffi (26) or fuzz timeouts (5) under SB; no UB.

### 7.5 Checks

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (libtransmission 686 passed, 14 ignored, 0 failed; other crates unchanged) pass; `line-check` over all translated files passes; `scripts/count-unsafe.sh`: no MISSING SAFETY note (unsafe 4250, SAFETY 4235, before 4263 / 4247); `devcheck.py`: 0 findings (1429 DEV rows).

