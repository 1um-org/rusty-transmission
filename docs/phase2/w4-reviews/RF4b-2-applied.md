# RF4b-2 applied: webseed.rs, stubs/session.rs, transmission.rs, stubs/peer_mgr.rs

Source: R4b-2 (19 findings: webseed 1-15, S1-S2, T1, P1). Rulings D-070..D-072, D-075(e), D-079. Line numbers are of the post-fix files. `peer_io.rs` was not touched (RF4b-1).

## webseed.rs

| # | finding | result |
|---|---|---|
| 1 | `get_view` url dangles (`CStrTemp` temporary) | applied: new field `base_url_c_str: shim::CStrTemp` owned by the webseed, set in `new`, `get_view` returns its pointer; gap tag removed. DEV webseed.006 |
| 2 | `on_partial_data_fetched`: `&mut` task and webseed live across `use_fetched_blocks`/`on_rejection`/`on_idle` | applied: raw `task` and `webseed` pointers, one place expression per use, no `&mut` local; `use_fetched_blocks`, `request_next_chunk`, `on_rejection`, `on_idle` take raw pointers. DEV webseed.007/.008 |
| 3 | `request_blocks`: `self as *mut Self` reused after `&mut self` | applied: `request_blocks(this: *mut Self, ..)`, `this` used at every use (task ctor, `tasks.insert`, `request_next_chunk`, `set_span`, `publish`) |
| 4 | `publish(&mut self)` live across the callback | applied: `publish(this: *mut Self, ..)`; the peer pointer is `addr_of_mut!((*this).base.base)` (no reference created); callers `got_piece_data`, `on_rejection`, `request_blocks`, the session-thread closure and `on_partial_data_fetched` hold raw pointers. DEV webseed.007 |
| 5 | `use_fetched_blocks`: `&mut self`, `&tr_torrent` local and `&self` session receiver live across `run_in_session_thread` | applied: `use_fetched_blocks(this: *mut Self)`; `tor` is a raw `*mut tr_torrent` copy of `webseed_->tor` used through `(*tor)` at each use; the session call goes through `(*session)` (see S1/S2); the closure calls `tr_webseed_impl::publish(webseed, ..)`. DEV webseed.008 |
| 6 | `request_next_chunk`: `self as *mut Self` handed to the fetch and the closure | applied: `request_next_chunk(this: *mut Self)`; user data and the `on_data_received` closure capture the incoming `this`. `on_data_received` also takes `*mut Self` (same class, not in the review; it reaches `got_piece_data`/`publish`). DEV webseed.008 |
| 7 | SAFETY above deviation tag (webseed.005) | applied: tag, then SAFETY, then code |
| 8 | `base_url`, `connection_limiter`, `tasks` must be `pub` | applied |
| 9 | private consts and methods were `pub` | applied: `TimeoutIntervalSecs`, `MaxConnections`, `MaxConsecutiveFailures`, `IdleTimerInterval`, `use_fetched_blocks`, `on_data_received`, `on_partial_data_fetched` are private |
| 10 | max-size check for `Cache::BlockData` | applied: `assert!(block_size <= BlockSize)` before the allocation (panics as the uncaught `std::length_error` would); DEV webseed.002 corrected (CORRECTION line) |
| 11 | gap tag for `std::ratio<5,1>` | applied (above the `content_` field) |
| 12 | struct pattern vs field reads | applied: `request_next_chunk` uses the struct pattern (as `on_idle`; path `crate::file_piece_map::tr_file_piece_map__file_offset_t` because webseed.cc does not include that header); DEV webseed.003 WITHDRAWN, tag removed |
| 13 | needless `unsafe` around `tr_peerMgrGetNextRequests` | applied: the call is safe; the `unsafe` blocks cover only the two derefs (`&mut *(*this).tor`, `&(*this).base.base`) |
| 14 | derive `Clone` on `tr_webseed_task` | not applied: `StackBuffer` (tr_buffer.rs, out of scope) derives only `Debug`, so `Clone` cannot be derived |
| 15 | anonymous-namespace items are `pub` | applied: `tr_webseed_task`, `ConnectionLimiter`, `tr_webseed_impl`, `makeUrl` are module-private (`tr_webseed_impl__RequestLimit` stays `pub`: nested member type, not flagged) |

Residuals (Miri item, RULEBOOK 12; same as RF4a-2 / RF3d-3): the trait glue `request_blocks`/`ban` and the timer closure still start the chain from `&mut self` / a raw pointer at the module boundary; `tr_session::unique_lock(&self)` (stub signature) returns a guard that borrows the session for its lifetime, so the `lock` local in `use_fetched_blocks`/`on_data_received` holds that shared borrow across the session call until W5 gives `unique_lock` its real signature.

## stubs/session.rs, transmission.rs, stubs/peer_mgr.rs

| # | finding | result |
|---|---|---|
| S1 | `event_base` receiver | applied: `&mut self` (peer_io.rs calls it through `(*self.session_)`, builds unchanged) |
| S2 | `run_in_session_thread` receiver and dropped `Args` pack | applied: `&mut self`, `<Func: 'static, Args: tr_session_thread__Args<Func> + 'static>(func, args)` as `tr_session_thread::run__2`; webseed passes `()` |
| T1 | `tr_block_span_t::new()` + `Default` glue | applied (`#[derive(Default)]` replaced by `new()` and `impl Default`) |
| P1 | `tr_peerMgrGetNextRequests` torrent parameter | applied: `&mut tr_torrent` (R4.13 row 3); re-check at 4f when the real function lands |

Counts: 19 findings, 18 applied, 1 not applied (14), 0 already conforming.

## DEVIATIONS.md (appended, file committed whole per D-061/D-066)

DEV webseed.006, .007, .008; WITHDRAWN webseed.003; CORRECTION webseed.002. session.003 and peer_mgr.002 reasons still hold. UPSTREAM_BUGS.md unchanged.

## Verification

- line-check webseed.rs: OK (2 sections, 550 lines).
- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-RF4b-2.log`): CI PASSED (webseed.rs 93 unsafe / 91 SAFETY, no MISSING; the 2-line difference is the `unsafe fn` lines, whose note sits above the DEV/SAFETY pair as in session_alt_speeds.rs). The tree also held RF4b-1's concurrent peer_io.rs edits. One earlier run failed on a linker error from a concurrent build in the shared target dir and passed on rerun.
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w4-RF4b-2.log`): 421 passed, 0 failed, 9 ignored.
- pass-compare (`ci-logs/pass-compare-p2w4-RF4b-2.log`): 293 expected, 293 passed, 0 failed, 0 missing (7 extra as before).
