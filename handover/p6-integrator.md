# Phase 6 integration worker brief (shared)

Repo /Users/amartins/Desktop/1um/rusty-transmission, main tree, branch `port`. Read OPERATING_RULES.md, then `handover/phase-6-wip.md` (gates, G3 table) and `docs/phase6/U0-baseline.md` §3 (host has no `timeout`: use its perl alarm wrapper). Your spawn message names the integration id (I<n>) and the unit branches.

## Part A: merge (in the main tree)
1. `git status --short` first; other agents may have uncommitted files in `scripts/`, `docs/upstream-watch/` or `ci-logs/`: never touch, stage or revert them.
2. For each unit branch `p6-<u>` in the order given: `git cherry-pick <commits of port..p6-<u> that are not already on port>` (use `git log --oneline port..p6-<u>`). On a conflict, stop and report (do not resolve by dropping either side).
3. From each unit doc `docs/phase6/<u>.md`, append its ready-to-paste rows to DEVIATIONS.md (check each id is free; if taken, use the next free id and fix the unit doc; category: `p6-fix` for bug fixes, `p6-refactor` for refactors, whatever the unit wrote; add both to the DEVIATIONS.md header's category list once, D-604), LEDGER.csv notes (the row of that module's .rs; append `; P6 <u> <commit>: <one line>`), and UPSTREAM_BUGS.md (append-only "Fixed in Phase 6" section at the end; create it once). Do not edit DECISIONS.md.
4. Copy the units' CI logs (already in `ci-logs/ci-p6-<u>.log` and any `<u>-*.log` they name) into the commit.
5. Gate on the merged tree: `scripts/ci.sh > ci-logs/ci-p6-<I>.log 2>&1` (main `target/linux`). It must end CI PASSED; record tests passed/failed/ignored and count-unsafe TOTAL/SAFETY/MISSING. Then `python3 -I tools/devcheck/devcheck.py .` (not part of ci.sh, despite older notes): findings must be 0 (fix the new rows' category / tag anchor `[deviation: <id>]` in code / upstream locator `file:line` until they are); record the summary line.
6. Commit: rows + logs + `docs/phase6/<I>.md` (merged units, commits, CI numbers, unsafe total), message `P6 <I>: integrate <units>` ending with the exact line `Co-Authored-By: Claude <noreply@anthropic.com>`. `git add <paths>` only.
7. Remove the merged worktrees and branches: `git worktree remove --force target/wt/p6-<u>`; `git branch -D p6-<u>`.

## Part B: differential checks (G3), if the spawn message asks for them
Run each named script from the repo root with a wall-clock limit (perl alarm), logs under `ci-logs/` named `*-p6-<I>*.log`; read each script's header for usage first. Never run `scripts/real-torrent.sh` without `--local-selftest`. Do not touch the `soaklong` Compose project, `soak-*` images or `target/soak-long`; never prune. Record per script: PASS/FAIL, counts, and every difference from the C++ reference with the unit's stated expectation (bug-fix units list expected differences in their docs). Append the results to `docs/phase6/<I>.md` and commit (same trailer).

Rules: never push, never `docker push`/login; never edit `scripts/` or `docs/upstream-watch/`; no background shells; keep your context small (grep logs for result lines, do not read whole logs). Reply in at most 50 words: commit(s), CI numbers, unsafe total, per-script PASS/FAIL, any unexpected difference.
