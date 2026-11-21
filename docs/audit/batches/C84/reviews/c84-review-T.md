# C84-T review (opus, read-only): BUG-83 (d6fa56df) and HK-22b part 1 (73683578)

Worktree target/wt/C84-T, branch C84-T over 88caea24. No build, no run; reading and git only.

## Unit 1, BUG-83: FIX

The approach is right: take the callback out, keep it alive across the call, and let Drop tell the frame not to touch `this`. Checked as sound:
- Same-thread self-drop (the handshake case): Drop clears the flag, handleTimer frees the Box once after the call and never touches `this`.
- Timer dropped later: the flag pointer was reset to null.
- `set_callback` inside the callback: the new callback is kept and the old one freed once.
- Restart or stop inside the callback: these never touch the callback or the flag.
- Normal path: the callback is put back. timer_ev.004 and .005 are unaffected, because ordering and arming are unchanged.
- Panic in the callback: the Box is freed once during the unwind. The unwind then aborts at the `extern "C"` on_timeout boundary, so the stale flag pointer can never be reached.

Tests: the before log shows tests 1 and 3 red (`dropped_during_call` true) and test 2 green. Test 2 pins the normal path: the callback is restored for a live repeating timer and freed only with the timer. The tests copy what they need into locals before the drop, so they cannot crash. They were run in the container.

Upstream lines are correct: timer-ev.cc:150-151 and :162, handshake.cc:819-823 and :861, handshake.h:328. fire_done is 800-817, not 805-814 (minor).

1. crates/libtransmission/src/timer_ev.rs:400-411 (`Drop for EvTimer`): there is a cross-thread race. Dropping a timer from another thread while its callback runs is a supported path: Bridge::disarm waits for the callback, and the test `RW31_dropFromAnotherThreadWaitsForTheRunningCallback` (timer_test.rs:989) exercises it. tr_sessionClose also drops the session on the caller thread.
   - Today, Drop reads `running_alive_` and writes the loop thread's stack `Cell` before `disarm` waits. That is a non-atomic data race.
   - If the loop thread has just read `alive == true`, reset the pointer and returned, the write lands in a dead stack frame.
   - Change: call `bridge.disarm(self.id_)` first, then do the `running_alive_` check and `alive.set(false)`. After disarm, no other thread runs this timer's callback, and the mutex in disarm orders the other thread's reset to null before this read. A non-null pointer can then only be a handleTimer frame of the current thread, further up the stack.
   - Rewrite the SAFETY comment to say that: "after disarm (which waits while another thread runs this callback), running_alive_ is null or points at the live `alive` flag of a handleTimer frame of this thread, up the stack".
2. crates/libtransmission/src/timer_ev.rs:343-346 (`handleTimer`): a re-entrant fire of the same timer (an event loop run inside its own callback) overwrites the outer frame's flag. A self-drop in the inner call then leaves the outer frame writing to the freed `this`. Without a new callback, the inner call trips the TR_ASSERT.
   - Change: just before `let Some(mut callback) = (*this).callback_.take()`, add `if !(*this).running_alive_.is_null() { return; }` with the comment "re-entrant fire while this timer's callback runs: skipped (BUG-83)".
   - Add the same sentence to note line 7, in place of "now finds no callback and returns (TR_ASSERT in debug)". No `//|` line moves.
3. docs/audit/batches/C84/BUG-83-fixer-note.md:26: correct "formally UB in C++ too". Destroying the std::function inside its own `operator()` is well-defined C++ when nothing touches it afterwards, the same as `delete this`, and upstream touches nothing. The Rust UB comes from the protected `&mut self` of `FnMut::call_mut` outliving the deallocation (Stacked and Tree Borrows). Also fix the cited range to handshake.cc:800-817 and add the cross-thread ordering from item 1 to the note.

Records (for paperwork, not the fixer):
- A DEV row **timer_ev.006 is warranted**. Rust-only behaviour: the callback is detached from the timer while it runs; a callback replaced from inside itself is freed after its call; a re-entrant fire is skipped.
- **DEV timer_ev.002's text is now stale** ("calls the boxed callback through *mut dyn FnMut"). Update it or point it to .006.
- **No UPSTREAM_BUGS row**: upstream has no bug here (see item 3).

Unsafe count: +1 production (the block in Drop), 0 removed, 0 moved. It has a SAFETY comment, which item 1 rewrites.

## Unit 2, HK-22b part 1: FIX (one small item)

The failing test name cannot be recovered. The following say only "11 passed; 1 failed; 2 ignored ... 0.91s" or show passing reruns:
- ci-logs/asan-V66-full.log:142
- asan-V66-rep-tests__timer_test-{1,2,3}.out
- tests-kept-V66.md
- docs/audit/batches/V66/VERIFY.md:29
- B74/HK-22-diagnosis.md:10,43

The test set had 14 tests, 12 of them run. The only recorded timer_test assertion failures under ASan are:
- `ci-logs/asan-B74-A2-afterbad-tests__timer_test-1.log`: repeatingStop and destroyedTimersStop at :599/:608/:649/:658, "0 vs 2". That run scaled the sleeps but not the Interval.
- `ci-logs/asan-C61r3-out-test-tests__timer_test.txt:29`: DISABLED_restartWithDifferentInterval, at expectTime (:103).

All of these are among the fixer's six. Covering all six is right.

Every changed line checked:
- At k=1, every value is byte-identical: Interval, the 5000 ms deadlines, the restart intervals 200/400/200, and the sleeps derived from Interval. `set_interval(100)` equals the default, so it returns early with no applyChanges.
- Lower bounds stay expected/2, so the ratio is unchanged. Assertions, counts and order are untouched. No `//|` line was edited.
- Every change is listed in the note with a reason. Scaling Interval and the sleeps together follows the D-8306 precedent. The 20 of 20 ASan runs pass at load 22-33.

1. crates/libtransmission/src/tests/timer_test.rs:437-439: the added comment and `set_interval(milliseconds(100 * k))` sit between `//|     test(timer->interval());` and its translation. Move both lines up, directly above line 437, after the `//|` blank line at 436, so each `//|` line stays directly above its own Rust.
2. (Note only) docs/audit/batches/C84/HK-22b-timer-fixer-note.md:5: add one sentence. HK-22-diagnosis.md:40 said "Do NOT scale timer Interval/sleepMsec". This unit departs from that on purpose, as D-8306 did: scaling the Interval and the sleeps together keeps the meaning, while the afterbad log shows that scaling the sleeps alone breaks repeatingStop and destroyedTimersStop. Also name the two failure logs above as the evidence for the candidates.

## Round 2

Re-review of d7294029 and 6d9c76e1 over d6fa56df/73683578, base 88caea24. Read-only, no build.

### Unit 1, BUG-83: FIX (test and one placement)

Checked as correct:
- Drop order (timer_ev.rs:405-415): `bridge.disarm(self.id_)` runs first, and the `running_alive_` read/write comes after it. Bridge::disarm (:637-645) takes `state`, removes the arming, then `wait_not_running` blocks on `idle` while `running == (Timer(id), other thread)`. fire (:668-704) marks `running` in the same critical section that takes the timer, so either disarm removes it first (never fired) or disarm waits. On the loop thread, handleTimer resets `running_alive_` to null (:357) before it returns. RunGuard then clears `running` under `state` and notifies. So the reset happens-before Drop's read (mutex release/acquire). A cross-thread drop sees null and touches no frame, neither running nor dead. A same-thread drop (`t == me`, no wait) sees this thread's live frame up the stack. Correct.
- SAFETY comment (:410): states the true argument.
- Notes item 3: fixed (delete-this wording, :800-817, cross-thread ordering).
- Normal path: the guard reads a null pointer and falls through, so nothing changes.
- Pre-existing, not this unit's (record only): a nested event loop run inside a callback lets the inner fire's RunGuard clear `running` while the outer callback still runs. During that window a cross-thread disarm does not wait. No production caller does this. A bridge-level guard is a candidate for a later RW row.

1. crates/libtransmission/src/timer_ev.rs:339-342: move the guard (comment plus the three `if` lines) down to just after line 344 (`(*this).is_running_ = (*this).is_repeating_;`) and before the `//|` blank line at 345. Keep the comment text.
   - Why: placed above, a skipped re-entrant fire of a timer that its callback restarted single-shot leaves `is_running_` true, although the bridge has already removed the arming. `isRunning()` would then lie. Placed after the assignment, `is_running_` follows the fire, as in upstream.
   - It is still before the TR_ASSERT, which is the reason for the deviation from my round-1 placement, and that reason was right.
   - `//|` lines stay directly above their Rust. Update the note line 7 wording only if it names the placement.
2. crates/libtransmission/src/tests/bug83_regress.rs:162-221 (`BUG83_dropFromAnotherThreadWhileCallbackRuns`): the waits are not bounded.
   - The spins at :189 (callback, `rel3`), :195 (dropper, `in2`) and :205 (releaser, `drp3`) have no deadline.
   - If the timer never fires within the 5 s waitFor, the releaser spins forever, and `releaser.join()` (:217) hangs the suite.
   - Change: give each spin a deadline. Use `let until = std::time::Instant::now() + std::time::Duration::from_secs(10 * k)` with `k = test_deadline_scale()`, and loop `while !flag && Instant::now() < until`.
   - Then make the dropper skip the drop when `in2` is never set: set `fin2` and return. The main thread's EXPECTs then fail instead of hanging.
   - Also scale the 50 ms at :209 by k, to 50*k. Under ASan k=5, 50 ms may not be enough for the dropper to reach disarm.
3. Same test: it does not discriminate the fix.
   - Under the old order (write before disarm), the test still passes, because `done_when_drop_returned` only pins that disarm waits, which is pre-existing behaviour. The only signal would be a TSan or stack-use-after-return report.
   - Add a deterministic check. The callback captures a guard whose Drop stores `std::thread::current().id()` into an `Arc<Mutex<Option<ThreadId>>>`. Assert that it equals the dropper's thread id.
   - New order: `alive` stays true, handleTimer puts the Box back, and the timer's Drop frees it on the dropper thread. Old order: Drop clears `alive` while the callback blocks, and handleTimer frees the Box on the loop (main) thread.
   - Then reword :159-161 to say what it pins: "the callback Box is put back and freed by the timer's Drop on the dropping thread, so Drop never wrote into the loop thread's frame".
   - Fix the claim "Test ... pins it" in docs/audit/batches/C84/BUG-83-fixer-note.md:8 to match. If possible, record a before-run of the new assertion against d6fa56df's Drop order (expected red).

### Unit 2, HK-22b part 1: ACCEPT

- timer_test.rs:437-441: the only code change moves `//|     test(timer->interval());` below the comment and the `set_interval` line. Each `//|` line now sits directly above its Rust, and the other two `//|` lines (:442, :445) are untouched.
- The note line 4 sentence is as asked: the departure from HK-22-diagnosis.md:40, D-8306, and both evidence logs with their line refs.
