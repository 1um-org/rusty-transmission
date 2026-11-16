# Audit WIP (live state)

Brief: `handover/coord-brief-audit.md` (binding). Commit trailer for all commits/worker briefs: `Co-Authored-By: Claude <noreply@anthropic.com>` (OPERATING_RULES).

## Steps
- [x] Brief saved (e63ef6b)
- [ ] STEP 1 inventory -> `docs/audit/inventory.csv`, `docs/audit/tasks.csv`
- [ ] STEP 2 haiku auditors -> `docs/audit/files/**` (brief `docs/audit/auditor-brief.md`)
- [ ] STEP 3 opus reviewers -> `docs/audit/review/<area>.md`
- [ ] STEP 4 consolidation -> `docs/audit/PLAN.md`
- [ ] STEP 5 `handover/owner-handover.md`

## Notes / decisions
- `docs/phase6/shutdown-timing.md` absent at start (2026-11-16).
- Auditor completion is checked by file existence of `outputs` in tasks.csv (no per-task list kept here; see "Step 2 progress").

## Step 2 progress
(see below; updated per wave)

## User ruling (binding)
"No bugs should be kept, we must fix all of them." Appended to the brief; must go verbatim into PLAN.md top rules and owner-handover.md. Reviewers sweep DEVIATIONS.md, UPSTREAM_BUGS.md, DECISIONS.md for knowingly-left bugs; no won't-fix category; not-a-bug only with opus reasoning.
