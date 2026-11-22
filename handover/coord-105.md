# COORD 105 handover (track A; landed A91, cell A105 = RS-01 pass 1 + RS-04 getters rest + RS-05 rest items 2 and 5; D-11100..D-11101), 2026-11-22

## State
- **A91 LANDED** on `port` dd50723e (code = gated 3d05d338), with handover/coord-102.md.
- **A105 LANDED** on `port` cb88b9ee (code = gated 3a2f1ce3). Records: docs/audit/batches/A105/A105-record.md, GATE.md, RS-01-hits*.{txt,md}, RS-0405-map.md. D-ids used: D-11100 (clippy::needless_return stays a narrow allow, OWNER accepted), D-11101 (cell summary). Next free: D-11102.
- Unsafe on cb88b9ee: 2075 = production 1243 + tests 832 (A91: 1969 = 1142 + 827). +106 = blocks added for `unsafe_op_in_unsafe_fn` inside unsafe fns only (peer_msgs 44, tr_utp 28, port_forwarding 15, peer_mgr 14, rw18_regress 5; shim/slice 2, strings 1 not counted); everything else 0. OWNER accepted under D-685.
- Track A holds no files now.

## Gate (on 3a2f1ce3; every .rc read by the COORD; logs committed under ci-logs/*A105g*)
G0 rc 0, CI PASSED, [a]-[h], 2271/0/12 (+2 new tests); test-names missing 0; full ASan rc 0, 215 groups (213 identical to A91g, 2 new clean); lint-on scratch build 0 hits in A105 lines; GRPC 2944/2701/243 same ids; GS 52/52; GPe byte-identical to A91g; hang loops 60/60 serial + 30/30 parallel. Slips: G0 and the lint build started above load 20 (21.59, 20.50) without the 30-minute wait; workers' no-op loops and one `docker wait` on another worker's container (listed in GATE.md).

## RS-01 pass 2 (after RW-31f lands): files and what each needs
Lint flips to apply (crate roots): docs/audit/batches/A105/RS-01-lintflip.patch (made at e6f81dcc; re-apply by hand if lines moved): tools/gen-mods/gen_mods.py + generated crates/libtransmission/src/lib.rs (drop `allow(unused_must_use)`, drop `static_mut_refs` from the allow (stale: 0 hits), `warn`/`deny(unsafe_op_in_unsafe_fn)`); crates/utils/src/lib.rs and crates/daemon/src/lib.rs (same, plus drop `unused_unsafe` (0 hits) and replace `clippy::all` by `clippy::needless_return` (D-11100); fix `deprecated_cfg_attr`: utils lib.rs 4, daemon lib.rs 2).
Remaining `unsafe_op_in_unsafe_fn` hits at e6f81dcc (re-scan after RW-31f; its code moves these files):
- crates/libtransmission/src/peer_io.rs 112
- crates/libtransmission/src/session.rs 45 (none in the A105 userAgent lines)
- crates/libtransmission/src/session_thread.rs 15
- crates/libtransmission/src/timer_ev.rs 9
- crates/libtransmission/src/tr_dht.rs 4
- crates/libtransmission/src/tests/dht_test.rs 4
- crates/daemon/src/daemon.rs 1, plus clippy 2 needless_borrow, 1 reserve_after_initialization
- any new file of RW-31f (ev_loop.rs etc.): scan it.
`unused_must_use`: 0 sites anywhere (no Result to rule on). Method used in pass 1 (worked): scan with flips in a scratch worktree, one edit worker per file group (no build), opus review of every block, then one integration build with the flips + unit tests. Must-fix patterns found by review: never let a lint block swallow a closure whose body runs later (keep the closure's own `unsafe` + SAFETY); block the scrutinee, not the whole `match`.
- tr_direction (RS-05 item 5) users in pass-2 files need no change (map RS-0405-map.md).

## RS-05 rests still open (B101 status line): items 1 (non-Option subsystems ctor), 3 (RPC callback pair daemon.rs:827), 4 (BoundSocket pair, session.rs driver range).
## Others
- resume_test.rs:956 (`d.0` -> `d as u8`) was a forced call-form change in B103's RS-17 file (OWNER D-647): RS-17 rebases over it if it lands after.
- From A98, still left for the user: target/wt/A98-S8, target/wt/A98-S9 (refused deletes).

## Clean-up done (D-665)
- Worktrees removed: A105-G1..G5, A105-G6a, A105-G6b, A105-scan, A105-gateA, A105-gateB, A105, A91-land, A105-land. No swa containers, volumes or images. Heavy slots heavyA2/heavyA3 and gpe2 released.
- Branches deleted (content on `port`): A91 e6f81dcc, A91-pre a06767b8, A91-R3 582d7bf9, A91-RS02 2bb45dbf, A91-RS04 df7ded59, A91-get 301d66c5, A91-land dd50723e, A105 bb49fa56, A105-G1 fc05bc9d, A105-G2 3fe41b99, A105-G3 953e17ad, A105-G4 cef2cdff, A105-G5 fc51a7a3, A105-G6a a491b004, A105-G6b b12fc06b, A105-land cb88b9ee. Branch A105-ho (this handover) is deleted after it lands.
- Free disk: 72 GiB at the start, 55 GiB before the clean-up, 56 GiB after (other tracks build in parallel).
