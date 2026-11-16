# crates/libtransmission/src/tests/config_dir_lock_test.rs
lines: 133 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/config_dir_lock_test.rs:62,118 — paths are built by byte concatenation (`[this.sandboxDir(), b"/missing".to_vec()].concat()`) instead of a path join helper; a join would read more clearly.
- crates/libtransmission/src/tests/config_dir_lock_test.rs:120 — `TR_SYS_DIR_CREATE_PARENTS.0 as i32` unwraps a flag type to a raw integer at the call site; the flag set should be passed as typed.
- crates/libtransmission/src/tests/config_dir_lock_test.rs:49 — `tr_config_dir_lock__Status::Contended` keeps the C++ double-underscore enum flattening in the Rust name.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/config_dir_lock_test.rs:36,44,49,54,72,79,90,110,123 — `tr_config_dir_lock::new(&this.sandboxDir())` is repeated nine times; a helper that takes the fixture would shorten each test.
- crates/libtransmission/src/tests/config_dir_lock_test.rs:46,74,92,125 — the same `ASSERT_TRUE!(held.is_held())` guard appears four times.
- crates/libtransmission/src/tests/config_dir_lock_test.rs:87,95,105,107 — `tr_configDirIsContended(&this.sandboxDir())` is repeated four times with the same argument expression; a local binding would remove the repetition.

## COMPLEXITY
- none — all tests are straight-line with no branches.

## REWRITE?
no — small mechanical port; only helper extraction is needed.
