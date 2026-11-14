# Phase 1 WIP (COORD)

Read PLAN.md, OPERATING_RULES.md, handover/phase-0.md, DECISIONS.md (D-021..), docs/phase1/briefs.md. Branch `port`.

## Plan
- Scope and conventions: D-021 (module set), D-022 (forward stubs), D-023 (fixtures), D-024 (host line-check), D-025 (effort log `docs/phase1-effort.csv`), D-026 (model choice), D-027 (bundling tiny modules).
- Batch A: shim core + crates (S1), tools (TL), translate tr_macros/tr_assert/tr_popcount/error_types/error (TA1, haiku), bitfield (TA2, haiku), tr_strbuf (TA3, sonnet), quark (TA4, sonnet); tests bitfield_test (TTA1, haiku), error_test+quark_test (TTA2, haiku). Then build-fix A, reviews, RULEBOOK v0.2.
- Then S2 (shim libraries: rapidjson, wide, fast_float, utf8), batch B translators (utils, log, crypto_utils(+openssl, fallback), tr_arc4, mime_types, values, variant, benc, variant_benc, variant_json, serializer, peer_mse), tests (test_fixtures, variant_test, crypto_test, benc_test), build-fix B, reviews, RULEBOOK 1.0, handover.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|

## Notes
