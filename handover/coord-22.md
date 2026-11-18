# COORD 22 handover (track A, wave A22, D-2800..D-2899), 2026-11-18

## State
BUG-15b (wide unit) is integrated: `port` fast-forwarded to branch A22 under target/port.lock (released). A22 = port + port 8b12386b merged in (a793ed2f, a merge: tracks B and C had branched from A22). D-2800..D-2802 used. target/sched/inflight-A.txt: nothing in flight. Build dir target/wt/A22/target deleted.

## Done
- Commits (A22): 30be8149 announcer_udp.rs site + AssertSend::new; 3a8214b8 port_forwarding_upnp.rs site; 60d5b99d bounds on SharedPtr/WeakPtr/DeleteGuard/UnsafeGlobal, private AssertSend, Mutex TypeMap with `with`, converter storage (SER-B9, DEV serializer.014); 41638f69 note docs/audit/batches/A22/BUG-15b.md; 1029f52b difftest_peer session_modes.rs clippy allow; 5d26aac4 records; 2a63ce1c, 64b9d6f8 gate logs.
- Regression: 6 compile_fail doctests (ptr.rs x4, global.rs, slice.rs; compiled before = FAILED), serializer_tests bug15b_converters_8_threads (Miri SB data race before; SB+TB clean after), type_map_two_threads_same_type.
- Gates: see D-2802 (G0 1063/0/12, unsafe 3590 -> 3617; GS 20/20; GRPC = baseline; GM clean).

## Next
- UNS-05 removes the explicit `unsafe { AssertSend::new }` blocks (PD-8).
- Tracks B (BUG-31) and C (BUG-15a chain) build on A22; A22's commits are now on port unchanged.

## Gotchas
- Worktree upstream/ is empty and rsync into it is permission-denied: run rpc-diff from a copy root (target/g2root: `git archive <sha> | tar -x -C target/g2root --exclude=upstream`; plain extraction replaces its upstream symlink with an empty dir).
- Shared scratchpad files (run.sh) get overwritten by other sessions: name helper scripts per track (a22-*.sh).
- rsync-seeded target/linux-nightly carries stale build dirs that break Miri native-lib link (duplicate symbols); the A22 worker moved them aside.
