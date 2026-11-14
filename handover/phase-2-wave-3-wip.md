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
| T01 | bandwidth | haiku/low | running | |
| T02 | blocklist | haiku/low | running | |
| T03 | cache, inout | haiku/low | running | |
| T04 | ip_cache | haiku/low | running | |
| T05 | open_files, peer_socket | haiku/low | running | |
| T06 | peer_common, verify | haiku/low | running | |
| T07 | port_forwarding_natpmp, port_forwarding | haiku/low | running | |
| T08 | port_forwarding_upnp, subprocess, subprocess_posix | haiku/low | running | |
| T09 | session_thread, tr_utp | haiku/low | running | |
| T10 | tr_buffer, watchdir_base, watchdir_generic | haiku/low | running | |
| T11 | watchdir, watchdir_inotify | haiku/low | running | |
| T12 | tr_dht | haiku/low | running | |
| T13 | tr_lpd | haiku/low | running | |
| T14 | web.h part | haiku/low | done 0174999, 0 gaps (179k, 25, 3.5) | parts/web.h.01.rs.part |
| T15 | web.cc part | sonnet/low | running | parts/web.cc.01.rs.part |
| TT01 | buffer_test, web_test | haiku/low | running | |
| TT02 | dht_test | haiku/low | running | |
| TT03 | ip_cache_test, watchdir_test | haiku/low | running | |
| TT04 | serializer_tests | haiku/low | running | |
| TT05 | subprocess_test(+program) | haiku/low | running | |

## Status (latest)
- D-059, D-060 recorded; translators T01–T15 and TT01–TT05 spawned. Next: reassemble web parts when T14+T15 done; build-fix LA once its modules+tests are in.

## Rulebook issues collected
(from docs/phase2/w3-notes/*.md)
