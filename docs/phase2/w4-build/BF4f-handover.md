# BF4f handover (partial, WIP): peer-mgr build-fix

Written at about 300k tokens, per the BF4f brief. Work is not complete; the next run continues from here.

## State

- `cargo check -p libtransmission --all-targets` (linux2, `CARGO_TARGET_DIR=/w/target/linux2`): **0 errors**, 3 warnings (`ambiguous wide pointer comparison`, `peer_mgr.rs` lines ~2791, ~4963, ~5377; clippy `-D warnings` will fail on them until fixed).
- `target/host/debug/line-check --upstream upstream`: `peer_mgr.rs` OK (2 sections, 3579 lines), `tests/net_test.rs` OK (977), `tests/tr_peer_info_test.rs` OK (161). `peer_common.rs`, `peer_msgs.rs`, `webseed.rs` were edited (code lines only); not yet line-checked.
- **Not yet run**: `cargo test` (net_test, tr_peer_info_test, workspace), `scripts/ci-inner.sh`, pass-compare, count-unsafe, count-stubs. No DEV/classification rows in DEVIATIONS.md yet. No BF4f.md yet.
- Hung container `e4f761f48c61` (`cargo test -p libtr…`, started before BF4e) is still running and holds `target/linux`. It was not touched (D-092).

## Changes made (uncommitted until the WIP commit)

1. `stubs/peer_mgr.rs` deleted (`git rm`). `lib.rs` and `tests/mod.rs` regenerated with `python3 -I tools/gen-mods/gen_mods.py`: `peer_mgr` is now the real module, `net_test` and `tr_peer_info_test` are registered, `announcer` is a stub.
2. `stubs/announcer.rs` created (D-022): `TR_ANN_UP/DOWN/CORRUPT` as `i32` consts, `tr_announcerAddBytes(*mut tr_torrent, i32, u32)` (unimplemented).
3. `stubs/torrent.rs` (added, compile-time only): `tr_torrent` fields `swarm`, `done_`, `got_bad_piece_`, `piece_completed_`, `doomed_`, `got_metainfo_`, `started_`, `stopped_`, `swarm_is_all_upload_only_`, `files_wanted_changed_`, `priority_changed_`, `sequential_download_changed_`, `sequential_download_from_piece_changed_` (SimpleObservable), `bytes_downloaded_`, `bytes_uploaded_` (`CumulativeCount`); `tr_isTorrent`; methods `unique_lock`, `webseed_count`, `webseed`, `stop_if_seed_limit_reached`, `started_recently`, `set_date_active`, `sequential_download_from_piece`, `piece_size`, `piece_priority`, `peer_limit`, `peer_id`, `on_block_received`, `left_until_done`, `is_stopping`, `is_sequential_download`, `is_seed`, `has_blocks`, `get_priority`, `do_idle_work`, `count_missing_bytes_in_piece`, `client_can_upload`, `block_count`.
4. `stubs/session.rs` (added): field `top_bandwidth_`; methods `uploadSlotsPerTorrent`, `blocklist(&mut self)`, `add_uploaded`, `add_downloaded`.
5. `peer_common.rs:433`: `tr_peer_callback_generic` takes `*mut dyn tr_peer__virtual` (was `*mut tr_peer`). `webseed.rs`: `tr_webseed__virtual: tr_peer__virtual` supertrait (T4f-3 note); the callback is called with `this as *mut dyn tr_peer__virtual`; `tr_peerMgrGetNextRequests` callers pass `this as *const dyn tr_peer__virtual`.
6. `peer_msgs.rs`: `set_utp_supported(true)` (upstream default), `listen_socket_address().clone()` at 2 sites (T4f-1 signature note), `tr_peerMgrGetNextRequests(.., this as *const dyn ..)`.
7. `peer_mgr.rs` (code lines only; `//|` lines restored after an accidental global replace of `CancelHistorySec` in 6 comment lines):
   - swarm peers, observers' `*mut tr_peer` (kept, via `(*peer).base_mut() as *mut tr_peer`), callbacks: `SharedPtr<dyn tr_peerMsgs__virtual>` / `*mut dyn tr_peer__virtual`; `tr_peerMsgs::create` -> `<dyn tr_peerMsgs__virtual>::create` (the associated fn lives in `impl dyn tr_peerMsgs__virtual`); struct-only fields and methods reached through `base_peer_msgs()/base_peer_msgs_mut()`; `.get()` on dyn SharedPtr -> `.get_unsized()`.
   - `null_peer_msgs()` helper (null data address of a `*mut dyn`), used for `optimistic` (see DEV candidate below).
   - `impl Ord for tr_socket_address` glue (net.rs has `PartialOrd` only; BTreeMap keys need Ord).
   - `tr_address::is_valid__2()` (the `is_valid(&self)` name is taken by the static overload).
   - `CompareAtomsByUsefulness.operator_call__2(&(p as *const tr_peer_info), ..)` (T4f-6 note: the unit struct is not callable).
   - `to_compact__2` returns `out` (the `return out;` line is a `//|` line only: translation error, missing return).
   - `TR_ASSERT_MSG!(false, b"...")` (the macro takes `&[u8]`).
   - `(&(*(*tor).swarm).webseeds)[i]` (implicit autoref of a raw deref is denied).
   - `swarm.stats` is a RefCell (DEV peer_mgr.103): field writes go through `(*(*swarm).stats.as_ptr())`.
   - `tr_peerMgr::new(session, timer, torrents, blocklist)`: raw pointers for timer, torrents, blocklist (the `&mut` form had a lifetime error); `HandshakeMediator::new` gets raw pointers.
   - `shouldPeerBeClosed(s, peer: &dyn tr_peerMsgs__virtual, ..)`.
   - `get_peer_stats(peer: *mut dyn tr_peerMsgs__virtual, ..)`.
   - `use crate::bandwidth::*; use crate::bitfield::*; use crate::history::*;` (missing imports, translation error).

## Classification so far (for the BF4f report; ids not yet assigned)

| Item | Class |
|---|---|
| Missing imports (bitfield, bandwidth, history) | code translation error (import gap) |
| Peer base-struct virtual calls (`ban`, `display_name`, `has_piece` ...) on `tr_peer`/`tr_peerMsgs` structs | code translation error (virtual dispatch lost; fixed by dyn pointers) |
| `to_compact__2` missing `return out` | code translation error (dropped statement, the `return` was tagged as a `//|` only) |
| `TR_ASSERT_MSG!` with str | test/code translation error (macro argument type) |
| `CompareAtomsByUsefulness(...)` called as a function | code translation error |
| `tr_peerMgr::new` with `&mut` params (lifetime escape) | code translation error (Rust lifetime) |
| Stub signature differences: `listen_socket_address` by ref, `set_utp_supported(bool)` | replaced-library difference (T4f-1 notes) |
| `tr_socket_address: Ord` missing | replaced-library / translation gap (net.rs operator glue) |
| `optimistic` null trait-object pointer | DEV candidate `peer_mgr.500` (representation: null data pointer in a fat pointer) |

## Next steps

1. Fix the 3 `ambiguous wide pointer comparison` warnings (compare thin addresses, e.g. `std::ptr::addr_eq`), then rerun `cargo check --all-targets`.
2. Run the tests: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux2 timeout 1500 cargo test -p libtransmission net_test` and `... tr_peer_info_test`. Expect the net-test (31 cases) and tr-peer-info-test (2) pass; investigate failures and classify.
3. CI: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux2 timeout 1500 bash /w/scripts/ci-inner.sh` (log to `ci-logs/ci-run-p2w4-BF4f.log`), `cargo test --workspace` (`ci-logs/cargo-test-p2w4-BF4f.log`), pass-compare (`ci-logs/pass-compare-p2w4-BF4f.log`, target 367/367/0/0), `count-unsafe` (MISSING 0), `count-stubs`.
4. Add DEV rows (`peer_mgr.500-599`, `net_test.700-749`, `tr_peer_info_test.700-749`) for real deviations only; record translation corrections in the report (D-093(a)).
5. Write `docs/phase2/w4-build/BF4f.md`; commit with pathspec commits and the `Co-Authored-By: Claude <noreply@anthropic.com>` trailer.
