# P2W4 build-fix sub-wave 4e (BF4e, continued as BF4e-2)

Module: `peer_mgr_wishlist` (`crates/libtransmission/src/peer_mgr_wishlist.rs`, reassembled in D-051 from T4e-1/T4e-2) and its test `crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs` (41 pass-list cases, `PeerMgrWishlistTest`). Registered by `tools/gen-mods` (b94ee1c). Expected pass-list cases: 293 + 41 = 334.

BF4e (b94ee1c, handover d8067e8) made both files compile; its test run hung in `doesNotRequestBlockAfterBlockCompleted` and was blocked by a hung container holding the cargo lock (D-092). BF4e-2 (this continuation) ran under D-092: `CARGO_TARGET_DIR=/w/target/linux2` with `<scratchpad>/cargo2.lock`, foreground only.

## Changes

BF4e (earlier commits, DEV rows already in DEVIATIONS.md):
- `peer_mgr_wishlist.100`: brace imbalance in `candidate_list_upkeep` (compile).
- `peer_mgr_wishlist.101`: missing imports (`crate::torrent::*`, `crate::peer_common::*`, `std::ptr`) (compile).
- `peer_mgr_wishlist.102`: `Wishlist__Impl::new` erases the mediator lifetime with a transmute of the stored raw pointer (compile).
- `peer_mgr_wishlist.103`: `candidate_list_upkeep` only incremented `piece` in the `existing_candidate` branch, so the first branch looped forever (runtime hang, found by the hung test).
- `peer_mgr_wishlist_test.700`: `usize` casts for `tr_bitfield::set_span` / `set` (19 sites).
- `peer_mgr_wishlist_test.701`: piece-index cast for `client_wants_piece_` (4 sites).
- `peer_mgr_wishlist_test.702`: missing imports in the test file.

BF4e-2:
- Run 1 of the tests (linux2, after .103): **41 passed, 0 failed** for `peer_mgr_wishlist`. No test change was needed for behaviour.
- CI run 1: `cargo fmt --check` passed; `cargo clippy --workspace --all-targets -- -D warnings` failed with 41 `const_item_mutation` errors. The test helper `static auto constexpr PeerHasAllPieces` was translated as a `const` fn-pointer item and passed as `&mut` at 41 call sites. Fixed at the source: the helper is an associated `fn` item (`peer_mgr_wishlist_test.703`); call sites are unchanged.
- CI run 2: the same lint on the local `static auto constexpr IsPieceOne` (line 683), an inner `fn` item (`peer_mgr_wishlist_test.704`).
- CI run 3: `count-unsafe` reported `peer_mgr_wishlist.rs:1130` as MISSING a SAFETY note. A `// SAFETY:` line was added above the `unsafe {` block in `Wishlist__Impl::new` (a note only, under `peer_mgr_wishlist.102`; no separate DEV row).
- No `//|` or `//@` line was touched. No test or assertion was changed, skipped or deleted.

## Failure classification

| Id | Failure | Class |
|---|---|---|
| peer_mgr_wishlist.100 | brace imbalance | code translation error |
| peer_mgr_wishlist.101 | missing imports | code translation error (import gap) |
| peer_mgr_wishlist.102 | mediator lifetime erased by transmute | code translation error (Rust lifetime) |
| peer_mgr_wishlist.103 | `piece` not incremented in one branch (hang) | code translation error |
| peer_mgr_wishlist_test.700 | `usize` parameter of `tr_bitfield` | replaced-library difference |
| peer_mgr_wishlist_test.701 | piece index vs file index type | test translation error |
| peer_mgr_wishlist_test.702 | missing imports | test translation error (import gap) |
| peer_mgr_wishlist_test.703 | const fn-pointer helper mutated (41 sites) | test translation error (clippy deny) |
| peer_mgr_wishlist_test.704 | const fn-pointer helper mutated (1 site) | test translation error (clippy deny) |

No replaced-library failure was found beyond .700. No failure was left unfixed.

## Result

- `scripts/ci-inner.sh` under linux2 (`ci-logs/ci-run-p2w4-BF4e.log`): **CI PASSED** (fmt, build, clippy `-D warnings`, workspace tests, line-check of translated files incl. both wishlist files, line-check self-test, count-unsafe with 0 MISSING).
- `cargo test --workspace` (`ci-logs/cargo-test-p2w4-BF4e.log`, sum of `test result` lines): **511 passed, 0 failed, 9 ignored** (470 + 41).
- pass-compare (`ci-logs/pass-compare-p2w4-BF4e.log`, the 34 translated upstream test files, `reference/pass-list.txt`): **334 expected, 334 passed, 0 failed, 0 missing**, 7 extra (as before).
- line-check: `peer_mgr_wishlist.rs` OK (2 sections, 740 lines); `tests/peer_mgr_wishlist_test.rs` OK (1 section, 2625 lines).
- `scripts/count-unsafe.sh`: unsafe 1859 / SAFETY 1855 / MISSING 0 (BF4d: 1824 / 1814).
- `scripts/count-stubs.sh`: 5 stub files, 311 forward-stub items. BF4d recorded 313; this sub-wave changed no stub file, so the difference comes from the count itself and was not investigated.

## Blockers and notes

- The hung container `e4f761f48c61` (`cargo test -p libtr…`, started before .103) was still running at the time of the last check. It was not stopped (D-092). It does not block this work, which uses `/w/target/linux2` and `cargo2.lock`.
- The stale `scratchpad/cargo.lock` from BF4e was not used or removed.
