# BUG-54 fixer note (C26-SES)

## Finding: a defect (shared with upstream), fixed as a deliberate deviation
The web 10 s deadline never arrives during `tr_sessionClose`. `tr_web::startShutdown(10 s)` stores `deadline_ = mediator.now() + 10`, and the curl thread kills the running tasks when `mediator.now() >= deadline_`. `tr_session::WebMediator::now()` returns `tr_time()`, a cached counter that only `now_timer_` updates (`on_now_timer`, every 1 s). `closeImplPart1` does `now_timer_ = None` (upstream `session.cc:1437`, `now_timer_.reset()`) before `web_.startShutdown`, so from then on `tr_time()` is frozen: the deadline is in the future forever, the in-flight announce is never killed, `web_.is_idle()` stays false, and `closeImplPart2` waits for the 15 s `tr_sessionClose` deadline. This is why both implementations take the full 15 s with a paused or vanished tracker (shutdown-timing.md section 3 "I did not trace why").

Evidence (temporary diagnostics, removed): `closeImplPart2` printed `queued=0 running=1 deadline=T+9 now=frozen/advancing` for the whole 15 s with `web_idle=false udp_idle=true`; `tr_web` alone (mock mediator with the wall clock) became idle 2.12 s after `startShutdown(2 s)`, so tr_web, announcer_udp and ip_cache are not the cause.

## Fix
`session.rs` `tr_session__WebMediator::now()` returns `shim::time_now()` (wall clock) instead of `tr_time()`. No timeout is changed; only the clock the web deadline is read from. `tr_time()` stays for everything else.

## Tests (logs ci-logs/gr-C26-BUG-54-{before,after}.log)
- `SessionTest_bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker` (in-process case (d): a magnet torrent whose tracker accepts the connection and stays silent): before FAIL, `tr_sessionClose` took 15.55 s; after PASS, 10.05 s. No Docker needed.
- `bug54_web_deadline_releases_is_idle_with_a_silent_tracker` (tr_web alone, wall-clock mediator): ok before and after (pins that tr_web itself is correct).

## Suggested records
- DEV: session.601 (WebMediator::now uses the wall clock) with `[deviation: session.601]` on the changed line; the comment there has no tag yet (no row was written, per task).
- UPSTREAM_BUGS: new row (web.cc/session.cc: `tr_time()` frozen after `now_timer_.reset()`, web deadline never reached; kind logic; fixed in audit by BUG-54).
- docs/phase6/shutdown-timing.md section 3 sentence "I did not trace why" can cite this note. The "same on both sides" conclusion still holds (upstream has the defect too); the Rust daemon now exits at about 10 s (plus RPC-close delay) instead of 15 s with an unreachable tracker. The case-(d) Docker repro is left to the COORD gate.

## Unsafe counts
session.rs 328 (start of unit) -> 326 (no change in this unit; the 15a commit is the one that moved it). No other file touched in code.
