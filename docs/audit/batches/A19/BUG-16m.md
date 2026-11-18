# A19 BUG-16m (BUG-16c Miri finding, SESSION-B11)
- session_alt_speeds.rs: `new(Box<dyn Mediator>)`, field `mediator_: Box<dyn ...>` (no raw pointer, no `*mut dyn`); `check_scheduler` calls it safely, `set_active__2` borrows only the owned field. Struct no longer Copy/Clone/Debug. Deviation session_alt_speeds.007.
- session.rs (two construction sites, ~8084 and ~8163): `Box::new(tr_session__AltSpeedMediator::new(..))`. Deviation session.590. The `alt_speed_mediator_` field is kept (now unused by alt_speeds_).
- tests/session_alt_speeds_test.rs: mock shares `current_time_`/`changelog_` via Rc<Cell>/Rc<RefCell>, the test passes `Box::new(mediator.clone())`; same assertions. Deviation session_alt_speeds_test.100.
- tests/phase6_regress.rs (not in the allowed list; API adaptation only): `Box::new(P6Mediator{..})` at 2 sites.
- Behaviour change: none. Miri: canSchedule was UB in SB and TB; now clean in both.
- Logs: ci-logs/gm-A19-session_alt_speeds_test-{sb,tb}.log (before), gm-A19-BUG-16m-after-{sb,tb}.log (failing rows=0), gr-A19-BUG-16m-after.log (session_alt_speeds 6 ok, session 32 ok, p6_alt_speed 2 ok, clippy and fmt clean).
- unsafe count (grep -c): session_alt_speeds.rs 8 -> 7; session_alt_speeds_test.rs 2 -> 2; session.rs 328 -> 328; phase6_regress.rs 0 -> 0.
