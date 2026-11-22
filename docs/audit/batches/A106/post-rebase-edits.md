# A106 edits to pre-cell test files after the rebase onto the test cell (for OWNER approval before any edit)

Prepared by worker 110-PL. Base: A106-RB 6c0331fe7 (cell branch on C100 4d2fb2ff). Test cell: refs/heads/B103-r111 at 2a2ed99a7 (also on 4d2fb2ff, still moving; re-run the overlap commands at rebase time).
Line numbers are file:line at A106-RB 6c0331fe7 (old side of the patch hunks; `git apply --check -v` of all four patches passes at this head, only dht_test.rs hunk 3 applies with offset 22, so its line is 1572, not the 1550 in the patch header).
Overlap method: `git diff --stat 4d2fb2ff refs/heads/B103-r111 -- <file>` and `git diff -U0 4d2fb2ff refs/heads/B103-r111 -- <file>`, one command per file. B103-r111 changes 16 files under tests/ (modified only, no new test module, so tests/mod.rs is unchanged by it today; lib.rs, gen_mods.py, ci-inner.sh also unchanged).

## A. Locked call lines (patch files, 50 hunks in 13 files, plus 2 comment lines in 2 files)

Assertion lines: none of the 50 hunks changes an assertion line (checked: every old/new line is a call, signature, derive, binding, field type or closer line; the closer/reindent lines in bug83_regress.rs 68, 145, 147 and the re-wrapped body lines 97-98 only move with the call). Two points for the OWNER, not assertions: HK-46 hunk 3 (test_fixtures.rs:751) sits directly after the unchanged `EXPECT_NE!` line 750 and outside the D-19065 range 725-739 (see A4); the rw31d comments are comment text only.

### A1. BUG-95-locked-lines.patch (31 hunks, 7 files). Grant: D-19061 (c), BUG-95 call lines. Rule: `Box::new(` -> `crate::tests::bug95_regress::local_callback(` (non-Send captures) or trait signature `Box<dyn FnMut()>` -> `Box<dyn FnMut() + Send>`.

| # | file:line | old -> new | B103-r111 same file / same lines |
|---|---|---|---|
| 1 | announcer_udp_test.rs:800 | `set_callback(Box::new(move \|\| {` -> `set_callback(crate::tests::bug95_regress::local_callback(move \|\| {` | file changed (84 lines: +7 insert at 343, 14 two-line folds from 860 on); line 800 not overlapped, shifts to about 807 |
| 2 | bug83_regress.rs:54-58 | five-line chain `slot.clone()/.borrow_mut()/.as_mut()/.unwrap()/.set_callback(Box::new(move \|\| {` -> `slot.clone().borrow_mut().as_mut().unwrap().set_callback(` + `crate::tests::bug95_regress::local_callback(move \|\| {` (rustfmt shape) | file not changed |
| 3 | bug83_regress.rs:68 | `}));` -> `}),` + `);` | not changed |
| 4 | bug83_regress.rs:96-99 | `timer.as_mut().unwrap().set_callback(Box::new(move \|\| {` ... `}));` -> chain split over 4 lines with `local_callback(move \|\| {`, body unchanged | not changed |
| 5 | bug83_regress.rs:130-134 | chain `timer/.borrow_mut()/.as_mut()/.unwrap()/.set_callback(Box::new(move \|\| {` -> `timer.borrow_mut().as_mut().unwrap().set_callback(` + `local_callback(move \|\| {` | not changed |
| 6 | bug83_regress.rs:140-143 | chain `t.borrow_mut()/.as_mut()/.unwrap()/.set_callback(Box::new(move \|\| {` -> `t.borrow_mut().as_mut().unwrap().set_callback(` + `local_callback(move \|\| {` | not changed |
| 7 | bug83_regress.rs:145 | `}));` -> `}),` + `);` (inner closer) | not changed |
| 8 | bug83_regress.rs:147 | `}));` -> `}),` + `);` (outer closer) | not changed |
| 9 | dht_test.rs:634 | `pub fn set_callback(&mut self, callback: Box<dyn FnMut()>) {` -> `... Box<dyn FnMut() + Send>) {` (DhtTest__MockTimer inherent) | not changed |
| 10 | dht_test.rs:704 | `fn set_callback(&mut self, callback: Box<dyn FnMut()>) {` -> `+ Send` (impl Timer, MockTimer) | not changed |
| 11 | dht_test.rs:1572 (patch header says 1550) | same signature change on `DhtTest__Bug96Timer` | not changed |
| 12 | handshake_test.rs:1292 | `fn set_callback(&mut self, callback: Box<dyn FnMut()>) { ... }` -> `Box<dyn FnMut() + Send>` (Rw12ManualTimer) | not changed |
| 13 | ip_cache_test.rs:124 | signature `Box<dyn FnMut()>` -> `Box<dyn FnMut() + Send>` | not changed |
| 14 | port02c_timer_regress.rs:98 (insert, 5 new lines before old 98) | `new_timer` body becomes `local_callback(cb)`; new fn `new_timer_send(maker, cb: impl FnMut() + Send + 'static)` keeps `Box::new(cb)` | not changed |
| 15 | port02c_timer_regress.rs:442 | `new_timer(&mut maker, move \|\| {` -> `new_timer_send(&mut maker, move \|\| {` (cross-thread deleter test, atomics only) | not changed |
| 16-22 | timer_test.rs:185, 220, 255, 305, 358, 473, 547 | `timer.as_mut().unwrap().set_callback(Box::new(callback));` -> `...set_callback(crate::tests::bug95_regress::local_callback(callback));` | see OVERLAP below |
| 23 | timer_test.rs:413 | `timer.borrow_mut().as_mut().unwrap().set_callback(Box::new(callback));` -> `local_callback(callback)` | see OVERLAP below |
| 24-25 | timer_test.rs:597, 650 | same as 16-22 | see OVERLAP below |
| 26 | timer_test.rs:710 | `timer.borrow_mut().set_callback(Box::new(move \|\| {` -> `...set_callback(crate::tests::bug95_regress::local_callback(move \|\| {` | after B103 hunks, shifts only |
| 27 | timer_test.rs:727 | `timer.as_mut().unwrap().set_callback(Box::new(move \|\| {` -> `local_callback(move \|\| {` | shifts only |
| 28 | timer_test.rs:753 | `t.set_callback(Box::new(move \|\| log.borrow_mut().push(name)));` -> `t.set_callback(...local_callback(move \|\| log.borrow_mut().push(name)));` | shifts only |
| 29 | timer_test.rs:856 | `a.borrow_mut().set_callback(Box::new(move \|\| {` -> `local_callback(move \|\| {` | shifts only |
| 30 | timer_test.rs:891 | same as 29 | shifts only |
| 31 | timer_test.rs:1026 | `t.borrow_mut().set_callback(Box::new(move \|\| {` -> `local_callback(move \|\| {` | shifts only |

(Hunks 16-25 are 10 hunks in timer_test.rs: 185, 220, 255, 305, 358, 413, 473, 547, 597, 650. Together with 26-31 that is the 16 sites of BUG-95-locked-lines.md.)

OVERLAP, timer_test.rs (the one real conflict). B103-r111 changed timer_test.rs (57 lines: +8 at 43 `TimerTest::counting_callback`, and in 7 tests, at 295, 348, 403, 463, 537, 587, 640, the `let n_calls` line and the 4 lines `let n_calls__p = ...; let callback = move || {...};` at 300-303, 353-356, 408-411, 468-471, 542-545, 592-595, 645-648 are folded into `let (n_calls, callback) = TimerTest::counting_callback();` plus a `// [folded: ...]` line). Our hunks at 305, 358, 413, 473, 547, 597, 650 (7 of the 10 `set_callback(Box::new(callback))` hunks) lie within 3 lines of those deletions, so their context no longer matches: the patch will not apply there (git apply fails on the file, the rest of timer_test.rs hunks would shift by +8 then -3 per fold, net -13). The intended edit is unchanged: on the line `...set_callback(Box::new(callback));` change `Box::new(` to `crate::tests::bug95_regress::local_callback(`. `callback` after the fold is `impl FnMut() + 'static` (an `Rc<Cell>` capture, not Send), so `local_callback` is still required. Plan: locate by `grep -n 'set_callback(Box::new(callback))' timer_test.rs` after the rebase and apply the 10 edits by hand (or regenerate the timer_test.rs part of the patch against the rebased head).
Same file, other lines: announcer_udp_test.rs (A1 #1 only shifts; B103 changes its lines 343, 860-2452, none near 797-803), bug40_regress.rs (see A2: B103 lines 172-184, ours 13, 56, 95: no overlap).

### A2. S4-locked-lines.patch (15 hunks, 4 files). Grant: D-19062 (S4 setup lines, ~22 per the task; the patch has 22 old lines, 17 of them in hunks 1-11 and 13 are setup/call lines) with D-19063 context (tr_web::create takes the owned `Box<dyn Mediator + Send + Sync>`, S4-locked-lines.txt). Format: `let mut mediator = X; ... create(&mut mediator)` -> `let mediator = X; ... create(Box::new(mediator))`.

| # | file:line | old -> new | B103-r111 |
|---|---|---|---|
| 1 | bug40_regress.rs:13-14 | `let mut mediator = M;` / `let mut web = tr_web::create(&mut mediator);` -> `let mediator = M;` / `let mut web = tr_web::create(Box::new(mediator));` | file changed (6+/4-, lines 172-184 only); no overlap |
| 2 | bug40_regress.rs:56-57 | same | same file, no overlap |
| 3 | bug40_regress.rs:95-96 | same | same file, no overlap |
| 4 | bug54_regress.rs:27-28 | same | file not changed |
| 5 | uns06b_regress.rs:140-141 | `let mut web: Box<tr_web> = tr_web::create(&mut mediator);` -> `... create(Box::new(mediator));`, `let mut mediator` -> `let mediator` | not changed |
| 6 | web_test.rs:128 | `let mut mediator = tr_web__Mediator__Default; // [gap: ...]` -> `let mediator = ...` | not changed |
| 7 | web_test.rs:135 | `let mut web = tr_web::create(&mut mediator);` -> `create(Box::new(mediator))` | not changed |
| 8 | web_test.rs:155 | as 6 | not changed |
| 9 | web_test.rs:162 | as 7 | not changed |
| 10 | web_test.rs:184 | as 6 | not changed |
| 11 | web_test.rs:187 | as 7 | not changed |
| 12 | web_test.rs:204 (insert) | new line `#[derive(Clone, Copy)]` above `pub struct tr_web__Mediator__Default;` | not changed |
| 13 | web_test.rs:221-222 | `fn rw09_create(m: &mut dyn tr_web__Mediator) -> Box<tr_web> {` / `tr_web::create(m)` -> `fn rw09_create(m: &mut Med) -> Box<tr_web> {` / `tr_web::create(Box::new(m.clone()))` | not changed |
| 14 | web_test.rs:228 | `#[derive(Default)]` -> `#[derive(Clone, Default)]` (struct Med) | not changed |
| 15 | web_test.rs:233-236 | `clamp_calls: AtomicUsize`, `proxy_threads/clamp_threads/run_threads: Mutex<Vec<ThreadId>>` -> `Arc<AtomicUsize>`, `Arc<Mutex<Vec<ThreadId>>>` | not changed |

Note: web_test.rs hunk 13 changes the parameter type of a test helper (`rw09_create`) and hunks 14-15 change fields of the test double `Med` (shared state behind `Arc` so the clone given to `create` still records); no assertion line changes, but these are not pure call lines. The grant text D-19062 said "setup lines", so the OWNER should confirm 12-15 are inside it. bug99_web_fetch lines 41/45 were committed directly in S45b (S4-locked-lines.txt), not in this patch.

### A3. RW-19d-locked-lines.patch (1 hunk, 1 file). Grant: D-19062 Q2 (session_test.rs:985 only; :383 is not needed under the +6 form; the D-19062 mention of :383 is therefore dropped), D-647.

| # | file:line | old -> new | B103-r111 |
|---|---|---|---|
| 1 | session_test.rs:985 | `unsafe { (*session).getBandwidthGroup(b"p6group").set_limits(&limits); }` -> `unsafe { tr_session::getBandwidthGroup(session, b"p6group").set_limits(&limits); }` | file not changed; the `// SAFETY:` line above stays |

### A4. HK-46-locked-lines.patch (3 hunks, 1 file). Grant: D-19065 (HK-46, test_fixtures.rs:725-739, D-647). Form B: hold the fixture mutex only around the snapshot.

| # | file:line | old -> new | B103-r111 |
|---|---|---|---|
| 1 | test_fixtures.rs:725 | `let verified_lock = verify_lock(&notifier);` -> comment line `// [deviation: test_fixtures.019] HK-46: the lock covers only the snapshot; it is released before tr_torrentNew (...) and taken again before the wait` | file changed (24+/9-, hunks at 871-891 and 1264); no overlap with 725-751 |
| 2 | test_fixtures.rs:727 | `let n_previously_verified: usize = verified_lock.len();` -> `let n_previously_verified: usize = verify_lock(&notifier).len();` | same file, no overlap |
| 3 | test_fixtures.rs:751 (insert after old 750) | new line `let verified_lock = verify_lock(&notifier);` before the `verified_cv_.wait_for` `//|` line | same file, no overlap (B103 starts at 871) |

Flag: hunk 3 is at :751, outside the granted range 725-739, and sits right after the unchanged assertion line `EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);` (:750, not edited). It is the matching re-take of the lock (the PLAN text for HK-46 says "taken again before the wait"); the OWNER should confirm the grant covers :751 (or widen it to 725-751). It also needs a DEV row `test_fixtures.019` (the patch names it).

### A5. Comment grant from BUG-112-post-rebase.md (2 lines, 2 files; comment text only)

| # | file:line | old -> new | B103-r111 |
|---|---|---|---|
| 1 | rw31d_access.rs:80 | `// the web dir is read once, in tr_rpc_server::new, so the variable is held only around the start` -> `... in tr_rpc_server::new_unstarted, ...` | file not changed |
| 2 | rw31d_web_listener.rs:79 | ``/// Starts a session with the fixture web directory (`CLUTCH_HOME` is read once, in tr_rpc_server::new).`` -> `... tr_rpc_server::new_unstarted).` | file not changed |

Grant: the comment-only grant named in the task (D-11604-ish; I could not find that number in the records); BUG-112-post-rebase.md itself cites no D number (rpc_server.rs:2638 is the new_unstarted site).

Section A totals: 31 + 15 + 1 + 3 = 50 patch hunks in 7 + 4 + 1 + 1 = 13 files (13 distinct: announcer_udp_test, bug83_regress, dht_test, handshake_test, ip_cache_test, port02c_timer_regress, timer_test, bug40_regress, bug54_regress, uns06b_regress, web_test, session_test, test_fixtures), plus 2 comment lines in 2 files; 15 files in all. Overlap with B103-r111: timer_test.rs (7 of 10 set_callback hunks conflict by context, A1), line shifts in announcer_udp_test.rs and timer_test.rs; bug40_regress.rs and test_fixtures.rs are changed by B103 in other lines (no conflict).

## B. RS-01 test-file hits (D-19061 (a)); 32 hits in 4 files, from RS-01-pass2-hits.txt (scan at 15212a09 with the pass-2 lint switch `#![warn(unsafe_op_in_unsafe_fn)]` in lib.rs, RS-01-lintflip-pass2.patch; no build run for this list)

| file | hits | lines (RS-01-pass2-hits.txt) | planned form |
|---|---|---|---|
| rw31f_migrated.rs | 23 | 139, 167, 266, 430, 439, 448, 679, 774, 861, 984, 985, 996, 1119, 1122, 1295, 1301, 1529, 1530, 1550, 1557, 1563, 1564, 1580 (callbacks `unsafe extern "C" fn basic_read_cb` etc.) | one file-level inner attribute at the top of the file, before the first item: `#![allow(unsafe_op_in_unsafe_fn)] // reason: D-697 migrated C test bodies, unsafe extern "C" callback bodies kept 1:1` (the rustc lint level; `reason =` form if the toolchain accepts it); no body is touched |
| dht_test.rs | 4 | 1593 (call_back), 1610, 1612 (periodic), 1621 (search) | per-site `unsafe { }` lint blocks inside the four bodies, each with its own `// SAFETY:` line (the `Bug96Timer`/dht callback shims; line numbers shift by 22 vs the BUG-95 patch order and by the A1 hunks 9-11, which add 0 lines) |
| rw31f_ev_loop_unit.rs | 3 | 87 (on_ctx), 767 (on_race), 1043 (on_block) | per-site lint blocks (each `unsafe extern "C" fn` body wrapped, one `// SAFETY:` line each); our own new test file, so blocks are allowed |
| rw31f_loop_cases.rs | 2 | 110 (on_ctx), 430 (on_timer) | per-site lint blocks as above; our own new test file |

The OWNER's stated form: rw31f_migrated one file-level allow citing D-697, dht_test and our own test files lint blocks. The scan lists no hit in any other of our new test files (bug95..bug112_regress etc.: 0 hits). Booking: lint blocks (blocks added only because `unsafe_op_in_unsafe_fn` warns) are booked apart from the unsafe count under D-685 (as for the production blocks in RS-01); the file-level allow adds no block. B103-r111 does not change any of these four files (`git diff --stat` empty for dht_test.rs, rw31f_migrated.rs, rw31f_ev_loop_unit.rs, rw31f_loop_cases.rs). The scan was at 15212a09, so re-run `cargo check --workspace --all-targets` after the rebase to confirm the 32 are still the whole set (dht_test.rs hits shift by none: the BUG-95 hunks 9-11 change no line count). Rest after these edits: flip `unsafe_op_in_unsafe_fn` from warn to deny at the lib.rs root (RS-01 PLAN, "lint switches that the test-file fix unblocks").

## C. HK-39 (gen_mods drift)

- `python3 -I tools/gen-mods/gen_mods.py --check` exits 1: "out of date: crates/libtransmission/src/lib.rs" and "out of date: crates/libtransmission/src/tests/mod.rs" (modules: 103, test modules: 192; RB1-gen-mods.log, I6/I7-gen-mods.log).
- Regeneration step (after the rebase, and after sections A and B are applied): `python3 -I tools/gen-mods/gen_mods.py` rewrites exactly two files: crates/libtransmission/src/lib.rs (header, ATTRS block, `pub mod` lines, stubs, `mod tests;`) and crates/libtransmission/src/tests/mod.rs (`pub mod` lines for every .rs in tests/ in LEDGER.csv order, then the test_fixtures stub). Then `--check` must exit 0 and `cargo fmt --all --check` must pass on both.
- tests/mod.rs is touched by both cells: A106 appended `pub mod` lines by hand (192 test modules in A106-RB, e.g. bug95_regress:419, bug99_regress:423); B103-r111 changes no test module list today (`git diff --stat` on tests/mod.rs and lib.rs: empty; no added test file, 16 modified), but it is "still moving": re-check at rebase time. If B103 adds a module, regenerate instead of merging by hand (the file is `@generated`; on a conflict take either side and run gen_mods.py).
- ci.sh line: scripts/ci.sh only `exec`s `scripts/dev.sh bash /w/scripts/ci-inner.sh`, the steps are in scripts/ci-inner.sh (not changed by B103-r111). The pre-check step goes into ci-inner.sh before step [a] (line 15 `step "[a] cargo fmt --all --check"`): `step "[0] gen_mods check"` and `python3 -I tools/gen-mods/gen_mods.py --check`. OWNER decision: HK-39 says "scripts/ci.sh"; the line must live in scripts/ci-inner.sh (scripts/ci.sh is a launcher), unless the OWNER wants it in ci.sh before the `exec` (host-side python3, no container).
- Self-test (HK-39 text): a new file under scripts/tests/ (fixture current passes, stale line fails); new file, no conflict.
- Also owed with the regeneration: the RS-01 pass-2 gen_mods.py ATTRS change (already in A106-RB) is what makes lib.rs stale; the regenerated lib.rs must keep the pass-2 attribute lines (`#![warn(unsafe_op_in_unsafe_fn)]`, no `unused_must_use` allow).
