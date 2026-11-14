# RF3b-3 applied: review-fix for the watchdir files

Scope (own files only): `watchdir.rs`, `watchdir_base.rs`, `watchdir_generic.rs`, `watchdir_inotify.rs` (crates/libtransmission/src/), `tests/watchdir_test.rs`. Findings: R06 (watchdir_base, watchdir_generic parts), R07 (watchdir, watchdir_inotify), R10 (watchdir_test part), BFB open items for these files, rulebook 1.4 output-changing items and Not-rulebook A–K where they apply.

## R06 (watchdir_base.rs, watchdir_generic.rs)
- watchdir_base 6 (`BaseWatchdir__Pending` needs `new()` and `Default` for the C++ default construction) → applied: `new()` plus `impl Default`; `watchdir.rs` (the try_emplace entry) now calls `BaseWatchdir__Pending::new()`.
- watchdir_base 7 (stray `watchdir_base.001` tag above the `//|` body of `setNextKickTime`) → applied: removed (the Rust line keeps its own tag).
- watchdir_base 8 (constructor head/initialiser tags wording) → not applied: no standard tag for constructor heads exists in format-files.md; the wording is the one used across the crate (same reason as RF3a-2 R12 #7).
- watchdir_base 9 (`declaration; definition in watchdir.cc`) → applied: `[no-equivalent: member; definition in watchdir.cc]` (rulebook 1.4 item 8).
- watchdir_generic 10 (`r#impl` glob import) → already conforming (`use crate::watchdir_base::r#impl::*;` present; DEV watchdir_generic.002).
- watchdir_generic 11 (`#if` block with a repeated per-line tag) → applied: one `[no-equivalent-block: inactive configuration (WITH_INOTIFY)]` on the `#if` line, per-line tags removed (format-files.md block form); `#endif` keeps its directive tag.
- watchdir_generic 12 (inherited pure virtual forwarder) → not applied: rulebook gap, now covered by rulebook 1.4 item 5 (forwarding `impl Trait for Derived`), which is already in place.

## R07 (watchdir.rs, watchdir_inotify.rs)
- watchdir 1 (`pub static Watchdir__generic_rescan_interval_`) → applied: private (no other crate module names it; `watchdir_generic.rs` calls `generic_rescan_interval()`).
- watchdir 2 (`pending_.erase(iter)` as `remove(basename)`) → already conforming: rulebook 1.4 item 31 maps `erase(iterator)` to reading the key and calling `remove(&key)`; the key is `basename`, the map key of the entry.
- watchdir_inotify 3 (`#[repr(C)]` on `INotifyWatchdir`) → applied.
- watchdir_inotify 4 (constructor: three `unsafe` blocks for `(*this_ptr)`) → applied: init and scan share one `unsafe` block with one SAFETY note, the `//| scan();` line kept in place; the `Box::from_raw` block stays separate.
- watchdir_inotify 5 (`unsafe` inside the `tr_logAddError!` arguments, SAFETY above the macro) → applied (rulebook 1.4 item 36): the five `cstr_to_sv(tr_strerror(..))` calls are hoisted to `let error_str = unsafe { ... };` with SAFETY directly above, the macro uses `B(error_str)`.
- watchdir_inotify 6 (deviation tag order vs SAFETY) → applied with 5: order is now tag, SAFETY, code.
- watchdir_inotify 7 (DEV `<line>` fields 001–007 cite the format-string line) → applied: DEV fields now cite the macro line (`DEVIATIONS.md`, shared file, see Notes).
- Not-rulebook B (`onInotifyEvent`: raw deref in a `pub unsafe extern "C" fn` body without an inner `unsafe`) → applied: inner `unsafe` block with its own SAFETY line.

## R10 (tests/watchdir_test.rs)
- W1 (`DISABLED_retry` runs) → already conforming: the shim's `TEST_P!` now forwards `#[ignore]` through the instantiation gate (`shim/gtest.rs`, rulebook 1.4 item 29a); BFB result `DISABLED_retry_0/1 ... ignored`.
- dynamic_cast null path (`unwrap()` panics where upstream yields null) → applied: `watchdir.as_mut().and_then(|w| base_watchdir_of(&mut **w))`; DEV `watchdir_test.002` updated.
- line 74 `static_assert` with a gap tag → applied: `const _: () = assert!(ProcessEventsTimeout.count() > GenericRescanInterval.count());` (R4.20, the operands are evaluable; the gap tag removed).
- enumerator lines untagged, consts after `//| };` → applied: each enumerator line followed by its own `impl` const (R4.23), the struct after `//| };`.
- `param_` field → applied: `param` (tests-gtest.md §9.4).
- fields `ev_base_`/`timer_maker_` untagged → applied: `[no-equivalent: field; see struct WatchDirTest below]`.
- `names[0]` for `front()` → applied: `names.first().unwrap().as_slice()` (strings-containers.md) at both sites.
- `#endif` untagged → applied; `#define` reason → applied: `[no-equivalent: preprocessor directive]`.

## Counts
- Applied: 19 (R06 4: watchdir_base 6, 7, 9 and watchdir_generic 11; R07 7: watchdir 1, watchdir_inotify 3, 4, 5, 6, 7 and Not-rulebook B; R10 8: the dynamic_cast null path, static_assert, enumerators, param, field tags, front(), #endif, #define).
- Not applied: 2 (watchdir_base 8: no standard constructor-head tag; watchdir_generic 12: rulebook gap, covered by item 5).
- Already conforming: 3 (watchdir_generic 10, watchdir 2, W1).

## DEV entries
- Updated (line fields and text, shared file DEVIATIONS.md): watchdir_inotify.001–007, watchdir_base.001, watchdir_test.001, watchdir_test.002 (null-safe `and_then`).
- No new ids: the other changes are rulebook-mapped forms (items 4/8/29a/31/36, R4.8, R4.20, R4.23, tests-gtest §9.4).

## Results
- Line checker: OK on all five files.
- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-RF3b-3.log`): see the result line below.
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-RF3b-3.log`): 402 passed, 0 failed, 9 ignored (watchdir_test 6 active + 2 ignored).
- pass-compare (`ci-logs/pass-compare-p2w3-RF3b-3.txt`): 274 expected, 274 passed, 0 failed, 0 missing; 7 extra (timer-test 4, ip-cache-test 1, watchdir-test 2).

## Notes for the COORD
- `DEVIATIONS.md` is shared and has other workers' uncommitted lines (blocklist, session_thread, dht_test, tr_dht). My line-field updates (see above) are in the working tree and were not committed, to avoid partial staging (D-061). They must be committed with the file's other owners or by the COORD.
- CI failed once on `crates/libtransmission/src/tests/dht_test.rs:435` (a missing SAFETY note, another worker's file) and was rerun after waiting; see the result line.
