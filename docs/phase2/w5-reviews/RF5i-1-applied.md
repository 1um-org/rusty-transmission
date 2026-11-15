# RF5i-1 applied (D-130): rpc_test.rs, session_test.rs

Files: crates/libtransmission/src/tests/rpc_test.rs, crates/libtransmission/src/tests/session_test.rs, ci-logs/cargo-test-p2w5-RF5i-1.log, ci-logs/ci-run-p2w5-RF5i-1.log.
serializer_tests.rs: checked, no change (every receiver is const, see below).
No `//|` or `//@` line changed (`git diff -U0 HEAD` on both files: 0 such lines). No assertion changed, weakened, removed or reordered (EXPECT/ASSERT macro counts per kind identical to HEAD in both files). No DEVIATIONS.md change (no row appended, rewritten or relocated).

## Findings

| Finding | Site (pre-edit rs) | Action | Evidence |
|---|---|---|---|
| D-130(a) / R5i-1 1-8: `get_if__2` on non-const `response` | rpc_test.rs 117, 179, 248, 329, 423, 490, 798, 861 | Applied: `response.get_if::<tr_variant__Map>()` (ordinal 1, `&mut self`). Upstream receiver is `auto response` (non-const) at each site (upstream 59, 92, 128, 171, 219, 254, 421, 454). `response` is already `let mut` at each site. | 8 sites; upstream grep |
| D-130(a) scan, outside R5i-1 range: `response_vec_ptr` | rpc_test.rs 972 | Applied: `get_if::<tr_variant__Vector>()`. Upstream 521 `auto* const response_vec_ptr = response.get_if<Vector>()` on non-const `response` (upstream 515). | 1 site |
| D-130(a) consequence: `Option<&mut _>` is not Copy | rpc_test.rs 119, 181, 250, 331, 425, 492, 800, 863 (inserted), and the 30 `response_map.unwrap().` uses inside those blocks | Applied: `let response_map = response_map.unwrap();` after each ASSERT_TRUE!(is_some), and each `response_map.unwrap().` becomes `response_map.` (the R5i-2 F3 pattern, as rs 1198). Batch block (rs 972-1153) and the `get_if__2` sites on `auto const response` (rs 567, 669) keep `unwrap()`. | compile OK |
| D-130(a) / R5i-1 C1: serializer_tests.rs 103, 309, 339, 389, 396, 407 | serializer_tests.rs | Not applied: every receiver is const in C++ (`tr_variant const& src`, `auto const var`, `auto const* const outer`, `(*outer)[k]` of a const pointer; upstream serializer-tests.cc 93-218). `get_if__2` is the correct ordinal. | upstream grep |
| D-130(a) scan: other `get_if` sites | rpc_test.rs 567, 669, 981-1119 (const `response`, `auto const& response_vec`); 1194, 1423, 1441, 1497, 1515 (`get_if`, non-const); session_test.rs 579, 617, 670 (`get_if`, non-const `settings`, upstream 290/313/342) | Not applied: already conform to the constness of the C++ receiver. | upstream grep |
| D-130(b) / R5i-2 F1: fold of RPC_NON_EXISTENT_PATH without tag | rpc_test.rs 1648, 1667, 1699, 1717 (now 1656, 1675, 1707, 1725) | Applied as the second branch of D-130(b): RPC_NON_EXISTENT_PATH is `pub const` (rs 1636), not a `macro_rules!`, so concat!() is not available. The folded literal is kept with `// [deviation: test]` tags (plain `//` comments replaced). No DEV row (test-tag form, as announcer_udp_test.rs:371). | 4 tags; clippy -D warnings clean (no dead_code) |
| D-130(c) / R5i-2 F2: SAFETY notes say "as in upstream" | rpc_test.rs 967, 1190, 1419, 1493 (now 975, 1198, 1427, 1501) | Applied: each note states that tr_rpc_request_exec calls the callback synchronously, so the write through response__p finishes before response is read again. The 10 same-text notes left in rs 1-878 (87, 112, 175, 245, 327, 422, 490, 717, 799, 863) are outside the four sites D-130(c) names and are unchanged. | 4 lines |
| D-130(c) / R5i-2 F3 | rpc_test.rs 1198, 1427, 1437, 1501, 1511 | Accepted as is (R4.10 consequence). No change. | - |
| D-130(d)1 / R5i-3 F1: BF5i `use` lines above the `//@` line | session_test.rs 2-6 | Applied: `use crate::error::tr_error;` after `use crate::file::*;`; `use crate::config_dir_lock::tr_config_dir_lock__Status;` after `use crate::session::*;`; `use crate::tr_strbuf::tr_pathbuf;` after `use crate::utils::*;`; `use crate::shim::strings::{B, c_str, cstr_to_sv};` after `use crate::shim::gtest::*;`. The `//@` line is now line 2. | line-check OK |
| D-130(d)2 / R5i-3 F2: redundant `use crate::shim;` | session_test.rs 2 | Applied: removed (`use crate::*;` already imports `shim`). | build OK |
| D-130(d)3 / R5i-3 F3: hoisted `torrent_dir` local | session_test.rs 707-708 | Applied: local removed; `unsafe { (*this.session_).torrentDir() }` stays inside the `if` condition as upstream, the SAFETY line above the `if`, and a second SAFETY line above the `||` line that holds the second unsafe block. | build OK, 667 passed |
| D-130(d)4 / R5i-3 F4: column-0 bodies | session_test.rs nine TEST_F bodies (getDefaultSettingsIncludesSubmodules to startsOnAConfigDirItCannotLock) | Applied: 4-space indent on the body lines that start at column 0 (`//|` lines, blank lines, and TEST_F/`});` boundary lines untouched). 96 lines by script (10 of them comment or tag lines); reviewer counted 75 code lines. No string literal spans a changed line (script checked). | fmt --check OK |
| D-130(d)5 / R5i-3 F5: DEVIATIONS.md session_test.050 locator rewritten in place | DEVIATIONS.md:1190 | Not applied: D-130(d)5 accepts the in-place locator update (wip, COORD4); the CORRECTION row stays. The row still matches its tag (devcheck session_test.050 OK at line 711). | devcheck |
| D-130(d) / R5i-3 C1: gap for anonymous namespace nested in named namespace | session_test.rs 432-433 | Applied: `// [gap: ...]` tag line above `pub mod current_time_mock {`. | line-check OK |
| R5i-1 C2, R5i-2 C1-C2 (rule gaps, RULEBOOK) | - | Not applied: RULEBOOK and DECISIONS are COORD-owned. Candidates are recorded in D-130 (1.5 candidates). | - |
| Attribution (R5i-1 C3, R5i-2 C3, R5i-3 C2) | commit | Not applied: trailer is `Co-Authored-By: Claude <noreply@anthropic.com>` as D-096, OPERATING_RULES and this task require. The session attribution reminder asked for a model-specific line; the task rule governs. | commit message |

## Verification

- `target/host/debug/line-check --upstream upstream` on rpc_test.rs, session_test.rs, serializer_tests.rs: `OK (1 sections, 941 lines)`, `OK (1 sections, 484 lines)`, `OK (1 sections, 362 lines)`.
- `cargo fmt --all --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: Finished, exit 0.
- `cargo test --workspace` (under the D-064 lock, `scripts/dev.sh timeout 1500`): 667 passed / 0 failed / 11 ignored (sum of all `test result` lines), log ci-logs/cargo-test-p2w5-RF5i-1.log.
- `python3 -I .../scratchpad/tools/devcheck.py . rpc_test session_test serializer`: `checked 13 bad 1`. The one mismatch is `MISMATCH serializer.001 crates/libtransmission/src/serializer.rs 383`, not caused by this task: serializer.rs and DEVIATIONS.md are unchanged (git status), and row 191 `WITHDRAWN serializer.001 | <text>` uses the short form that the devcheck regex (`WITHDRAWN id | path | lines |`) does not parse, so the withdrawn DEV row at :88 is still counted. Fixing that needs a COORD decision (devcheck regex or row form); not changed here.
- `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (lock released after): `CI PASSED`, log ci-logs/ci-run-p2w5-RF5i-1.log, test totals 667 / 0 / 11.

## DEV rows

None appended. No existing row changed.

## COORD items

- C-a: devcheck and WITHDRAWN form (see Verification): 95 WITHDRAWN rows use `WITHDRAWN id | text`; devcheck.py only accepts `WITHDRAWN id | path | lines |`. Decide the form or the checker fix.
- C-b: RF5i-1 applied the `[deviation: test]` tag form for the RPC_NON_EXISTENT_PATH fold (D-130(b), second branch). RULEBOOK 1.5 candidate (R4.22 const form, R5i-2 C1) still open.
- C-c: the 10 SAFETY notes in rpc_test.rs 1-878 (listed above) read "as in upstream" (same text as the four fixed here). Apply D-130(c) to them too if COORD wants the same rule across the file.
