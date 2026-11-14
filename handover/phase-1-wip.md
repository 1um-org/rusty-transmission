# Phase 1 WIP (COORD)

Read PLAN.md, OPERATING_RULES.md, handover/phase-0.md, DECISIONS.md (D-021..), docs/phase1/briefs.md. Branch `port`.

## Plan
- Scope and conventions: D-021 (module set), D-022 (forward stubs), D-023 (fixtures), D-024 (host line-check), D-025 (effort log `docs/phase1-effort.csv`), D-026 (model choice), D-027 (bundling tiny modules).
- Batch A: shim core + crates (S1), tools (TL), translate tr_macros/tr_assert/tr_popcount/error_types/error (TA1, haiku), bitfield (TA2, haiku), tr_strbuf (TA3, sonnet), quark (TA4, sonnet); tests bitfield_test (TTA1, haiku), error_test+quark_test (TTA2, haiku). Then build-fix A, reviews, RULEBOOK v0.2.
- Then S2 (shim libraries: rapidjson, wide, fast_float, utf8), batch B translators (utils, log, crypto_utils(+openssl, fallback), tr_arc4, mime_types, values, variant, benc, variant_benc, variant_json, serializer, peer_mse), tests (test_fixtures, variant_test, crypto_test, benc_test), build-fix B, reviews, RULEBOOK 1.0, handover.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| S1 | crates + shim core + gen-mods | sonnet/medium | running | crates/libtransmission/src/shim |
| TL | count-unsafe, count-stubs, OVERLOADS.tsv, pass-compare | sonnet/low | done 4890a3a | scripts/, tools/ |
| TA1 | tr_macros, tr_assert, tr_popcount, error_types, error | haiku/low | done (5 commits) | |
| TA2 | bitfield | haiku/low | done 0a74ee7 | |
| TA3 | tr_strbuf | sonnet/medium | done 4d42cfe | |
| TA4 | quark | sonnet/medium | done 64f0f2d | |
| TTA1 | bitfield_test | haiku/low | done f2a200c | |
| TTA2 | error_test, quark_test | haiku/low | done 5b9d583 | |
| S2 | shim libraries (rapidjson, fast_float, utf8, wide) | sonnet/medium | running | |
| RE1 | RULEBOOK v0.2 edits (COORD decisions from batch-A translator reports) | sonnet/low | running | |
| BF1 | layer 1 build-fix (8 modules) | sonnet/medium | done 749db31 (CI PASSED, 76 tests) | ci-logs/ci-run-phase1-layer1.log |
| BF2 | layer 2 build-fix (utils, log, error, tr_strbuf, values, crypto x3; bitfield_test, error_test) | sonnet/medium | done de43166 (CI PASSED; pass-compare 10/10) | ci-logs/ci-run-phase1-layer2.log |
| TB1-11, TTB1-3 | batch B translations | mixed | done except TB7 variant (running) | |
| S2, SH3, SYS1, CFG | shim libs, D-031 formatting, openssl sys symbols, config macros | | done | |
| RV1, RV2 | reviews of layer-1 modules | haiku/low | done: findings queued for a review-fix pass | |

## Status (latest)
- PHASE 1 COMPLETE (11:01): see handover/phase-1.md. Final evidence: ci-logs/pass-compare-phase1-final.txt (58/58), ci-logs/ci-run-phase1-coord-verify.log (COORD re-run, CI PASSED).
- All three pilots pass: pass-compare 58/58 (variant 32, benc 2, quark 2, crypto 12, bitfield 9, error 1) at 670c330, `ci-logs/pass-compare-phase1.txt`, CI PASSED `ci-logs/ci-run-phase1-layer3b.log`.
- RULEBOOK 0.3 (D-032). Running: RF1 (apply RV1-RV6 findings + 0.3 mechanics to layers 1-2), RV7-RV10 (reviews of layer 3 + tests).
- Next: RF2 for RV7-10 findings, re-review sign-offs, LEDGER status update, RULEBOOK 1.0 (resolve §12 Q3-Q7, Q9-Q11, Q13-Q16), effort analysis, handover/phase-1.md.

## Notes
- OWNER directive (recorded in OPERATING_RULES Delegation): every sub-agent gets an explicit `model`, haiku by default, sonnet only when haiku clearly cannot or has failed, never opus; lowest effort; applies to workers' own sub-agents. All Phase 1 spawns so far carried an explicit model (haiku or sonnet).
- Pilot 1 (bitfield): translated (haiku), compiles, 9/9 tests pass vs pass list (BF2). Review of bitfield pending.
- Decisions so far: D-021..D-031. Rulebook v0.3 pending (issues list in COORD scratch rb-issues.md; review fixes in review-fixes.md).
- Rulebook issues collected in COORD scratch; v0.2 decision list is in RE1's prompt / §13 change log.
- `subagent_tokens` in effort CSV is the token figure reported by the harness at completion.
