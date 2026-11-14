# Phase 2 Wave 4 WIP (COORD)

Read OPERATING_RULES.md, this file, handover/phase-2-wave-3.md (Wave 4 split), PLAN.md §3/§4/§5, DECISIONS.md D-059.., docs/phase2/w4-briefs.md. Branch `port`. Wave 4 only; do not start Wave 5. Start state: a1676d8 (W3 closed).

## Scope and plan
D-073: 16 modules + 6 tests, sub-waves 4a..4g (handover/phase-2-wave-3.md "Proposed sub-wave split"), pipeline per sub-wave T → TT → BF → R → RF → VR(+evidence) → LEDGER → commit. P0 reach analysis → docs/phase2/w4-plan.md → D-074.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| P0 | W4 reach analysis, pass-list counts, layers, stubs per sub-wave | haiku/low | done eec78f9 (195k) → D-074 | docs/phase2/w4-plan.md |
| T4a-1 | session_id, stats, torrent_queue | haiku/low | running | |
| T4a-2 | session_alt_speeds, torrents | haiku/low | running | |
| T4a-3 | completion | haiku/low | done d969641+ff5db25, 1 gap, DEV completion.001-003 (247k) | |
| TT4a | session_alt_speeds_test (3), completion_test (16) | haiku/low | running | |

## Sub-wave status
- 4a: translation + TT running; next BF4a (build-fix, removes stubs/torrents.rs, 19 cases expected) → R4a → RF4a → VR4a → LEDGER.
- D-074 amendments: announcer-test → W5; net-test → 4f; parts per w4-plan §4.
- 4b..4g: not started.
