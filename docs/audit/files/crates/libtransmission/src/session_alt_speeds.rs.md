# crates/libtransmission/src/session_alt_speeds.rs
lines: 690 | unsafe: 9

## BUG?
- crates/libtransmission/src/session_alt_speeds.rs:629 — `check_scheduler` holds `&mut self` while calling `mediator.time()` through a raw deref; the mediator can re-enter the session and reach this object, an aliasing hazard.
- crates/libtransmission/src/session_alt_speeds.rs:580-585 — clamping `minute_begin`/`minute_end` to 1440 diverges from upstream L583-584: upstream sets minutes past midnight (e.g. end=1500) into the next day, this clamps them away.
- crates/libtransmission/src/session_alt_speeds.rs:632 — log messages are untranslated literals; upstream wraps them in `_()` (deviation session_alt_speeds.001 acknowledges it).
- crates/libtransmission/src/session_alt_speeds.rs:670-673 — `libc::localtime` returns a pointer to shared static storage, so concurrent `is_active_minute` calls from two threads race; `localtime_r` avoids this.
- crates/libtransmission/src/session_alt_speeds.rs:671 — `&time as *const i64 as *const libc::time_t` assumes `time_t` is 64-bit; on 32-bit targets the pointer reads the wrong width.
- crates/libtransmission/src/session_alt_speeds.rs:505-506 — `#[derive(Clone, Copy)]` on the state object; upstream holds a `Mediator&` and is non-copyable, so copies silently duplicate the mediator pointer and the 10080-entry schedule.

## UNSAFE
- crates/libtransmission/src/session_alt_speeds.rs:306 — removable-with-refactor (give `tr_session_alt_speeds` a lifetime parameter and store `&'a mut dyn Mediator`) — the transmute erases the mediator lifetime to fit a raw-pointer field.
- crates/libtransmission/src/session_alt_speeds.rs:458,560,647,651,654,657 — removable-with-refactor (split the state change from the mediator notification so `set_active` takes `&mut self` and notifies after the borrow ends) — the raw self-pointer exists only so the mediator can re-enter during `is_active_changed`.
- crates/libtransmission/src/session_alt_speeds.rs:629 — removable-with-refactor (have the caller pass `time` in, or use the lifetime-typed mediator reference) — raw deref of the mediator inside a `&mut self` method.
- crates/libtransmission/src/session_alt_speeds.rs:670 — removable-with-refactor (use `localtime_r` with a stack `tm`, or a safe local-time API if one is already a dependency) — libc call through a static buffer with a null-checked deref.

## RUSTIFY
- crates/libtransmission/src/session_alt_speeds.rs:276 — `ChangeReason(pub u8)` with associated consts (L262-272) should be a plain Rust enum `{ User, Scheduler, LoadSettings }`.
- crates/libtransmission/src/session_alt_speeds.rs:510 — `std::bitset<10080>` is replaced by `[bool; 10080]` (10 KB instead of about 1.3 KB); a packed bit array would match the C++ bitset.
- crates/libtransmission/src/session_alt_speeds.rs:573,588,596 — manual `while` index loops; `for day in 0..7` and `for i in begin..end` express the same ranges.
- crates/libtransmission/src/session_alt_speeds.rs:65,251 — `use_on_these_weekdays: usize` stores a u8 bitmask as usize and is cast back at :416 and :576; a `tr_sched_day` field would remove the casts.
- crates/libtransmission/src/session_alt_speeds.rs:306 — raw `*mut dyn Mediator` field; see UNSAFE for the lifetime-parameter fix.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session_alt_speeds.rs:73-88 — `new__2(src)` repeats the full default field literal from `new()` at :56-69; it should call `Self::new()` then `load`.
- crates/libtransmission/src/session_alt_speeds.rs:164-240 — seven hand-written `Field__MemberPtr` impls with identical shape; a macro would remove about 75 lines.
- crates/libtransmission/src/session_alt_speeds.rs:629 — `scheduler_set_is_active_to_.is_none() || ... != Some(active)` reduces to `!= Some(active)`, since `None != Some(x)`.
- crates/libtransmission/src/session_alt_speeds.rs:301 — each method sits in its own `impl tr_session_alt_speeds { ... } }` block (about 40 blocks with stray closing braces); one impl block would be clearer.
- crates/libtransmission/src/session_alt_speeds.rs:341-389 — `set_scheduler_enabled`, `set_start_minute`, `set_end_minute`, `set_weekdays` each repeat assign-then-`update_scheduler()`; minor, acceptable.

## COMPLEXITY
- crates/libtransmission/src/session_alt_speeds.rs:567 `update_minutes` — about 5 branches (weekday loop, `if` bit test, inner loop, ternary for `end`), nesting depth 4; flattenable with range loops.

## REWRITE?
yes — the raw mediator pointer and self-aliasing `set_active`/`check_scheduler` need restructuring; the rest is small and mechanical.
