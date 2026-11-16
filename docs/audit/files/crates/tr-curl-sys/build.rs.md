# crates/tr-curl-sys/build.rs
lines: 98 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/tr-curl-sys/build.rs:50-52,69-71,90-92 — three `for x in [...] { b = b.allowlist_*(x); }` loops reassign the builder one call at a time; a `fold` or a single chained call reads more directly.

## DRY / YAGNI / KISS
- crates/tr-curl-sys/build.rs:50-92 — the function, type and variable allowlists are three parallel loops with the same shape; one helper taking the kind and the names would remove the repetition.

## COMPLEXITY
- none

## REWRITE?
no — a linear build script that only configures bindgen allowlists.
