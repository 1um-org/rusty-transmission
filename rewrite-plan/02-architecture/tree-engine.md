# 02b. `crates/tr-engine` Manifest & Grand Workspace Rollup

**SSOT** for the `crates/tr-engine` `.rs` manifest (`286` `.rs` files, `47,843`L, `W2..W6`; H3 hardening tests in
[tree-engine-hardening.md](tree-engine-hardening.md)) and the Grand Workspace Rollup across all `5+1` crates
(`509` `.rs` files, `85,642`L). For non-engine crate manifests, see [tree-codec-app.md](tree-codec-app.md); for the
`13`-module `ENGINE_RULES` DAG, see [../02-architecture.md](../02-architecture.md).
[Enforcement budgets](enforcement-budgets.md) cap Rust and Markdown files at `300`L, cap Markdown lines at `120`c,
and warn on Rust files above `260`L.

## 1. Grand Workspace Rollup (`5+1` Crates, `509` `.rs` Files, `85,642`L)

| Crate | Path | Kind | Src | Unit | Integ | Total `.rs` | Budget LOC |
|---|---|---|---:|---:|---:|---:|---:|
| `tr-codec` | `crates/tr-codec` | Product lib | 48 | 16 | 15 | 79 | 12,565 |
| `tr-engine` | `crates/tr-engine` | Product lib | 184 | 55 | 47 | 286 | 47,843 |
| `transmission-daemon` | `crates/transmission-daemon` | Product bin+lib | 35 | 15 | 14 | 64 | 9,708 |
| **Product Subtotal** | — | — | **267** | **86** | **76** | **429** | **70,116** |
| `xtask` | `xtask` | Tooling (`publish=false`) | 12 | 3 | 0 | 15 | 2,470 |
| `tr-harness` | `crates/tr-harness` | QA (`publish=false`) | 49 | 3 | 0 | 52 | 12,271 |
| `tr-fuzz` | `fuzz` | Excluded (`publish=false`) | 13 | 0 | 0 | 13 | 785 |
| **Tooling/QA/Fuzz Subtotal** | — | — | **74** | **6** | **0** | **80** | **15,526** |
| **Grand Total** | — | **5+1 crates** | **341** | **92** | **76** | **509** | **85,642** |

## 2. `crates/tr-engine` (`184` src + `55` unit + `47` integ = `286` `.rs`, `47,843`L, `W2..W6`)

Wave totals: `W2` = `47` (`8,860`L), `W3` = `40` (`7,595`L), `W4` = `37` (`7,350`L), `W5` = `59` (`13,545`L),
and `W6` = `1` (`80`L).

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/lib.rs` | Per-wave `#[doc(hidden)] pub mod` (`W2..W5` Phase-A; `W2-A1` holds `Cargo.toml` deps) | W2 | 90 |
| `src/error.rs` | `EngineError` & `TorrentError` (`ConfigCorrupt`, `PrivacyBlocked`, `PathEscape`) | W2 | 135 |
| `src/log.rs` | Single `LogRing` (`Clone` newtype over `Arc`) as `log::Log` (`10k` ring, redact) | W2 | 175 |
| `src/seams/mod.rs` | `EngineSeams` (`ClockMode`, `ManualClock`/`HookRecorder` `Clone`, `0` generics) | W2 | 185 |
| `src/seams/privacy.rs` | `PrivacyProfile` (`UpstreamCompat` def vs `VpnStrict`) & `StorageRoots` | W2 | 155 |
| `src/stats.rs` | Session/cumulative downloaded/uploaded/active byte & timer counters | W2 | 155 |
| `src/spawner.rs` | Sole `JoinSet`/spawn site + `DiskPool(3)`/`DnsProcPool(2)` bounded blocking pools | W2 | 210 |
| `src/disk/mod.rs` | Confined storage facade & bounded disk job request/result types | W2 | 120 |
| `src/disk/confined_fs.rs` | `openat` (`O_DIRECTORY\|O_CLOEXEC`; `VpnStrict`: `O_NOFOLLOW`, `S_ISREG`<=1) | W2 | 220 |
| `src/disk/lock.rs` | ConfigLock, recover_settings_backup, write_settings_atomic (EBUSY .bak/dirfd fsync) | W2 | 240 |
| `src/disk/open_files.rs` | `32`-FD LRU handle table returning `SharedFd` (`Clone` over `Arc<File>`) | W2 | 195 |
| `src/disk/inout.rs` | `std::os::unix::fs::FileExt::{read_at, write_at}` short-I/O loop | W2 | 195 |
| `src/disk/prealloc.rs` | Sparse/full preallocation & `min(quotactl USRQUOTA, fstatvfs)` (`#[cfg(linux)]`) | W2 | 165 |
| `src/disk/cache.rs` | `4 MiB` cache (`64 MiB` `BlockPool` burst ceiling; steady-state `<=66 MiB` RSS) | W2 | 220 |
| `src/disk/pool.rs` | Single-owner `BlockPool` (`64 MiB` ceiling, `90%` watermark) & `TorrentDiskIo` | W2 | 220 |
| `src/disk/relocate.rs` | Cross-FS move with `<hash>.move.pending` journal & atomic `dirfd` swap | W2 | 200 |
| `src/disk/relocate_fs.rs` | Confined dir/stat/prune helpers & `RelocateError` context | W2 | 230 |
| `src/disk/relocate_journal.rs` | `.move.pending` JSON codec & `recover_journal` roll-forward/rollback | W2 | 225 |
| `src/bandwidth/mod.rs` | Hierarchical bandwidth tree (`session -> group -> torrent -> peer`) | W2 | 145 |
| `src/bandwidth/limiter.rs` | `500ms` pulse byte allocator & per-peer/torrent/session caps | W2 | 205 |
| `src/bandwidth/groups.rs` | Named bandwidth groups & `UB-rpcimpl-groupset-001` negative limit guards | W2 | 165 |
| `src/bandwidth/alt_speeds.rs` | Turtle mode schedule using `tr-codec::tzif` local time (`UB-rpc-400` fix) | W2 | 180 |
| `src/torrent/mod.rs` | `Torrent` aggregate, `TorrentId`, and FSM state contract | W2 | 155 |
| `src/torrent/state.rs` | Activity FSM, verified bitfield, dirty flags, status `0` paused parity | W2 | 210 |
| `src/torrent/lifecycle.rs` | Add/start/stop/remove, `.resume` save, and `UB-torrent-002/003` single-owner | W2 | 215 |
| `src/torrent/queue.rs` | Download/seed queues, `queue.json` order, and stall detection | W2 | 190 |
| `src/torrent/verify.rs` | `256 KiB` SHA-1 verifier (`100ms/s` cap, gen barrier `UB-verify-001`) | W2 | 215 |
| `src/torrent/storage_loc.rs` | `set_location`, `rename_path`, file wanted/priority, and `.part` cleanup | W2 | 205 |
| `src/torrent/storage_move.rs` | `set_location`, `LocationIo`, `refresh_current_dir` (`storage_loc` split) | W2 | 220 |
| `src/torrent/limits.rs` | Speed, ratio, idle-seeding limits (`seams, stats, disk, bandwidth` only) | W2 | 185 |
| `src/torrent/peers_stats.rs` | Swarm counters, tracker tier stats, and webseed status fields | W2 | 180 |
| `src/torrent/completion.rs` | Piece completion, `.part` suffix strip, and seed transition | W2 | 195 |
| `src/torrent/magnet_dl.rs` | BEP 9 metadata piece assembly and infohash verification | W2 | 180 |
| `src/net/mod.rs` | Network subsystem facade, socket policy & HTTP/proxy/TLS exports | W3 | 110 |
| `src/net/bind.rs` | Fail-closed v4/v6 bind (`Ipv6V6Only`, `SO_RCVBUF`/`SO_SNDBUF`, `DIFFSERV`) | W3 | 185 |
| `src/net/udp_mux.rs` | `DualUdpSockets` mux (`try_send_to` drop on `WouldBlock`, zero `await`) | W3 | 195 |
| `src/net/udp_errors.rs` | Transient UDP error & family classifier | W3 | 49 |
| `src/net/ip_cache.rs` | `ip-cache` probe & route check (blocked in `VpnStrict`; `UpstreamCompat` default) | W3 | 195 |
| `src/net/dns.rs` | `DnsProcPool(2)`: `DIFF-21` `ToSocketAddrs`, `V4Only` v6 off `DIFF-65`; proxy `DIFF-22` | W3 | 95 |
| `src/net/proxy.rs` | Fail-closed `socks5h://` & `http(s)://` dialer (`socks4/4a/5` fail closed) | W3 | 215 |
| `src/net/proxy_socks.rs` | SOCKS5h ATYP `1`/`4`/`3` request encoder | W3 | 50 |
| `src/net/ssrf.rs` | `10`-hop SSRF (`tr_codec::types::IpCidr`), self-RPC block, `https->http` guard | W3 | 190 |
| `src/net/tls.rs` | `rustls` + `graviola` CPU probe, `SharedTlsConfig` (`Arc`), `CURL_CA_BUNDLE`/sys CA | W3 | 180 |
| `src/net/http_client.rs` | `hyper` HTTP/1.1 client over pinned IP, proxy, `rustls` (no Happy Eyeballs) | W3 | 215 |
| `src/net/http_fetch.rs` | `64M` `Range` fetch, strip `Cookie`/`Auth` on 3xx, no `Referer`, `cookies.txt` | W3 | 205 |
| `src/discovery/mod.rs` | Discovery coordinator & `PrivacyProfile` gates (BEP 27 in both) | W3 | 120 |
| `src/discovery/blocklist.rs` | Blocklist reload, binary search, range merge, and peer IP match | W3 | 180 |
| `src/discovery/dht.rs` | Mainline DHT actor, BEP 27 gate, bootstrap host resolved via `net/dns.rs` | W3 | 195 |
| `src/discovery/dht_table.rs` | Split buckets (`MAX(max_count/2, 8)`), `30d` `20B` ID, `400`-token bucket | W3 | 205 |
| `src/discovery/dht_krpc.rs` | KRPC `ping`/`find_node`/`get_peers`/`announce_peer` handlers | W3 | 195 |
| `src/discovery/dht_search.rs` | DHT search state, pending TIDs & 400-token limit (`dht_krpc` split) | W3 | 275 |
| `src/discovery/dht_persist.rs` | `dht.dat` (`id`, `id_timestamp`, `nodes`), `MaxNodes=300`, `ready>=40` | W3 | 175 |
| `src/discovery/lpd.rs` | BEP 14 multicast LPD (bind-gated in `VpnStrict`, off on private torrents) | W3 | 190 |
| `src/discovery/lpd_socket.rs` | LPD multicast socket & interface bind helper (`lpd` split) | W3 | 120 |
| `src/discovery/portmap.rs` | Port-forwarding loop (`<=2s` unmap on close; `VpnStrict` gated) | W3 | 155 |
| `src/discovery/upnp.rs` | SSDP + SOAP IGD; enforces literal `http://` `controlURL` IP == SSDP IP | W3 | 215 |
| `src/discovery/natpmp.rs` | NAT-PMP UDP/5351 + `/proc/net/route` check (reject `tun*`/`wg*`/`ppp*`/CGNAT) | W3 | 195 |
| `src/discovery/announcer.rs` | Tracker tier scheduler (`20`/tick) & scrape queue | W3 | 215 |
| `src/discovery/announcer_tier.rs` | Tracker tier FSM, stepped backoff & multiscrape (`announcer` split) | W3 | 295 |
| `src/discovery/tracker_http.rs` | HTTP/S announce; omit v4/v6, stepped backoff (`announcer.cc:257-282`) | W3 | 210 |
| `src/discovery/tracker_udp.rs` | BEP 15 UDP tracker (`UpstreamCompat` on w/ proxy; `VpnStrict` off) | W3 | 215 |
| `src/peer/mod.rs` | Peer module exports, `PeerAddr`, `TransportKind` (`Tcp`/`Utp`) | W4 | 115 |
| `src/peer/mgr.rs` | Swarm peer registry, `200`/`50` caps, BEP 40 priority, blocklist filter | W4 | 220 |
| `src/peer/wishlist.rs` | Endgame/rarest-first block selection (`<=32` window, `UB-peer_mgr_wishlist-001`) | W4 | 215 |
| `src/peer/choke.rs` | `10s` rechoke pulse & `4`-pass/`50s` optimistic unchoke rotation (`50s` only) | W4 | 185 |
| `src/peer/pex.rs` | `90s`/`50`-cap `ut_pex` diff engine (disabled on private torrents) | W4 | 170 |
| `src/peer/handshake/mod.rs` | `30s` timeout, pending cap (`64`), TCP/uTP handshake state machine | W4 | 190 |
| `src/peer/handshake/bt.rs` | Drives 68B BT handshake FSM + flags (`tr_codec::wire::handshake_frame`) | W4 | 160 |
| `src/peer/handshake/mse.rs` | MSE: `read_buffer_size()` `usize<=512` pre-`u16` (`UB-handshake-101/102`) | W4 | 215 |
| `src/peer/handshake/mse_io.rs` | MSE buffered async I/O, padding scan `<=512`, RC4 cipher setup (`CD-52`) | W4 | 210 |
| `src/peer/wire/mod.rs` | Stateful peer-wire protocol engine & exports | W4 | 115 |
| `src/peer/wire/inbound.rs` | Inbound BT message dispatch, keepalive, choke, and fast-ext | W4 | 200 |
| `src/peer/wire/outbound.rs` | Outbound frame queue & global `12 MiB` upload credit cap | W4 | 205 |
| `src/peer/wire/ltep_state.rs` | LTEP: reject/drop private `DhtPort` & `ut_metadata` without parsing | W4 | 190 |
| `src/peer/wire/piece_io.rs` | Block request queue, timeouts, cancel, and zero-copy read/write | W4 | 215 |
| `src/peer/utp/mod.rs` | Pure-Rust uTP subsystem & `12 MiB` global in-flight cap | W4 | 140 |
| `src/peer/utp/mux.rs` | UDP CID demux (`25..75ms`); owns `drain_events()` / `utp_read_drained(conn_id)` | W4 | 195 |
| `src/peer/utp/conn.rs` | uTP SYN/FIN/RESET state machine & retransmit timer | W4 | 205 |
| `src/peer/utp/conn_send.rs` | uTP TX scheduling, retransmit loop, and packet emission (`CD-51`) | W4 | 220 |
| `src/peer/utp/reorder.rs` | uTP RX sequence reorder queue & SACK generation (`utp/conn` split) | W4 | 180 |
| `src/peer/utp/congestion.rs` | LEDBAT delay-based cwnd, RTT estimator, and binary MTU probe | W4 | 185 |
| `src/peer/utp/pkt.rs` | uTP v1 header, variable-length peer SACK (`1993`), `1402`/`1232` MTU | W4 | 175 |
| `src/peer/io.rs` | TCP/MSE/uTP pump; calls `utp_read_drained` post rate drain (`UB-peer_io-001..003`) | W4 | 215 |
| `src/peer/io_transport.rs` | Peer transport enum & direct/proxy dialer (`CD-53`) | W4 | 290 |
| `src/peer/webseed.rs` | HTTP BEP 17/19 `Range` webseed downloader via `http_fetch` SSRF guard | W4 | 215 |
| `src/view/mod.rs` | Revision-checked RPC projection cursor (attempt 3 sync snapshot -> `200`) | W5 | 145 |
| `src/view/session_view.rs` | `62`-key `SessionSnapshot` & `session_stats` projection | W5 | 205 |
| `src/view/torrent_scalars.rs` | Scalar `torrent_get` fields projection | W5 | 215 |
| `src/view/torrent_nested.rs` | Nested `files`/`file_stats`/`peers`/`peers_from`/`trackers` views | W5 | 215 |
| `src/view/torrent_progress.rs` | Progress, availability, ETA, ratio, and duration helpers | W5 | 115 |
| `src/view/torrent_trackers.rs` | Tracker list, tracker metadata, and per-tier stat projection | W5 | 200 |
| `src/session/mod.rs` | `Engine`, `EngineHandle` (`cap=64`), `20` `EngineCommand`s, `EngineEvent` | W5 | 140 |
| `src/session/init.rs` | Settings/groups/queue/resume, ConfigLock, `<hash>.move.pending`, ConfigCorrupt | W5 | 205 |
| `src/session/init_torrents.rs` | Restore .torrent/.magnet/.resume & `<hash>.move.pending` (`CD-54`) | W5 | 200 |
| `src/session/shutdown.rs` | `<=8.0s` `DiskPool(3)` drain -> `(CloseReport, ConfigLock)` pre-`shutdown` | W5 | 185 |
| `src/session/settings.rs` | Live settings apply, bind reconfig, and `VpnStrict` policy gates | W5 | 205 |
| `src/session/settings_validate.rs` | Settings patch & profile lock validation helpers | W5 | 113 |
| `src/session/timers.rs` | Coalesced ticks (`500ms` bandwidth, `10s` rechoke, `1m` info, saves) | W5 | 185 |
| `src/session/scripts.rs` | Hook runner: `env_clear()` + direct `execvp` (no `/bin/sh`) + allowlisted vars | W5 | 185 |
| `src/session/on_io.rs` | Disk read/write/verify/relocate completion dispatch | W5 | 195 |
| `src/session/on_io_completion.rs` | Piece/verify/relocate disk I/O completion dispatch (`CD-57`) | W5 | 180 |
| `src/session/on_peer.rs` | Peer wire event dispatch, handshake attach, metadata rx | W5 | 205 |
| `src/session/on_peer_outbound.rs` | Outbound wire queue, upload flush, PEX & request dispatch (`CD-58`) | W5 | 265 |
| `src/session/on_peer_wire.rs` | Peer wire action & storage dispatch helpers (`CD-58`) | W5 | 210 |
| `src/session/mediators.rs` | Bounded bridges to discovery (DHT, LPD, trackers, portmap, blocklist) | W5 | 175 |
| `src/session/listeners.rs` | Fail-closed TCP/UDP peer listener & accept closure wiring | W5 | 170 |
| `src/session/actor.rs` | Single-owner `current_thread` `select!` loop (`4` no-await rules) | W5 | 215 |
| `src/session/actor_commands.rs` | Session reactor command dispatch & job tracking (`actor` split) | W5 | 295 |
| `src/session/actor_dial.rs` | Outbound peer dialing, priming, and block refill (`actor` split) | W5 | 300 |
| `src/session/actor_discovery.rs` | Tracker, HTTP/UDP announce & DHT peer intake (`actor` split) | W5 | 300 |
| `src/session/actor_fetch.rs` | HTTP/blocklist/metainfo fetch queue & SSRF checks (`actor` split) | W5 | 290 |
| `src/session/actor_local.rs` | LPD, portmap, global IP refresh & group updates (`actor` split) | W5 | 295 |
| `src/session/actor_metadata.rs` | BEP 9 magnet metadata piece staging & commit (`actor` split) | W5 | 295 |
| `src/session/actor_mutation.rs` | Session settings reload, save & torrent queue ops (`actor` split) | W5 | 295 |
| `src/session/actor_network.rs` | Reactor network startup, UDP/DHT ingress & reap (`actor` split) | W5 | 300 |
| `src/session/actor_peer.rs` | TCP/uTP accept, handshake scheduling & attach (`actor` split) | W5 | 300 |
| `src/session/actor_persist.rs` | Bounded reactor disk/DNS/HTTP worker pool (`actor` split) | W5 | 295 |
| `src/session/actor_reload.rs` | Locked settings reload and local blocklist replacement (`CD-66`) | W6 | 80 |
| `src/session/actor_settings.rs` | Live session settings validation & listener rebind (`actor` split) | W5 | 300 |
| `src/session/actor_transfer.rs` | Upload disk reads, piece staging & completion (`actor` split) | W5 | 300 |
| `src/session/actor_verify.rs` | Piece SHA-1 verification & layout workers (`actor` split) | W5 | 300 |
| `src/session/actor_view.rs` | Revision-checked `torrent_get` & `session_get` views (`actor` split) | W5 | 295 |
| `src/session/actor_wire.rs` | Wire event apply, bandwidth pulse, rechoke & uTP prune (`actor` split) | W5 | 295 |
| `src/session/cmd_torrent.rs` | Add/remove/start/stop/verify/rename/`set_location` RPC handlers | W5 | 215 |
| `src/session/cmd_torrent_add.rs` | Torrent add request normalization & commit (`cmd_torrent` split) | W5 | 300 |
| `src/session/cmd_torrent_move.rs` | `set_location` staging & relocation dispatch (`cmd_torrent` split) | W5 | 255 |
| `src/session/cmd_torrent_move_job.rs` | Cross-FS relocation worker & commit (`cmd_torrent` split) | W5 | 195 |
| `src/session/cmd_torrent_set.rs` | `torrent_set` validation & peer/speed limits (`cmd_torrent` split) | W5 | 270 |
| `src/session/cmd_torrent_source.rs` | Magnet/file/URL torrent source ingestion (`cmd_torrent` split) | W5 | 265 |
| `src/session/cmd_torrent_storage.rs` | `rename_path`, remove & storage mutation (`cmd_torrent` split) | W5 | 235 |
| `src/session/cmd_torrent_storage_job.rs` | Async delete/rename disk worker (`cmd_torrent` split) | W5 | 250 |
| `src/session/cmd_torrent_trackers.rs` | Tracker add/replace/remove mutation (`cmd_torrent` split) | W5 | 280 |
| `src/seams_tests.rs` | Unit tests: `EngineSeams`, `PrivacyProfile`, and `LogRing` (`log::Log`) | W2 | 170 |
| `src/disk/disk_confine_tests.rs` | Unit: O_NOFOLLOW, dir nlink>=2, S_ISREG<=1, EBUSY .bak, ConfigCorrupt | W2 | 200 |
| `src/disk/disk_confine_io_tests.rs` | Unit: `OpenFiles` LRU/upgrade, `inout`, `prealloc`, `disk_space` | W2 | 100 |
| `src/disk/disk_cache_tests.rs` | Unit: `4 MiB` cache flush, `FileExt` short I/O, `quotactl`, move journal | W2 | 185 |
| `src/disk/disk_relocate_tests.rs` | Unit: same-FS rename, `relocate_cross_fs`, journal recovery | W2 | 245 |
| `src/bandwidth/bandwidth_tests.rs` | Unit tests: token allocation, groups, midnight-crossing schedules | W2 | 180 |
| `src/bandwidth/bandwidth_schedule_tests.rs` | Unit: `alt_speeds` schedule, TZ, Sat->Sun wrap, clamp | W2 | 130 |
| `src/torrent/torrent_core_tests.rs` | Unit: FSM, status `0` legacy pause, `queue.json`, SHA-1 verify | W2 | 185 |
| `src/torrent/torrent_core_verify_tests.rs` | Unit: SHA-1 verify, throttle, legacy `.resume`, shutdown | W2 | 235 |
| `src/torrent/torrent_tests.rs` | Unit tests: `set_location`, `.part` strip, limits, stats, BEP 9 assembly | W2 | 200 |
| `src/torrent/torrent_storage_tests.rs` | Unit: `set_location`, `rename_path`, `.part`, metadata | W2 | 285 |
| `src/net/bind_ip_tests.rs` | Unit: fail-closed binds, `Ipv6V6Only`, `udp_mux` `WouldBlock`, `ip-cache` | W3 | 180 |
| `src/net/net_ssrf_tests.rs` | Unit: `DnsProcPool`, `socks5h`/`http` bypass, fail-closed proxy, self-RPC | W3 | 185 |
| `src/net/http_tls_tests.rs` | Unit tests: CPU-floor probe, `CURL_CA_BUNDLE`+PEM, header strip, `64M` cap | W3 | 180 |
| `src/discovery/dht_tests.rs` | Unit: split buckets, `dht.dat` `ready>=40`, `MaxNodes=300`, private gate | W3 | 195 |
| `src/discovery/lpd_portmap_tests.rs` | Unit: LPD privacy, UPnP `controlURL` check, NAT-PMP route guard | W3 | 195 |
| `src/discovery/tracker_tests.rs` | Unit tests: blocklist match, backoff, `&ipv4` omit, UDP/proxy matrix | W3 | 190 |
| `src/discovery/tracker_transport_tests.rs` | Unit: HTTP/UDP tracker wire & proxy (`tracker_tests` split) | W3 | 240 |
| `src/peer/wishlist_tests.rs` | Unit tests: rarest-first, endgame, `50s` optimistic rechoke, PEX privacy | W4 | 190 |
| `src/peer/handshake/handshake_tests.rs` | Unit: BT, 768b MSE DH, RC4, rx `usize<=512` pad bounds | W4 | 185 |
| `src/peer/handshake/handshake_mse_tests.rs` | Unit: MSE 4-step RC4, modes, `IA`, auto-detect (`CD-44`) | W4 | 270 |
| `src/peer/handshake/handshake_bounds_tests.rs` | Unit: `<=512` resync, `DhPool`, reconnect (`CD-44`) | W4 | 250 |
| `src/peer/wire/wire_tests.rs` | Unit tests: private BEP 27 block, `12M` upload cap, and `piece_io` | W4 | 195 |
| `src/peer/wire/wire_outbound_tests.rs` | Unit: global `12 MiB` `UploadCredit` & zero-copy flush (`CD-44`) | W4 | 100 |
| `src/peer/wire/wire_piece_tests.rs` | Unit: `PieceIo` boundary assembly & `BlockPool` (`CD-44`) | W4 | 190 |
| `src/peer/utp/utp_tests.rs` | Unit tests: uTP SYN/FIN, reorder, LEDBAT, variable SACK, drain, `12M` cap | W4 | 195 |
| `src/peer/utp/utp_mux_tests.rs` | Unit: `Mux` round-trip, reset, zero-window drain, `>3000` cap (`CD-44`) | W4 | 275 |
| `src/view/view_tests.rs` | Unit tests: attempt-3 sync snapshot (`200`) and all `62` + `80` fields | W5 | 170 |
| `src/view/view_session_tests.rs` | Unit tests: 62-key session snapshot, stats, and group limits | W5 | 170 |
| `src/view/view_torrent_tests.rs` | Unit tests: 80-field torrent object/table and magnet sentinels | W5 | 280 |
| `src/session/session_core_tests.rs` | Unit: `init`, `<=8s` stop + `ConfigLock`, timers, `env_clear` | W5 | 185 |
| `src/session/session_lifecycle_tests.rs` | Unit: close, hook env, `on_io`, shutdown barrier (`CD-44`) | W5 | 285 |
| `src/session/session_tests.rs` | Unit: `SessionActor` inbox, `cmd_torrent`, `on_io`/`on_peer` mediators | W5 | 200 |
| `src/session/session_commands_tests.rs` | Unit: RPC dispatch, add/set/remove (`session_tests` split) | W5 | 275 |
| `src/session/session_peer_tests.rs` | Unit: uTP window, mailbox FIN, late wire (`session_tests` split) | W5 | 180 |
| `src/session/session_privacy_tests.rs` | Unit: `VpnStrict` path/URL/hook reject (`session_tests` split) | W5 | 75 |
| `tests/disk_cross_open.rs` | Integ: openat, F_OFD_SETLK, .move.pending, EBUSY .bak/dirfd, ConfigCorrupt | W2 | 180 |
| `tests/disk_cross_open/relocate.rs` | Integ: Linux `/dev/shm` cross-FS, `relocate_cross_fs`, journal | W2 | 180 |
| `tests/disk_cross_open/settings.rs` | Integ: settings recovery `Cases 1..8` & `EBUSY` pinned inode | W2 | 205 |
| `tests/tracker_local.rs` | Integ tests: local HTTP tracker & `socks5h` mock (`CD-44`) | W3 | 230 |
| `tests/tracker_local/tls_tests.rs` | Integ tests: HTTPS tracker & `VpnStrict` IP omit (`CD-44`) | W3 | 105 |
| `tests/tracker_local/udp_tests.rs` | Integ tests: BEP 15 UDP tracker & proxy block (`CD-44`) | W3 | 150 |
| `tests/dht_local.rs` | Integ tests: local 40-node DHT bootstrap & `dht.dat` save | W3 | 245 |
| `tests/dht_local/privacy_tests.rs` | Integ tests: BEP 27 suppression & `VpnStrict` (`CD-44`) | W3 | 140 |
| `tests/portmap_ssrf.rs` | Integ tests: spoofed SSDP `controlURL` & NAT-PMP tunnel rejection | W3 | 180 |
| `tests/webseed_redirect.rs` | Integ tests: `net::http_fetch` `Range` fetch + `3xx` SSRF/downgrade | W3 | 240 |
| `tests/peer_handshake_mse.rs` | Integ tests: loopback TCP & MSE peer piece exchange & rechoke | W4 | 190 |
| `tests/peer_handshake_mse/scheduler_tests.rs` | Integ: `50s` rechoke & BEP 17/19 webseed (`CD-44`) | W4 | 230 |
| `tests/utp_loopback.rs` | Integ tests: loopback uTP transfer & variable SACK recovery | W4 | 185 |
| `tests/utp_loopback/network.rs` | Integ: Kernel/Relay UDP loopback & `utp_read_drained` (`CD-44`) | W4 | 270 |
| `tests/verify_resume.rs` | Integ tests: multi-file SHA-1 verify, `.part` rename, resume reload | W5 | 175 |
| `tests/verify_resume/legacy.rs` | Integ: legacy status 0 resume, 360s save-if-dirty (`CD-44`) | W5 | 150 |
| `tests/shutdown_barrier.rs` | Integ tests: `<=8s` save-first shutdown & `DiskPool` flush barrier | W5 | 160 |
| `tests/privacy_profiles.rs` | Integ tests: 8-vector `UpstreamCompat` vs `VpnStrict` leak audit | W5 | 205 |
| `tests/privacy_profiles/session.rs` | Integ: VpnStrict session/hooks/confinement audit (`CD-44`) | W5 | 300 |
| `src/seams/env.rs` | Isolated env snapshot helper (H1) | W2 | 95 |
| `src/seams/hooks.rs` | Hook script 30s timeout runner (H1) | W2 | 100 |
| `src/disk/confined_fs/stat.rs` | ConfinedDir fstatat len helper (H1) | W2 | 28 |
| `src/disk/open_files/layout.rs` | Worker ReadyLayout cache by gen (H1) | W2 | 46 |
| `src/torrent/lifecycle/resume_io.rs` | Torrent lifecycle resume helpers (H1) | W2 | 34 |
| `src/torrent/lifecycle/slots.rs` | Short-circuit queue slot check (H1) | W2 | 46 |
| `src/torrent/queue/stall.rs` | Monotonic queue idle/stall helper (H1) | W2 | 64 |
| `src/torrent/state/transitions.rs` | Torrent state transition helpers (H1) | W2 | 128 |
| `src/torrent/verify/cursor.rs` | FD-reusing 1-4M verify span cursor (H1) | W2 | 164 |
| `src/net/http_body.rs` | Bounded HTTP body & streaming helper (H1) | W3 | 137 |
| `src/net/http_caps.rs` | Per-kind HTTP response byte caps (H1) | W3 | 55 |
| `src/net/http_cookies.rs` | Netscape cookie parser & header (H1) | W3 | 104 |
| `src/net/http_pool.rs` | Bounded KeepAlive HTTP/1.1 pool (H1) | W3 | 234 |
| `src/discovery/announcer/sched.rs` | Monotonic BTreeSet announcer sched (H1) | W3 | 154 |
| `src/discovery/announcer/stats.rs` | Read-only tracker stats/error getters | W3 | 82 |
| `src/discovery/announcer_tier/util.rs` | Announcer tier helpers (H1) | W3 | 43 |
| `src/discovery/tracker_udp/pending.rs` | UDP tracker pending tx helper (H1) | W3 | 42 |
| `src/peer/mgr/counts.rs` | 14B PeerSourceCounts & IP strikes (H1) | W4 | 87 |
| `src/peer/mgr/dial.rs` | Cursor-rotated dial candidates (H1) | W4 | 102 |
| `src/peer/handshake/mse/index.rs` | Incremental req2_hash MSE index (H1) | W4 | 54 |
| `src/peer/wire/delivery.rs` | Peer wire piece delivery helpers (H1) | W4 | 40 |
| `src/peer/wire/piece_geom.rs` | PieceIo geometry helpers (H1) | W4 | 47 |
| `src/peer/wire/queued.rs` | Outbound QueuedFrame helper (H1) | W4 | 26 |
| `src/peer/wire/rates.rs` | 20s peer upload/download RateWindow (H1) | W4 | 61 |
| `src/peer/utp/mux/helper.rs` | uTP Reset rate limiter & helpers (H1) | W4 | 35 |
| `src/peer/utp/mux/mux_trait.rs` | uTP mux transport trait split (H1) | W4 | 31 |
| `src/peer/io_utp.rs` | Zero-copy UtpIo stream adapter (H1) | W4 | 142 |
| `src/seams/tests.rs` | Unit: DnsHandle & 30s script timeout (H1) | W2 | 36 |
| `src/spawner_tests.rs` | Unit: DnsProcPool concurrent submit (H1) | W2 | 41 |
| `src/disk/confined_fs/tests.rs` | Unit: ConfinedDir stat_len (H1) | W2 | 63 |
| `src/disk/open_files/tests.rs` | Unit: <=32 FD cap & idle evict (H1) | W2 | 102 |
| `src/disk/prealloc/tests.rs` | Unit: 256 KiB prealloc chunk (H1) | W2 | 91 |
| `src/disk/relocate/tests.rs` | Unit: Verifying journal ENOSPC cleanup (H1) | W2 | 105 |
| `src/bandwidth/limiter/tests.rs` | Unit: rate history step & grant_pulse cap | W2 | 53 |
| `src/torrent/queue/tests.rs` | Unit: 10k queue ops & +10y jump (H1) | W2 | 36 |
| `src/torrent/verify/tests.rs` | Unit: verify FD reuse & straddle (H1) | W2 | 55 |
| `src/net/hardening_tests.rs` | Unit: bind families & SSRF ranges (H1) | W3 | 155 |
| `src/net/http_fetch_tests.rs` | Unit: fetch_kind & streaming file (H1) | W3 | 131 |
| `src/net/http_pool_tests.rs` | Unit: TLS cache, DNS TTL, keep-alive (H1) | W3 | 288 |
| `src/discovery/announcer/tests.rs` | Unit: 10k tick & -1h NTP step (H1) | W3 | 62 |
| `src/discovery/dht_persist/tests.rs` | Unit: oversized dht.dat skip (H1) | W3 | 23 |
| `src/discovery/tracker_udp/ssrf_tests.rs` | Unit: UDP tracker SSRF block (H1) | W3 | 29 |
| `src/peer/mgr/tests.rs` | Unit: 14B counts & 950 troll strikes (H1) | W4 | 84 |
| `src/peer/wire/slow_peer_tests.rs` | Unit: 12 slow peers vs UploadCredit (H1) | W4 | 49 |
| `src/peer/utp/mux/tests.rs` | Unit: uTP throughput & 48-peer ooo (H1) | W4 | 214 |
| `src/session/actor_boot.rs` | H2 session split (H2) | W5 | 87 |
| `src/session/actor_dial_pieces.rs` | H2 session split (H2) | W5 | 30 |
| `src/session/actor_dial_refill.rs` | H2 session split (H2) | W5 | 123 |
| `src/session/actor_discovery_seed.rs` | H2 session split (H2) | W5 | 76 |
| `src/session/actor_fetch_pump.rs` | H2 session split (H2) | W5 | 142 |
| `src/session/actor_layout.rs` | H2 session split (H2) | W5 | 121 |
| `src/session/actor_local_dht.rs` | H2 session split (H2) | W5 | 50 |
| `src/session/actor_metadata_retry.rs` | W2b tick metadata finalize retry | W5 | 66 |
| `src/session/actor_network_ingress.rs` | H2 session split (H2) | W5 | 66 |
| `src/session/actor_peer_catalog.rs` | H2 session split (H2) | W5 | 86 |
| `src/session/actor_rebind.rs` | H2 session split (H2) | W5 | 99 |
| `src/session/actor_transfer_done.rs` | H2 session split (H2) | W5 | 151 |
| `src/session/actor_upload.rs` | W2 upload read scheduling | W5 | 114 |
| `src/session/actor_verify_post.rs` | H2 session split (H2) | W5 | 103 |
| `src/session/actor_view_row.rs` | H2 session split (H2) | W5 | 100 |
| `src/session/actor_view_tests.rs` | Unit: torrent_get chunk, O(1) left, rate, DND (H2) | W5 | 266 |
| `src/session/actor_view_tracker.rs` | H2 session split (H2) | W5 | 71 |
| `src/session/actor_wire_choke.rs` | H2 session split (H2) | W5 | 172 |
| `src/session/actor_work.rs` | H2 session split (H2) | W5 | 157 |
| `src/session/cmd_torrent_trackers_splice.rs` | H2 session split (H2) | W5 | 115 |
| `src/session/cmd_torrent_wire_job.rs` | H2 session split (H2) | W5 | 122 |
| `src/session/init_hash.rs` | H2 session split (H2) | W5 | 84 |
| `src/session/init_layout.rs` | H2 session split (H2) | W5 | 87 |
| `src/session/io_faults.rs` | H2 session split (H2) | W5 | 41 |
| `src/session/layout_queue.rs` | H2 session split (H2) | W5 | 53 |
| `src/session/listeners_pending.rs` | H2 session split (H2) | W5 | 157 |
| `src/session/on_peer_tick.rs` | H2 session split (H2) | W5 | 214 |
| `src/session/peer_strikes.rs` | H2 session split (H2) | W5 | 41 |
| `src/session/scripts_cache.rs` | H2 session split (H2) | W5 | 55 |
| `src/session/shutdown_flush.rs` | W2 shutdown unflushed bit cleanup | W5 | 38 |
| `src/session/shutdown_util.rs` | H2 session split (H2) | W5 | 55 |
| `src/session/timers_webseed.rs` | H2 session split (H2) | W5 | 197 |
| **H3 Hardening (`46` integ)** | **See [tree-engine-hardening.md](tree-engine-hardening.md)** | **W5** | **5,892** |
| **Total (`320`)** | **200 src (32,874L) + 55 unit (9,033L) + 65 integ (9,612L)** | **W2–W6** | **51,519** |

- `src/lib.rs` holds `#![forbid(unsafe_code)]`, exports public API, and registers `#[doc(hidden)] pub mod` per wave
  in `W2..W5` Phase-A cards (`W2-A1` holds full `tr-engine/Cargo.toml` deps). `mse.rs` `PadA..D` & bounds match
  `upstream/libtransmission/handshake.{h,cc}` (`UB-handshake-101/102`); `ltep_state.rs` private `ut_metadata` drop
  matches `peer-msgs.cc:1388-1391`. `peer/utp/mux.rs` owns `drain_events()`/`utp_read_drained()` (`UB-peer_io`).
