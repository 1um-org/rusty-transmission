# RW-19b S7e code review (A95, reviewer 95-RS7e, read-only, no builds)

Commit reviewed: c19bc2d4 (A95-RW, parent 5adca589). Against: `RW-19b-S7-design.md` r3 (sec. 2.2 E1 row and E1-E5
table, sec. 4 row S7e, sec. 5 MB86, sec. 6 S7e list), `RW-19b-S7e-note.md`, OWNER D-19050 + S7e ruling (E1, +7 booked;
upstream function structure kept; nothing dropped or split; `do_idle_work` left for S8; rpcimpl.rs only the files-wanted
lines of sec. 6); upstream `torrent.h:422-430, 1236-1249`, `torrent.cc:1872-1877`, `rpcimpl.cc:1163-1174, 1281-1289`.

## Verdict: FIX (F1, comment and record only). The code is accepted as is.

## Soundness
- `tr_torrentSetFileDLs` (torrent.rs:6865): `pub unsafe fn(tor: *mut, files, wanted)`, `# Safety` null or live,
  unreferenced, may be freed. Block-local `tr_isTorrent` over `tr_isTorrent_ptr` (null-safe, statement-scoped `&*tor`),
  then one block calling the queued fn with `false`; `tor` is not read after the call. No `&mut` parameter protected
  across the BUG-86 free (the K3 / S7a-review N1 path is closed).
- `set_files_wanted__2_queued` (torrent.rs:2510): one body block; `unique_lock(this)` reads `(*this).session` in its
  statement, the guard holds only the session mutex `Arc`; every `(*this)` place is statement-scoped; nothing reads the
  torrent after `recheck_completeness_queued(this)`. The `pending_signals_.push_back(..(*this).signal_files(..))` line
  keeps the old two-phase shape (`signal_files` only copies the caller's index range).
- `set_files_wanted` (torrent.rs:937): `(*this).registration()` (statement-scoped) before the queued call, the gone
  check before `emit_pending_signals(this)`; after a free only the session table is read (`registered_torrent_gone`).
- rpcimpl.rs: `set_file_dls` (:966) takes `*mut`; `get_file_indices(torrent_ref(tor), ..)` ends before the raw call;
  `gated` (:1108) passes `tor` and calls `alive()` (by id, `ptr::eq`) before `emit_pending_signals(tor)` and again to set
  `gone`; `apply` returns on `gone` before touching `tor` again. The priority / sequential-piece closures (:1145, :1162)
  take `torrent_mut(t)` for one call as before (those setters do not recheck). The base's `f(torrent_mut(tor))` kept a
  `&mut` protected across the files-unwanted free; that is gone.
- `init_files_wanted(&mut self)` (torrent.rs:913): bootstrapping runs no callback, so the dropped registration / gone
  check could not fire (the only removed effect is an unlocked table read, BUG-91 family). See F1 for its SAFETY text.

## Order of effects (base 5adca589 / upstream)
- Queued fn: lock, `files_wanted_.set`, `invalidate_size_when_done`, FilesWantedChanged (queued, torrent.590 as base),
  `!is_bootstrapping` -> `set_dirty(true)`, `recheck_completeness`: identical to base (`session_lock()` and
  `unique_lock(this)` take the same mutex at the same point) and to upstream torrent.h:1236-1249 modulo the existing
  BUG-11c queueing.
- `set_files_wanted`: registration, queued(false), gone check, drain = the removed `set_files_wanted__2(.., false)`
  step for step. `init_files_wanted`: queued(true), drain = `__2(.., true)` minus the unreachable gone check.
  SetFileDLs and rpc set_file_dls: queued(false), caller drains = the removed `set_files_wanted_queued`. rpc
  files-unwanted before files-wanted, as rpcimpl.cc:1281-1289.
- MB86e gone check: not new behaviour. It is the existing BUG-86 early return of the removed `set_files_wanted__2`
  (same tag text `[deviation: torrent.590] BUG-86`, row DEV torrent.594), moved into the raw `set_files_wanted`;
  recorded in CORRECTION torrent.557 ("BUG-86 gone check") and CORRECTION torrent.590 (folded "in the same order").

## Structure (D-19050 / S7e ruling)
No upstream function dropped or split: upstream's private overload goes into its public twin (1:1 row in CORRECTION
torrent.557); `init_files_wanted`, `set_files_wanted`, `tr_torrentSetFileDLs` keep their names; only the port shims
`set_files_wanted__2` and `set_files_wanted_queued` are removed (no caller left: grep of crates/ and tools/).
`do_idle_work(&mut self)` (torrent.rs:2936) untouched; rest row in CORRECTION torrent.590, home S8. DC-02 line present
(CORRECTION torrent.557, note sec. SAFETY, code comment torrent.rs:932).

## Counts (`scripts/count-unsafe.sh` on this worktree)
torrent.rs 195 (base 190, checks log), rpcimpl.rs 26 (25): production +6 measured vs +7 booked, the design's own
"+7 (m +6)" (the merged `__2_queued` blocks: +1 fn -1 block). Tests 742 -> 753 (+11): c37 6->9, bug86 32->33,
torrents_test 22->23 (5 call lines, design Δt +5), rw18_regress 82->88 (five golden closures + the G7e-d callback
block; G24h Δ0). TOTAL 1947, rc 0 (every `unsafe` has a SAFETY line).

## rpcimpl.rs hunks
`git show c19bc2d4 -- rpcimpl.rs`: 4 hunks, all on sec. 6 lines (re-located): set_file_dls (951-954 at e0d5c7b0),
`gated` (1090-1093), the priority closure (1128), the sequential-piece closure (1145). The 1112/1118 closures are
unchanged text. Nothing else.

## Changed lines of existing tests
All by pattern, matching the note and the DEVIATIONS row: c37_regress.rs 190/194/260 (`torr_mut(t)` -> raw in an
`unsafe` block + SAFETY), bug86_regress.rs 182-184 (same; its two-line comment on the old `&mut` rest, now untrue,
replaced by the SAFETY line), torrents_test.rs 259 (`&mut orphan` -> `&mut *orphan as *mut`, the S7d orphan form),
rw18_regress.rs:2334 G24h (`&mut *t` -> `t` inside its existing `unsafe` closure, Δ0). No assertion changed, no test
removed; c37_regress.rs:181 (`do_idle_work`) untouched.

## Goldens and mutations (`ci-logs/A95-S7e-mutations.log`)
- G7e-a..e pin what S7e can change: SetFileDLs queues without draining and rechecks (a: before-drain signal count 0,
  hits 1); init bootstraps (b: no recheck, not dirty, emitted once); set_files_wanted rechecks and drains (c); gone
  check (d, ASan); the rpc gated path rechecks and drains (e). The dirty-before-observer order of the non-bootstrapping
  path stays pinned by c37_files_wanted_signal_after_mutation (in the before/after runs); the rpc removal path by
  bug86b_torrent_set_completeness_callback_removes_torrent (plain run, after log line 116).
- 8 mutations, tip and stage, 16/16 killed, each by the snapshot field it targets (M7e-a hits 0; M7e-b before-drain 1;
  M7e-c hits 1; M7e-d signals 0; M7e-e signals 0; M7e-f hits 0 in c and gone false in d; M7e-g hits 0; MB86e ASan
  heap-use-after-free READ in emit_pending_signals, freed by freeTorrent <- tr_torrentRemove <- the G7e-d callback <-
  recheck_completeness_queued). Right reasons.
- ASan hygiene: own counters per test, completeness callback reset in the closure, observer tags dropped in the closure
  (G7e-d registers none), the freed torrent only looked up by id, own fixture session. Clean ASan runs rc 0 on tip and
  stage (goldens + G24h); with the three TEST_F tests, LeakSanitizer 9 allocations = 3 per gtest-harness test (the known
  `shim::gtest::begin` class).

## DEVIATIONS
CORRECTION torrent.557 and torrent.590 rows match the code tags (`[deviation: torrent.557]` at torrent.rs:910, :929,
:2503, :6861; `[deviation: torrent.590]` at :942 and :2523). The row lists the test lines by pattern with counts.

## Findings
- **F1 (FIX, comment + record) torrent.rs:916-917, DEVIATIONS.md:2330**: the new SAFETY text of `init_files_wanted`
  says `this` "is the only access until return". Not so: `emit_pending_signals` (torrent.rs:2869-2897) on a registered
  torrent re-resolves it through the session table after each emit and pops `pending_signals_` through that table
  pointer (a `&mut` retag, a write under Stacked Borrows) while the caller's `&mut self` is protected. Both bootstrapping
  callers (torrent_ctor.rs:699/701 `init_torrent_wanted`, resume.rs:236/237 `load_dnd`) run after addTorrent (design
  sec. 2.2 N2), so the path is live; it is the same foreign access under a protector that N2 uses to reject the by-id
  queued body. Pre-existing (the removed `set_files_wanted__2` drained the same way under `&mut self`; G7e-b exercises
  it), so no code change in S7e: correct the SAFETY line (the drain re-resolves by table after the emit, pre-existing
  BUG-11c drain under the caller's protector) and add it as a rest clause to the S7e CORRECTION torrent.590 row next to
  `do_idle_work`, with a home (S8 or a unit; the compat wrappers `set_sequential_download*` at torrent.rs:2927-2935
  share it).

## Notes (no action)
- N1: the rpcimpl removal path (bug86b_torrent_set_*) ran plain only in this stage; its container ASan run belongs to the
  batch-end gate (batch-level gating).
- N2: DEV torrent.591 still says the tr_torrent* entries take `&mut` and "a null torrent cannot be passed"; SetFileDLs
  (like S7b-S7d's entries) now takes `*mut`. The CORRECTION torrent.557 rows carry it; a sweep of the 591 text fits the
  S7 batch close.
- N3: `init_files_wanted` stays a safe `pub fn` taking the raw `files` pointer it reads (allow moved here from the
  queued fn); pre-existing BUG-55a/c.
- N4: DEV torrent.594 anchor 2883 now lands in emit_pending_signals (line drift +35); devcheck does not flag it.
