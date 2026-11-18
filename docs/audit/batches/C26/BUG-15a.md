# BUG-15a records (C26-SES)

Code commit 72ed3721, records commit "BUG-15a, BUG-40, BUG-54: records". Fixer note: batches/C26/BUG-15a-fixer-note.md. Decision D-3210.

## Rows
- DEV session.603 (Send bound, SessionPtr, AssertSend captures), session.602 (SESSION-B4 locked pex/peer-port accessors and in-closure checks), web.028 (NW-B3 snapshot, UB-web-002 is_idle lock), daemon.253 (report_status raw speeds on session thread), session_thread.011 (text: + Send).
- UPSTREAM_BUGS: UB-web-002 fixed in audit; NW-B3 fixed in audit.

## Tests
- session_thread compile_fail doctest: FAIL before, ok after. bug15aSetterOffThreadIsAppliedOnSessionThread, bug15aGetterOffThreadTakesSessionLock: FAIL before, ok after. bug15aPollingGetterVersusToggler: ok both (race needs TSan).
- Logs: ci-logs/gr-C26-BUG-15a-{before,after}.log. Full lib: 968 passed, 12 ignored.

## Deferred
- Other settings_ getters stay unlocked off-thread (settings rewrite). libevent lock callbacks keep unlock_raw (conc.rs rewrite).
