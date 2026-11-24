# A106 edits to pre-cell test files after the rebase onto the test cell (for OWNER approval before any edit)

Prepared by worker 110-PL; re-derived after the rebase by worker 110-RB2. Rebased: A106-RB (was 6b9c98b4a on 4d2fb2ff) onto the test cell's gated candidate 00537e42c (B103-r111 = 4d2fb2ff + RS-17, HK-35, HK-36, HK-37, HK-45). All line numbers below are file:line at the rebased A106-RB head (the commit that carries this file's change; code files are untouched by it).
OWNER rulings applied (a110-notes.txt, "OWNER: edit list approved in principle"): Q1 grant extended to test_fixtures.rs:751 (EXPECT_NE :750 untouched); Q2 web_test.rs hunks 12-15 granted as S4 helper setup, the S4 reviewer confirms in 2 lines each web test exercises the same path with an owned mediator; B as listed plus a token-diff proof for the wrapper blocks plus a dated RS-01 line at the "never change" marking of the two rw31f goldens; C in ci-inner.sh before [a] plus the self-test; timer_test.rs hunks applied by hand, with the diff of the resulting hunks against the patch as proof. Re-derived list goes into a D-line before any edit.
Apply status at the rebased head (`git apply --check`, one command per patch): S4-locked-lines.patch clean; RW-19d-locked-lines.patch clean; HK-46-locked-lines.patch clean; BUG-95-locked-lines.patch FAILS only in timer_test.rs (first failure at :302, hunk 19; the other six files of it apply). Offsets: dht_test.rs hunk 3 at 1572 (patch header 1550).
Overlap method (rebase time): `git diff --stat 4d2fb2ff 00537e42c -- crates/` lists 17 files; the ones that matter here are announcer_udp_test.rs (84), bug40_regress.rs (10), test_fixtures.rs (33), timer_test.rs (57). tests/mod.rs, lib.rs, gen_mods.py, ci-inner.sh, dht_test.rs, rw31d_access.rs, rw31d_web_listener.rs, rw31f_* are not changed by the test cell. Rebase conflicts were only in the record files (DECISIONS.md, DEVIATIONS.md, PLAN-units-hk.md; both sides kept, no duplicate D- ids; DEV test_fixtures.017 kept as the test cell has it, line 980).

## A. Locked call lines (patch files, 50 hunks in 13 files, plus 2 comment lines in 2 files)

Assertion lines: none of the 50 hunks changes an assertion line (checked: every old/new line is a call, signature, derive, binding, field type or closer line; the closer/reindent lines in bug83_regress.rs 68, 145, 147 and the re-wrapped body lines 97-98 only move with the call). Two points for the OWNER, not assertions: HK-46 hunk 3 (test_fixtures.rs:751) sits directly after the unchanged `EXPECT_NE!` line 750 and outside the D-19065 range 725-739 (see A4); the rw31d comments are comment text only.

### A1. BUG-95-locked-lines.patch (31 hunks, 7 files). Grant: D-19061 (c), BUG-95 call lines. Rule: `Box::new(` -> `crate::tests::bug95_regress::local_callback(` (non-Send captures) or trait signature `Box<dyn FnMut()>` -> `Box<dyn FnMut() + Send>`.

| # | file:line | old -> new | B103-r111 same file / same lines |
|---|---|---|---|
| 1 | announcer_udp_test.rs:807 (was 800) | `set_callback(Box::new(move \|\| {` -> `set_callback(crate::tests::bug95_regress::local_callback(move \|\| {` | file changed (84 lines: +7 insert at 343, 14 two-line folds from 860 on); no overlap; line is now 807 (checked) |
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
| 16-22 | timer_test.rs:193, 228, 263, 310, 360, 469, 540 (were 185, 220, 255, 305, 358, 473, 547) | `timer.as_mut().unwrap().set_callback(Box::new(callback));` -> `...set_callback(crate::tests::bug95_regress::local_callback(callback));` | see OVERLAP below |
| 23 | timer_test.rs:412 (was 413) | `timer.borrow_mut().as_mut().unwrap().set_callback(Box::new(callback));` -> `local_callback(callback)` | see OVERLAP below |
| 24-25 | timer_test.rs:587, 637 (were 597, 650) | same as 16-22 | see OVERLAP below |
| 26 | timer_test.rs:697 (was 710) | `timer.borrow_mut().set_callback(Box::new(move \|\| {` -> `...set_callback(crate::tests::bug95_regress::local_callback(move \|\| {` | after B103 hunks, shifts only |
| 27 | timer_test.rs:714 (was 727) | `timer.as_mut().unwrap().set_callback(Box::new(move \|\| {` -> `local_callback(move \|\| {` | shifts only |
| 28 | timer_test.rs:740 (was 753) | `t.set_callback(Box::new(move \|\| log.borrow_mut().push(name)));` -> `t.set_callback(...local_callback(move \|\| log.borrow_mut().push(name)));` | shifts only |
| 29 | timer_test.rs:843 (was 856) | `a.borrow_mut().set_callback(Box::new(move \|\| {` -> `local_callback(move \|\| {` | shifts only |
| 30 | timer_test.rs:878 (was 891) | same as 29 | shifts only |
| 31 | timer_test.rs:1013 (was 1026) | `t.borrow_mut().set_callback(Box::new(move \|\| {` -> `local_callback(move \|\| {` | shifts only |

(Hunks 16-25 are 10 hunks in timer_test.rs: now 193, 228, 263, 310, 360, 412, 469, 540, 587, 637. Together with 26-31 that is the 16 sites of BUG-95-locked-lines.md.)

OVERLAP, timer_test.rs (the one real conflict; OWNER ruling: hand application, then the diff of the resulting hunks against the patch as proof; confirmed at the rebased head, `git apply --check` fails at timer_test.rs:302). Procedure: replace `Box::new(` by `crate::tests::bug95_regress::local_callback(` on the 10 `set_callback(Box::new(callback))` lines listed above and on lines 697, 714, 740, 843, 878, 1013 (the last 6 apply by patch if the file is split, but are done in the same hand pass); proof = `git diff` of timer_test.rs after the edit compared hunk by hunk with the timer_test.rs hunks of BUG-95-locked-lines.patch (same old/new text per line, only line numbers differ). The other `set_callback(Box::new(` lines of the file (679, 961, 988, 1033, 1036, 1078, 1083) are not in the patch and stay. Original analysis: B103-r111 changed timer_test.rs (57 lines: +8 at 43 `TimerTest::counting_callback`, and in 7 tests, at 295, 348, 403, 463, 537, 587, 640, the `let n_calls` line and the 4 lines `let n_calls__p = ...; let callback = move || {...};` at 300-303, 353-356, 408-411, 468-471, 542-545, 592-595, 645-648 are folded into `let (n_calls, callback) = TimerTest::counting_callback();` plus a `// [folded: ...]` line). Our hunks at 305, 358, 413, 473, 547, 597, 650 (7 of the 10 `set_callback(Box::new(callback))` hunks) lie within 3 lines of those deletions, so their context no longer matches: the patch will not apply there (git apply fails on the file, the rest of timer_test.rs hunks would shift by +8 then -3 per fold, net -13). The intended edit is unchanged: on the line `...set_callback(Box::new(callback));` change `Box::new(` to `crate::tests::bug95_regress::local_callback(`. `callback` after the fold is `impl FnMut() + 'static` (an `Rc<Cell>` capture, not Send), so `local_callback` is still required. Plan: locate by `grep -n 'set_callback(Box::new(callback))' timer_test.rs` after the rebase and apply the 10 edits by hand (or regenerate the timer_test.rs part of the patch against the rebased head).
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

Note: web_test.rs hunk 13 changes the parameter type of a test helper (`rw09_create`) and hunks 14-15 change fields of the test double `Med` (shared state behind `Arc` so the clone given to `create` still records); no assertion line changes, but these are not pure call lines. OWNER ruling: hunks 12-15 are granted as S4 helper setup; the S4 reviewer confirms in 2 lines each web test (hunks 6-11 and the rw09 tests using `rw09_create`) exercises the same path with an owned mediator. Lines at the rebased head unchanged (web_test.rs 128, 135, 155, 162, 184, 187, 204, 221-222, 228, 233-236; bug40_regress.rs 13-14, 56-57, 95-96 unchanged by the test cell's hunks at 172-184; bug54_regress.rs 27-28; uns06b_regress.rs 140-141). bug99_web_fetch lines 41/45 were committed directly in S45b (S4-locked-lines.txt), not in this patch.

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

Hunk 3 at :751 sits right after the unchanged assertion line `EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);` (:750, not edited). OWNER ruling: the grant is extended to :751. Lines 725, 727, 750, 751 are unchanged by the test cell (its hunks in this file are at 871-891 and 1264; the same-shaped second function at 982/985 is not in the patch). DEV row `test_fixtures.019` is already in DEVIATIONS.md (committed in the rebase, cites 725-727, 751); devcheck reports it as "no anchor" (c-anchor 1) until the patch lands the `[deviation: test_fixtures.019]` comment, which is the only devcheck finding at this head.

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
| dht_test.rs | 4 | now 1615 (call_back), 1632, 1634 (periodic), 1643 (search); scan lines 1593, 1610, 1612, 1621 +22 (A106 commits added deviation lines, not the test cell) | per-site `unsafe { }` lint blocks inside the four bodies, each with its own `// SAFETY:` line (the `Bug96Timer`/dht callback shims; line numbers shift by 22 vs the BUG-95 patch order and by the A1 hunks 9-11, which add 0 lines) |
| rw31f_ev_loop_unit.rs | 3 | now 87 (on_ctx), 876 (on_race), 1169 (on_block) (scan: 87, 767, 1043; the file grew by A106 commits) | per-site lint blocks (each `unsafe extern "C" fn` body wrapped, one `// SAFETY:` line each); our own new test file, so blocks are allowed |
| rw31f_loop_cases.rs | 2 | now 138 (on_ctx), 462 (on_timer) (scan: 110, 430) | per-site lint blocks as above; our own new test file |

Rebase note: rw31f_migrated.rs lines are unchanged (23 hits as listed). The hit lines of the three other files moved with A106's own commits, not with the test cell; the scan itself is stale for them, so the `cargo check --workspace --all-targets` re-run after the rebase (needs a heavy slot, not done here) is what fixes the final set. OWNER additions to B: a token-diff proof for the wrapper blocks (the tokens outside the added `unsafe { }` and SAFETY lines are identical before and after), and a dated RS-01 line at the "never change" marking of the two rw31f goldens (rw31f_migrated.rs and the golden marking in the rw31f records) recording the file-level allow.
The OWNER's stated form: rw31f_migrated one file-level allow citing D-697, dht_test and our own test files lint blocks. The scan lists no hit in any other of our new test files (bug95..bug112_regress etc.: 0 hits). Booking: lint blocks (blocks added only because `unsafe_op_in_unsafe_fn` warns) are booked apart from the unsafe count under D-685 (as for the production blocks in RS-01); the file-level allow adds no block. B103-r111 does not change any of these four files (`git diff --stat` empty for dht_test.rs, rw31f_migrated.rs, rw31f_ev_loop_unit.rs, rw31f_loop_cases.rs). The scan was at 15212a09, so re-run `cargo check --workspace --all-targets` after the rebase to confirm the 32 are still the whole set (dht_test.rs hits shift by none: the BUG-95 hunks 9-11 change no line count). Rest after these edits: flip `unsafe_op_in_unsafe_fn` from warn to deny at the lib.rs root (RS-01 PLAN, "lint switches that the test-file fix unblocks").

## C. HK-39 (gen_mods drift)

Rebased head check: `gen_mods.py --check` still exits 1 (lib.rs and tests/mod.rs out of date; 103 modules, 192 test modules); the test cell added no test module, so tests/mod.rs has no conflict and the list is unchanged. hk46_regress.rs was added by the rebased HK-46 commit; check that tests/mod.rs lists it (regeneration covers it). scripts/ci-inner.sh is unchanged by the test cell: `step "[a] cargo fmt --all --check"` is still line 15. OWNER ruling: the step goes into ci-inner.sh before [a], plus the scripts/tests/ self-test.

- `python3 -I tools/gen-mods/gen_mods.py --check` exits 1: "out of date: crates/libtransmission/src/lib.rs" and "out of date: crates/libtransmission/src/tests/mod.rs" (modules: 103, test modules: 192; RB1-gen-mods.log, I6/I7-gen-mods.log).
- Regeneration step (after the rebase, and after sections A and B are applied): `python3 -I tools/gen-mods/gen_mods.py` rewrites exactly two files: crates/libtransmission/src/lib.rs (header, ATTRS block, `pub mod` lines, stubs, `mod tests;`) and crates/libtransmission/src/tests/mod.rs (`pub mod` lines for every .rs in tests/ in LEDGER.csv order, then the test_fixtures stub). Then `--check` must exit 0 and `cargo fmt --all --check` must pass on both.
- tests/mod.rs is touched by both cells: A106 appended `pub mod` lines by hand (192 test modules in A106-RB, e.g. bug95_regress:419, bug99_regress:423); B103-r111 changes no test module list today (`git diff --stat` on tests/mod.rs and lib.rs: empty; no added test file, 16 modified), but it is "still moving": re-check at rebase time. If B103 adds a module, regenerate instead of merging by hand (the file is `@generated`; on a conflict take either side and run gen_mods.py).
- ci.sh line: scripts/ci.sh only `exec`s `scripts/dev.sh bash /w/scripts/ci-inner.sh`, the steps are in scripts/ci-inner.sh (not changed by B103-r111). The pre-check step goes into ci-inner.sh before step [a] (line 15 `step "[a] cargo fmt --all --check"`): `step "[0] gen_mods check"` and `python3 -I tools/gen-mods/gen_mods.py --check`. OWNER decision: HK-39 says "scripts/ci.sh"; the line must live in scripts/ci-inner.sh (scripts/ci.sh is a launcher), unless the OWNER wants it in ci.sh before the `exec` (host-side python3, no container).
- Self-test (HK-39 text): a new file under scripts/tests/ (fixture current passes, stale line fails); new file, no conflict.
- Also owed with the regeneration: the RS-01 pass-2 gen_mods.py ATTRS change (already in A106-RB) is what makes lib.rs stale; the regenerated lib.rs must keep the pass-2 attribute lines (`#![warn(unsafe_op_in_unsafe_fn)]`, no `unused_must_use` allow).

## Unit ASan after the rebase
Unit ASan pass (cell test modules + others, at 20bfbdaea): clean per COORD reading, logs not committed (commit refused); the gate's full ASan is the evidence. session_thread group at bde2d8db7: clean (AS3-session_thread-asan.log). Daemon bug107 under ASan: not reproduced in 50 (AS3-bug107-repeat.log).
