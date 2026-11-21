# RW-19b: rw18 ASan leak in rw19b_session_set_alt_schedule_order

Finding: full ASan of tests::rw18_regress (B94-gate2 report
`ci-logs/asan-fail-tests__rw18_regress-20261121T151804Z.txt`) lists unallowed rust-project indirect leaks at
variant.rs:261 (`tr_variant__Map::reserve`) and variant.rs:1764/1766 (`tr_variant::merge`), all reached from
`tr_sessionGetSettings` <- `edited` <- rw19b_session_set_alt_schedule_order (rw18_regress.rs:1359), plus the
direct 32-byte root at rw18_regress.rs:1367.

Diagnosis: test body leak, not product. Line 1367 did `Box::leak(Box::new(next))` on the owned tr_variant that
`edited()` returns, and never freed it. The direct root is classified harness-test, but its children were
allocated inside variant.rs, so scripts/asan-leaks.py (first project frame) files them as rust-project.

Product ownership is correct and matches upstream:
- `tr_sessionGetSettings(&tr_session) -> tr_variant` returns an owned value (session.rs:4696; upstream
  session.cc:495 `tr_variant tr_sessionGetSettings(...)`), freed by the caller's drop.
- `tr_session::setSettings(*mut tr_session, &tr_variant, bool)` borrows (session.rs:5327; upstream
  session.cc:784 `setSettings(tr_variant const&, bool)`); `tr_sessionSet` likewise (session.rs:5713;
  session.cc:924). Nothing on the S1 path takes or copies-and-drops ownership wrongly.
- The other tests use `apply()` (rw18_regress.rs:75), which keeps `next` on the stack and drops it.

Introduced by: the test itself, added in a25a3e28 (RW-19b S0 goldens); absent at base B89 2c048030
(`git show 2c048030:crates/libtransmission/src/tests/rw18_regress.rs` has no such test). Not an S1 product change.

Fix (test only, crates/libtransmission/src/tests/rw18_regress.rs, rw19b_session_set_alt_schedule_order):
- `Box::leak(Box::new(next))` -> `Box::into_raw(Box::new(next))`: the variant is now owned by a raw box.
- added `drop(Box::from_raw(np as *mut tr_variant))` inside the session-thread closure, right after
  `setSettings` (which only borrows it). Freed on the thread that used it, so a timed-out wait on the test
  thread cannot free it under the closure (no use-after-free); if the closure never runs it stays leaked,
  as before.
- SAFETY comment above the closure updated to state the new ownership.
Test assertions unchanged. No allow row: the leak is fixed, not accepted.

The remaining 32-/4-/8-/12-/64-byte leaks in the same report (`rec` / `rw19_state` records via `Box::leak`, and
their Vec growth from the callbacks) are harness-test class (first project frame in the test file), accepted
without a row by scripts/asan.sh.
