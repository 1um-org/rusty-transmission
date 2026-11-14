# VR4b: verification of RF4b-1 / RF4b-2 and sub-wave 4b evidence (P2W4)

Verifier VR4b (role R, read-only except this report and the logs). Subject: HEAD 5988e16 (RF4b-2) on top of 7b4edae (RF4b-1) and 8c428d7. Reviewed against R4b-1.md, R4b-2.md, RF4b-1-applied.md, RF4b-2-applied.md, upstream `peer-io.{h,cc}`, `webseed.{h,cc}`, and the changed hunks (`git diff 8c428d7 7b4edae`, `git diff 8c428d7 5988e16`). No source file edited.

## Verdicts

| File | Verdict | Residuals (severity) |
|---|---|---|
| `crates/libtransmission/src/peer_io.rs` | **sign-off** (RF4b-1 correct; residuals below) | R-P1 public `&mut self` entries `flush` / `flush_outgoing_protocol_msgs` hold a protected `&mut self` across write callbacks (medium, Miri list; precedent RF4a-2 / D-077). R-P2 `can_read_wrapper` keeps a session guard across `can_read_` callbacks (medium, W5 signature class; not raised by R4b-1). R-P3 `utp_error_code_names` read is out of bounds for the length-0 extern binding in Rust's model (medium, soundness; fix in `tr-libutp-sys`, open) |
| `crates/libtransmission/src/webseed.rs` | **reject** (one narrow wrong-behaviour item) | W-1 (wrong-behaviour, Stacked Borrows, not executed by any test): see below |
| `crates/libtransmission/src/stubs/session.rs` | sign-off on the two signatures (S1, S2 match upstream non-const, R4.3); W-1 open | blocker only through W-1 |
| `crates/libtransmission/src/transmission.rs` | sign-off (T1) | none |
| `crates/libtransmission/src/stubs/peer_mgr.rs` | sign-off (P1) | re-check `&mut tr_torrent` at 4f (cosmetic) |

### W-1 (webseed.rs, reject): session guard across a `&mut` session call

`use_fetched_blocks` (webseed.rs ~936) takes `let lock = unsafe { (*(*this).session_).unique_lock() };` and holds it to the end of the function. The stub signature `unique_lock(&self) -> RecursiveGuard<'_>` (shim `RecursiveGuard` holds `&'a RecursiveMutex`) therefore keeps a shared borrow of `*session` alive. The same function then calls `(*session).run_in_session_thread(..)`, which RF4b-2 (S2) changed to `&mut self`, creating a `&mut tr_session` over that object while the guard is still live and later used on drop. Under Stacked Borrows this is UB. Before S2 both receivers were shared, so the conflict was created by the RF4b-2 receiver change combined with the pre-existing guard. `on_data_received` (~1059) has the same guard held across `got_piece_data` / `publish` callbacks that can reach the session. The SAFETY note at the session call ("the session is reached through its raw pointer, so no reference receiver outlives the call") is wrong while the guard lives. RF4b-2 disclosed the guard as a residual "until W5", but the note still overclaims and the S2 change made the overlap. Not observable in tests (every `tr_session` stub method panics, and no test reaches these paths). Required: either a COORD ruling on the W5 session/guard signature, with a corrected SAFETY note and a W5 blocker entry, or a code change so no shared borrow of the session outlives the `&mut` call (the same class as RF4b-2 finding 5).

## Part 1: finding-by-finding check

### R4b-1 (peer_io.rs) against RF4b-1 (7b4edae)

| # | Finding | RF status | VR4b check |
|---|---|---|---|
| 1 | `call_error_callback(&mut self)` across `got_error_` | applied (`unsafe fn(this: *mut Self)`, callers `try_write`, `try_read`, `on_utp_state_change`, `on_utp_error`; DEV peer_io.116) | verified: all four callers take `this`, no `self` left; `call_error_callback` uses field places only; error branches end with no further access to `this`. Residual: `flush` and `flush_outgoing_protocol_msgs` still hold `&mut self` (R-P1) |
| 2 | `did_write_wrapper` reads `outbuf_info_` after callback | applied | verified: front/front_mut/pop_front re-derived from `(*this)` after the callback, as upstream peer-io.cc:266-300 |
| 3 | `can_read_wrapper` across `can_read_`, loop re-reads | applied | verified: loop condition and body via `(*this)`; `keep_alive` retained. Lock residual R-P2 |
| 4 | range-for over `preferred_transports()` held across `&mut tr_session` | applied (index loop, DEV peer_io.117) | verified: no reference held across `get_socket[...]()`; element copied out; `i += 1` reached on all non-returning paths. Semantics equal (vector not mutated by get_socket) |
| 5 | two `if (auto sock ...)` not `let mut` | applied | verified at peer_io.rs:1071 and :1087 |
| 6 | `tr_buffer.001` tag on `PeerBuffer` | applied (`peer_io.115`, DEV entry present) | verified at :575 |
| 7 | `utp_error_code_names` soundness | second option: SAFETY notes rewritten, CORRECTION peer_io.111; sized binding not applied | reason ("outside file scope") holds for this sub-wave, but the soundness item stays open (R-P3); the note now says so honestly |
| 8 | non-standard reference-alias tags | reworded (`alias of ...; each use reads (*this)...`) | verified at the alias sites in `did_write_wrapper`, `try_write` and `try_read` |
| 9 | DEV peer_io.101-114 wrong path | CORRECTION peer_io.101 appended (append-only) | verified present |

Also verified: `line-check` OK (2 sections, 1206 lines); `unsafe` 54 / SAFETY 54; utp trampolines call `tr_peerIo::f(io, ..)`; the `flush` entry hands `this` to `try_read` / `try_write` and does not use `self` afterwards.

### R4b-2 (webseed.rs, stubs, transmission.rs) against RF4b-2 (5988e16)

| # | Finding | RF status | VR4b check |
|---|---|---|---|
| 1 | `get_view` url dangles (`CStrTemp`) | applied (`base_url_c_str: shim::CStrTemp`, DEV webseed.006) | verified: `CStrTemp(Vec<u8>)` owns its heap buffer, webseed is boxed, so the pointer is stable; gap tag removed |
| 2 | `on_partial_data_fetched` `&mut` task and webseed across callbacks | applied (raw `task`/`webseed`, no `&mut` local; DEV .007/.008) | verified; W-1 concerns only the session guard inside `use_fetched_blocks` |
| 3 | `request_blocks` reuses `self as *mut` after `&mut self` | applied (`this` at every use) | verified |
| 4 | `publish(&mut self)` across callback | applied (`publish(this, ..)`, peer pointer by `addr_of_mut!`) | verified; callers `got_piece_data`, `on_rejection`, `request_blocks`, session closure hold raw pointers |
| 5 | `use_fetched_blocks` `&mut` / session receiver across run_in_session_thread | **partly applied**: task and webseed raw; session call via `(*session)`; but the `lock` guard still borrows the session | **not fixed**: W-1 |
| 6 | `request_next_chunk` escaping `&mut self` | applied (`this` in fetch user data and the closure) | verified |
| 7 | SAFETY above deviation tag (webseed.005) | applied (tag, SAFETY, code, per D-068(a)) | verified at the `makeUrl` site |
| 8 | `base_url`, `connection_limiter`, `tasks` `pub` | applied | verified |
| 9 | private consts/methods `pub` | applied | verified |
| 10 | max-size check for `Cache::BlockData` | applied (`assert!(block_size <= BlockSize)`, DEV webseed.002 CORRECTION) | verified |
| 11 | gap tag for `std::ratio<5,1>` | applied | verified above `content_` |
| 12 | struct pattern vs field reads | applied (WITHDRAWN webseed.003) | verified: `tr_file_piece_map__file_offset_t { index, offset }` pattern |
| 13 | needless `unsafe` around `tr_peerMgrGetNextRequests` | applied | verified (the call is safe; unsafe covers the two derefs) |
| 14 | derive `Clone` on `tr_webseed_task` | not applied: `StackBuffer` derives only `Debug` (tr_buffer.rs:799) | reason holds (out of scope) |
| 15 | anonymous-namespace items `pub` | applied (module-private) | verified; `tr_webseed_impl__RequestLimit` stays `pub` (noted) |
| S1 | `event_base` receiver `&self` | applied `&mut self` | verified (matches session.h:591 non-const) |
| S2 | `run_in_session_thread` receiver and dropped `Args` | applied `&mut self` + `Args` bound | signature verified; creates the W-1 overlap (see above) |
| T1 | `tr_block_span_t` `new()` + `Default` | applied (derive removed, `new()` + `impl Default`) | verified (transmission.rs:70-89); zeroed default matches C++ value-init in `resize` |
| P1 | `tr_peerMgrGetNextRequests` torrent `&mut` | applied (stub) | verified; re-check at 4f |

## Residuals (new or carried), severity

- **W-1 (webseed.rs, wrong-behaviour, blocks 4b closure):** see the section above. Not executed in tests.
- **R-P1 (peer_io.rs, rule-violation, medium, Miri list):** public `&mut self` entries `flush(&mut self)` and `flush_outgoing_protocol_msgs(&mut self)` (which calls `self.flush`) keep a protected `&mut self` across write callbacks reached through raw pointers. Same class as RF4a-2 `set_active__2` (accepted D-077). RF4b-1's residual list names `flush`, `set_enabled`, `write_bytes`; `set_enabled` and `write_bytes` call no callback synchronously, and `flush_outgoing_protocol_msgs` is missing from the list.
- **R-P2 (peer_io.rs, medium, W5):** `can_read_wrapper` holds `lock` (session guard from `unique_lock(&self)`) across `can_read_` callbacks. Same signature class as W-1; pre-existing from BF4b; not raised by R4b-1.
- **R-P3 (peer_io.rs, medium, soundness):** `utp_error_code_names` is read via `addr_of!(..).cast().add(errcode)` on a length-0 extern binding. In C it is in bounds; in Rust's model it is not. Open item: sized binding in `crates/tr-libutp-sys` (its build.rs allowlists the var; tests/link.rs reads it by pointer).
- **R-W2 (webseed.rs, low, Miri list):** trait glue `request_blocks(&mut self)` / `ban` and the timer closure still start from `&mut self` or a raw pointer at the module boundary (RF4b-2 residual, precedent RF3d-3).
- **R-W3 (webseed.rs, low, 4f):** `on_idle` passes `&mut *(*this).tor` and `&(*this).base.base` into `tr_peerMgrGetNextRequests`. Stub only; re-check when peer_mgr lands.

## Part 2: evidence for sub-wave 4b

Commands run in the foreground under the cargo lock (D-064). Logs committed.

| Item | Result | Log |
|---|---|---|
| `scripts/ci.sh` | **CI PASSED** (rc 0, 38 s) | `ci-logs/ci-run-p2w4-4b.log` |
| `scripts/dev.sh cargo test --workspace -- --test-threads=1` | 47 result lines: **470 passed, 0 failed, 9 ignored** (4a end 470/0/9) | `ci-logs/cargo-test-p2w4-4b.log` |
| `tools/pass-compare` (33 files, the BF4a list) | **293 expected, 293 passed, 0 failed, 0 missing, 7 extra** (timer-test 4, watchdir-test 2, ip-cache-test 1) | `ci-logs/pass-compare-p2w4-4b.log` |
| `scripts/count-unsafe.sh` | **unsafe 1669, SAFETY 1654, MISSING 0** (4a end 1522/1509/0). Exit 0. peer_io.rs 54/54, webseed.rs 93/91. The 15 net gap is textual and runs both ways per file (e.g. tr_dht.rs 66/68, net.rs 112/111); the MISSING gate is the criterion (D-069 explanation: a SAFETY line can cover several `unsafe` tokens and vice versa; not audited line by line) | `ci-logs/count-unsafe-p2w4-4b.txt` |
| `scripts/count-stubs.sh` | **6 stub files, 267 forward-stub items** (4a: 7 files, 261). `stubs/peer_io.rs` gone; `stubs/torrents.rs` gone since 4a | `ci-logs/count-stubs-p2w4-4b.txt` |
| line-check peer_io.rs | OK (2 sections, 1206 lines) | (stdout, also in CI log) |
| line-check webseed.rs | OK (2 sections, 550 lines) | (stdout, also in CI log) |
| DEV ids | 529 entries, 529 distinct (scratch check; the one extra `DEV ` line is the format example in the header) | - |
| UB ids (UPSTREAM_BUGS.md) | 55 headings, 55 distinct | - |
| `unimplemented!` / `todo!` outside `src/stubs/` | none | - |
| `git status --short` before commit | clean apart from this report and logs | - |

## Blockers

- W-1 in `webseed.rs` must be resolved (fix, or COORD ruling plus a corrected SAFETY note and a W5 blocker entry) before sub-wave 4b closes.
- Open items to carry to the COORD: R-P1 residual list correction, R-P3 `tr-libutp-sys` sized binding (Miri list), R-P2 and W-1 at the W5 `unique_lock` signature.
