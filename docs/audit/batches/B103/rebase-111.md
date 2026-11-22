# B103 rebase onto C100-F (worker 111-R1)

`git rebase --onto 4d2fb2ff 15212a09` of B103-int (f69c271f), 28 commits, branch B103-r111.

## Conflicts: 1
1. docs/audit/PLAN-units-hk.md, commit d1e57127 (HK-36), one hunk after HK-37's entry: both sides appended new sections at the same place (C100: HK-38, HK-42, HK-41, HK-43, HK-44; B103: HK-35, HK-36). Resolution: keep both, C100 sections first, B103 sections after, blank line between; no text changed. Why: plain append/append, no content overlaps.

## Other checks
- No conflict in docs/audit/miri-allow.txt, docs/audit/miri-known.md, any test body, rw31d_*/rw31f_* migrated file, or in scripts/miri.sh: B103's HK-37 edits to miri.sh (leak class, leak check before the clean mark) applied cleanly. B103 never changed miri-allow.txt or miri-known.md (the M-02/M-03 rows are C100's), so there were no allow-row removals to re-apply.
- Diffstat of the rebased head vs 4d2fb2ff over crates/, scripts/ equals the diffstat of f69c271f vs 15212a09 (21 files, 540 insertions, 309 deletions): the rebase carried exactly B103's own changes.
- New commit "HK-37: miri.sh failing row points to the full per-test output": run_one's failing-class branch appends the whole per-test file (`cat "$f"`) plus its path in the header line; self-test scripts/tests/miri-failing-row-selftest.sh (runs miri.sh's real case line on a 121-line fixture whose assertion is line 121): new miri.sh PASS; 4d2fb2ff's miri.sh FAIL (log has 81 lines, assertion missing).
