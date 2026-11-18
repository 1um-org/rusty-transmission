# UNS-13a: file layer on std (records)

Branch C24-FILE, code commit 06c3dd94, records commit "UNS-13a: records". Fixer note: UNS-13a-fixer-note.md.

## What
- file_posix.rs: the tr_sys_* names and signatures are unchanged; the bodies use std (metadata, OpenOptions, FileExt, DirBuilder, canonicalize, rename, remove_file, read_dir, current_dir, Seek, set_len).
- Directory handles: DirHandle (std ReadDir + last name) behind tr_sys_dir_t; tr_sys_dir_read_name yields "." and ".." first.
- Temp names: create_from_template (create_new loop on the XXXXXX suffix, O_CLOEXEC).
- Kept as libc, each in one small wrapper with SAFETY (D-3000, rustix not adopted): copy_file_range, close, fallocate64, posix_fallocate, posix_fadvise, the OFD fcntl lock.
- Not touched: file_capacity.rs (quotactl, statvfs, getmntent), not in this unit's file list.

## Rows (DEVIATIONS.md)
- file_posix.110 (dot entries first), file_posix.111 (embedded NUL gives EINVAL), file_posix.112 (temp names: create_new loop, O_CLOEXEC, EINVAL template), file_posix.113 (dir_close cannot report errors), inout.012 (get_fd message empty for errno 0).
- Anchors: file_posix.rs (bytes_path, create_from_template, dir_read_name, dir_close).

## Tests
- New pins (not translated): bug36_regress::uns13a_temp_templates_follow_mkstemp_rules, uns13a_dir_read_name_still_lists_dot_entries, uns13a_errors_keep_the_c_messages.
- No GR before/after log: no behaviour change intended beyond the listed rows.
- Acceptance suites pass: ci-logs/C24-UNS-13a-libtests.log (946 lib tests, 4 daemon tests); the C24 check run is in ci-logs/devcheck-C24-FILE.log and the test line in the report.

## Unsafe (scripts/count-unsafe.sh, exit 0, no SAFETY offenders)
- file_posix.rs 39 -> 12 (base 40 -> 12); file.rs 0 -> 0; inout.rs 5 -> 5.
- TOTAL 3713 (base) -> 3700 (BUG-38) -> 3675 (UNS-13a).

## Deferred
- verify.rs:437 to tr_sys_file_read_at_slice, then drop the raw tr_sys_file_read_at (from BUG-38).
- file_capacity.rs not in this unit's file list.
