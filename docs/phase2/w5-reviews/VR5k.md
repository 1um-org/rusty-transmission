# VR5k: verification of RF5k-1 (122964c) against D-137, with 5k evidence

Role verifier (V), brief docs/phase2/w5-briefs.md. Diff base: 122964c^ (bc389ae..ad7af93 chain as in D-137). 122964c touches blocklist_test.rs, move_test.rs, torrent_magnet_test.rs, docs/phase2/w5-notes/TT5k-4.md, UPSTREAM_BUGS.md, RF5k-1-applied.md and ci-logs/ci-run-p2w5-RF5k-1.log. Every changed line was read; none sampled. Evidence under the D-064 lock (scratchpad/cargo.lock), foreground, released after each block. The host has no `timeout` binary; cargo commands ran as `scripts/dev.sh timeout 1500 ...` (container), line-check and pass-compare on the host. Files edited: this report and ci-logs/*-p2w5-5k-final.log only. No sub-agent.

## Verdicts

| Item | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| D-137 (a) blocklist_test.rs:47-52 (Contents1) and :62-68 (Contents2), `c"…"` as `&std::ffi::CStr` | **REJECT**: multi-line `\`-continued literal; item 9 requires one literal on the statement's Rust line (strings-containers.md:114) | 0 | 1 | 0 |
| (a) bytes of the new literals vs upstream blocklist-test.cc:24-39 | SIGN-OFF: 6 lines (Contents1) and 7 lines (Contents2) match upstream line for line; `\n` at each line end; no trailing NUL in source (c-literal adds the NUL, as upstream's C string); no leading spaces lost by `\` continuation (continuation lines start at column 0) | 0 | 0 | 0 |
| (a) call sites blocklist_test.rs:105, 186, 194, 202 (`.as_ptr() as *const c_void`) | SIGN-OFF (unchanged by RF5k-1, consistent with the `*const c_char` helper form) | 0 | 0 | 0 |
| (a) no `[deviation: test]` tag and no DEV row (blocklist_test.200-249) | SIGN-OFF (only if the form in row 1 is fixed to one line; the tag would then be unneeded) | 0 | 0 | 0 |
| (b) move_test.rs:138, 143, 293, 394 `[deviation: test]` reasons | SIGN-OFF: each tag carries the reason on the tag line; the reason matches the code (tr_torrentFindFile returns Vec<u8>, move_test.rs:138 path is tr_pathbuf) | 0 | 0 | 0 |
| (b) UB-move_test-200 locators 362, 370 (UPSTREAM_BUGS.md:738) | SIGN-OFF: anchors `// [upstream-bug: UB-move_test-200]` at 362 and 370 | 0 | 0 | 0 |
| (b) UB-move_test-201 locators 197, 201, 205, 249 (UPSTREAM_BUGS.md:747) | SIGN-OFF: anchors at 197, 201, 205, 249 | 0 | 0 | 0 |
| (b) UB-move_test-202 locators 160, 272, 280 (UPSTREAM_BUGS.md:756) | SIGN-OFF: anchors at 160, 272, 280 | 0 | 0 | 0 |
| (b) TT5k-4.md:27 fixture note `this.base.session_` → `this.session_` | SIGN-OFF: test_fixtures.rs:793 uses `self.session_` in SessionTest; `base` is the SandboxedTest member (test_fixtures.rs:605) | 0 | 0 | 0 |
| (c) torrent_magnet_test.rs:26-29 (`use crate::torrent/session/crypto_utils`) moved after `use super::test_fixtures::*;` (:26) | SIGN-OFF with note: placement follows the test-fixtures.h include; upstream test-fixtures.h directly includes crypto-utils.h (upstream line 21) and torrent.h (line 26) but not session.h; session.h is in scope only transitively. Cosmetic. | 0 | 0 | 1 |
| (c) move_test.rs:33 `use crate::session::*;` unchanged | SIGN-OFF (no change, per D-137 (c) "else no change") | 0 | 0 | 0 |
| (d) platform_test.rs:227 `.as_slice()` operand shape | SIGN-OFF: platform.rs:403 `tr_getWebClientDir` returns `Vec<u8>`; comparison is the rule form for the return type | 0 | 0 | 0 |
| (d) torrent_magnet_test.rs:66 `!data.is_some()` | SIGN-OFF: mirrors upstream `if (!data)` (torrent-magnet-test.cc:64) | 0 | 0 | 0 |
| (d) torrent_magnet_test.rs:92 `EXPECT_FALSE!(error.operator_bool(); error)` | SIGN-OFF: project streaming form (upstream `<< error.message()`) | 0 | 0 | 0 |
| (d) R5k-3 F4 cast, R5k-2 `== true` | SIGN-OFF: no change, D-137 (d) ruling as recorded | 0 | 0 | 0 |
| No assertion changed in the 122964c hunks | SIGN-OFF: the hunks change only literals, tag comments, locator numbers, one fixture note and `use` lines | 0 | 0 | 0 |

Verdict for RF5k-1: **REJECT**, 0 wrong-behaviour, 1 rule-violation (row 1), 1 cosmetic (torrent_magnet_test.rs:26-29 note). The reject is a form fix: rewrite Contents1 (47-52) and Contents2 (62-68) as one-line `c"…"` literals with the same bytes, then re-run line-check on blocklist_test.rs. No DEV row and no `[deviation: test]` tag is needed for the fixed form.

## Item 1: notes

- The `c"…"` form is the rule form of strings-containers.md:15 (`char const*` → `*const c_char`, literal `c"x".as_ptr()`). The `&std::ffi::CStr` const is passed as `.as_ptr() as *const c_void`, consistent with the helper signature. The 5j precedent (rename_test.rs:278, 465, 747) uses one-line `c"…"` literals.
- The problem is the line layout, not the bytes. Item 9 (strings-containers.md:114) says adjacent literals become one literal on the statement's Rust line. The 122964c form spans six and seven source lines with `\` continuations; this is the only such literal in the repo (grep of `c"[^"]*\\$` over crates/ hits only these two lines).
- RF5k-1-applied.md says the `\0` is dropped, and that the bytes passed to `createFileWithContents__3` (strlen) are identical. Confirmed by reading the literal bytes against upstream.

## Item 2: evidence

All logs in ci-logs/ with the `-p2w5-5k-final` suffix.

| Step | Command | Result | Log |
|---|---|---|---|
| fmt | `scripts/dev.sh timeout 1500 cargo fmt --all --check` | rc=0 | fmt-p2w5-5k-final.log |
| build | `scripts/dev.sh timeout 1500 cargo build --workspace --all-targets` | rc=0, Finished | build-p2w5-5k-final.log |
| clippy | `scripts/dev.sh timeout 1500 cargo clippy --workspace --all-targets -- -D warnings` | rc=0, Finished | clippy-p2w5-5k-final.log |
| cargo test | `scripts/dev.sh timeout 1500 cargo test --workspace` | rc=0; **735 passed / 0 failed / 14 ignored** (sum of `test result` lines; 735 `ok` lines) | cargo-test-p2w5-5k-final.log |
| line-check | `target/host/debug/line-check --upstream upstream` over the **156** translated .rs files (grep rule of ci-inner.sh [e]) | 156 OK, 0 non-OK; self-test good.rs rc 0, altered.rs rc 1 | line-check-p2w5-5k-final.log |
| pass-compare | `python3 -I tools/pass-compare/pass_compare.py --cargo-log ... --upstream upstream` over the 56 upstream `*-test.cc` files that have a translated `_test.rs` (all 56 upstream test files give the same total) | **TOTAL 543 expected / 543 passed / 0 failed / 0 missing / 12 extra**. Expected in the brief was 558/558/0/0: **not reproduced** (15 cases short, no failure or missing case). Cause not found in this pass; see Open items. | pass-compare-p2w5-5k-final.log |
| count-unsafe | `scripts/count-unsafe.sh .` | **MISSING 0** (no "MISSING SAFETY note" block printed); TOTAL unsafe=3987 SAFETY=3975 | count-unsafe-p2w5-5k-final.log |
| count-stubs | `scripts/count-stubs.sh .` | **0 stub files, 0 forward-stub items** | count-stubs-p2w5-5k-final.log |

Notes:
- The test count 735 matches the brief's expected 735/0/14. The 14 ignored are the same count as RF5k-1.
- The line-check file set is found by the ci-inner.sh [e] rule (any .rs under crates/ or tools/ with `//@ upstream:`), so it includes files outside the 5k set.
- pass-compare: the script takes upstream-relative paths (`tests/libtransmission/…-test.cc`); the set was built from the `_test.rs` names. Running it over all upstream `*-test.cc` gives the same 543 total, so the file set is not the cause of the 15-case gap.

## Open items

1. **Pass-compare total 543, not 558.** Either the brief's 558 counts cases outside the `*-test.cc` set (for example a pass-list entry from another binary), or the 558 is stale. For COORD: check the expected total in the brief against reference/pass-list.txt. No failing or missing case is reported.
2. **torrents_test.rs unsafe per-file count 17 unsafe vs 12 SAFETY** (count-unsafe.sh, file listing). The script's MISSING check passes (0), and the 5k diff of 122964c does not touch this file, so this is a pre-existing offset. Noted only.
3. **Session include chain** (torrent_magnet_test.rs:26-29): the RF note says test-fixtures.h brings session.h into scope; in the upstream header only torrent.h and crypto-utils.h are direct includes. Cosmetic, sign-off.
4. The commit trailer for this report is `Co-Authored-By: Claude <noreply@anthropic.com>` only, as the task requires (D-096).

## Summary

RF5k-1 applies D-137 (a)(b)(c)(d) as ruled, with one reject: the `c"…"` form of blocklist_test.rs (47-52, 62-68) is byte-correct but is a six- and seven-line `\`-continued literal where item 9 requires one literal on one Rust line. Everything else in the commit is accepted. Evidence: fmt, build, clippy rc=0; cargo test 735/0/14; line-check 156/156 OK; pass-compare 543/543/0/0 (brief expected 558, not reproduced); unsafe MISSING 0; stubs 0/0.
