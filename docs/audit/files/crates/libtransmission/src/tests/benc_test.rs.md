# crates/libtransmission/src/tests/benc_test.rs
lines: 205 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/benc_test.rs:201 — the `benc::parse` return value is discarded and only the `error` out-param is checked (line 203), so a false return without setting `error` would pass; C++ line 200 does the same, so this is a weak assertion carried over, not a divergence.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/benc_test.rs:47-54,198-203 — `tr_error` out-param with `None`/`Some(&mut error)` and `operator_bool()` mirror the C++ shape; `benc::parse` could return `Result<_, tr_error>` so the tests become `is_err()` checks.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/benc_test.rs:84,98,112,126,140,152 — six separate `impl ContextHandler` blocks each hold one callback; a single impl block would do.
- crates/libtransmission/src/tests/benc_test.rs:162-184 — the `benc::Handler` trait impl forwards each callback to an inherent method of the same name (84-160), which then forwards to `base`; two layers of indirection that could be the trait methods directly.
- crates/libtransmission/src/tests/benc_test.rs:79,186,190 — `benc::BasicHandler<MaxBencDepth>` is spelled three ways (the `ContextHandler__BasicHandler` alias, the field type, and the `new()` body); one alias would do.

## COMPLEXITY
- none

## REWRITE?
no — this is a 1:1 translation of three short tests; the handler indirection and error out-param are local cleanups, not a rewrite.
