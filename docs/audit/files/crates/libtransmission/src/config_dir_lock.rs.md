# crates/libtransmission/src/config_dir_lock.rs
lines: 136 | unsafe: 0

## BUG?
- crates/libtransmission/src/config_dir_lock.rs:122 — `let _ = this.lock_.try_acquire();` discards the acquisition bool; a failed acquire is observable only later through `status()`, which matches the upstream `(void)lock_.try_acquire()` at line 121.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/config_dir_lock.rs:109 — `sv!("lock")` wrapping a `&[u8]` constant is a C++ `string_view` idiom; `b"lock"` is the direct form.
- crates/libtransmission/src/config_dir_lock.rs:119 — `tr_pathbuf::new__2((&config_dir, &b'/', &LockFilename)).operator_string_view()` is a C++ builder-and-view call; `[config_dir, b"/", LockFilename].concat()` or a path join expresses the same join.
- crates/libtransmission/src/config_dir_lock.rs:128 — the free function `tr_configDirIsContended` keeps the C++ camel-case name; a snake_case name would read as idiomatic, but renaming touches the caller at crates/daemon/src/daemon.rs:1727 and 1748.

## DRY / YAGNI / KISS
- TEST-ONLY: crates/libtransmission/src/config_dir_lock.rs:55 — `is_held()` has no production caller; its only uses are crates/libtransmission/src/tests/config_dir_lock_test.rs:36 and 54.

## COMPLEXITY
- none

## REWRITE?
no — A 136-line thin wrapper around the lock file; the items above are naming and one discarded result, with nothing structural to change.
