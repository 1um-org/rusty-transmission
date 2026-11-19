# HK-20e: restore the upstream `//|` lines of rewritten-module tests (D-699 (a), D-7704)

Comments only. Command: `git diff -U0 B72 -- '*.rs' | grep '^[-+]' | grep -v '^+++\|^---' | grep -v '^+\s*//'` prints nothing.

| test file | `//|` baseline (port-1to1-baseline) | before | after |
|---|---|---|---|
| crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs | 2625 | 0 | 2625 |
| tests/benc_test.rs | 100 | 100 | 100 |
| tests/announcer_udp_test.rs | 1253 | 1253 | 1253 |
| tests/torrent_metainfo_test.rs | 271 | 271 | 271 |
| tests/resume_test.rs | 472 | 472 | 472 |
| tests/handshake_test.rs | 523 | 523 | 523 |
| tests/values_test.rs | 59 | 59 | 59 |
| tests/web_test.rs | 111 | 111 | 111 |
| tests/web_utils_test.rs | 269 | 269 | 269 |
| tests/subprocess_test.rs | 297 | 297 | 297 |
| tests/serializer_tests.rs | 362 | 362 | 362 |
| tests/cache_test.rs, file_capacity, webseed, port_forwarding_upnp | no baseline file | n/a | n/a |

A scan of every `*test*.rs` in the baseline found no other file whose `//|` count differs.

Placement in peer_mgr_wishlist_test.rs (upstream lines of peer-mgr-wishlist-test.cc, all 2625 present once, in order): 1-20 header and includes above the `use` block; 21-37 class and MockMediator fields above the mock struct; 38-42 constructor above `impl ...MockMediator`; 43-87 mediator methods above `impl Wishlist__Mediator`; 88-196 observe_* forwarders and observable members above `make_mediator`, with a one-line `(RW-14: ...)` note; 197-201 PeerHasAllPieces above its impl; each TEST_F whole above its Rust test. The RW-14 test `requestOverFullyRequestedPieceDoesNotUnwrapEmptySet` has no upstream text. One note comment line is added (2626 added lines).
