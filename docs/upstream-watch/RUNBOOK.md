# Runbook: porting an upstream Transmission release

Scope: upstream release tags (`X.Y.Z`) of `transmission/transmission`, after the pin 4.1.4 (`a6d907d9ea2313143af714d7830feb6c1b60b84c`). Not every `main` commit (PLAN, continuous track).

Line format: `docs/rulebook/format-files.md` is the fixed contract (D-005). Use `//@ upstream: <path>` section markers, `//| <original line>` per original line, and `// [no-equivalent: <standard phrase>]` tags. PLAN §3 rule 1 shows an older `// <line>` form; format-files.md wins.

Roles (PLAN §5): Upstream-watch files tasks from the worklist and does not port. Translators port one module per task. Reviewers compare side by side and do not edit. The orchestrator owns `LEDGER.csv`, `lib.rs`/`mod.rs` (via `tools/gen-mods`) and the pin commit.

## 1. When, and check for a new tag

- Cadence: each release tag only, not each `main` commit.
- Check: `git ls-remote --tags https://github.com/transmission/transmission.git`. Keep `X.Y.Z` tags newer than 4.1.4.
- Fetch read-only into the submodule: `git -C upstream fetch origin --tags`. This adds objects and refs only. The superproject gitlink stays at 4.1.4 until step 6.
- Full commit hash for the ledger: `git -C upstream rev-parse <tag>^{commit}`.
- Scratch copy of the tag, outside the repo: `SCRATCH=$(mktemp -d)`, then `mkdir -p "$SCRATCH/upstream-<tag>" && git -C upstream archive <tag> | tar -x -C "$SCRATCH/upstream-<tag>"`. The checker reads files from disk, not git objects. `git worktree add` also works, but then remove it with `git worktree remove`.

## 2. Work list

`scripts/upstream-watch.py --to <tag> [--from <prev>]`. `--from` defaults to `4.1.4`, the current pin. After the first release, pass the previous tag.

Output: `docs/upstream-watch/worklist-<tag>.md` (to read) and `worklist-<tag>.csv` (one row per hunk). Each row has the module, upstream path, hunk line range, status (`applies` / `defer` / `out-of-scope` / `out-of-scope (not ported at baseline)` / `new` / `assets` / `out-of-scope (build)`), and the mapped Rust line range taken from the `//|` markers. Hunks are CSV rows: an insertion has `old_count` 0 and `rust_start` = `rust_end` = the insertion point. Use the exact status strings for triage.

A rerun on the same inputs reproduces a saved list byte for byte with `--generated-on <date of the saved list>` (the Generated line is the only date in the output). Verified for `origin/4.1.x` against the tree at `c8ad543`.

## 2a. Rewritten modules

A module rewritten in Phase 6 no longer has `//@ upstream:` markers, so the `//|` mapping does not apply. The script then maps each hunk against the module's 1:1 text in git instead: `<ref>:<rs_path>`, where `<ref>` is `last-1to1:<sha>` from the LEDGER notes (the module's last 1:1 commit), else the tag `port-1to1-baseline`. Such hunks show the Rust range as `<ref>@a-b` (md) or in `rust_start` (csv, `rust_end` empty), with a note `rewritten module: ... mapped against <ref>:<rs_path>`. Use it like this:

1. Read the 1:1 range `<ref>@a-b`: `git show <ref>:<rs_path>` gives that text; lines a-b are the behaviour the upstream change touches.
2. Port the change semantically into the rewritten module. Do not edit `//|` lines, there are none.
3. Add a regression test derived from the upstream commit's test change.
4. LEDGER notes stay `1:1 mapping dropped (<unit>), last-1to1:<sha>`; `line_checked` = `n/a (rewritten)`.

A file with no section and no 1:1 text in git reports `?` with a note.

## 3. Triage

| Status | Action |
|---|---|
| `applies` | Port (step 4). |
| `out-of-scope` (GUI, Windows, macOS: `*-win32.cc`, `*.mm`, `watchdir-kqueue.cc`, `crypto-utils-{ccrypto,mbedtls,wolfssl}.cc`, `utils.mm`) | Note only, in the worklist and the release DECISIONS entry. No Rust. |
| `defer` (module not translated yet) | Bump its `upstream_commit` in LEDGER to the tag hash. Nothing else. |
| `new` (new upstream file) | New LEDGER row (`kind`, `rs_path` per D-012, `lines`, `upstream_commit` = tag hash, `wave`, `split_parts`, all status columns `no`). Translate as a new module under the rulebook. A `.h`/`.cc` pair shares one `rs_path`. Files over 1,500 lines get split tasks (format-files §1.4). Translators never edit `lib.rs`. The orchestrator regenerates the module list with `python3 -I tools/gen-mods/gen_mods.py`. |
| `out-of-scope (not ported at baseline)` | Existed at the previous pin with no LEDGER row, so it was deliberately not ported. Note only. No Rust. |
| `assets (reused in place from upstream/; verify tests still pass)` | Not copied. Test assets are reused in place (format-files §1.3, LEDGER notes). Nothing to port. |
| New upstream tests | Port with the change they accompany (PLAN, continuous track). Use a different agent than the module's translator (tests-gtest.md). Path: `crates/<crate>/src/tests/<stem>.rs`. |

## 4. Porting one hunk

1. One module at a time. Work bottom-up within a file so earlier mapped ranges stay valid.
2. Edit the `//|` lines in the mapped range so they equal the new upstream lines exactly and in order. Added lines get new `//|` lines. Removed lines lose their `//|` line. Changed lines take the new text. Do not touch the `//@` line. Put no notes on `//|` or `//@` lines.
3. Put the Rust after each `//|` line per format-files §1.2. A simple statement goes after its last `//|` line. A block opener goes after `//| {`. A closer goes after `//| }`. A line with no Rust gets `// [no-equivalent: <standard phrase>]`. Blank and comment-only lines need no tag.
4. Translate under the rulebook: same types, same functions, same control flow. No fixes, no reordering, no "while I'm here". Upstream bugs stay translated. Mark them with `// [upstream-bug: UB-<module>-<NNN>]` and add an entry to `UPSTREAM_BUGS.md` (entry format in its header). Any non-direct translation goes to `DEVIATIONS.md`, one line: `DEV <id> | <rs path> | <line> | <category> | <upstream file>:<line> | <reason>`.
5. Once a module is split and reassembled, edit the single `.rs`, never the parts.
6. Modules refactored in Phase 6 have no 1:1 mapping (PLAN Phase 6 trade-off). The `//|` rewrite does not apply to them. Port by hand, have a reviewer diff upstream against the Rust, and log it in DECISIONS.md. The checker cannot catch misses there.

## 5. Verify

a. **Line checker, before the pin moves.** The checker takes `--upstream <dir>` (`tools/line-check/src/main.rs`). It reads `<dir>/<section path>` from disk. Run it against the scratch copy:
   `target/debug/line-check --upstream "$SCRATCH/upstream-<tag>" <changed .rs files>`
   Expect exit 0 on every changed file.
b. **Why not `scripts/ci.sh` yet.** Step `[e]` in `scripts/ci-inner.sh` hardcodes `--upstream upstream`, which is 4.1.4 until step 6. Changed files therefore fail `[e]` by design until the pin moves. Steps `[a]`–`[d]` (build, tests) still apply.
c. **Build and tests.** `scripts/ci.sh` in the Docker dev container (D-011). No host cargo.
d. **Phase 4 for touched behaviour.** Run the matching differential script (`scripts/difftest-*.sh`, `scripts/rpc-diff.sh`, `scripts/swarm.sh`, `scripts/soak.sh`). Evidence goes under `docs/phase4/`. The oracle is the upstream C++ build, so rebuild it at the new tag before comparing.

## 6. Land

1. Every `applies` hunk for the release is ported, and the checker passes against the scratch copy. This ordering matters: once the pin moves, any translated file whose upstream changed and was not ported fails `[e]`. Pin move and ported hunks land together per release.
2. Move the pin: `git -C upstream checkout <tag-hash>`, then `git add upstream` in the superproject. Only the pin commit records this.
3. LEDGER.csv: set `upstream_commit` to the tag hash for every ported file and every deferred row, and add rows for new files. For changed files set `line_checked`, `compiles`, `tests_pass` and `reviewed` back to `no` until re-verified. Allowed values are `no`, `yes`, `n/a` only.
4. With the pin moved, run `scripts/ci.sh`. It must be green, including `[e]`.
5. DECISIONS.md: a release entry with the tag, the commit hash, per-module outcome, out-of-scope list, and defers.
6. Commits: one per module or one per release. Stage paths explicitly, never `git add -A`. Pushing is the owner's decision.

## Open items

- The rulebook cites §9.8 for test assets, but `docs/rulebook/tests-gtest.md` has no §9.8. Assets are reused in place, so the step is unaffected.
