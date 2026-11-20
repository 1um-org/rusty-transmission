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

## RS-07b done (fixer 85-6): `-1` sentinel as Option at the announcer API, mapped at RPC
- transmission.rs: `tr_tracker_view` `seederCount`, `leecherCount`, `downloadCount`, `downloader_count` are `Option<i32>` (`None` = unknown); `new()` keeps the old value as `Some(0)` (same default as before, only reached on the invalid-torrent path).
- announcer.rs: `trackerView` sets `tracker.<x>_count().map(saturate_count)` (None stays None; saturation unchanged); `tr_announcerNextManualAnnounce` returns `Option<i64>` (`None` when no tier is running, tag `[deviation: announcer.655]` kept, text updated); the BUG-55c doc example now returns `Option<i64>`.
- rpcimpl.rs: `.unwrap_or(-1)` at the RPC boundary only: download_count, downloader_count, leecher_count, seeder_count (make_tracker_stats_vec) and manual_announce_time.
- Golden first (tests/rs07b_trackerstats_golden.rs, new, + one line in tests/mod.rs): torrent-get `trackerStats` counts and `manualAnnounceTime` in JSON-RPC and legacy form, for unknown (all -1), real values (11/12/13/14, 3000 = minimum over running tiers) and a saturated count (2147483647). Captured and passing on the code before the change, unmodified after.
- Readers outside the file list: none (grep over crates/ and tools/; `cargo check --workspace --all-targets` rc 0, ci-logs/check-B83-R6.log). torrent.rs `tr_torrentTracker` only passes the struct through.
- Changed lines of existing tests (same meaning; `-1` becomes `None`, a value `x` becomes `Some(x)`):
  - announcer_test.rs 507 (`-1` to `None`, NextManualAnnounce, no running tier); 512 (`3000` to `Some(3000)`); 545-548 (`i32::MAX` to `Some(i32::MAX)` for seeder/leecher/download/downloader counts); 766-769 (11,12,13,14 to `Some`); 809, 810 (2, 3 to `Some`); 812 (`-1` to `None`, v1.seederCount unknown); 815 (`allowed` to `Some(allowed)`).
  - rw20b_regress.rs 199 (`-1` to `None`), 205 (`4242` to `Some(4242)`).
  - Reason for all: the fields and the function now return Option; asserted values unchanged.
- Tests before/after (filters announcer_test, rw20b_regress, tests::rpc_test, rw22_regress, rs06_rpcimpl, rs07b, rpcimpl::): 70 passed, 0 failed, 2 ignored both (`ci-logs/gr-B83-R6-t2-before.log` already contains the new golden, `-after.log`); doc tests `announcer` 10 passed (`doc-B83-R6.log`).
- fmt rc 0 (`fmt-B83-R6.log`), clippy -D warnings rc 0 (`clippy-B83-R6.log`), devcheck findings 0 (`devcheck-B83-R6.log`).
- ASan (`asan-B83-R6-groups.log`): rpcimpl clean; the session-fixture groups (announcer_test, rw20b_regress, rpc_test, rw22_regress, rs06, rs07b x2) pass with rc 1 = accepted LEAK(harness) class, same as before this change; not counted as a pass for the cell gate.
- 1:1 check: `git diff 25902279 | grep '^[-+] *//[|@]'` empty. Deviation tags kept (announcer.655 line rewritten with same tag).
- Unsafe (`unsafe-B83-R6-before/after.txt`, before includes the new golden file): announcer.rs 68 -> 68, rpcimpl.rs 28 -> 28, transmission.rs unchanged; removed 0, moved 0. The new golden test adds 2 test-only `unsafe` (a `raw()` deref and `onScrapeDone`, both with SAFETY, same pattern as announcer_test); TOTAL 1750 (after RW-21 adds) -> 1752 including them.

## Fix round 1 (review RS-07b-review1: F1, F2)
- F1: announcer.rs BUG-55c `compile_fail,E0308` example now returns `Option<i64>`, so the raw-pointer argument is the only error left. Proof: with `&tr_torrent` in that example (temporary variant) the compile_fail test FAILED (it compiles); log ci-logs/gr-B83-R7-doc-proof-variant.log. Restored to `*const tr_torrent`. Doc tests before/after: 10 passed (gr-B83-R7-doc-before.log, gr-B83-R7-doc-after.log).
- F2: rs07b_trackerstats_golden.rs no longer has its own `raw`/`impl_of`/unsafe scrape call; it uses `bug23_ref`, `bug23_announcer`, `rw20_scrape_done` from announcer_test.rs. Only change in announcer_test.rs: `pub(crate)` added to `bug23_ref`, `bug23_announcer`, `rw20_impl`, `rw20_scrape_done` (visibility only, no test line meaning changed). Golden assertions unchanged.
- Unsafe: TOTAL 1750 (production 1240, tests 510); the golden adds 0 (the 2 added sites removed, none moved).
- Tests: rs07b golden, announcer_test, rw20b_regress: 25 passed, 0 failed (gr-B83-R7-lib-after.log). clippy -D warnings workspace clean (gr-B83-R7-clippy.log), fmt check clean, devcheck 0 findings.
