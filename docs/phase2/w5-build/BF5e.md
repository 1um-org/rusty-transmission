# BF5e build-fix report (settings-test, announcer-udp-test)

Method: kept the first run's tests/mod.rs change (gen-mods registration of announcer_udp_test and settings_test, torrents_test `#[path]` line). Builds ran in the container (`scripts/dev.sh`, D-064 lock; host cargo lacks cmake). `cargo check --tests` gave 45 errors; all were test-side.

## Changes (all D-093(a) test translation errors; no code-side change, no DEV row, no `//|`/`//@` line or assertion changed)
- tests/announcer_udp_test.rs: added `use std::ffi::c_void;` and `use crate::interned_string::tr_interned_string;` (missing imports). Added 17 `// SAFETY:` notes above existing `unsafe` blocks (count-unsafe MISSING 17 -> 0).
- tests/settings_test.rs: added `use crate::shim::{nullptr_t, milliseconds};` (missing imports).
- settings_test.rs:880 `actual.index() == tr_variant::StringIndex` -> `... .StringIndex.0 as usize` (index() is usize, the constants are `tr_variant__Type`).
- settings_test.rs canLoadDiffServ/canSaveDiffServ (4 comparisons): compare via `operator_int()` as C++ does through `operator int()`. No `PartialEq` derive on `tr_diffserv_t`: rulebook derive rule 3 / R4.21 forbid implicit PartialEq, and the C++ class defines no operator==.

## Failures
None at run time: all new tests passed on first run.

## Evidence
- cargo test --workspace: 615 passed / 0 failed / 9 ignored (571 + SettingsTest 31 + AnnouncerUdpTest 13).
- ci-logs/ci-run-p2w5-BF5e.log: CI PASSED.
- ci-logs/cargo-test-p2w5-BF5e.log (libtransmission, test-threads=1); ci-logs/pass-compare-p2w5-BF5e.log: 439 expected, 438 passed, 0 failed, 1 missing (TorrentsPieceSpanTest.exposesFilePieceSpan, D-110), 7 extra.
- count-unsafe: MISSING 0 (3390 unsafe, 3383 SAFETY lines); count-stubs: 2 files (25 items).
- devcheck (session announcer_udp announcer_common serializer): 0 mismatches in rows touched; the two reported (serializer.001, session_id.005) are pre-existing and untouched (session_id.005 withdrawn).
