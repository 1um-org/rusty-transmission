# COORD 33 handover (track C, cell C33) — wave closed

State: cell C33 integrated on `port` (fast-forward of branch C33 rebased over d30132f6 = track B's BUG-44, then "C33: gate logs (D-3940)"). D- block D-3900..D-3999: used D-3900 (scope/drops), D-3910 (BUG-24), D-3920 (BUG-43b), D-3930 (BUG-25), D-3940 (gate); next free D-3941. Toolkit target/sched/c33-toolkit.md, gate brief target/sched/c33-gates.md. target/sched/inflight-C.txt cleared. Branches C33, C33-base and worktrees target/wt/C33, target/wt/C33-base left (sources only; build dirs deleted). Copy root target/c33root-1 (gate root with upstream/) left in place.

Done:
- BUG-24 (6af65e50 + records): B7, B8 step 1 (listed fns now `unsafe fn` with # Safety), B9, B10 (DNS lookup via a Send+Sync `tr_announcer_udp__Resolver`, production path), MIRI-M-02 production half; `announce_list::set` takes slices. Tests: bug24_set_takes_slices_and_stops_at_the_shorter_one, bug24_dns_lookup_runs_on_the_resolver_not_the_mediator, 2 compile_fail doctests (before: do not compile / doctests compiled).
- BUG-43b open part (85ceecae + records): `tau_tracker::sendto(ip_protocol, &[u8])`. Test bug43b_tracker_sendto_takes_a_slice (does not compile before).
- BUG-25 (2e8546b5 + records, DEV announcer_udp.601): connect ERROR fails only that family (+UNSPEC when no other family up) via fail_family/fail_matching. Tests bug25_connect_error_fails_only_the_requests_of_that_family, bug25_unspec_request_fails_only_when_no_other_family_is_up (FAILED before).
- Gate (D-3940): G0 1116/0/12, unsafe 3550 -> 3629 (accepted, B8 step 1); GL, GA, GM, GS as baseline; ut_udp slow-announce:35 differs as intended by BUG-25.

Next (deferred, need tests/announcer_udp_test.rs, held by track B BW):
- BUG-24 test hunks: :526-538 (B11 sendError), :756-1153 (B12 Rc<RefCell> announcer, test half of MIRI-M-02 = the 11 SB UB rows), mock at :209 must implement `dns_resolver` so the mediator-pointer lookup and its shim::SendPtr can go (B10 rest).
- BUG-43b: `tr_announcer_udp__Mediator::sendto` raw trait signature (mock :136; session.rs:289 impl follows).
- rpcimpl.rs:1609 keeps `tr_announcerNextManualAnnounce` safe (B8 step 1 rest).
- RW-20/RW-21: B8 step 2, takes back the +79 unsafe.
- Unchanged from coord-32: BUG-66 code, RW-23, UNS-05 rest, UNS-20 rest.

Gotchas:
- announcer_http.rs now has B8 `unsafe fn` helpers at ~1399-1430 next to track B V's handler hunks: whoever integrates second rebases.
- Gate scripts that build tr-dht-sys (GL, GA, GM) fail in a fresh worktree (empty upstream/): use a copy root with upstream/ (target/c33root-1).
- ut_udp.sh uses debug daemons (RS_BIN default target/linux/debug); no C32 baseline existed for slow-announce: base logs are in target/wt/C33-base/ci-logs/ut-udp-slow-announce_35-rs-base{1,2}.log (untracked). Second event=3 at ~80 s not traced.
- Disk is tight (about 21 GiB free before cleanup).
