# RW-31f S2 hand-off (worker 100-S2)

State: branch C100-S2, commits on 65c004b6; builds (workspace incl. daemon, difftest), full test 2337/0/12, rw31f 3x85,
fmt/clippy/line-check/devcheck clean. Record: S2-record.md.

Done: the flip (session thread, utils_ev, all import sites, daemon/difftest on evcompat), libevent path of the bridge
deleted (Bridge = Arc<LoopCore>, find/for_base), evthread callbacks and RecursiveMutex raw locks deleted, test import
lines (diff proof), golden adapter flipped and `native` dup removed, review S1-r2 P1 (new test, N-L7 kills it), P2 (run),
P3 (reworded), P5 (asserts in M6), P6 (field deleted with the libevent path). Unsafe production -25 (= addendum).

Open points:
1. HIT of the design 2.6 grep (reported): thread-bound captures in timer closures on the session base (ip_cache.rs:530,
   rpc_server.rs:2138 rc::Weak; peer_io.rs:985/1160, peer_msgs.rs:2651 WeakPtr; rpc_conn SessionWeak asserted Send).
   The session loop SAFETY names them as BUG-95 cases; COORD to rule whether that text is acceptable.
2. Not run: N mutations of T goldens and R1-R15 on the new loop; K10 mutations (sleep_until outside the section,
   wake_pending never cleared) on T6/T9/T11. Next worker: use ci-logs/C100-S1b-mutations.py form.
3. P4/P7 (record text of S1) not edited; P7 is covered by these S2 logs on the rebased base.
4. rustfmt reordered 7 flipped test import lines inside their use blocks (record sec. 2 deviation).

What S3 must know: no source file names tr_libevent_sys any more except crates/tr-libevent-sys itself; the three
Cargo deps (libtransmission, daemon, difftest) are now unused; ev_loop::evcompat is the only libevent-API surface.
S4a: daemon blocks around now-safe new/free calls still there (daemon allows unused_unsafe). S4c: registry removal goes
before `self.work_queue_event_ = None` in session_thread Drop. tr_udp.rs imports `{event_base, EV_READ}` (glob clash).
