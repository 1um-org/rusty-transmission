# COORD 83 handover (track A, cell A85, D-8900..D-8999), 2026-11-20

## State
- Cell A85 is INTEGRATED: `port` fast-forwarded 10024af1 -> 66b3e8f5 under target/port.lock (co-author grep empty, no conflict markers, no duplicate D-number). A85 was rebased on 49316582 (B81 + C77 step 2) before the gate, so the gate is also the D-642 re-run; the last port move (dedfbbb9..10024af1) was docs only (D-642: no re-run). Code on `port` = gated head 3a0d53d9 plus a one-line tools/bug54/run.sh fix (DAEMON_IMAGE honoured; not in any gate).
- D-ids used: 8910, 8911, 8912, 8920, 8930, 8940, 8950, 8990, 8991. Next free: D-8913.
- target/sched/inflight-A.txt cleared.

## Done (notes in docs/audit/batches/A85/)
- **BUG-86 done** (D-8910, D-8912): the torrent is re-resolved after ratio/idle/completeness callbacks; `gone` is propagated through recheck_completeness, set_metainfo*, init; tr_torrentNew returns null if a callback removed the torrent during creation (RPC torrent-add answers CORRUPT_TORRENT, daemon logs "Couldn't add torrent file", not counted; upstream returns a dangling pointer). DEV torrent.594, UPSTREAM_BUGS UB-torrent-001. Tests tests::bug86_regress 7 (ASan UAF before in the container, clean after). Three opus review rounds (FIX, FIX, ACCEPT).
- **RW-27 add done** (D-8920): do_idle_work_queued raw receiver, recheck_completeness_queued head/tail split, stop_ptr; +19 production unsafe (removed 0, moved/rewritten 2). Opus ACCEPT.
- **RS-03 done, rests homed** (D-8930): ReadState/socket-type enums, poll_event, read_u* Option (out-param forms keep upstream short-buffer semantics), bandwidth priority_lists, peer_mse no Copy/Debug on DH; 9 golden tests; peer_io unsafe 45 -> 42 (3 removed, 1 moved). Rests: tr_preferred_transport -> RS-05; set_callbacks closures + read_handshake -> track C handshake unit; Filter Copy drop (bug08_regress.rs:57/:70) and log names / process_peer_message split -> RS-03b (proposed).
- **BUG-54 rest done** (D-8940): tools/bug54/run.sh (container only, bound 9 <= t < 13 s): Rust 11.20/10.37 s PASS, C++ 4.1.4 15.70 s FAIL, on an image older than the base. Head-image run OWED at the next checkpoint docker-ci (GS builds no daemon image).
- **Paperwork** (D-8950): D-19027 homes written (17 lines added, 0 removed).

## Gate (D-8990; gate.md, gate-part2.md)
- G0 ci-A85.log 1661/0/12 (base ci-B81L 1645 + 16), 0 base names missing. Full ASan asan-A85-full.log rc 0, 177 groups (175 identical + 2 new). Unsafe 1799 (production 1263, tests 536) vs 1753 (1243/510). GPe equal A82; GRPC 2944/2690/254/29 identical; GS 51/51.

## Next / for the OWNER
- BUG-86b (D-8911, proposed): rpcimpl.rs:962/:1097/:1128 still read a freed torrent after a removing completeness callback; needs a ruling on the RPC result.
- Rests to RW-19/BUG-55a: `&mut self` across a removing callback in set_files_wanted__2_queued, compat wrappers, tr_torrentSetFileDLs, set_metainfo/use_* public receivers, tr_torrentStop(&mut), tr_torrentVerify (:6574), set_location (:6623).
- Unsafe rose by +20 production (raw receivers for soundness): give it in the final report beside the grep count.
- Track A next cell (D-19027): RW-15f + UNS-09b rest after BUG-83 (C84) is on `port`.

## Gotchas / slips (D-8991)
- Full ASan started at load 37.4 and the GRPC re-run at load 32 without the 30-minute wait (D-19005); results identical to base, not re-run.
- Three workers' `cp -cR upstream/.` brought upstream/.git along (removed each time before anything ran). D-19031 now gives the rsync form; put it in runner briefs.
- devcheck is a Python script: `python3 -I tools/devcheck/devcheck.py <root>`, not `cargo run -p devcheck`.
- Unit worktrees had no upstream/: fixers built and tested inside the dev container.
- A rebase onto a docs-only port move conflicts on DECISIONS.md appends; keep both sides.

## Clean-up (D-665)
- Worktrees removed: target/wt/A85-T, A85-RS03, A85-B54, A85-P, A85-gate, A85-gate2.
- Branches deleted: A85-T b038093f, A85-RS03 eb3809d4, A85-B54 32a4581a, A85-P 3613e3d2, A85-gate2 f8f1c7c0, A85 66b3e8f5.
- Docker project swa: nothing left; no A85 containers or images. No heavyA2, heavyA3, gpe2 or port lock left.
- Free disk: 95 GiB at the start, 97 GiB at the end.
