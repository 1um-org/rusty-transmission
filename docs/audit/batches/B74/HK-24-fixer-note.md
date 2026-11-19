# HK-24 fixer note (B74-B)

Cause: `SessionTest_bug15aPollingGetterVersusToggler` ran the toggler without waiting for the getter thread. Under load the toggler (2000 sets) and the join finished before the getter's first poll, so `polls > 0` failed (D-7890).

Fix (test only): the getter sends on an mpsc channel after its first poll; the test waits for it before spawning the toggler. The getter keeps polling until `done`, so polling still runs concurrently with the whole toggle sequence: the BUG-15a race (off-thread getter vs. writer) is still covered. `polls > 0` and the final-state assertion are unchanged.

## Test-change table (D-697)
| file:line | old | new | reason |
|---|---|---|---|
| bug15a_regress.rs:99-101 | (none) | comment + `let (ready_tx, ready_rx) = mpsc::channel::<()>();` | channel for the first-poll signal (added) |
| bug15a_regress.rs:110-112 | (none) | `if n == 1 { let _ = ready_tx.send(()); }` after `n += 1;` | signal first poll (added) |
| bug15a_regress.rs:116 | (none) | `ready_rx.recv().unwrap();` before the toggler spawn | toggler starts only after the first poll (added) |

No line removed or altered; no assertion touched.

## Evidence
- Before (unfixed + temporary 500 ms sleep at getter start, not committed): `ci-logs/bug15a-before-B74-B-1.log`, `polls > 0` fails (rc 101), load 22.9 -> 29.0.
- After (fix + same temporary delay): `ci-logs/bug15a-after-delay-B74-B-1.log`, 4 passed, load 25.8.
- Delay removed; `git diff` shows only the fix. 30 of 30 runs ok (`4 passed`) with parallel load, clippy (no warnings) and fmt clean: `ci-logs/bug15a-30runs-B74-B-1.log`, uptime 25.06 20.31 15.82 before, 20.20 19.93 16.12 after (the host was already loaded; no extra load container needed).
