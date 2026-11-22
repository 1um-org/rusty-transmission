# worker-107-C102 handover (opus fixer, COORD 107, cell A106)

State: done. Branch A106-C102 from d0e7acab (worktree target/wt/A106-C102 kept; its target/ build dir deleted).

## Commits (in order)
- 93228b4c BUG-101 tests (bug101_constructor_returns_the_raw_session_pointer; base-fail log)
- 61725e86 BUG-101 fix, DEV session.619 (production unsafe -1)
- aafd1038 BUG-102 tests T3-T5 + hook H1 (`session::close_hooks`, cfg(test) only); base: T3 fails, T4 UAF under ASan, T5 passes
- dd74974a BUG-102 fix, DEV session.621, UB-session-554, BUG-102-note.md (production unsafe +2)
- 5c001c76 F-102a test (fails on the BUG-102 head: torrent added after closeImplPart1)
- 1d902897 F-102a fix (tr_torrentNew null once is_closing_), DEV session.622, UB-torrent-002 (production unsafe +1)
- 3f8230c7 rustfmt (container) of the new test file, formatting only
- last commit: evidence logs (docs/audit/batches/A106/C102-*.log), repeat script c102-repeat.sh, proposed hang row, this file

## Record
docs/audit/batches/A106/BUG-102-note.md: the real byte race (three paths, base lines), the table of every curl-thread
call into session state and what it waits on (OWNER Q1), the lock condition (M5), normal-exit late closures (S1),
normal-path close time (M2), T4/T5 wording and bound reasoning (S2/S3), H1 absence (M3), remaining limit (Q1 (ii)),
F-102a with the upstream comparison (M1/Q3).

## Open / next
- BUG-100 (per-field drop) after RW-19c S4: its DEV row (session.618 in the design; COORD allocates), the
  `# Safety` text of tr_sessionClose, the post-drain SAFETY wording of its drop block (BUG-102 already rewrote the
  current `Box::from_raw` SAFETY line), and its T2 may reuse H1.
- Remaining limit (not closed): session-thread work that a late client callback queues behind the close promise can
  run during the member drops (contract excludes it; upstream same).
- devcheck full run: 23 findings, all `timer.002` orphan tags (BUG-95's DEV row not yet written); same 23 on base.
- Model cases ctor_* / late_*: written, not run (no Miri run in this task).
- Hang-loop row proposed in C102-hang-row.txt (OWNER adds).

## Gotchas
- BUG-95 locked-lines patch: apply for builds, `git apply -R` before every commit (done each time).
- asan.sh appends to the tracked ci-logs/asan-p4.log and keeps failures under ci-logs/: restore with
  `git checkout -- ci-logs/asan-p4.log` and move the kept file out before committing.
- Slips: two `for` loops on the host to print grep results of logs (no waiting, no process control).
