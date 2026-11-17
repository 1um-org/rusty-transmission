# C10 BUG-37: file capacity (DISKIO-B7, B8, B9)

## Changed
- `file_capacity.rs`: getdev/getfstype/getblkdev (getmntent FFI) replaced by `parse_mounts`, `unescape_mount_field`, `mount_for` (exact dir, then ancestors, ends at `/`) and `read_mounts`. `tr_device_info_create` uses `mount_for`.
- `quota_capacity` (pure, saturating, u64) used by `getquota`; statvfs product saturates. `quotactl` and `statvfs` remain FFI.
- unsafe lines in file_capacity.rs: 16 before, 4 after.

## Rows added
- DEVIATIONS: file_capacity.003 (mount lookup), file_capacity.004 (saturating quota).
- DECISIONS: D-1640..D-1644.

## Tests (crates/libtransmission/src/file_capacity.rs, mod bug37_mount_quota_tests)
- mount_for_exact_dir_with_unescaped_space, mount_for_unescapes_tab_and_backslash, mount_for_picks_longest_ancestor, mount_for_probes_root_mount (DISKIO-B8), quota_capacity_saturates (DISKIO-B9), get_capacity_eight_threads_match_single_thread (8 threads x 20 calls).

## Evidence
- Before: ci-logs/gr-C10-BUG-37-before.log (rc 101): the new tests do not compile against the original code (16 errors, `mount_for`/`quota_capacity` not found).
- After: ci-logs/gr-C10-BUG-37-after.log (rc 0): `file_capacity`: 9 passed, 0 failed.
- clippy -D warnings: ci-logs/clippy-C10-BUG-37.log (rc 0). fmt --check: ci-logs/fmt-C10-BUG-37.log (rc 0).
