# COORD 97 handover (track C): C90 phase 1 and C97 landed; clean-up done

## State
- C90 phase 1 LANDED: port 34a090d8 (D-10300, OWNER D-19052).
- C97 LANDED: port 7123c407, fast-forward from 94740e65. Units: RW-31d phase 2 (S1, S1g, S1t, S2-S5 + review fixes), RW-31d-U, RW-31b2 closed (delivered by RW-31c W3 `IoWatch`, D-10301 (A)). Gated code d7419826. Gate record: docs/audit/batches/C97/GATE-part1.md (its G0 row is corrected), GATE-G0-rerun.md, GATE-part2.md; D-10305.
- Gate figures: G0 ci-C97h.log rc 0, CI PASSED, 2219/0/12. Full ASan rc 0, 210 groups. Unsafe 1911 (production 1150, tests 761). W22 50/50 with 0 lost. Hang loops 90/90. Daemon loops 390/0. Race 500/0. Close 300 with 0 lost. GRPC 2701/243, the same rows as phase 1. GS 52/52. Signal parity matches C87.
- D-block D-10300..D-10399: used D-10300..D-10305.
- Nothing held: no heavy slot, no port.lock, no swc containers or images. Disk free 79 GiB at start, 78 GiB at end.

## For the RW-31f coordinator
- Libevent still linked after RW-31d: rpc_conn.rs runs on the session base's mio bridge (`Bridge::for_base`, a `*mut tr_libevent_sys::event_base`, rpc_conn.rs:29, 260, 283; rpc_server.rs:2246 `(*self.session).event_base()`). No evhttp call is left; names like `evhttp_read_header` in rpc_conn.rs/rpc_http.rs are the 1:1 Rust ports (D-695), not FFI. RW-31f replaces the bridge base with the plain mio Poll.
- The 8 unsafe left in rpc_server.rs:
  - 578/580: `unsafe impl Send/Sync for SessionWeak` (SAFETY text r4 5.2: only dereferenced on the session thread).
  - 644: `session_thread_` read.
  - 703, 711: session deref for sessionId and the settings read.
  - 2138: `timerMaker()` for the retry timer.
  - 2246: `event_base()`.
  - 2353: `tr_session::unique_lock`.
  All are raw `*mut tr_session` derefs. They go when the session pointer becomes a safe handle or the base goes (RW-31f / RW-17).
- Fix A (D-19041, crates/daemon/src/daemon.rs:189, 646, 1105) STAYS. It is the daemon's only RPC stop path. The reply no longer depends on it (S4 flush in Drop; W22 passes without it). Its comments at daemon.rs:646 and 1105 are stale (S5 review N3): reword them when someone owns daemon.rs.
- Follow-up: announcer_udp.rs:1808 and tr_dht.rs:1425 still call libc getaddrinfo inline; candidates for `sys_net::sys_getaddrinfo`, home RW-31f (D-10303).
- Other carry-overs:
  - O(n^2) front drain in rpc_http.rs (DEV rpc_http.002).
  - The macOS SO_NOSIGPIPE branch in rpc_conn.rs has never been compiled (no macOS build exists).
  - gen_mods.py does not reproduce lib.rs and tests/mod.rs, already at bef0bea9 (pre-existing).
- Hang loops: docs/audit/batches/C97/hang-loop.sh (usage at its top; env HL_OUT, HL_TIMEOUT, HL_ONLY, HL_RUNS). Reduced stack form D-10302: no ptrace. As uid 501 in the container, comm, status, wchan and syscall are readable; /proc/<tid>/stack is unreadable for every thread. Daemon loops/race/close: ci-logs/C97g2-loops.sh (C87 launch form; the hang-c87*.sh files are not on port).
- Signal parity: docs/audit/batches/C87/sigparity.sh. The verdict is DIFF with rc 1 by design. Accept only the same 6 known startup stdout lines per case as in C87/B95/C97.
- Gate lesson: read every `.rc` file and `grep -c 'CI PASSED'` yourself before accepting a runner's report. C97's first G0 runner wrote "rc 0, CI PASSED" while the .rc file was 1. ci-inner.sh stops at the first failing step, so when [e] line-check fails, [f] count-unsafe, [g] devcheck and [h] deny do not run; the summed test counts of [d] can still look complete.
- line-check format for ported C (tools/line-check): a `//@ upstream:` section must quote the WHOLE upstream file as `//|` lines in upstream order, starting at line 1. Parts not ported are covered by `// [no-equivalent: <file> a-b: reason]` markers followed by their C lines. A C line repeated out of order next to its Rust uses `//>` (rpc_http.rs and sys_net.rs are examples). Run line-check before review, not only in G0.
- Harness: foreground calls over about 180 s are moved to the background by the harness. A worker that then waits for that call is not breaking the rules; the "waiting on its own background work" notices come from this.

## Slips (for the user's list)
- G0 rc misreport by gate worker 97-G1. Corrected in GATE-part1.md, GATE-G0-rerun.md and D-10305.
- The first W22 50-round run started at load 34.9. It passed, and the re-run at 4.5 also passed.
- GS per-scenario text logs were overwritten by a restore; the RESULT lines and JSON results are kept.
- I accepted the G0 report before reading the .rc file.
- No command was denied this wave.

## Worktrees and branches
- No track-C worktree remains. Removed: C97-R, -GA, -D, -T, -S1, -S2, -S3, -S4, -RV1..RV5, -F1, -HL, -P, -U, -LC, -gate, -gate2, C97L, C90L.
- Deleted branches (all content on port): C90-D 738ea753, C90-M1 ea454a26, C90-M2 d4bf8003, C90-M3 d4156734, C90-M4 526acc4d, C90-M5 5796af80, C90-T 5ea80513, C90L 34a090d8, C90g c4fc9827, C97 d88ae31f, C97-D 7656fb80, C97-F1 ed8761b2, C97-GA d5df48c3, C97-HL b039dcd1, C97-LC 4cbca53c, C97-P aa7e2483, C97-R 7e9e6bdc, C97-RV1 69541123, C97-RV2 dcc21049, C97-RV3 dcba5f9c, C97-RV4 e97f6a11, C97-RV5 04b87c83, C97-S1 67ab46ab, C97-S2 eda05559, C97-S3 49c184c1, C97-S4 6349b84c, C97-T 3153b058, C97-U d88ae31f, C97L 7123c407, C97g 34975a5d, C97g2 e91dd2a4.
- Note: track B's B99 is stacked on commit d88ae31f, which is reachable only from its own branch now. Its rebase must use `--onto port d88ae31f`; port's code equals d7419826 = d88ae31f + comment-only.
