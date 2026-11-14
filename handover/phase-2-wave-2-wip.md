# Phase 2 Wave 2 WIP (COORD)

Read PLAN.md, OPERATING_RULES.md, handover/phase-2-wave-1.md, DECISIONS.md D-052.., docs/phase1/briefs.md, docs/phase2/w1-briefs.md, docs/phase2/w2-briefs.md. Branch `port`. Wave 2 only; do not start Wave 3.

## Scope (D-052)
Modules (9; 7,037 lines): announce_list, api_compat, clients, magnet_metainfo, makemeta, net (pulled forward from W3; split by file D-053), torrent_files, torrent_metainfo, web_utils.
Tests (7; 2,071 lines; 86 pass-list cases): announce_list_test 33, clients_test 3, json_test 28, magnet_metainfo_test 3, remove_test 6, torrent_files_test 8, web_utils_test 5.
Re-waved: api-compat-test → W5 (reaches rpcimpl at run time). Stubs to supersede: stubs/net.rs, stubs/torrent_metainfo.rs, stubs/api_compat.rs.

## Pipeline
(a) translators T01–T09 + test translators TT01–TT04 in parallel; (b) reassemble net parts; (c) dev image locales (D-054) + build-fix LA, then LB (haiku); (d) reviews R01–R12 in parallel with build-fix; (e) rulebook change list if needed; (f) review-fix per layer; (g) verification re-review; (h) cleanup/evidence (CI, pass-compare, count-stubs, count-unsafe MISSING); (i) LEDGER, effort log, handover.

Layers (D-053): LA = clients, torrent_files, net, web_utils + clients_test, json_test, remove_test, web_utils_test. LB = announce_list, magnet_metainfo, torrent_metainfo, makemeta, api_compat + announce_list_test, magnet_metainfo_test, torrent_files_test.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| T01 | clients | haiku/low | done 516f75f (0 gaps; dev .001-.010; UB-clients-001..004; log lines landed in 8744c55) | |
| T02 | announce_list, magnet_metainfo | haiku/low | done e26f9a2+a68e863, 6efd900 (5 gaps stl; dev announce_list.001, magnet_metainfo.001-002; UB-announce_list-001..003, UB-magnet_metainfo-001/002) | |
| T03 | torrent_files | haiku/low | done ef13384 (2 gaps transform/back_inserter; dev .001-.004; UB-torrent_files-001/002) | |
| T04 | torrent_metainfo | sonnet/low | done e89e080 (4 gaps; dev .001-.011; UB-torrent_metainfo-001/002) | |
| T05 | api_compat | sonnet/low | done 0c9e0b6 (9 gaps; dev .001-.003; UB-api_compat-001) | |
| T06 | web_utils | haiku/low | done 6b2fabe (2 gaps; dev .001-.002; UB-web_utils-001) | |
| T07 | makemeta | haiku/low | done 8744c55 (4 gaps stl async/log2/clamp/lround; dev .001; UB-makemeta-001/002) | |
| T08 | net.h part | haiku/low | done df30b59 (10 gaps: 3 copy_n into OutputIt, 7 std::hash specialisation) | parts/net.h.01.rs.part |
| T09 | net.cc part | haiku/low | done a71306c (0 gaps; dev net.001-.018); reassembled src/net.rs line-check OK, parts deleted | |
| TT01 | announce_list_test | haiku/low | done 124fd1c (33/33 tests, 199/199 asserts, 0 gaps, dev .001) | |
| TT02 | clients_test, json_test | haiku/low | done 88758e3 (3/3 tests 1/1 asserts; 7 TEST_P ×4 = 28, 61/61 asserts; 4 gaps adjacent literal concat) | |
| TT03 | magnet_metainfo_test, web_utils_test | haiku/low | done 3d78076, 5985e14 (3/3 tests 17/17 asserts; 5/5, 110/110; 0 gaps) | |
| R02 | review announce_list, magnet_metainfo | haiku/low | done b7e08fd: announce_list sign-off (0/0/4), magnet_metainfo sign-off (0/1/0: back_inserter → 1.3 item 2) | R02.md |
| R03 | review torrent_files | haiku/low | done 60e4699: reject 0/5/1 (one finding is BFA's uncommitted in-progress dev .005/.006 — check after BFA) | R03.md |
| R04 | review torrent_metainfo | haiku/low | done 7ec069b: reject 0/4/3 | docs/phase2/w2-reviews/R04.md |
| R01 | review clients | haiku/low | done 5c3da0e: reject (3 wrong-behaviour, 3 rule, 1 cosmetic; `as char` not byte-exact for 0x80..0xFF) | R01.md |
| R05 | review api_compat | haiku/low | done (stored by COORD): reject 1/4/2 (iter_mut + replace_key aliasing UB; JsonRpc:: qualifier; vec_[pos].1 access) | R05.md |
| R06 | review web_utils | haiku/low | done 817b7a4: reject (0 wrong-behaviour, 3 rule, 2 cosmetic) | R06.md |
| R07 | review makemeta | haiku/low | done 92063c4: reject 0/8/2 | R07.md |
| R08 | review net.h section | haiku/low | done 6a41090: reject 4 wrong-behaviour (copy_n gap bodies left `unimplemented!` net.rs:340,351,976; IPv6 hash arm panics :1153), 1 rule (no Hash glue for tr_socket_address), 1 cosmetic | R08.md |
| R09 | review net.cc section | haiku/low | done f93e2d8: reject 1/2/2 (is_valid_for_peers drops `!` on port empty, net.cc:710) | R09.md |
| RE2 | apply RULEBOOK 1.3 (D-056, docs/phase2/rulebook-1.3-changes.md) | haiku/low | done 48e3b84 (19/19; core 352 lines; commit has a model-specific trailer, D-041 recurrence, history not rewritten) | RULEBOOK.md |
| SH1 | shim OutputIt/back_inserter/copy_n/copy/transform; variant.rs Map entry_at glue (1.3 items 2, 14) | haiku/low | done ea56a4c: CI PASSED; shim/iter.rs (OutputIt::put, BackInserter, back_inserter, copy_n, copy, transform — all `unsafe fn`, callers need unsafe+SAFETY); tr_variant__Map::entry_at/_mut | ci-logs/ci-run-p2w2-SH1.log |
| BFB | build-fix LB (announce_list, magnet_metainfo, torrent_metainfo, makemeta, api_compat + 3 tests; stubs torrent_metainfo/api_compat removed; rpcimpl stub) | haiku/low | done 8791e3e: CI PASSED; pass-compare 225/225 (LB 44, LA 42, earlier 139) | docs/phase2/w2-build/BFB.md |
| RFA | review-fix module files clients, torrent_files, web_utils, net (R01, R03, R06, R08, R09 + 1.3 items) | haiku/low | done b447684: CI PASSED, 225/225; 19 applied, 10 not applied (accepted, D-057; R06 F-1 → RFB) | docs/phase2/w2-reviews/RFA-applied.md |
| RFB | review-fix modules announce_list, magnet_metainfo, torrent_metainfo, makemeta, api_compat (R02, R04, R05, R07 + 1.3 items) + web_utils R06 F-1 + clients D-057 entries | haiku/low | done a33db86: CI PASSED, 225/225; ~55 applied, 9 not applied (accepted, except item 18 in torrent_metainfo → RFC) | RFB-applied.md |
| RFC | review-fix the 7 test files (R10, R11, R12 + 1.3 items 7, 9) + torrent_metainfo item 18 | haiku/low | done 323aeea: CI PASSED, 225/225; 16 applied, 8 not applied (accepted: conform to 1.3 items 7/9, R4.20 both forms, gtest base SetUp no-op, shim locale name authoritative) | RFC-applied.md |
| VR1 | verify RFA (clients, torrent_files, web_utils, net) | haiku/low | done (stored by COORD): clients, web_utils sign-off; torrent_files reject (1 rule: in-place transform not shim), net reject (2 rule: net.023 tag missing; 3 from_compact copy_n as ptr::copy) | VR1.md |
| VR2 | verify RFB (announce_list, magnet_metainfo, torrent_metainfo, makemeta, api_compat) | haiku/low | done 17096c3: 4 sign-off; makemeta reject (1 latent wrong-behaviour: std::async drop must join → D-058); 2 cosmetic (announce_list.rs:550, api_compat.rs:1566) + 2 DEV notes | VR2.md |
| VR3 | verify RFC (7 test files + torrent_metainfo item 18) | haiku/low | done 12fc1b1: 5 sign-off; announce_list_test reject (8 unsafe w/o SAFETY), remove_test reject (tr_strbuf ptr cast w/o DEV/glue); 2 cosmetic json_test | VR3.md |
| RFD | fix VR1/VR2/VR3 residuals + shim async_launch (D-058) + count-unsafe MISSING in CI | haiku/low | done 1ca0a7a: CI PASSED (now incl. count-unsafe MISSING step), 225/225; all applied except 3 accepted (DEV <line> informational; std_locale shim name; remove_test.001 test deviation) | RFD-applied.md |
| VR4 | verify RFD diff | haiku/low | done 4ef7c35: all sign-off (cosmetic only) | VR4.md |
| CL | evidence: final CI, cargo test, pass-compare, count-stubs, count-unsafe, gap tags | haiku/low | done 35606b3: CI PASSED; 225/225; workspace 387 passed/5 ignored/0 failed; stubs 8 files 217 items; unsafe 855/SAFETY 842 MISSING 0; gaps 136 (W2 files 14); DEV 246; UB 41; no unimplemented! outside stubs | ci-logs/*-p2w2-final* |
| BFA | build-fix LA (stubs/net.rs removed; shim::sys IN6_*; tr_strbuf PartialEq; HasCStr overload fix; depthFirstWalk pub) | haiku/low | done d4dadc9: CI PASSED; pass-compare LA 42/42 (clients 3, json 28, remove 6, web_utils 5) | docs/phase2/w2-build/BFA.md, ci-logs/*-p2w2-LA* |
| R10 | review announce_list_test, clients_test | haiku/low | done 0731803: both reject (0 wrong-behaviour, 3 rule, 3 cosmetic) | R10.md |
| R11 | review json_test, magnet_metainfo_test, web_utils_test | haiku/low | done a34f68f: json reject (0/1/4), magnet sign-off (0/0/1), web_utils_test reject (3 wrong-behaviour: `http://` dropped in literals ~289/309/329; 1/2) | R11.md |
| R12 | review remove_test, torrent_files_test | haiku/low | done 3d333e6: both reject (0 wrong-behaviour, 3 rule, 2 cosmetic; asserts 24/24, 34+4/34+4). Commit also swept in BFA's staged stubs/net.rs deletion (harmless; intended by BFA); R12 then ran `git reset` HEAD~1 and back — reflog shows no loss | R12.md |
| TT04 | remove_test, torrent_files_test | haiku/low | done 736443a (6/6 tests 24/24; 8/8, 34/34 + 4 assert; 6 gaps) | |
| LOC1 | dev image locales (D-054) | haiku/low | done 4f31371 (locale -a OK) | docker/dev/Dockerfile |

## Status (latest)
- WAVE 2 COMPLETE: see handover/phase-2-wave-2.md. CI PASSED, pass-compare 225/225 (W2 86/86), 16/16 files signed off, LEDGER updated (26 rows).
- Next after RFC: VR3 (tests + torrent_metainfo item 18), fixes of any VR rejects, then CL (final CI, pass-compare, count-stubs, count-unsafe MISSING, gap tags), LEDGER, handover/phase-2-wave-2.md.
- D-056 RULEBOOK 1.3 change list (10f9d7c); RE2 applied 48e3b84. Next after BFA: SH1 shim (OutputIt/back_inserter/copy_n/copy/transform; Map::entry_at glue in variant.rs), then BFB (layer LB), then review-fix RF-A (LA files) / RF-B (LB files) applying R01–R12 findings + 1.3 output-changing items, then verification VR, cleanup/evidence, LEDGER.
- net.rs reassembled c66d224 (parts deleted). BFA running; reviews running. All translations done.
- D-052..D-054 recorded (ee1620d). Translators and test translators spawned. D-055 (OWNER: COORD handover at ~300k, worker replies ≤50 words) recorded in OPERATING_RULES (9fe9f79).

## Rulebook issues collected
- TT03: magnet_metainfo_test.rs:91,93,128 std::begin/size on translated class → used members (R4.15 container rows vs translated classes). web_utils_test.rs:380,393: tr_url_parsed_t string_view fields → *const [u8] (R4.15 stored string_view) forces 68 unsafe reads in tests; candidate rule.
- TT01: std::begin/end/equal/size/empty on a translated class with members (announce-list-test.cc:60,87,405-410) → used members/iter().eq() (same as TT03; candidate R4.15 line: free std:: accessors on translated classes call the members). Struct declared in a function body (announce-list-test.cc:335): placement unstated, emitted after its `};`.
- TT02: `char*`+buflen c_char vs u8 undecided (R4.1; tr_clientForId assumed `*mut c_char` as log.rs:599); no rule for adjacent string-literal concatenation (4 gaps json_test), `"…"sv` with `\xNN`≥0x80 (used b"…"), std::copy into std::array (copy_from_slice).
- TT04 (for build-fix LA/LB): remove_test/torrent_files_test call the `char const*` overloads of tr_sys_path_is_same/rename where C++ picks the `T const&` template (tr_pathbuf): build-fix must call the template overload and give tr_strbuf the HasCStr impl it needs (2 gaps). tr_strbuf lacks PartialEq glue (R4.21, rule-mandated; 4 gaps compare .sv()). test_fixtures.rs:88 depthFirstWalk is `static` in a header → `pub` per §2.3 (fix in build-fix).
- T06: no rule for template over a back-insert iterator (concretised to &mut Vec<u8>, gap); `else if (init; cond)` (R4.10); second libc-header tag (R4.26: used `already imported`); default/read of stored `*const [u8]` views (R4.15); §1.1 namespace-tag placement vs bitfield.rs:300 practice.
- T08: no rule for explicit `std::hash<T>` specialisation (net.h:583) and `std::copy_n` into a generic OutputIt (net.h:190,196,523). shim::sys lacks IN6_IS_ADDR_* (D-039; build-fix LA adds them).
- T07: `}` before `else` placement (used `} else {` on the else `{` line); lambda body lines inside multi-line statement placement; std::async/log2/clamp/lround unmapped; string value macro type (TR_NAME as &[u8]); `auto const&` getter on scalar.
- T01: forwarding variadic overload naming (`buf_append__2` macro: ordinal name, base case, assigning caller vars) under R4.6; fmt `{}` on C++ `char` (used `x as char`; libraries.md); switch case bodies spanning lines placement (R4.10); class declared inside a function (names.md); `<cctype>` with `use libc;` tag.
- T05: `if (auto const x = opt)` condition declaration (R4.10; variant.rs precedent); generic lambda with if constexpr to std::visit (local struct + trait); `sv == b"x"[..]` example in strings-containers.md does not type-check; std::initializer_list unmapped; enum→tr_variant impls for tr_encryption_mode/JsonRpc::Error::Code may duplicate later impls (build-fix: watch for conflicting impls).
- T03: R4.10 for+continue+break: `'cont: {}` block cannot take plain `break` (E0695); used labelled `'loop_i: while` (rule needs a form for break inside the cont block: `break 'loop_i`). Multi-line declaration tagging (tagged every content line). std::transform into back_inserter unmapped.
- T09: `<climits>` use-libc row vs once-per-file (used already imported); system socket macros IP_TOS/TCP_CONGESTION/SOL_TCP/IPV6_V6ONLY (glibc-defined, via libc); w1 vs w2 briefs disagree on part first line (w2 wins); `TR_ASSERT(ref != nullptr)` on a reference param (R4.13); local custom-deleter unique_ptr (R4.7); positional fmt::runtime (libraries.md). Build-fix: net.cc part added `use std::ffi::{c_char, c_void};` — drop if duplicate.
- T02: R4.10 continue-wrap needs a loop label for plain `break` inside `'cont` (E0695; same as T03); else-if with init; std::none_of, string::replace, back_inserter onto tr_strbuf unmapped; repeated project-header include tag.
- R01 → ruling planned (1.3): fmt `{}` on a C++ `char` value is `shim::B(&[c])` (one-byte slice, byte-exact per D-031), never `c as char`.
- Process: briefs from now on tell workers to commit with `git commit -m … -- <paths>` (pathspec commit) so another worker's staged files are never swept in, and never to run `git reset`.
- R05: JsonRpc qualifier (§2.3 top-level namespace flattening applies to every top-level namespace?) → ruling needed; `iter->second` on a Map position (needs variant.rs accessor or rule); mutate-during-iteration sound form (index loop); enum→tr_variant glue not a gap.
- R08: gap translations must never be `unimplemented!` (translate as closely as possible). Rulings needed: output iterators (copy_n/copy/transform/back_inserter into generic OutputIt) → shim trait; explicit `std::hash<T>` specialisation → struct with `operator_call` + `impl Hash` glue.
