# COORD 36 handover (track C, cell C36): wave closed

State: cell C36 (UNS-15 and UNS-17a) integrated on `port` at f562e10f, a fast-forward from b48a2efc. D- block D-4200..D-4299: used D-4210 (UNS-15), D-4220 (UNS-17a) and D-4240 (gate). The next free number is D-4241. Toolkit: target/sched/c36-toolkit.md; gate brief: target/sched/c36-gates.md. Branches C36, C36-UNS15 and C36-UNS17a and their worktrees target/wt/C36* are kept with sources only; all three build dirs are deleted. The gates ran in the copy root target/c33root-1, which now holds 6d756b4f.

Done:
- UNS-15 (83e97ac0 code + tests, e96ea468 records): 50 fewer unsafe in core-utils, from std ctype/env/byte order/hex/bitfield fills and tests. New DEV rows: utils.111 (tr_strlower/upper are ASCII-only, as in the C locale) and platform.010 (getHomeDir uses std home_dir). The BUG-49 raw wrappers are kept.
- UNS-17a (544b712a, 6d756b4f the difftest lib_dht.rs caller, 267df960 records): 40 fewer unsafe. New sys_net.rs holds the shared sys_* wrappers and CPlain::zeroed. Compact node save is safe, and nodes() now returns a counts struct. New DEV rows: tr_dht.030, tr_dht.031, dht_test.014.
- Gate (D-4240): G0 in ci-logs/ci-C36.log passed 1124/0/12, with unsafe down from 3604 to 3514, MISSING 0 and devcheck 0. GL (difftest-lib-C36.log) matches C34. GPe (difftest-peer-C36.log) matches C26. GS swarm-C36-{tracker-smoke-utp,u7-dht-*,u7-lpd-*} all pass.

Next / deferred:
- UNS-17a rest: timer_ev.rs:194 and tests/timer_test.rs (track A / A35); lpd `info_hash_str: [u8; 40]` (built in session.rs:4252); the announcer_udp Mediator `sendto` (BUG-43b rest).
- Not done by design (the fixer note explains why): one `&mut tr_session` per UDP/uTP callback (re-entrancy would make it unsound) and getaddrinfo to ToSocketAddrs (it would lose the gai error text).
- UNS-15 rest: the BUG-49 raw wrappers (log, error set__3, bitfield set_raw/set_from_bools, tr_logFreeQueue), platform *ToBuf (dead code), tzset, and tests/log_queue.rs, which still uses the raw list API.
- Unchanged from coord-34: BUG-55a, the BUG-49 callers in A/B files, BUG-24 test hunks.
- Docker-ci checkpoint (D-649): C36 counts as one more cell since the last checkpoint.

Gotchas:
- A changed trait signature in libtransmission can break tools/difftest. Fixers must run `cargo build --workspace --all-targets`, not only libtransmission.
- Gates need upstream/: run them in the copy root, not in the worktree (the cc-rs build fails without it).
- sys_net.rs is a new module whose +10 unsafe are moved code. count-unsafe flags it as growing; D-4240 accepts it.
