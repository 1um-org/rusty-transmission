# RF5f-1 applied (review fixes for the 5f reviews, D-121 items (c), (d), (e))

Scope: crates/libtransmission/src/rpcimpl.rs, crates/libtransmission/src/torrent.rs, DEVIATIONS.md. Not done (RF5f-2): D-121 (a) layout, (b) aliasing (R5f-3 3, R5f-4 1-2, R5f-2 8/10), (f) full locator re-derivation check. No `//|` or `//@` line changed; no test or assertion changed.

## (c) rule fixes

- R5f-2 4 (pointer+length pairs, Q4): APPLIED. `make_torrent_info_map` :1702, `make_torrent_info_vec` :1727, `make_torrent_info` :1752 take `fields: *const tr_quark, field_count: usize`; slice via `shim::slice_from_raw_parts` (SAFETY notes). Callers: torrentGet :1860-ish (`keys.as_ptr(), keys.len()`), add_torrent :3035, :3056 (`Fields.as_ptr(), Fields.len()`).
- R5f-2 5 (`std::iota`): APPLIED. get_file_indices :1992, strings-containers.md:82 loop form (wrapping `next`).
- R5f-2 6 (transform/back_inserter): APPLIED. torrentGet names :1858, `shim::transform(&keys, shim::back_inserter(&mut names), ..)` (strings-containers.md:104-109).
- R5f-2 7 and R5f-3 4-6 (R4.18 wrapping): APPLIED. replace_trackers :2139-2150 (`i.wrapping_add(1)`, `wrapping_add(2)`); :2948 `content.len().wrapping_mul(2)`; :3654 `args_out.size().wrapping_add(7)`; :3667 `total.wrapping_sub(n_running)`; :3706 `i = i.wrapping_add(1)`.
- R5f-2 9 (`let` not `let mut`, torrentRenamePath): NOT APPLIED. `let torrents` fails to compile (E0596 at :2659 in the pre-edit numbering): `(*torrents[0]).rename_path(..)` selects `IndexMut`, so the binding needs `mut`. The only alternative is a new `let tor = torrents[0];` statement, which is not in upstream; kept `let mut`. For RF5f-2 (a)/(b) to decide with the rename_path call.
- R5f-3 1 (portTest `bformat!`): APPLIED. Tag `[deviation: rpcimpl.500]` :2779 above the `bformat!` at portcheck (rpcimpl.cc:1514). New DEV row `rpcimpl.500` appended at the end of DEVIATIONS.md (replaced-library).
- R5f-1 1 and R5f-4b 1 (glue impls): APPLIED. Tags `[deviation: rpcimpl.201]` at :1091 (`tr_tracker_state`) and :4823 (`tr_sched_day`); DEV rpcimpl.201 locators extended to 1091, 1417, 1423, 4806 (now 1092, 1418, 1424, 4824 after the edits); row text extended.
- R5f-4 3 (erase folded into retain): APPLIED. Batch closure :5339 tag now cites the rule (strings-containers.md:60); no DEV.

## (d) cosmetic

- R5f-1 2 (unnamed upstream parameter `/*args_out*/`): APPLIED. `_args_out` in queueMoveTop :630, queueMoveUp :647, queueMoveDown :664, queueMoveBottom :681, torrentStart :706, torrentStartNow :743, torrentStop :778, torrentRemove :810, torrentReannounce :841, torrentVerify :866 (no names.md form exists; `_args_out` as in groupSet :3543).
- R5f-2 11 (reserve pairs): APPLIED. `Vec::new()` + `reserve(n)` at info_vec :1727-1734, removed_vec :1798, names :1858-1859 (no merged `with_capacity`).
- R5f-2 12 (`let … else`): APPLIED. torrentSetLocation :2554-2558 is the R4.10 `if` form (`if location.is_none() { return … }` then `let location = location.unwrap();`).
- R5f-2 13 (SAFETY notes "as upstream"/"as above"): APPLIED for the listed notes: :1704, :1725, :1727 (make_torrent_info_*), torrentSet notes :2383-2492 (`the session keeps the torrent alive for this request`), torrentSetLocation :2552-ish, rename callback :2628 (also states why the `(*tor).id()` deref is valid). NOTE for RF5f-2 (b): the torrentSet notes at the observer-emitting sites (set_file_dls, set_file_priorities, set_sequential_download(_from_piece)) still carry the "reference lives for this call only" wording that R5f-2 10 says is wrong; (b) corrects it.
- R5f-3 7 (DEV 300 locator): APPLIED. The fmt_runtime site of the HTTP error message (onMetadataFetched) gets `[deviation: rpcimpl.300]` at :3156; DEV rpcimpl.300 locators are now 3119, 3122, 3156.
- R5f-3 8 (DEV 451 tag): APPLIED. `[deviation: rpcimpl.451]` at :3738 above `SessionGetter`; DEV rpcimpl.451 locators 3738, 4942.
- R5f-3 9 (`unused_mut`): APPLIED. onMetadataFetched :3111 `let data`.
- R5f-3 10 (DEV 250/252 text): APPLIED. Rows 250 and 252 now say `shim::B(...)`.

## (e) COORD-B (OVERLOADS.tsv ordinal 1 = `tr_announce_list` overload)

- APPLIED (naming translation-error fix, no DEV). torrent.rs: the `&[u8]` overload is `set_announce_list__2` (:6653), the `tr_announce_list` overload is `set_announce_list` (:6665); callers in torrent.rs :6657 and :6854 follow. rpcimpl.rs: `tr_announce_list` callers :2097, :2144, :2208 call `set_announce_list`; the `&[u8]` caller :2493 calls `set_announce_list__2`. No other caller in the repo.

## DEVIATIONS.md locators (re-derived from the tags, needed for the devcheck count)

Rows rpcimpl.150, .151, .200, .201, .250-.254, .300, .301, .350, .400-.402, .450, .451, .500 had their locator lists set to the lines that carry `[deviation: <id>]` after the edits (same counts, except .300 +1 and .451 +1). No row deleted, no id changed. RF5f-2 (f) re-checks them after its edits.

## Evidence

- `target/host/debug/line-check --upstream upstream` on rpcimpl.rs and torrent.rs: OK (2 sections each; rpcimpl 3041 lines, torrent 4171).
- `scripts/dev.sh timeout 1500 cargo build --workspace --all-targets`: Finished (only pre-existing manifest warnings).
- `scripts/dev.sh timeout 1500 cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `scripts/dev.sh timeout 1500 cargo test --workspace`: 618 passed / 0 failed / 9 ignored (target 618/0/9); libtransmission binary 569 passed / 0 failed / 9 ignored (target 569).
- `python3 -I .../devcheck.py . rpcimpl torrent`: checked 101, bad 1. The 1 is `NOFILE torrents.001 crates/libtransmission/src/stubs/torrents.rs`, pre-existing before this task (stub file, not an rpcimpl/torrent row). 0 mismatches for rpcimpl and torrent rows.
- Builds ran under the D-064 lock `<scratchpad>/cargo.lock`, foreground.
