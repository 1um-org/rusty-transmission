# RW-19b S7e (A95, coder 95-S7e)

Design: `RW-19b-S7-design.md` r3, sec. 1 K3, sec. 2.2 (form **E1**, the E1-E5 table), sec. 4 row S7e, sec. 5 (MB86 row,
G24h Δ0), sec. 6 S7e list. OWNER ruling D-19050 S7e: E1, +7 booked, +6 measured; upstream's function structure kept;
E3/E4/E5 rejected (no function dropped or split). Base 5adca589 (A95-RW = S7a-S7d + review commits). Files, all inside
the S7e list (re-located by content): `torrent.rs` (init_files_wanted / set_files_wanted 905-924, set_files_wanted__2_queued
2475-2502, the compat wrappers 2908-2920, tr_torrentSetFileDLs 6724-6735 at e0d5c7b0), `rpcimpl.rs` (set_file_dls 951-954,
`gated` 1090-1093, the priority and sequential-piece closures 1128/1145; the 1112/1118 closures are unchanged text),
`tests/bug86_regress.rs` (182), `tests/torrents_test.rs` (255), `tests/c37_regress.rs` (190, 194, 258), `tests/rw18_regress.rs`
(goldens appended; the G24h call line, design sec. 5 Δ0); records DEVIATIONS.md. Nothing in session.rs, inout.rs, resume.rs,
torrent_ctor.rs; `do_idle_work` unchanged (rest row, S8).

## Forms (lines of this commit)
- **tr_torrentSetFileDLs** (torrent.rs:6865): `pub unsafe fn(tor: *mut tr_torrent, files, wanted)`, the tr_torrentStart
  form (`# Safety` null or live and unreferenced, may be freed; block-local `tr_isTorrent` over `tr_isTorrent_ptr`), one
  block `tr_torrent::set_files_wanted__2_queued(tor, .., wanted, false)`. Still queue-only (BUG-13): callers drain.
- **set_files_wanted__2_queued** (:2510): `pub(crate) unsafe fn(this: *mut tr_torrent, files, n_files, wanted,
  is_bootstrapping)`; one body block (the two old blocks merged): `tr_torrent::unique_lock(this)` first (as upstream's
  `unique_lock()`), `files_wanted_.set__2`, `invalidate_size_when_done`, the queued FilesWantedChanged signal, then for
  `!is_bootstrapping` `set_dirty(true)` and `recheck_completeness_queued(this)`. Statement-scoped `(*this)` reborrows.
- **set_files_wanted** (:937): upstream's private overload (port `set_files_wanted__2(&mut self)`) folded into its public
  twin: `pub(crate) unsafe fn(this, files, n_files, wanted)`, one block: registration, queued call with `false`, BUG-86 gone
  check, `emit_pending_signals(this)` (the same calls, same order as the removed `__2`).
- **init_files_wanted(&mut self)** (:913): unchanged signature; one block calls the queued fn with `true` on
  `self as *mut` (the caller's provenance) and drains. Bootstrapping runs no recheck, so the dropped gone check could not fire.
- **set_files_wanted_queued(&mut self)** removed (its two callers call the raw queued fn).
- **rpcimpl.rs set_file_dls** (:966): `tor: *mut tr_torrent`; `get_file_indices(torrent_ref(tor), ..)`, one block for the
  queued call. `gated` (:1108) takes `&dyn Fn(*mut tr_torrent)` and passes `tor`; the priority and sequential-piece
  closures call `torrent_mut(t)` statement-scoped. Its by-id `alive()` check before the drain is unchanged.

## SAFETY reasoning
- SetFileDLs / set_file_dls: `tor` is live (tr_isTorrent, or the table pointer `apply` holds on the session thread) and
  unreferenced; the recheck's completeness callback may free it (BUG-86); nothing reads it after the call (`gated` looks it
  up by id before its drain). Closes the last S7a-review N1 path named for S7e (F9: SetFileDLs's protected `&mut`).
- set_files_wanted__2_queued: no `(*this)` reborrow is live at `recheck_completeness_queued`; the lock guard holds the
  session mutex only. The bootstrapping callers hold their `&mut self` across the call (N2), so the body uses their pointer,
  not a table lookup.

The uncalled `set_files_wanted` is a DC-02 candidate (OWNER, D-19050 S7e ruling).

## Goldens (appended to rw18_regress.rs; filter `rw19b`)
Hygiene (N8): own static counters per test; every completeness callback set in a closure is reset to None in the same
closure; every observer tag is dropped in the closure (G7e-d registers none: the torrent is freed); a removed torrent is only
looked up by id; each test has its own fixture session (`rw19_start`/`rw19_stop`). Torrent: `rw19b_s7_torrent(.., true)`
(TR_LEECH, file 0 holds the only bad piece). One session-thread closure each (one `unsafe` block), snapshot returned, asserts
on the test thread. Written and passing on the tip first (tip-form calls `&mut *t` / `(*t).set_files_wanted(..)`; at this
stage `t` / `tr_torrent::set_files_wanted(t, ..)`, Δ0).
| test | line | steps | expected |
|---|---|---|---|
| G7e-a `rw19b_set_file_dls_rechecks_inline_and_queues` | 2694 | observer, counting callback, `tr_torrentSetFileDLs(t, [0], false)`, then `emit_pending_signals` | (signals before drain, wanted(0), hits, signals after) = (0, false, 1, 1) |
| G7e-b `rw19b_init_files_wanted_bootstraps_and_emits` | 2750 | observer, counting callback, `set_dirty(false)`, `init_files_wanted([0], false)` | (wanted, dirty, hits, signals) = (false, false, 0, 1) |
| G7e-c `rw19b_set_files_wanted_rechecks_and_drains` | 2804 | observer, counting callback, `set_files_wanted([0], false)` | (wanted, hits, signals) = (false, 1, 1) |
| G7e-d `rw19b_set_files_wanted_callback_removes_torrent` | 2858 | removing callback, `set_files_wanted([0], false)` | (hits, gone) = (1, true) |
| G7e-e `rw19b_rpc_files_unwanted_rechecks_and_drains` | 2901 | observer, counting callback, rpc `torrent-set files-unwanted [0]` | (success, wanted, hits, signals) = (true, false, 1, 1) |

## Mutations and ASan (`ci-logs/A95-S7e-mutations.log`; Linux dev container; tip = 5adca589 + goldens, stage = this commit)
Every mutation killed on both trees (16/16 runs, rc 101 or ASan heap-use-after-free):
| M | mutation | killed by | snapshot under the mutation (tip = stage) |
|---|---|---|---|
| M7e-a | SetFileDLs passes `is_bootstrapping = true` | G7e-a | (0, false, 0, 1) |
| M7e-b | SetFileDLs drains itself | G7e-a | (1, false, 1, 1) |
| M7e-c | init_files_wanted passes `false` | G7e-b | (false, false, 1, 1) |
| M7e-d | init_files_wanted's drain removed | G7e-b | (false, false, 0, 0) |
| M7e-e | set_files_wanted's drain removed | G7e-c | (false, 1, 0) |
| M7e-f | set_files_wanted passes `true` | G7e-c, G7e-d | (false, 0, 1); (0, false) |
| M7e-g | rpcimpl set_file_dls passes `true` | G7e-e | (true, false, 0, 1) |
| MB86e | set_files_wanted's BUG-86 gone check removed (container ASan) | G7e-d | heap-use-after-free READ in emit_pending_signals <- set_files_wanted__2 (tip) / set_files_wanted (stage); freed by freeTorrent <- tr_torrentRemove <- the callback <- recheck_completeness_queued |
Container ASan (`scripts/asan.sh`'s flags, `target/s7scratch/asan1.sh`), no mutation: the five goldens + G24h rc 0, no
sanitizer output, on tip and stage. With the gtest-harness tests added (bug86_completeness, c37: the changed call lines) all
pass, no ASan error; LeakSanitizer reports only `shim::gtest::begin` (gtest.rs:640-642), 3 allocations per TEST_F test
(harness class, as in S7a-S7d).

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17 bug86 torrents bug01 rw10 rw20 c30 c40 rename announcer rpc rs06 rs07b magnet peer_msgs handshake bug72
queue files_wanted wanted` (the S7d set, which holds the design's filters, plus the task's `files_wanted wanted`):
- before (5adca589 + the five goldens): `test result: ok. 600 passed; 0 failed; 3 ignored; 0 measured; 1333 filtered out`
  (`ci-logs/A95-S7e-before.log`).
- after (this commit): `test result: ok. 600 passed; 0 failed; 3 ignored; 0 measured; 1333 filtered out` (`ci-logs/A95-S7e-after.log`). Sorted name lists: 603 -> 603, identical (the five goldens are in both).

## Checks
`cargo fmt --all --check` rc 0; `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1881 DEV rows, 295
WITHDRAWN, active 1586, findings 0`); line-check torrent.rs OK (2 sections, 4171 lines: every `//|` line kept; rpcimpl.rs
is a rewritten file with no line sections); `scripts/count-unsafe.sh` rc 0; `scripts/dev.sh cargo check --workspace --tests` rc 0, no warning. Output: `ci-logs/A95-S7e-checks.log`.

## Unsafe (scripts/count-unsafe.sh, 5adca589 -> this commit; tests = crates/*/src/tests/**)
- torrent.rs 190 -> 195: tr_torrentSetFileDLs `unsafe fn` + block +2; set_files_wanted `unsafe fn` + block +2;
  set_files_wanted__2_queued `unsafe fn` +1 and its two blocks merged into one -1 (0); init_files_wanted block +1.
  rpcimpl.rs 25 -> 26 (set_file_dls block).
- Production 1188 -> 1194: **+6 measured, +7 booked** (design E1: +7, m +6).
- Tests 742 -> 753 (+11): c37 6 -> 9, bug86 32 -> 33, torrents_test 22 -> 23 (the 5 call lines, design Δt +5);
  rw18_regress.rs 82 -> 88 (five golden closures + the G7e-d removing callback's block; G24h Δ0). TOTAL 1930 -> 1947
  (SAFETY 1987 -> 2004).

## Changed lines of existing tests (D-697), by pattern (line numbers of 5adca589)
Reason for all: tr_torrentSetFileDLs takes `*mut tr_torrent` (`pub unsafe fn`, form E1); same torrent, same call, same
thread; each changed call gets one `// SAFETY:` line above. No assertion changed; no test removed.
| pattern | files:lines | count |
|---|---|---|
| `tr_torrentSetFileDLs(torr_mut(t), ..);` -> SAFETY + `unsafe { tr_torrentSetFileDLs(t, ..) };` | c37_regress.rs:190, :194, :260 | 3 |
| `tr_torrentSetFileDLs(torr_mut(tor), &[0], false);` -> SAFETY + `unsafe { tr_torrentSetFileDLs(tor, &[0], false) };`; its two comment lines (:182-183, the old "`&mut` live across the callback ... a rest" note, now untrue) replaced by the SAFETY line | bug86_regress.rs:182-184 | 1 |
| `tr_torrentSetFileDLs(&mut orphan, &[], false);` -> SAFETY + `unsafe { tr_torrentSetFileDLs(&mut *orphan as *mut tr_torrent, &[], false) };` (the S7d Start/StartNow orphan form) | torrents_test.rs:259 | 1 |
| S7a golden G24h: `crate::torrent::tr_torrentSetFileDLs(&mut *t, ..)` -> `(t, ..)` inside its closure's block (design sec. 5: Δ0) | rw18_regress.rs:2334 | 1 |
Total: 5 call lines with +1 unsafe each (design Δt +5) + 1 golden line (Δ0). c37_regress.rs:181 (`do_idle_work`) not touched.
Review F1 (A95): the SAFETY line of init_files_wanted (torrent.rs) corrected (the drain re-resolves the torrent through the session table while the caller's protected `&mut self` is live; callers torrent_ctor.rs:699/701, resume.rs:236/237; same as base); rest recorded in DEVIATIONS.md torrent.590 S7e row, home RW-19b S8 (wave 3). Comment only, no code change.
