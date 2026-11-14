# Worker briefs (Phase 1, reusable in Phase 2)

Repo: `/Users/amartins/Desktop/1um/rusty-transmission`, branch `port`. Upstream C++ (read-only) is `upstream/` at tag 4.1.4. Never push. Never edit `RULEBOOK.md`, `PLAN.md`, `OPERATING_RULES.md`, `DECISIONS.md`, `LEDGER.csv` (the COORD owns them). Nobody can answer questions: decide within the rules and report what you decided.

Docker: if a `docker` command fails because the daemon is down, run `orb start`. The VM has 8 GB RAM: never run more than one cargo build at a time in your task, keep `CARGO_BUILD_JOBS=4`.

Sub-agents: if you spawn any, give each an explicit `model` (`haiku` by default, `sonnet` only if haiku clearly cannot do it or has failed; never opus) and the lowest effort (OPERATING_RULES, Delegation).

Scratch files: use your own subdirectory `<scratchpad>/<your task id>/` (other agents share the scratchpad).

Commits: commit only your own files (`git add <paths>`, never `git add -A`), message ending with the line `Co-Authored-By: Claude <noreply@anthropic.com>`. Other agents work in the same tree at the same time: never revert, reformat or delete files you did not create.

Your final reply to the COORD: at most 150 words: what you produced (paths), line-check / build / test result, gaps you tagged (`[gap: …]` count and kinds), and rulebook problems you hit (one line each, with `file:line`). No file dumps.

## T: Translator (one module)

1. Read `RULEBOOK.md` (the ~330-line core; binding) and the `docs/rulebook/` topic files your brief names (D-050). It is binding; where it is silent, tag `// [gap: …]` and translate as closely as you can.
2. Generate the skeleton: `target/host/debug/line-check scaffold --upstream upstream <upstream .h> <upstream .cc>` (header first; only the files that exist), write it to the target `.rs` path (`LEDGER.csv` column `rs_path`).
3. Translate following §1.2 positions. Do not edit `lib.rs`/`mod.rs`. Do not create stubs for other modules. Name other modules' items as the rulebook says they will be translated (`use crate::<module>::*;` after the `#include` line).
4. Run `target/host/debug/line-check --upstream upstream <your .rs>` until it prints `OK`.
5. You do not need to compile (other modules may not exist yet). But write code you believe compiles.
6. Log every replaced-library use in `DEVIATIONS.md` (§8 format, append only; ids `<module>.NNN`) and every suspected upstream bug in `UPSTREAM_BUGS.md` (§3.2).
7. Commit your `.rs` and your appended log lines.

## TT: Test translator (one test file)

You are not the agent that translated the module under test. Same as T, for a file in `upstream/tests/…`, target `crates/libtransmission/src/tests/<stem>.rs`, using RULEBOOK §9 (gtest shim macros). Read the module(s) under test from `upstream/` (the C++), not from the Rust translation, so a misreading in the Rust does not leak into the test. Call translated functions by the names and signatures the rulebook gives; if the Rust module already exists, its signatures are authoritative.

## B: Build-fix

Make the named modules compile and their tests pass with **minimal** changes. Every change that is not a rulebook mapping is a deviation (`DEVIATIONS.md`, §8 categories `compile`/`test`), with `// [deviation: <id>]` above the changed code. Never touch `//|` or `//@` lines. Never weaken, skip or delete a test or an assertion. Classify each test failure as code translation error, test translation error, or replaced-library difference, and fix it at its source. Forward stubs for not-yet-translated modules follow D-022 (`DECISIONS.md`). Builds and tests run in the dev container: `scripts/dev.sh cargo …` (repo at `/w`).

## R: Reviewer

Read the upstream file and the translation side by side, every line. Check: §1.2 positions, names (§2), design rule (§3), each construct against §4/§5, integer rules (R4.18), `unsafe` has a `SAFETY:` note, every non-rule change has a deviation entry. Do not edit any file. Report: verdict (`sign-off` or `reject`), and a list of findings `file:line — rule — what is wrong` (severity: wrong-behaviour / rule-violation / cosmetic).
