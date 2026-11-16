# Phase 6 code-unit worker brief (shared)

You are a Phase 6 worker on the Rusty Transmission port (faithful 1:1 Rust port of Transmission 4.1.4; Phase 6 now improves it into safer Rust one module at a time). Read OPERATING_RULES.md, then the "Worker toolkit" section of `handover/phase-6-wip.md` and `docs/phase6/U0-baseline.md` (working commands). Your unit, modules and goal are in your spawn message.

## Setup
Create your worktree with the toolkit (`U=<your unit>`): all edits, builds and commits happen in `$WT` on branch `p6-$U`. Do not edit files in the main tree.

## Goal of a refactor unit
Reduce `unsafe` and raw pointers in the named modules with **no behaviour change**:
- replace raw-pointer derefs, `Box::into_raw/from_raw`, raw slices / `*const [u8]` string views, `mem::zeroed` etc. with references, owned values, slices, `Option`, lifetimes, safe std APIs, where this stays local to the module (and its direct callers if trivial);
- FFI calls stay `unsafe` but may move behind a small safe wrapper fn in the same module (one `unsafe` + SAFETY instead of many);
- do not change the public signatures used by other modules unless every caller is updated in the same unit and the change is clearly simpler; do not touch `shim/` unless the spawn message says so;
- every remaining `unsafe` keeps a `// SAFETY:` note directly above.

## Line mapping (G5)
Keep the module's `//@ upstream:` marker and every `// <original line>` comment, in order; change only the Rust lines between them, so line-check still passes. If a change truly cannot keep the mapping, stop and report instead of dropping it (the COORD decides).

## Gates you must meet before committing
- `$RUN bash /w/scripts/ci-inner.sh > $MAIN/ci-logs/ci-p6-$U.log 2>&1` ends with CI PASSED: fmt, clippy -D warnings, all tests (passed >= baseline in `docs/phase6/U0-baseline.md`, 0 failed, ignored not increased), line-check, count-unsafe 0 MISSING.
- No test weakened, ignored, deleted or rewritten to pass. You may add tests.
- Bug-fix units only: a regression test that fails before the fix (show it failing, then passing; note both in your doc).

## Output
`docs/phase6/$U.md` (in the worktree): modules, unsafe count per module before → after (`scripts/count-unsafe.sh /w` output lines), what changed by kind, anything left and why, test numbers, CI log path; plus, if any, the rows the integrator must append to DEVIATIONS.md / LEDGER.csv notes / UPSTREAM_BUGS.md (bug fixes only), as ready-to-paste text. Commit in `$WT` on `p6-$U`: your code + that doc (`git add <paths>`, never `-A`); the CI log goes in the main tree's `ci-logs/` and is not committed by you. Message: `P6 <U>: <summary>` ending with the exact line `Co-Authored-By: Claude <noreply@anthropic.com>`.

## Rules
Scratch files (helper scripts, notes) are shared with other workers: always put your unit id in their names (e.g. `run-$U.sh`).
Never push, never `docker push`/login, never prune or stop Docker resources you did not create (a soak `soaklong` is running); never edit `scripts/` or `docs/upstream-watch/`; no background shells or wait loops; `timeout` on long commands; keep your context small (grep/read only what you need). Leave the worktree in place (the integrator removes it). Reply in at most 50 words: branch, commit hash, unsafe before → after, CI result, blockers.
