# UNS-13a file layer on std: fixer note (worker C24-FILE, branch C24-FILE)

Base: commit "BUG-38: file_posix/inout slice API" (9e88a28c). Only `file_posix.rs` and `tests/bug36_regress.rs` change; `file.rs` and `inout.rs` were already reduced by BUG-38 (file.rs 2 -> 0 there).

## What changed (all in `file_posix.rs`; the `tr_sys_*` names and signatures are unchanged)
- Private helpers at the top: `os_errno` (records the errno of a failed std call, so callers and `tr_error` read the same errno as before), `bytes_path`, `c_path` (raw C-string path of the raw-pointer entry points), `with_fd` (a `ManuallyDrop<File>` view of a descriptor, EBADF for fd < 0), `create_from_template` + `temp_suffix`, `mkdir_mode`, `DirHandle`, and one safe wrapper per call std lacks.
- std now backs: `path_exists` (`metadata`), `path_get_info` (`metadata` / `symlink_metadata`, `MetadataExt`), `path_is_same` (`dev`/`ino`), `path_resolve` (`canonicalize`), `path_rename` (`rename`), `path_remove` (`remove_file`, then `remove_dir` on EISDIR, as `remove(3)`), `file_open` (`OpenOptions`, the non-access bits go through `custom_flags`, `mode`), `file_open_temp` / `dir_create_temp` (create_new loop on the trailing XXXXXX), `file_read/write` (`Read/Write for &File`), `read_at/write_at` (`FileExt`), `file_truncate` (`File::set_len`), `dir_get_current` (`current_dir`), `dir_create` and `tr_mkdirp_` (`DirBuilder::mode`), the copy fallback's `lseek` (`Seek`), and `flock` as a struct literal.
- Directory handles: `tr_sys_dir_open` returns a leaked `Box<DirHandle>` (std `ReadDir` + the last name) as `tr_sys_dir_t`; `tr_sys_dir_read_name` returns "." and ".." first (std omits them; readdir returned them), then the entries; `tr_sys_dir_close` drops the box.
- Stays libc, each in one small wrapper with SAFETY (D-3000, no rustix): `copy_file_range`, `close` (std cannot report it), `fallocate64`, `posix_fallocate`, `posix_fadvise`, the OFD `fcntl` lock (`lock_ofd`). `quotactl`/`statvfs` live in `file_capacity.rs`, not in this unit's files.
- No `*mut c_void` buffer, `getcwd`, `realpath`, `mkstemp`, `mkdtemp`, `opendir/readdir/closedir`, `stat/lstat`, `access`, `rename`, `remove`, `open`, `lseek`, `ftruncate`, `read/pread/write/pwrite`, `mkdir` call remains.

## Tests
- Acceptance suites, all passing in `cargo test -p libtransmission -p daemon` (946 lib tests, 4 daemon tests; log `ci-logs/C24-UNS-13a-libtests.log`): file_test, copy_test, rename_test, move_test, remove_test, open_files_test, bug36_regress, utils tests (and the rest of the lib).
- New (not translated): `bug36_regress::uns13a_temp_templates_follow_mkstemp_rules`, `uns13a_dir_read_name_still_lists_dot_entries`, `uns13a_errors_keep_the_c_messages`. No GR before/after log: no behaviour change intended; the three tests pin the rebuilt parts.

## Behaviour differences (candidates for DEV rows; none written here)
- `file_posix.102` (d_name via `addr_of!`): the row text is obsolete, the tag now sits on the `DirHandle` branch of `tr_sys_dir_read_name`; withdraw or reword.
- Directory listing order: "." and ".." first, then std's order (readdir order of the rest is unchanged by std).
- A path with an embedded NUL fails with EINVAL (the C versions truncated at the NUL, `tr_pathbuf` copies likewise); `tr_sys_path_get_info` and `tr_sys_dir_create` take `&[u8]` paths.
- `file_open` and `file_read/write` go through std: std retries `open(2)` on EINTR (`read`/`write` do not retry); std opens with `O_CLOEXEC` always (the code already set it).
- `file_open_temp`: descriptor now has `O_CLOEXEC` (glibc `mkstemp` does not set it); tries up to 10 000 random names and then fails with EEXIST; a template not ending in "XXXXXX" fails with EINVAL (as `mkstemp`).
- `dir_close` cannot report a `closedir` error (std drops the `ReadDir`); it always returns true for a live handle.
- `path_remove` relies on unlink returning EISDIR for a directory (Linux).

## DEFERRED
- DEFERRED: verify.rs:437 switch to `tr_sys_file_read_at_slice`, then drop the raw-pointer `tr_sys_file_read_at` (from BUG-38).
- `file_capacity.rs` (`getmntent`, `quotactl`, `statvfs`) is not in this unit's file list and is untouched.

## Unsafe counts (`sh scripts/count-unsafe.sh`, exit 0, no SAFETY offenders)
- file_posix.rs 39 -> 12 (original base 40 -> 12); file.rs 0 -> 0 (2 at base); inout.rs 5 -> 5.
- TOTAL 3713 (base) -> 3700 (after BUG-38) -> 3675 (after UNS-13a).

## Checks
- `cargo fmt --all -- --check`, `cargo clippy -p libtransmission -p daemon --all-targets -- -D warnings`, line-check on `file_posix.rs`, devcheck (0 findings): clean.
