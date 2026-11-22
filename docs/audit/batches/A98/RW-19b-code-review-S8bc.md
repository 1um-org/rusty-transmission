# RW-19b S8b + S8c code review (A98, reviewer 98-20 opus; by reading, no build, no run)

Reviewed: `git diff 15071fb0 878e12af` (S8b f1ab82f9, 107de63e; S8c b4fb5111, 45005da7, 2cb8fd19, 878e12af; the S8a review
commit beed3d6d excluded), against `RW-19b-S8-design.md` r1, `RW-19b-S8-design-review.md` (F1), `RW-19b-S8-note.md`
(S8b, S8c), the logs `ci-logs/A98-S8b-*`, `A98-S8c-*`, upstream `torrent.cc`/`torrent.h`, and branch A98-S9
(`webseed.rs`). Rulings: D-19045, D-19050, D-10403 (S8b +4, S8c +5 incl. rpcimpl +1). Lines are of 878e12af,
`crates/libtransmission/src/` unless named.

## Verdict: ACCEPT WITH CHANGES
The by-id frames, the raw receivers, D1 and D2 are right, the order of effects is upstream's, F1 of the design review is
applied, the changed test lines are call form only, the mutations are real and the counts are at the caps. One gap: the
only production caller of the new raw `set_sequential_download_queued` (rpcimpl torrent-set) passes a pointer with
reference provenance, which the inline stop invalidates (F1). Fix is one track C line, 0 unsafe, or a named residual.

Findings: 7. High 0. Medium 1 (F1, must fix: decision + text). Low 4 (F2-F5). Info 2 (F6, F7).

## Checks
| # | item | result |
|---|---|---|
| 1 | by-id frames (torrent.rs `on_block_received_queued` :7539, `on_piece_completed` :7462, `on_file_completed` :7431) | sound. Each looks the torrent up in the table (`(*session).torrents_.get(id)`, the root pointer since S5), returns on null (design-review F8), and every `(*tor)` access is statement-scoped. The longer borrows: `check_piece(&self)` spans a cache read whose flush failure is queued (R2, session.rs:8202), never inline, and verify reads never flush (G25v); `on_piece_failed(&mut self)` and `update_file_path(&self)` reach no IO that stops and no table access. A stop does not free (S8a). The peer_mgr.rs:3159 caller holds only raw `s`, `peer`, `tor`; `client_got_block` publishes raw (peer_msgs.rs:4225) |
| 1 | raw receivers | `set_sequential_download_queued` (torrent.rs:1579): `# Safety` + one block, borrows statement-scoped, `(*this).id()` ends before the flush. `do_idle_work` (:2973): registration read and raw call in one block, BUG-86 gone check before the drain. Sound for callers whose pointer has table/root provenance; **not** for rpcimpl's (F1) |
| 1 | SAFETY texts | true, except rpcimpl.rs:1155 in full (F1) and two incomplete ones (F2, F3) |
| 2 | order vs upstream | `on_block_received` (has_block, dirty, add_block, pieces: check, completed/failed), `on_piece_completed` (signal, completeness flag, sequential flush, files), `on_file_completed` (close, mtime, rename), `set_sequential_download` (torrent.h:761-773: flush, flag, signal, dirty), `do_idle_work`, init drains: same calls, same order; `//|` lines unmoved. G27f and G27s pin the two stop-before-store orders |
| 3 | init drain (D1 + D2) | holds. D1: `wishlist_notify` (peer_mgr.rs:4789) builds the mediator only inside `if let Some(w)`; the four bootstrapping signals' only observers are the swarm closures peer_mgr.rs:2195-2198, which form `&mut tr_swarm` (its own allocation) and read `wishlist` only. D2: `drain_pending_signals_(this, false)` short-circuits `registered` (no table read), pops and emits through `this` (a child of the caller's `&mut self`), and the emit's `&` of the observable field is also its child; so the caller's protected tag sees no foreign access. `resume::load` runs only in `init` (torrent.rs:5028 <- :5224), before any start, so no wishlist exists at any init_files_wanted / wrapper call. G27d is behavioural for D1 only; D2 is by reading, as the note says |
| 4 | `test_swap_tor` (peer_mgr.rs:7043) | inside the `#[cfg(test)] impl tr_swarm` seam block, safe, 0 unsafe, restored in the same session-thread closure before anything else runs. Acceptable |
| 5 | design-review F1 | applied: (i) precondition in the init_files_wanted SAFETY text (:916-920), the block comment :2951-2954 and a doc line on each of the four wrappers; (ii) runtime test callers moved (c37, rw15a); (iii) `pub(crate)`; no caller left outside the init path (grep of `crates/`: torrent.rs:5011, resume.rs:254/561/564/626/632, torrent_ctor.rs:685-689) |
| 6 | changed existing test lines | cache_test.rs:35, cache_session_thread_test.rs:45, move_test.rs:209, c37_regress.rs:171/:175/:193-201, rw15a_regress.rs:261-267, rw18_regress.rs:1812 (track C, call form). All call form; same emits in the same order (the old wrappers drained through `emit_pending_signals` too); no assertion or expected value touched. The c37 step count is unchanged (two steps before, two after) |
| 7 | mutations, counts | real: M27f base/stage rc 101 (resume mtime != 1), M27s base/stage rc 101 (`Some(true)`), MD1 stage rc 101 (abort at peer_mgr.rs:2239), G27d base rc 101, goldens stage 10 passed, S8c tests 567 passed rc 0, fmt rc 0. Production: S8b +4 (three frames + wrapper lookup), S8c +5 (set_seq fn + block, wrapper block, do_idle_work fn, rpcimpl +1): re-counted from the diff, equal to the caps. Tests +8 (+2, +6): G27f 2, G27s 2, G27d 1, c37 +2 and rw15a +1 forced by design-review F1; justified |
| 8 | S9 | no shared lines (S9 touches webseed.rs and rw10_webseed_golden.rs only). S9's `run_steps` publishes GotBlock after the webseed borrow ends (A98-S9 webseed.rs:281), so it reaches the by-id frames with no webseed reference live; the inline stop touches no webseed. S9's `with_peer` SAFETY "open until S8 lands its step form" is S8a's integration item, unchanged by S8b/S8c (F7) |

## Findings

### Medium (must fix: decision and text)
- **F1 (rpcimpl.rs:385-387, :1155-1157; torrent.rs:1576-1579, :2970-2973).** `torrentSet` gets `tor` from
  `find_live_torrent`, i.e. `tr_torrentFindFromId(..).map(|t| t as *mut _)` (torrent.rs:3414: `get(id).as_mut()`), so
  `tor` carries the tag of a `&mut` reborrow, not the table pointer's. In `set_sequential_download_queued(tor, true)` a
  failing flush stops the torrent inline: `stop_now` reborrows `&mut *R` from the table pointer R, which (SB) pops every
  item above R, including `tor`'s, and (TB) is a foreign write that disables it; the fn then writes
  `(*this).sequential_download_`, `pending_signals_` and the dirty flag through the dead tag, and rpcimpl drains through it.
  The same reborrow happens on every `alive()` call (rpcimpl.rs:1105, `as_mut()` again), so `apply`'s later `torrent_mut(tor)`
  uses are already outside the tree since BUG-86b (pre-existing, not S8's). The S8c `# Safety` contract ("live, no reference
  live across the call") does not name the provenance it needs, so the rpcimpl SAFETY text upholds a contract that is
  not enough. Change: (a) rpcimpl.rs:386 becomes
  `let p = session_ref(session).torrents__2().get(id); (!p.is_null()).then_some(p)` (safe, 0 unsafe: the table pointer
  itself, so every later `as_mut()` reborrow from R leaves `tor` valid); this needs an OWNER grant for one more track C
  line beyond D-10403's "rpcimpl only ~1155"; (b) add to the `# Safety` of `set_sequential_download_queued` and
  `do_idle_work`: "`this` is the session-table (root) pointer, or a pointer derived from the caller's own `&mut` when no
  stop can run (bootstrapping)". If (a) is not granted: keep (b), state in rpcimpl.rs:1155's SAFETY line that `tor` is
  reference-derived (residual), and record it in the S8 note with a BUG number homed to the next rpcimpl unit.

### Low (should fix)
- **F2 (torrent.rs:2885-2891, emit_pending_signals_own).** The own drain empties the whole queue, not only the caller's
  signal. Add: "the queue holds only the caller's bootstrapping signals (every other push site drains at once); their only
  observers are the swarm's wishlist closures, which read no torrent byte without a wishlist." Text only.
- **F3 (torrent.rs:7541, the on_block_received_queued SAFETY).** Name the two longer borrows: "`check_piece`'s `&self`
  spans a cache read, whose flush failure is queued (R2), never run inline; `on_piece_failed`'s `&mut` reaches no IO."
  Text only.
- **F4 (torrent.rs:2998-3002 `on_block_received`, :2970-2973 `do_idle_work`).** Both are test-only (callers move_test,
  c37) but are booked as production unsafe (+1 each). Optional: `#[cfg(test)]` on both (they stay for tests) moves 2
  keywords from production to tests (S8b +3, S8c +4). COORD's choice; not required by the caps.
- **F5 (note, S8b/S8c "Changed lines"; cache_session_thread_test.rs:404-408).** Line numbers: c37 do_idle_work is :175
  (note :174), the set_sequential steps :193-201 (note :192-195), rw15a :261-267 (note :261-264). Add to the G27d comment
  that a D1 regression aborts the test process (non-unwinding panic), so a host run would end in SIGABRT: mutation runs
  of it stay in the container (as done).

### Info
- **F6 (cache.rs:171-173).** `flush_file_in` on an unregistered torrent now returns `Ok` without walking the span, so the
  cache.007 "Dropping cached blocks of removed torrent" line no longer appears for it. Unreachable from production
  (`on_file_completed` returns on null first). No change.
- **F7 (S9).** Integration order does not matter for S8b/S8c. Whoever integrates second keeps S8a's `Step::CacheWrite`
  in `on_block` and rewrites S9's `with_peer` SAFETY clause "relies on P8 (open until S8 lands its step form or proof)"
  (A98-S9 webseed.rs:266) to "the cache write is `Step::CacheWrite`, run after the borrow (RW-19b S8a)".

## Must fix
- F1: either the rpcimpl.rs:386 table-pointer line (OWNER grant, 0 unsafe) plus the `# Safety` provenance clause, or the
  clause plus a recorded, numbered residual.
