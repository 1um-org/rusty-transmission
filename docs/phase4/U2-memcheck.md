# Phase 4 U2: Miri on the carried list and AddressSanitizer on the daemon

Tool input for the coordinator. Nothing in translated code was changed. Run on 2026-11-15, aarch64 Docker, branch `port`.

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
