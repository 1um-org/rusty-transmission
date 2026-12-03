# 02c. `crates/tr-engine` H3 Hardening Integration Tests (`28` `.rs`, `3,527`L)

Sibling manifest to [tree-engine.md](tree-engine.md) covering Wave H3 regression suites under
`crates/tr-engine/tests/`.

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `tests/hardening_scale.rs` | Integ: 10k/10 TiB/100k-file scale root (H3) | W5 | 22 |
| `tests/hardening_scale/announcer.rs` | Integ: 10k Announcer tick & removal (H3) | W5 | 81 |
| `tests/hardening_scale/common.rs` | Integ: 10 TiB torrent geometry fixtures (H3) | W5 | 55 |
| `tests/hardening_scale/open_files.rs` | Integ: 100k-file <=32 FD & LayoutCache (H3) | W5 | 125 |
| `tests/hardening_scale/queue.rs` | Integ: 10k TorrentQueue mutations (H3) | W5 | 118 |
| `tests/hardening_scale/resume.rs` | Integ: 10 TiB .resume roundtrip (H3) | W5 | 89 |
| `tests/hardening_scale/tib_refill.rs` | Integ: 10 TiB SessionActor::refill_peer (H3) | W5 | 203 |
| `tests/hardening_scale/tib_view.rs` | Integ: 10 TiB torrent_get_page O(1) views (H3) | W5 | 195 |
| `tests/hardening_scale/tib_wishlist.rs` | Integ: 10 TiB Wishlist planning (H3) | W5 | 119 |
| `tests/hardening_adversarial.rs` | Integ: adversarial hardening suite root (H3) | W5 | 28 |
| `tests/hardening_adversarial/addr_policy.rs` | Integ: VpnStrict V6Only & SSRF/blocklist (H3) | W5 | 158 |
| `tests/hardening_adversarial/engine_rst.rs` | Integ: TCP RST keeps Engine alive (H3) | W5 | 172 |
| `tests/hardening_adversarial/handshakes.rs` | Integ: PendingHandshakes 32/32 & <=4/IP (H3) | W5 | 73 |
| `tests/hardening_adversarial/magnet.rs` | Integ: lazy 16K magnet & mismatch reset (H3) | W5 | 133 |
| `tests/hardening_adversarial/peer_uploads.rs` | Integ: Request+Cancel & Choke upload clear (H3) | W5 | 231 |
| `tests/hardening_adversarial/strikes.rs` | Integ: 950/1000 troll StrikeMap ban/evict (H3) | W5 | 145 |
| `tests/hardening_adversarial/upload_credit.rs` | Integ: 12 slow peers vs control frames (H3) | W5 | 103 |
| `tests/hardening_adversarial/utp_isolation.rs` | Integ: 48 unauth uTP <=64K isolation (H3) | W5 | 74 |
| `tests/hardening_adversarial/utp_pair.rs` | Integ: simulated uTP loopback test pair (H3) | W5 | 119 |
| `tests/hardening_adversarial/utp_throughput.rs` | Integ: uTP >>1 MiB/s, Reset cap, Linger (H3) | W5 | 112 |
| `tests/hardening_chaos.rs` | Integ: chaos hardening suite root (H3) | W5 | 23 |
| `tests/hardening_chaos/boot.rs` | Integ: corrupt resume, RolledForward, unmounted (H3) | W5 | 157 |
| `tests/hardening_chaos/cache.rs` | Integ: 16 MiB cache wire_pool_ceiling (H3) | W5 | 132 |
| `tests/hardening_chaos/clock.rs` | Integ: NTP -1h/+10y limiter/announcer/queue (H3) | W5 | 192 |
| `tests/hardening_chaos/common.rs` | Integ: chaos test harness fixtures (H3) | W5 | 139 |
| `tests/hardening_chaos/dnd.rs` | Integ: DND .part/completeness/seed limits (H3) | W5 | 208 |
| `tests/hardening_chaos/dnd_peer.rs` | Integ: DND cancels reqs & drops Interested (H3) | W5 | 173 |
| `tests/hardening_chaos/enospc.rs` | Integ: ENOSPC stops torrent & truthful resume (H3) | W5 | 148 |
| **Subtotal (`28` files)** | **H3 `tr-engine` hardening integration suites** | **W5** | **3,527** |
