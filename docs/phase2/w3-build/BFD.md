# P2W3 build-fix layer LD (BFD)

Layer LD (D-060, sub-wave 3d): modules `port_forwarding_natpmp`, `port_forwarding_upnp`, `port_forwarding`, `tr_lpd`, `tr_utp`. No wave-3 tests belong to LD. `lib.rs` regenerated with `tools/gen-mods` and no `GEN_MODS_EXCLUDE`: no Wave 3 module is excluded any more (75 modules, 33 test modules). `tests/mod.rs` unchanged. Later-wave modules are still absent from `src/` and stay forward stubs (D-022).

## Result

- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-BFD.log`): **CI PASSED** (fmt, build --all-targets, clippy -D warnings, workspace tests, line-check of 106 translated files, line-check self-test, count-unsafe with 0 MISSING; totals unsafe=1472, SAFETY=1459).
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-BFD.log`): **402 passed, 0 failed, 9 ignored** (same as BFC; no test added or removed).
- pass-compare (`ci-logs/pass-compare-p2w3-BFD.txt`, same 31 upstream files as BFC): **274 expected, 274 passed, 0 failed, 0 missing**, 7 extra (timer-test 4, watchdir-test 2, ip-cache-test 1).

## Changes

Setup:
- `lib.rs` regenerated (`python3 -I tools/gen-mods/gen_mods.py`, no exclusion): declares `port_forwarding_natpmp`, `port_forwarding_upnp`, `port_forwarding`, `tr_lpd`, `tr_utp`.

Translation fixes (all `compile`, each with a `// [deviation: id]` anchor directly above the changed Rust):
- `port_forwarding_natpmp.rs`: imports `cstr_to_sv`, `B` (006); `NATPMP_PROTOCOL_TCP as i32` at the two `sendnewportmappingrequest` calls (007).
- `port_forwarding.rs`: imports (003); mediator lifetime erased with `transmute`, as tr_dht.013 (004); `&mut *self.upnp_` for `tr_upnpPulse` (005); `milliseconds::from(seconds/minutes)` for `start_single_shot` (006).
- `tr_lpd.rs`: imports `c_short`, `c_void`, `evutil_socket_t` (010); `IPV6_JOIN_GROUP` replaced by `IPV6_ADD_MEMBERSHIP`, the same option on Linux, because libc lacks the name (011); `event.reset(null)` (012); mediator lifetime erased, as tr_dht.013 (013); byte-string trace messages (014); `tr_address_type` indexed by `.0` at three mcast-socket sites (015); unsafe calls `cstr_to_sv` and `shim::transform` wrapped in `unsafe` with SAFETY notes (016).
- `tr_utp.rs`: import `c_void` (tr_utp.001); libutp `sockaddr` casts for `utp_getpeername` and `utp_process_udp` (002, 007); byte-string log message (003); `callback_type as u32` (004); callback address fields read from the bindgen union members (005); `UTP_* as i32` for `utp_set_callback` (006).

Stub extensions (D-022; all members `unimplemented!`, wave-4/5 owners replace them):
- `stubs/session.rs`: `tr_session` fields `utp_context`, `utp_timer`, `udp_core_` and methods `allowsUTP`, `addIncoming`, `timerMaker`; type `tr_udp_core` with `sendto`. DEV session.002 (the session stub was rustfmt-formatted after the edit, additions only).
- `stubs/peer_io.rs`: `tr_peerIo::utp_init`. DEV peer_io.002.

Counts: 22 DEV entries added to `DEVIATIONS.md` (`port_forwarding_natpmp.006`-`007`, `port_forwarding.003`-`006`, `tr_lpd.010`-`016`, `tr_utp.001`-`007`, `session.002`, `peer_io.002`). The whole file is committed (D-066). No UB entries.

## Open problems (not fixed here)

- The stub members added for LD (session `utp_*`, `allowsUTP`, `addIncoming`, `timerMaker`, `tr_udp_core::sendto`, `tr_peerIo::utp_init`) are `unimplemented!`. No LD test exists, so CI does not exercise the tr_utp, port_forwarding or tr_lpd paths that call them; their behaviour is unverified until waves 4-5 replace the stubs.
- `port_forwarding` assumes the upnp signatures of T08 (T07 note); they compile as written.
- `tr_utp` `utp_callback` has no arm for `UTP_LOG` (the trace path is inactive upstream without TR_UTP_TRACE), so this matches the active default configuration.
- The mediator lifetime erasure (port_forwarding.004, tr_lpd.013) is sound only while the mediator outlives the object, as upstream; the reviewers should confirm the owner's lifetime at wave 4.
- Review findings are not applied (step 6), except where needed to compile.
