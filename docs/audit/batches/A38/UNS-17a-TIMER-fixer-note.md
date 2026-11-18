# UNS-17a (TIMER rest) fixer note, A38

## Changes
- tests/timer_test.rs: all `*mut` captures of `called` / `n_calls` / `timer` removed. Callbacks use `Rc<Cell<bool|usize>>` clones; `BUG16a_restartFromCallback` holds the timer in `Rc<RefCell<Box<dyn Timer>>>` with a `Weak` in the callback (no cycle); `restartWithSameInterval` wraps the timer in a `RefCell` for the shared closure. Same assertions. Remaining unsafe (2): `event_base_new` fixture (line 48) and the null-base `BUG16a_failedEventAddKeepsTimerStopped` block (needs the raw root pointer from `new_raw`; A35 `take_event_for_test` reclaim + `libc::free` unchanged, no leak).
- timer_ev.rs: no change. The `:194` hunk (zeroed `timeval`) was already a struct literal (timer_ev.003, no unsafe zeroed). Every remaining unsafe is libevent FFI (event_del/add/assign/new, onTimer/handleTimer trampolines) or the root-pointer handle (Box::from_raw, deref), required by the BUG-43a design; no `CPlain::zeroed` site exists in the file.

## Tests
`cargo test -p libtransmission --lib -- timer`: before 15 passed 0 failed 2 ignored (ci-logs/gr-A38-UNS-17a-before.log), after identical (gr-A38-UNS-17a-after.log).

## Unsafe (count-unsafe.sh)
timer_test.rs 16 -> 2 (grep -c before 16); timer_ev.rs 9 -> 9. TOTAL 3428 in WT after.

## Gates
fmt clean, clippy -D warnings clean, line-check OK (timer_test.rs), devcheck 0 findings (ci-logs/gates-a38-timer.log).

## DEFERRED
none (timer_ev.rs left as is, see above).
