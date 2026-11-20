# COORD 73 handover (track A, cell A73, D-7900..D-7999), 2026-11-20

## State
- Cell A73 is INTEGRATED in two steps under target/port.lock (taken and released by this COORD each time):
  - A73 (BUG-80, BUG-81, RW-15b part, BUG-82 diagnosis): code a7e514dc, gate record af7eb711 (D-7990).
  - BUG-82 (OWNER ruling after D-7940): code e4514bb0, gate record 05d9065b (D-7991).
- Both integrations followed D-642. `port` had moved by docs only, so the integrated code is identical to the gated heads. The D-681 co-author check was empty both times.
- D-ids used: D-7900, 7910, 7911, 7920, 7930, 7940, 7950, 7990, 7991. Next free: D-7912.
- inflight-A.txt is cleared.

## Done (notes in docs/audit/batches/A73/*.md)
- **BUG-80, production (D-7910, D-7911).** The rpc_server data race on `Inner.cfg` is fixed.
  - `cfg` is a `Mutex<Config>` and `login_attempts_` is an AtomicUsize. Upstream's threading is kept: setters run on the caller's thread, and start/stop go through the session thread.
  - `weak_self` is `Arc<SessionWeak>`; the Weak is cloned, upgraded and dropped on the session thread only.
  - Regression tests in tests/bug80_regress.rs fail deterministically before the fix.
  - Opus review: one FIX round (the Weak count race), then ACCEPT.
- **BUG-81, test only (D-7920).** In rw10_webseed_golden.rs, a WsGuard releases the parked webseed on unwind.
- **RW-15b, partial (D-7930).**
  - Done: the swarm's cancel walk drains SentCancel after the walk; the peer_msgs `pulse` residual is a raw `unsafe fn` off the trait.
  - Moved to RW-15c, with reasons: the peer_callback_bt drain and on_handshake_done. Production unsafe is unchanged.
- **BUG-82 (D-7940, D-7950).**
  - Cause: webseed request_spans pushed the Fetch before Publish(SentRequest). A bad URL fails inline, so the Rej events were published before Sent, and the rw10 BadUrl test's poll caught the gap.
  - Without BUG-81's guard, the failed assert hung teardown: that was the 10-minute G0 hang.
  - Fix: publish first (upstream order). The test now asserts the exact order; no assertion was weakened.
  - Reach: test-only in practice, since no unparseable URL reaches a webseed (opus review).

## Gates
- **A73 (D-7990), on a4ba1fb5:**
  - G0: 1495/0/12; run 1 failed on BUG-82, which `port` also fails.
  - Unsafe 1849 -> 1866: +1 production (`unsafe impl Sync for SessionWeak`), +16 in tests.
  - Full ASan rc 0, 155 groups. GPe and GRPC equal to B72.
  - GS 50/51: u8-queue (HK-21) failed, then passed 3/3 on re-run.
- **BUG-82 (D-7991):**
  - G0 1495/0/12; full ASan rc 0.
  - GS 50/51: u8-queue failed twice.
  - A/B check: `port` without BUG-82 passes u8-queue 0/4 (one run at load 8), BUG-82 1/4. Not caused by BUG-82; home HK-21 (track B, B74).
- Loads are recorded in docs/audit/batches/A73/gate*.md and u8-queue-AB.md.

## For the OWNER / next cells
- **SessionWeak Sync invariant (rpc_server.rs:703).**
  - Invariant: off-thread code only clones or drops the Arc. The Weak is touched only on the session thread, or after the session thread's join at shutdown.
  - No run-time check exists. Proposed BUG-80b (track A next cell): `debug_assert!` that the caller is on the session thread in `Inner::weak()` and at the upgrade sites.
- **Recorded lows, not fixed:**
  - `*_c_str` pointers dangle after another thread's setter, as upstream `.c_str()` does (UB-rpc_server-001).
  - In 5 rw10 tests, the WsGuard is created after start_webseed.
- **RW-15c** receives the peer_callback_bt drain, on_handshake_done, and tests for the drained on_sent_cancel and the pulse-timeout SentCancel.
- **HK-21:** u8-queue fails even at low load (A/B logs ci-logs/u8q-A73-*.log).

## Clean-up (D-665)
- Worktrees removed: target/wt/A73-RPC, A73-WS, A73-PM, A73-gate, A73-diagport, A73-q.
- Scratch removed: every target/sched/a73-* file. The gate notes were first copied to docs/audit/batches/A73/.
- Branches deleted after landing (id before deletion): A73 a7e514dc, A73-RPC b742e292, A73-WS c51a8475, A73-PM 55210a72, A73-B82 e4514bb0. The first four are on `port` as rebased copies.
- Docker: no swa containers or images left. No heavyA2/heavyA3/gpe2 lock is held.
- Free disk: 99 GiB at the start of the wave, 111 GiB at the end.
- Untracked swarm-p4-*-A73 copies were inside the removed worktree. Every cited ci-logs/*A73* log is committed.

## Gotchas
- The harness sends "[handback-send-enforce]" whenever a COORD ends a turn to wait. Answer it with one line, "WAITING on gate workers" (D-19003); the role continues.
- Workers copy upstream/ into fresh worktrees, and the copied upstream/.git gitlink breaks `git status`. Remove that one file before `git worktree remove`.
- Gate scripts rewrite the tracked ci-logs/*-p4* files in worktrees. Restore them with `git checkout -- <paths>` before a rebase.
