# UNS-07 rest: fixer note (A88, fixer 88-F3, D-9471)

Spec: `UNS-07-plan-review.md` (verdict FIX), sec. 2 A-D. Base 20f7f9e2 (+ review cherry-pick e9fc8031). Commits:
A f55d8f4d (torrent.rs, uns07r goldens, tests/mod.rs one line) + 5d8121b1 (SAFETY comment of one golden block),
B 0254e1e8 (rpcimpl.rs), C records (this file, UNS-07-plan.md, PLAN-units-unsafe.md, DECISIONS.md).

## Sites (commit A, 18 of 19 spec sites; the 19th is commit B (rpcimpl.rs); line numbers and this count are at 20f7f9e2, each checked: no `&mut tr_session` and no `&mut` of the touched field live; no call needs `&mut`)
init helpers (`&mut self`, shared reads only): :4873 `tr_sessionIsIncompleteDirEnabled`, :4885 `top_bandwidth_` (`bandwidth__2` is `&self`),
:4913 `sequential_download` (two-phase borrow of `&mut self`, `bool`), :4937 `torrentDir`, :4958 :4963 `speed_limit`, :4976 `desiredRatio`,
:4988 `idleLimitMinutes` (BUG-12 clamp and tag kept), :5022 `mayWriteConfigDir`. Others: :3910 :3913 `callScriptIfEnabled`, :4156
`torrentShouldQueue`, :5595 x2 `IsStalled`, :6812 `set_bandwidth_group` (`let session` kept for `getBandwidthGroup(&mut self)` in the
else branch), `stop_now` :4466 (`tor` reborrow ends before `verify_remove`), lookups :2003 :2879 `torrents__2()`.
Removed: the now-unused `let session` in `callScriptIfEnabled` and `init_load_resume_`, and the SAFETY comments of the removed blocks.
Skipped: :4878 `incompleteDir()` (review: E0502 against `self.incomplete_dir_` assignment; a clone changes the copy shape).
Commit B: `Box::from_raw` rpcimpl.rs:1248 -> closure captures `Some(ManuallyDrop::new(idle_data))`, user data `null_mut()`,
`torrentRenamePathDone` takes `Box<Pending>`. Torrent gone before the task: callback never runs, reply leaked as before.

## Unsafe (scripts/count-unsafe.sh; base 1229 production / 607 tests)
| file | before | after | note |
|---|---|---|---|
| torrent.rs | 196 | 178 | -18 count-unsafe; booked: moved into the funnel (0 counted, D-685; D-6511 counted its 20 as removals) |
| rpcimpl.rs | 27 | 26 | -1 real |
| tests/uns07r_regress.rs | 0 | 9 | new goldens |
Production 1229 -> 1210, tests 607 -> 616, total 1836 -> 1826. Offenders list empty.

## Tests (Linux dev container, scripts/dev.sh)
`cargo test -p libtransmission --lib -- rw19_ filters torrent session rpc rpcimpl resume torrents move rw15 rw18 rw27 bug86`:
before (20f7f9e2): 285 passed, 0 failed, 2 ignored; after commit A: 289 passed, 0 failed, 2 ignored; the sorted name lists differ
only by the 4 new `uns07r_*` tests. The 4 goldens also passed on the base before the change (`uns07r`: 4 passed).
After commit B: `-- idAsync tagAsyncLegacy NotificationAsync rename uns07r rpc`: 69 passed, 0 failed (RpcTest_idAsync,
tagAsyncLegacy, NotificationAsync ok; rename_test and c30_tor_regress included). fmt check rc 0, devcheck rc 0, line-check
torrent.rs OK (rpcimpl.rs is a rewritten file, no upstream line markers).

## D-697: changed lines of existing tests
None. One line added to tests/mod.rs (`pub mod uns07r_regress;`); no existing test line changed, no test removed.

## Review L2: queue golden timing
`uns07r_set_queue_position_marks_other_torrent_changed` no longer sleeps a fixed 2100 ms before reading the cached
`tr_time()`: it polls (20 ms step, the file's 30 s `WAIT` deadline) until the second torrent is quiet since
`tr_time() - 1`, so a lagging clock cache cannot flake it under load. New test file of this cell: no D-697 listing.
