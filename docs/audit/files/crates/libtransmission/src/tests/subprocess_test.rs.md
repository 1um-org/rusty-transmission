# crates/libtransmission/src/tests/subprocess_test.rs
lines: 633 | unsafe: 6

## BUG?
- crates/libtransmission/src/tests/subprocess_test.rs:76-82 — the walk-up loop gives up after 8 iterations and silently returns whatever ancestor it reached, so a non-standard target layout yields a wrong helper path with no error.
- crates/libtransmission/src/tests/subprocess_test.rs:107 — `_ => false` treats a `read_until` I/O error the same as EOF, so a read failure passes the `EXPECT_FALSE(getline(...))` checks.
- crates/libtransmission/src/tests/subprocess_test.rs:131,145,526,530,579 — `as_mut_ptr() as *mut c_char` hands a Vec to a C-string function; `bformat!` (line 129), `tr_sys_dir_get_current` (line 143) and the clones at 524/528 do not guarantee a trailing NUL, so the callee can read past the end.
- crates/libtransmission/src/tests/subprocess_test.rs:425,428 — `libc::setenv` mutates the process environment while parallel test threads may read it; the SAFETY comment acknowledges this but does not avoid the race.

## UNSAFE
- crates/libtransmission/src/tests/subprocess_test.rs:311,446,516,569 — removable-with-refactor (`std::io::Error::from_raw_os_error(errno()).to_string()` in place of `strerror` + `cstr_to_sv`) — the raw `strerror` pointer only builds a failure message.
- crates/libtransmission/src/tests/subprocess_test.rs:425,428 — FFI-required — sets the environment the spawned child inherits; `std::env::set_var` is equally unsafe, so no removal is available.

## RUSTIFY
- crates/libtransmission/src/tests/subprocess_test.rs:93-109 — `getline` uses an out-parameter `&mut Vec<u8>` plus a bool return; returning `Option<Vec<u8>>` is the idiomatic form.
- crates/libtransmission/src/tests/subprocess_test.rs:165 — `waitForFileToBeReadable(path: &Vec<u8>)` takes `&Vec<u8>`; `&[u8]` is idiomatic and is what `ifstream_open` already takes.
- crates/libtransmission/src/tests/subprocess_test.rs:235,284-293,397-408,498,551,598 — argument lists are hand-built `[*const c_char; N]` arrays with a manual NULL sentinel; a slice of CStrings converted once would replace them.
- crates/libtransmission/src/tests/subprocess_test.rs:240,298,433,503,556,603 — `tr_error::new()` is an out-param filled by assignment inside a `match` on the `Result`; bind the `Result` and read the error from it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/subprocess_test.rs:240,298,433,503,556,603 — six identical `match tr_spawn_async(...) { Ok(()) => true, Err(e) => { error = e; false } }` blocks; one helper covers all of them.
- crates/libtransmission/src/tests/subprocess_test.rs:308-312,443-447,513-517,566-570 — the same strerror-and-`is_some` check is repeated four times; extract one helper.
- crates/libtransmission/src/tests/subprocess_test.rs:316-342,451-482,521-535,574-584 — the `EXPECT_TRUE(getline)` / `EXPECT_EQ(line)` sequence is repeated across the four spawn tests; a helper taking the expected lines would shorten them.
- crates/libtransmission/src/tests/subprocess_test.rs:196-197 — `self_path_` duplicates `param`: SetUp at line 184 copies `GetParam()` into `self_path_`, so one field suffices.
- crates/libtransmission/src/tests/subprocess_test.rs:193-195 — `arg_dump_args_`, `arg_dump_env_`, `arg_dump_cwd_` are constant strings held as struct state; `const` byte slices would remove that state.
- crates/libtransmission/src/tests/subprocess_test.rs:181-187,214-216 — the inherent `SetUp` is only forwarded from the trait `Fixture::SetUp`; merge the two.
- crates/libtransmission/src/tests/subprocess_test.rs:65 — TEST-ONLY: `getTestProgramPath`, called only from the INSTANTIATE block at line 625.
- crates/libtransmission/src/tests/subprocess_test.rs:89 — TEST-ONLY: `ifstream_open`, a test helper used only by the spawn tests.
- crates/libtransmission/src/tests/subprocess_test.rs:93 — TEST-ONLY: `getline`, a test helper used only by the spawn tests.
- crates/libtransmission/src/tests/subprocess_test.rs:127 — TEST-ONLY: `buildSandboxPath`, used only by the spawn tests.
- crates/libtransmission/src/tests/subprocess_test.rs:141 — TEST-ONLY: `nativeCwd`, used only by SpawnAsyncCwdInherit.
- crates/libtransmission/src/tests/subprocess_test.rs:165 — TEST-ONLY: `waitForFileToBeReadable`, used only by the spawn tests.
- crates/libtransmission/src/tests/subprocess_test.rs:189 — TEST-ONLY: `SubprocessTest` fixture struct, used only by this file's tests.

## COMPLEXITY
- none

## REWRITE?
no — the file mirrors the upstream test structure; the duplication and idiom items are fixable in place.
