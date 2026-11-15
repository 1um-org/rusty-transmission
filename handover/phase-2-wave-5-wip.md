# Phase 2 Wave 5 WIP (COORD)

Read OPERATING_RULES.md, `handover/coord-brief-wave-5.md`, this file, handover/phase-2-wave-4.md ("What Wave 5 needs"), handover/phase-2-wave-3.md ("Wave 5" split), PLAN.md §3/§4/§5, DECISIONS.md D-073.., docs/phase2/w5-briefs.md (once written). Branch `port`. Wave 5 only (last wave); do not start Phase 3. Start state: b4591e7 (W4 closed); brief committed 48dccc6.

## Scope
LEDGER rows not translated (43 rows, 31.3k upstream lines): modules torrent-ctor, tr-udp, announcer-http, resume, torrent (.h 1453 + .cc 2718), session (.h 1509 + .cc 2321), rpcimpl (.h 55 + .cc 2986), rpc-server (.h 212 + .cc 1045), daemon (.h/.cc/-posix), utils create/edit/show/remote (remote 3650); 20 tests (announcer, announcer-udp, api-compat, blocklist, file, handshake, lpd, makemeta, move, open-files, platform, rename, resume, rpc, session, settings, torrent-magnet, torrent-metainfo, torrent-queue, torrent, torrents) + `tests/utils/run_transmission_show.cmake`.
Absorbed deferrals: all tests moved to W5 by D-023/D-052/D-069/D-074 (announcer-test, api-compat-test, blocklist/open-files/lpd, makemeta, torrent-metainfo, torrent-queue, torrents); `test_fixtures.rs` SessionTest path; 5 stub files / 333 forward-stub items (session 158, torrent 149, torrent_ctor 21, announcer_http 4, rpcimpl 1) must all be gone at wave end (Phase 3 needs zero stubs); W4 "W5 must" items (handover/phase-2-wave-4.md: torrent_announcer before tr_announcerAddBytes, D-081 raw receivers for set_global_address/unique_lock, D-097(i) tr_torrentPeersFree box slice, DEV session.004, D-102(c) Option<Box> callbacks, D-089 signature); LEDGER stale row: net.cc/.h tests_pass (net-test passed in 4f).

## Plan (D-105, final)
Pipeline per sub-wave as W4 (D-073): T (parts of docs/phase2/w5-splits.md, ≤ ~450 lines, header/class-body parts first, D-090) → COORD reassembly + line-check (D-051) → TT (different agents) → BF → R (3-4 reviewers per 3k+ file) → RF (sonnet/low for callback-heavy files) → VR + evidence → LEDGER → wip → commit. Builds: D-104 (target/linux + cargo.lock; `timeout` on every test command). Reach analysis docs/phase2/w5-plan.md.
Sub-waves in order: **5a** torrent-ctor, tr-udp, announcer-http + announcer-test, makemeta-test · **5b** resume · **5c** torrent + torrent-queue-test, torrents-test 1-310 · **5d** session (creates stubs/rpc_server.rs) · **5e** settings-test, announcer-udp-test · **5f** rpcimpl + api-compat-test · **5g** rpc-server (0 stubs) · **5h** file-test · **5i** rpc-test, session-test · **5j** resume-test, rename-test, handshake-test · **5k** 8 small SessionTest files + torrents-test 311-319 · **5l** daemon · **5m** create, edit, show + run_transmission_show · **5n** remote.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| ENV | check hung container e4f761f48c61, cargo.lock / cargo2.lock, target/linux usability | haiku/low | done a40c3a1: container gone, target/linux free → D-104 (45k) | docs/phase2/w5-build/ENV.md |
| P0 | W5 reach analysis: tests vs modules/stubs, pass-list counts, include order, stubs per sub-wave | haiku/low | done 7ae6f4e: A1-A11 → D-105 (228k) | docs/phase2/w5-plan.md |
| P0S | split points (≤ ~450 lines) for the libtransmission W5 modules | haiku/low | done 0ee88a8: 42 parts; rpcimpl.cc.06 594 lines (194k) | docs/phase2/w5-splits.md |

| T5a-1 | torrent_ctor.rs whole (h 265 + cc 212) | haiku/low | done 56b0e11: line-check OK, 0 gaps, DEV torrent_ctor.100-102; rulebook problems strings-containers.md:22, R4.14 | |
| T5a-2 | tr_udp.rs whole (324) | haiku/low | done 3a2eb8b: line-check OK, 1 gap, DEV tr_udp.100-114; BF: tr_utp.rs:205 buf *const c_void | |
| T5a-3 | part announcer_http.cc.01 (1-324) | haiku/low | done c5b2ca9: line-check OK, 1 gap, DEV announcer_http.100-119 (292k) | |
| TT5a | announcer_test (309), makemeta_test (294) | haiku/low | done 04e9066: 7/7 + 13/13 TEST_F, 0 gaps; BF: TR_NAME (session.h) in session stub | |
| T5a-4 | part announcer_http.cc.02 (325-680) | haiku/low | done 466b0d7: 2 gaps, DEV announcer_http.150-160 (308k) | |
| COORD | reassemble src/announcer_http.rs (line-check OK, 680 lines; 1401 rs lines), parts deleted | — | done | |
| BF5a | build-fix 5a: register modules/tests, delete stubs torrent_ctor/announcer_http, tr_udp_core methods out of stubs/session.rs; target 387/387 | haiku/low | done 3c3e70e: CI PASSED, 564/0/9, 387/387/0/0, stubs 3 files/317 (207k) | docs/phase2/w5-build/BF5a.md |
| R5a-1 | review announcer_http + BF hunks | haiku/low | done 1c1b33c: reject 0/1/3 (tag between SAFETY and unsafe) | R5a-1.md |
| R5a-2 | review torrent_ctor, tr_udp + BF other files | haiku/low | done 051c2fc: reject 0/5/3, C1-C3 | R5a-2.md |
| COORD | rulings D-106 | — | done | |
| RF5a-1 | fix all R5a-1..3 findings per D-106 | haiku/low | done 9761eb7: 11/13 applied + R5a-3 A; R5a-1 3, R5a-2 2 accepted per D-106; CI PASSED, 564/0/9, 387/387 (203k) | docs/phase2/w5-reviews/RF5a-1-applied.md |
| VR5a | verify RF5a-1 + 5a evidence | haiku/low | done 68129bd: all code files sign-off; DEVIATIONS reject (17 stale stub locators); CI PASSED, 564/0/9, 387/387/0/0 (+7), unsafe 2630/2619/0, stubs 3/317 (155k) | VR5a.md |
| RF5a-2 | DEV locators (VR5a) | haiku/low | done aa5363f: 10 rows, 0 mismatches (COORD re-checked) (65k) | RF5a-2-applied.md |
| R5a-3 | review announcer_test, makemeta_test + BF test hunks | haiku/low | done 2f306c4: reject 0/2/0 + COORD (char const* vs *const u8 fixture cast) | R5a-3.md |
| T5b-1 | parts resume.h.01 (56) + resume.cc.01 (1-414) | haiku/low | done 8a49418: 0 gaps, DEV resume.100-101 (337k: over 300k at 470 lines) | |
| T5b-2 | part resume.cc.02 (415-745) | haiku/low | done fe60505: line-check OK, 1 gap, UB-resume-150 | |
| T5b-3 | part resume.cc.03 (746-1126) | haiku/low | done 2d3dc6a+8a0ea98: 0 gaps, DEV resume.200-203 (311k) | |
| COORD | reassemble src/resume.rs (line-check OK, 2 sections 1182 lines; 1997 rs lines), parts deleted | — | done | |
| BF5b | build-fix resume.rs, stub growth session/torrent; target 564/0/9, 387/387 | haiku/low | done 792e2f0: CI PASSED, 564/0/9, 387/387/0/0, stubs 3/363 | docs/phase2/w5-build/BF5b.md |
| R5b-1 | review resume.rs header + cc:1-600 + BF hunks there | haiku/low | done 6b85153: reject 0/1/1, C1-C5 (223k) | R5b-1.md |
| R5b-2 | review resume.rs cc:601-1126 + BF hunks there and in other files | haiku/low | done 04953f3: reject 0/4/1, C1-C3 (213k) | R5b-2.md |
| COORD | rulings D-108 | — | done | |
| RF5b-1 | fix R5b-1/R5b-2 per D-108 (aliasing) | sonnet/low | done 1c4e7c3: 7/0, (b)/(c) 5c carries; CI PASSED, 564/0/9, 387/387 (83k) | RF5b-1-applied.md |
| VR5b | verify RF5b-1 + 5b evidence | haiku/low | done 15dd5cd: stubs sign-off; resume.rs + DEVIATIONS cosmetic reject; CI PASSED, 564/0/9, 387/387/0/0, unsafe 2713/2702/0, stubs 3/363 (164k) | VR5b.md |
| RF5b-2 | VR5b cosmetics (22 lines indent, 6 locators) | haiku/low | done d2e7b51: CI PASSED, line-check OK; COORD re-checked 77 DEV rows (64k) | RF5b-2-applied.md |
| COORD2 | 5c plan D-110, brief docs/phase2/w5-notes/T5c-common.md | — | done | |
| T5c-1..4 | parts torrent.h.01 (1-367, DEV 010-049), .02 (368-796, 050-099), .03 (797-1235, 100-149), .04 (1236-1453, 150-199; emits struct) | haiku/low | done: 13c3e52 (3 gaps value-init, DEV 010-012; 216k), 7f9a102 (0 gaps; BF: torrent_filename, labels dup of torrent_ctor, set_files_wanted type), b505c86 (0 gaps; 190k), 85db45d (DEV 150-151, 67 fields; BF: stub CumulativeCount name); COORD: 4 header parts assembled line-check OK (1453 lines) | T5c-1..4.md |
| T5c-5..7 + TT5c | torrent.cc.01-03 (DEV 200-349); TT5c torrent_queue_test.rs + parts/torrents_test.cc.01 (1-310) | haiku/low | done: 952d51d (DEV 200-202; name_c_ field), 9a34d66 (DEV 250-252; 228k), 4c4b732 (DEV 300-301; 283k; stub run_in_session_thread arity, file_count type); TT5c 246ff9e (3+4 TEST_F, 3 test DEVs) | |
| T5c-8..11 | torrent.cc.04-07 (DEV 350-549) | haiku/low (cc.06 sonnet/low after haiku stopped without output) | done: 9280e46 (8 c_str gaps, DEV 350-357, D-097(i) at 353), 4c6338c (DEV 400-405,407), 880d75b (sonnet; DEV 450-451), 4023011 (1 gap, DEV 500-503) | |
| COORD | reassemble src/torrent.rs (line-check OK, 2 sections 4171 lines; 7776 rs lines; added missing trailing blank line 2454 to part cc.06), parts deleted | — | done 00ab6b0 | |
| BF5c | build-fix per docs/phase2/w5-build/BF5c-brief.md (register, delete stubs/torrent.rs, carries, A6 check, CI) | haiku/low → sonnet/low | haiku stopped at 50k on parse errors (parts h.03, cc.02, cc.03 per rustfmt), no commit; sonnet done fea7580: CI PASSED, 571/0/9 (+7), pass-compare 394/395 (1 missing = D-110 TorrentsPieceSpanTest), unsafe MISSING 0, stubs 2 files, devcheck 0; A6: no case reaches session (227k) | BF5c.md |
| R5c-1..3 | review torrent.h 1-796 / torrent.h 797-1453 + tests / torrent.cc 1-815 (+ BF hunks in range) | haiku/low | R5c-1 4ed55aa reject 1/2/1 but BF hunks only (57k); R5c-2 cc3e5d8 reject 2/2/1 cross-cutting only (64k); R5c-3 09efb9e reject 1/4/1 (f32 seed_ratio_, D-075(e) in stop_if_seed_limit_reached/start_in_session_thread/stop_now, TR_IF_WIN32 untagged) | R5c-1..3.md |
| R5c-1b, R5c-2b | full line-by-line completion of R5c-1 (rs 1-1586) and R5c-2 (rs 1587-2876, header 797-1453) | haiku/low | R5c-1b d48e175 sign-off 0/0/1 (full); R5c-2b 7419c51 reject 0/2/1 (full) | R5c-1b/2b.md |
| (rs map) | torrent.rs: h 1→3, h 797→1587, cc 1→2886, cc 816→4423, cc 1651→5884, cc 2201→6896, cc 2718→7822 (at c930116) | | | |
| R5c-4..7 | review torrent.cc 816-1650 / 1651-2200 / 2201-2718 + BF hunks in other files / tests (torrent_queue_test, torrents_test part) | haiku/low | R5c-6 1ae010d reject 0/1/1 but sampled → R5c-6b (line-by-line rs 6896-7825) running; R5c-6b 211bd52 reject 0/2/0 (full); R5c-4 a3a8b7b reject 3/2/1 (full); R5c-5 9f87f25 reject 0/2/4 (full); R5c-7 78c9e19 sign-off 0/0/1 (stored by COORD) | |
| COORD | rulings D-111 | — | done | |
| RF5c-1 | D-111 (b)-(i): c_str buffers, null check, volatile, tags/DEV rows, SAFETY in test part, placeholder, cosmetics | haiku/low | done 517f3f1: 22 applied, 3 not (R5c-3 1 rejected D-111(c); R5c-5 layout, R5c-4 7 → RF5c-2); CI PASSED 571/0/9; devcheck 0 new (178k) | RF5c-1-applied.md |
| RF5c-2 | D-111 (a) aliasing | sonnet/low | done d4dec27: 12/12 (a) fixed (raw receivers, emit form, verify_done_callback_ take/restore), DEV 552/556 rewritten, 557/558 new; CI PASSED 571/0/9; devcheck 0 new (142k) |
| VR5c | verify RF5c-1/2 vs D-111 + 5c evidence (ci-logs/*-p2w5-5c-final.log) | haiku/low | adf5417 partial (64k): spot-check sign-off torrent.rs D-111(a), test-part SAFETY 12/12; peer_mgr DEV locators +1 stale; no evidence run | VR5c.md |
| RF5c-3 | peer_mgr DEV locators | haiku/low | done 1d11139; remaining devcheck: session_id.005, webseed.003 (origin to check) | RF5c-3-applied.md |
| VR5c-2 | full verification (all D-111 sites, torrent_queue_test, stubs/session.rs) + evidence | sonnet/low (haiku partial) | done 97d287d: torrent.rs sign-off D-111, tests/stubs/DEV sign-off; open W1-W5 (2 rule-form, 3 cosmetic), C1-C2 → D-112; evidence: fmt/build/clippy pass, line-check 135 OK, 571/0/9, pass-compare 394/395 (D-110 miss), MISSING 0, stubs 2 files/198 items (108k) | VR5c-2.md |
| RF5c-4 | D-112 fixes + housekeeping locators + full CI (literal CI PASSED) | haiku/low | done 2bd765e: CI PASSED 571/0/9 (88k); it deleted DEV session_id.005/webseed.003 rows (already WITHDRAWN) → COORD restored 45ca415 (ledger append-only) | RF5c-4-applied.md |
| VR5c-3 | verify RF5c-4 diff + restore | haiku/low | done 87728d9: sign-off | VR5c-3.md |
| COORD | LEDGER 8 rows, D-113 (5c closed) | — | done | | RF5c-2-applied.md |
| COORD3 | 5d plan D-114, brief docs/phase2/w5-notes/T5d-common.md | — | done | |
| T5d-1..4 | parts session.h.01 (1-389, DEV 010-049), .02 (390-824, 050-099), .03 (825-1202, 100-149), .04 (1203-1509, 150-199; emits struct) | haiku/low | done: 7756ede (0 gaps; 157k), 9731b61 (5 gaps, DEV 050-054; run_in_session_thread raw receiver → BF callers), c640747 (DEV 100-101; 174k), 544fd03 (1 gap drop order; emits struct; 114k) | T5d-1..4.md |
| T5d-5..8 | parts session.cc.01 (1-390, DEV 200-249), .02 (391-783, 250-299), .03 (784-1225, 300-349), .04 (1226-1641, 350-399) | haiku/low | done: fa25c71 (0 gaps, DEV 200-201; 227k), aaee370 (3 gaps, DEV 250-255; BF: bound_ipv4_/v6_ Option<Box>, onCanRead extern C), d1e64ff (DEV 300-304; missing trailing blank `//|` 1225 → COORD at reassembly; 124k), 0822ef8 (DEV 350-357; 162k) | T5d-5..8.md |
| T5d-9, T5d-10 | parts session.cc.05 (1642-2043, DEV 400-449), .06 (2044-2321, 450-499) | haiku/low | T5d-9 done 2b58247 (DEV 400-408; BF: fields blocklist_url_c_, script_c_ CStrTemp); T5d-10 done 208816b (DEV 450-458; 198k) | |
| COORD | reassemble src/session.rs (line-check OK, 2 sections 3830 lines; 7960 rs lines; added missing trailing blank `//|` 1225 to part cc.03), parts deleted | — | done 0929819, 0c72801 | |
| BF5d | build-fix per docs/phase2/w5-build/BF5d-brief.md | sonnet/low | done c8ac8dd: CI PASSED, 571/0/9, pass-compare 394/395 (D-110 miss), MISSING 0, stubs 2 files (rpcimpl, rpc_server), devcheck clean (191k); notes for review 1-6 (c_str getters session.302, CStrTemp refresh, fetch &mut cast, 130 generic SAFETY notes) | BF5d.md |
| (rs map) | session.rs at c8ac8dd: h 1→10, h 391→914, h 761→2329, h 1203→3119, cc 1→3703, cc 391→4431, cc 784→5151, cc 1226→5952, cc 1642→6755, cc 2044→7498, end 8120 | | | |
| R5d-1..6 | review rs 1-1400 / 1401-2600 / 2601-3702 + rpc_server stub + BF hunks other files / 3703-5150 / 5151-6754 / 6755-8120 | haiku/low | done: R5d-1 4140d6f reject 0/2/4; R5d-2 0be9f55 reject 0/2/2; R5d-3 adf4c2d reject 0/3/2; R5d-4 0dcef19 reject 3/4/1; R5d-5 c05dbec reject 1/4/1; R5d-6 3cb2336 reject 1/4/1 (all full ranges); BF5d devcheck claim false (42 mismatches) | R5d-1..6.md |
| COORD | rulings D-115 | — | done a769f51 | |
| RF5d-1 | D-115 (b)-(h) | haiku/low | done dafb554: (b)-(h) applied, DEV 550-552, UB-session-550/551; 571/0/9 (191k) | RF5d-1-applied.md |
| RF5d-2 | D-115 (a) aliasing + (i) locators + full CI | sonnet/low | done eff0677: (a1)-(a4), (i) applied; CI PASSED 571/0/9; devcheck session/rpc_server/announcer_http 0 (session_id.005 withdrawn, expected) (123k) | RF5d-2-applied.md |
| VR5d | verify RF5d-1/2 vs D-115 + 5d evidence (ci-logs/*-p2w5-5d-final.log) | sonnet/low | done 0b24d91: sign-off all files for D-115; W1 cosmetic (constructor SAFETY) → RF5d-3 ce049fa (haiku, comment-only, COORD checked); evidence 571/0/9, 394/395, unsafe 3356/3349/0, stubs 2/25 (98k) | VR5d.md |
| COORD | LEDGER session h/cc + fixtures note, D-116 (5d closed) | — | done | |
| COORD3 | 5e plan D-117, brief docs/phase2/w5-notes/TT5e-common.md | — | done | |
| TT5e-1..3 | parts settings_test.cc.01 (1-325), .02 (326-611), announcer_udp_test.cc.01 (1-399) | haiku/low | done: db83c23 (19 TEST_F, 44 asserts, 3 test devs), b9a745e (12 TEST_F, 45), bff8943 (fixture + 1 TEST_F, 50; 169k) | TT5e-1..3.md |
| TT5e-4/5 | announcer_udp_test.cc.02 (400-842), .03 (843-1253) | haiku/low | done: 6510b5b (8 TEST_F, 16; Rc<RefCell> capture dev), 51dd8c2 (4 TEST_F, 10) | TT5e-4/5.md |
| COORD | reassemble tests/settings_test.rs (611) and tests/announcer_udp_test.rs (1253), line-check OK, `//|` counts per part checked, parts deleted | — | done 52fd152 + this | |
| BF5e | build-fix per docs/phase2/w5-build/BF5e-brief.md | haiku/low → sonnet/low | haiku stopped at 51k (45 compile errors, uncommitted mod.rs); sonnet done 729705c: CI PASSED, 615/0/9, pass-compare 438/439 (D-110 miss), MISSING 0, stubs 2; all fixes test-side D-093(a), no DEV; devcheck COORD-checked 0 new (71k) | BF5e.md |
| R5e-1/2 | review settings_test.rs whole / announcer_udp_test.rs whole + BF5e hunks | haiku/low | done: R5e-1 cb0f0e0 reject 0/1/1; R5e-2 eb237c6 (rs 1-1250) reject 0/2/1; R5e-3 85f5a91 (rs 1251-2435) reject 0/4/1 | R5e-1..3.md |
| COORD | rulings D-118 | — | done | |
| RF5e-1 | D-118 fixes + CI | haiku/low | done 4f45f1b: CI PASSED 615/0/9; 1 fix, 4 tags, 68 duplicate comment lines removed; diffserv/std::byte rule-cited; settings_test.rs:879 `&` not applied (E0596) (99k) | RF5e-1-applied.md |
| VR5e | verify RF5e-1 diff + 5e evidence (ci-logs/*-p2w5-5e-final.log) | haiku/low | done 4de7c93: announcer_udp_test sign-off; settings_test O1 (untagged `&mut` :879) → RF5e-2 79ccb0b (comment-only, COORD checked); evidence 615/0/9, 438/439, MISSING 0, stubs 2/25 (100k) | VR5e.md |
| COORD | LEDGER 4 rows, D-119 (5e closed) | — | done | |
| COORD4 | 5f plan D-120, briefs docs/phase2/w5-notes/T5f-common.md, TT5f-common.md | — | done | |
| T5f-1..4 | h.01+cc.02 (DEV 001-049, 150-199), cc.01 (100-149), cc.05 (300-349), cc.07 (400-449) | haiku/low | done: 0bdc9d9 (DEV 001,150,151; 179k), f59f510 (DEV 100,101,103; header needs `pub use super::Error__2::*`), f4f3fa3 (DEV 300-301), ab5d490 (2 gaps nullable getter/setter, DEV 400-402; 237k) | T5f-1..4.md |
| T5f-5..7 | cc.03 (200-249), cc.04 (250-299), cc.06 (350-399, sonnet) | haiku/low; sonnet/low | done: 6fc4f7b (DEV 200-201), f0e0566 (DEV 250-254; rpcNotify free fn vs tr_session::rpcNotify), 2d21f6a (DEV 350; SessionSetter Option<Box> in cc.05, `if let Some` in cc.07) | T5f-5..7.md |
| TT5f-1/2 | api_compat_test .01 / .02+.03 | haiku/low | done: 3250414 (12 consts, `sv!(r#""#)` form; 81k), 19359b8+e1ad17c+b0a1f1e (38 consts, 3 TEST_F; 108k) | TT5f-1/2.md |
| COORD | reassemble tests/api_compat_test.rs (1364, 0c1bef0) and src/rpcimpl.rs (2 sections 3041 lines; 5321 rs lines; `//@ rpcimpl.cc` marker added before cc.01), `//|` counts per part checked, parts deleted | — | done 6f4e7b2 | |
| (rs map) | rpcimpl.rs at 6f4e7b2: h 1→3, cc 1→112, cc 451→859, cc 777→1411, cc 1227→2147, cc 1645→2962, cc 2056→3675, cc 2650→4758, end 5321 | | | |
| BF5f | build-fix per docs/phase2/w5-build/BF5f-brief.md | sonnet/low | done cb5471c: CI PASSED, workspace 618/0/9 (libtransmission binary 569 + 49 other crates), pass-compare 441/442 (D-110 miss), MISSING 0, stubs 1 (rpc_server), DEV rpcimpl.450-451; COORD devcheck rpcimpl/api_compat/session/torrent 173 checked, 2 bad = torrents.001 NOFILE, session_id.005 (withdrawn, expected); DEV locator updates of 5f rows only (123k) | BF5f.md |
| (rs map) | rpcimpl.rs at cb5471c: h 1→3, cc 1→133, cc 451→876, cc 777→1428, cc 1227→2166, cc 1645→2991, cc 2056→3729, cc 2650→4812, end 5387 | | | |
| R5f-1..5 | review rpcimpl.rs 1-1427 / 1428-2647 / 2648-3728 / 3729-5387 / api_compat_test.rs whole + BF5f hunks in lib.rs, tests/mod.rs, DEVIATIONS.md | haiku/low | done: R5f-1 aff4b8b reject 0/1/1; R5f-2 d8bc7f0 reject 0/10/3 (block layout §1.2); R5f-3 554dd33 reject 0/5/4; R5f-4 e276460 partial → R5f-4b 0bf5770 reject 0/1/0; R5f-5 a831a54 partial → R5f-5b 22a7f17 sign-off | R5f-*.md |
| COORD | rulings D-121 | — | done c726d7f | |
| RF5f-1 | D-121 (c), (d), (e) | haiku/low | done ce60970: all applied except R5f-2 9 (`let mut` needed, E0596); 618/0/9; COORD devcheck rpcimpl/torrent 101/1 (torrents.001 NOFILE) (181k) | RF5f-1-applied.md |
| RF5f-2 | D-121 (a) layout, (b) aliasing, (f) locators + full CI | sonnet/low | done 73f0760: CI PASSED 618/0/9, MISSING 0, DEV rpcimpl.501, 253/254 rewritten; COORD devcheck rpcimpl/torrent/api_compat 106/1 (torrents.001), line-check OK (289k) | RF5f-2-applied.md |
| VR5f | verify RF5f-1/2 vs D-121 + 5f evidence (ci-logs/*-p2w5-5f-final.log) | sonnet/low | done e08b9e3: sign-off, 0 open; 618/0/9, 441/442, unsafe 3507/3501/0, stubs 1/24 (68k) | VR5f.md |
| COORD | LEDGER 5 rows, D-122 (5f closed) | — | done | |
| COORD4 | 5g plan D-123, brief docs/phase2/w5-notes/T5g-common.md | — | done | |
| T5g-1..4 | rpc-server.h.01 (DEV 010-049), cc.01 (100-149), cc.02 (150-199), cc.03 (200-249) | haiku/low | done: 6b2f802 (DEV 010-011; 121k), bf4044d (DEV 100-104; 209k), 769ffe3 (DEV 150-158), 3f7e377 (DEV 200-209; hazard: `tr_rpc_server::new` runs load() before boxing → stale queued `this`, R4.8) | T5g-1..4.md |
| COORD | reassemble src/rpc_server.rs (2 sections 1257 lines; 2444 rs lines; stray `//@` in cc.03 dropped), `//|` counts checked, parts deleted | — | done 1490615 | |
| (rs map) | rpc_server.rs at 1490615: h 1→3, cc 1→641, cc 402→1360, cc 723→1894, end 2444 | | | |
| BF5g | build-fix per docs/phase2/w5-build/BF5g-brief.md (+ R4.8 constructor hazard) | sonnet/low | done 9771ca8: CI PASSED 618/0/9, pass-compare 441/442 (D-110), MISSING 0, **stubs 0 files/0 items** (stubs/ dir gone, no `#[path = "stubs` in lib.rs), R4.8 Box ctor, DEV rpc_server.250/251, rpc_server.001 withdrawn; COORD devcheck rpc_server/session/rpcimpl 119/1 (session_id.005 withdrawn); no DEV id lost (113k) | BF5g.md |
| (rs map) | rpc_server.rs at 9771ca8: h 1→3, cc 1→668, cc 402→1395, cc 723→1974, end 2557 | | | |
| R5g-1/2 | review rpc_server.rs 1-1394 / 1395-2557 + BF5g hunks in other files | haiku/low | done: R5g-1 b7742c9 reject 0/6/2 (full); R5g-2 64a28d0 reject 0/4/3 (full; R4.8 PASS) | R5g-1/2.md |
| COORD | rulings D-124 | — | done | |
| RF5g-1 | D-124 all items + full CI | sonnet/low | done 09d0ef3: all applied (R4.7: reverse fields + `[gap: drop order]`, COORD checked classes-ctors.md:322); CI PASSED 618/0/9, MISSING 0, stubs 0; COORD devcheck 119/1 (session_id.005); no DEV id lost (122k) | RF5g-1-applied.md |
| VR5g | verify RF5g-1 vs D-124 + 5g evidence (ci-logs/*-p2w5-5g-final.log) | sonnet/low | done 1483fab: sign-off, 0 open; 618/0/9, 441/442, unsafe 3627/3620/0, stubs 0/0 (66k) | VR5g.md |
| COORD | LEDGER 3 rows, D-125 (5g closed) | — | done | |
| COORD5 | 5h plan D-126, brief docs/phase2/w5-notes/TT5h-common.md | — | done a05a4c9 | |
| TT5h-1 | file_test.cc.01 (1-338, fixture + getInfo, readFile) | haiku/low | done bc6af91: 2 TEST_F, 52 EXPECT, 1 gap (__FUNCTION__) (239k) | TT5h-1.md |
| TT5h-2..4 | .02 (339-642), .03 (643-1027), .04 (1028-1394) | haiku/low | done: 074fd0f (3 TEST_F, 4 gaps; 128k), d9c76fd (6 TEST_F; 172k), bb08741 (8 TEST_F, 2 gaps; 174k) | TT5h-2..4.md |
| COORD | reassemble src/tests/file_test.rs (1394 `//|` lines, 2313 rs lines, line-check OK), `//|` counts per part checked, parts deleted | — | done | |
| BF5h | build-fix per docs/phase2/w5-build/BF5h-brief.md | sonnet/low | done bd71d39: CI PASSED, 637/0/9, pass-compare 460/461 (D-110), MISSING 0, stubs 0/0; code fix tr_session field drop order (TearDown hang, D-093(a)); DEV session.302/400/401 locators only, no id lost; COORD devcheck 84/1 (session_id.005) (112k) | BF5h.md |
| (rs map) | file_test.rs at bd71d39: up 1→1, up 643→1108, end 2313 | | | |
| R5h-1/2 | review file_test.rs 1-1107 / 1108-2313 + BF5h hunks (session.rs drop order, mod.rs, DEVIATIONS.md) | haiku/low | done: R5h-1 reject 0/5/0 (untagged beprint! sites; stored by COORD 5e0d3e1); R5h-2 3d91cb8 reject 0/1/1, BF5h drop order accepted | R5h-1/2.md |
| COORD | rulings D-127 | — | done b53d95d | |
| RF5h-1 | D-127 (a)-(c) + full CI | haiku/low | done 511f031: DEV file_test.001-010, web_test.003; c_str x2, `_this` x3; CI PASSED 637/0/9 (104k); web_test.003 tag trailing → RF5h-2 30bbb83 (own line, web_test.002 locators; 50k); COORD: no DEV id lost | RF5h-1-applied.md |
| VR5h | verify RF5h-1/2 vs D-127 + 5h evidence (ci-logs/*-p2w5-5h-final.log) | haiku/low | done b584da6: sign-off, 0 open; 637/0/9, 460/461, unsafe 3645/3638/0, stubs 0/0 (136k) | VR5h.md |
| COORD | LEDGER 6 rows, D-128 (5h closed) | — | done 4498967 | |
| COORD5 | 5i plan D-129, briefs TT5i-common.md, BF5i-brief.md, R5i-common.md | — | done ae8d0db | |
| TT5i-1, -4, -5 | rpc_test .01 (1-331), session_test .01 (1-287), .02 (288-484) | haiku/low | done: 4dee602 (7 TEST_F, 61 asserts; 254k), 65dc548 (3 TEST_F; 215k), 714daeb (9 TEST_F, DEV session_test.050 part-relative locator → BF; 252k) | TT5i-1/4/5.md |
| TT5i-2, -3 | rpc_test .02 (332-622), .03 (623-941) | haiku/low | done: 59b8b35 (6 TEST_F, 76; 139k), 98a22b1 (7 TEST_F incl. 2 DISABLED; 175k) | TT5i-2/3.md |
| COORD | reassemble src/tests/session_test.rs (484 `//|`, 909 rs; d2bffb8) and rpc_test.rs (941 `//|`, 1748 rs), line-check OK, `//|` counts checked, parts deleted | — | done | |
| BF5i | build-fix per docs/phase2/w5-build/BF5i-brief.md | sonnet/low | done 56b63c0: CI PASSED, 667/0/11 (D-129 target 665 was an arithmetic slip: 30 run), pass-compare 490/491 (D-110), MISSING 0, stubs 0; test-side import fixes only; session_test.050 locator; tools/pass-compare nested-module fix; COORD devcheck 211/2 (torrents.001, session_id.005 withdrawn), no DEV id lost (84k) | BF5i.md |
| (rs map) | rpc_test.rs at 56b63c0: up 470→879, end 1748; session_test.rs end 914 | | | |
| R5i-1..3 | rpc_test.rs 1-878 / 879-1748 / session_test.rs whole + BF5i hunks (mod.rs, pass_compare.py, DEVIATIONS.md) | haiku/low | done: 6829b06 reject 0/8/0 (get_if__2 on non-const); 3c71fd5 reject 0/1/2 (macro concat in const); 4617ce4 reject 0/3/2 (use placement, hoisted unsafe) | R5i-1..3.md |
| COORD | rulings D-130 | — | done 9276468 | |
| RF5i-1 | D-130 (a)-(d) + C1 gap tag + full CI | haiku/low | done 5e27166: 17/19 applied (2 n/a); CI PASSED 667/0/11 (158k) | RF5i-1-applied.md |
| VR5i | verify RF5i-1 vs D-130 + 5i evidence (ci-logs/*-p2w5-5i-final.log) | haiku/low | done 26c3048: sign-off; 667/0/11, 490/491, unsafe 3725/3718/0, stubs 0/0; 5 open items ruled in D-131 (160k) | VR5i.md |
| COORD | LEDGER 8 rows, D-131 (5i closed) | — | done 774a8c5 | |
| COORD5 | 5j plan D-132, briefs TT5j-common.md, BF5j-brief.md, R5j-common.md | — | done eea87a4 | |
| TT5j-1, -3, -5 | resume .01 (1-297), rename .01 (1-228), handshake .01 (1-318) | haiku/low | done: 5e340ba (5 TEST_F, DEV resume_test.001-005; 256k), a5d72a2 (1 TEST_F; 246k), 38f00ad (3 TEST_F; 301k) | TT5j-1/3/5.md |
| TT5j-2, -4, -6 | resume .02 (298-472), rename .02 (229-497), handshake .02 (319-523) | haiku/low | done: 0020ebf (8 TEST_F; 134k), 6001e55 (2 TEST_F; 208k), 59ed469+e0e05e7 (3 TEST_F, 1 gap) | TT5j-2/4/6.md |
| COORD | reassemble resume_test.rs (d304fb7), rename_test.rs (b2abad9), handshake_test.rs; line-check OK; `//|` counts checked; parts deleted | — | done | |
| BF5j | build-fix per docs/phase2/w5-build/BF5j-brief.md | sonnet/low | done f781263: CI PASSED, 689/0/11, pass-compare 512/513 (D-110), MISSING 0, stubs 0; code fixes torrent.rs (dropped `else` in on_metainfo_completed, stale file_subpath_c_ refresh; D-093(a)); torrent DEV locators shifted; no DEV id lost; COORD devcheck bad = torrents.001, session_id.005, handshake.150 (withdrawn) + handshake.201 (pre-existing parser quirk, tag present at 399) (159k) | BF5j.md |
| R5j-1..3 | resume_test.rs (819) + torrent.rs BF hunks / rename_test.rs (887) + mod.rs, DEVIATIONS.md hunks / handshake_test.rs (951) | haiku/low | done: 0de279f reject 0/2/1 + COORD (cache-refresh tags); 3570c74 reject 0/5/2 (wrapping, aliasing); b27fa29 reject 1/7/1 (latent aliasing of `res`) | R5j-1..3.md |
| COORD | rulings D-133 (+ K1 clarification) | — | done 07341e3 | |
| RF5j-1 | D-133 all items + full CI | sonnet/low | done fe84f9c: all applied; CI PASSED 689/0/11 (153k) | RF5j-1-applied.md |
| VR5j | verify RF5j-1 + 5j evidence (ci-logs/*-p2w5-5j-final.log) | haiku/low | done d6d858c: reject RN-1 (rename_test SAFETY untrue on timeout path) + K1 (39 macro-arg unsafe not hoisted); evidence 689/0/11, 512/513, unsafe 3849/3842/0, stubs 0/0 (189k) | VR5j.md |
| COORD | rulings D-134 | — | done 8d96f16 | |
| RF5j-2 | D-134 (a) UB row + SAFETY, (b) hoist + full CI | haiku/low | running | RF5j-2-applied.md |
| VR5j-2 | verify RF5j-2 diff | haiku/low | next | VR5j-2.md |

## Sub-wave status
- **5a CLOSED** (D-107): LEDGER 6 rows set (+ makemeta/net tests_pass corrections). Counts: CI PASSED, 564/0/9, 387/387/0/0 (+7), unsafe 2630/2619/0, stubs 3 files/317. Carried: D-106(a) Miri list; RULEBOOK 1.5 candidates D-106(b)/(e).
- **5b CLOSED** (D-109): LEDGER 2 rows set. Counts: CI PASSED, 564/0/9, 387/387/0/0 (+7), unsafe 2713/2702/0, stubs 3 files/363. 5c carries: D-108(b), D-108(c).
- **5c CLOSED** (D-113): CI PASSED, 571/0/9, pass-compare 394/395/0/1 (D-110 miss), unsafe 3034/3024/0, stubs 2 files/198. Carried: D-111(j), D-112 C2 (5f/5g), torrents_test part .02 (5k), Miri list additions.
- **5d CLOSED** (D-116): CI PASSED, 571/0/9, pass-compare 394/395/0/1 (D-110 miss), unsafe 3356/3349/0, stubs 2 files/25 (rpcimpl, rpc_server). Carried: Miri list additions (RF5d-2-applied.md); torrents_test part .02 (5k); D-112 C2 verify-callback residual (5f/5g).
- **5e CLOSED** (D-119): CI PASSED, 615/0/9, pass-compare 438/439/0/1 (D-110 miss), unsafe MISSING 0, stubs 2 files/25.
- **5f CLOSED** (D-122): CI PASSED, 618/0/9, pass-compare 441/442/0/1 (D-110 miss), unsafe 3507/3501/0, stubs 1 file/24 (rpc_server). Carried: Miri list additions (RF5f-2-applied.md); torrents_test part .02 (5k).
- **5g CLOSED** (D-125): CI PASSED, 618/0/9, pass-compare 441/442/0/1 (D-110 miss), unsafe 3627/3620/0, **stubs 0 files/0 items**. Carried: D-124 RULEBOOK 1.5 / Phase 3 candidates (`use libc;` repo-wide, anonymous-namespace §1.1 row).
- **5h CLOSED** (D-128): CI PASSED, 637/0/9, pass-compare 460/461/0/1 (D-110 miss), unsafe 3645/3638/0, stubs 0/0. BF5h fixed tr_session drop order (TearDown hang).
- **5i CLOSED** (D-131): CI PASSED, 667/0/11, pass-compare 490/491/0/1 (D-110 miss), unsafe 3725/3718/0, stubs 0/0. RULEBOOK 1.5 candidates listed in D-131.
- **Next: 5j** resume-test, rename-test, handshake-test (check sizes; split before a `TEST_F` at a blank line ≤ ~420 lines; adapt docs/phase2/w5-notes/TT5i-common.md, docs/phase2/w5-build/BF5i-brief.md, docs/phase2/w5-reviews/R5i-common.md; BF sonnet/low; reviewers must write their report file (one haiku returned it inline in 5h); then RF/VR). Then 5k-5n per the Plan line.
- Old 5g note: rpc-server (h 1 + cc 3 parts per docs/phase2/w5-splits.md; deletes stubs/rpc_server.rs and the `#[path]` stub entries in lib.rs → 0 stubs; test_fixtures SessionTest path goes live, D-105). Adapt docs/phase2/w5-notes/T5f-common.md (add §1.2 rules 1-3 explicitly: no block-form functions, D-122 lesson), docs/phase2/w5-build/BF5f-brief.md, docs/phase2/w5-reviews/R5f-common.md. No test file in 5g (file-test is 5h).
- Old 5f note: rpcimpl (h 1 + cc 7 parts per docs/phase2/w5-splits.md; rpcimpl.cc.06 is one 594-line function: one task, sonnet/low unless a legal cut exists, D-105) + api-compat-test (deletes stubs/rpcimpl.rs; D-112 C2 verify-callback check). Adapt docs/phase2/w5-notes/T5d-common.md, docs/phase2/w5-build/BF5d-brief.md, docs/phase2/w5-reviews/R5d-common.md / R5e-common.md.
- Old 5d note: session (h 4 + cc 6 parts per docs/phase2/w5-splits.md; deletes stubs/session.rs, creates stubs/rpc_server.rs; D-081 receivers for `set_global_address`/`unique_lock`, DEV session.004 superseded; keep `torrents()` &mut and `stats(&mut self)` forms (D-111(j)); DEV ids: session.001-009 are stub rows → header part .01 starts at 010 as D-110 did for torrent). Adapt docs/phase2/w5-notes/T5c-common.md, docs/phase2/w5-build/BF5c-brief.md, docs/phase2/w5-reviews/R5c-common.md. Give reviewers explicit rs line ranges and "every line, no sampling"; plan BF and VR on sonnet/low for session (5c: haiku failed both).
- Old 5c note: (torrent: parts torrent.h.01-04 then torrent.cc.01-07 per docs/phase2/w5-splits.md, DEV ids there; run the 4 header parts first (D-090), then the cc parts in two batches; TT5c: torrent-queue-test (181) + torrents-test lines 1-310 (one TT task, different agent; split note in LEDGER, D-105 A6); BF5c deletes stubs/torrent.rs (moves session items it needs into stubs/session.rs), applies the W4 carries (R4g-3 C4 torrent_announcer before tr_announcerAddBytes, D-097(i) tr_torrentPeersFree box slice, torrent `unique_lock` D-081 raw receiver) and D-108(b)/(c), checks the A6 caveat (no session-less torrent case reaches `session->`); expect 3-4 reviewers (4.2k lines) and RF on sonnet/low.)

## Status for the successor COORD
COORD1 (2026-11-15) handover after 5b: 5a and 5b closed (D-107, D-109); nothing in flight; tree clean. Read D-104..D-109 first, then this file's plan. Resume at **5c**. Briefs to adapt: docs/phase2/w5-notes/T5b-common.md (translator), docs/phase2/w5-reviews/R5b-common.md (reviewer); BF/RF/VR briefs follow the BF5b/RF5b-1/VR5b pattern (see their reports for scope). DEV locator check used by the COORD: `python3 -I <scratchpad>/tools/devcheck.py . <id prefixes…>` (scratchpad = /private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad; checks that each active DEV row's listed line / range start carries its `[deviation: id]` tag). Build lock: `<scratchpad>/cargo.lock` (D-104).

## Status for the successor COORD (after 5c)
COORD2 (2026-11-15) handover after 5c: 5a, 5b, 5c closed (D-107, D-109, D-113); nothing in flight; tree clean. Read D-110..D-113, then resume at **5d** (see Sub-wave status). Briefs to adapt: docs/phase2/w5-notes/T5c-common.md, docs/phase2/w5-build/BF5c-brief.md, docs/phase2/w5-reviews/R5c-common.md; RF/VR prompts follow RF5c-1/RF5c-2/VR5c-2 (reports name their scope). devcheck does not parse WITHDRAWN rows: session_id.005/webseed.003 (and old one-pipe WITHDRAWN rows) show as mismatches/NOFILE — expected, never delete ledger rows. Map rs lines for reviewers with a short script over `//|` lines (done in 5c).

## Lessons (W5)
- 5c: parallel header parts (4) then cc parts in a rolling window of ~4 worked (11 parts, one haiku gave up early → sonnet). Reassembly found a missing trailing blank `//|` line in one part: check `//|` counts per part against the split ranges before `cat`.
- 5c: haiku reviewers given only upstream ranges reviewed BF hunks or sampled; with explicit rs line ranges + "every line, no sampling" they did full reads. haiku BF and VR on a 7.8k-line module stopped early; sonnet/low finished. Workers may delete ledger rows to quiet devcheck: forbid it in briefs.
- haiku translator tasks of 380-470 upstream lines cost 290-340k tokens (T5b-1 at 470 lines: 337k); keep parts ≤ ~420 where a legal cut exists.
- Parallel translation of independent-helper parts (resume) worked: the build-fix reconciled the few cross-part signatures cheaply.
- Reviewers reliably find missing DEV rows for fmt→`bformat!` sites and stale DEV locators after build-fix; ask BF/RF workers to run a locator check before handing back.
- Aliasing in torrent-member helpers (resume) needed sonnet/low (D-108(a)); plan RF on sonnet for torrent and session.

## Lessons carried from W4
- haiku ~250-330k tokens per 350-450-line part; never bundle more. Run header/class-body parts first (D-090). Plan RF on sonnet/low for callback-heavy files (D-075(e)). Briefs: explicit `model`, foreground only, `timeout` on every test command, pathspec commits with the project trailer (D-096), report file required else full report in the reply, DEV id ranges per task, no sub-agent spawning by workers.

## Status for the successor COORD (after 5e)
COORD3 (2026-11-15) handover after 5e: 5a-5e closed (D-107, D-109, D-113, D-116, D-119); nothing in flight; tree clean. Read D-114..D-119, then resume at **5f** (see Sub-wave status). Briefs to adapt: docs/phase2/w5-notes/T5d-common.md (translator), TT5e-common.md (test translator), docs/phase2/w5-build/BF5d-brief.md / BF5e-brief.md, docs/phase2/w5-reviews/R5d-common.md / R5e-common.md; RF/VR prompts follow RF5d-1/RF5d-2/VR5d and RF5e-1/VR5e (reports name their scope). Run devcheck yourself after every BF/RF (BF5d claimed clean with 42 mismatches). Before reassembly check each part's `//|` count against its range (cc.03 of session missed its trailing blank line). Reviewer rs ranges ~1,200-1,600 lines each with "every line, no sampling" worked (6 reviewers for session).

## Status for the successor COORD (after 5g)
COORD4 (2026-11-15) handover after 5g: 5a-5g closed (D-107, D-109, D-113, D-116, D-119, D-122, D-125); nothing in flight; tree clean; 0 forward stubs remain. Read D-120..D-125, then resume at **5h** (see Sub-wave status). Briefs to adapt: docs/phase2/w5-notes/TT5f-common.md (test translator), docs/phase2/w5-build/BF5e-brief.md (test-only build-fix) / BF5f-brief.md, docs/phase2/w5-reviews/R5e-common.md (test reviewer) / R5g-common.md; RF/VR prompts follow RF5g-1/VR5g (reports name their scope). Run devcheck yourself after every BF/RF (`python3 -I <scratchpad>/tools/devcheck.py . <prefixes>`; expected bad rows: session_id.005 MISMATCH, torrents.001 NOFILE, both withdrawn). The BF/RF `cargo-test-*.log` files cover the libtransmission crate only (569 at 5f/5g); the workspace total in the CI log is the number to record (618 at 5g). Workers rewrite DEV locators of the current sub-wave's rows in place (accepted practice); check that no row id disappears (`comm` of the id sets before/after). haiku reviewers return partial reviews on repetitive content; narrow the scope or allow a script check (R5f-5b) and re-spawn. Translator briefs must state §1.2 rules 1-3 (no block-form functions, D-122).
