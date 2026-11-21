# RW-19b S6: items 15 and 15b (A95, coder 95-S6)

Design: `../A92/RW-19b-design.md` r3, sec. 1 (C6, C10), sec. 2 rows 15, 15b, sec. 4 row G15, sec. 5 row 6, sec. 7 R1
(S6). OWNER ruling D-19045: soundness first, then the lowest count that keeps the order of effects; budget +3..+6
booked. Base 457127d7 (branch A95-RW = S5 da22f887 + BUG-88). Files: `crates/libtransmission/src/torrent_magnet.rs`,
`crates/libtransmission/src/torrent.rs`, `crates/libtransmission/src/tests/bug86_regress.rs` (one call site),
`crates/libtransmission/src/tests/rw18_regress.rs` (G15 appended, additions only). No other file needed a change:
`scripts/dev.sh cargo check --workspace --tests` rc 0, no warnings (`ci-logs/A95-S6-check.log`); rpcimpl.rs not touched.

## Form (lines of this commit)
The completion chain may free the torrent (`set_metainfo_raw` -> `set_metainfo_finish_` -> `on_metainfo_completed` ->
completeness callback -> tr_torrentRemove), so no frame above `set_metainfo_raw` may hold a `&mut tr_torrent`. The
`set_metainfo` step leaves the two `&mut self` helpers and runs in their callers on the raw pointer:
- `use_new_metainfo(&mut self, error) -> Option<tr_torrent_metainfo>` (torrent_magnet.rs:525): the head only
  (checksum, parse, save the .torrent file, remove the .magnet file); it returns the parsed metainfo, `None` where
  upstream returns `false`. The `//| set_metainfo(metainfo);` line stays in place with a `[deviation: torrent.590]`
  comment naming where the step now runs. The `gone` parameter is gone (the caller learns it from `set_metainfo_raw`).
- `pub unsafe fn on_have_all_metainfo(this: *mut tr_torrent)` (:620), one body block: `(*this).metadata_download_`
  check -> `(*this).use_new_metainfo(..)` -> on `Some`, `tr_torrent::set_metainfo_raw(this, metainfo)` (:639; true =
  removed: return at once, as BUG-86 did) -> the warning on failure -> `(*this).metadata_download_ = None`.
- The queued closure of `set_metadata_piece_slice` (:756-760): the lookup is a place access,
  `(*s.get()).torrents_.get(id)` (C6: a shared retag of the field, not `torrents()`'s write retag of the whole session),
  and the call is `tr_torrent::on_have_all_metainfo(tor)`; both in their existing blocks.
- `use_metainfo_from_file(&mut self, filename_in, error) -> bool` (:404): the head only (copy the .torrent file, remove
  the .magnet file); its `set_metainfo(*metainfo)` and `metadata_download_.reset()` lines stay in place with
  `[deviation: torrent.590]` comments; `metainfo` and `gone` are no longer parameters (the caller holds the metainfo).
- `pub unsafe fn tr_torrentSetMetainfoFromFile(tor: *mut tr_torrent, ..)` (torrent.rs:3388, the tr_torrentStop form),
  one body block: has-metadata check -> `(*tor).use_metainfo_from_file(..)` -> on success
  `tr_torrent::set_metainfo_raw(tor, metainfo.clone())` (:3407; true = removed: return true, as BUG-86 did), then
  `(*tor).metadata_download_ = None` -> the error branch (`(*tor).magnet()`, `(*tor).error()`). The re-export in
  transmission.rs is unchanged.
- Upstream's `tr_torrent::set_metainfo` (base torrent.rs:5170-5175, a safe `&mut self` wrapper) is kept under its
  name with a raw receiver (review F1, D-19050 form B): `pub unsafe fn set_metainfo(this: *mut tr_torrent, tm) -> bool`
  with a `# Safety` contract, delegating to `set_metainfo_raw`; its two callers (torrent_magnet.rs on_have_all_metainfo,
  torrent.rs tr_torrentSetMetainfoFromFile) call it with the raw pointer. A safe `&mut self` entry to a step that may
  free `self` is the unsound form this stage removes. `set_metainfo_raw` itself is unchanged.
- Same effects, same order on both paths: head (file save/copy, .magnet removal) -> install + `got_metainfo_` drain ->
  `onMetadataCompleted` -> dirty/edited/completion tail -> download reset (skipped when the torrent is gone) -> the
  warning (15) or the error report (15b). G15 pins this order on both paths.

## SAFETY reasoning per site
- `on_have_all_metainfo` (contract, `# Safety` doc): `this` is a live registered torrent, no reference to it live,
  session thread. Block: each `(*this)` step is a reborrow that ends with its statement (`use_new_metainfo`'s `&mut`
  ends before `set_metainfo_raw` runs), so no `&mut tr_torrent` is protected when a completeness callback frees the
  torrent; after `set_metainfo_raw` reports the removal nothing reads `this`.
- `tr_torrentSetMetainfoFromFile` (contract as above). Block: same reasoning; the error branch runs only when the
  torrent was not removed (removal returns before it).
- Queued closure blocks (existing): the session outlives its queued closures; the table pointer is the live torrent
  under `id` (non-null check); since S5 that pointer is the Box root (C7).
- `set_metainfo` (contract, `# Safety` doc as above; review F1): its one block passes the pointer on to
  `set_metainfo_raw`, which derives only call-scoped references from it.
- The `&mut` frames left above the free on these paths: none in this chain. `on_metainfo_completed(&mut self)` (and
  `recheck_completeness`) inside `set_metainfo_finish_` keep their protector over the free: item 24, S7 (design).

## Golden G15 (`rw19b_metainfo_completion_order`, rw18_regress.rs:2075)
One session-thread closure: two paused magnet torrents (info dicts of 64 KiB, four zero pieces, names `rw19b-g15a` /
`rw19b-g15b`, magnet = hex SHA-1 of the info dict), `maybe_start_metadata_transfer(len)`, `set_dirty(false)`,
`date_edited_ = 0`, a `got_metainfo_` observer each and the session metadata callback (`tr_sessionSetMetadataCallback`)
installed; item 15: the one metadata piece stored through `metadata_download_` (complete), then the completion step
the queued closure runs (`tr_torrent::on_have_all_metainfo(tor_a)`); item 15b:
`tr_torrentSetMetainfoFromFile(tor_b, ..)` from a .torrent written before the closure (file preparation). Then the
observer tags are dropped, the callback removed, and the closure returns (piece complete, from-file result, probe
lines, end lines). Every probe records `tag id meta dl dirty edited tfile mfile`. No unwrap or assert in the closure;
asserts on the test thread: probe order got(1), cb(1), got(2), cb(2), each with `dl=true dirty=false edited=false
tfile=true mfile=false`; end lines `dl=false dirty=true edited=true` for both. The session is closed by `rw19_stop`
(both torrents freed there); nothing else stays open.
- Why the completion step is called in the closure and not left to the queue: the queued closure runs after the step
  closure returns, so the observer tags (not `Send`) would have to outlive it; calling the step the queue runs keeps
  every step and the snapshot in one closure (sec. 4 rule). The queued path itself (lookup + call, :756-760) is covered
  end to end by `rw27_magnet_to_metainfo_trace` (filter `rw27`, unchanged, passes before and after).
- Base form: on the base the two call lines were `(*tor_a).on_have_all_metainfo();` and
  `crate::torrent::tr_torrentSetMetainfoFromFile(&mut *tor_b, &metainfo, &c)`; the commit has the S6 form
  (rw18_regress.rs:2128, :2134). Those are the only two lines that differ between the base run and this commit; the
  file gets additions only relative to 457127d7. `cargo fmt` re-wrapped one G15 line (`let end = vec![..]`).

## Mutations (`ci-logs/A95-S6-mutations.log`; Linux dev container; filter `rw19b_metainfo_completion_order`): killed 6/6
| run | tree | mutation | result |
|---|---|---|---|
| G15 base | 457127d7 + G15 (base form) | - | ok |
| M15 base | same | `set_metainfo_raw`: `emit_pending_signals` moved below `set_metainfo_session_` (design M15) | killed: probes cb(1), got(1), cb(2), got(2), rc 101 |
| M15r base | same | `use_new_metainfo`: `metadata_download_ = None` inserted above `set_metainfo` | killed: torrent 1 probes `dl=false`, rc 101 |
| M15f base | same | `use_metainfo_from_file`: `metadata_download_ = None` moved above `set_metainfo` | killed: torrent 2 probes `dl=false`, rc 101 |
| G15 S6 | this commit's tree | - | ok |
| M15 S6 | same | as M15 base (`set_metainfo_raw` is unchanged) | killed: same swap, rc 101 |
| M15r S6 | same | `on_have_all_metainfo`: the reset moved above `set_metainfo_raw` | killed: torrent 1 `dl=false`, rc 101 |
| M15f S6 | same | `tr_torrentSetMetainfoFromFile`: the reset moved above `set_metainfo_raw` | killed: torrent 2 `dl=false`, rc 101 |
M15r/M15f are the orderings this stage moves (the reset leaves the helpers for the callers). The head-before-install
order (file saved, .magnet removed) is pinned by `tfile=true mfile=false` in every probe; the stage cannot reorder it
(the head returns the metainfo the raw step needs). Base mutations reverted with `git checkout -- <file>`, S6
mutations from saved copies of the stage files, `cmp` equal after each.

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist
cache inout move c37 tb17 magnet bug86` (one libtest binary, Linux dev container):
- before (457127d7 + G15 in its base form): `test result: ok. 337 passed; 0 failed; 1 ignored; 0 measured; 1582
  filtered out` (`ci-logs/A95-S6-before.log`); base without G15 = 336 passed, 1 ignored (G15 is the only added test).
- after (this commit): `test result: ok. 337 passed; 0 failed; 1 ignored; 0 measured; 1582 filtered out` (`ci-logs/A95-S6-after.log`). Sorted name lists (ok + ignored) identical, 338 (337 ok + 1 ignored) each.

## Checks
`cargo fmt --all --check` rc 0 (`ci-logs/A95-S6-fmt.log`); `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0
(`checked 1877 DEV rows, 295 WITHDRAWN, active 1582, findings 0`); line-check torrent.rs and torrent_magnet.rs OK;
`scripts/count-unsafe.sh` rc 0. Output: `ci-logs/A95-S6-checks.log`.

## Unsafe (scripts/count-unsafe.sh, 457127d7 -> this commit; tests = crates/*/src/tests/**)
- torrent_magnet.rs 5 -> 7: `on_have_all_metainfo` fn +1, its block +1 (the queued closure's two blocks unchanged).
- torrent.rs 175 -> 178 (SAFETY 170 -> 173): `tr_torrentSetMetainfoFromFile` fn +1, its block +1; `set_metainfo`
  (review F1: raw receiver) fn +1, its block +1, the base `&mut self` wrapper's block -1. (The first S6 commit removed
  the wrapper: 176 / 171.)
- Production 1167 -> 1172: **+5 measured, +5 booked** (inside the design's +3..+6; D-19045; review F1 moved it from +3).
- bug86_regress.rs 26 -> 27 (the call block at :356; design Δt +1); rw18_regress.rs 70 -> 72 (G15: the closure block
  and the metadata callback's read block). Tests 651 -> 654. TOTAL 1818 -> 1826 (SAFETY 1875 -> 1883).

## Records
- No new DEV row: the changed sites carry the existing `[deviation: torrent.590]` tag (RW-27 split, BUG-86), whose
  comments were extended with "RW-19b item 15" / "item 15b"; devcheck clean. The tag's reuse for these receiver and
  signature changes is recorded by the line `CORRECTION torrent.590 | RW-19b S6 (items 15/15b): ..` in DEVIATIONS.md,
  next to the S5 one (review F2).
- No DECISIONS line (COORD).

## Changed lines of existing tests (D-697)
- tests/bug86_regress.rs:354 (comment) "The public API takes `&mut tr_torrent`" -> "takes the raw torrent": the API
  changed.
- tests/bug86_regress.rs:355-356: `let _ = tr_torrentSetMetainfoFromFile(torr_mut(tor), ..)` -> a `// SAFETY:` line
  and `let _ = unsafe { tr_torrentSetMetainfoFromFile(tor, ..) };`: the public fn is now `pub unsafe fn(tor: *mut ..)`
  (item 15b); the fixture's raw pointer is passed instead of a `&mut` made from it. Same call, same arguments otherwise.
- rw18_regress.rs: additions only (after its last line); no test removed.

## Review F1, F2 (follow-up commit)
F1: `set_metainfo` restored with the raw receiver (torrent.rs, before `set_metainfo_raw`), both callers call it; the
comments name it again. F2: the S6 CORRECTION line for torrent.590 (DEVIATIONS.md, after the S5 one). Re-run:
`scripts/dev.sh cargo test -p libtransmission --lib -- magnet bug86 rw18 rw19 torrent` `130 passed; 0 failed; 0 ignored`
(G15 ok; `ci-logs/A95-S6F-tests.log`); fmt --check rc 0 (`ci-logs/A95-S6F-fmt.log`); devcheck rc 0
(`ci-logs/A95-S6F-devcheck.log`); count-unsafe production 1170 -> 1172, tests 654 (`ci-logs/A95-S6F-count-unsafe.log`).
