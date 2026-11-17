# A11 BUG-47: subprocess via std (D-1709)

Base 76292ae, branch A11-BUG-47.

## What changed
- crates/libtransmission/src/subprocess_posix.rs: `tr_spawn_async(argv: &[&[u8]], env, work_dir) -> Result<(), tr_error>` builds a `std::process::Command` (args, env, current_dir), spawns it, and starts one waiter thread per child (`child.wait()`). The SIGCHLD handler, `waitpid(-1)`, `signal()`, pipe/fork/child-errno code are removed. Errors use the existing `tr_strerror` via the same "Child process setup failed: ... (code)" message. Empty argv returns EINVAL.
- crates/libtransmission/src/torrent.rs:3668-3722 (caller, script argv `[script.as_slice()]`, `&cmd`); test module untouched.
- crates/libtransmission/src/tests/subprocess_test.rs: the six existing tests build `&[&[u8]]` argv instead of C pointer arrays (same assertions); new `#[test] spawn_async_does_not_reap_foreign_child` (line ~602).
- DEVIATIONS.md: DEV subprocess_posix.003, subprocess_test.003, torrent.253; WITHDRAWN subprocess_posix.001 and .002 (tags removed by the rewrite).
- DECISIONS.md: D-1709.

## Tests
- Regression: `tests::subprocess_test::spawn_async_does_not_reap_foreign_child`. Before (base code, same test using the old pointer API): FAILED, "foreign child was reaped by tr_spawn_async's SIGCHLD handler: Err(Os { code: 10, ... "No child processes" })" -> ci-logs/gr-A11-BUG-47-before.log.
- After: ci-logs/gr-A11-BUG-47-after.log: 7 passed (6 SpawnAsync* + the regression test), 0 failed.

## Gates
- clippy `-D warnings --all-targets`: exit 0, no warnings (ci-logs/a11-BUG-47-clippy.log).
- fmt --check: exit 0.
- devcheck: 0 findings.

## Unsafe counts
- subprocess_posix.rs: 20 before, 1 after (the remaining one is the tr_strerror/cstr_to_sv SAFETY block).
