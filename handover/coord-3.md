# COORD 3 handover (HK-12, 2026-11-17)

## State
HK-12 (read-only audit of the uncovered tools) is closed. Haiku per-file audit of 59 files (16,445 lines) in 14 tasks T179-T192. One opus reviewer judged every claim. Review: `docs/audit/review/tools-uncovered.md`. New units BUG-56..BUG-61 are appended to `docs/audit/PLAN-units-bugs.md` (section "Tool bugs from HK-12"). They are not slotted into a batch yet. Decision: D-900.

## Done
- 58 finding files under `docs/audit/files/tools/**`, each with the six sections. The 59th (`tools/rpcdiff/report.py.md`) is missing. Its worker's Write was refused, and the retry worker was denied by the permission classifier. Per the rulebook it was not worked around. The opus reviewer read `report.py` in full and judged it directly (Coverage section).
- 224 claims judged: 221 haiku claims plus 3 on report.py. 64 confirmed, folded into 41 rows HK12-B1..B41: 5 medium (B24, B26, B27, B29, B32) and 36 low. 160 rejected, each with one line of reasoning. 64 + 160 = 224. COORD 3 spot-checked B24, B26 and B29 against the source: all three confirmed.
- BUG units:
  - BUG-56: swarm lab.
  - BUG-57: soak and stall. Must land before BUG-09 (B29 feeds its gate).
  - BUG-58: rpcdiff and diskcompat.
  - BUG-59: gate tools: depgraph LEDGER wipe, pass_compare false pass.
  - BUG-60: difftest comparers.
  - BUG-61: C++ drivers. Land with BUG-53, its Rust twins.

## Next (OWNER)
1. Slot BUG-56..61 into batches. BUG-57 goes before BUG-09 (B11). BUG-61 goes together with BUG-53 (B02). Scripts-only units fit any track that does not hold SC.
2. The acceptance check `docs/audit/check-coverage.py` reads `docs/audit/tasks.csv`, which was read-only for me. Append these 14 rows from `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/cf59c969-0bc0-433a-bddc-4fd43cb99450/scratchpad/tasks-hk12.csv`. The scratchpad may be cleared; the task split is reproduced below.
   - With these rows added, the script reports 1 missing: T180, because of report.py.md.
   - To close T180, someone permitted writes `docs/audit/files/tools/rpcdiff/report.py.md`. The OWNER decides; the content can come from the review's report.py rows HK12-B17 and B18.
   - Alternatively, drop report.py from T180's outputs.

## Task split (scope order; claim index = n-th BUG? line in this order)
- T179: tools/rpcdiff/{gen_corpus,gen_fixtures,selftest}.py
- T180: tools/rpcdiff/{rpcdiff,report,capture_remote}.py
- T181: tools/swarm/{scen_u8,scenarios,addroute}.py
- T182: tools/swarm/{scen_u7,ut_udp}.py, tools/swarm/ut_udp.sh
- T183: tools/swarm/{swarm,tracker,webseed,dhtlab}.py
- T184: tools/soak/{driver,analyse,sampler}.py
- T185: tools/difftest/cpp/{driver_peer.cc,driver_peer_session.inc,build_peer.sh,consts_session.cc}
- T186: tools/difftest/cpp/{driver_lib.cc,driver.cc,build.sh,build_lib.sh}, tools/difftest/timeshim.c
- T187: tools/difftest/{gen_corpus,gen_corpus_peer}.py
- T188: tools/difftest/{gen_lib_cases,gen_lib_payload,compare_lib,run_driver,compare}.py
- T189: tools/difftest/{compare_peer,remote_stub,curlauth_server}.py, tools/difftest/{lib-remote,lib-programs,lib-curlauth}.sh, tools/difftest/repro/{lib-remote-list-tie-order,lib-remote-zero-length-file}.sh
- T190: tools/diskcompat/{compare,scenario}.py, tools/realtorrent/{rt_driver,smoke_http}.py
- T191: tools/depgraph/depgraph.py, tools/overloads/overloads.py
- T192: tools/devcheck/devcheck.py, tools/gen-mods/gen_mods.py, tools/pass-compare/pass_compare.py, tools/u10c/{u10c,measure,flat}.py, tools/u11/{stall,summarize,trace_gaps}.py, tools/u10d/check.py

Scope order: `git ls-files` per dir in this sequence: swarm, soak, rpcdiff, diskcompat, realtorrent, devcheck, depgraph, overloads, gen-mods, pass-compare, u10c, u11 (`*.py` only), then `git ls-files tools/u10d/check.py 'tools/difftest/*.py' 'tools/difftest/cpp/*' tools/difftest/timeshim.c 'tools/difftest/*.sh' tools/swarm/ut_udp.sh`. The claim list comes from concatenating, in that order, every `- ` line except `- none` under `## BUG?` of `docs/audit/files/<path>.md`. The review's claim-index table uses this list.

## Gotchas
- Subagent writes of `.md` files can be refused by a harness guard ("Subagents should return findings as text"), and a re-spawn for the same file is classified as a workaround and denied. For future audit waves, have the OWNER confirm up front that workers may write finding files, or plan for the COORD to place them.
- `handover/audit-batch-B01-wip.md` had uncommitted changes from COORD 1/4 during this wave. It was not touched or committed.
