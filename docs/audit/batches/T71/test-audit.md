# HK-20 baseline test audit: tag port-1to1-baseline vs port (D-698, COORD 71, cell T71)

## Scope

- Question: every test of the baseline tag `port-1to1-baseline` (31c323be) is compared with `port` (17f79ca0). Each changed assertion or expectation is tied to a decision or deviation row, or listed here as unexplained.
- Method: per-file, per-test body comparison (whitespace and comment-only changes ignored), each changed hunk read and classed. Classes: U identical, C call form or fixture only (same assert kind, expected value and compared quantity), A changed assert (sub a: same quantity and expected value, form changed; sub b: stricter or a decision row exists; sub c: stricter, no row; sub d: weaker or a scenario dropped), R renamed or moved or split, X removed.
- Part files (one per worker, read-only): `docs/audit/batches/T71/parts/g1.md` (announcer_udp, handshake, timer, dht), `g2.md` (rename, completion, torrents, file_piece_map, move, copy, remove, torrent*), `g3.md` (web_utils, getopt, announce_list, open_files, subprocess, platform, watchdir, file), `g4.md` (rpc, resume, net, variant, session*, peer_msgs, web, utils), `g5.md` (log, magnet_metainfo, shim/* except global.rs), `g6.md` (26 files, strbuf to settings), `g7.md` (link tests, run_transmission_show, difftest lib_regress, line-check, rpcdiff selftest), `g8.md` (the 4 tests of the V66 disappeared-by-name list: 2 shim/global.rs, curl link move, libdeflate split), `wishlist.md` (peer_mgr_wishlist_test.rs).
- Records read: DECISIONS.md, DEVIATIONS.md, UPSTREAM_BUGS.md, LEDGER.csv, PLAN-units-bugs.md, on `port`.
- Rulings applied (COORD 71):
  - D-7700: g3 A#1 file_test.rs FileTest.fileTruncate: sub b -> sub d (the closed-descriptor scenario is no longer exercised; cites D-1650, DISKIO-B17).
  - D-7701: g4 rpc_test.rs idAsync, tagAsyncLegacy, NotificationAsync: C -> A sub a (unbounded get() -> recv_timeout(60 s) is a strengthening). g4 totals U 69 / C 57 / A 6.
  - D-7702: g1 reading accepted: any changed EXPECT/ASSERT line is A.a. The handshake send-loop assert counts as b on its BUG-06 row D-1801 (PW-B9: "slices and assert! are done").
  - D-7703: g6 bitfield_test.rs Bitfield.bitwiseAnd stays c (stricter assert, no row).
  - D-7704: observation only (section Observations).
- Totals check: parts sum to 752 tests at BASE (g1 42, g2 69, g3 105, g4 132, g5 113, g6 175, g7 73 incl. selftest.py 13, wishlist 41, g8 2). Matches the COORD figure.

## Counts per file and class

Tests at BASE, one row per test file (after rulings D-7700..D-7703). Counts are per test; R and X are listed separately, R rows also appear in C or A.

| file (under crates/libtransmission/src/tests/ unless a path is given) | tests at BASE | U | C | A | R | X |
|---|---|---|---|---|---|---|
| announcer_udp_test.rs | 13 | 0 | 2 | 11 | 0 | 0 |
| handshake_test.rs | 6 | 0 | 0 | 6 | 0 | 0 |
| timer_test.rs | 11 | 1 | 0 | 10 | 0 | 0 |
| dht_test.rs | 12 | 0 | 3 | 9 | 0 | 0 |
| rename_test.rs | 3 | 0 | 2 | 1 | 0 | 0 |
| completion_test.rs | 16 | 9 | 7 | 0 | 0 | 0 |
| torrents_test.rs | 5 | 1 | 3 | 1 | 0 | 0 |
| file_piece_map_test.rs | 5 | 0 | 5 | 0 | 0 | 0 |
| move_test.rs | 2 | 0 | 0 | 2 | 0 | 0 |
| copy_test.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| remove_test.rs | 6 | 5 | 1 | 0 | 0 | 0 |
| torrent_test.rs | 5 | 0 | 5 | 0 | 0 | 0 |
| torrent_queue_test.rs | 3 | 0 | 3 | 0 | 0 | 0 |
| torrent_files_test.rs | 8 | 6 | 2 | 0 | 0 | 0 |
| torrent_magnet_test.rs | 2 | 0 | 2 | 0 | 0 | 0 |
| torrent_metainfo_test.rs | 13 | 9 | 4 | 0 | 0 | 0 |
| web_utils_test.rs | 5 | 3 | 2 | 0 | 0 | 0 |
| getopt_test.rs | 20 | 0 | 20 | 0 | 0 | 0 |
| announce_list_test.rs | 33 | 26 | 7 | 0 | 0 | 0 |
| open_files_test.rs | 10 | 0 | 10 | 0 | 0 | 0 |
| subprocess_test.rs | 6 | 0 | 6 | 0 | 0 | 0 |
| platform_test.rs | 8 | 0 | 8 | 0 | 0 | 0 |
| watchdir_test.rs | 4 | 1 | 3 | 0 | 0 | 0 |
| file_test.rs (A#1 is sub d, D-7700) | 19 | 14 | 4 | 1 | 0 | 0 |
| rpc_test.rs (D-7701: 3 tests C -> A) | 20 | 4 | 13 | 3 | 0 | 0 |
| resume_test.rs | 13 | 0 | 13 | 0 | 0 | 0 |
| net_test.rs | 31 | 29 | 0 | 2 | 0 | 0 |
| variant_test.rs | 32 | 20 | 12 | 0 | 0 | 0 |
| session_test.rs | 12 | 5 | 6 | 1 | 0 | 0 |
| session_alt_speeds_test.rs | 3 | 0 | 3 | 0 | 0 | 0 |
| peer_msgs_test.rs | 2 | 1 | 1 | 0 | 0 | 0 |
| web_test.rs | 3 | 0 | 3 | 0 | 0 | 0 |
| utils_test.rs | 16 | 10 | 6 | 0 | 0 | 0 |
| log.rs (src/log.rs test module) | 1 | 0 | 1 | 0 | 0 | 0 |
| magnet_metainfo.rs (src/magnet_metainfo.rs) | 1 | 1 | 0 | 0 | 0 | 0 |
| lib.rs (src/lib.rs, no tests) | 0 | 0 | 0 | 0 | 0 | 0 |
| shim/cint.rs | 3 | 3 | 0 | 0 | 0 | 0 |
| shim/conc.rs | 18 | 18 | 0 | 0 | 0 | 0 |
| shim/fast_float.rs | 5 | 5 | 0 | 0 | 0 | 0 |
| shim/fmt.rs | 8 | 8 | 0 | 0 | 0 | 0 |
| shim/gtest.rs | 15 | 11 | 4 | 0 | 0 | 0 |
| shim/iter.rs | 7 | 7 | 0 | 0 | 0 | 0 |
| shim/locale.rs | 1 | 0 | 1 | 0 | 0 | 0 |
| shim/ptr.rs | 10 | 8 | 2 | 0 | 0 | 0 |
| shim/random.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| shim/rapidjson.rs | 16 | 16 | 0 | 0 | 0 | 0 |
| shim/slice.rs | 4 | 3 | 1 | 0 | 0 | 0 |
| shim/small.rs | 2 | 2 | 0 | 0 | 0 | 0 |
| shim/strings.rs | 9 | 9 | 0 | 0 | 0 | 0 |
| shim/sys.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| shim/time.rs | 4 | 4 | 0 | 0 | 0 | 0 |
| shim/utf8.rs | 3 | 3 | 0 | 0 | 0 | 0 |
| shim/wide.rs | 4 | 4 | 0 | 0 | 0 | 0 |
| strbuf_test.rs | 12 | 8 | 3 | 1 | 0 | 0 |
| ip_cache_test.rs | 5 | 0 | 5 | 0 | 0 | 0 |
| lpd_test.rs | 4 | 3 | 0 | 1 | 0 | 0 |
| phase4_regress.rs | 8 | 7 | 1 | 0 | 0 | 0 |
| phase5_regress.rs | 3 | 0 | 0 | 3 | 0 | 0 |
| benc_test.rs | 2 | 0 | 2 | 0 | 0 | 0 |
| crypto_test.rs | 9 | 6 | 3 | 0 | 0 | 0 |
| blocklist_test.rs | 2 | 0 | 2 | 0 | 0 | 0 |
| bitfield_test.rs (A is sub c, D-7703) | 9 | 6 | 2 | 1 | 0 | 0 |
| clients_test.rs | 4 | 0 | 4 | 0 | 0 | 0 |
| json_test.rs | 7 | 6 | 1 | 0 | 0 | 0 |
| magnet_metainfo_test.rs | 3 | 2 | 1 | 0 | 0 | 0 |
| api_compat_test.rs | 3 | 2 | 0 | 1 | 0 | 0 |
| tr_peer_info_test.rs | 2 | 1 | 1 | 0 | 0 | 0 |
| shim_demo.rs | 9 | 8 | 1 | 0 | 0 | 0 |
| serializer_tests.rs | 15 | 15 | 0 | 0 | 0 | 0 |
| values_test.rs | 4 | 4 | 0 | 0 | 0 | 0 |
| quark_test.rs | 2 | 2 | 0 | 0 | 0 | 0 |
| makemeta_test.rs | 13 | 13 | 0 | 0 | 0 | 0 |
| announcer_test.rs | 7 | 7 | 0 | 0 | 0 | 0 |
| block_info_test.rs | 9 | 9 | 0 | 0 | 0 | 0 |
| buffer_test.rs | 3 | 3 | 0 | 0 | 0 | 0 |
| config_dir_lock_test.rs | 7 | 7 | 0 | 0 | 0 | 0 |
| error_test.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| history_test.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| settings_test.rs | 31 | 31 | 0 | 0 | 0 | 0 |
| peer_mgr_wishlist_test.rs (A is fixture run_n, d, not a test row) | 41 | 0 | 41 | 0 | 0 | 0 |
| shim/global.rs (removed by bc9a760f; see Removed and renamed) | 2 | 0 | 0 | 0 | 0 | 2 |
| crates/tr-crcany-sys/tests/link.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| crates/tr-curl-sys/tests/link.rs (moved to crates/utils/tests/rw24_curl_link.rs) | 1 | 0 | 1 | 0 | 1 | 0 |
| crates/tr-dht-sys/tests/link.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| crates/tr-libb64-sys/tests/link.rs | 1 | 0 | 0 | 1 | 0 | 0 |
| crates/tr-libdeflate-sys/tests/link.rs (split, R) | 2 | 1 | 0 | 1 | 1 | 0 |
| crates/tr-libevent-sys/tests/link.rs | 3 | 3 | 0 | 0 | 0 | 0 |
| crates/tr-libnatpmp-sys/tests/link.rs | 3 | 3 | 0 | 0 | 0 | 0 |
| crates/tr-libpsl-sys/tests/link.rs | 2 | 2 | 0 | 0 | 0 | 0 |
| crates/tr-libutp-sys/tests/link.rs | 2 | 2 | 0 | 0 | 0 | 0 |
| crates/tr-miniupnpc-sys/tests/link.rs | 2 | 2 | 0 | 0 | 0 | 0 |
| crates/tr-openssl-sys/tests/link.rs | 5 | 5 | 0 | 0 | 0 | 0 |
| crates/tr-wildmat-sys/tests/link.rs | 1 | 1 | 0 | 0 | 0 | 0 |
| crates/utils/src/tests/run_transmission_show.rs | 6 | 6 | 0 | 0 | 0 | 0 |
| tools/difftest/tests/lib_regress.rs | 5 | 2 | 1 | 2 | 0 | 0 |
| tools/line-check/src/lib.rs | 15 | 15 | 0 | 0 | 0 | 0 |
| tools/line-check/tests/cli.rs | 10 | 10 | 0 | 0 | 0 | 0 |
| tools/gen-mods/gen_mods.py (no tests at BASE) | 0 | 0 | 0 | 0 | 0 | 0 |
| tools/rpcdiff/selftest.py | 13 | 13 | 0 | 0 | 0 | 0 |
| **TOTAL** | **752** | **458** | **234** | **58** | **2** | **2** |

Check: U 458 + C 234 + A 58 + X 2 = 752 (R 2 is a second label on a C or A test, so not summed). Fixture-only rows (C, not counted above): see the part files.

Count differences against the parts: none. The parts' own totals sum to 752 as the COORD figure says. The part-level totals after rulings: g1 U1/C5/A36; g2 U31/C34/A4; g3 U44/C60/A1 (d); g4 U69/C57/A6; g5 U104/C9/A0; g6 U142/C26/A7; g7 U67/C2/A4/R2 (incl. selftest.py); wishlist C41; g8 X2.

V66 counted 776 G0 names against 752 test items here. The difference is macro-generated instances (INSTANTIATE_TEST_SUITE_P and TEST_P cases, for example the doubles and DISABLED_never_runs cases in gtest.rs, the three IncompleteDirTest cases) and binary-level naming; the count is not a missing test.

## A hunks by sub-class

Hunk counts per part (one row per changed assert or expectation line, as in each part's A hunks table). Ruling changes are included.

| part | a | b | c | d | total |
|---|---|---|---|---|---|
| g1 (announcer_udp, handshake, timer, dht) | 53 | 10 | 0 | 0 | 63 |
| g2 (torrent and file set) | 2 | 8 | 0 | 0 | 10 |
| g3 (system and file) | 0 | 0 | 0 | 1 | 1 |
| g4 (rpc, net, session, utils) | 7 | 1 | 0 | 0 | 8 |
| g5 (log, shim/*) | 0 | 0 | 0 | 0 | 0 |
| g6 (26 files) | 2 | 6 | 1 | 0 | 9 |
| g7 (link tests, lib_regress) | 1 | 5 | 0 | 0 | 6 |
| wishlist (fixture) | 0 | 0 | 0 | 1 | 1 |
| g8 (V66 four, no hunk rows) | 0 | 0 | 0 | 0 | 0 |
| **total** | **65** | **30** | **1** | **2** | **98** |

g4 a 7 = net_test 4 hunks (compact4/6 read and write, BUG-41) + 3 rpc tests (D-7701). g4 b 1 = session_test propertiesApi (DEV session_test.014, D-2305).

## Findings (c, d)

Five findings in total: c 1, d 2, X 2. Each one is a changed assertion or a dropped scenario with no sufficient record, or a test removal. Rows of class b or a with a record are not findings.

| # | file:HEAD line (BASE line) | test | commit | sub | old -> new | row id |
|---|---|---|---|---|---|---|
| F1 | tests/bitfield_test.rs:739-740 (738) | Bitfield.bitwiseAnd | 81ba79e8 (BUG-49) | c | after `b &= a` an added `EXPECT_NEAR(0.05, b.percent(), 0.01)` (upstream never checks b). Stricter, no row names it | none (D-7703 keeps c) |
| F2 | tests/file_test.rs:1974 (1976) | FileTest.fileTruncate | eb7b0b25 | d | "try to truncate a closed file": `EXPECT_FALSE(tr_sys_file_truncate(fd,10))` on the closed fd -> truncate on a freshly opened read-only fd; the closed-descriptor scenario is no longer exercised | D-1650 (BUG-39), DISKIO-B17 (docs/audit/review/disk-io.md:32), docs/audit/batches/C10/BUG-39.md; D-7700 sub d |
| F3 | tests/peer_mgr_wishlist_test.rs:101-110 (BASE `const NumRuns: i32 = 1000`, e.g. 834) | fixture `run_n`, used by 35 tests | 75849437 (RW-14) | d | repeat count 1000 -> 3 under `#[cfg(miri)]` only; non-Miri runs keep 1000 | D-6530 (Miri timeout). Miri-only, normal CI unaffected |
| X1 | shim/global.rs (BASE) | shim::global::tests::lazy_once_and_mutable | removed by bc9a760f | X | test removed with its subject | draft DEV-T71-g8a below |
| X2 | shim/global.rs (BASE) | shim::global::tests::non_sync_payload_in_static | removed by bc9a760f | X | test removed with its subject | draft DEV-T71-g8a below |

HK-20 sub-items: F1 = HK-20d, F2 = HK-20b, F3 = HK-20c, X1 and X2 = HK-20a.

## Removed and renamed (item 4)

The 4 tests of the V66 disappeared-by-name list (ci-logs/tests-kept-V66.md rows 9-12), analysed in part g8.md.

1. shim::global::tests::lazy_once_and_mutable (BASE shim/global.rs:51-65). Asserted: the `Global<T>` type is lazy (init not run before first access), inits once (INITS == 1 after two accesses), and gives &mut access that persists. Behaviour still exists? No: the subject `UnsafeGlobal` is gone (bc9a760f). Users moved in f4c00e42 (P6 u15) to std `LazyLock` (rpcimpl.rs:3811, 5099, 5159; tests/dht_test.rs:964), atomics (announcer.rs:1570, peer_mgr.rs:985) and `Mutex` (quark.rs:2992, handshake.rs:195). The asserted properties are std guarantees now. Proposal: deviation row, no restore (a restore would assert std behaviour).
2. shim::global::tests::non_sync_payload_in_static (BASE shim/global.rs:69-73). Asserted: a non-Sync `Rc` could be put in a `static Global` and read (the unsound behaviour, `unsafe impl Sync` without bounds). Behaviour still exists? No, deliberately: BUG-15b (60d5b99d) bounded the impls to `T: Send + Sync` and replaced the test with a compile_fail doctest, which went with the file (bc9a760f). rustc now rejects `Rc` in a LazyLock/Mutex static. Proposal: same deviation row; a restore would assert the opposite of the fixed behaviour.
3. crates/tr-curl-sys/tests/link.rs::global_init_easy_init_and_version (moved). Successor crates/utils/tests/rw24_curl_link.rs (fc645863, RW-24): same name, same assertions line by line; only the import (`curl_sys::*`) and a header comment changed. Behaviour exists: yes. Proposal: no row; record as moved and unchanged (U).
4. crates/tr-libdeflate-sys/tests/link.rs::gzip_round_trip (split, 5b8c6957, BUG-53). Successor: helper `gzip_round_trip` with `gzip_round_trip_compressible` (old input and old assertions, incl. `clen < input.len()`) and `gzip_round_trip_incompressible` (new). One intentional change: output bound `deflate_compress_bound + 18` (gzip header and trailer; the old buffer was too small for incompressible input), recorded in D-1403 and D-1410. Proposal: no row; the split keeps every old assertion.

Draft deviation text (from g8.md, copied as drafted; one row covers both shim::global tests, COORD may split it to one row per test):

`| DEV-T71-g8a | libtransmission::shim::global::tests::lazy_once_and_mutable, ::non_sync_payload_in_static | removed | Both tested only shim::global::UnsafeGlobal (BASE shim/global.rs:57-73). P6 u15 (f4c00e42) moved every user to std LazyLock/Mutex/atomics; A56 UNS-01 (bc9a760f) deleted the unused type and file (A56/UNS-01-rest-note.md) as an unsafe cut. non_sync_payload_in_static asserted the unsound Rc-in-static behaviour that BUG-15b (60d5b99d) forbids, and its compile_fail doctest replacement went with the file. The asserted properties (lazy once-only init, mutable access) are std guarantees now. No replacement test | no behaviour in this repo to test |`

Also to fix: the commit id cited for the removal is bc9a760f. 82379136 is an unreachable orphan copy with the same subject (not an ancestor of port) and is not to be cited. tests-kept-V66.md is the list that cites it; the OWNER or the V66 list owner corrects it (not edited in T71).

## Observations

- D-7704 (not a test finding): RW-14 (75849437) removed the upstream `//|` C++ comment lines from the baseline file tests/peer_mgr_wishlist_test.rs (parts/wishlist.md; numstat 589+/3824-, most of the deletion is those lines and the 15 observe_* forwarders). Under D-695 the original C line above each port belongs to the 1:1 form. The OWNER decides whether PORT-02 or a new HK item restores them (HK-20e).
- g8 side note: stale comments "stays a shim::Global" at tests/dht_test.rs:962 and :1337 (the static is a LazyLock now). One-line fix, outside this audit's edits.
- g2 side note: torrents_test.rs invalidArgsAreLogged: every null-pointer probe became a call on a session-less `orphan` torrent (BUG-13). Same calls and same expected log count, so C apart from the two Option/Vec form changes (A, form only).
- g6 side note: phase5_regress.rs (3 char-signedness tests) changed the x86_64 expectation (sub b, D-1663, D-5050, DEV clients.018); aarch64 unchanged. A reviewer may want the x86 change listed as intended.
- Judgement calls kept as the parts recorded: g6 bitfield hunk F1 is c (D-7703); g6 api_compat and lpd hunks are b with rows; g7 remote_361_curlopt (b, D-7090) could be read as a; g7 lib_regress six table rows (b, D-1714) became an absence check.
- g1 reading of the class rule: a changed assert line where only the access path changed (mediator.mock_dht_.x -> mock_dht_.borrow().x, handle_message slice args) is A.a under D-7702. A stricter reading would move those tests to C; no test changes its finding status either way.
- Sub-b rows whose record is a plan row only: handshake fixture TR_ASSERT -> assert! (D-1801, PW-B9). Stricter, always on.
