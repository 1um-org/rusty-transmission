# UNS-15 rest (tzset in log.rs tests), B79-2, branch B79-U15

Cause: `time_str_tests` called `extern "C" fn tzset()` in two `unsafe` blocks to make libc re-read TZ after `EnvGuard::set`.

Change (crates/libtransmission/src/log.rs, module `time_str_tests` only): the test re-runs itself in a child process (`current_exe() --exact log::time_str_tests::time_string_matches_upstream_fmt_format --nocapture --test-threads=1`) with TZ and a marker env var set in the child's environment; libc reads TZ at first use, so no tzset. One child per TZ ("XXX-5:30", "UTC"). The parent asserts exit status success AND "1 passed" in the child's stdout (a wrong path would run 0 tests and exit 0). No unsafe was moved anywhere: the process env is never mutated, so `EnvGuard` is no longer used here.
Unsafe: scripts/count-unsafe.sh TOTAL 1862 -> 1860 (-2, test code in log.rs). The `extern "C"` block is gone too.
Platform: verified in the dev container (Linux). Not run on macOS host (needs the upstream tree for a host build; std::process::Command + current_exe is portable and TZ is read by libc at first use there too).

## Test-change table (D-697)
All `assert_eq!` expected strings are byte-identical; they only moved into the child branches.
| file:line | old | new | reason |
|---|---|---|---|
| log.rs:868-870 | `extern "C" { fn tzset(); }` | removed | FFI no longer needed |
| log.rs:878-897 | (none) | consts `CHILD_MARKER`, `TEST_PATH`, fn `run_child_with_tz` | spawn the child |
| log.rs:900 (old 880-881) | `let _tz = EnvGuard::set("TZ","XXX-5:30");` + `// SAFETY` + `unsafe { tzset() };` | `match std::env::var(CHILD_MARKER)` branch `Ok("XXX-5:30")`; TZ comes from the child env | no env mutation, no tzset |
| log.rs:904-906 | 3 asserts at fn top level | same 3 asserts inside the `"XXX-5:30"` arm | run in the child |
| old 888-891 | `let _utc = EnvGuard::set("TZ","UTC");` + `unsafe { tzset() };` | `Ok("UTC")` arm | as above |
| log.rs:909 | `assert_eq!(render(1_700_000_000_000), "2023-11-14T22:13:20.000+0000");` | same, in the `"UTC"` arm | run in the child |
| log.rs:911-913 (old 892-899) | two-arg-form checks inline | unchanged lines, moved into `fn time_str_two_arg_form()` called from the UTC arm | keep them in the child (so they still run) |
| log.rs:914-917 | (none) | `Err(_)` arm: parent runs both children | driver |

## Runs
Log ci-logs/uns15-B79-2.log: pass; deliberate break (`.123` -> `.124` in the XXX-5:30 assert) fails with left/right output and "child with TZ=XXX-5:30 failed"; reverted, passes; `cargo fmt --all --check` rc 0. Load 1-min 7.5-17 (not load-sensitive). Slot heavyB5 released.
