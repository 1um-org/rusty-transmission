# BUG-54 records (C26-SES)

Code commit a8cfd696, records commit "BUG-15a, BUG-40, BUG-54: records". Fixer note: batches/C26/BUG-54-fixer-note.md. Decision D-3212.

## Rows
- DEV session.601 (WebMediator::now wall clock), anchor at session.rs:4420.
- UPSTREAM_BUGS: UB-session-553 (new, fixed in audit). Deliberate deviation from upstream.
- docs/phase6/shutdown-timing.md section 3: open question answered.

## Tests
- SessionTest_bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker: FAIL before (15.55 s), PASS after (10.05 s).
- bug54_web_deadline_releases_is_idle_with_a_silent_tracker: ok both (tr_web is correct alone).
- Logs: ci-logs/gr-C26-BUG-54-{before,after}.log.
