# C77 rebase round 4 review (C61 85de65ce..84c51860 -> 14f52d22..43786e63)

Verdict: **ACCEPT**. No required fixes.

Reviewer: opus rebase reviewer, read-only (no edits, builds or commits on C61). Record checked: target/wt/C61/docs/audit/batches/C77/rebase4.md, ci-logs/C77-rebase4-testnames.txt, C77-rebase4-build.log.rc (0), C77-rebase4-modtests.log.rc (0).

## 1. range-diff

`git range-diff 85de65ce..84c51860 14f52d22..43786e63`: 64 -> 64 commits, same order, 62 `=` (patch identical).
The 2 `!` are 10 f7e1d670 -> b32e5c7f (RW-31a/b records) and 15 90749240 -> f4721ad4 (RW-25 records). In both, only the
DECISIONS.md context changes: port's newer rows (D-19021, D-8490, D-19022, ...) now come before C61's added rows. The added
`+` lines (D-6710, D-6720, D-6730) are unchanged. 14f52d22 is an ancestor of 43786e63. No commit changed its intent.

DECISIONS.md: 790 (base) + 26 (port) + 8 (C61) = 824 lines on 43786e63 (and on the record head bb2528db, same file).
No port line or old-C61 line is missing (line-set comm, 0 and 0). No line appears that is on neither side. 0 conflict
markers. No duplicate `- D-NNN` number. A `git merge-file` of base/port/C61 that I ran myself gives the same output as
43786e63, apart from the 3 conflict-marker lines (port's block first, then C61's).

## 2. No code file changed on both sides; C61 files = port + C61 hunks

I compared blob hashes for every path across 85de65ce (base), 14f52d22 (port), 84c51860 / 8eb6f6d2 (old C61 head / old
code head) and 43786e63 / fba1b779 (rebased head / code head):
- Files changed on both sides: DECISIONS.md, DEVIATIONS.md, LEDGER.csv, UPSTREAM_BUGS.md, docs/audit/PLAN-units-rewrites.md.
  All are records; none is code.
- Every other path on 43786e63 is byte-identical to the expected side (port's blob if only port changed it, C61's blob
  if only C61 changed it, base otherwise): 0 mismatches. The same holds for fba1b779 against 8eb6f6d2: 0 mismatches.
  `git diff fba1b779 43786e63` touches no code.
- A 3-way `git merge-file` of DEVIATIONS.md, LEDGER.csv, UPSTREAM_BUGS.md and PLAN-units-rewrites.md merges cleanly
  (rc 0) and is identical to 43786e63.
- Code files port changed since 85de65ce: announcer.rs, announcer_udp.rs, log.rs, peer_mgr.rs, port_forwarding_natpmp.rs,
  rpcimpl.rs, utils.rs, tests/mod.rs and new or changed tests. C61 touches none of these.
- session.rs: C61 only (port unchanged), so it is C61's blob. rpc_server.rs: C61 only, C61's blob. peer_io.rs: changed
  by neither side. Cargo files (Cargo.lock, crates/libtransmission/Cargo.toml, vendor/mio and vendor/wasi Cargo files):
  C61 only, C61's blobs; port changed no Cargo or vendor file.

## 3. Semantic interaction

**B79 UNS-17a mediator vs C61 tr_udp.rs FdWatch**
- C61's `watch_udp_socket` closure captures only the session address (usize). It calls `event_callback`, and that
  reaches the announcer through `(*session).announcer_udp_.as_mut().unwrap().handle_message`. It holds no handle on the
  mediator, so the Rc<RefCell<Box<Mediator>>> (which is !Send) never enters the bridge.
- FdWatch callbacks run from `Bridge::dispatch_ready` on the libevent loop thread, which is the session thread. That is
  the same thread as the old libevent event_callback. They run with no bridge lock held.
- The mediator now lives inside `tr_announcer_udp_impl`: the impl owns it, and each tracker holds an Rc clone. It is
  dropped by `announcer_udp_ = None` in closeImplPart2 (session.rs ~6749). The FdWatch is dropped later, by
  `udp_core_ = None` (~6756). Both steps run synchronously on the session thread, and nothing in between turns the
  event loop (stats save, peer_mgr reset, close_all, tr_utp_close). So no FdWatch callback can fire after the mediator
  is gone.
- That ordering was already the case before C61, with the libevent event, and before B79, when the mediator was a
  session field. FdWatch's Drop also waits for a callback that is running on another thread.
- The mediator's `sendto` goes through `udp_core_.unwrap().sendto`, which is a plain libc sendto. It does not dispatch
  a callback synchronously, so `borrow_mut` cannot re-enter from the read path. The `IntoMediator` impl for
  `&mut tr_session__AnnouncerUdpMediator` keeps session.rs line ~8325 (`create(&mut ...mediator_)`) compiling unchanged.
  The build and clippy rc 0 is in the record.
- No issue.

**A78 peer_mgr.rs vs bridge timers**
- A78 changed only the bodies: swarm event `handle` and `pulse_peer_info(&mut self)` with `Ctx`.
- The timers are still created by `timer_maker.create__2` closures that capture `this_ptr`. No timer API, arming
  pattern or event_base use changed (the diff has no timer, libevent or FdWatch API change).
- The new SAFETY claim ("no other reference to the manager is live in a timer callback; the loop calls it from its own
  frame") still holds under the bridge. Due timers run one after another from the bridge's dispatch frame, with no lock
  held and no &mut to the manager held by the bridge. The bandwidth and peer-info pulses never overlap. peer_info_pulse
  arms no timer, so D-8303 (in-callback arming from now) does not apply.
- No issue.

## 4. No test lost (independent method)

**My own scanner**
- Method: line-start `#[test]` / `#[tokio::test]` / rstest-style attribute followed by `fn name`, path-qualified,
  vendor excluded.
- Counts: base 1800, port 1807 (+7, -0), old C61 1808 (+9, -1), fba1b779 1815 (= 43786e63).
- Missing from fba1b779: 0 of old C61's names. Of port's names, only `crates/daemon/src/daemon.rs::sigfd_is_closed_once`
  is missing under that path; it is present as `crates/daemon/src/daemon_posix.rs::sigfd_is_closed_once`. That is
  C61's RW-25 move, the same as on old C61 (D-8302).
- Names on fba1b779 that are on neither side: 0.

**Separate TEST!/TEST_F!/TEST_P! macro scan (git grep -z, multi-line)**
- Counts: port 760, old C61 768, fba1b779 777.
- Missing vs port: 0. Missing vs old C61: 0. Extras: C61's RW31 timer and rw31a net tests.

The worker's counts (1443 / 1442 / 1468, missing 0) use a different scanner, but the conclusion is the same.

## Required fixes

None.
