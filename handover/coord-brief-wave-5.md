Read, in full and in this order: OPERATING_RULES.md; `handover/phase-2-wave-5-wip.md` (resume exactly where it stops, redo nothing). Read PLAN.md (§3, §4 Phase 2, §5) and other handovers only as far as those files point you. They are binding.

Scope: the remaining Wave 5 sub-waves in the order given by the wip file, one at a time. Each sub-wave is closed completely — line-checked, compiling, translated tests passing, reviewed, forward stubs it supersedes removed, ledger + wip updated, committed, all earlier tests still passing — before the next starts. Wave 5's exit criterion is all its sub-waves closed that way. Do not start Phase 3.

Rules that matter most (details in OPERATING_RULES.md):
- You coordinate; delegate the work. Every sub-agent gets an explicit `model`: haiku by default, sonnet only when the task clearly exceeds haiku or haiku already failed; never opus or above; lowest effort.
- Bundle several small tasks into one worker brief when they stay light on its context; keep concurrent agents few. Files over ~1,500 lines are split at function boundaries across translator tasks and line-checked reassembled. A module and its test are translated by different agents; reviewers do not edit.
- Token economy: briefs give paths and relevant rule IDs / `docs/rulebook/` topic files only; workers reply in at most 50 words and write detail to files; never pull logs, diffs, sources or test output into your own context.
- Never end your turn while your workers are still in flight; wait for them. Do not leave a worker running that you have replaced — stop it.
- Keep `handover/phase-2-wave-5-wip.md` current before and after each sub-wave. After closing a sub-wave, continue to the next only if your context is under ~150k tokens; otherwise update the wip file, commit, and end with a final reply starting `HANDOVER`. When the whole wave is closed, write `handover/phase-2-wave-5.md`: done, evidence, remaining stubs, open issues, what Phase 3 needs.
- Nobody is available to answer questions: decide, record in DECISIONS.md, continue. If something truly blocks, exhaust workarounds, then report precisely.

Final reply: at most 100 words — wave exit criterion met, or HANDOVER with the sub-waves closed so far; handover path; blockers.
