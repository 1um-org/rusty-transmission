# Phase 2 Wave 4 WIP (COORD)

Read OPERATING_RULES.md, this file, handover/phase-2-wave-3.md (Wave 4 split), PLAN.md §3/§4/§5, DECISIONS.md D-059.., docs/phase2/w4-briefs.md. Branch `port`. Wave 4 only; do not start Wave 5. Start state: a1676d8 (W3 closed).

## Scope and plan
D-073: 16 modules + 6 tests, sub-waves 4a..4g (handover/phase-2-wave-3.md "Proposed sub-wave split"), pipeline per sub-wave T → TT → BF → R → RF → VR(+evidence) → LEDGER → commit. P0 reach analysis → docs/phase2/w4-plan.md → D-074.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| P0 | W4 reach analysis, pass-list counts, layers, stubs per sub-wave | haiku/low | done eec78f9 (195k) → D-074 | docs/phase2/w4-plan.md |
| T4a-1 | session_id, stats, torrent_queue | haiku/low | done af88997, 10 gaps, DEV session_id.001-005, torrent_queue.001 (344k: over 300k, bundle less) | |
| T4a-2 | session_alt_speeds, torrents | haiku/low | done 943fcbb, 4 gaps, DEV session_alt_speeds.001-002 (340k) | |
| T4a-3 | completion | haiku/low | done d969641+ff5db25, 1 gap, DEV completion.001-003 (247k) | |
| TT4a | session_alt_speeds_test (3), completion_test (16) | haiku/low | done e30015e, counts match, DEV completion_test.001 (259k) | |
| BF4a | build-fix 4a, remove stubs/torrents.rs, target 293/293 | haiku/low | done 62561b0: CI PASSED, 293/293, lib 421/0/9; DEV session_alt_speeds.003, torrent.003 (147k) |
| R4a-1 | review session_id, stats, torrent_queue, session_alt_speeds, torrents | haiku/low | done (no file: harness; COORD stored c6aa41d): all reject, 0 wrong-behaviour, 16 rule, 6 cosmetic (298k) | docs/phase2/w4-reviews/R4a-1.md |
| R4a-2 | review completion, completion_test, session_alt_speeds_test | haiku/low | done 5231813: all reject, 9 rule, 1 cosmetic; BF4a sign-off (254k) |
| RF4a-1 | fix session_id, stats, torrent_queue, torrents, completion, completion_test, crypto_utils bound | haiku/low | done 7bbb158: 16/1/0, CI PASSED, 293/293 (159k) | RF4a-1-applied.md |
| RF4a-2 | fix session_alt_speeds(+test) incl. aliasing, localtime UB (D-075) | sonnet/low | done 26850c2: 16/0/0, CI PASSED, 293/293; wrong trailer (D-076) (97k) | RF4a-2-applied.md |
| VR4a | verify RF4a-1/2 + 4a evidence | haiku/low | done bce1d18: all sign-off (2 minor residuals, D-077); CI PASSED; 470/0/9; 293/293; unsafe 1522/SAFETY 1509/MISSING 0; stubs 7/261 (163k) | docs/phase2/w4-reviews/VR4a.md | docs/phase2/w4-reviews/R4a-2.md | docs/phase2/w4-build/BF4a.md |

| T4b-1 | part peer_io.h.01 | haiku/low | done 76f9412, 1 gap (234k) | parts/peer_io.h.01.rs.part |
| T4b-2 | part peer_io.cc.01 | sonnet/low | done fd1b8d0, 0 gaps, DEV peer_io.101-114; notes: header bandwidth_ must be Box, set_parent private (330k) | parts/peer_io.cc.01.rs.part |
| T4b-3 | webseed | haiku/low | done 3dd02cb, 2 gaps, DEV webseed.001-002 (317k) | |
| COORD | reassemble src/peer_io.rs (line-check OK, 1206 lines), parts deleted | — | done | |
| BF4b | build-fix 4b, remove stubs/peer_io.rs | haiku/low | done 4063931: CI PASSED, 293/293, 470/0/9; stubs 6 files/267 items (202k) |
| R4b-1 | review peer_io | haiku/low | done ec2bb7e: reject 0/7/2 (276k) | R4b-1.md |
| R4b-2 | review webseed + BF4b hunks | haiku/low | done 069de3d: webseed reject 5/5/5, stubs/session 0/2/0, transmission 0/1/0, rest sign-off (263k) | R4b-2.md |
| RF4b-1 | fix peer_io (D-079) | sonnet/low | done 7b4edae: 9/0/0, CI PASSED, 293/293, DEV peer_io.115-117 (120k) | RF4b-1-applied.md |
| RF4b-2 | fix webseed, stubs/session, transmission, stubs/peer_mgr (D-079) | sonnet/low | done 5988e16: 18/1/0 (StackBuffer not Clone), CI PASSED, 293/293, DEV webseed.006-008 (162k) |
| VR4b | verify RF4b + 4b evidence | haiku/low | done b810e75: peer_io sign-off (R-P1..3 residuals), webseed reject W-1 (session guard), rest sign-off; CI PASSED 470/0/9, 293/293, unsafe 1669/1654/0, stubs 6/267 (173k) | VR4b.md |
| RF4b-3 | D-080: session guard raw-backed; webseed/peer_io callers; utp_error_code_names binding | sonnet/low | done 8e7c560: shim::RecursiveRawGuard, CI PASSED, 293/293 (85k) |
| VR4b-2 | re-verify RF4b-3 + final 4b evidence | haiku/low | done 0c8eae9: conc.rs, tr-libutp-sys sign-off; session stub/webseed/peer_io reject RS-1 (guard ptr from &self); CI PASSED 470/0/9, 293/293, unsafe 1670/1655/0, stubs 6/266 (140k) | VR4b-2.md |
| RF4b-4 | D-081: raw-receiver unique_lock, 5 call sites | sonnet/low | done cf13df7: DEV webseed.009/010, peer_io.118-120; CI PASSED, 293/293, 470/0/9 (67k) |
| VR4b-3 | verify RF4b-4 + final 4b evidence | haiku/low | done 77fb623: all sign-off; CI PASSED 470/0/9, 293/293, unsafe 1671/1656/0, stubs 6/266 | VR4b-3.md | RF4b-4-applied.md | RF4b-3-applied.md | RF4b-2-applied.md | docs/phase2/w4-build/BF4b.md |

| T4c-1 | part handshake.h.01 | haiku/low | done 49181a3, 4 gaps, DEV handshake.001-003 (220k) | parts/handshake.h.01.rs.part |
| T4c-4 | torrent_magnet | haiku/low | done 6e6f761, 0 gaps, DEV torrent_magnet.001-009, UB-torrent_magnet-001, 7 rulebook problems | src/torrent_magnet.rs |
| T4c-2 | part handshake.cc.01 (cc:1-432) | haiku/low | done 7a54664, 2 gaps, DEV handshake.101-114, UB-handshake-101/102 (216k) | |
| COORD | reassemble src/handshake.rs (line-check OK, 2 sections 1235 lines; 2283 rs lines), parts deleted | — | done | |
| T4c-3 | part handshake.cc.02 (cc:433-883) | sonnet/low | done a8ad9f8, 0 gaps, DEV handshake.150-155; expects macro tr_logAddTraceHand!(h, msg Vec<u8>) from cc.01 | |
| BF4c | build-fix 4c, remove stubs/torrent_magnet.rs | haiku/low | done d34b249: CI PASSED, 470/0/9, 293/293, unsafe 1714/1700/0, stubs 5/274; DEV handshake.200, torrent_magnet.100-106 (136k) | docs/phase2/w4-build/BF4c.md |
| R4c-1 | review handshake.rs (+T4c-2 items, BF4c hunks) | haiku/low | done ec9e8b9: reject 1/6/4 (199k) | R4c-1.md |
| R4c-2 | review torrent_magnet.rs + BF4c rest | haiku/low | done f32876a: torrent_magnet reject 0/6/2, DEV .105 withdraw, stubs sign-off (178k) | R4c-2.md |
| RF4c-1 | fix handshake.rs per R4c-1 + D-084 | sonnet/low | done 8cc32a0: 12/0/0, CI PASSED, 470/0/9, 293/293; DEV handshake.201, .150 withdrawn | RF4c-1-applied.md |
| RF4c-2 | fix torrent_magnet.rs, stubs/session.rs, stubs/torrent.rs, DEV .105 per R4c-2 + D-084 | haiku/low | done 85b867d: 11/0/0, CI PASSED, 470/0/9, 293/293; DEV torrent_magnet.107, .105 withdrawn | RF4c-2-applied.md |
| VR4c | verify RF4c-1/2 + 4c evidence | haiku/low | done 755a2b4: session/torrent stubs sign-off; handshake F1, DEVIATIONS F2, torrent_magnet F3 reject (rule); CI PASSED 470/0/9, 293/293, unsafe 1730/1716, stubs 5/274; wrong trailer (D-085) | VR4c.md |
| RF4c-3 | fix VR4c F1-F3 (D-085) | haiku/low | done f5ee748: F1 14 tags, F2, F3 2 sigs; CI PASSED, 470/0/9, 293/293 | RF4c-3-applied.md |
| VR4c-2 | re-verify RF4c-3 + final 4c evidence | haiku/low | done eb34bcc: all sign-off; CI PASSED 470/0/9, 293/293/0/0 (+7), unsafe 1731/1717/0, stubs 5/274 (67k) | VR4c-2.md |
| T4d-1 | part peer_msgs.h.01 (207) | haiku/low | done c2f43a6, 0 gaps, line-check OK (COORD); BF: tr_peer::new(&tr_torrent) missing in peer_common.rs (119k) | |
| T4d-2 | part peer_msgs.cc.01 (cc:1-446) | haiku/low | done f4c19df, 1 gap, DEV peer_msgs.050-052; cross-part mismatches listed in notes (base() naming, SharedPtr in cc.02) (265k) | |
| T4d-3 | part peer_msgs.cc.02 (cc:447-799) | haiku/low | done 2ca38ac, 1 gap (197k) | |
| T4d-4 | part peer_msgs.cc.03 (cc:800-1125) | haiku/low | done b3436d2, 2 gaps, DEV peer_msgs.150 (194k) | |
| T4d-5 | part peer_msgs.cc.04 (cc:1126-1424) | haiku/low | done 58e0024 but INCOMPLETE: 9 log calls dropped, switch as if/else, holds_alternative assumed → fix task T4d-5b after T4d-2 (102k) | |
| T4d-5b | fix cc.04 part (logs, match, holds_alternative, API assumptions) | haiku/low | done 5b09f38, gaps 11→0 | |
| T4d-6 | part peer_msgs.cc.05 (cc:1425-1781) | haiku/low | done 550b36b, 0 gaps; cc.01 names assumed (see notes) | |
| COORD | reassemble src/peer_msgs.rs (line-check OK, 2 sections 2417 lines; 4610 rs lines), parts deleted | — | done | |
| T4d-7 | part peer_msgs.cc.06 (cc:1782-2210) | sonnet/low | done 503b6f2, 1 gap, DEV peer_msgs.300-306; BF: weak_this field in struct + ctor init | |
| BF4d | build-fix peer_msgs.rs, stub items (DEV from peer_msgs.400; handover file BF4d-handover.md if >300k) | haiku/low | done fb59142 (3425216, 9d96c5c): CI PASSED, 470/0/9, 293/293, unsafe 1824/1814/0, stubs 313 items | docs/phase2/w4-build/BF4d.md |
| R4d-1 | review peer_msgs.rs: header + cc:1-799 + BF4d hunks there | haiku/low | done 639796d: reject 0/6/7, 1 COORD | R4d-1.md |
| R4d-2 | review cc:800-1424 + BF4d stubs/peer_common hunks | haiku/low | done c7372d2: 1/2/2, 2 COORD (treated as reject) | R4d-2.md |
| R4d-3 | review cc:1425-2210 + BF4d hunks there | haiku/low | done 16b925e: reject 0/3/3, 2 COORD | R4d-3.md |
| RF4d-1 | fix all R4d-1..3 findings + D-088 (peer_msgs.rs, stubs) | sonnet/low | done ac831f5: 27/2/4 (not-applied with reasons), CI PASSED, 470/0/9, 293/293 (128k) | RF4d-1-applied.md |
| VR4d | verify RF4d-1 + 4d evidence | haiku/low | done 0ece66b: stubs/DEVIATIONS sign-off; peer_msgs reject R1 (+R2/R3 low, C1-C5); CI PASSED 470/0/9, 293/293, unsafe 1826/1821/0, stubs 311 (124k) | VR4d.md |
| RF4d-2 | fix VR4d R1-R3, C1/C3/C5 (D-089) | sonnet/low | done 71c970f: 6/6, CI PASSED, 470/0/9, 293/293; DEV peer_msgs.460-461, webseed.011 | RF4d-2-applied.md |
| VR4d-2 | re-verify RF4d-2 + final 4d evidence | haiku/low | done 2a7991c: peer_msgs/webseed/stubs peer_mgr sign-off; DEVIATIONS reject (dup CORRECTION 301/421, stale 739/744); CI PASSED 470/0/9, 293/293, unsafe 1830/1825 | VR4d-2.md |
| RF4d-3 | DEVIATIONS.md cleanup (VR4d-2) | haiku/low | done a244a84; VR4d-3 26edaa9 sign-off | RF4d-3-applied.md |
| T4e-1 | parts peer_mgr_wishlist.h.01 + cc.01 (cc:1-325) | haiku/low | done 6645346: 4 gaps, DEV 001-002, UB-peer_mgr_wishlist-001 (249k) | |
| TT4e-1 | test part 01 (1-454: fixture, MockMediator, first tests) | haiku/low | done 941d530: 6 TEST_F, 5 gaps, DEV _test.100-102 | |
| T4e-2 | part peer_mgr_wishlist.cc.02 (cc:326-651) | haiku/low | done 3f9f674: 0 gaps, DEV 050 |
| COORD | reassemble src/peer_mgr_wishlist.rs (line-check OK, 740 lines), parts deleted | — | done | |
| BF4e | build-fix module + test, target 334/334 | haiku/low | BLOCKED b94ee1c (compiles) + handover d8067e8: hung test container holds lock (D-092) (166k) |
| BF4e-2 | continue BF4e from handover, alt target dir linux2 + cargo2.lock (D-092) | haiku/low | done 124cf43 (code 3020ab9): CI PASSED, 511/0/9, 334/334/0/0, line-check OK |
| R4e-1 | review peer_mgr_wishlist.rs + BF hunks | haiku/low | done be82b50: reject 0/2/2 | R4e-1.md |
| R4e-2 | review test 1-1327 | haiku/low | done d25f284: reject 0/3/2 + COORD; counts 20/20 TEST_F | R4e-2.md |
| R4e-3 | review test 1328-2625 + BF test hunks | haiku/low | done 10f8192: reject 1/2/1 |
| RF4e-1 | fix R4e-1..3 per D-093 (both files) | sonnet/low | done 3f9c859: 17/0/3 (C1, C2, F-5 not applied: COORD accepts, see D-094), CI PASSED, 511/0/9, 334/334 (128k) |
| VR4e | verify RF4e-1 + 4e evidence | haiku/low | done 4b2d206: both sign-off; CI PASSED 511/0/9, 334/334/0/0, unsafe 1923/1919/0, stubs 5/311 | VR4e.md | RF4e-1-applied.md | R4e-3.md | docs/phase2/w4-build/BF4e.md | |
| TT4e-2 | test part 02 (455-879) | haiku/low | done 6678996: 7 TEST_F, 10 gaps, DEV _test.200-205; flag set_span u32/usize |
| TT4e-3 | test part 03 (880-1327) | haiku/low | done d6cca17: 7 TEST_F, 11 gaps, DEV _test.300 (left uncommitted in DEVIATIONS.md; COORD commits per D-066) |
| TT4e-4 | test part 04 (1328-1788) | haiku/low | done a8a8ff8: 8 TEST_F, 9 gaps, DEV _test.400-406 |
| TT4e-5 | test part 05 (1789-2245) | haiku/low | done ddef0ee: 11 gaps, DEV _test.500-506 |
| COORD | reassemble src/tests/peer_mgr_wishlist_test.rs (line-check OK), test parts deleted | — | done | |
| TT4e-6 | test part 06 (2246-2625) | haiku/low | done 5e222fd: 8 gaps (committed DEVIATIONS.md whole incl. TT4e-3 line) | |
| T4f-1 | part peer_mgr.h.01 (h:1-373) | haiku/low | done 42f05a5: 1 gap; BF: h.02 must declare static tr_peer_info__n_known_connectable, field order; listen_socket_address returns ref (stub differs) (221k) | |
| T4f-2 | part peer_mgr.h.02 (h:374-723) | haiku/low | done 37b1a39: 0 gaps, DEV 050 (223k) | |
| T4f-3 | part peer_mgr.cc.02 (cc:367-706) | haiku/low | done 338fa8d: 4 gaps, DEV 100-104 (329k) | |
| T4f-5 | part peer_mgr.cc.04 (cc:1148-1598) | haiku/low | done 2a89beb: 3 gaps, DEV 200-203; BF: peers type (cc.02 concrete vs peer_msgs dyn), session blocklist()/top_bandwidth_ (322k) | |
| TT4f-1 | net_test.cc.01 (1-340) | haiku/low | done 915a8d6: 9 TEST_F, 2 gaps; wrong trailer (180k) | |
| T4f-4 | part peer_mgr.cc.03 (cc:707-1147) | haiku/low | done 7adfcdb: 1 gap, DEV 150-155; BF: tr_peerMsgs→tr_peer base cast, virtual calls, Peers types (notes); wrong trailer (243k) | |
| TT4f-2 | net_test.cc.02 (341-686) | haiku/low | done 1ef9bab: 14 TEST_F, 0 gaps (77k) | |
| TT4f-3 | net_test.cc.03 (687-977) + tr_peer_info_test.rs | haiku/low | done 67c4918: 8+2 TEST_F, 0 gaps, DEV tr_peer_info_test.300-301 (174k) | |
| COORD | reassemble src/tests/net_test.rs (line-check OK, 31 TEST_F), parts deleted | — | done 96fcd33 | |
| T4f-7 | part peer_mgr.cc.05 (cc:1599-2014) | haiku/low | done e5704c5: 0 gaps, DEV 300; wrong trailer (247k) | |
| T4f-6 | part peer_mgr.cc.01 (cc:1-366) | haiku/low | done f930e92: 2 gaps; BF: cc.03:533 CompareAtomsByUsefulness operator_call (256k) | |
| T4f-8 | part peer_mgr.cc.06 (cc:2015-2436) | haiku/low | done 067232c: 0 gaps, DEV 350-351 (partial_sort→sort); BF: stub members, updateInterest sig, peers type (212k) | |
| T4f-9 | part peer_mgr.cc.07 (cc:2437-2856) | haiku/low | done 0b10092: 0 gaps, DEV 400-404; wrong trailer (237k) | |
| COORD | reassemble src/peer_mgr.rs (line-check OK, 2 sections, 6608 rs lines), parts deleted | — | done c9350bf, D-096 | |
| BF4f | build-fix peer_mgr + net_test + tr_peer_info_test, stubs (D-095), target 367/367 | haiku/low | partial 64f38c4: cargo check clean; handover at 289k | docs/phase2/w4-build/BF4f-handover.md |
| BF4f-2 | continue BF4f: tests, CI, evidence, DEV rows, report | haiku/low | done 50dd9d6: CI PASSED, 544/0/9, 367/367/0/0, unsafe 2183/2171/0, stubs 5/322; stubs/peer_mgr.rs deleted, stubs/announcer.rs created (200k) | docs/phase2/w4-build/BF4f.md |
| R4f-1 | review header + net_test | haiku/low | done 3baa845: reject 0/2/4 (net_test clean) | R4f-1.md |
| R4f-2 | review cc:1-1147 + tr_peer_info_test | haiku/low | done a3b7379: reject 0/10/3, test sign-off (312k) | R4f-2.md |
| R4f-3 | review cc:1148-2014 | haiku/low | done 5816498: reject 2/7/5 (MaxConnectionsPerPulse 9000 vs 9) | R4f-3.md |
| R4f-4 | review cc:2015-2856 + BF other files | haiku/low | done (no file: harness; COORD stored 8a73b3a): reject 0/13/4, 5 COORD | R4f-4.md |
| COORD | rulings D-097 | — | done 8a73b3a | |
| RF4f-1 | fix D-097 (a)-(e),(g) + R4f-2/R4f-3 findings (aliasing) | sonnet/low | done 1d8a9ac: R4f-2 13/13, R4f-3 11/14 (11 rule-form, 13→RF4f-2, 14 cosmetic: COORD accepts), CI PASSED, 544/0/9, 367/367 (233k) | RF4f-1-applied.md |
| RF4f-2 | fix R4f-1/R4f-4 rule/cosmetic findings + locator sweep | haiku/low | done 289e1f9: R4f-1 4/2, R4f-4 13+C3 exception, CI PASSED, 544/0/9, 367/367 (230k; left a background child COORD could not stop, tree clean) | |
| VR4f | verify + 4f evidence | haiku/low | done d0e6465: tests/session/announcer sign-off; peer_mgr reject (2 rule), stubs/torrent reject (DEV 652 vs D-022); CI PASSED, 544/0/9, 367/367/0/0, MISSING 0, stubs 322 (246k) | VR4f.md |
| COORD | rulings D-098 | — | done bfbd697 | |
| RF4f-3 | fix D-098 (1)-(4) | haiku/low | done 98bef06: CI PASSED, 544/0/9, 367/367 (130k) | RF4f-3-applied.md |
| VR4f-2 | re-verify RF4f-3 + final evidence | haiku/low | done 662d760: torrent/session/announcer stubs sign-off; peer_mgr locator-only reject; CI PASSED 544/0/9, 367/367/0/0, unsafe 2213/2203/0, stubs 323 (126k) | VR4f-2.md |
| RF4f-4 | DEV locators 200/502/503/603 | haiku/low | done 24ee852 (COORD checked) | |
| T4g-1 | announcer_common.rs whole + part announcer.h.01 | haiku/low | done 907ef6a: 1 gap; BF: TR_ANN_* u8, AddBytes i32 (peer_mgr callers), dns_lookup body in udp cc.03 (236k) | |
| T4g-7 | part announcer_udp.cc.01 (udp:1-361) | haiku/low | done eea5f83: 0 gaps, DEV udp.001; BF: StackBuffer Clone, response Default/Clone, compare_failed (269k) | |
| T4g-2 | part announcer.cc.01 (cc:1-363) | haiku/low | done 15e8f69: 1 gap, DEV 050-053 (313k) | |
| T4g-3 | part announcer.cc.02 (cc:364-775) | haiku/low | done 37255cc: 0 gaps, DEV 100-103 (277k) | |
| T4g-8 | part announcer_udp.cc.02 (udp:362-673) | haiku/low | done 4b5948a: 0 gaps, DEV udp.050-051; BF: AsyncFuture::wait_for (271k) | |
| T4g-4 | part announcer.cc.03 (cc:776-1170) | haiku/low | done 7486cf3: 0 gaps, DEV 150-158 (240k) | |
| T4g-9 | part announcer_udp.cc.03 (udp:674-912) | haiku/low | done 6a22cfc: 0 gaps, DEV udp.100 (187k) | |
| COORD | reassemble src/announcer_udp.rs (line-check OK), parts deleted | — | done 3565a12 | |
| T4g-5 | part announcer.cc.04 (cc:1171-1484) | haiku/low | done cee3c8a: 0 gaps, DEV 200-203, UB-announcer-001 (id outside range: BF/R renumber) (277k) | |
| T4g-6 | part announcer.cc.05 (cc:1485-1834) | haiku/low | done d37b788: 1 gap, DEV 250-253 (271k) | |
| COORD | reassemble src/announcer.rs (line-check OK after adding missing cc:1170 `//|`), parts deleted, D-101 | — | done ad8c7e9 | |
| BF4g | build-fix announcer*, stubs (D-100), target 544/0/9, 367/367 | haiku/low | done f188b01: CI PASSED, 544/0/9, 367/367/0/0, MISSING 0; stubs/announcer.rs deleted, stubs/announcer_http.rs created; DEV announcer.500-502, udp.500-501 (216k) | docs/phase2/w4-build/BF4g.md |
| R4g-1 | review announcer_common + announcer.h + cc:1-775 | haiku/low | done (stored by COORD): common sign-off; announcer reject 0/9/0 | R4g-1.md |
| R4g-2 | review cc:776-1834 | haiku/low | done (stored 6ad595c): reject 0/5/2 | R4g-2.md |
| R4g-3 | review announcer_udp + BF other files | haiku/low | done (stored 23a5e51): udp reject 1/5/4; BF hunks sign-off | R4g-3.md |
| COORD | rulings D-102 | — | done 8a78ff4 | |
| RF4g-1 | D-102 (a)-(d) aliasing, list walks, Option callbacks, R4.5 | sonnet/low | done 6aeb131: (a)-(d) applied; request-level `&mut self` methods not applied (Miri candidate, COORD accepts); DEV announcer.600-601, udp.600, udp.051 withdrawn; CI PASSED, 544/0/9, 367/367 (210k) | RF4g-1-applied.md |
| RF4g-2 | D-102 (e)-(j) + remaining findings + project-wide locator sweep (after RF4g-1) | haiku/low | done 6150fe0: 17/1 (R4g-3 10 rulebook candidate); sweep 521 DEV + 6 UB rows re-anchored, ~50 pre-W4 active rows have no code tag (open issue for the wave handover; the 10 parts/ ones are already WITHDRAWN by separate rows); CI PASSED, 544/0/9, 367/367 (262k) | |
| VR4g | verify + 4g evidence | haiku/low | done 8c5070f: all code files sign-off; DEVIATIONS 2 rows (fixed RF4g-3 521c7be, COORD checked); CI PASSED, 544/0/9, 367/367/0/0, unsafe 2521/2510/0, stubs 333 (302k) | |

## Status for the successor COORD
COORD2 handover: 4a-4e closed; read D-073..D-094 first. Counts at 4e end: CI PASSED, cargo test 511/0/9, pass-compare 334/334/0/0 (+7 extra), unsafe 1923/SAFETY 1919/MISSING 0, stubs 5 files/311 items. Evidence logs: ci-logs/*-p2w4-4e-final*. Nothing in flight except the hung container (see blocker); tree clean. Resume at **4f**. COORD3 (2026-11-14): 4f plan D-095, batch 1 T4f-1/2/3 started.

## Sub-wave status
- **4a CLOSED** (D-077): LEDGER 14 rows set. Residuals: tr_rand_obj POD reliance; session_alt_speeds outer &mut frames (Miri list).
- **4b CLOSED** (D-082): LEDGER 4 rows set. Carried: R-P1 (Miri), R-W2/R-W3 low, RS-3 log.rs (Miri/follow-up), peer_mgr stub &mut tr_torrent re-check at 4f (resolved in 4d, D-089).
- D-074 amendments: announcer-test → W5; net-test → 4f; parts per w4-plan §4.
- **4c CLOSED** (D-086): LEDGER 4 rows set (tests_pass n/a; handshake-test is W5). Carried: VR4c/VR4c-2 residuals none blocking; rulebook 1.5 candidates in D-084.
- **4d CLOSED** (D-090): LEDGER 2 rows set. Carried: C4 structural (D-089).
- **4e CLOSED** (D-094): LEDGER 3 rows set. Carried: stale test DEV locators (cosmetic).
- **4f CLOSED** (D-099): LEDGER 4 rows set. Carried: D-097(h) Miri list, D-097(i) W5 items, session.004 (D-098(1)).
- **4g CLOSED** (D-103): LEDGER 4 rows set. **Wave 4 CLOSED**; wave handover handover/phase-2-wave-4.md.
- **Previously next: 4f** (peer-mgr 3,6k lines: header + 4 `.cc` parts per w4-plan §4 A4, refine to ≤ ~450-line parts as D-087/D-091; tests `net-test` (977) and `tr-peer-info-test` (161); supersedes stubs/peer_mgr.rs, creates the `announcer` stub; keep the D-089 raw-pointer `tr_peerMgrGetNextRequests` signature or re-point both callers). Then 4g (announcer, announcer-udp, announcer-common; supersedes the announcer stub). Order lessons: run the header and class-body parts first, then the rest (D-090); RF on sonnet/low; builds per D-092 until the hung container is gone. COORD brief for successors: handover/coord-brief-wave-4.md.

## Open blocker for OWNER
- Hung container e4f761f48c61 (`cargo test -p libtr…`, infinite loop in an old build of peer_mgr_wishlist) holds `<scratchpad>/cargo.lock` and `/w/target/linux`; stopping it was permission-denied. Stop it with `docker stop e4f761f48c61` and `rmdir <scratchpad>/cargo.lock`. Until then, workers use target/linux2 + cargo2.lock (D-092).

## Lessons
- 4e: a haiku build-fix ran a test in the background that hung (infinite loop) and could not be stopped; briefs now require foreground runs and `timeout` around every test command (D-092).
- Translators run before the parts they depend on finish assume names; the build-fix then has to reconcile them (D-090).
- Translator bundles of ~550-650 upstream lines cost haiku ~340k tokens (over 300k): keep W4 translator tasks ≤ ~450 lines.
- Every W4 file so far needed a sonnet aliasing round (&mut self across re-entrant callbacks, D-075(e)); plan RF on sonnet/low directly for callback-heavy files (handshake, peer-msgs, peer-mgr, announcer*). Reviewer verdicts often ask for COORD rulings; record them as D-entries before RF.
- R4a-1's harness refused to write the report file; briefs now say the file is required, else put it in the final reply.
