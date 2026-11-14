# P2W3 build-fix layer LA (BFA)

Layer LA (D-060): modules `tr_buffer`, `web`, `ip_cache`, `subprocess`, `subprocess_posix`; tests `buffer_test`, `web_test`, `ip_cache_test`, `serializer_tests`, `subprocess_test`, helper `subprocess_test_program`. Other wave-3 modules and `dht_test`/`watchdir_test` excluded via GEN_MODS_EXCLUDE (`tools/gen-mods/gen_mods.py`).

## Result

- `cargo test -p libtransmission -- --test-threads=1`: 370 passed, 0 failed, 5 ignored (`ci-logs/cargo-test-p2w3-LA.log`).
- pass-compare (`ci-logs/pass-compare-p2w3-LA.txt`): **256 expected, 256 passed, 0 failed, 0 missing**, 5 extra (timer-test 4 and ip-cache-test 1, the DISABLED_/SKIP cases). LA cases: buffer 3, web 3, ip_cache 4, serializer 15, subprocess 6.
- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-LA.log`): **not PASSED**. fmt, build --all-targets, clippy, workspace tests and the line-check of the LA files pass. Two blockers remain outside LA:
  - count-unsafe MISSING for `blocklist.rs:372` and `tr_dht.rs:1026, 1031, 1033` (committed by other tasks, T02 and T12; not touched here). These are the blocking items for `PASSED`.
  - The line-check self-test `altered.rs` error line is expected (negative case).
- The LA files' own unsafe sites have SAFETY notes (`subprocess_posix.rs`, `web_test.rs` fixed).

## Changes and classification

Build-level (lib):
- `ip_cache.rs`: translator brace error in `get_source_address` (stray bare block and extra `}`), fixed (`ip_cache.012`, compile). `create`/`new` rewritten so the SharedPtr from `make_shared_esft` owns the object and timers use its stable address (`ip_cache.013`, compile; the old Box move left timer callbacks dangling). `EnableSharedFromThis` impl (rule glue). Mediator lifetime erased by transmute (rule pattern). `unset_addr` lock borrow split via raw deref (`ip_cache.011`).
- `subprocess_posix.rs`: execvp argv pointer type (`subprocess_posix.001`, compile).
- `web.rs`: `CURLVERSION_NOW` not emitted by bindgen, set to `CURLVERSION_ELEVENTH` (`web.021`); `bundle` autoref on raw deref (`web.022`); curl-thread id published in a `OnceLock` so TR_ASSERTs do not read `curl_thread`, which `~Impl` takes while the thread still runs (`web.023`, compile; this was a runtime panic in `destroyWithTaskInFlightDoesNotHang`). Re-export `tr_sessionFetch` from a new forward stub in `stubs/session.rs` (D-022/D-037, rule re-export, no deviation).
- `tr_buffer.rs`: `starts_with` takes `?Sized` needle (`tr_buffer.002`); `AsRef<[u8]>` bridge for `StackBuffer<N, u8>` (`tr_buffer.003`).
- `serializer.rs`: LinkedList glue (is_push_back_range, Range, PushBackRange, Reservable no-op, Converters__Dispatch). Rule mapping per `strings-containers.md:48`, not a deviation.

Tests (test translation errors, fixed at source):
- `buffer_test.rs`: removed resolved gap tags (3).
- `web_test.rs`: `#include <chrono>` shim import (R4.26, rule); `runWithinBudget` bound adds `'static` (`web_test.001`, test); mutable `tr_web` binding and `as_mut` (`web_test.002`, test); SAFETY note added.
- `ip_cache_test.rs`: helper `ip_cache_mut` for SharedPtr access (`ip_cache_test.002`, test), `&self` on settings_bind_addr impls (`.003`), `NUM_TR_AF_INET_TYPES.0` (`.004`), `display_name__2()` overload (`.005`), `primary_ip` in FetchResponse literal (`.006`, upstream positional field), `.len()` for `std::size` (`.007`), and a stray `}` removed (`ip_cache_test.001`).
- `serializer_tests.rs`: `std::list` mapped to `LinkedList` (rule mapping, no deviation).
- `subprocess_test.rs`: helper path (`subprocess_test.001`, test): the test binary is under `target/<profile>/deps/` or `target/<profile>/build/<pkg>/<hash>/out/`, so the path walks up to the profile dir where the bin target lives.

Helper program wiring (decision):
- `[[bin]] name = "subprocess-test"`, `src/bin/subprocess-test.rs` (lint allows as lib.rs, `#[path]` to the translated file). The translated file `tests/subprocess_test_program.rs` names the lib crate `libtransmission::` instead of `crate::` (`subprocess_test_program.001`, compile), since a binary is its own crate. `tools/gen-mods/gen_mods.py` skips `subprocess_test_program` from the test module list.
- Upstream finds the helper next to the test executable; cargo puts bin targets in the profile dir, so the lookup walks up from the test exe dir to the profile dir.

## Failures (first run) and classification

| Test | Symptom | Class | Fix |
|---|---|---|---|
| SubprocessTest x4 (SpawnAsync*) | helper not found (`No such file`) | test translation (helper path, no bin target) | bin target + path walk (above) |
| WebTest.destroyWithTaskInFlightDoesNotHang | curl thread panic: `curl_thread` taken by Drop while thread runs (`unwrap` on None), then join Err | code translation (race in curl-thread assertion) | `web.023` |

All other LA cases passed after compile fixes.

## Stubs

- Added `tr_sessionFetch` to `stubs/session.rs` (forward stub, W5). `open_files.rs` and `peer_socket.rs` kept.

## DEVIATIONS.md entries

`ip_cache.011, .012, .013`; `subprocess_posix.001`; `web.021, .022, .023`; `tr_buffer.002, .003`; `ip_cache_test.001 … .007`; `web_test.001, .002`; `subprocess_test.001`; `subprocess_test_program.001`. Some `ip_cache_test` entries carry line 0 (informational field only).

## Not done / notes

- Gap tags left in LA sources where not resolved (e.g. `display_name` gap removed, others left).
- `dht_test`, other wave-3 modules, watchdir: out of build as required.
