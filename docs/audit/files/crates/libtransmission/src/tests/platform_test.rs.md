# crates/libtransmission/src/tests/platform_test.rs
lines: 235 | unsafe: 20

## BUG?
- crates/libtransmission/src/tests/platform_test.rs:53 — the tests mutate process-global environment with setenv and unsetenv from parallel test threads with no lock in this file, racing each other and any getenv in other tests; a panic before the matching unsetenv also leaves the variable set for later tests.
- crates/libtransmission/src/tests/platform_test.rs:120-121,125 — upstream gates the XDG config-dir test with `!defined(__APPLE__)` and the port drops that guard, so the test runs on macOS, where upstream excludes it.
- crates/libtransmission/src/tests/platform_test.rs:208-209,212 — upstream gates the XDG_DATA_HOME web-client test with `!defined(BUILD_MAC_CLIENT)` and the port drops that guard, so the test runs in mac builds where upstream excludes it.

## UNSAFE
- crates/libtransmission/src/tests/platform_test.rs:53,56,68,71,82,94,105,116,128,140,149,152,157,169,181,188,197,204,215,231 — removable-with-refactor (one set and one unset helper holding a single unsafe block, or std::env::set_var and remove_var where the edition makes them safe) — each block is only a libc setenv or unsetenv call with a NUL-terminated literal, repeated 20 times.

## RUSTIFY
- crates/libtransmission/src/tests/platform_test.rs:53-231 — environment variables are converted String to CString to pointer for each libc call; std::env takes OsStr directly.
- crates/libtransmission/src/tests/platform_test.rs:222 — `TR_SYS_DIR_CREATE_PARENTS.0 as i32` passes a flag as its raw integer; a typed flags value avoids the cast.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/platform_test.rs:9 — `use libc;` is redundant, since `libc::` paths resolve through the extern prelude throughout the file.
- crates/libtransmission/src/tests/platform_test.rs:53,68,71,82,94 — the set and unset pair is repeated across all tests; see the UNSAFE helper.

## COMPLEXITY
- none

## REWRITE?
no — each test is straight-line environment setup; the env helper covers it locally.
