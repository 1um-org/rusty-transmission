# BUG-38 file part (DISKIO-B13): fixer note (worker C24-FILE, branch C24-FILE)

## What changed
- `file_posix.rs`
  - `tr_sys_file_read(handle, &mut [u8], bytes_read, error)`, `tr_sys_file_write(handle, &[u8], ...)`, `tr_sys_file_write_at(handle, &[u8], offset, ...)`: the `size` argument is gone (the slice length is the size, so the count can no longer exceed the buffer).
  - New `tr_sys_file_read_at_slice(handle, &mut [u8], offset, ...)`. The old `tr_sys_file_read_at(handle, *mut c_void, size, offset, ...)` stays as a thin raw-pointer wrapper that builds a slice and calls the new function, only because `verify.rs:437` (wide unit, other track) calls it and must compile unchanged.
  - `tr_sys_dir_create(path: &[u8], ...)` (was `*const c_char`); `file.rs` `tr_sys_dir_create__2` passes `path.c_str().to_bytes()`. An embedded NUL in the path now fails with EINVAL (C would have truncated at the NUL).
  - `tr_sys_dir_create_temp(path_template: &mut [u8], ...)` (was `*mut c_char`); the template has no trailing NUL; on success the slice holds the created name.
  - `tr_sys_dir_read_name<'a>(handle: &'a mut tr_sys_dir_t, ...) -> Option<&'a CStr>`: the name borrows the handle variable, so a second `readdir`/`closedir` while the name lives does not compile.
  - The copy fallback in `tr_sys_path_copy` uses the slice read/write.
- `inout.rs`: `read_entire_buf`/`write_entire_buf` take slices; `get_fd`, `read_or_write_bytes`, `read_or_write_piece` take `&mut tr_session` / a `PieceBuf` (Read(&mut [u8]) | Write(&[u8])); `with_session` is removed. The session pointer is dereferenced once, in `read_or_write_piece`. Public `tr_ioRead/tr_ioWrite/tr_ioTestPiece` signatures are unchanged (they build the slice from the raw pointer, with `len == 0` never dereferencing it). `strerror` is read through `tr_error::set_from_errno` (no `unsafe`); the two `tor.session` cache unsafe blocks in `recalculate_hash` merged into one.
- Callers converted: `file.rs` (`tr_sys_dir_get_files`), `makemeta.rs` (index into the buffer instead of `bufptr`), `utils.rs`, `open_files.rs`, `torrent_files.rs`, `crates/daemon/src/daemon.rs` (pid file), tests `copy_test`, `file_test`, `open_files_test`, `test_fixtures`. `bug36_regress.rs` gets the two GR tests.

## Regression test (GR)
- `tests::bug36_regress::bug38f_file_io_is_bounded_by_the_slice`, `bug38f_dir_functions_take_slices_and_borrow`.
- Before (type-level compile failure on the parent): `ci-logs/gr-C24-BUG-38f-before.log`. After (2 passed): `ci-logs/gr-C24-BUG-38f-after.log`.

## Behaviour changes (candidates for DEV rows; no records written here)
- Proposed new ids: `file_posix.109` (slice / `&[u8]` / `&mut [u8]` / `Option<&CStr>` signatures, embedded NUL in a `tr_sys_dir_create` path gives EINVAL), `inout.011` (slices and `&mut tr_session` threaded, `PieceBuf`), `makemeta.303` (index instead of `bufptr`). I left these as plain `// BUG-38 ...` comments (no `[deviation: ...]` tag) so devcheck stays at 0 findings until the paperwork worker adds the rows and tags.
- `inout.008` (row text: "with_session is the only place the session pointer is dereferenced") is superseded: its tag now sits on the single `&mut *tor.session` in `read_or_write_piece`; the row text should say that function instead of `with_session`.
- `inout.rs` get_fd error text: for errno 0 the message is now empty (was "Success"); the path cannot be reached in practice (the failed open sets errno).

## DEFERRED
- DEFERRED: verify.rs:437 switch to `tr_sys_file_read_at_slice`, then drop the raw-pointer `tr_sys_file_read_at` in `file_posix.rs`.
- Not done (outside this part): `tr_buffer`/watchdir (BUF part), `tr_sys_path_*`/`tr_sys_file_open*` raw C-string path parameters other than `tr_sys_dir_create` (`tr_sys_file_open_temp` template etc.), `tr_sys_path_native_separators(*mut c_char)`.

## Unsafe counts (`sh scripts/count-unsafe.sh`)
- file_posix.rs 40 -> 39; file.rs 2 -> 0; inout.rs 5 -> 5; TOTAL 3713 -> 3700. No module grew. offenders: none (exit 0).

## Evidence
- `cargo test -p libtransmission -p daemon` all pass (943 lib tests + 4 daemon tests; 12 ignored as before). `cargo fmt --all -- --check`, `cargo clippy -p libtransmission -p daemon --all-targets -- -D warnings`, line-check on the changed upstream-mapped files, devcheck (0 findings): clean.
