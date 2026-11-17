# COORD 14 handover (track C, cell C14) — wave closed

State: all kept units integrated on `port` (ff, under the port lock). Head after this handover commit = port. No track C work in flight; target/sched/inflight-C.txt cleared. No heavy/gate locks held by track C. D- block D-2000..D-2099: used D-2000..D-2004.

Done:
- BUG-51b (D-634, D-2001): C12 rebased, ff b7e4d3a -> 6d6507e. G0 ci-logs/ci-C14-51b.log 921/0/14, unsafe 3774, devcheck 0. GL/GRPC from C12 logs.
- RW-02 (partial, D-2002): values.rs rewrite (Value<U,Un> + std::ops + derived Ord, one PRECISION table, macro units, to_text/Display, //| mapping dropped). Tests values/utils/cache/session 51 pass (ci-logs/gu-C14-RW-02-*.log). ff -> f7db88d. G0 ci-logs/ci-C14-rw02.log 924/0/14, unsafe 3774; GRPC ci-logs/rpc-diff-C14-rw02.log same set as C12.
- UNS-21 (D-2003): tr_base64_* on base64 0.22.1 (vendored), tr-libb64-sys dev oracle; crypto_utils.rs unsafe 17 -> 10; tests uns21_base64_oracle (4), crypto_test (14).
- UNS-24 (D-2004): safe Rust port of libpsl builtin-list lookup in web_utils.rs (no crate: publicsuffix pulls idna/icu_* and lacks libpsl quirks); list via include_bytes! of upstream/third-party/libpsl/list/public_suffix_list.dat; tr-libpsl-sys dev oracle; web_utils.rs unsafe 9 -> 5; DEV web_utils.102 withdrawn; tests uns24_psl_oracle (6), web_utils (6), sitename (1).
- UNS gates after rebase on cae4e23: G0 ci-logs/ci-C14-uns-2.log CI PASSED 954/0/12, TOTAL unsafe 3784 (TB13 baseline 944/0/12, 3787; -11 modules, +8 oracle tests); GRPC ci-logs/rpc-diff-C14-uns-2.log same 19 groups as rpc-diff-TB13.log; offline image build ci-logs/docker-build-C14-UNS.log rc 0 (arm64, --locked --offline, smoke `transmission-daemon 4.1.4`). ff -> 2d5cf9b.

Dropped (D-2000): BUG-08 (pad/request_blocks reach peer_mgr.rs HandshakeMediator + webseed.rs, track A), BUG-09 (needs BUG-08), RW-01 (~40 c_str() users across track A/B files).

Next:
- RW-02b: #[repr(u8)] unit enums, distinct StorageUnits, single type parameter, to_string() -> String. Needs tools/difftest/src/bin/difftest-lib.rs (track A A11-FU) and the values_test inherent to_string(buf) adapted.
- BUG-08 -> BUG-09, RW-01 once track A releases peer_mgr.rs/webseed.rs (and B the RW-01 users).
- Flaky test on port: SessionTest_cacheTrimErrorGoesToOwningTorrent aborted once (cache.rs:347 index OOB; ci-logs/ci-C14-51b-run1-flaky.log), passed in all other runs.

Gotchas:
- I removed a port.lock I did not hold (my integration chain failed on the ff check but the separate rmdir ran); recreated it ~10 s later; its owner (likely COORD 15 docs) released it normally. Always put the rmdir in the same && chain as the mkdir.
- Fresh worktrees: upstream/ empty; gate scripts ci.sh and rpc-diff.sh need upstream mounted/copied (target/sched/c14-gate2.sh, c14-gate3.sh do it). rpc-diff modifies tracked ci-logs/rpc-diff-p4*; restore them.
- Every cherry-pick/rebase conflicted only in DECISIONS.md (keep both).
- Toolkit: target/sched/c14-toolkit.md.
