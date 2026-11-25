# B118 test-line changes (D-697: no test removed)

All in crates/tr-dht-sys/tests/link.rs, helper callbacks (not test bodies). Each call is now wrapped in `unsafe {}` with a `// SAFETY:` comment, so the lint-on build (`-W unsafe_op_in_unsafe_fn`) no longer reports E0133. Behaviour is unchanged.

| Line (old) | Change | Reason |
|---|---|---|
| 36 | `from_raw_parts_mut(hash_return...)` wrapped in `unsafe {}` | unsafe op inside unsafe fn |
| 39 | `from_raw_parts(v1...)` wrapped in `unsafe {}` | unsafe op inside unsafe fn |
| 45 | `from_raw_parts_mut(buf...)` wrapped in `unsafe {}` | unsafe op inside unsafe fn |
| 63 | `sendto(...)` wrapped in `unsafe {}` | unsafe op inside unsafe fn |
