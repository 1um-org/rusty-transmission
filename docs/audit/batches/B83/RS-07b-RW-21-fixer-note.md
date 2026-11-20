# RS-07b (not done, reported) and RW-21 adds (done): fixer 85-4, cell B83

## Task A: RS-07b, `-1` sentinel as Option at the announcer API: NOT DONE (stopped per brief, no commit)
The `-1` unknowns are in `tr_tracker_view`, built by `trackerView` (announcer.rs ~3775-3782: `seederCount`, `leecherCount`, `downloadCount`,
`downloader_count`, each `saturate_count(x.unwrap_or(-1))`). The only RPC reader is rpcimpl.rs 595/616/621 (`stats_map.try_emplace(..., tracker.<field>)`).
The fields are `i32` in the `#[repr(C)] Copy` struct `tr_tracker_view` (transmission.rs 1929-1932, `new()` at 1961-1964), which is outside the allowed files.
Readers outside rpcimpl.rs/announcer.rs: tests announcer_test.rs 545-547, 766-768, 809-812 (`EXPECT_EQ(-1, v1.seederCount)`), rw20b_regress.rs (same, via `tr_announcerTracker`).
The other `-1` is `tr_announcerNextManualAnnounce() -> i64` (announcer.rs 2105, `[deviation: announcer.655]`): reader rpcimpl.rs 760 (`manual_announce_time`),
tests announcer_test.rs 507, rw20b_regress.rs 199/205 (`EXPECT_EQ(-1, ...)`). Changing either API needs edits in transmission.rs and those test files: reported, not edited.

## Task B: RW-21 adds (commit "B83 RW-21 adds: safe sitename/scheme reads in rpcimpl")
- New private fn `parsed_view_in(base, p: *const [u8]) -> &[u8]` in rpcimpl.rs: `(p as *const u8 as usize).checked_sub(base.as_ptr() as usize)`, `<*const [u8]>::len()`, `base.get(start..end)`; no unsafe. Empty or foreign view gives `b""`.
- sitename (make_tracker_vec): base = `tracker.announce.sv()`. Proof: announce_list.rs ~455-470 parses `announce_interned.sv()` and stores the result; tr_urlParse only cuts the input (host is a sub-slice, `getSiteName` returns host or a `host.get(top..)` sub-slice); interned strings keep their address when copied. Golden pins multi-level (a.b.co.uk -> "b"), IP (192.168.1.5), bracketed IPv6 ("[::1]"), localhost, mixed-case host ("Example").
- isCurlURL: base = the `url` argument the parse was made from.
- web_utils.rs, announce_list.rs, transmission.rs, announcer.rs: not touched.
- Golden test (new): tests/rs07b_sitename_golden.rs (+ one `pub mod` line in tests/mod.rs, forced). Captured on the unchanged code (before log), passes unmodified after. No existing test line changed, none removed.
- Tests before/after (`ci-logs/gr-B83-R4-before.log` / `-after.log`; filters rpc_test, api_compat_test, phase6_regress, rw22_regress, uns18_regress, rpcimpl::, rs06_rpcimpl, rs07b_sitename, announce_list, torrents_test): 100 passed, 2 ignored both times (the before run already includes the new golden).
- fmt `ci-logs/fmt-B83-R4.log` rc 0; clippy -D warnings (libtransmission, all targets) `ci-logs/clippy-B83-R4.log` rc 0; devcheck (`python3 tools/devcheck/devcheck.py /w` in the container) `ci-logs/devcheck-B83-R4.log` findings 0.
- ASan (`ci-logs/asan-B83-R4-groups.log`, `asan-B83-R4-rs07b.log`): rpcimpl clean rc 0; the session-fixture groups (api_compat_test, phase6, rs06, rw22, uns18, rpc_test, rs07b golden) pass but exit rc 1 with the leak class `LEAK-EXIT+LEAK(harness)`, the same class as for the untouched groups (api_compat_test, phase6_regress); not caused by this change, not counted as a pass for the cell gate (home: harness fixture leak).
- `git diff 25902279 -- rpcimpl.rs | grep '^[-+] *//[|@]'`: empty. Deviation tags kept; the two edited lines now carry the existing tags rpcimpl.507 / rpcimpl.503.
- Unsafe (ci-logs/unsafe-B83-R4-after.txt vs unsafe-B83-R-after.txt): rpcimpl.rs 30 -> 28 (2 removed, 0 moved); TOTAL 1752 -> 1750.
