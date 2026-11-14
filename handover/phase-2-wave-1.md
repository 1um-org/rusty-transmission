# Phase 2 Wave 1 handover: Foundations

**Status: COMPLETE.** The wave exit criterion (PLAN §4 Phase 2: every module of the wave line-checked, compiling, passing its translated tests, and reviewed) is met. Evidence is below. Branch `port`, all work committed locally, nothing pushed. The wave ran on 2026-11-14 from 11:05 (8d7e083) to about 11:56 (the commit of this file).

Read first: `PLAN.md`, `OPERATING_RULES.md`, `DECISIONS.md` D-035..D-051, `RULEBOOK.md` **1.2** (a 334-line core plus `docs/rulebook/` topic files; see D-050), `docs/phase1/briefs.md`, `docs/phase2/w1-briefs.md`.

## Scope (D-035)

**Modules (18; 6,296 upstream lines):** `block_info`, `config_dir_lock`, `file`, `file_capacity`, `file_piece_map`, `file_posix`, `history`, `interned_string`, `lock_file`, `lru_cache`, `observable`, `platform`, `timer`, `timer_ev`, `tr_getopt`, `transmission`, `utils_ev`, `version`.

**Tests (11; 2,118 lines; 81 pass-list cases):** `block-info`, `config-dir-lock`, `copy`, `file-piece-map`, `getopt`, `history`, `peer-msgs`, `strbuf`, `timer`, `utils`, `values`.

**Re-waved out of W1 (D-035):** `subprocess-test-program.cc` moves to W3, with `subprocess-test`. `run_transmission_show.cmake` moves to W5, with `utils/show.cc`.

## What was done

| Step | Tasks (all haiku unless noted) | Result / commits |
|---|---|---|
| Shim and sys audit | S1 | D-038 `TEST!`/`TEST_F!` attributes; `evutil_socket_t` allowlisted; libc gaps found, which led to D-039 (b09c585) |
| Translation | T01–T13. Sonnet only for T03 (`timer`/`utils_ev`/`timer_ev`) and T05/T06 (`file_posix` parts) | All line-checked OK. `transmission.h` and `file-posix.cc` were split in 2 parts each (D-036), reassembled, and the parts deleted (D-051) |
| Test translation | TT01–TT05, separate agents from the translators | All line-checked OK |
| Overload tool fix | OV1 | `tools/overloads` now matches definitions by type and includes template overloads (97dd560) |
| Build-fix in 3 layers, all haiku | L0 BF0 (03f42ea), LA BFA (8746df8), LB BFB (1588ba3) | Each layer CI PASSED. The haiku build-fix trial succeeded, so sonnet was never needed for build-fix |
| Review, line by line | R01–R11 | Reports in `docs/phase2/w1-reviews/R01..R11.md` |
| Review-fix | RF1 (54f9819), RF2 (1d8ca97, plus the gap-tag sweep) | `RF1-applied.md`, `RF2-applied.md` |
| Verification re-review | VR1 (a2fc860), VR2 (bce1cd3) | 29/29 files signed off |
| Cleanup and evidence | CL1 (28eea90), CL2 (89982c7) | Cosmetics fixed, parts deleted, final CI, pass-compare, counts |
| Rulebook | 1.1 (RE1, 06e250c; change list `docs/phase2/rulebook-1.1-changes.md`, D-048). 1.2 compaction by RW1 (sonnet, c359a38), checked by RW2 (9136f0f) | Core 1,613 → 334 lines, no rule changed (`docs/rulebook/check-1.1-vs-1.2.md`) |
| Ledger | COORD | `LEDGER.csv`: 44 rows updated (owner `P2W1`, all status columns); 2 rows re-waved; P1 rows `tr_strbuf`/`utils`/`values` now have their tests passing |
| Effort log | | `docs/phase2-effort.csv`, 43 tasks |

## Exit criterion and evidence

**Line-checked.** `ci-logs/ci-run-p2w1-final.log` (CI after CL2): the line check step passes for every translated file. The split files were also checked after reassembly: `transmission.rs` 1,649 lines and `file_posix.rs` 1,188 lines, both OK.

**Compiling.** The same CI run passes fmt, `cargo build --workspace --all-targets` and clippy `-D warnings`, and prints `CI PASSED`. The COORD independently re-ran CI after LB on the main tree (`ci-logs/ci-run-p2w1-LB-coord.log`, 239 libtransmission tests).

**Passing translated tests.** `ci-logs/pass-compare-p2w1-final.txt` was produced by `tools/pass-compare` from `ci-logs/cargo-test-p2w1-final.log`:

- **TOTAL 139 expected / 139 passed / 0 failed / 0 missing.**
- Wave 1 accounts for 81/81 cases:

| Test file | Cases |
|---|---|
| block-info | 9 |
| config-dir-lock | 7 |
| copy | 1 |
| file-piece-map | 5 |
| getopt | 20 |
| history | 1 |
| peer-msgs | 1 |
| strbuf | 12 |
| timer | 7 |
| utils | 14 |
| values | 4 |

- The Phase 1 regression cases are 58/58.
- The "extra 4" are the `DISABLED_` timer tests. They are `#[ignore]`d per D-038 and are SKIP in the reference.
- The workspace total is 289 passed, 5 ignored, 0 failed.
- No test reaches a forward stub at run time (BFB).
- No test was weakened or skipped. The reviewers counted assertions on both sides:

| Test file | Assertions (upstream / Rust) |
|---|---|
| block-info | 106/106 |
| values | 14/14 |
| history | 7/7 |
| strbuf | 58/58 |
| file-piece-map | 48/48 |
| timer | 39/39 |
| copy | 5/5 |
| config-dir-lock | 16/16 |
| utils | 114/114 |
| getopt | 4/4 in the `runTest` helper, over 20 tests |

**Reviewed.** Every module and test file has a final `sign-off`: VR1 (12 files) and VR2 (17 files). The first-round rejects were all fixed or ruled moot with recorded reasons (`RF1-applied.md`, `RF2-applied.md`; D-047 rulings). After the verification, CL1 made one behaviour-equivalent SAFETY-placement rewrap in `platform.rs`, and CL2 added SAFETY lines to `file_piece_map_test.rs`. The COORD checked both diffs. The wrong-behaviour items found and fixed were:

- `utils_test` used the wrong `tr_strv_ends_with` overload.
- `printf`/`fmt::print` output was reordered (D-045: `bprint!` now writes through C stdio).
- `lru_cache` `erase` const aliasing (D-047b).
- `timer_ev` `this_ptr` invalidation under Stacked Borrows (D-046).
- `getopt_test` had a raw read guarded only by a soft `EXPECT` (D-047g, logged as UB).

## Counts at wave end

| Measure | Value |
|---|---|
| Forward stubs | 9 files, 223 items (`ci-logs/count-stubs-p2w1.txt`). Before the wave: 10 files, 47 items. The `file` and `transmission` stubs were removed. The increase is the D-037 re-exports of `transmission.h`: `session` 123, `torrent` 67, `torrent_ctor` 21, `torrent_metainfo` 5, `net` 5, `torrent_magnet` 2 |
| `unsafe` | 504 `unsafe`, 492 `SAFETY` lines, 0 missing (`ci-logs/count-unsafe-p2w1.txt`; adjacent expressions in one statement share a note per §7) |
| `[gap:` tags | 95 crate-wide (`ci-logs/gap-tags-p2w1.txt`); most are in Phase 1 files. Wave 1 files keep 11, all constructs with no rule: `std::string::replace`, `rend`, set-range assign, a nested default initialiser reading an outer constant, pp-number macros in `version.rs`, `evbase_unique_ptr` naming, generic lambdas |
| `DEVIATIONS.md` | 173 `DEV` lines |
| `UPSTREAM_BUGS.md` | 21 entries; this wave added `UB-file_piece_map-001`, `UB-file_posix-001..004`, `UB-observable-001`, `UB-getopt_test-001` |

## Effort (for sizing later waves)

`docs/phase2-effort.csv` covers 43 tasks: about 7.7 M tokens and about 196 agent-minutes, over about 50 minutes elapsed. That is about 910 k tokens per 1,000 translated upstream lines (8,414 lines), against 620 k in the pilot. The difference is the full review-plus-verification cycle and the two rulebook rewrites.

| Role | Model | Tasks | Tokens | Agent-minutes | Note |
|---|---|---|---|---|---|
| Translator | haiku | 10 | 1.97 M | 52 | 4,738 lines; adequate for every module type in W1, including 870-line declaration parts and 600-line logic |
| Translator | sonnet | 3 | 0.52 M | 14 | |
| Test translator | haiku | 5 | 0.84 M | 21 | |
| Build-fix | haiku | 7 | 1.0 M | 34 | L0, LA (4.5k lines) and LB (4.1k lines, incl. 200 generated stubs) all green with haiku |
| Reviewer and verifier | haiku | 12 | 2.6 M | 57 | |

**Recommendation for later waves:**

- Use haiku for build-fix by default, including the ≤5k-line layers.
- Keep sonnet for callback/thread-heavy translation.
- The reviewer cost per 1k lines (~190 k tokens) is now the largest item. With the 1.2 core it should drop.

## Open issues for Wave 2 and later (priority order)

1. **Forward stubs grew to 223 items**, mostly D-037 re-exports from `transmission.h`. Each later wave that translates `session`, `torrent`, `torrent_ctor` or `torrent_magnet` replaces them, and callers adapt to the real signatures. Some stub signatures are placeholders for function-pointer and `std::unique_lock` returns (BFB: `Box<dyn Fn()>`, `MutexGuard<'static, ()>`); treat them as non-authoritative.
2. **Gap tags without a rule** (list above, plus the 9 class-B gaps in `docs/phase2/gap-sweep.md`) remain candidates for RULEBOOK 1.3.
3. **Phase 4 Miri list:**
   - The `const_cast` this sites (R4.13).
   - Moves of the `Box` returned by the D-046 constructor form.
   - The getopt_test D-047g read.
4. **Commit trailers (D-041):** some early W1 worker commits carry a model-specific `Co-Authored-By` line. History was not rewritten. Briefs must state the exact trailer.
5. **Stray edit (D-049):** an unexplained uncommitted revert of `variant.rs` appeared once, and was saved to the COORD scratchpad and discarded. Build-fix workers should check `git status` before building, and report unknown changes instead of building on them.
6. **`count-unsafe.sh` is not in `scripts/ci.sh`**, so the CI did not catch the 6 missing notes. CL2 found and fixed them. Consider adding the MISSING check to CI (tooling task).
7. `docs/config-macros.md` was corrected for `USE_COPY_FILE_RANGE`/`USE_SENDFILE64` (defined inside `file-posix.cc`) and gained `BUILD_MAC_CLIENT` (undefined) (RF1).
8. **Environment:** as before (OrbStack, 8 GB VM, one cargo build at a time). The concurrent-agent cap is 20: one W1 spawn was refused and re-issued later.

## What Wave 2 needs

- **Contents:** LEDGER wave-2 rows that are not done (`api_compat`, `announce_list`, `clients`, `magnet_metainfo`, `makemeta`, `torrent_files`, `torrent_metainfo`, `web_utils`; `variant*`, `benc` and `serializer` were done in P1) and the wave-2 tests per D-023. Take sizing from `handover/phase-1.md` and the effort table above.
- **Briefs (D-050, standing practice for every later wave):**
  - Workers read the RULEBOOK 1.2 **core** in one pass, plus only the `docs/rulebook/` topic files their brief names by rule ID. The typical sets per role are listed in `docs/phase2/w1-briefs.md`.
  - Never tell workers to "read RULEBOOK.md in full".
  - Keep the 1.2 structure for rulebook changes: add one line to the core, and put detail in the topic file.
- Reuse `docs/phase1/briefs.md` and `docs/phase2/w1-briefs.md`. They already carry the model rule, the scratch-directory rule, the re-export rule, the split-file verification method and the trailer.
- **Pipeline that worked:**
  1. Translators and test translators all in parallel.
  2. Reviews of the translations in parallel with the serial build-fix layers.
  3. Rulebook change list → rulebook edit.
  4. Review-fix per layer group.
  5. Verification re-review.
  6. Cleanup and evidence run (CI, pass-compare, count-stubs, count-unsafe MISSING check).
  7. LEDGER.
- Before building, regenerate `lib.rs` with `GEN_MODS_EXCLUDE` for modules of later layers. After the last layer, regenerate with no exclusions.
