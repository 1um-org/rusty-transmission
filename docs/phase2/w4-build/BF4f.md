# P2W4 build-fix sub-wave 4f (BF4f, continued as BF4f-2)

Modules: `peer_mgr` (`crates/libtransmission/src/peer_mgr.rs`, reassembled in D-096 from 9 parts; 3,579 upstream lines, 2 sections) and its tests `tests/net_test.rs` (`net-test.cc`, 31 cases) and `tests/tr_peer_info_test.rs` (`tr-peer-info-test.cc`, 2 cases). Expected pass-list cases: 334 + 31 + 2 = 367.

BF4f (WIP commit 64f38c4, handover `docs/phase2/w4-build/BF4f-handover.md`, written at about 300k tokens) made the code compile. This continuation (BF4f-2) finished the warnings, the SAFETY notes, the DEV rows and the evidence. Builds ran under D-092: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux2`, foreground only, `timeout 1500` on every test command. The hung container `e4f761f48c61` (holds `target/linux`) was not touched.

## Changes

From the WIP commit (BF4f-1, merged here):
- `stubs/peer_mgr.rs` deleted (`git rm`). `lib.rs` and `tests/mod.rs` regenerated with `tools/gen-mods/gen_mods.py`: `peer_mgr`, `net_test`, `tr_peer_info_test` are real modules; `announcer` is a stub.
- `stubs/announcer.rs` created (D-022): `TR_ANN_UP/DOWN/CORRUPT` as `i32` consts, `tr_announcerAddBytes` (unimplemented).
- `stubs/torrent.rs` and `stubs/session.rs` grown with the members peer_mgr names (D-022/D-037; table below).
- `peer_common.rs`, `peer_msgs.rs`, `webseed.rs`: callbacks and `tr_peerMgrGetNextRequests` callers take trait-object peer pointers; `tr_webseed__virtual` gets the `tr_peer__virtual` supertrait. Classified below.
- `peer_mgr.rs`: swarm peers and callbacks are trait objects (`SharedPtr<dyn tr_peerMsgs__virtual>`, `*mut dyn tr_peer__virtual`); missing imports; `to_compact__2` returns `out`; and the other translation corrections below.

From BF4f-2 (this continuation):
- Three `ambiguous wide pointer comparison` warnings fixed with `std::ptr::addr_eq` (DEV peer_mgr.501). `cargo check -p libtransmission --all-targets` now has 0 warnings.
- `cargo fmt` failure in CI: `stubs/torrent.rs` formatted with rustfmt (stub file only; no DEV).
- `count-unsafe` reported 74 `unsafe` sites without a SAFETY note in `peer_mgr.rs` (64 lines). A `// SAFETY:` line (one sentence, why) was added directly above each (comment only, no DEV; RULEBOOK 7). The notes say why the pointer is live (owner outlives the pulse, as upstream).
- DEV tags added for peer_mgr.500, .502, .503 (the 501 tags were added with the warning fix). No `//|` or `//@` line was touched; line-check OK for all six changed translated files (below).
- DEVIATIONS.md: DEV peer_mgr.500, .501, .502, .503; CORRECTION peer_msgs.461 and webseed.011 (their `tr_peerMgrGetNextRequests` argument is now `this as *const dyn tr_peer__virtual`; the D-089 R1 raw pointer stays).
- No test file changed: `net_test.rs` and `tr_peer_info_test.rs` compiled and passed unchanged, so no `net_test.7xx` or `tr_peer_info_test.7xx` DEV row exists.

## Classification

Per D-093(a), fixes of code translation errors are corrections recorded here, not DEVs. Fixes of compile-form or representation changes that the rules do not name are DEVs (table after this).

Corrections (no DEV row):

| Item | Sites | Class |
|---|---|---|
| Virtual calls on base structs (`ban`, `display_name`, `has_piece`, `is_active`, `is_seed`, ...) and base-struct fields reached through the trait object | `peer_mgr.rs` (peer callbacks, `add_strike`, `maybe_send_cancel_request`, `get_peer_stats`, `shouldPeerBeClosed`, on_got_port*, ...) | code translation error (virtual dispatch lost; fixed with `dyn` pointers and `base_peer_msgs()` / `base_mut()`, R4.5) |
| `tr_peerMsgs::create` -> `<dyn tr_peerMsgs__virtual>::create` | `peer_mgr.rs` | code translation error (associated fn lives in `impl dyn`, R4.5) |
| `optimistic`, swarm peers, `bad_peers_t`, `tr_swarm__Peers`: `*mut dyn` / `SharedPtr<dyn ...>`; `peer.get()` -> `get_unsized()` | `peer_mgr.rs` | code translation error (R4.5 object form) |
| Missing `use crate::bandwidth::*; bitfield::*; history::*;` | `peer_mgr.rs` | code translation error (import gap, R1.3/R4.26) |
| `to_compact__2` lacked its `return out;` | `peer_mgr.rs` | code translation error (dropped statement) |
| `TR_ASSERT_MSG!(false, "...")` -> `b"..."` | `peer_mgr.rs` (2) | code translation error (byte-string form, R4.15) |
| `is_valid(&self)` clashes with the static overload -> `is_valid__2()` | `peer_mgr.rs` (3 call sites) | code translation error (overload ordinal, R2.2) |
| `CompareAtomsByUsefulness(...)` called as a function -> `operator_call__2(&...)` | `peer_mgr.rs` | code translation error (functor, R4.6) |
| `tr_peerMgr::new` and `HandshakeMediator::new`: stored `&mut` parameters -> raw pointers | `peer_mgr.rs` | code translation error (stored reference parameter becomes a raw field, R4.2.5; Rust lifetime) |
| `CancelHistorySec` as `u32` at the `count` calls | `peer_mgr.rs` (6 sites) | code translation error (integer conversion, R4.18.5) |
| `(*timer_maker).create__2`, `(*blocklist).observe_changes`, `(*session).timerMaker() as *mut dyn` | `peer_mgr.rs` | code translation error (pointer form of the stored parameter) |
| `set_utp_supported(true)` (default argument passed) | `peer_msgs.rs:2963` | code translation error (callee signature, R4.12) |
| `listen_socket_address().clone()` (copy into `tr_pex`) | `peer_msgs.rs` (2) | code translation error (copy, R4.9) |
| `tr_peer_callback_generic` takes `*mut dyn tr_peer__virtual`; webseed callback passes `this as *mut dyn ...` | `peer_common.rs:433`, `webseed.rs` | code translation error (callback type, R4.5) |
| `tr_webseed__virtual: tr_peer__virtual` supertrait | `webseed.rs:64` | code translation error (inherited base, R4.5) |
| `tr_peerMgrGetNextRequests` peer argument `*const dyn tr_peer__virtual` (raw pointer kept, D-089 R1) | `peer_mgr.rs`, `peer_msgs.rs`, `webseed.rs` | code translation error; D-095 allowed re-pointing both callers |
| `impl Ord for tr_socket_address` (`partial_cmp` with `Equal` fallback) | `peer_mgr.rs` | rule-mandated glue (R4.21, D-088); not a deviation |
| 64 SAFETY notes | `peer_mgr.rs` | comment only (RULEBOOK 7); not a deviation |

DEV rows (BF range `peer_mgr.500-599`; test ranges unused):

| Id | Category | Site | Reason |
|---|---|---|---|
| peer_mgr.500 | compile | `peer_mgr.rs` `null_peer_msgs()`; `optimistic` init and reset | a trait-object pointer has no null literal, so a null `*mut dyn tr_peerMsgs__virtual` is made from a null thin pointer (only the data address is null) |
| peer_mgr.501 | compile | three comparisons (peer-mgr.cc:751, :1871, :2120) | `==`/`!=` on `dyn` pointers also compares vtables (`ambiguous_wide_pointer_comparisons`); `std::ptr::addr_eq` compares the object address as C++ does |
| peer_mgr.502 | compile | `stats` writes and asserts (peer-mgr.cc:1344-1348) | `stats` is the RefCell of DEV peer_mgr.103; these are `RefCell::as_ptr()` place expressions, because a `borrow()` in the same statement keeps its guard and a `borrow_mut()` write would panic |
| peer_mgr.503 | compile | `webseeds[i]` (peer-mgr.cc:1820) | explicit `(&...webseeds)[i]` borrow, because rustc denies the implicit autoref of a raw-pointer deref here |

## Stub items (D-022 / D-037)

| File | Before (d490f58) | After (64f38c4 + BF4f-2) | Change |
|---|---|---|---|
| `stubs/peer_mgr.rs` | 19 | deleted | -19 (peer_mgr is real) |
| `stubs/announcer.rs` | none | 1 (`tr_announcerAddBytes`) | +1 (new stub for D-074 A6) |
| `stubs/session.rs` | 151 | 155 | +4 (`uploadSlotsPerTorrent`, `blocklist`, `add_uploaded`, `add_downloaded`) |
| `stubs/torrent.rs` | 119 | 144 | +25 (`unique_lock`, `webseed_count`, `webseed`, ... `block_count`; fields are not items) |
| `stubs/torrent_ctor.rs`, `stubs/rpcimpl.rs` | 21, 1 | 21, 1 | none |
| total | 311 | 322 | `scripts/count-stubs.sh` reports 5 files |

## Evidence

- `scripts/ci-inner.sh` under linux2: **CI PASSED** (`ci-logs/ci-run-p2w4-BF4f.log`): fmt, build, clippy `-D warnings`, workspace tests, line-check (124 translated files), line-check self-test, count-unsafe with 0 MISSING.
- `cargo test --workspace -- --test-threads=1` (`ci-logs/cargo-test-p2w4-BF4f.log`, sum of `test result` lines): **544 passed, 0 failed, 9 ignored** (511 + 33).
- `tools/pass-compare` over the 34 BF4e files plus `net-test.cc` and `tr-peer-info-test.cc` (`ci-logs/pass-compare-p2w4-BF4f.log`): **367 expected, 367 passed, 0 failed, 0 missing**, 7 extra (as before). `net-test` 31/31, `tr-peer-info-test` 2/2.
- `scripts/count-unsafe.sh`: unsafe 2183 / SAFETY 2171 / MISSING 0 (BF4e: 1923 / 1919; the difference is peer_mgr).
- `scripts/count-stubs.sh`: 5 stub files, 322 forward-stub items (BF4e: 311).
- line-check (`target/host/debug/line-check --upstream upstream`): OK for `peer_mgr.rs` (2 sections, 3579 lines), `peer_common.rs`, `peer_msgs.rs`, `webseed.rs`, `tests/net_test.rs` (977), `tests/tr_peer_info_test.rs` (161). No `//|` or `//@` line was edited.
- `cargo check -p libtransmission --all-targets`: 0 warnings for `libtransmission` (BF4f-1 had 3, ambiguous wide pointer comparisons). The `unused dependency libtransmission` warnings for `daemon` and `utils` are cargo manifest warnings that were already in the BF4e log; they are outside this module and were not changed.

## Blockers and notes

- The hung container `e4f761f48c61` (`cargo test -p libtr...`, started before BF4e) is still running and holds `target/linux` and the D-064 lock. It was not stopped (D-092). All BF4f builds used `target/linux2`; they ran one at a time in the foreground, so no separate `cargo2.lock` was needed.
- Two `unsafe` blocks sit inside macro arguments in `peer_mgr.rs` (`tr_logAddTraceSwarm!(unsafe { (*tor).swarm }, ...)` and the `start_handshake!` call). RULEBOOK 1.4 item 36 asks for a `let` hoist. The SAFETY note is above the line instead, because hoisting would move the argument's evaluation out of the macro. Reviewer decision requested.
- DEV peer_mgr.350 and peer_mgr.351 (translator rows, `DEVIATIONS.md`) use category `logic`, which is not one of the four categories in RULEBOOK 8. Not changed here; flagged.
- The D-089 raw-pointer signature of `tr_peerMgrGetNextRequests` is kept (D-095 allowed re-pointing the callers); its peer argument is now a trait-object pointer.
- The `stats` RefCell is DEV peer_mgr.103 (translator). The write form is DEV peer_mgr.502 here.
