# crates/libtransmission/src/tests/utils_test.rs
lines: 590 | unsafe: 8

## BUG?
- crates/libtransmission/src/tests/utils_test.rs:287 — `tr_rand_buffer(buf.as_mut_ptr() as *mut c_void, buf.len())` is called outside any `unsafe` block with a raw pointer and length, so it is a safe function taking raw parts; any safe caller can pass a dangling or short pointer.
- crates/libtransmission/src/tests/utils_test.rs:268 — `EXPECT_NE!(std::ptr::null::<u8>(), out.as_ptr())` is vacuous because a slice's `as_ptr()` is never null; the upstream `EXPECT_NE(nullptr, out.data())` at the same point is meaningful only for an empty vector, so this check does not test what it claims.
- crates/libtransmission/src/tests/utils_test.rs:414,425,436 — `unsetenv`/`setenv` mutate the process environment while parallel test threads may read it (a data race in libc), and `TR_TEST_ENV` is left set to `135` after line 436 with no restore.

## UNSAFE
- crates/libtransmission/src/tests/utils_test.rs:395,397 — removable-trivially (search the `Vec<u8>` for `nan`/`NaN` with a safe byte-slice substring check, replacing both `libc::strstr` calls) — the `c_str` copy and raw `strstr` add nothing a safe search does not.
- crates/libtransmission/src/tests/utils_test.rs:410 — removable-with-refactor (make `tr_env_key_exists` take `&[u8]` like `tr_env_get_string` and keep the key as a byte-slice literal) — converts a C literal pointer back to a slice only to pass it to other helpers.
- crates/libtransmission/src/tests/utils_test.rs:414,425,436 — FFI-required — libc `unsetenv`/`setenv` must mutate the real process environment that `tr_env_*` reads.
- crates/libtransmission/src/tests/utils_test.rs:492 — removable-trivially (use `&buf[..]` or `buf.as_slice()`) — `slice_from_raw_parts` over `buf.as_ptr()` and `buf.len()` reconstructs what the safe slice already gives.
- crates/libtransmission/src/tests/utils_test.rs:562 — removable-trivially (pass `&[]`, the view `strlen` gives for the NUL-only C string at 553-562) — the block only builds an empty `&[u8]` from a one-byte `c_char` on the stack.

## RUSTIFY
- crates/libtransmission/src/tests/utils_test.rs:283-293 — `{ let mut i = 0; while i < 1000 { ... i = i.wrapping_add(1); } }` is `for _ in 0..1000` (the `wrapping_add` is unnecessary).
- crates/libtransmission/src/tests/utils_test.rs:299-315 — the `tostring` closure takes `&Vec<i32>` and writes through `bwrite!` into a `Vec<u8>`; an `&[i32]` parameter and a `map(...).collect` join are the idiomatic form.
- crates/libtransmission/src/tests/utils_test.rs:162-183 — `tr_strv_sep__3(&mut sv, Delim)` is a C++ out-parameter on the string view; returning `(token, rest)` or using `split_once` is the idiomatic form.
- crates/libtransmission/src/tests/utils_test.rs:100-120,498 — `tr_strv_starts_with__2` and `tr_sys_path_remove__2` are C++ overloads mangled to `__N` suffixes; one generic function over `AsRef<[u8]>` removes the suffixes.
- crates/libtransmission/src/tests/utils_test.rs:504 — `filename.operator_assign(...)` is a C++ operator name; a plain `set`/`assign` method is idiomatic.
- crates/libtransmission/src/tests/utils_test.rs:417,427,438 — `tr_env_key_exists(test_key)` takes a raw `*const c_char` while `tr_env_get_string` at 419,430 takes `&[u8]` in the same test; one key type across both helpers is clearer.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/utils_test.rs:66-151 — the `trStrv*` tests are long lists of identical `EXPECT_TRUE!(f(sv!(a), sv!(b)))` lines; a table of `(input, needle, expected)` cuts the file by about half without changing coverage.
- crates/libtransmission/src/tests/utils_test.rs:236-237,246-247,260-261,271-272 — the idempotence check `EXPECT_EQ!(out, tr_strv_replace_invalid(&out, 0xFFFD))` is repeated four times; a helper covers all four.
- crates/libtransmission/src/tests/utils_test.rs:102,104 — identical assertions `tr_strv_starts_with__2(sv!("this is a strin"), sv!("this is a string"))` (also duplicated upstream at 101/103); one copy is enough.
- crates/libtransmission/src/tests/utils_test.rs:216,223 — `r#in` is set to `"hello world"` at 216 and reassigned to the same literal at 223 with no change in between.
- crates/libtransmission/src/tests/utils_test.rs:587-588 — `tr_truncd(f64::NAN, 2)` and `tr_truncd(-f64::NAN, 2)` are each called twice in the same assertion; binding each result once is simpler.
- crates/libtransmission/src/tests/utils_test.rs:370-384 — the `truncd` cases are repeated `bformat!` lines; a table of `(value, digits, expected)` matches the style of the other tests.

## COMPLEXITY
- none

## REWRITE?
no — a direct port of table-style unit tests; the fixes are removing the unsafe pointer casts, a few idiomatic loops and helpers, and making the env and `tr_rand_buffer` calls sound.
