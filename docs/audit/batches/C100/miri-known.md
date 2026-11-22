# C100 (RW-31f): Miri, the 19 tests that reached the timeout in the final gate (C108-M3)

Source: branch C100-g, `ci-logs/miri-C104g-classification.txt` (first Miri run of the gate, timeout 300 s per test, host load 13 to 91 during the run) and `ci-logs/miri-C104g-timeouts.txt` (re-run of the timeouts, `MIRI_JOBS=3`, load 22.5 at start; per GATE-final.md: 18 timed out again, 6 became clean: api_compat Benc, 4 wishlist tests, completion wantNone). The classification file lists 19 rows with class `timeout`, named below. The 19 names below are the rows whose class was `timeout` in the classification file. "not run under Miri (timeout)" means: no Miri verdict, neither UB nor pass, within the limit used; it is not evidence of a defect. No UB row exists for any of them.

## 1. Same as base (2 + 4 rows; the base history also timed out)
| Test | Result |
|---|---|
| tests::clients_test::Client_clientForIdFuzz | not run under Miri (timeout); same at base |
| tests::completion_test::CompletionTest_sizeWhenDone | not run under Miri (timeout); same at base |
| tests::peer_mgr_wishlist_test::PeerMgrWishlistTest_prefersNearlyCompletePieces | not run under Miri (timeout); same at base |
| tests::peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListAdd | not run under Miri (timeout); same at base |
| tests::peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListRemove | not run under Miri (timeout); same at base |
| tests::peer_mgr_wishlist_test::PeerMgrWishlistTest_settingSequentialDownloadResortsCandidates | not run under Miri (timeout); same at base |

## 2. Clean at base, timeout in the gate: re-run each alone with 3600 s (worker 108-M3)
Script `scripts/c108-m3-item4.sh` (in the container, two tests at a time, MIRI_JOBS=2, MIRI_TIMEOUT=3600, Stacked Borrows), logs `ci-logs/C108-M3-item4/`.
| Test | Result | Time |
|---|---|---|
| tests::api_compat_test::ApiCompatTest_canConvertBencDataFiles | clean (`test result: ok. 1 passed`) | 488.39 s |
| tests::api_compat_test::ApiCompatTest_canConvertRpc | clean | 256.77 s |
| tests::makemeta_test::MakemetaTest_announceMultiTracker | does not finish as a pass: ffi `SHA1_Init` (not run under Miri; clean at base) | stops after about 46 min with the other one of its pair |
| tests::makemeta_test::MakemetaTest_announceSingleTracker | ffi `SHA1_Init` (same) | same pair |
| tests::makemeta_test::MakemetaTest_privateAndSourceHasDifferentInfoHash | ffi `SHA1_Init` (same) | about 41 min with its pair |
| tests::makemeta_test::MakemetaTest_singleFile | ffi `SHA1_Init` (same). In the pair run it ended `other (rc=101)` with no Miri error in the file; alone (`scripts/c108-m3-single.sh`, ci-logs/C108-M3-single/, 40 min, host load 52 at start) it ends in the same `SHA1_Init` stop | about 40 min |

Notes.
- The two api_compat tests print three "memory leaked" lines each (C heap blocks allocated from shim::gtest::begin, shim/gtest.rs:640-643, the known HK-37 class); the test result line is ok and scripts/miri.sh classifies them clean.
- The four makemeta tests are not "not run under Miri (timeout)" any more: given 3600 s they reach `vendor/openssl/src/sha.rs:128 ffi::SHA1_Init` (called from makemeta.rs:820 `ChecksumJob::hash` via crypto_utils_openssl.rs:216 `tr_sha1::new`, in the thread started at shim/conc.rs:533) and Miri stops with "can't call foreign function `SHA1_Init`". The native library (scripts/miri-native/shims.c) shims the EVP_* calls the code used before UNS-25 (fa9110e8, in the base) but not SHA1_Init; the other makemeta tests that reach the hash had the same class `ffi: SHA1_Init` already in the gate. The base row "clean" is from the 2026-11-16 run (ci-logs/miri-p4.log), before UNS-25. So the unsupported call, not the Rust event loop, ends these tests; the makemeta path has no event loop (make_checksums uses std threads and a future, makemeta.rs:83, conc.rs:533). The 300 s timeouts of the gate happened at host load up to 91, with six Miri processes in parallel; the time before SHA1_Init is not measured per part. Recorded: "not run under Miri (ffi SHA1_Init; the gate's timeout was load), clean at base (pre-UNS-25 run)".

## 3. Four tests that reached the timeout only after FFI stopped being the limit (base class `ffi: newlocale`)
The base run stopped them at the first `newlocale` call. They now run past it and reach the 300 s limit.
| Test | Result |
|---|---|
| tests::torrent_files_test::TorrentFilesTest_mimeType | not run under Miri (timeout) |
| tests::torrent_queue_test::TorrentQueueTest_addRemoveToFromQueue | not run under Miri (timeout) |
| tests::torrent_queue_test::TorrentQueueTest_setQueuePos | not run under Miri (timeout) |
| tests::torrents_test::TorrentsTest_rangedLoop | not run under Miri (timeout) |

## 4. Base row was UB (N-01), now timeout
| tests::ip_cache_test::IPCacheTest_onResponseIPQuery | not run under Miri (timeout); the base row is UB ("not granting access to tag ... would remove", the known N-01 in docs/audit/miri-allow.txt); the allow row N-01 still covers the module |

## 5. No base row (tests added after the base Miri run), named separately
| tests::rpc_test::blocklist_gzip_bomb_over_cap_is_rejected | not run under Miri (timeout); no base row |
| tests::session_test::session_id_alphabet_is_unbiased | not run under Miri (timeout); no base row |

Count: 6 + 6 + 4 + 1 + 2 = 19.
