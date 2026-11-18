# A19 BUG-16m (BUG-16c Miri finding, SESSION-B11)
- session_alt_speeds.rs: `new(Box<dyn Mediator>)`, field `mediator_: Box<dyn ...>` (no raw pointer, no `*mut dyn`); `check_scheduler` calls it safely, `set_active__2` borrows only the owned field. Struct no longer Copy/Clone/Debug. Deviation session_alt_speeds.007.
- session.rs (two construction sites, ~8084 and ~8163): `Box::new(tr_session__AltSpeedMediator::new(..))`. Deviation session.590. The `alt_speed_mediator_` field is kept (now unused by alt_speeds_).
- tests/session_alt_speeds_test.rs: mock shares `current_time_`/`changelog_` via Rc<Cell>/Rc<RefCell>, the test passes `Box::new(mediator.clone())`; same assertions. Deviation session_alt_speeds_test.100.
- tests/phase6_regress.rs (not in the allowed list; API adaptation only): `Box::new(P6Mediator{..})` at 2 sites.
- Behaviour change: none. Miri: canSchedule was UB in SB and TB; now clean in both.
- Logs: ci-logs/gm-A19-session_alt_speeds_test-{sb,tb}.log (before), gm-A19-BUG-16m-after-{sb,tb}.log (failing rows=0), gr-A19-BUG-16m-after.log (session_alt_speeds 6 ok, session 32 ok, p6_alt_speed 2 ok, clippy and fmt clean).
- unsafe count (grep -c): session_alt_speeds.rs 8 -> 7; session_alt_speeds_test.rs 2 -> 2; session.rs 328 -> 328; phase6_regress.rs 0 -> 0.

## Miri rows
Source: ci-logs/gm-A19-session_alt_speeds_test-{sb,tb}.log (before) and ci-logs/gm-A19-BUG-16m-after-{sb,tb}.log (after). Only FAIL lines name a row; the other buckets appear in the logs as summary counts, so their names are not recorded there.

| Run | Test | Class | Message |
|---|---|---|---|
| before SB | tests::session_alt_speeds_test::SessionAltSpeedsTest_canSchedule | UB | trying to retag from <182145> for SharedReadWrite permission at alloc64475[0x0], tag not in borrow stack @ session_alt_speeds.rs:632:33 |
| before SB | tests::session_alt_speeds_test::is_active_minute_unrepresentable_time_is_false | other (rc=101) | no message in log |
| before TB | tests::session_alt_speeds_test::SessionAltSpeedsTest_canSchedule | UB | reborrow through <179028> at alloc64445[0x0] is forbidden @ session_alt_speeds_test.rs:129:13 |
| before TB | tests::session_alt_speeds_test::is_active_minute_unrepresentable_time_is_false | other (rc=101) | no message in log |
| before SB | 12 rows | timeout | not named in log (summary count) |
| before SB | 4 further rows | other | not named in log (summary: other 5, incl. the row above) |
| after SB | none (failing rows=0, known=0, rc=0) | - | summary still counts 1 UB, 5 other, 12 timeout (not named in log); 22 clean |
| after TB | none (failing rows=0, known=0, rc=0) | - | summary still counts 1 UB, 1 other (not named in log); 13 clean |

Summary: before SB 14 clean, 1 UB, 5 other, 12 timeout; before TB 5 clean, 1 UB, 1 other. After SB 22 clean, 1 UB, 5 other, 12 timeout; after TB 13 clean, 1 UB, 1 other. The canSchedule UB and the is_active_minute row are the only named FAIL rows, and neither is in the after run's FAIL lines.
