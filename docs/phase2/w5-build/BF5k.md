# BF5k build-fix report (blocklist, lpd, move, open-files, platform, torrent-magnet, torrent-metainfo, torrent tests + torrents-test reassembled)

Method: `python3 -I tools/gen-mods/gen_mods.py` registered the eight new tests and replaced the torrents_test `#[path]` part registration with the normal `pub mod torrents_test;` (gen-mods did it by itself this time). `cargo check --tests` (container, D-064 lock, `timeout`, foreground) gave 21 errors, all unresolved names (see below); after the fixes it was clean with no warnings. Then the nine files' tests, the workspace tests and `ci-inner.sh` ran. Lock released after each run.

## Changes (all test translation errors, D-093(a), no DEV; no code-side change)
- tests/mod.rs: eight `pub mod` blocks, torrents_test normal.
- blocklist_test.rs: `use crate::*;` first line (TEST_F macro scope, as lpd/move tests).
- lpd_test.rs: `use crate::shim::{milliseconds, seconds};` after the `<chrono>` include; `use crate::tr_macros::*;` (`tr_sha1_digest_t`) after the tr-lpd.h use lines.
- move_test.rs: `use crate::session::*;` after the torrent.h use lines (`tr_session`).
- torrent_magnet_test.rs: `use crate::torrent::*; use crate::session::*; use crate::crypto_utils::*;` after the torrent-metainfo.h use (`tr_torrent`, `tr_session`, `tr_base64_decode`).
- torrent_metainfo_test.rs: `use crate::torrent_ctor::*;` after torrent.h (`tr_ctor`); `tr_ctorNew(this.base.session_)` -> `this.session_` (twice; `TorrentMetainfoTest` is the alias `SessionTest`, so `this` has no `base`).
- DEVIATIONS.md: locators of platform_test.001-004 (60/86/132/161 -> 59/85/131/160) and open_files_test.001-002 (362/387 -> 361/386) updated in place to the tag line (ids/text untouched). No DEV row added; ranges >= 600 and `<file>_test` 150-199 unused.

## TT flags
- torrent_magnet_test `run_in_session_thread` closure (raw-pointer capture): compiled and ran; no Send problem. No change.
- open_files_test `assert` -> `debug_assert!`: matches tests-gtest.md line 48 (R4.22). No change.

## Failures
Compile: 21 unresolved-name errors, classified test translation errors (missing `use` lines, wrong `this.base`), fixed above. Test run: 0 failures; lpd's 3 `DISABLED_` tests stay `#[ignore]`. No GTEST_SKIP path, no environment or replaced-library failure.

## Evidence
- ci-logs/ci-run-p2w5-BF5k.log: `CI PASSED`.
- ci-logs/cargo-test-p2w5-BF5k.log (test-threads=1): workspace 735 passed / 0 failed / 14 ignored (lib 686 passed / 14 ignored), as targeted.
- ci-logs/pass-compare-p2w5-BF5k.log: TOTAL 558 expected / 558 passed / 0 failed / 0 missing / 12 extra (D-110 miss resolved; torrents-test 5/5, lpd 1/1 + 3 extra ignored).
- count-unsafe: MISSING 0 (unsafe 3987, SAFETY 3975); count-stubs: 0 files, 0 items.
- devcheck (nine test modules): checked 6, 0 mismatches.
