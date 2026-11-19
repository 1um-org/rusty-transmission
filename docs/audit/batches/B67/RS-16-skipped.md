# RS-16 skipped items (B67)

| item | module | reason |
|---|---|---|
| UNS-20 rest: 3 `libc::dup2(2, 1)` | tools/difftest main.rs, difftest-lib.rs, difftest-peer.rs | std has no dup2; a shared helper would only move the unsafe (D-685), needs common.rs touching difftest-lib.rs (track C RW-31b list); no dependency change allowed (Cargo held). Count unchanged: 3 |
| UNS-20 rest: trait-forced `unsafe fn` | tools/difftest/src/lib_dht.rs (6 found, not 12) | safe only by changing the tr_dht trait in libtransmission and its other impls; lib_dht.rs is on track C's RW-31b list. Count unchanged: 6 |
| EV_ET/EV_CLEAR/EV_SIGNAL allowlist entries | crates/tr-libevent-sys/build.rs | tried: bindings.rs changed (pub const EV_SIGNAL, EV_ET dropped), golden needs byte-identical; reverted |
| derive-once defines | tr-miniupnpc-sys, tr-libutp-sys, tr-libpsl-sys build.rs | not done (time; natpmp done, others low value) |
| tools/difftest common.rs (esc, hex, panic capture, STATUS ERR, DH setup), panic payload, unhex, Reader::bytes, main.rs magic match | tools/difftest | touches difftest-lib.rs / lib_dht.rs held by track C; cross-bin refactor needs before/after run set |
| session_modes.rs items, do_handshake split | tools/difftest | track C (make_socketpair) |
| lib_dht.rs MockTimer/new | tools/difftest | track C list |
| line-check: scaffold error enum, arg.clone borrow, run split, get_or_insert_with triple, upstream_dir | tools/line-check src | needs public API or eager/lazy format changes; not worth the risk |
| bindgen header(path) in crcany/wildmat, tr-dht-sys link.rs libc | sys crates | dev-dependency / output change (Cargo held; wrapper text feeds bindgen) |
| Dockerfiles, dockerignore | docker/dev, docker/reference | held (shared images) |
| compose anchors, cap_add, daemon-entry fold, /cfg mount | docker/swarm, u11, soak | cannot verify cheaply (GS u8 only at cell gate; soak is the user's) |
| scripts/lib.sh (bounded, run-detached, difftest arg setup), command -v perl | docker-ci.sh, docker-smoke.sh, difftest-*.sh | not verifiable here; left for a later cell |
| difftest-parsers.sh hard-coded /w/target/difftest | scripts/difftest-parsers.sh | the paths sit inside single-quoted container scripts; only bs() de-duplicated |
| disk-compat.sh Python helper for JSON-edit heredocs | scripts/disk-compat.sh | not done (dead cleanup() removed) |
| soak.sh SVCS, .keep probe | scripts/soak.sh | user's soak, off limits |
| count-stubs/count-unsafe shared walk | scripts | bash vs python, different walks (count-unsafe skips -sys and shim) |
| real-torrent.sh start helper | scripts/real-torrent.sh | user acceptance test, off limits |
| upstream-watch.py main split, hunk_range helper | scripts | not done (needs network-free golden) |
