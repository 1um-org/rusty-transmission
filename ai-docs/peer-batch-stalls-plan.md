# Peer batch stalls and ban attribution

1. `on_peer_batch`: collect refill/interest follow-ups per (peer, torrent); run each once after the batch.
2. `sync_peer_interest`: use the cached `WantPlan.wanted` instead of `wanted_pieces`.
3. `pick_requests`: replace linear `contains`/`any` with visiting each boundary block once.
4. `PeerBook::on_event` returns the error without disconnecting; the actor strikes first, so a
   ban records `Banned`, else `ProtocolError`.

Verify: regression tests, `rcheck --plan --base 19ec2c1e`, xtask check/check-dag.
