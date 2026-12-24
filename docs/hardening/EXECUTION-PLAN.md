> **Historical document — do not follow.** This hardening execution plan predates the current workspace rules and contains obsolete checkout paths and prohibited delegation/provider CLI instructions (`rusty-agent`, `claude -p`). For current delegation, worktree, and Rust verification rules, follow workspace `AGENTS.md` and `rust/VERIFY.md` (use Farol `spawn` only; never call provider CLIs or `rusty-agent`).

# Hardening Execution Plan (Speed + Token-Minimal)

Refs: `docs/hardening/FINDINGS.md`, `docs/hardening/WAVES.md`.

## 0. Immediate Transition
- Do NOT wait for in-flight `W9-C1` tests/bench/fuzzers on `rusty-rewrite-impl`; stop/abort them and begin `H1` immediately (`H4` runs `T3` once at the end).
- Check `git status` in `/Users/amartins/Desktop/1um/target/wt/rusty-rewrite-impl`; commit or stash clean `bench_*.rs` changes if worth keeping, otherwise start `H1` cleanly.

## 1. Model & Role Split (Cheapest Reliable First)
- **OWNER (main)**: Brain only. Spawns 1 `Wave Integrator` (`flash`) + 1 `PREP-COORD` (`flash`) per wave. Never reads source or runs builds/tests.
- **Code-Gen Workers (parallel: 7 in H1, 5 in H2-B, 4 in H3)**:
  - Run `claude` (`sonnet`, effort `low`, `--permission-mode acceptEdits`; `haiku` for trivial 1-2 file tasks) via `rusty-agent` (using `"worker":"claude","tier":"sonnet"` or explicit `claude -p --model sonnet --effort low`) in isolated git worktrees.
  - Escalation ladder on failure: retry once `sonnet` `low` with exact compiler/test error -> `sonnet` `medium` -> `opus` `medium`.
- **Zero-Trust Diff Reviewers (`flash` subagents, run as each worker completes)**:
  - Read ONLY `git diff <base>..<branch>`. Verify: assigned `F-xx` fixed, `<= 300L` per `.rs`, `#![forbid(unsafe_code)]`, 0 panics/indexing, `rules_dag.rs` compliance, 0 `Arc`/`Mutex` outside `ENG_T`, 0 trailers. Output `<= 5` lines.

## 2. Build & Test Acceleration
- **Worker scope**: Workers NEVER run `xtask`, workspace `clippy`, full `cargo test`, or Docker. They run ONLY `CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo check -p <pkg> --locked --offline` + the exact targeted unit tests in `WAVES.md`.
- **Warm target cache**: Reuse 2-3 persistent `CARGO_TARGET_DIR` slot directories across parallel worktrees; never `cargo clean` between waves (clean only at `H4` exit).
- **Batched wave gates**: Run `fmt`, workspace `clippy -D warnings`, `xtask check`, `xtask check-dag` (with 1 batched `tree-*.md` + `task-dag.json` update), and workspace `--lib` tests **ONCE per wave** on integration.
- **Single expensive gate**: Run `T2`, `image`, `sbom`, and `T3` (`13x1M` libFuzzers 4-way parallel + `7`-run `bench`) **ONCE total** in `H4`.

## 3. Lookahead Pipelining (Zero Idle Gaps)
- While `H1` workers execute -> `PREP-COORD` (`flash`) prepares exact `H2-A` & `H2-B1..B5` dispatch specs (paths + `F-xx` IDs + exact symbols + 1 test cmd).
- While `H2-B` workers execute -> `PREP-COORD` (`flash`) prepares `H3-1..H3-4` test specs.
- While `H2` final gate runs (after `H2` commits are cherry-picked to `rusty-rewrite-impl`) -> launch `H3-1..H3-4` in parallel against that pushed/local integration SHA.

## 4. Token-Minimization Rules
- Worker prompts carry ONLY: worktree/base SHA, owned paths, `F-xx` IDs + 1-line fix spec, and 1 acceptance command. Zero audit prose or discovery narrative.
- Enforce `<= 5`-line `STATUS / CHANGES / EVIDENCE / BLOCKERS / NEXT` replies from all workers, reviewers, and COORDs.
- Keep `<= 300L` per `.rs` strictly; split test files into `_a`/`_b` (`<= 300L`) so `xtask/src/rules_lines.rs` needs 0 edits. Hard anti-golfing (D-7): accept any clean `<= 300L` file immediately.

## 5. Non-Goals (YAGNI — Do NOT Implement)
- No `rt-multi-thread`, no 50k simultaneous peer sockets, no dropping `info.pieces` while seeding, no editing `rewrite-plan/` spec prose (only `tree-*.md` + `task-dag.json` file manifests at wave close).
