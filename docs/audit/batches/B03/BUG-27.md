# B03 BUG-27: magnet metadata (COORD 9)

## Changes (commit on B03-BUG-27)
- `crates/libtransmission/src/torrent_magnet.rs:44-46` `MaxMetadataSize` (64 MiB); `:66` `is_valid_metadata_size` returns `size > 0 && size <= MaxMetadataSize` (A07-B2). DEV torrent_magnet.109. Callers unchanged (peer_msgs.rs:2973, torrent_magnet.rs maybe_start_metadata_transfer).
- `crates/libtransmission/src/magnet_metainfo.rs:~620` `info_hash2_str_ = tr_sha256_to_string(&info_hash2_)` right after the btmh hash is parsed (A07-B8). DEV magnet_metainfo.004.
- `crates/libtransmission/src/magnet_metainfo.rs:287-288` base32 lookup via `Base32Lookup.get()`, out-of-table byte skipped (UB-magnet_metainfo-001). DEV magnet_metainfo.005.

## Tests
- `torrent_magnet_test::is_valid_metadata_size_rejects_sizes_above_the_cap` (A07-B2)
- `tests::magnet_metainfo_test::hybrid_magnet_sets_info_hash2_string` (A07-B8)
- `magnet_metainfo::u4c_signedness_tests::base32_to_sha1_skips_out_of_table_bytes` (UB-magnet_metainfo-001). Before-run was under the name `base32_out_of_table_tests::...`; the test was moved into the existing u4c module afterwards so that no new `unsafe` block is added.
- Not added: the LTEP-level peer test (plan test B). The unit test covers the gate both callers use.

## Evidence
- Before (fix reverted): `ci-logs/gr-B03-BUG-27-before.log`: 3 failed. Base32 panics at magnet_metainfo.rs:287 (index out of bounds); hybrid test fails at magnet_metainfo_test.rs:194; cap test fails at torrent_magnet_test.rs:224.
- After: `ci-logs/gr-B03-BUG-27-after.log`: 3 tests `... ok`.
- G0: `ci-logs/ci-B03-BUG-27.log` ends `CI PASSED`. Lib tests 762 passed, 0 failed, 14 ignored; summed over all test binaries 839 passed, 0 failed, 14 ignored (836 baseline + 3 new). count-unsafe TOTAL=3830, MISSING 0. devcheck findings 0.

## Record rows (already on branch, per D-625 / D-1202)
- DEVIATIONS.md: torrent_magnet.109, magnet_metainfo.004, magnet_metainfo.005 (category p6-fix).
- UPSTREAM_BUGS.md: "## Fixed in audit" entry for UB-magnet_metainfo-001.
- DECISIONS.md: D-1204 (number as assigned by the OWNER ruling; COORD may renumber).
