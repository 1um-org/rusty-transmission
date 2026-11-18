# COORD 18 handover (track C, cell C18) — wave closed

State: cell C18 integrated on `port` by fast-forward 4b7dc3da -> branch C18T (under the port lock). D- block D-2400..D-2499: used D-2400..D-2405 (next free D-2406). Unit docs docs/audit/batches/C18/*.md. Toolkit target/sched/c18-toolkit.md; gate scripts target/sched/c18-*.sh, c18t-*.sh. target/sched/inflight-C.txt cleared.

Done (each unit its own commits + records on C18T):
- BUG-08 (D-2401): slice APIs (MSE filter, tr_arc4 rejects empty key, peer_io write_bytes/read_bytes/drain, pad, request_blocks, utp_init unsafe fn); difftest-peer/session_modes call sites. Fix-up: RC4 init was inside TR_ASSERT! (dropped in release) -> wire broken in release only; now hoisted. Tests bug08_regress (8, incl. bug08_filter_encrypt_init_keys_rc4_known_answer, RFC 6229 vector; release before 2 FAILED / after pass: ci-logs/gr-C18-BUG-08-release-*.log). DEV tr_arc4.001.
- BUG-09 (D-2402): request timeout = 25 s + queue drain time at the allowed rate (cap 600 s), request_timeout_secs_for; bug09_regress (3). DEV peer_msgs.475. u11 altfix 900 s: 58/58 ok, median 50.4 s, 6 >100 s, 0 unrecovered stalls (I1b was 57/57, 48 s, 9 >100 s).
- RW-02b (D-2403): values.rs #[repr(u8)] distinct unit enums, Value<U>, to_string() -> String (inherent buf form renamed to_string_into). values_test/utils_test 29 pass.
- UNS-17b (D-2404): EvOwned<T: EvFree>, release() gone, old names are aliases; upnp/natpmp cleanups. unsafe utils_ev+port_forwarding* 69 -> 49.
- UNS-26 (D-2405): NAT-PMP safe Rust over UdpSocket, enum State; libnatpmp is a dev-dependency oracle (Cargo.toml only; Cargo.lock unchanged). natpmp_mock_gateway_transcript identical before/after; natpmp_client_matches_libnatpmp (800 cases). natpmp unsafe 22 -> 1. DEV port_forwarding_natpmp.010/.011, UB-port_forwarding_natpmp-002.
- Cell gates (on C18T, logs in ci-logs/): G0 ci-C18T2.log CI PASSED 1007/0/12, TOTAL unsafe 3720 (port ci-A11-final.log 994/0/12, 3766); u11 u11-C18T.log; GS swarm-C18T-{u8-speed-up,u8-speed-down,u7-enc-mixed,u7-enc-control}.log PASS; GPe gpe-C18T.log same as C16; GL difftest-lib-C18T.log same as C12-3 except BUG-43c dht skip (track A); GRPC rpc-diff-C18T.log 28 classes; offline image build docker-build-C18T.log rc 0; devcheck-C18T2.log 0.

Dropped: BUG-07 (owners in torrent.rs/session.rs, track B).

Next: BUG-07 when track B releases torrent.rs/session.rs; RW-01; BUG-24 -> 25, BUG-43a -> 43b (D-638).

Gotchas:
- TR_ASSERT!(expr) is not evaluated in release: never put side effects inside it; unit tests run in debug and miss it — add `cargo test --release` for crypto-ish units, and only u11/swarm caught it.
- Host disk filled (OrbStack died) during the gate: I deleted build dirs of merged track C worktrees (C12*, C14*, C16*). Still large: target/wt/C18R (C18R/C18S branches, superseded), C18, C18-PW, C18-RW-02b, C18-UNS, C18Rb — all can lose their target/ dirs; branches C18R/C18S/C18-* are superseded by C18T.
- Gate worktrees need a real copy of upstream/ (a symlink makes docker-build.sh's `git -C upstream status` hang).
- count-unsafe wants `// SAFETY:` exactly (not "// SAFETY (caller):").
