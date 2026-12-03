# Hardening Wave DAG (`H1` -> `H2-A` -> `H2-B` -> `H3` -> `H4`)

Rules: Every production `.rs` <= 300L (split into same-owner sibling helpers per `xtask/src/rules_dag.rs`).
Keep `#![forbid(unsafe_code)]`, 0 panics, 0 new `Arc`/`Mutex` outside `rules_safety.rs` `ENG_T`.

## Wave H1 — 7 Parallel Leaf Workers (Disjoint Files; Additive Signatures)
- **H1-1** (`F-01..F-06`) [sonnet-low; haiku ok for `F-01..F-03`]
  Own: `crates/tr-codec/src/{bitfield.rs,metainfo/torrent.rs,metainfo/mod.rs,bencode/decode.rs,resume/codec.rs,compat/mod.rs,compat/rpc_keys.rs}`
  Check: `cargo test -p tr-codec --lib --locked --offline`
- **H1-2** (`F-07..F-10`) [sonnet-low]
  Own: `crates/transmission-daemon/src/{run.rs,config_load.rs,watchdir.rs,rpc/server.rs,rpc/gate.rs,rpc/dispatch.rs,rpc/auth.rs,rpc/codec.rs,rpc/methods/torrent_get.rs,rpc/methods/torrent_add.rs}`
  Check: `cargo test -p transmission-daemon --lib --locked --offline`
- **H1-3** (`F-11..F-14`) [sonnet-low]
  Own: `crates/tr-engine/src/{seams/mod.rs,spawner.rs,net/bind.rs,net/mod.rs,net/ssrf.rs,net/ip_cache.rs,net/dns.rs,net/tls.rs,net/http_client.rs,net/http_fetch.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- net:: && cargo test -p tr-engine --lib --locked --offline -- seams::`
- **H1-4** (`F-15..F-18`) [sonnet-low]
  Own: `crates/tr-engine/src/disk/{cache.rs,open_files.rs,relocate.rs,prealloc.rs,confined_fs.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- disk::`
- **H1-5** (`F-19..F-23`) [sonnet-low]
  Own: `crates/tr-engine/src/{torrent/queue.rs,torrent/lifecycle.rs,torrent/verify.rs,torrent/state.rs,torrent/storage_move.rs,torrent/magnet_dl.rs,bandwidth/limiter.rs,view/torrent_nested.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- torrent:: && cargo test -p tr-engine --lib --locked --offline -- bandwidth::`
- **H1-6a** (`F-24..F-27`) [sonnet-low]
  Own: `crates/tr-engine/src/{discovery/announcer.rs,discovery/announcer_tier.rs,discovery/blocklist.rs,discovery/dht_persist.rs,discovery/tracker_udp.rs,peer/mgr.rs,peer/handshake/mse.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- discovery:: && cargo test -p tr-engine --lib --locked --offline -- peer::`
- **H1-6b** (`F-28..F-29`) [sonnet-low]
  Own: `crates/tr-engine/src/{peer/io.rs,peer/io_transport.rs,peer/wire/mod.rs,peer/wire/inbound.rs,peer/wire/outbound.rs,peer/wire/piece_io.rs,peer/utp/conn_send.rs,peer/utp/conn.rs,peer/utp/mux.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- peer::wire && cargo test -p tr-engine --lib --locked --offline -- peer::utp`
- **H1 Gate (once)**: Cherry-pick `H1-1..H1-6b`, update `tree-*.md` + `task-dag.json` once, run `fmt`, `clippy --workspace --all-targets --locked --offline -- -D warnings`, `xtask check`, `xtask check-dag`, `cargo test --workspace --lib --locked --offline`.

## Wave H2-A — 1 Fast Serial Pre-Split (Unlocks Conflict-Free H2-B)
- **H2-A** [sonnet-low]: Wire shared fields & sibling module decls in `crates/tr-engine/src/session/{mod.rs,actor.rs,actor_network.rs}` (`pending_layouts: VecDeque<TorrentId>`, `restored: BTreeSet<TorrentId>`, `DnsHandle`, `SharedTlsConfig`, `http_in_flight` counters, `peer_strikes`, `active_webseeds`, `dht_cursor`, `mse_index`, `layout_gen`, `BindAddresses` V6Only) + stub sibling files (`session/{layout_queue.rs,io_faults.rs,peer_strikes.rs}` as needed).
  Check: `cargo check --workspace --all-targets --locked --offline`

## Wave H2-B — 5 Parallel Disjoint `session/` Workers
- **H2-B1** (`F-30` actor/listeners + `F-31` + `F-32` persist/shutdown) [sonnet-low]
  Own: `crates/tr-engine/src/session/{actor.rs,listeners.rs,actor_commands.rs,actor_reload.rs,actor_settings.rs,actor_network.rs,init.rs,init_torrents.rs,layout_queue.rs,actor_persist.rs,shutdown.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- session::init`
- **H2-B2** (`F-32` transfer/verify/storage/scripts/mutation) [sonnet-low]
  Own: `crates/tr-engine/src/session/{actor_transfer.rs,actor_verify.rs,on_io.rs,on_io_completion.rs,cmd_torrent_move_job.rs,cmd_torrent_storage_job.rs,cmd_torrent_trackers.rs,actor_mutation.rs,scripts.rs,io_faults.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- session::`
- **H2-B3** (`F-30` actor_peer + `F-33`) [sonnet-low]
  Own: `crates/tr-engine/src/session/{actor_peer.rs,actor_dial.rs,actor_wire.rs,actor_metadata.rs,on_peer.rs,on_peer_wire.rs,on_peer_outbound.rs,peer_strikes.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- session::`
- **H2-B4** (`F-34`) [sonnet-low]
  Own: `crates/tr-engine/src/session/{actor_discovery.rs,actor_fetch.rs,actor_local.rs,timers.rs,mediators.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- session::`
- **H2-B5** (`F-35`) [sonnet-low]
  Own: `crates/tr-engine/src/session/{actor_view.rs,cmd_torrent.rs,cmd_torrent_set.rs}`
  Check: `cargo test -p tr-engine --lib --locked --offline -- session::`
- **H2 Gate (once)**: Cherry-pick `H2-B1..H2-B5`, remove any H1 compat shims, update `tree-*.md` + `task-dag.json` once, run `fmt`, `clippy --workspace --all-targets --locked --offline -- -D warnings`, `xtask check`, `xtask check-dag`, `cargo test --workspace --lib --bins --locked --offline`.

## Wave H3 — 4 Parallel Regression Test Workers (Each File `<= 300L`, Split `_a`/`_b` if Needed)
- **H3-1**: `crates/tr-codec/tests/hardening_codec*.rs` (`F-01..F-06`)
- **H3-2**: `crates/tr-engine/tests/hardening_scale*.rs` (10k bench, 10 TiB `completed_bytes`/`refill`/`.resume`, 100k-file FDs/layout cache)
- **H3-3**: `crates/tr-engine/tests/hardening_adversarial*.rs` (950/1000 trolls, 12-peer `UploadCredit`, `Request+Cancel`, 48-uTP non-cascade, uTP `>> 1 MiB/s`, `PendingHandshakes`, lazy magnet, `RST`, `VpnStrict` V6Only/`::ffff:`)
- **H3-4**: `crates/tr-engine/tests/hardening_chaos*.rs` + `crates/transmission-daemon/tests/hardening_daemon*.rs` (`cache_size_mib=16`, `ENOSPC`, NTP `-1h`/`+10y`, corrupt `.resume`, `SIGHUP` 0-byte & rebind, `RolledForward`, unmounted root, DND/`.part`/completion/limits, `load_torrents`, RPC/watchdir)
- **H3 Gate (once)**: Update `tree-*.md` + `task-dag.json` once; run `cargo xtask tier t1`.

## Wave H4 — Final Verification & Release Gate (Absorbs `W9-C1`; Run ONCE)
1. `cargo xtask tier t1`
2. `cargo xtask tier t2` (all milestones: `rpc-diff`, `disk-compat`, `52`-scen `swarm`, `docker-smoke`, `privacy-netns` `V1..V8`)
3. `cargo xtask image` + `cargo xtask sbom --check`
4. `cargo xtask tier t3` (13x1M libFuzzers 4-way parallel on `nightly-2026-11-10` + native `arm64` 7-run `bench` vs `reference:4.1.4` & `port:ab9000611`; verify `<= 6` threads, `<= 75` steady / `<= 346` peak FDs, RSS caps)
5. Push `origin/rusty-rewrite-impl` (0 trailers), clean temp worktrees/`fuzz/target`/containers, hand off `24h soak` (D-17) & `real-torrent` in `WAITING ON USER`.
