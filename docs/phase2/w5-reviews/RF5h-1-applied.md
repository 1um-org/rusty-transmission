# RF5h-1 applied (D-127): file_test.rs, web_test.rs, DEVIATIONS.md

Files: crates/libtransmission/src/tests/file_test.rs, crates/libtransmission/src/tests/web_test.rs, DEVIATIONS.md (appended only), ci-logs/ci-run-p2w5-RF5h-1.log.
No `//|` or `//@` line changed; no assertion changed, weakened, removed or reordered. No existing DEVIATIONS row was rewritten.

## Findings

| Finding | Site (after fix) | Action | DEV id | Evidence |
|---|---|---|---|---|
| R5h-1 1: `fmt::print` → `beprint!` untagged | file_test.rs:557 (tag line 557) | Applied: own-line tag above the Rust, gap tag kept above it | file_test.001 | devcheck |
| R5h-1 2: same | file_test.rs:700 (tag 701) | Applied | file_test.002 | devcheck |
| R5h-1 3: same | file_test.rs:1008 (tag 1010) | Applied | file_test.003 | devcheck |
| R5h-1 4: same | file_test.rs:1075 (tag 1078) | Applied | file_test.004 | devcheck |
| R5h-1 5: same | file_test.rs:1093 (tag 1097) | Applied | file_test.005 | devcheck |
| R5h-1 C1: same pattern at 1156, 1530, 1566 | tags 1161, 1536, 1573 | Applied (D-127(a): every fmt site in the file) | file_test.006, .007, .008 | devcheck |
| R5h-1 C1 / R5h-2 missed: 2020, 2064 | tags 2028, 2073 | Applied (D-127(a)) | file_test.009, .010 | devcheck |
| R5h-1 C1: web_test.rs:92 | web_test.rs:92 (trailing tag, see note) | Applied | web_test.003 | devcheck |
| R5h-1 C2: repo-wide question | `beprint!`/`bprint!` appear in announcer_http.rs, log.rs, serializer.rs, tr_assert.rs, tr_getopt.rs (tr_getopt.rs sampled: own-line tags above). The test files are the untagged ones. Not swept beyond the two files (D-127(a) scope). | Not applied: scope note | none | grep -rln |
| R5h-1 C3: TT notes cite "R5.1" | docs/phase2/w5-notes/ | Not applied: notes are historical (D-127(e)) | none | D-127(e) |
| R5h-2 1: `resolved.c_str()` as a temporary copy | file_test.rs:1132, :1148 | Applied: `shim::c_str(&resolved).as_ptr()` (RULEBOOK.md:309, strings-containers.md:22) | none (translation-error fix, D-093(a)) | diff, 2 lines |
| R5h-2 2: unused TEST_F closure param `|this|` | file_test.rs:1194 (pathBasename), :1281 (pathDirname), :1655 (pathNativeSeparators) | Applied: `|_this|`, after grep showed no `this` use in each body | none (cosmetic) | grep 1194-1399, 1655-1688 |

## Note: web_test.003 placement

D-127(a) and libraries.md §5 put the tag on its own line above the Rust. The first attempt did that at web_test.rs:92, which shifted the existing `web_test.002` locators (136, 163, 188 to 137, 164, 189). The brief forbids rewriting an existing row, and the permission check refused the locator update. The web_test.003 tag is therefore a trailing comment on the `beprint!(` line (`beprint!( // [deviation: web_test.003]`), the form RF5e-2 used for settings_test.rs:879. No existing row changed. COORD should rule whether this placement is acceptable or the web_test.002 locators should be re-derived in a later sub-wave.

## Verification

- `target/host/debug/line-check --upstream upstream` on both files: `OK file_test.rs (1 sections, 1394 lines)`, `OK web_test.rs (1 sections, 111 lines)`.
- `cargo fmt --all --check`: exit 0. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo test --workspace` (under the D-064 lock, `scripts/dev.sh timeout 1500`): 637 passed / 0 failed / 9 ignored (sum of all `test result` lines).
- `python3 -I .../scratchpad/tools/devcheck.py . file_test web_test`: `checked 13 bad 0` (file_test.001-.010, web_test.001-.003).
- `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (lock released after): `CI PASSED`, log ci-logs/ci-run-p2w5-RF5h-1.log, 637/0/9.

## DEV rows appended

file_test.001-.010 (replaced-library, locators are the tag lines 557, 701, 1010, 1078, 1097, 1161, 1536, 1573, 2028, 2073) and web_test.003 (replaced-library, line 92, tests/libtransmission/web-test.cc:54).

## RF5h-2

Applied the web_test.003 placement per D-127(a) and libraries.md §5: the tag is now on its own line (web_test.rs:92) directly above `beprint!(` (now line 93). The trailing form from RF5h-1 is gone.

- Locator-only DEVIATIONS.md edits: `web_test.002` 136, 163, 188 → 137, 164, 189 (tag lines shifted by one). `web_test.003` stays 92, which is now its tag line (the file_test convention). No row id, text or category changed; no row deleted; no `//|` line touched.
- `line-check --upstream upstream web_test.rs`: `OK web_test.rs (1 sections, 111 lines)`.
- `devcheck.py . web_test file_test`: `checked 13 bad 0`.
- `cargo fmt --all --check`: exit 0. `scripts/dev.sh timeout 1500 cargo test -p libtransmission web_test` (under the D-064 lock): 3 passed / 0 failed.
