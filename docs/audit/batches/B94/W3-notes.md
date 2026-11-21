# W3 notes (RW-31c, COORD 94)

- The 10 golden tests of tests/rw31c_peer_io.rs keep their deliberate `Rec` leak (`Box::leak` in `Rec::new`, unchanged under D-697: goldens unmodified). The rw31c_peer_io ASan group therefore exits LEAK-EXIT, which scripts/asan.sh counts as a pass (W3-asan.log).
- The two new-code-only tests (cross-thread drop with callbacks set; drop in closure on the loop thread) own their `Rec` (`Rec::owned`, a new helper) and free it once no callback can reach it, so they do not leak.
- The cross-thread test is deterministic: a cfg(test) hold hook (`Bridge::set_io_hold_for_test`, timer_ev.rs) keeps the closure before its upgrade until the test opens the gate. Even iterations drop the last handle first (helper thread opens the gate when the strong count is 0), so the upgrade fails on every even iteration; odd iterations take the session lock, then open the gate.
- `INotifyWatchdir` must be dropped on the loop thread or after the loop stopped (SAFETY comment in watchdir_inotify.rs); all current owners do.
