# A11 BUG-16c: alt-speed scheduler

- session_alt_speeds.rs: `scheduler_change(now_local) -> Option<bool>` (pure, pub(crate)); `check_scheduler` applies it. `update_minutes`: P6 clamp to 1440 removed, upstream wrap restored, loop end bounded `end.min(begin.saturating_add(MinutesPerWeek))` (SESSION-B10, DEV .005). `is_active_minute` (now pub(crate)): `time_t::try_from`, `localtime_r` into zeroed tm, false on failure (SESSION-B12, UB-001, DEV .006). `new()` takes `&mut (dyn Mediator + 'static)`, plain pointer cast, transmute removed (SESSION-B11, DEV .002/.006).
- Rows: DEV session_alt_speeds.005 (rewritten), .006; DECISIONS D-1706; UPSTREAM_BUGS note.
- Tests (fail at runtime before): `scheduler_window_wraps_past_midnight` (assertion at 00:30), `is_active_minute_unrepresentable_time_is_false` (panic localtime_r failed); plus `scheduler_change_is_pure_decision`. Before: ci-logs/gr-A11-BUG-16c-before.log (state = first attempt + new tests); after: gr-A11-BUG-16c-after.log (6 passed, p6_alt_speed 2 passed, clippy/fmt 0).
- Residual: B11 dangling after the mediator drops remains possible in safe code (needs a generic or an unsafe constructor; session.rs untouched).
- unsafe in session_alt_speeds.rs: 9 before, 8 after.
