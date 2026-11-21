# RW-31e code review 2 (opus reviewer, C87)

Input: fix commit faa8eb84 on C87 (worktree target/wt/C87-D) against `RW-31e-code-review-1.md` (REJECT, change 1 + notes 1-5) and `RW-31e-xthread-review-1.md` (ACCEPT, notes 1-4). I wrote none of the code. Read: `git show faa8eb84` (7 files), crates/daemon/tests/rw31e_daemon.rs at faa8eb84, crates/libtransmission/src/{torrent.rs:4787-4805, session.rs:2825, serializer.rs:516, verify.rs:624}, ci-logs `gr-C87-RW-31e-before.log` and `gr-C87-RW-31e-after.log`, RULEBOOK-OPS.md. Line numbers: faa8eb84.

## Verdict: ACCEPT

No required changes.

## Required change 1 (test (c) phase 2 never sampled the verify thread): met in substance
- **Verify really runs.** crates/daemon/tests/rw31e_daemon.rs:372-400 rewrites the settings.json that phase 1 saved, replacing `"torrent-added-verify-mode": "fast"` with `"full"` (or inserting the key if it is missing). It panics if the value is anything else, so a silent no-op is not possible. `"full"` maps to `TR_VERIFY_ADDED_FULL` (serializer.rs:516). `shouldFullyVerifyAddedTorrents()` compares against it (session.rs:2825), and the add path then calls `tr_torrentVerify` even for a new seed (torrent.rs:4797, upstream torrent.cc:876-885).
- **Sampled and asserted.** The loop ends only when `max_tasks > baseline` and 2 s have passed since `.added` (:443). Otherwise it fails at 60 s with a message that names the cause (:446-451). `assert!(max_tasks > baseline)` follows at :455. That assert is redundant after the loop but harmless.
- **The extra task is the verify thread.** Library threads are unnamed (they inherit `transmission-da`), so the test cannot tell them apart by name. The differential evidence settles it. The before-log, variant (2), runs the same test and unit code with only the settings write disabled: baseline 4, max 4, and it fails at :445 with "the verify thread was never sampled". The after-log reports baseline 4, max 5. The only spawn on the full-verify path is verify.rs:624.
- **Masks are checked on every non-main task except tr-signals.** `check_masks` runs on every sample (:438). It asserts that main blocks HUP/INT/TERM, that exactly one `tr-signals` task blocks none of them, and that every other task, main included, blocks all three (:306-335, loop :327). The verify thread was therefore checked in at least one sample.
- **Fails before for the right reason.** (1) The pre-change daemon code fails in phase 1: "expected exactly one tr-signals task", with 3 tasks all blocking 0x4003 (before-log). This is the property the test exists for. (2) The unit code with the old phase-2 setup fails the new check (see above). Both are correct reasons.
- **Comment corrected.** :338-342 now states the new-seed rule and the "full" setting, with no "best effort" claim.
- **Re-run after the final rustfmt break.** The committed after-log run came before the last rustfmt line break. I re-ran `scripts/dev.sh cargo test -p daemon --test rw31e_daemon -- --nocapture` in the Linux dev container on the faa8eb84 test file, and it passed: 5 passed, 0 failed, phase 2 "145 samples, tasks baseline 4, max 5". Caveat: the worktree then held another worker's uncommitted edit to crates/daemon/src/daemon.rs (a `SessionRef::close` helper replacing two inline `tr_sessionClose` calls). I did not touch it. It is a behaviour-neutral refactor and does not affect the test file. The committed after-log (150 samples, max 5) remains the evidence for faa8eb84 itself.

## No production line changed beyond comments
- crates/daemon/src/daemon.rs changes only comments: the header at :5, the Box comment at :932 and the test comment at :982.
- crates/daemon/src/daemon_posix.rs changes only comments: `Box::into_raw` becomes `Box::leak` at :79, :91, :123 and :145.
- No line counts changed in src, so the DEV anchors in src are unaffected. The only remaining `Box::into_raw` (daemon.rs:1026) is the test's own `send_addr`, which is correct.

## Minor notes from review 1 and the xthread review
- Code review 1:
  - Note 1 done: DEV daemon_posix.003 102 → 110, and the tag is at daemon_posix.rs:110.
  - Note 2 done.
  - Note 3 done: all four `into_raw` wordings now say `Box::leak`.
  - Note 4 is the COORD's records (D-625). The fixer note lists them; they are not the fixer's to do.
  - Note 5 is moot: the src edits are comments only, so the sigparity log need not be re-run. The fixer note says so.
- Xthread review:
  - Note 1 done: daemon.rs:5, :932 and :982.
  - Notes 2-4 are recorded in the fixer note under "Left for later": the RW-31f brief line, the full-ASan LSan evidence, and the RW-31d join condition. That matches their non-blocking status.

## Nothing else changed
The commit touches exactly these files:
- DEVIATIONS.md (one anchor)
- the two ci-logs (appended only)
- daemon.rs and daemon_posix.rs (comments)
- rw31e_daemon.rs (test (c) only)
- RW-31e-fixer-note.md

No other test, Cargo or vendor file is touched, and no test is removed.

## Notes (not required)
1. The eprintln at rw31e_daemon.rs:453 and the comment at :342 call the extra task "the verify thread". The attribution rests on the variant (2) differential, not on a name check. That is acceptable, because verify.rs:624 is the only thread the full-verify path adds.
2. The worktree holds uncommitted edits to crates/daemon/src/daemon.rs from another worker (see above). The COORD should make sure they land as their own unit commit or are removed before the gate.
