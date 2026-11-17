# A11 BUG-16c: alt-speed scheduler

- session_alt_speeds.rs: `scheduler_change(now_local) -> Option<bool>` (pure decision, pub(crate)); `check_scheduler` applies it. `is_active_minute` uses `libc::localtime_r` with a checked result. `update_minutes` end bounded by `begin + MinutesPerWeek` (DEV session_alt_speeds.005 text updated).
- Rows: DEV session_alt_speeds.006 (new), .005 extended; DECISIONS D-1706; UPSTREAM_BUGS UB-session_alt_speeds-001 fixed-in-audit note.
- Tests: `tests::session_alt_speeds_test::scheduler_change_is_pure_decision` (before: E0599 compile failure, ci-logs/gr-A11-BUG-16c-before.log; after: ok, ci-logs/gr-A11-BUG-16c-after.log). Module tests session_alt_speeds (4 passed), p6_alt_speed (2 passed).
- Clippy and fmt clean (after log ALL_OK).
- unsafe count session_alt_speeds.rs: 9 before, 9 after.
