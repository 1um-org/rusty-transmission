# HK-24 review 1 (R-24, COORD 74 track B)

Commit 5dfbe2b1 on B74-B. Read: `git show 5dfbe2b1`, bug15a_regress.rs (worktree), the three ci-logs, fixer note, PLAN-units-hk.md HK-24, DECISIONS D-7890 / D-19002 / D-697, `git log -S bug15a`.

**Verdict: ACCEPT** (0 high, 0 medium, 1 low, 3 info; none blocks).

## Answers to the five questions
1. **Race closed.** The getter sends on `ready_tx` only after `n += 1` (n == 1), and the main thread blocks in `ready_rx.recv()` (line 116) before it spawns the toggler, so `polls >= 1` holds under any schedule. Other interleavings:
   - The getter panics before its first poll: `ready_tx` is dropped, so `recv()` returns Err and the test fails. It does not hang, and the getter thread has already ended.
   - The getter panics after its first poll: `getter.join().unwrap()` reports it, as before.
   - A deadlock needs the getter to block forever inside its first `tr_sessionIsPexEnabled`/`tr_sessionGetPeerPort`. That would hang the test (see F1). No new lock is held across the wait, because the main thread holds nothing at line 116.
   - Later sends cannot fail or matter: there is one send at n == 1, and its result is ignored with `let _`.
2. **BUG-15a still exercised; overlap is wider, not narrower.** The getter is already in its polling loop when the toggler starts, and it keeps polling until `done` (set after toggler join + `on_session`). So every one of the 2001 writes overlaps active polling. Before the fix, the overlap could be zero, which is exactly the D-7890 failure. Intent (line 94 comment: "a getter thread polls while a toggler thread flips the setting; the end state is the last write") is preserved.
3. **D-697 holds.** No line was removed or altered and no assertion was touched. `EXPECT_TRUE!(polls > 0)` and `EXPECT_FALSE!(…IsPexEnabled)` are unchanged. The table is complete and correct: 7 added lines at 99-101, 110-112 and 116, which match the worktree file.
4. **Production code untouched.** `git diff 5dfbe2b1~1 5dfbe2b1 --name-only` lists only the test file, the note and 3 logs.
5. **The evidence is adequate.**
   - Before log: rc 101, `polls > 0` false at `bug15a_regress.rs:123`. That is the pre-fix line 122 plus the 1-line injected sleep, which is consistent. Load was 21.6 -> 29.0.
   - After log (same delay): 4 passed, rc 0.
   - 30-runs log: 30/30 "4 passed" (1288 filtered out, i.e. the bug15a module). The host was at load 25 -> 20 on 10 cores, so it was oversubscribed. fmt rc 0, and the clippy/check section showed no warnings.
   - The before repro uses an injected 500 ms delay. This is disclosed in the note. The natural failure is on record in D-7890 (ci-B72.run1.log).

## Findings
- **F1 (low)** `crates/libtransmission/src/tests/bug15a_regress.rs:116`. `ready_rx.recv().unwrap()` has no bound. If a future regression holds the session lock forever, the test hangs instead of failing. The rest of the file uses bounded waits (lines 25, 54: `recv_timeout(20 s)`).
  - Fix (optional): `ready_rx.recv_timeout(Duration::from_secs(20)).expect("getter did not complete its first poll")`.
  - On timeout, set `done` before the panic so the getter does not outlive the fixture.
- **F2 (info, pre-existing, not introduced)** `bug15a_regress.rs:125-127`. A panic in `toggler.join().unwrap()` or in `on_session`'s `expect` unwinds before `done.store(true)`. The detached getter then keeps polling `sp` while the fixture tears the session down, which is a potential use-after-free in test code on a failure path only.
  - Fix: a drop guard that sets `done` (and joins). This belongs in a later HK unit, not HK-24.
- **F3 (info)** `ci-logs/bug15a-30runs-B74-B-1.log`. Only the summary lines were kept, so the per-test names for each run are not shown. This is acceptable because the filter selects exactly the 4 bug15a tests. Keeping the full output would be better next time.
- **F4 (info)** The before/after demonstration relies on an injected delay (not committed; the `git diff` claim matches the commit). This is a sound way to make the interleaving deterministic, and it is disclosed.
