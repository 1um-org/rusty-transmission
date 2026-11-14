# Phase 2 Wave 2 handover: Data formats

**Status: COMPLETE.** The wave exit criterion (PLAN §4 Phase 2: every module of the wave line-checked, compiling, passing its translated tests, and reviewed; earlier tests still passing) is met for the wave as scheduled by D-052. Evidence below. Branch `port`, committed locally, nothing pushed. Ran 2026-11-14 from about 12:00 (ee1620d) to about 13:15.

Read first: `PLAN.md`, `OPERATING_RULES.md` (Context and handover section changed by the OWNER directive, D-055), `DECISIONS.md` D-052..D-058, `RULEBOOK.md` **1.3** (core 352 lines + `docs/rulebook/`), `docs/phase1/briefs.md`, `docs/phase2/w1-briefs.md`, `docs/phase2/w2-briefs.md`.

## Scope (D-052)

**Modules (9; 7,037 upstream lines):** `announce_list`, `api_compat`, `clients`, `magnet_metainfo`, `makemeta`, `torrent_files`, `torrent_metainfo`, `web_utils`, and `net` **pulled forward from W3**: `tr_urlParse` → `getSiteName` → `tr_address::from_string` (net.cc) is executed by the web-utils, announce-list, magnet-metainfo and torrent-files tests, so a stub would have been reached at run time (D-021 rule).

**Tests (7; 2,071 lines; 86 pass-list cases):** announce-list 33, clients 3, json 28 (4 locales), magnet-metainfo 3, remove 6, torrent-files 8, web-utils 5.

**Re-waved:** `api-compat-test.cc` → W5 (`ApiCompatTest.canConvertRpc` reaches `JsonRpc::Error::to_string` in `rpcimpl.cc` at run time). `api_compat` itself is translated, compiled and reviewed here against a 1-item `rpcimpl` stub.

## What was done

| Step | Tasks (all haiku/low unless noted) | Result / commits |
|---|---|---|
| Environment | LOC1 | dev image gets da_DK/fr_FR/ru_RU locales like the reference (D-054), so all 28 JSONTest cases really run (4f31371) |
| Translation | T01–T09; sonnet/low for T04 `torrent_metainfo`, T05 `api_compat` | all line-checked OK; `net` split by file into 2 parts, reassembled (c66d224), parts deleted |
| Test translation | TT01–TT04 (separate agents) | all line-checked OK; test/assertion counts equal to upstream |
| Build-fix | BFA layer LA (d4dadc9), BFB layer LB (8791e3e) | both CI PASSED; stubs `net`, `torrent_metainfo`, `api_compat` removed |
| Review | R01–R12 | reports in `docs/phase2/w2-reviews/`; 3 files signed off first round (announce_list, magnet_metainfo, magnet_metainfo_test), the rest rejected |
| Rulebook | D-056 change list (19 items) → RE2 (48e3b84); D-058 amends item 16 (`std::async`) | RULEBOOK 1.3; `docs/phase2/rulebook-1.3-changes.md`; history.md |
| Shim | SH1 (ea56a4c): `shim/iter.rs` OutputIt/back_inserter/copy_n/copy/transform, `tr_variant__Map::entry_at[_mut]`; RFD: `async_launch`/`AsyncFuture` | |
| Review-fix | RFA (b447684), RFB (a33db86), RFC (323aeea), RFD (1ca0a7a) | `RFA..RFD-applied.md`; every not-applied item has a reason, accepted by COORD (D-057 and WIP) |
| Verification | VR1–VR4 | all 16 files signed off (VR1: clients, web_utils; VR2: announce_list, magnet_metainfo, torrent_metainfo, api_compat; VR3: 5 tests + torrent_metainfo item 18; VR4: torrent_files, net, makemeta, announce_list_test, remove_test and the RFD diff) |
| Tooling | RFD | `scripts/ci-inner.sh` now fails on any `count-unsafe.sh` MISSING (W1 open issue 6 closed) |
| Evidence | CL (35606b3) | below |
| Ledger | COORD | 26 rows: 18 module rows + 7 test rows owner `P2W2`; `net` rows wave 2; api-compat-test wave 5 |

## Exit criterion and evidence (all at code state 1ca0a7a; later commits touch only docs/logs)

- **Line-checked:** `ci-logs/ci-run-p2w2-final.log`, line-check step OK for every translated file (incl. reassembled `net.rs`, 2 sections, 1,486 lines).
- **Compiling:** same run: fmt, `cargo build --workspace --all-targets`, clippy `-D warnings`, count-unsafe MISSING check: `CI PASSED`.
- **Passing:** `ci-logs/pass-compare-p2w2-final.txt` from `ci-logs/cargo-test-p2w2-final.log`: **TOTAL 225 expected / 225 passed / 0 failed / 0 missing** (W2 86 + W1 81 + P1 58; the 4 extra are the ignored `DISABLED_` timer tests). Workspace: 387 passed, 5 ignored, 0 failed. Per layer: LA 42/42, LB 44/44.
- **Earlier tests still passing:** included in the 225.
- **Reviewed:** 16/16 files final `sign-off` (VR1–VR4). Wrong-behaviour items found and fixed: clients `char` formatting not byte-exact (D-056 item 1), web_utils_test `http://` dropped from 3 literals, net `is_valid_for_peers` lost a `!`, net `copy_n` gap bodies left `unimplemented!` and IPv6 hash arm panicking (rule: no placeholders in translated code), api_compat `iter_mut` + `replace_key` aliasing UB (index-loop form), makemeta `std::async` future that must join on drop (D-058).
- **Honesty notes:** `torrent_metainfo`, `makemeta`, `api_compat`, `net` have `tests_pass = no` in the ledger because their own test files are in later waves (D-052); `torrent_metainfo` and `net` are exercised by passing W2 tests. No test skipped or weakened; reviewers recounted assertions on both sides.

## Counts at wave end

| Measure | Value (W1 end) |
|---|---|
| Forward stubs | 8 files, 217 items (9 files, 223). Removed: `net`, `torrent_metainfo`, `api_compat`. Added: `rpcimpl` (1), `peer_socket` (1); `session` 125 |
| `unsafe` / `SAFETY` | 855 / 842, MISSING 0 (adjacent expressions share a note, §7) |
| `[gap:` tags | 136 crate-wide (95); W2 files 14: net 6, torrent_metainfo 4, json_test 2, torrent_files 1, web_utils 1 |
| `DEVIATIONS.md` | 246 `DEV` lines (173) |
| `UPSTREAM_BUGS.md` | 41 entries (21) |
| `unimplemented!`/`todo!` outside `stubs/` | 0 |

Logs: `ci-logs/count-stubs-p2w2.txt`, `count-unsafe-p2w2.txt`, `gap-tags-p2w2.txt`, `counts-p2w2.txt`, `unimplemented-p2w2.txt`.

## Effort

`docs/phase2-effort.csv` (rows from LOC1 on): 39 tasks, about 9.5 M tokens, about 307 agent-minutes, about 75 minutes elapsed; about 1,045 k tokens per 1,000 translated upstream lines (9,108), against 910 k in W1.

| Role | Model | Tasks | Tokens | Agent-min |
|---|---|---|---|---|
| Translator | haiku | 7 | 2.38 M | 84 |
| Translator | sonnet | 2 | 0.53 M | 21 |
| Test translator | haiku | 4 | 1.06 M | 29 |
| Build-fix / review-fix | haiku | 6 | 1.19 M | 45 |
| Reviewer + verifier | haiku | 16 | 4.10 M | 122 |
| Rulebook, shim, env, evidence | haiku | 4 | 0.26 M | 6 |

Reviews remain the largest cost (~43%). Haiku was adequate for every role, including 1,000-line LB build-fix and all review-fix passes. Several translators ended near 300–390 k tokens on 600–900-line files: keep translator tasks ≤ ~700 lines.

## Open issues for Wave 3 and later

1. **Commit trailers (D-041 recurrence):** RE2, VR2, VR4 (and earlier W1 workers) used a model-specific `Co-Authored-By` line from their harness reminder despite the brief. History not rewritten. Some haiku reviewers' harness forbids writing report files: R05 and VR1 reports were stored by the COORD verbatim.
2. **Pathspec commits:** R12's plain `git commit` swept another worker's staged deletion into its commit and it then ran `git reset` (no loss, reflog checked). All W2 briefs after that require `git commit -m … -- <paths>` and forbid `git reset`; keep that.
3. **`pass_compare.py` needs explicit test-file arguments** (CL found the documented `--cargo-log` form alone fails); the final run passed the 24 scheduled test files. Consider a default list derived from LEDGER (tooling task).
4. **Rulebook candidates for 1.4** (unruled, translated with gaps or precedent): positional `fmt::runtime`; `std::hash`-like specialisations of other std templates; condition declarations `if (auto x = opt)` (variant.rs precedent); `char*`+buflen vs `c_char` beyond item 8; stored `string_view` reads in tests (many `unsafe` reads); local `constexpr` (`const` vs `let`, R4.20 allows both); gtest base `SetUp` call in parameterised fixtures; shim naming `std_locale` vs R4.15 `shim::locale`; `tr_strbuf` C-string cast in remove_test (DEV remove_test.001). See WIP "Rulebook issues collected".
5. **Phase 4 lists:** D-057 x86_64 signed-`char` sites in clients.rs (platform DEVs); Miri: api_compat index-loop form, `shim::AsyncFuture`, shim OutputIt raw-pointer writer; W1 items unchanged.
6. **Pre-existing untagged casts** noted by VR4: copy_test.rs:50,63 and test_fixtures.rs:832 (cosmetic, W1/P1 files).

## What Wave 3 needs

- **Contents:** LEDGER wave-3 rows not done (net is already done: do not re-translate) plus the W3 tests per D-023/D-052 (`subprocess-test` with `subprocess-test-program`, others per ledger). Check each test's run-time reach against stubs before scheduling it (D-052 general form); pull modules forward or re-wave tests as needed.
- Same pipeline as W2 (see `handover/phase-2-wave-2-wip.md`): translators + test translators in parallel → reviews in parallel with serial build-fix layers → rulebook change list → review-fix per file group → verification of the review-fix diffs → evidence run → LEDGER.
- Briefs: reuse the W2 prompts (in this file's history / WIP) with 50-word replies (D-055), pathspec commits, exact trailer, "if your harness forbids report files, put the report in the final reply".
- Before building: regenerate `lib.rs` with `GEN_MODS_EXCLUDE` for later layers; one cargo build at a time (8 GB VM).
