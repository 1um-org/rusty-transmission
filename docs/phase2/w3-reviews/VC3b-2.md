# VC3b-2: verification of watchdir review-fix (82d66c5) and sub-wave 3b evidence

Reviewer: VC3b-2 (role R). Scope: read-only except this report. Evidence from the logs listed in Part 2 (no cargo rerun).

## Part 1: verdicts

Copied as given from the previous verifier of `watchdir.rs`, `watchdir_base.rs`, `watchdir_generic.rs`, `watchdir_inotify.rs`, `tests/watchdir_test.rs` at 82d66c5. Verdict: **sign-off with residuals**.

- watchdir_generic.rs:129-130 — duplicate `[no-equivalent: preprocessor directive]` after `#endif` — cosmetic
- watchdir_test.rs:118-119 — SAFETY not directly above unsafe (tag between) — rulebook item 36 — rule-violation, low
- watchdir_inotify.rs:171-174 (also 201, 231, 299, 322, 358, 381) — tag/SAFETY/code order leaves tag away from code — rulebook gap — cosmetic
- DEVIATIONS.md line fields stale: watchdir_test.003/.004/.005, watchdir_inotify.008/.009 — cosmetic
- watchdir.rs:76 `_:shim` spacing — cosmetic

Verified sound: pub static made private; BaseWatchdir__Pending new/Default; repr(C); watchdir_test assertion counts match upstream (EXPECT_TRUE 6, EXPECT_EQ 9, EXPECT_FALSE 1, EXPECT_LE 1, ASSERT_TRUE 1); 4 TEST_P, DISABLED_retry #[ignore]; dynamic_cast null path null-safe; erase-by-key per item 31.

## Part 2: evidence (sub-wave 3b)

Logs: `ci-logs/ci-run-p2w3-3b.log`, `ci-logs/cargo-test-p2w3-3b.log`, `ci-logs/pass-compare-p2w3-3b.txt`, `ci-logs/count-stubs-p2w3-3b.txt`, `ci-logs/count-unsafe-p2w3-3b.txt`.

- `ci.sh` final line: `CI PASSED`.
- `cargo test` totals, summed over all 47 `test result` lines: **451 passed, 0 failed, 9 ignored** (3a was 433/0/7 on the same basis).
- Lib unittests line: `test result: ok. 402 passed; 0 failed; 9 ignored` (3a lib unittests: 384/0/7).
- pass-compare TOTAL: **274 expected, 274 passed, 0 failed, 0 missing, 7 extra**. `watchdir-test.cc` now runs 6/6 (it was missing 6 in 3a). Extra rows: `timer-test.cc` 4, `ip-cache-test.cc` 1, `watchdir-test.cc` 2 (sum 7). The log does not record why these are extra; the likely cause is port-only test cases, but this was not verified.
- count-stubs: 8 stub files, 220 forward-stub items (session.rs 126, torrent.rs 67, torrent_ctor.rs 21, peer_io.rs 0, peer_mgr.rs 2, peer_socket.rs 1, rpcimpl.rs 1, torrent_magnet.rs 2).
- count-unsafe: TOTAL unsafe=1428, SAFETY=1416. The log prints no `MISSING` figure (0 matches for the token). Per-file, the SAFETY count is below the unsafe count in 14 files (cache.rs, file_posix.rs, ip_cache.rs, lru_cache.rs, net.rs, test_fixtures.rs, utils_test.rs, web_test.rs, tr_dht.rs, tr_getopt.rs, tr_lpd.rs, utils.rs, verify.rs, web.rs); the sum of positive differences is 18. Some of these may be SAFETY comments that cover several unsafe lines, so this is not confirmed as 18 missing. Needs a check with the script's own definition before sign-off of the MISSING count.
- `grep -rc '\[gap:' crates/libtransmission/src`: total **170**.
- DEV count (`grep -c '^DEV ' DEVIATIONS.md`): **420**. Duplicate DEV ids: none.
- UB count (`grep -c '^## UB-' UPSTREAM_BUGS.md`): **49**. Duplicate UB ids: none.
- `unimplemented!`/`todo!` outside `src/stubs/`: none.

## Commit

Commit form per the brief: pathspec commit of this report and the five logs, trailer `Co-Authored-By: Claude <noreply@anthropic.com>`.
