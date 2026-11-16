# crates/libtransmission/src/watchdir_base.rs
lines: 348 | unsafe: 3

## BUG?
- crates/libtransmission/src/watchdir_base.rs:80 — `retry_timer_` is an `Option`, so `.unwrap()` panics if `timer_maker.create()` returned `None`; the C++ `unique_ptr` is stored without any null path.
- crates/libtransmission/src/watchdir_base.rs:82 — the timer callback materializes `&mut Self` from a raw pointer while the timer that invokes it is a field of that same `Self`; a re-entrant aliasing hazard.
- crates/libtransmission/src/watchdir_base.rs:87 — `Box::from_raw` reclaims the allocation while the timer closure still holds the raw pointer; sound only under raw-pointer-into-Box rules (not verified with Miri).

## UNSAFE
- crates/libtransmission/src/watchdir_base.rs:79,82,87 — removable-with-refactor (hold the object in `Rc<RefCell<Self>>` and give the retry timer a `Weak` in its closure, dropping `into_raw`/`from_raw`) — the raw self-pointer exists only so the retry timer callback can reach the object that owns it.

## RUSTIFY
- crates/libtransmission/src/watchdir_base.rs:280-282 — the C++ `std::swap` with a freshly declared temporary is `std::mem::take(&mut self.pending_)`.
- crates/libtransmission/src/watchdir_base.rs:296-301 — the `match` on `Entry` is `self.pending_.entry(basename.clone()).or_insert(*info);` (same `try_emplace` semantics).
- crates/libtransmission/src/watchdir_base.rs:222-243 — the hand-rolled min loop with `is_none() || unwrap()` is `self.pending_.values().map(|p| p.next_kick_at).min()`.
- crates/libtransmission/src/watchdir_base.rs:253-260 — `if next_kick_time.is_some()` followed by `.as_ref().unwrap()` is `if let Some(next) = self.nextKickTime()`.
- crates/libtransmission/src/watchdir_base.rs:241 — trailing `return next_time;` is a needless `return`.
- crates/libtransmission/src/watchdir_base.rs:334 — `Option<Box<dyn Timer>>` forces the unwraps at lines 80 and 262; a checked constructor path would remove them.
- crates/libtransmission/src/watchdir_base.rs:116,126,136,146,215,223,249,273 — C++-style camelCase method names (`timeoutDuration`, `setTimeoutDuration`, `retryDuration`, `setRetryDuration`, `setNextKickTime`, `nextKickTime`, `restartTimerIfPending`, `onRetryTimer`) instead of snake_case.

## DRY / YAGNI / KISS
- crates/libtransmission/src/watchdir_base.rs:194-207 — hand-written `BaseWatchdir__Pending::new()` duplicates `Default`; `#[derive(Default)]` on the struct covers both.
- crates/libtransmission/src/watchdir_base.rs:330 — `#[repr(C)]` on `BaseWatchdir` has no FFI use in this file (YAGNI unless a C caller reads its layout).
- crates/libtransmission/src/watchdir_base.rs:65,105,115,125,135,145,213,222,248,272 — ten single-method `impl BaseWatchdir` blocks; one block would do.
- crates/libtransmission/src/watchdir_base.rs:126-131 — `setTimeoutDuration` has no caller under `crates/` (dead code candidate, no test caller either; not TEST-ONLY).
- crates/libtransmission/src/watchdir_base.rs:136-141 — `retryDuration` has no caller under `crates/` (dead code candidate, not TEST-ONLY).
- crates/libtransmission/src/watchdir_base.rs:146-160 — `setRetryDuration` has no caller under `crates/` (dead code candidate, not TEST-ONLY).

## COMPLEXITY
- none

## REWRITE?
no — the file is a direct port with small idiomatic gains; the only structural issue is the self-referential timer callback, which a local refactor (Rc/Weak) addresses without a rewrite.
