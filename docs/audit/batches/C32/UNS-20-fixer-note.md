# UNS-20 fixer note (C32-DT): no code change

Result: the plan's targets in the four allowed files were already removed in earlier work (the plan line numbers are stale). What remains cannot be removed without a forbidden file or a new crate. No source hunk, so no output path changed (record streams byte-identical by construction; GL/GP/GPe need no comparison for this unit).

Remaining `unsafe` in the allowed files (count of `unsafe`, before = after):
- tools/difftest/src/bin/difftest-peer.rs: 1 (`libc::dup2(2, 1)`, line 470)
- tools/difftest/src/bin/difftest-lib.rs: 1 (`libc::dup2(2, 1)`, line 435)
- tools/difftest/src/main.rs: 1 (`libc::dup2(2, 1)`, line 264)
- tools/difftest/src/lib_dht.rs: 12 (7 `unsafe fn` impls forced by the `tr_dht__API` trait; a safe `fn` impl was tried for the 5 trivial ones and fails E0053; 5 FFI/pointer blocks: event_base_new/loop/free, null-checked out pointers, from_sockaddr)
- TOTAL (sh scripts/count-unsafe.sh) before = after = 3589 unsafe / 3633 SAFETY. Every dup2 and block already has `// SAFETY:` directly above.

Why the dup2 stays: libtransmission's log.rs writes with `bprint!`/`bprintln!` to fd 1 directly and exposes no sink API (and log.rs is a library source, not editable here); std has no dup2; rustix/nix are not vendored (adding a crate is outside this cell). The three copies are separate bin targets and sharing one helper needs a new file (e.g. src/lib.rs) outside the allowed list.

DEFERRED: tools/difftest/src/bin/difftest_peer/session_modes.rs (track B) all session_modes items of UNS-20.
DEFERRED (needs library edit or new crate): replace the three dup2 calls by a library log sink (log.rs) or `rustix::stdio::dup2_stdout` (vendor rustix); would remove 3.

Tests: `cargo build -p difftest` and `cargo test -p difftest` pass before and after (5 passed, same names): ci-logs/gr-C32-UNS-20-{before,after}.log. fmt, clippy -D warnings, line-check and devcheck (0 findings) clean.
