# A85 RW-27 add fixer note (worker 83-1, branch A85-T; design RW-15e-design.md sec. 6.3, D-8821)

## What changed (torrent.rs; one caller line in peer_mgr.rs)
- `do_idle_work_queued(&mut self)` is now `pub unsafe fn do_idle_work_queued(this: *mut tr_torrent)` (raw receiver, as
  `stop_if_seed_limit_reached`, DEV torrent.557): fields are read through call-scoped reborrows; the completeness recheck and the
  stop run with no `&mut tr_torrent` live. Caller peer_mgr.rs bandwidth_pulse (was `(*tor).do_idle_work_queued()`, now
  `tr_torrent::do_idle_work_queued(tor)`) and the wrapper `do_idle_work(&mut self)` (compat, tests c37) adapted; the peer_mgr.rs
  line is a caller line of the changed signature (the A85-T list allows peer_mgr.rs line-level; no other peer_mgr.rs line touched
  beyond one comment).
- `recheck_completeness_queued(&mut self)` is split at the session callback: `recheck_completeness_head_(&mut self) ->
  Option<(was_running, lock)>` (everything before `onTorrentCompletenessChanged`, same statements and `//|` order; the session lock
  is returned and held to the end, as upstream) and `pub unsafe fn recheck_completeness_queued(this: *mut tr_torrent)` (callback and
  tail, tail under a reborrow made after the callback and the BUG-86 gone check). Raw callers: do_idle_work_queued,
  start_in_session_thread, the verify-done closure.
- `tr_torrentStop(tor: &mut tr_torrent)` across `stop_now`: new `pub(crate) unsafe fn tr_torrent::stop_ptr(this: *mut tr_torrent)`
  (same four steps, no `&mut` live across `run_for_torrent`); do_idle_work_queued uses it. `tr_torrentStop` itself is unchanged.
- No behaviour change: same statements in the same order; golden/regression tests before and after identical.

## Left, with reason and home
- `tr_torrentStop(&mut tr_torrent)` (public API, `//|` 1:1 function; its `&mut` is live across the synchronous `stop_now` for
  every caller that goes through it: rpcimpl, session, daemon, tests): changing the parameter ripples to files outside this cell
  (RW-19 raw receivers of the session/RPC callers). Home: RW-19.
- `set_files_wanted__2_queued(&mut self)` and the compat wrappers `recheck_completeness` / `do_idle_work` / the constructor path
  (`init` -> `recheck_completeness`): their own `&mut self` is still live across the (now raw-called) recheck, so the formal
  Stacked Borrows protector remains for those callers; they need raw receivers all the way up (BUG-55a owns set_files_wanted's
  signature, rpcimpl.rs callers :962/:1097/:1128; RW-19). Home: RW-19 / BUG-55a.
- `tr_torrentVerify` (torrent.rs ~:6574, inside `recheck_completeness_head_`) and `set_location` (~:6623): still re-enter under the
  head's `&mut self`; the head is only the part before the client callback. The deviation comment on the head now says so. Home: RW-19.
- Not needed: RW-15f (no peer_mgr facade change here).

## Unsafe (scripts/count-unsafe.sh, rc 0; baseline TOTAL 1752; before this commit, i.e. after BUG-86: 1759)
- After: TOTAL 1778 (+19, all production, tests unchanged). torrent.rs 174 -> 193; peer_mgr.rs 202 -> 202.
- Removed 0, moved/rewritten 2, new 19 (net +19). Moved/rewritten: the callback `unsafe` of recheck_completeness_queued (from `self` to the raw `this` fn) and the bandwidth_pulse call line. New: the three
  `unsafe fn` declarations (do_idle_work_queued, recheck_completeness_queued, stop_ptr, counted as unsafe), their raw call sites and
  call-scoped reborrows, the compat wrapper calls. No new `unsafe` without `// SAFETY:` (script rc 0). This unit trades unsafe sites
  for removing live `&mut tr_torrent` across re-entry (soundness, not count); the count falls when RW-19 turns the callers raw.

## Tests (none removed or changed)
Container (cargo test --lib, filters torrent peer_mgr rw15 rw27 bug86 c37): before 145 passed, after 145 passed
(ci-logs/unit-A85-RW27-before.log, -after.log). ASan groups after (ci-logs/asan-A85-RW27-after.log, rc 0): tests::bug86_regress 3,
tests::rw15b_regress 16, tests::c37_regress 2, tests::rw27_regress 10, torrent 1: all ok (harness leak accepted). fmt --check, clippy
-D warnings, cargo check --workspace --all-targets clean (container); line-check torrent.rs and peer_mgr.rs OK; `//|`/`//@` order
unchanged.

## Record proposals (paperwork)
- DEVIATIONS torrent.557: extend the row text from "stop_if_seed_limit_reached keeps a raw receiver" to "stop_if_seed_limit_reached,
  do_idle_work_queued and recheck_completeness_queued (head/tail split at the session callback) keep raw receivers; stop_ptr is the
  raw form of tr_torrentStop used by do_idle_work_queued". No new tag in code (torrent.557 reused).
- PLAN-units-rewrites.md RW-27 add: done for do_idle_work_queued and recheck_completeness_queued (raw callers) and the stop path
  of the idle work; left tr_torrentStop(&mut) and the `&mut self` callers of the recheck (home RW-19 / BUG-55a).
