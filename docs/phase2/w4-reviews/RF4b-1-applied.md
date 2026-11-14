# RF4b-1 applied: peer_io.rs (R4b-1)

Source: `docs/phase2/w4-reviews/R4b-1.md` (REJECT, 0 wrong-behaviour / 7 rule-violation / 2 cosmetic). Rulings D-075(a), (e), D-079; precedent RF4a-2 (`set_active__2`), RF3a-1 §RF3a-3. Only `crates/libtransmission/src/peer_io.rs` and the shared `DEVIATIONS.md` (append-only) were edited. Line numbers are of the post-fix file.

| # | finding | result |
|---|---|---|
| 1 | `call_error_callback(&mut self)` and its `&mut self` callers across `got_error_` | applied. `call_error_callback`, `try_write`, `try_read`, `on_utp_state_change`, `on_utp_error` are `unsafe fn(this: *mut tr_peerIo, ..)` using field place expressions only; the callback receives `this`. Callers: `flush` (`let this: *mut Self = self;` then one `unsafe`), `event_write_cb`/`event_read_cb`, the `flush_outbuf_trigger_` closure, and the libutp trampolines now call `tr_peerIo::f(io, ..)`. DEV peer_io.116 |
| 2 | `did_write_wrapper(&mut self)` reads `outbuf_info_` after the `did_write_` callback | applied. `unsafe fn(this: *mut tr_peerIo, ..)`; `outbuf_info_.front()`/`front_mut()`/`pop_front()` are re-derived from `(*this)` at each use, after the callback as upstream. DEV peer_io.116 |
| 3 | `can_read_wrapper(&mut self)` across `can_read_`, loop condition re-reads | applied. `unsafe fn(this: *mut tr_peerIo, ..)`; loop condition and body read through `(*this)`; `keep_alive` kept. DEV peer_io.116 |
| 4 | `for transport in (*session).preferred_transports().iter()` held across `&mut tr_session` in the get_socket closure | applied. R4.16 index loop: `let mut i = 0; while i < unsafe{..len()} { let transport = unsafe{ (*session).preferred_transports()[i] }; .. i += 1; }`, nothing held across the closure call. DEV peer_io.117 (compile) |
| 5 | two `if (auto sock = ..)` bindings not `let mut` (D-075(a)) | applied (both `let mut sock`) |
| 6 | `tr_peerIo__PeerBuffer` tagged `tr_buffer.001` | applied. Tag now `peer_io.115`; new `DEV peer_io.115` (replaced-library, peer-io.h:318) |
| 7 | `utp_error_code_names` read past a zero-length extern static (soundness claim) | applied as the finding's second option: SAFETY notes at both sites rewritten (in bounds in C, out of bounds for the length-0 binding in Rust's model, Phase 4 Miri list) and `CORRECTION peer_io.111` appended. Not applied: a sized binding in `tr-libutp-sys` (outside this task's file scope; open for the COORD/Miri) |
| 8 | non-standard `[no-equivalent: reference alias; ..]` tags | applied as a rewording to the form used elsewhere in the tree (`alias of outbuf_info_.front(); each use reads (*this)...`, same for `outbuf_`, `inbuf_`). The tag itself stays: §1.2(6) requires a tag on a `//|` line without Rust and §1.1 lists no standard tag for a local reference alias |
| 9 | DEV `peer_io.101`-`114` carry the deleted part-file path | applied as an appended `CORRECTION peer_io.101` (file is append-only) giving the real path and the current line of each entry |

Counts: 9 findings, 9 applied (7 with the stated scope note), 0 not applied, 0 already conforming.

Residuals (not findings, recorded in DEV peer_io.116): the public `flush`, `set_enabled`, `write_bytes` entry points still hold `&mut self` up the stack, as in the RF4a-2 `set_active` precedent; Miri list (RULEBOOK 12), together with the `Box<Self>` retag notes of R4b-1. Rulebook notes 1 and 2 of R4b-1 are for the COORD.

## Verification

- line-check peer_io.rs: OK (2 sections, 1206 lines). count-unsafe: peer_io.rs 54 unsafe / 54 SAFETY.
- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-RF4b-1.log`): CI PASSED. The tree also held RF4b-2's concurrent edits (the first runs failed in webseed.rs while it was mid-edit; no peer_io.rs error).
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w4-RF4b-1.log`): 421 passed, 0 failed, 9 ignored.
- pass-compare (`ci-logs/pass-compare-p2w4-RF4b-1.log`, the 33 files of 4a, bash word split): 293 expected, 293 passed, 0 failed, 0 missing, 7 extra (as before).
