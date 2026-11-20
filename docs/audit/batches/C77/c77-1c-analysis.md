# C77-1c: TimerTest_RW31_timerSetFromInsideCallback, ["a","a","b"] (1/600, 4x par load)

Branch C61 @ 76a6426e (failing binary reports line 844 = EXPECT line before 76a6426e added 3 comment lines, i.e. built at c3688206; test body unchanged).

## Verdict: A (test timing under load). Not B, not C.

The order ["a","a","b"] is the correct deadline order once the first "a" callback runs more than 30 ms late.
The bridge does what libevent does.

## The test (timer_test.rs:824-849)

- T0 = `a.start_repeating(50ms)`: the bridge arms a at T0+50 (`Bridge::arm`, `Instant::now()+delay`, timer_ev.rs:607-611).
- a's first callback: `b.start_single_shot(20ms)`, so b's deadline = now_cb + 20.
- a's second callback stops a.
- The test expects a, b, a. That assumes b (now_cb + 20) comes before a's second deadline.

## Bridge behaviour (timer_ev.rs `fire`, 639-684)

- A popped repeating entry is re-armed **before** its callback runs. The new deadline is `deadline + every`, the scheduled time and not now. It is `now + every` only if that is already past (661-667). So a2 = T0+100, whatever the lateness, as long as a1 ran before T0+100.
- b is armed inside the callback at `Instant::now()+20` (607-609), with a higher seq than a2's re-arm. It is not run in the same round (`seq > batch_end`, 652). In later rounds the heap orders by (deadline, seq).

## Timeline that gives a, a, b (no bug needed)

Let L = the moment a1's callback reads `Instant::now()`, and lateness = L - (T0+50).

1. T0: a armed for T0+50.
2. The loop thread is starved (4 test binaries at once, load ~11-12 per C69). a1 runs at L > T0+80, so lateness > 30 ms.
3. In `fire`, a is re-armed at T0+100 (seq s1) before the callback. Inside the callback, b is armed at L+20 > T0+100 (seq s2 > s1).
4. Next round: the earliest deadline is a2 = T0+100. a2 runs, logs "a" and stops a. Then b runs at L+20 and logs "b".
5. waitFor sees len 3, and the sleep of 150 ms adds nothing. Result: ["a","a","b"], calls = 2. That matches the observed failure exactly: the calls==2 assertion did not fail.

Threshold: the lateness of a1 must exceed interval_a - delay_b = 50 - 20 = **30 ms**. The C69 measured lateness under similar load was p99 ~6-9 ms, max 77.3 ms (base) and 84.4 ms (head) (ci-logs/C69-timer-compare.txt). So a lateness above 30 ms at about 1/600 is expected. It is the same tail that makes restartWithSameInterval and singleShotHonorsInterval go over 150 ms on base port (C77-timer-fail-base/).

Possible bridge-bug causes, each ruled out:
- **Deadline order inside one batch:** the batch only holds entries with seq <= batch_end. b is never run ahead of or behind a due entry outside (deadline, seq) order.
- **Stale heap entry:** a has one live gen. Its stop in a2 removes `armed[a]`, and nothing stale can fire again (calls == 2 confirms this).
- **now() vs cached time:** this only moves the threshold by the delay between loop wake and callback entry, as shown below. It does not change which order is correct.

## libevent comparison (C): same result

upstream/third-party/libevent/event.c:
- `event_persist_closure` (1562-1610): a persistent timer is re-added at `relative_to = ev->ev_timeout` (the time it was *scheduled* for) + delay. It is re-added at `now + delay` only if `run_at < now`. The re-add happens before the callback runs. So libevent gives a2 = T0+100, the same as the bridge.
- `event_add` for b uses `gettime()` (413-421). During callback processing this returns `base->tv_cache`, which `update_time_cache` (467-472, called after dispatch returns) sets to the loop wake time W. So libevent's b = W+20.
- libevent produces a, a, b exactly when W > T0+80. The bridge does so when L > T0+80, with L >= W.

The difference: the bridge counts callback-entry delay too, where libevent counts only loop-wake delay. Both are lateness of the same loop thread, so this is not an ordering deviation. The test was first written on plain libevent timers (5bf547c2) with the same 50/20 numbers, and it had the same 30 ms window there.

## Fix (test only, order assertions unchanged)

Scale the intervals so the tolerated lateness of a1 (interval_a - delay_b) is 300 ms. That is the same tolerance as the sibling RW31_repeatingAndSingleShotInterleave fix (c3688206/76a6426e) and about 3.5x the measured max of 84.4 ms:

```rust
// C77: intervals scaled 10x (a 500 ms repeating, b 200 ms after a1). The order breaks only if a1 runs later than
// a2's deadline minus b's delay: a2 is re-armed at the scheduled time + interval (timer_ev.rs fire; libevent
// event_persist_closure does the same), b at now + 200 ms, so tolerated lateness of a1 = 500 - 200 = 300 ms
// (was 30 ms). Measured max 84.4 ms (ci-logs/C69-timer-compare.txt).
b.borrow_mut().start_single_shot(milliseconds(200));   // was 20
a.borrow_mut().start_repeating(milliseconds(500));     // was 50
// waitFor 5000 ms and sleepMsec(150) unchanged; comment "a at 500 ms, b 200 ms later, a again at 1000 ms"
```

- Window check: b fires before a2 if and only if L + 200 < T0 + 1000, i.e. lateness of a1 < 300 ms.
- Lateness of b or a2 cannot reorder them. When both are due in the same round, they run in deadline order, so b runs first.
- If a1 is ever later than a whole interval (> 500 ms), a2 = now + 500 and b still comes first. So 300 ms is the only limit.
- Cost: about +0.9 s of test time.

## Side finding: a time-base difference with no DEV row (it does not change the verdict)

The bridge arms a relative timer from `Instant::now()`. libevent, inside a callback, arms it from the cached loop-wake time `tv_cache`. So time spent in a callback (or preemption between loop wake and the arm) before `start_*` pushes the bridge's deadline later. libevent does not.

Example: a1 busy-sleeps 40 ms before arming b.
- libevent: b = W+20 ≈ T0+70, giving a, b, a.
- bridge: b = L+40+20 ≈ T0+110, giving a, a, b.

RW-31-gonogo.md:13 and RW-31b-fixer-note.md:24 record only the "early wake ≤1 tick" side of the same choice, not this ordering side.

- **Effect on the observed failure:** none. Starvation before the loop wakes (the dominant case under load) fails libevent the same way. The difference only widens the window by the wake-to-callback delay.
- **Product impact:** benign. Timers armed from callbacks fire up to one callback's runtime later, never earlier, and the bridge's own semantics stay consistent.
- **Recommendation:** add a DEV note (timer_ev.00x: "relative arms measured from real now, not the loop's cached time"). If the libevent behaviour is wanted, use a per-round `now` captured at the top of `fire` for arms made on the loop thread during `fire`.

Deterministic regression test for that note: in a1's callback, busy-sleep 40 ms, then arm b for 20 ms, with a repeating at 50 ms. libevent gives a, b, a. The bridge today gives a, a, b. Pin whichever is decided.
