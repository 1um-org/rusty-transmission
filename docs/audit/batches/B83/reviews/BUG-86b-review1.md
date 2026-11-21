# BUG-86b review 1 (reviewer 85-R6, cell B83, COORD 85)

Commit reviewed: add33365 on B83r (one commit on 341004a8). Spec: D-19032, PLAN-units-bugs BUG-86b (D-8911). Read-only review: nothing built or run.

**Verdict: FIX** (F1 must be fixed in this unit; F2 to F4 are small record fixes; F5 is a new finding that needs an OWNER home).

## (1) Gated calls in the torrent-set path: all covered
Callback-capable calls in `TorrentSetArgs::apply` (rpcimpl.rs at add33365):
- `files_unwanted` -> `gated(set_file_dls(false))`: the completeness callback runs inside `set_files_wanted_queued`. Re-check plus return: yes (:1094-1098).
- `files_wanted` -> `gated(set_file_dls(true))`: yes (:1100-1104).
- `priority_high/low/normal` -> `gated(set_file_priorities)`: no completeness change, but signals are drained. Re-check is there (:1112-1114). It is defensive and harmless.
- `sequential_download` -> `set_sequential_download_queued` + `emit_pending_signals`, not gated: `alive()` after it (:1123). Good.
- `sequential_download_from_piece` -> gated: yes (:1129-1131).
- Inside `gated`, `alive()` comes before `emit_pending_signals` (so a freed torrent is never drained), and again after it (so an observer that removed the torrent during the drain is caught). `emit_pending_signals` stops by itself when the torrent leaves the table. Correct.
- The non-gated setters (`tr_torrentSetPriority`, `set_bandwidth_group`, `set_labels`, peer limit, speed limits, `use_speed_limit`, `tr_torrentUseSessionLimits`, idle and ratio limit and mode, `tr_torrentSetQueuePosition`, the tracker setters and `set_announce_list__2`) run no client callback. I checked torrent.rs: they only set fields, mark changed or dirty, and call `on_announce_list_changed`. None is missed.
- `alive()` compares the id lookup with the original pointer and never dereferences `tor`. Ids are not reused, so an address reused after the free cannot give a false "alive". Sound.

## (2) A later id freed by an earlier turn of the same request: reachable, belongs here (F1)
`getTorrents` returns `Vec<*mut tr_torrent>` up front and does not remove duplicates. The fixed `apply` starts with `torrent_ref(tor).id()` (:1071), so a pointer that was freed before its turn is read before any check. The same test fixture reaches this with no new setup: `"ids":[id,id]` together with the removing completeness callback. Turn 1 frees the torrent, and turn 2 reads freed memory at `apply` :1071. Two more ways in:
- `ids` absent (all torrents) or `recently-active`: torrent A's callback removes torrent B, which comes later in the list.
- `recently-active` mixed with an explicit id gives the same pointer twice.

This is the same defect class (a client callback removes a torrent during torrent-set) and falls under the same ruling (stop applying, result success), so it belongs in BUG-86b.

**F1 change.** In `torrentSet`, turn the list into ids before anything runs, then look each id up at the start of its turn:
```rust
let ids: Vec<tr_torrent_id_t> = getTorrents(session, args_in).into_iter().map(|t| torrent_ref(t).id()).collect();
for id in ids {
    // [deviation: rpcimpl.508] a torrent removed by an earlier turn's callback (or an earlier duplicate id) is skipped
    let Some(tor) = tr_torrentFindFromId(session_ref(session), id).map(|t| t as *mut tr_torrent) else { continue };
    let (res, gone) = args.apply(session, tor);
    ...
}
```
Keep duplicates (no dedup). Upstream applies a duplicate id twice and notifies twice, so in every defined run the behaviour is unchanged. Change `getTorrents` itself only if the fixer also wants the other handlers covered (see F5); for torrent-set the local snapshot is enough.

**F1 test** (tests/bug86_regress.rs, container ASan only, D-19004). Copy the existing test with `"ids":[{id},{id}]` and `files_unwanted:[0]`, the removing completeness callback and its own counter. Expect hits == 1, the torrent gone, and a success result.
- Red on add33365: `scripts/asan.sh test tests::bug86_regress` reports heap-use-after-free in `TorrentSetArgs::apply` at rpcimpl.rs:1071 (`torrent_ref(tor).id()`), with torrentSet as the caller.
- Green after F1.
- Optional second case: two Partial fixture torrents, with a callback that removes the other torrent's id (kept in a static) and the request run with no `ids`.

Evidence goes to `ci-logs/asan-B83-BUG86b-before2.log` / `-after2.log`. Add one sentence about it to the DEV row.

## (3) `&mut` held across the callback: still UB, home is right (F3)
UB is still there on the fixed path. `set_file_dls(tor: &mut tr_torrent, ..)` (rpcimpl.rs:934), called through the `gated` closure as `f(torrent_mut(tor))`, and `set_files_wanted__2_queued(&mut self)` (torrent.rs) both hold a function-argument `&mut` while `tr_torrentRemove` frees the allocation. Rust's aliasing rules protect such a reference for the whole call (and LLVM marks it `noalias dereferenceable`), so freeing the memory during the call is UB even though nothing reads it afterwards. ASan cannot see it.

To remove it, torrent.rs needs a raw-receiver `set_files_wanted` variant, and that is the signature BUG-86 (D-8910) homed in RW-19 / BUG-55a. The home is right. Gap: the rest list in the BUG-86 status line names only torrent.rs sites.

**F3:** add "rpcimpl.rs `set_file_dls` (:934) and the `gated` closure type `&dyn Fn(&mut tr_torrent)` (:1077)" to the RW-19 / BUG-55a rest, either in the BUG-86b status line or in those entries, so the rpcimpl caller moves to the raw receiver together with torrent.rs.

## (4) Wire parity: kept
- Upstream `torrentSet` (rpcimpl.cc ~1251) calls `rpcNotify(TR_RPC_TORRENT_CHANGED, tor)` on the freed torrent. That is UB, so no defined behaviour is lost by skipping it. Passing a freed pointer to the client's RPC callback could only do harm.
- Skipping the notify changes no RPC response. The response is `first.map(|()| empty map)`, and a gone torrent's `res` is `Ok`: `gated` runs only when `res` is ok, and the callback fires only on the ok path. The result stays success, there is no new error string, and the empty `arguments` are unchanged.
- The only observable difference is to in-process RPC-callback clients: one fewer TORRENT_CHANGED, for a torrent that no longer exists. That is what the DEV row describes. Matches D-19032.

## (5) Evidence, DEV row, unsafe
- Red: `asan-B83-BUG86b-before.out.txt` shows heap-use-after-free READ in `emit_pending_signals` (torrent.rs:2838), called from `apply::{closure#0}` at old rpcimpl.rs:1071 (the old `emit_pending_signals(tor)` in `gated`, the fixed site), from torrentSet, from the new test (bug86_regress.rs:435). The memory was freed by the same thread. Correct site.
- Green: all 8 tests in bug86_regress pass, with verdict LEAK-EXIT+LEAK(harness) and no UNALLOWED leaks, which `asan_verdict` counts as a pass.
- **F2 (note text):** the fixer note says "rc 0", but the log line records `rc=1` (the process exit comes from LSan). Write "rc=1, verdict pass (LEAK-EXIT, harness leaks only)".
- **F4 (DEV row):** the text is accurate and the tags are at :1064 and :1188. "sequential_download" is listed under "each gated call", but it is not gated: write "after each gated call and after the sequential_download drain". Extend the row for F1.
- Unsafe +2 in tests: these are the two `unsafe { sess_mut(session) }` blocks, re-derived after `tr_rpc_request_exec__2` so that no `&mut tr_session` lives across the re-entrant RPC call. This is the same pattern the file already uses. Justified. Production +0: confirmed, as the diff adds no unsafe.
- No co-author line in the commit. DEV rpcimpl.508 and D-9140 are unique.

## F5 (outside torrent-set: OWNER to give it a home, likely a new unit BUG-86c)
The same raw-pointer snapshot is used by `torrentRemove` (rpcimpl.rs:455-460). `tr_torrentRemove` frees the torrent synchronously on the session thread (bug86_regress `remove_now` relies on this). So `torrent-remove` with `"ids":[5,5]` likely calls `rpcNotify` and `torrent_mut(tor)` / `tr_isTorrent` on a freed torrent in its second turn. That would be reachable by any RPC client with no client callback at all.

The other getTorrents users (start, stop, verify, reannounce, queue moves, set-location, rename) hold the same snapshot across `rpcNotify` client callbacks. Not verified here. Suggested check: the container ASan test `torrent-remove ids [id,id]`. If it is red, the shared fix is "getTorrents returns ids, and each handler looks them up at the start of each turn".
