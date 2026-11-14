# Phase 2 Wave 3 handover (I/O and network)

Branch `port`. Wave 3 is closed. Wave 4 has not been started. COORD1 ran translation, reviews and sub-wave 3a up to bdbe17f. COORD2 closed the 3a paperwork and ran 3b, 3c and 3d. The full task log is in `handover/phase-2-wave-3-wip.md`. Decisions are D-059..D-072 in `DECISIONS.md`.

## Scope (D-059, D-060, D-062)
- 21 modules, 9,159 upstream lines.
- 7 tests plus 1 helper program, 49 pass-list cases.
- The work was split into four sub-waves along the build layers, each closed before the next began (D-062, D-063, OPERATING_RULES "Sub-waves"):
  - **3a (LA):** tr_buffer, web, ip_cache, subprocess(+posix); tests buffer, web, ip_cache, serializer, subprocess(+program).
  - **3b (LB):** tr_dht, watchdir (+base, generic, inotify), blocklist, session_thread, open_files; tests dht, watchdir.
  - **3c (LC):** peer_common, peer_socket, bandwidth, inout, cache, verify.
  - **3d (LD):** port_forwarding_natpmp, port_forwarding_upnp, port_forwarding, tr_lpd, tr_utp.

## What was done
- Translators T01–T15 and test translators TT01–TT05 did the translation. web.rs was reassembled from parts by the COORD.
- Reviews R01–R19 were done. RL1, D-064 and RE3 produced RULEBOOK 1.4. SH2 added to the shim.
- Each sub-wave then went through the same steps:
  1. Build-fix: BFA, BFB/BFB2, BFC, BFD.
  2. Review-fix: RF3a-1..3, RF3a-2/2b, RF3b-1..5, RF3c-1..6, RF3d-1..3.
  3. Verification: VR3a-1/2, VC3a, VC3b-1/2, VR3b/VR3b-2, VC3c-1/2, VR3c..VR3c-4, VC3d-1/2, VR3d.
  4. Evidence run, LEDGER rows, wip update, commit.
- Reports:
  - build-fix and OV3: `docs/phase2/w3-build/`
  - reviews, review-fix and verification: `docs/phase2/w3-reviews/`
- RC1 reconciled the test counts. The W2 figure of 387 and the W3 figures use the same basis, the sum of all `test result` lines. No test was lost.
- Notable fixes:
  - **blocklist `.bin`:** keeps the upstream byte layout and is written without uninitialised bytes (D-067).
  - **Cross-thread / re-entrant aliasing:** fixed in web.rs, verify.rs, inout.rs, cache.rs, tr_utp.rs and port_forwarding.rs with raw pointers and field place expressions (D-070, D-071, D-072). The web.rs fix is RF3a-3; the RF3c-3..6 and RF3d-3 rounds handled the rest.
  - **tr_lpd `if constexpr`:** became glue traits (D-072).
  - **Upstream defects logged rather than fixed:** UB-inout-001 and UB-verify-001 (the upstream destructor race).

## Exit criterion and evidence
Code state is 4ccd31a. Later commits touch only docs and logs. Logs: `ci-logs/*-p2w3-final*`. Report: `docs/phase2/w3-reviews/VR3d.md` Part 2.

| Criterion | Evidence |
|---|---|
| Line-checked | `scripts/ci.sh` line-check step OK for every W3 `.rs` file, in `ci-run-p2w3-final.log` and earlier per-file `OK` lines in `ci-run-p2w3-3a.log`. |
| Compiling | `CI PASSED` (fmt, build, clippy, tests, line-check, count-unsafe). No W3 module is left in GEN_MODS_EXCLUDE. |
| Passing translated tests | pass-compare: **274 expected / 274 passed / 0 failed / 0 missing**, 7 extra. The extras are upstream DISABLED_/SKIP cases: timer 4, ip-cache 1, watchdir 2. That is 225 from W1/W2 plus 49 from W3. |
| Reviewed | Every W3 file has a final sign-off: VC3a, VR3b/VR3b-2, VR3c/VR3c-4, VC3d-1/VR3d. cache.rs and port_forwarding.rs carry Miri items for Phase 4. |
| Ledger | All 49 wave-3 rows: translated, line_checked, compiles and reviewed = `yes`, owner P2W3. `tests_pass` is `yes (<test>)` where a W3 test exists, `no (<test> is W5)` for blocklist, open-files and tr-lpd, `n/a` otherwise (D-069). |
| Earlier tests still pass | `cargo test --workspace`: **451 passed, 0 failed, 9 ignored**, 47 binaries. No test that passed at 3a is missing (VR3d). |

## Counts at wave end
| Count | Value |
|---|---|
| `unsafe` | 1471 |
| SAFETY lines | 1458 |
| MISSING | 0 |
| Gap tags | 162 |
| DEV entries | 485, no duplicates |
| UB entries | 55, no duplicates |
| `unimplemented!`/`todo!` outside `src/stubs/` | none |

`unsafe` exceeds SAFETY because several unsafe operations on one line share one note (VC3c-1.md).

## Remaining stubs
8 files, 259 forward-stub items:

| Stub file | Items |
|---|---|
| session | 137 |
| torrent | 87 |
| torrent_ctor | 21 |
| peer_io | 7 |
| peer_mgr | 3 |
| torrent_magnet | 2 |
| rpcimpl | 1 |
| torrents | 1 |

stubs/open_files.rs and stubs/peer_socket.rs were removed. stubs/torrents.rs was added. BFC and BFD extended the session, torrent, peer_io and peer_mgr stubs; those members are unverified until W4/W5.

## Open issues (non-blocking)
- **Miri items (Phase 4, RULEBOOK §12 list):**
  - web.rs mutex Box retag.
  - cache.rs `read_block`: `&tr_torrent` stays live across `tr_ioRead`.
  - port_forwarding.rs timer-closure pointer provenance (`&mut self`-derived, DEV port_forwarding.007).
  - verify.rs: optional raw slot pointer at the `current_node_` take (:530).
- **Carried minor/cosmetic residuals:**
  - VR3b: minor 2, 3, 5; cosmetic 4, 6.
  - VR3b-2: blocklist.rs:1067 SAFETY wording.
  - VC3a: two web.rs cosmetic notes.
  - VR3d: 3 minor, 1 cosmetic. These are the tr_lpd hand-copied `5s`, a tr_utp item that depends on W4, and glue impl indentation.
- **Follow-ups:**
  - `shim::duration_cast` and `tr_port::from_host` are not `const fn` (D-068(d), D-072(2)).
  - tools/overloads does not parse the anonymous struct in cache.h, so `operator_call` has no OVERLOADS.tsv row (OV3).
- **Rulebook rulings made in W3 outside RULEBOOK.md (D-068, D-072):** tag/SAFETY order, enumerator `prev + 1`, `Box<dyn FnOnce()>` for one-shot queues, and `if constexpr` → glue trait. The next orchestrator rulebook pass (1.5) should fold these in.
- **Process lessons:**
  - Workers sometimes handed back while their own background cargo jobs ran. Briefs must say "long commands in the foreground; do not hand back before the commit exists".
  - Workers left shared-log lines uncommitted, which D-066 fixes.
  - Haiku fails cross-thread aliasing fixes; sonnet/low succeeded each time (D-070).

## What Wave 4 needs
- A P0-style reach analysis like `docs/phase2/w3-plan.md`. W4 modules call deep into `session`/`torrent`, which are W5 and stay stubs. Under D-052, a W4 test runs only where nothing it executes is a stub, so some W4 tests may have to move to W5.
- The authoritative wave contents are LEDGER/DEPGRAPH, not the PLAN §4 table. torrent, session, resume and torrent-ctor are wave 5 there.
- W4 is about 16k upstream lines in 29 files plus 6 tests of about 4.7k lines. Files over 1,500 lines must be split across tasks (§5): announcer.cc 1,834, peer-mgr.cc 2,856, peer-msgs.cc 2,210, and the 2,625-line peer-mgr-wishlist-test.cc.
- Reuse the W3 pipeline per sub-wave: build-fix → review-fix → verification → evidence → LEDGER, with the briefs of `docs/phase2/w3-briefs.md`. Bundle 2–3 small tasks per worker. Plan a sonnet fix round for threading/aliasing code (peer-io, peer-mgr, announcer-udp).

## Proposed sub-wave split
Order follows dependencies; confirm it with the reach analysis. Sizes are upstream lines.

**Wave 4**
| Sub-wave | Modules | Size | Tests |
|---|---|---|---|
| 4a | session-id, stats, session-alt-speeds, torrent-queue, torrents, completion | ~1.7k | session-alt-speeds-test, completion-test |
| 4b | peer-io, webseed | ~1.8k | — |
| 4c | handshake, torrent-magnet | ~1.7k | handshake-test is W5 |
| 4d | peer-msgs (2 tasks) | ~2.4k | — |
| 4e | peer-mgr-wishlist | ~0.74k | peer-mgr-wishlist-test (2 test tasks) |
| 4f | peer-mgr (2–3 tasks) | ~3.6k | tr-peer-info-test |
| 4g | announcer-common.h, announcer (2 tasks), announcer-udp | ~3.2k | announcer-test, net-test (977, net is W2) |

**Wave 5**
| Sub-wave | Modules | Size | Tests |
|---|---|---|---|
| 5a | torrent-ctor, resume, tr-udp, announcer-http | ~2.7k | — |
| 5b | torrent.h/.cc (3 tasks) | ~4.2k | — |
| 5c | session.h/.cc (3 tasks) | ~3.8k | — |
| 5d | rpcimpl (2–3 tasks), rpc-server | ~4.3k | — |
| 5e | test batch 1 (small) | — | blocklist, open-files, lpd, file, platform, makemeta, move, rename, settings, torrent-metainfo, torrent-magnet, torrent-queue, torrents, torrent |
| 5f | test batch 2 (large) | — | session, resume, rpc, handshake, announcer-udp, api-compat |
| 5g | programs | ~6.2k | run_transmission_show.cmake |

5g programs: daemon, daemon-posix, create, edit, show, remote (3,650 lines, 3 tasks).
