# Phase 1 handover: Pilot

**Status: COMPLETE.** All three exit criteria are met; evidence below. Branch `port`, everything committed locally, nothing pushed. Phase 1 ran 2026-11-14 from 09:56 (first commit 9826f79) to the final commit of this file.

Read first: `PLAN.md`, `OPERATING_RULES.md` (note the OWNER model directive in "Delegation"), `DECISIONS.md` D-021..D-034, `RULEBOOK.md` 1.0, `docs/phase1/briefs.md` (reusable worker briefs).

## What was done

| Item | Where | Commits |
|---|---|---|
| Translation crates `libtransmission`, `daemon`, `utils` (D-012) and the hand-written shim (RULEBOOK §11) | `crates/libtransmission/src/shim/`, `tools/gen-mods/` | c935086, a419bd1, 2a4c0eb, 8875984 |
| Tools: `count-unsafe.sh`, `count-stubs.sh`, `OVERLOADS.tsv` generator, pass-list comparison | `scripts/`, `tools/overloads/`, `tools/pass-compare/`, `OVERLOADS.tsv` | 4890a3a |
| Reference build's configuration macros (resolves RULEBOOK Q8) | `docs/config-macros.md` | 67c0d75 |
| `tr-openssl-sys` extended (libssl, X509) | `crates/tr-openssl-sys` | 6de7e28 |
| 22 upstream modules translated (D-021): wave 1 `tr_macros tr_assert tr_popcount error_types error bitfield tr_strbuf quark utils log crypto_utils crypto_utils_openssl crypto_utils_fallback tr_arc4 mime_types values`; wave 2 `variant benc variant_benc variant_json serializer`; wave 4 `peer_mse` (pulled forward) | `crates/libtransmission/src/*.rs` | per-module commits |
| 7 test files translated by different agents: `bitfield-test`, `variant-test`, `crypto-test`, `error-test`, `quark-test`, `benc-test`, `test-fixtures.h` | `crates/libtransmission/src/tests/` | per-file commits |
| Build-fix in dependency layers (1, 2, 3a, 3b), with forward stubs (D-022/D-030) | | 749db31, de43166, c3b199e, 670c330 |
| Line-by-line review of every file (10 reviews), fixes (RF1, RF2, RF3), verification re-review (VR1, VR2; one reject overruled by D-034) | `docs/phase1/review-findings.md` | 124eb0e, 5e19859, 1c878b7 |
| RULEBOOK 0.2 → 0.3 → 1.0 | `RULEBOOK.md` | b73d68d, 6144af8, 7f0ad23 |
| Effort log | `docs/phase1-effort.csv` | |
| LEDGER: 39 pilot rows (owner `P1`, all status columns), 28 tests re-waved per D-023 (tests per wave now W1 12, W2 8, W3 7, W4 7, W5 23) | `LEDGER.csv` | 15a4f24 |

Pilot modules per PLAN §4: leaf = `bitfield`; parser = `variant` + `benc`/`variant_benc` (+ `variant_json`); FFI = `crypto_utils` + `crypto_utils_openssl` (+ `peer_mse` DH over `shim::wide`). Total translated: 13,100 upstream lines (10,700 source, 2,400 test), 14% of the 92,655-line scope.

## Exit criteria and evidence

### 1. All three pilots pass their translated tests: MET

- `ci-logs/pass-compare-phase1-final.txt` (tool `tools/pass-compare`, mapping gtest names to Rust per RULEBOOK §9): **58 expected / 58 passed / 0 failed / 0 missing**, matching every case of these files in `reference/pass-list.txt`:

| upstream test file | cases |
|---|---|
| bitfield-test.cc (leaf) | 9/9 |
| variant-test.cc (parser) | 32/32 |
| benc-test.cc (parser) | 2/2 |
| crypto-test.cc (FFI; incl. 4 parameterised) | 12/12 |
| error-test.cc | 1/1 |
| quark-test.cc | 2/2 |

- `ci-logs/ci-run-phase1-final.log` (worker) and `ci-logs/ci-run-phase1-coord-verify.log` (COORD re-run at 0cdfb3f, 193 tests passed, 0 failed, same 58/58): `scripts/ci.sh` in the dev container prints `CI PASSED` (fmt, build, clippy `-D warnings`, all workspace tests, line check of all 30 translated files, checker self-test).
- No test reaches a forward stub at run time (`TransmissionTest` runs the real `tr_lib_init` and serializer).
- No test was skipped, weakened or deleted: reviewer RV10/VR2 counted assertions per test case on both sides (e.g. variant-test 185/185, crypto-test 55/55) before and after the fixes.
- `scripts/count-unsafe.sh`: every `unsafe` has a `SAFETY:` note (≈313 `unsafe` in translated code). `scripts/count-stubs.sh`: 10 stub files, 47 items (all modules of later waves).

### 2. Rulebook revised with everything learned: MET

`RULEBOOK.md` is **1.0** (D-033). Every worker reported rulebook problems; the COORD decided each (collected decision lists → 0.2 from 7 translator reports, 0.3 from 30 decisions, 1.0 from 13 more + §12). Main changes, with the decision that records them:

- Enums are `#[repr(transparent)]` newtypes (D-029): the alias form collapsed type-keyed dispatch (serializer converters) and made `static_cast<E>` UB.
- Byte-exact formatting: lossless `B` + `bformat!`/`bwrite!`/`bprint!`/`beprint!` (D-031); strings stay bytes (Q2).
- Forward stubs in `src/stubs/`, selected by `gen_mods` (D-022, D-030); `test-fixtures.h` translated once with stubs, tests scheduled by D-023.
- `use crate::*;` first line; generated `lib.rs`; recursion limit 1024; block `[no-equivalent-block]` tags optional (Q1, D-028).
- Null-safe `shim::slice_from_raw_parts` (a reviewer found latent UB in bitfield `set_raw` caused by the 0.1 rule).
- Top-level namespaces flattened; protected/cross-module members `pub(crate)`; `[[nodiscard]]` dropped; variadic templates via tuple + glue trait; user-defined copy/move members; reference/pointer NTTPs via marker types; implicit default constructors; data-less abstract bases are traits; container `iter()` glue; upstream overflows panic.
- R4.27 table replaced by `docs/config-macros.md` (reference build: NDEBUG defined, so `TR_ASSERT` is off in the oracle but on in Rust tests).
- §12: all 16 questions answered (Q3, Q5, Q6 not exercised by the pilot; rules kept; first cases listed as Phase 2 open items).

### 3. Per-line effort measured: MET

Source: `docs/phase1-effort.csv` (one row per worker task: role, model, effort, upstream lines, harness-reported tokens, tool uses, wall minutes, outcome). Token figures are the harness's per-task `subagent_tokens`; wall minutes are the harness's `duration_ms` (agents' own time estimates proved unreliable, e.g. one claimed 20 min for a 1.8 min task).

Totals for 13,100 translated upstream lines (50 tasks, incl. shim, tools, rulebook edits, ledger):

| measure | total | per 1,000 upstream lines |
|---|---|---|
| tokens (all roles) | ~8.1 M | ~620 k |
| agent-minutes (sum over tasks) | ~280 | ~21 |
| elapsed (09:56 → 11:01, up to 14 agents in parallel) | ~65 min | ~5 min |

By role (per 1,000 translated upstream lines of the whole pilot; per-task numbers in the CSV):

| role | model | tasks | tokens / 1k lines | agent-min / 1k lines | notes |
|---|---|---|---|---|---|
| translator | haiku | 3 (2,351 lines: tables, small headers, bitfield) | 220 k per 1k of their own lines | 5.3 | line-check OK first time; bitfield: R4.18 integer rules clean, one bug (from the 0.1 rule) |
| translator | sonnet | 12 (8,357 lines) | 272 k per 1k of their own lines | 10.4 | variant (1,179 lines) took 19 min and 309 k tokens (over the 300 k handover threshold) |
| test translator | haiku / sonnet | 5 (2,373 lines) | 315–444 k per 1k own lines | 9–13 | haiku fine for TEST/TEST_P files |
| build-fix (incl. review-fix) | sonnet | 6 + 1 haiku (RF3) | ~70 k | ~2.9 | serial: one cargo build at a time (8 GB VM); BF3b handled 5.2k lines at 203 k tokens |
| reviewer + verification | haiku | 12 | ~180 k | ~5.5 | found every real bug of the pilot (5 wrong-behaviour items) |
| shim / FFI / tools / rulebook editing | sonnet, haiku | 10 | one-off | — | shim core 17 min was the initial critical path |

Defect yield: build-fix found ~60 code/test translation errors (mostly cross-module API guesses, fixed by authoritative signatures); reviewers found 5 wrong-behaviour items (null slice in `set_raw`, `tr_strbuf` indexing, `try_emplace` leak, `write_real` overflow handling, serializer `Vec<u8>` dispatch) and ~60 rule violations. Deviations logged: 135 `DEV` entries (+44 `CORRECTION`/`WITHDRAWN` lines); upstream bugs: 13 `UB-` entries.

## Proposed sizing of the Phase 2 waves

Remaining scope by LEDGER wave (lines incl. tests, strict D-017 assignment): W1 6,458 · W2 5,972 · W3 10,645 · W4 14,982 · W5 41,498 = **79,555 lines**. Under D-023 the 52 fixture-bound tests move earlier (DEPGRAPH "information only" column: W1 +4.3k, W2 +4.4k, W3 +2.3k, W4 +5.1k test lines; W5 keeps ~7.1k test lines minus pilot tests), which rebalances W5 to ~27k.

Sizing rules derived from the pilot (all measured, not guessed):

1. **Translator task ≤ ~800 lines of logic code** (variant at 1,179 lines hit 309 k tokens). Tables/headers of declarations may go to ~1,500. This lowers PLAN §1.4's split threshold for logic files from 1,500 to ~800; split per §1.4 at function boundaries.
2. **Build-fix layer ≤ ~5,000 upstream lines** (BF3b: 5.2k lines, 203 k tokens, 9 min). Build-fix is the serial critical path: ~1.5 min per 1,000 lines plus ~1.3 min per 1,000 lines for review fixes.
3. **Review task ≤ ~1,000 lines** (utils 1,231 lines → 220 k tokens; benc+variant_benc+variant_json 1,210 → 282 k).
4. **Shim/FFI first in each wave**: every wave adds library surface (W3: libevent/curl/libutp/dht/natpmp/miniupnpc trampolines; W4/W5: libdeflate, libpsl). Start a shim/sys worker at wave start, as S1/S2 were in the pilot.
5. **Models (OWNER directive)**: haiku is the default and proved adequate for: tables, small headers, test files, leaf modules with integer logic (bitfield), and all reviews. Use sonnet for logic-heavy templates/variants/callback code and for build-fix layers; haiku build-fix succeeded on the small RF3 pass (1.4 min, 64 k tokens, CI green) and should be tried on a small W1 layer before trusting it on larger ones.

Proposed waves (difficulty factor applied to pilot rates: ×1.0 for W1–W2, ×1.5 for W3–W4 (FFI callbacks, sockets, threads), ×1.3 for W5 (large classes, RPC)):

| wave | lines (D-023 tests) | translator tasks (≤800) | build-fix layers (≤5k) | est. tokens | est. elapsed (parallel translation + serial build/review chain) |
|---|---|---|---|---|---|
| W1 rest | ~10.8k | ~16 | 3 | ~6.5 M | ~1.0 h |
| W2 rest | ~10.4k | ~15 | 2–3 | ~6.2 M | ~1.0 h |
| W3 | ~12.9k | ~18 | 3 | ~11.6 M | ~1.7 h |
| W4 | ~20.1k | ~27 | 4–5 | ~18 M | ~2.5 h |
| W5 | ~27k (incl. split remote.cc 3,650, rpcimpl, peer-mgr, torrent, session, transmission.h, session.h) | ~40 | 6 | ~21 M | ~3.5 h |
| total | ~80k | ~116 | ~19 | ~63 M | ~10 h |

Within a wave: (a) shim/sys additions; (b) all translators and test translators in parallel (different agents per module/test); (c) build-fix layers in dependency order with stubs for later waves; (d) one review per ≤1k lines in parallel with (c) for already-green layers; (e) review-fix + verification; (f) ledger update. A wave ends when CI passes and pass-compare is complete for its tests.

## Open issues for Phase 2 (priority order)

1. **Forward stubs**: 10 files / 47 items (`scripts/count-stubs.sh`). `log.rs` calls the `file` stub (`tr_sys_path_basename`): translate `file`/`file_posix` early in W1, before any test that logs.
2. **87 `[gap:` tags** remain in translated code; most are now covered by RULEBOOK 1.0 rules. Sweep them (haiku, read-only report first) at the start of W1.
3. **`const_cast<X*>(this)` delegation** in `variant.rs` (`find__2`, `find_if__2`, `get_if__2`, `get_if__4`, `value_if__2`) creates `&mut` from `&self` (latent UB under Stacked Borrows). RULEBOOK 1.0 R4.13 note; decide with Miri in Phase 4 or fix when first touched.
4. **`OVERLOADS.tsv`** misses explicit-template-argument overloads (`get_if__3/__4`); regenerate after fixing `tools/overloads`.
5. **First real cases** of RULEBOOK Q3 (`this` escaping in constructors: `timer_ev`), Q5 (`std::function` across threads: `session_thread`, `web`), Q6 (downcasts: peer classes). Expect rulebook 1.x revisions in W1/W3/W4 (through the orchestrator, §13).
6. **TR_ASSERT asymmetry**: the oracle is built with NDEBUG (asserts off); Rust tests run with debug assertions. Classify assertion-only failures (RULEBOOK R4.27 note).
7. **LEDGER**: rows of the pilot modules/tests are updated (translated/line_checked/compiles/tests_pass/reviewed, owner = Phase 1 task ids); test waves follow D-023; `peer_mse` (W4) and `serializer`, `variant*` (W2) are done early.
8. **Environment**: as in Phase 0 (OrbStack, 8 GB VM, `CARGO_BUILD_JOBS=4`, one cargo build at a time). Agents must use their own scratchpad subdirectory (clobbering happened once).
9. **CI** is still only local (`scripts/ci.sh`); nothing pushed.

## What Phase 2 needs first

- Read RULEBOOK 1.0 and `docs/phase1/briefs.md`; reuse the briefs (they carry the model rule).
- Wave 1 start: shim additions for libevent (`timer_ev`, `utils_ev`), then translators for the remaining W1 modules and the W1 tests (D-023), build-fix in ≤5k-line layers, reviews ≤1k lines.
- Keep `docs/phase1-effort.csv`'s format for a `docs/phase2-effort.csv` so the sizing above can be corrected after W1.
