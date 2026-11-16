# crates/libtransmission/src/log.rs
lines: 872 | unsafe: 5

## BUG?
- crates/libtransmission/src/log.rs:564 — `tr_logFreeQueue` is a safe `pub fn` that takes a raw pointer and calls `Box::from_raw` at 570, so any safe caller passing a non-Box or already-freed pointer causes UB (double free).
- crates/libtransmission/src/log.rs:649 — `tr_logAddMessage` is a safe `pub fn` taking `*const c_char` and dereferencing it via `cstr_to_sv` at 658, so a safe caller can pass a dangling pointer.
- crates/libtransmission/src/log.rs:715 — `filename` (from 658) is stored as a `&'static [u8]` key in the global `counts` map and in queued messages (430), so a non-static `file` pointer would dangle after return; the lifetime is asserted, not checked.
- crates/libtransmission/src/log.rs:105,97 — `#[repr(C)]` on `tr_log_message` with `Vec<u8>`, `&'static [u8]` and `time_point` fields promises a C layout that these field types do not have.
- crates/libtransmission/src/log.rs:612-630 — divergence from upstream `log.cc` 614-628: the Windows timezone-bias block is dropped, so on Windows the offset comes only from the `%z` shim (out-of-scope platform, noted).
- crates/libtransmission/src/log.rs:852,861 — `set_var("TZ")` plus `tzset()` in a unit test races with other threads calling `localtime` under the parallel test harness; the comment at 850 does not justify it.

## UNSAFE
- crates/libtransmission/src/log.rs:570 — removable-with-refactor (have `tr_logGetQueue` return an owned `Vec<tr_log_message>` and drop `tr_logFreeQueue`; daemon.rs:747-778 and tests/log_queue.rs would change with it) — the raw `Box` round-trip only mirrors the C++ linked list.
- crates/libtransmission/src/log.rs:658 — removable-with-refactor (have `tr_logAddMessage` take `&'static [u8]` from the macros' `file!()` instead of `*const c_char`) — the pointer-to-slice conversion exists only to keep the C++ `char*` signature.
- crates/libtransmission/src/log.rs:851,860 — removable-with-refactor (pass a UTC offset into `tr_logGetTimeStr` instead of mutating the process TZ environment) — `set_var` and `tzset` are needed only by the TZ-based test.
- crates/libtransmission/src/log.rs:834-836 — removable-trivially (`libc::tzset` is already reachable via the `use libc;` at line 17) — the hand-written `extern "C"` block duplicates the libc crate.

## RUSTIFY
- crates/libtransmission/src/log.rs:54-62 — integer-as-enum: `tr_log_level(pub u8)` with `pub const` variants; a `#[repr(u8)] enum tr_log_level` gives the same ordering and `>=` via derives.
- crates/libtransmission/src/log.rs:96-106 — raw `next: *mut tr_log_message` linked list; a `Vec<tr_log_message>` return removes the manual list (547, 564-580).
- crates/libtransmission/src/log.rs:351 — global mutable `static log_state` guarded by a recursive mutex plus atomics; global statics are the C++ pattern, and a single owned `Mutex<LogState>` would replace the mix of atomics and separate queue mutex, if the recursive lock is not needed.
- crates/libtransmission/src/log.rs:586,639 — out-parameter `buf: &mut [u8]` filled from a fixed 64-byte array (470-472); returning an owned `String` removes the buffer, the truncation at 610-611, and the caller's `[0; 64]`.
- crates/libtransmission/src/log.rs:422-434 — builds a placeholder `queued_message` and then assigns each field one by one; a single struct literal does the same.
- crates/libtransmission/src/log.rs:808-828 — manual `for` loop with early `return` in `tr_logGetLevelFromKey`; `LogKeys.iter().find(|(name, _)| ...).map(|&(_, level)| level)` is the idiomatic form.
- crates/libtransmission/src/log.rs:111,449,462 — `TrLogMaxQueueLength` is a `u32` cast to `usize` at both use sites; a `usize` const removes the casts.

## DRY / YAGNI / KISS
- crates/libtransmission/src/log.rs:154-162 — the two `tr_logAddLevel` arms duplicate the body; the two-argument arm can delegate to the three-argument arm with `b""`.
- crates/libtransmission/src/log.rs:166-206 — six `tr_logAddCritical`/`Error`/`Warn`/`Info`/`Debug`/`Trace` macro_rules differ only in the level constant; they are one pattern repeated six times.
- crates/libtransmission/src/log.rs:680-688,723-724,746-747 — the `errno` save and restore is written out three times across the early returns; an RAII guard would restore it once.
- crates/libtransmission/src/log.rs:598 — `const Fmt` is defined but never used; `bformat!` at 603 uses its own literal format string.
- crates/libtransmission/src/log.rs:596,608 — `HasTmGmtoff` is the constant `true` (log.001), so the `else` branch at 608 is dead code.
- crates/libtransmission/src/log.rs:588,610 — `let mut walk` is set with `wrapping_add` and then used as a slice bound; `let walk = text.len().min(buf.len());` says the same thing.
- crates/libtransmission/src/log.rs:764-801 — the `LogKeys` table repeats the level names and the `keysAreOrdered` `const` check exists only to validate that table; a `match` on the key in `tr_logGetLevelFromKey` removes both.
- crates/libtransmission/src/log.rs:53-62 (with 764-772) — the level names are spelled out in the constants, in `LogKeys`, and in the comments; one source would suffice.
- crates/libtransmission/src/log.rs:422 — `let mut newmsg` is declared mutable only because of the piecewise assignments at 424-434 (see RUSTIFY).

## COMPLEXITY
- crates/libtransmission/src/log.rs:649 — `tr_logAddMessage`: about 9 decision points (filename empty, name empty, level gate, three-way level match, repeat cap, last-one), nesting depth 3.
- crates/libtransmission/src/log.rs:367 — `logAddImpl`: about 5 decision points (empty message, queue enabled, over max, name empty), nesting depth 3-4.

## REWRITE?
yes — the owned `Vec` return for the queue and an owned `String` return for the timestamp would remove the only unsafe blocks in the non-test code (570, 658) and the raw-pointer API shared with daemon.rs, with no behavior change.
