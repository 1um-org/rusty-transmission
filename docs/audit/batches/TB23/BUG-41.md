# BUG-41 compact codecs, blocklist, mime table, DHT slices (TB23, track B, D-2900)

## Cause
Upstream-inherited and new findings NW-B1, NW-B4, NW-B5, NW-B6, NW-B7 and UB-blocklist-002: compact peer codecs read a fixed count from a bare pointer (over-read on short input), the mime table was sorted with localeCompare so bytewise lookup missed suffixes, a blocklist .bin was re-read on every contains(), read errors were treated as end of file, if_nametoindex 0 was a valid index, and a .bin name without its suffix sliced out of range. tr_pex and DHT paths used raw pointer and count pairs (peer-mgr review, NW-B1 shape).

## Fix
Code commit e7324635 (17 files, parent aef4dc80), summarised in docs/audit/batches/TB23/BUG-41-fixer-note.md. Compact readers take &[u8] and return Option<(T, rest)>; writers append to Vec<u8>; display_name borrows from its out buffer; tr_netSetCongestionControl takes &CStr; blocklist gains a loaded_ flag, logged read errors and strip_suffix; mime table sorted bytewise (x_b, x_t after x3dz); DHT values callback and ut_pex/yourip use slices. getSiteName gets bounded slicing with no behaviour change (D-2901).

## Records
- DEVIATIONS.md: DEV net.025, net.026, net.027, net.028, net.029, peer_mgr.665, peer_msgs.476, tr_dht.029, blocklist.103, blocklist.104, blocklist.105, blocklist.106, mime_types.001 (one row per anchor id)
- UPSTREAM_BUGS.md: "Fixed in audit (BUG-41)": UB-blocklist-002, NW-B4, NW-B5, NW-B6, NW-B7. UB-web_utils-001 is NOT-A-BUG and gets no entry.
- LEDGER.csv: no row (the fixer note asks for none)
- DECISIONS.md: D-2900 (fix), D-2901 (getSiteName hardening), D-2910 (files released by OWNER)

## Tests and evidence
- Regression tests (GR): Utils_bug41_mime_table_is_sorted_bytewise, Utils_bug41_every_mime_suffix_maps_to_its_type (behavioural); BlocklistTest_bug41BinFileIsLoadedOnce, BlocklistTest_bug41SaveNewRejectsBinFileWithoutSuffix (behavioural); NetTest_bug41_from_compact_short_input_is_none, NetTest_bug41_display_name_writes_into_out (type-level, old API does not compile); NetTest_bug41_nametoindex_zero_is_none, BlocklistTest_bug41ReadErrorIsNotEndOfFile (helper, type-level).
- Before: ci-logs/gr-TB23-BUG-41-before.log (behavioural failures, then compile errors on the old API). After: ci-logs/gr-TB23-BUG-41-after.log (bug41 8/8 ok; touched-module tests 190 passed, 0 failed).
- getSiteName: no GR (ASCII host, offset always in range); pin test web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host kept.
- unsafe in touched files 825 -> 763 (per file in the fixer note); none grows.
- Fixer note: docs/audit/batches/TB23/BUG-41-fixer-note.md
