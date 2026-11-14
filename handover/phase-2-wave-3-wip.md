# Phase 2 Wave 3 WIP (COORD)

Read PLAN.md, OPERATING_RULES.md, handover/phase-2-wave-2.md, DECISIONS.md D-052.., docs/phase1/briefs.md, docs/phase2/w1-briefs.md, w2-briefs.md, w3-briefs.md. Branch `port`. Wave 3 only; do not start Wave 4.

## Scope
Modules: D-059 (21 modules, 9,159 lines). Tests: D-060 (7 tests + helper, 49 pass-list cases; layers LA..LD).

## Pipeline (as W2)
(a) translators T01–T15 + planner P0; then test translators TT*; (b) reassemble web parts; (c) build-fix layers (serial, haiku); (d) reviews R* in parallel; (e) rulebook change list → RULEBOOK 1.4 if needed; (f) review-fix; (g) verification; (h) evidence CL; (i) LEDGER, effort log, handover.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| P0 | reach analysis, pass-list counts, layers | haiku/low | done 1231a6a (120k tok, 36 tools, 3.4 min) | docs/phase2/w3-plan.md |
| T01 | bandwidth | haiku/low | done 9f44943, 6 gaps (252k, 25, 8.8) | |
| T02 | blocklist | haiku/low | done 5175893, 5 gaps (258k, 51, 7.0) | |
| T03 | cache, inout | haiku/low | done bba9279, 7 gaps (cache) (269k+) | |
| T04 | ip_cache | haiku/low | done cf8a1d8, 3 gaps, DEV .001-.011 (296k) | |
| T05 | open_files, peer_socket | haiku/low | done dda9bdd, 1 gap (277k) | |
| T06 | peer_common, verify | haiku/low | done 8e02853, 3 gaps (189k, 34, 6.4) | |
| T07 | port_forwarding_natpmp, port_forwarding | haiku/low | done 4ed1078, 0 gaps; port_forwarding assumes T08 upnp signatures (LD) (253k, 39, 8.4) | |
| T08 | port_forwarding_upnp, subprocess, subprocess_posix | haiku/low | done ef7935e, 2 gaps (275k) | |
| T09 | session_thread, tr_utp | haiku/low | done 8faa15d, 10 gaps (228k, 44, 7.8) | |
| T10 | tr_buffer, watchdir_base, watchdir_generic | haiku/low | done 9443427, 3 gaps (268k, 46, 8.6) | |
| T11 | watchdir, watchdir_inotify | haiku/low | done 68f6611, 0 gaps (262k, 48, 8.4) | |
| T12 | tr_dht | haiku/low | done cd53249, 4 gaps (254k, 34, 7.6) | |
| T13 | tr_lpd | haiku/low | done 28343b1, 8 gaps (268k) | |
| T14 | web.h part | haiku/low | done 0174999, 0 gaps (179k, 25, 3.5) | parts/web.h.01.rs.part |
| T15 | web.cc part | sonnet/low | done 8c95cfc, 6 gaps, DEV web.001-020, UB-web-001/002 (238k); COORD reassembled src/web.rs d9ec9f8 (line-check OK, 1082 lines), parts deleted | |
| TT01 | buffer_test, web_test | haiku/low | done 8c6509c: 3/30, 3/1 (127k, 35, 3.1) | |
| TT02 | dht_test | haiku/low | done 2434525: 12/36; claims shim::copy_n missing (it exists, shim/iter.rs) (251k) | |
| TT03 | ip_cache_test, watchdir_test | haiku/low | done 4a5de65: ip_cache 5 tests (globalSourceIPv6 is a reference SKIP; pass-list 4), watchdir 4 TEST_P/6 cases (139k, 28, 3.1) | |
| TT04 | serializer_tests | haiku/low | done 9a5eb9f+2773d95: 15/69; used VecDeque for std::list against strings-containers.md:48 (LinkedList) → fix in BFA (160k, 27, 4.2) | |
| TT05 | subprocess_test(+program) | haiku/low | done 12a9410: 6 TEST_P, 49 asserts, 11 gaps (161k) | |
| R01 | bandwidth | haiku/low | done ec83c11: reject 2/3/5 (thread_local urbg shared; mutable band_ via &self) | R01.md |
| R03 | peer_common, verify | haiku/low | done 715dc2d: peer_common sign-off 0/2/3; verify reject 2/6/4 (shared &mut across detached thread, raw reborrow aliasing, missing DEV) | R03.md |
| R04 | natpmp, port_forwarding | haiku/low | done fb1eae3 (stored by COORD): both reject 0/4/4 total; rulebook A-D | R04.md |
| R05 | session_thread, tr_utp | haiku/low | done 05bef18: session_thread reject 1/8/3 (work_queue_event_ never event_new'd); tr_utp sign-off 0/0/1 | R05.md |
| R02 | blocklist | haiku/low | done 5056db3: reject 1/17/4 (latent .bin tuple layout) | R02.md |
| R06 | tr_buffer, watchdir_base, watchdir_generic | haiku/low | done cff12ff: all reject 0/4/8 total | R06.md |
| R10 | watchdir_test, serializer_tests | haiku/low | done 9ca48cd: watchdir_test reject 2/3/4 (DISABLED_retry TEST_P instantiated: shim drops #[ignore] for TEST_P → 8 active vs 6; fix in BFB/shim), serializer_tests reject (LinkedList, being fixed by BFA) | R10.md |
| R07 | watchdir, watchdir_inotify | haiku/low | done a115b74: both reject 0/4/3 total | R07.md |
| R08 | tr_dht | haiku/low | done 0af22bc: reject 5/10/6 (swarm_status body missing, getline buffer not cleared, bad()/fail(), non-UTF-8 path, NUL init_state) | R08.md |
| R09 | buffer_test, web_test, ip_cache_test | haiku/low | done e0c36e0+8465a7a: all reject (buffer: b"Hello!" drops NUL; web_test: EXPECT on helper thread 1 wrong-behaviour; ip_cache_test 5 rule) | R09.md |
| R11 | cache, inout | haiku/low | done 958637b: cache reject 0/5/4, inout reject 2/1/4 | R11.md |
| R12 | ip_cache | haiku/low | done 36fbbf3: reject 2/6/5 (create() moves Box → timer this_ptr dangles; unset_addr &mut aliasing with live guard) | R12.md |
| R13 | open_files, peer_socket | haiku/low | done 541e1c5: both reject (0/1/2, 0/1/3) | R13.md |
| R14 | upnp, subprocess(+posix) | haiku/low | done 94e23bf: upnp reject 1/4/3; subprocess sign-off; subprocess_posix reject 0/1/1 | R14.md |
| R15 | tr_lpd | haiku/low | done 912cebc: reject 0/11/2 | R15.md |
| BFA | build-fix 3a/LA | haiku/low | done 3dfc318: pass-compare 256/256 (5 extra); fmt/build/clippy/tests/line-check OK; CI NOT PASSED only on count-unsafe MISSING in 3b files blocklist.rs:372, tr_dht.rs:1026/1031/1033 (fix in RF3a); cargo test reports 370 passed vs W2 387 workspace — verify count basis (240k) | docs/phase2/w3-build/BFA.md |
| R16 | web.h section | haiku/low | done 2298176: sign-off 0/0/1 | R16.md |
| R19 | subprocess_test(+program) | haiku/low | done 69abb48: subprocess_test reject 1/8/2; program sign-off; 6 TEST_P, 49 EXPECT both sides | R19.md |
| R17 | web.cc section | haiku/low | done 8f76d47: reject 0/12/4 (curl thread &mut Impl shared across threads; locks/iter_mut across &mut self; UB-web-002 anchor) | R17.md |
| RL1 | rulebook 1.4 candidates | haiku/low | done 9a880ec: 38 items + Not-rulebook A–K | docs/phase2/rulebook-1.4-candidates.md |
| RE3 | apply RULEBOOK 1.4 (D-064) | haiku/low | done 63655bb: 38/38, core 361 lines (125k) | RULEBOOK.md, docs/rulebook/ |
| RF3a-1 | review-fix web.rs, web_test.rs | haiku/low | done d67f98b: R16 1, R17 14 applied (R-1/R-2 partial), R09 Mediator placement not applied; pass-compare 256/256 (267k) | docs/phase2/w3-reviews/RF3a-1-applied.md |
| SH2 | shim: SharedPtr from_box/deleter, CondvarAny, lock_raw, Promise/packaged_task, gtest DISABLED TEST_P #[ignore] + helper-thread EXPECT sink | haiku/low | done 5e404f6 + a7e5648 (address-preserving from_box, D-065) | docs/phase2/w3-build/SH2.md |
| RF3a-2 | review-fix tr_buffer, ip_cache, subprocess(+posix), buffer/ip_cache/serializer/subprocess tests + SAFETY at MISSING sites in blocklist/tr_dht/tr_lpd/verify/watchdir_inotify | haiku/low | done aa3deb1: 29 applied, 5 not applied, 5 already conforming; ci.sh exit 0; LA tests 28/28 (251k) | RF3a-2-applied.md |
| VR3a-2 | verify RF3a-2 (+BFA changes in those files) | haiku/low | done 42d126d: 8 files sign-off; ip_cache reject (line-check :910 only, being fixed by RF3a-2b); residuals 1 blocking, 5 minor, 4 cosmetic | VR3a-2.md |
| VR3a-1 | verify RF3a-1 (web.rs, web_test.rs) | haiku/low | done 10ec8d6: both reject; R17 R-1 (whole-object &mut on two threads) + R-2 open, 2 low web.rs, 1 stale gap tag web_test | VR3a-1.md |
| RF3a-3 | web thread aliasing + VR3a-1 residuals + web.rs:1180 SAFETY | sonnet/low (haiku failed it) | done f59d4c3: R-1, R-2, 3 low closed; CI PASSED; 256/256; open: mutex Box retag, Miri item (99k) | RF3a-1-applied.md §RF3a-3 |
| VC3a | verify f59d4c3 + 6766309; evidence run for 3a | haiku/low | done 8078aff: web.rs, web_test.rs, ip_cache.rs sign-off (2 cosmetic web.rs notes, Miri item); CI PASSED; pass-compare 256/256 (18 missing = dht 12 + watchdir 6, LB; 5 extra); cargo test 433 passed/7 ignored (lib 384); unsafe 1413/SAFETY 1407 MISSING 0; stubs 8/218; DEV 365, UB 47; logs ci-logs/*-p2w3-3a* committed by COORD2 | docs/phase2/w3-reviews/VC3a.md |
| RF3a-2b | RF3a-2 resumed: ip_cache.rs line-check fix | haiku/low | done 6766309: line-check OK; CI only count-unsafe MISSING web.rs:1180 (RF3a-1 file); earlier 'exit 0' claim was wrong (wrapper status) | |

## Sub-waves (D-062, OWNER directive)
3a = LA (tr_buffer, web, ip_cache, subprocess(+posix) + buffer/web/ip_cache/serializer/subprocess tests) → 3b = LB (tr_dht, watchdir*, blocklist, session_thread, open_files + dht_test, watchdir_test) → 3c = LC (peer_common, peer_socket, bandwidth, inout, cache, verify) → 3d = LD (port_forwarding*, tr_lpd, tr_utp). Bundling (D-063): few agents, several small tasks per worker. Each closed fully (build-fix, reviews, review-fix, verification, evidence, LEDGER, wip) before the next. Plan for 3a: BFA done → RL1 done → D-064 (1.4 change list) → RE3 + SH2 (running) → RF3a-1 (web.rs + web_test.rs: R16, R17, R09-web, 1.4 items, A–K) and RF3a-2 (tr_buffer, ip_cache, subprocess(+posix), buffer_test, ip_cache_test, serializer_tests, subprocess_test: R06-tr_buffer, R09, R10-serializer, R12, R14-subprocess, R19, 1.4, A–K; plus SAFETY at count-unsafe MISSING sites blocklist.rs:372, tr_dht.rs:1026/1031/1033) → VR3a (one verifier) → CL3a → LEDGER rows for 3a. Remaining for 3a: RF3a-3 → re-verify web (VR3a-3, also confirm ip_cache line-check fix 6766309) → CL3a (CI PASSED, pass-compare 256/256, counts) → LEDGER 3a rows → 3a closed.

## Status (latest)
- COORD2 (successor) took over at bdbe17f. **Sub-wave 3a CLOSED**: VC3a evidence verified on disk (8078aff + logs); LEDGER 3a rows set (13 rows all yes, owner P2W3; the other 36 W3 rows translated+line_checked yes, line-check OK in ci-run-p2w3-3a.log for every W3 file). Open from 3a (non-blocking): web.rs 2 cosmetic notes (VC3a), Miri item (mutex Box retag); W2 '387' test figure reconciliation (RC1, running).
- **WAVE 3 CLOSED** (COORD2). 3a–3d closed; LEDGER LD rows set (all 49 W3 rows compiles+reviewed yes). Final handover: handover/phase-2-wave-3.md. Do not start Wave 4 from this file.

## Sub-wave 3b plan (COORD2)
1. BFB done: 4ea9c02 (partial, BFB at 240k) + c5ef5c8 (BFB2): LB compiles, stubs/open_files.rs removed, stubs/peer_mgr.rs added; DHT failures = code translation (state_filename_ NUL, tr_dht.017); CI PASSED; cargo test 402 passed/9 ignored; pass-compare 274/274, 0 missing, 7 extra → docs/phase2/w3-build/BFB.md.
   R18 + RC1 done f90529c: R18 dht_test reject 2/5/3 (36 asserts, 12 TEST_F both sides); RC1: 387 and 433 same basis (sum of all test result lines), no lost tests, +46 W3 tests; VC3a 'different basis' remark wrong.
2. Review-fix done (COORD2 resumed after a premature harness hand-back): RF3b-1 ccbdc90 (tr_dht, dht_test: 16 applied/5 not/5 already), RF3b-2 8586180 (blocklist, session_thread, open_files), RF3b-3 82d66c5 (watchdir*: 19/2/3); each CI PASSED, pass-compare 274/274; shared DEV/UB lines + logs committed by COORD 3f3687b (D-066). Stale first BFB worker superseded by BFB2 c5ef5c8 (checked on disk).
3. Verification done: VC3b-1 9a21e1a (tr_dht, dht_test, blocklist, session_thread reject: 1 major blocklist .bin layout, 9 minor, 1 cosmetic; open_files sign-off); VC3b-2 (Part 1 by af195b8, written by VC3b-2b) c2adb8f: watchdir* sign-off with 1 low + cosmetics; 3b evidence: CI PASSED, cargo test 451/0/9 (lib 402), pass-compare 274/274 0 missing 7 extra (timer 4, ip-cache 1, watchdir 2), unsafe 1428/SAFETY 1416 (count-unsafe exit 0, same per-file counting basis as 3a 1413/1407). D-067 (.bin layout), D-068 (rulebook questions) 296c1f6.
   RF3b-4 f648471: residuals fixed (CI PASSED, 451/0/9, 274/274). VR3b bf80d75: all 3b files sign-off except blocklist.rs (save reads uninitialised padding as u8). RF3b-5 da01c06 (zeroed 40-byte records, DEV blocklist.022; CI PASSED, 274/274). VR3b-2 d30ecdf: blocklist.rs sign-off.
4. **Sub-wave 3b CLOSED**: LEDGER 15 LB rows set (D-069). Carried residuals: VR3b minor 2 (session_thread.rs:91 tag), 3, 5 (open_files enumerator, D-068(b)), cosmetic 4, 6; VR3b-2 minor blocklist.rs:1067 SAFETY wording.

## Sub-wave 3c plan (COORD2)
1. BFC (haiku): build-fix LC (peer_common, peer_socket, bandwidth, inout, cache, verify), stubs/peer_socket.rs removed, torrents stub if needed; CI PASSED, 274/274 → docs/phase2/w3-build/BFC.md. DONE 9ca4898: CI PASSED, lib tests 402/0/9, 274/274; 13 DEV; stubs/peer_socket.rs removed; stubs torrents (new), torrent, session, peer_io, peer_mgr extended (unverified until W4/W5).
2. Review-fix: RF3c-1 bandwidth, peer_common, peer_socket (R01, R03 peer_common part, R13 peer_socket part); RF3c-2 cache, inout, verify (R11, R03 verify part); + 1.4 output-changing items + A–K. DONE: RF3c-1 7c5b4aa (19 applied/4 not/3 already), RF3c-2 2eba781 (25/3/3; UB-inout-001 new; open Miri item Cache::read_block); both CI PASSED, 274/274.
3. DONE: VC3c-1 15d58a2 (bandwidth, peer_common, peer_socket sign-off, 4 minor; 3c evidence: CI PASSED, 451/0/9, 274/274, unsafe 1444/SAFETY 1435 MISSING 0 — several unsafe on one line share one note); VC3c-2 ad4cb61 (cache sign-off w/ Miri major, inout + verify reject: aliasing majors; UB-inout-001 real); OV3 a03510c (OVERLOADS.tsv unchanged, 0 mismatches). RF3c-3 (sonnet, D-070) fixing all → RF3c-3-applied.md. RUNNING. Then VR3c (haiku) re-verify + LEDGER LC rows.
   (was: VC3c-1 (bandwidth, peer_common, peer_socket + 3c evidence incl. count-unsafe basis) → VC3c-1.md; VC3c-2 (cache, inout, verify; UB-inout-001 check) → VC3c-2.md; OV3 (OVERLOADS.tsv regeneration/check for W3 ordinals, RF3c-2 items 11/17) → docs/phase2/w3-build/OV3.md. 4. LEDGER LC rows (tests_pass: no own W3 tests).
4. COORD: LEDGER LB rows, wip, commit → 3b closed.

4. 3c fix rounds (sonnet, D-070/D-071): RF3c-3 45c81ac, RF3c-4 5a1fef4 (verify worker Box::into_raw), RF3c-5 816f776+46cca64 (UB-verify-001 upstream destructor race logged), RF3c-6 6bf1343 (only mediator field borrowed after unlock); each CI PASSED, 274/274. Verifiers VR3c 8a0a86b, VR3c-2 be322c9, VR3c-3 2b6e816, VR3c-4 964b11b: all six 3c files sign-off (cache.rs conditional on Miri, Phase 4).
5. **Sub-wave 3c CLOSED**: LEDGER 11 LC rows set (tests_pass n/a: no upstream tests for these modules). Carried: cache.rs Miri item (tor &tr_torrent live across tr_ioRead); verify.rs optional hardening (raw slot pointer at :530); OVERLOADS generator gap (cache anonymous struct operator_call).

## Sub-wave 3d plan (COORD2)
1. BFD (haiku): build-fix LD (port_forwarding_natpmp, port_forwarding_upnp, port_forwarding, tr_lpd, tr_utp); GEN_MODS_EXCLUDE emptied for W3; CI PASSED, 274/274 → docs/phase2/w3-build/BFD.md. DONE fdd14f7 (22 DEV, 2 stub files extended).
2. Review-fix DONE: RF3d-1 669f8cf (16/1/2), RF3d-2 1a40be0 (R15 8/3/2, R05 1; DEV tr_utp.008; open questions: if constexpr glue trait, shim::duration_cast not const fn); both CI PASSED, 274/274. Was: RF3d-1 natpmp, upnp, port_forwarding (R04, R14 upnp part); RF3d-2 tr_lpd, tr_utp (R15, R05 tr_utp part); + 1.4 items + A–K.
3. DONE (then RF3d-3 4ccd31a, VR3d a98e2c0: all 3d sign-off; final evidence CI PASSED, 451/0/9, 274/274). VC3d-1 3948669 (port_forwarding* sign-off, 2 minor aliasing, 1 cosmetic; final evidence on 669f8cf: CI PASSED, 451/0/9, no 3a test lost, 274/274, unsafe 1467/SAFETY 1454 MISSING 0); VC3d-2 1bf574e (tr_lpd major if-constexpr glue trait, tr_utp minor aliasing). D-072. RF3d-3 (sonnet) fixing all → RF3d-3-applied.md. RUNNING. Then VR3d (haiku) re-verify, rerun final evidence if code changed (it will), LEDGER LD rows, handover/phase-2-wave-3.md. VC3d verify (+ final W3 evidence: CI, cargo test, pass-compare, counts). 4. LEDGER LD rows; handover/phase-2-wave-3.md.

## Status (previous COORD)
- HANDOVER point (COORD run ended by harness). Sub-wave 3a: all reviews, review-fix (RF3a-1/2/2b/3) and verification done; only the 3a evidence record (VC3a.md, CI final line, pass-compare 256/256 expected, workspace totals) and LEDGER 3a rows remain, then 3a is closed. Next COORD: (1) confirm VC3a commit/logs or rerun evidence; (2) LEDGER: 3a rows (tr-buffer.h, web.h/.cc, ip-cache.h/.cc, subprocess.h, subprocess-posix.cc; tests buffer, web, ip-cache, serializer, subprocess, subprocess-test-program) translated/line_checked/compiles/tests_pass/reviewed = yes, owner P2W3; all other W3 rows translated+line_checked = yes; (3) sub-wave 3b: R18 dht_test review, BFB build-fix (LB; stubs/open_files.rs removed; watchdir_test into tests/mod.rs; DISABLED_retry must carry #[ignore] on the TEST_P per SH2), review-fix of R02, R05 (session_thread), R06 (watchdir_base/generic), R07, R08, R10 (watchdir_test), R13 (open_files part) + 1.4 items + A–K, verify, evidence, LEDGER; then 3c (R01, R03, R11, R13 peer_socket part) and 3d (R04, R05 tr_utp, R14 upnp, R15); then handover/phase-2-wave-3.md incl. W4/W5 sub-wave split proposal (OWNER directive).
- D-059, D-060 recorded; translators T01–T15 and TT01–TT05 spawned. Next: reassemble web parts when T14+T15 done; build-fix LA once its modules+tests are in.

## Interruption (API usage limit)
All in-flight workers were killed by the 5-hour usage limit: T03, T04, T05, T08, T13, T15, TT02, TT05, R01–R10 (status 'running'/'interrupted' above means: check disk). S1 (haiku) establishes on-disk/committed state → scratchpad S1/state.md; then resume (SendMessage to the same agent, context intact) or re-dispatch only incomplete tasks. From now on: at most ~6 workers in parallel; update this file before each batch.
S1 result (scratchpad S1/state.md): T05 files + notes staged, done; T13 tr_lpd staged, near done; T04 ip_cache.rs exists (no logs/notes); T08 upnp + subprocess.rs exist, subprocess_posix.rs missing; T03 nothing in repo; TT05 both files exist; T15 web.cc part, TT02 dht_test: nothing; no review reports. Empty stray tests/serializer_tests 2.rs deleted. D-061.
Batch 1 (resumed via SendMessage, same agents): T05, T13, T04, T08, T03, TT05. All translations done except TT02 (resumed, running). Running: BFA (3a), R12, R13, R14, R15, R16, R17, R19. Pending: R18 dht_test (3b); then reviews of cache/inout, ip_cache, open_files/peer_socket, upnp/subprocess, tr_lpd, web, dht_test, subprocess_test; BFB after BFA.

## Notes for build-fix
- DEV lines of one worker were swept into another worker's commit several times (T07/T10/T11, T12 index-only commit): harmless; check at evidence that DEVIATIONS.md has no duplicate/missing ids.
- BFA: serializer_tests std::list → LinkedList (rule); add LinkedList glue to serializer.rs if needed.

## Rulebook issues collected
(from docs/phase2/w3-notes/*.md)
