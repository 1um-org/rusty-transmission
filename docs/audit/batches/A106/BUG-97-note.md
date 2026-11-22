# BUG-97 note (A106-B97), base 15212a09

## Upstream
Same hazard. upstream/libtransmission/peer-io.cc:278 `auto& [n_bytes_left, is_piece_data] = outbuf_info_.front();` binds references into the deque element; did_write_ is called at :287 and `n_bytes_left -= payload` (:292) and `outbuf_info_.pop_front()` (:295) use the reference afterwards. A callback that clears/pops outbuf_info_ leaves a dangling reference: UB in C++ (use after destroy). The Rust port turns it into a panic (`front().unwrap()` on None).

## Reach (did_write_ registrants)
| registrant | callback | can change outbuf_info_? |
|---|---|---|
| peer_msgs.rs:5156 | tr_peerMsgsImpl::did_write (peer_msgs.rs:4275) | publish(SentPieceData) -> peer_mgr.rs:2456 handler only updates torrent/session upload counters; no io access, no write, no close. Not reachable today. |
| handshake.rs:232 | None | no callback |
| peer_io.rs:2460 | None (can_read only) | no |
| tests (rs03:291 None; rw31c uses did_write that only logs) | log only | no |
Webseed does not use tr_peerIo. Conclusion: NOT reachable today; latent (any future did_write_ that calls io.clear()/close()/reconnect() or write_bytes+pop path, e.g. a peer removed from the SentPieceData event, hits it). Mutators of outbuf_info_: close() peer_io.rs:1253 (via clear()/reconnect()), write push :1956, pop in did_write_wrapper itself.

## Test
crates/libtransmission/src/tests/bug97_regress.rs `bug97_did_write_callback_empties_queue_does_not_panic`: io over a UnixStream, did_write_ callback calls `(*io).clear()` (empties outbuf_info_), `write_bytes(10)` + `flush(TR_UP)` on the session thread under catch_unwind (panic resumed on the test thread, no abort). Base result (BUG-97-base-fail.log): panic at peer_io.rs:1374:88 `called Option::unwrap() on a None value`.

## Proposed fix (1:1 shape, peer_io.rs did_write_wrapper loop, lines 1349-1380 on base)
After the callback, re-read the front and leave the loop if it is gone:
- keep before the callback: `let is_piece_data = front.1; let payload = min(front.0, bytes_transferred);` (read once, no later front() for them; the did_write_ call passes the local is_piece_data, replacing line 1367's front().unwrap().1).
- replace lines 1374-1380 by:
```
bytes_transferred = bytes_transferred.wrapping_sub(payload);
let Some(front) = (*this).outbuf_info_.front_mut() else { break; };
front.0 = front.0.wrapping_sub(payload);
if front.0 == 0 { (*this).outbuf_info_.pop_front(); }
```
Upstream has no equivalent check (it is UB there); mark as a deviation line. Semantics when the queue was cleared: remaining bytes_transferred are dropped, matching the loop condition `!empty()`.
