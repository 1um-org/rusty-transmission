# crates/tr-libevent-sys/build.rs
lines: 144 | unsafe: 0

## BUG?
- crates/tr-libevent-sys/build.rs:116-118 — only the static `event` library is linked and no Windows system libraries are emitted (upstream/CMakeLists.txt:771 adds `iphlpapi ws2_32` for the network libs); this works today only because the sibling sys crates emit ws2_32 (crates/tr-libnatpmp-sys/build.rs:33, crates/tr-miniupnpc-sys/build.rs:58), an implicit dependency.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-libevent-sys/build.rs:90-92 — `EV_ET`, `EV_CLEAR` and `EV_SIGNAL` are allowlisted but have no Rust caller anywhere in crates/ (YAGNI, not test-only).
- crates/tr-libevent-sys/build.rs:28 — TEST-ONLY: `evbuffer_remove` is called only from crates/tr-libevent-sys/tests/link.rs:17.
- crates/tr-libevent-sys/build.rs:64 — TEST-ONLY: `evutil_socketpair` is called only from crates/libtransmission/src/tests/handshake_test.rs.

## COMPLEXITY
- none

## REWRITE?
no — declarative allowlists plus a CMake build; only the unused entries should go.
