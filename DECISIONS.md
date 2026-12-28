# Decisions

One line per decision. Older decisions live in `rewrite-plan/07-decisions-risks/decisions-adrs.md`.

## Unraid deploy, W2 (2026-12-09, plan `rusty-mediabox-docs/claude/unraid-deploy-plan.md`, approved by agy)

- W2-1 `TR_PEER_PORT_FILE`: a valid port in the file beats `settings.json`, `TR_SETTING_PEER_PORT` and `-p` at load (also on SIGHUP reload); the VPN's forwarded port is the only one peers can reach.
- W2-2 A missing/empty/0/invalid port file never blocks startup: the current port stays and one warning is logged per load, and once per distinct bad value while polling.
- W2-3 Polling is every 5 s through `session-set peer_port` (`rebind_network`); it only reacts to a file change, so a port set by RPC stays until the file changes. A failed rebind is retried each poll and logged once per port. A SIGHUP reload resets the poller to the reloaded port so the file port is re-applied if the reload fell back. The apply runs inside the drive-loop arm (blocks other arms for one rebind, same as `sync_session`).
- W2-4 `transmission-daemon` gets `tokio` `test-util` as a dev-dependency only (already used by `tr-engine`, no lockfile change) for paused-clock poll tests; approved by agy with the W2 plan.
- W2-5 `DaemonError::ConfigUnwritable` becomes `DirUnwritable`, naming owner, mode and the Unraid fix (Docker Safe New Perms / `chown -R 99:100`). `/config` is always checked; `/downloads` and `/watch` only when the merged settings write there, so setups that never use those image volumes keep starting.
- W2-6 IPv6-disabled netns is covered by a docker-smoke case in the Unraid template shape (`container:` netns with `disable_ipv6=1`), not a separate harness.
- W2-7 Publish: native per-arch `cargo xtask image` (keeps the t2 size/user/ELF/SBOM gates), arch tags joined by `buildx imagetools`; amd64 is required (without it no release tag is created or moved), arm64 is skipped with a warning if it fails; arch pushes are tried up to 5 times because GHCR sometimes answers "unknown blob" (2026-12-23). To stay under 96 MiB, arm64 uses size optimization and omits optional glibc gconv modules from the runtime filesystem. The daemon uses UTF-8. External scripts requiring legacy iconv encodings need a separate environment.
- W2-8 Unraid template has no `TZ` variable: Unraid injects `TZ` into every container and a template value would override it.
- W2-9 The daemon serves no web UI (`/transmission/web/` is 404 by design); the template points users at a Transmission remote client on `:9091/transmission/rpc`.
- W2-10 The non-Rust allowlist grows from 32 to 34 (`xtask/src/rules_lines.rs`, `check_dag.rs`, `task-dag.json`) for `.github/workflows/publish.yml` and `unraid/rusty-transmission.xml`; the four new `.rs` files are registered in `task-dag.json`; `tree-codec-app.md` is at its 300-line cap so it gets no rows.

## Docker debug info (2026-12-09, plan `rusty-mediabox-docs/claude/docker-debug-info-plan.md` rev 2, approved by agy)

- DD-1 Only the Docker builder overrides the release profile (`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`, `STRIP=none`, `SPLIT_DEBUGINFO=off`, `RUSTFLAGS=-C link-arg=-Wl,--build-id=sha1`); `Cargo.toml` is unchanged, so local and tr-harness release builds stay as they were.
- DD-2 The builder copies the binary out of the BuildKit cache mount to `/out` before `objcopy --only-keep-debug` and `strip --strip-all`, so the cached `target/` binary is never modified. The shipped binary stays stripped (arm64 already fails the 96 MiB gate, W2-7).
- DD-3 No `-C force-unwind-tables=yes`: the stripped binary keeps `.eh_frame` under `panic = "abort"` on both amd64 and arm64 (checked by the `cargo xtask image` round trip on 2026-12-09; arm64 then fails only the existing 96 MiB gate, W2-7).
- DD-4 `cargo xtask image` exports the `.debug` file from the `FROM scratch AS debuginfo` stage (same `--platform` and `--build-arg`s, so the builder layer is reused) to `target/debuginfo/<arch>/` and runs a round trip in `rust:1.100.0-trixie` (Build-ID equal, `.eh_frame` present, a `transmission_daemon::` symbol resolves to `file.rs:line`); `publish.yml` uploads it with `actions/upload-artifact` v4.6.2 pinned by SHA. Workflow artifacts expire after 90 days; attaching `.debug` files to GitHub Releases on `v*` tags is a follow-up.
- DD-5 The panic hook (`panic_report.rs`) is installed in `main.rs` right after `Cli::parse`, replaces the default hook (printed once), writes one report directly to stderr and, with `--logfile`, appends it to that file; it never uses `log` (no `LogRing` mutex, works at `message-level 0` and before logging starts) and ignores every I/O error so it cannot panic again. The logfile is opened blocking (no `O_NONBLOCK`, unlike `run_logging.rs`) so the report is fully written before the abort; a `--logfile` FIFO with no reader would block the crash, which the plan accepts. No `RUST_BACKTRACE` in the image: the hook always captures and prints `{:#}` raw frames.
- DD-6 `load_base` comes from `/proc/self/maps` without `unsafe`: the lowest mapping of `/proc/self/exe` at file offset 0, read before the backtrace capture; anything else prints `load_base=unknown`.
- DD-7 `tr-engine` re-exports `build_commit` so the daemon reuses the one commit sanitizer without reaching into `tr_engine::stats`.
- DD-8 The subprocess test panics with `assert!(black_box(false), ..)` because `clippy::panic` (which also covers `panic_any`) may not be silenced. `xtask/src/main.rs` (300/300) drops one blank line to declare `image_debug`.

## tr-engine chaos flake (2026-12-09, approved by agy)

- F-1 Root cause of the intermittent `hardening_chaos` `memleak_session::remove_churn_and_recently_active_window_stay_clean` failure: after verify finishes the torrent already reports Running/seeding, while `refresh_verified_paths` still holds its `work.torrent_jobs` slot off-reactor; a `torrent_remove` in that window failed `Busy`. Load widened the window.
- F-2 `torrent_remove` now queues (FIFO, bounded by `ENGINE_COMMAND_CAPACITY`, `Busy` only when full) while a state save is pending or any selected torrent holds a `torrent_jobs` slot, generalising the existing save-time deferral (`actor_remove.rs`). Queued removes are re-submitted after every completion when not saving; still-blocked ones queue again.
- F-3 Selections that match no torrent (including unparseable `ids`) change no state, so they run at once, even
  while a save is pending. Closing answers every queued remove with `Closed` (submit while closing, and a drain
  after `settle_jobs`).
- F-4 Follow-up, out of scope: `torrent_set_location` and `rename_path` still return `Busy` during the same post-verify window; give them the same deferral if clients hit it.
- F-5 Amendment (agy-approved with conditions): a queued remove fences its torrents (`work.remove_fence`): wire
  flushes, metadata staging/retry, verify start and step continuation (pauses between steps), and other torrent
  disk mutations (`set_location` with or without `move`, `rename_path`: `Busy`) take no new `torrent_jobs` slot for them, so the held job
  finishes and the remove runs. A later remove of a fenced torrent queues behind the earlier one.
- F-6 A queued remove still blocked 10 s after it was first queued (engine clock, kept across re-queues) is
  answered `Busy`, as before queueing. Expiry runs on the peer tick, also while saving; it re-submits the rest,
  re-arms the wire flush and resumes verify
  (so does any drain). A wall clock stepped backwards counts as expired, so the wait stays bounded.
  Side effects within the bound: a fenced head of the verify queue delays other verifies, fenced cached blocks
  are not evicted, and a remove of all torrents queued during a save fences every torrent.
- F-7 On save completion queued removes run before a deferred reload. FIFO holds among queued removes only; a
  new unfenced, unblocked remove runs at once, and a queued selection is re-evaluated at drain time.
- F-8 Follow-up: cancelling a running verify for a queued remove (today it pauses at the next step boundary).

## tr-engine flakes after the temp-root fix (2026-12-10, approved by agy)

- TF-1 `dht_bootstrap_tests::unreachable_resolved_seed_triggers_periodic_dns_refresh`: bootstrap DNS resolves in
  the real-time `DnsProcPool` while the test drives a paused clock; a lookup still pending at the next maintenance
  tick rightly skips the refresh. Test-only fix: `cfg(test)` `DhtCmd::DnsPending` + `settle_dns` before each jump.
- TF-2 Resolves F-4 (`sweep_p0_p1` flake: `set_location` right after the completion move, whose wire-disk job
  still held the `torrent_jobs` slot). The remove queue becomes a per-torrent disk-mutation queue
  (`actor_remove.rs` → `actor_disk_queue.rs`): `torrent_set_location` (with or without `move`) and
  `torrent_rename_path` queue like `torrent_remove` (FIFO, bounded, fence, 10 s then `Busy`, `Closed` on close)
  instead of failing `Busy` at once. They still run through their usual paths once admitted.
- TF-3 A queued mutation also waits while a selected torrent is moving (`pending_move_torrents`), so a mutation
  queued behind a `set_location` with `move` cannot run beside it and fail `Busy` (relocating). A fresh mutation
  during a client's move now waits up to 10 s instead of failing at once.
- TF-4 Only removes wait for a pending state save; `set_location` and `rename_path` run during saves, as before.
- TF-5 (agy) The initial submit checks both `slot_taken` and the active fence, and a drain clears the fence then
  rebuilds it in order, so a later mutation of a fenced torrent always queues behind the earlier one.
- TF-6 Follow-up: `rename_path` still answers `Busy` while a verify of the torrent is paused between steps.
- TF-7 `sweep_daemon` / `healthcheck` tests: on macOS an accepted socket inherits `O_NONBLOCK` from the
  non-blocking test listener, so its read timeout was ignored (os error 35). Test-only fix: clear the flag after
  each accept.
- TF-8 `peer_port: 0`: TCP IPv6 and UDP reuse the port the OS picked for IPv4 TCP, which can already be held
  (os error 48). `session/peer_sockets.rs` drops the partial set and binds again from a fresh ephemeral port, up
  to 16 times. A fixed port fails on `AddrInUse` as before.

## GitHub CI removed (2026-12-10, per Adriano, approved by agy)

- `.github/workflows/ci.yml` is deleted; `.github/workflows/publish.yml` (image publish) is unchanged.
- The gate is local-only: `cargo fmt --all -- --check`, `cargo xtask check`, `cargo xtask check-dag`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --locked`.
- The non-Rust allowlist goes from 34 to 33 files (`rules_lines.rs`, `check_dag.rs`, `task-dag.json`).

## /run/vpn as a Docker named volume (2026-12-10, approved by agy)

- The Unraid template mounts `/run/vpn` from the Docker named volume `rusty-vpn-run`
  (`--mount type=volume,src=rusty-vpn-run,dst=/run/vpn,readonly,volume-nocopy` in ExtraParams)
  instead of the host folder `/mnt/user/appdata/rusty-vpn-sidecar/run`.
- Why: Unraid created that folder as `99:100` `0755`, and the sidecar (root with only `NET_ADMIN`)
  could not write `forwarded_port` there (tower). The sidecar template mounts the same volume
  read-write; a fresh named volume is `root:root 0755` and the port file is `0644`, readable by 99:100.
- `volume-nocopy` stops this image from seeding a fresh volume with its own `/run/vpn` ownership if
  it ever ships one and starts first. Rationale and rejected alternatives: rusty-vpn-sidecar `DECISIONS.md`.

## `vpn-netns` privacy profile (2026-12-10, approved by agy)

- New profile `vpn-netns` (`PrivacyProfile::VpnNetns`): `vpn-strict` everywhere (`is_strict()`), except
  that DHT may run on unspecified bind addresses and `dht_enabled` defaults to `true` when settings.json
  has no value. The Unraid template and `docker/daemon/compose.vpn.yaml` use it.
- Why: `vpn-strict` turns DHT off unless a bind address is explicit, and the sidecar setup has none (the PIA
  tun IP changes on every reconnect). Trackers were then the only peer source; torrent.ubuntu.com returns a
  single BitTornado super-seeder, so downloads stalled after one piece. Inside the sidecar's netns the
  tunnel is the only route and the kill switch is verified, so DHT cannot leak.
- Still blocked: LPD and UPnP/NAT-PMP (need an explicit bind), cookies, IP check, blocklist fetches.
  `dht_enabled=false` and a `proxy_url` still turn DHT off.
- Upgrade: a settings.json written under `vpn-strict` keeps `dht-enabled: false`; the template sets
  `TR_SETTING_DHT_ENABLED=true`, which overrides the file at start. Telemetry `meta.privacy_profile` gains
  `"vpn_netns"` (additive, `schema_version` stays 1).
- Rejected: binding to the tun IP under `vpn-strict` (breaks on every reconnect).

## Re-join the VPN sidecar after it restarts (2026-12-10, approved by agy)

- The daemon shares rusty-vpn-sidecar's network (`--network container:`); a sidecar restart gives the
  sidecar a new namespace and leaves the daemon in the old one, which stays drop-all (no leak, offline).
- The sidecar writes its namespace id (`net:[<inode>]`) to `netns` beside `TR_PEER_PORT_FILE`. The port
  file poller (5 s) compares it with `readlink /proc/self/ns/net`; after 2 mismatching polls in a row
  `next_port` returns an error and the drive loop stops like a fatal engine error (clean session close,
  non-zero exit), so `--restart=unless-stopped` (now in the Unraid template) re-joins the new namespace.
- A missing, empty or unreadable `netns` file, or no `/proc` (macOS), skips the check, so older sidecars
  and plain setups behave as before. The check rides on the port file poller, so it needs
  `TR_PEER_PORT_FILE` set (the template says so); a relative path has no folder and skips it too.
- Only a sidecar *restart* recovers on its own: Docker stores `--network container:` as the sidecar's
  container id, so after a recreate or update the restart fails until the daemon is re-applied in Unraid. No new env var. The logic stays in `peer_port_file.rs`; `run.rs`
  is at the 300-line cap, so its select arm only maps the `Result` (`apply_opt` keeps it one line).

## Telemetry fixes wave-00 (2026-12-21)

- Split `dht_table.rs`/`dht_krpc.rs`/`actor_local_dht.rs`/`actor_dial.rs`/`run.rs` into flat siblings (`dht_peers.rs`, `dht_maint.rs`, `actor_dht_state.rs`, `actor_seed_cooldown.rs`, `run_probe.rs`) so all touched `.rs` files stay `<= 250L` with zero `super::super::` and zero `pub(crate)`.
- Added `#[derive(Default)]` additive `Telemetry` fields + `io_bytes_available` + `rss_ring_hour` while keeping all 8 `DisconnectReason` slots and the 2-string allowlist (`build`, `privacy_profile`) intact; added `DnsHandle::clear(&self)` for network-rebind invalidation in `wave-01`.
- Note: `xtask check` on `a2b25a59` already carried 3 pre-existing violations outside `wave-00` scope (`peer/io.rs` 322L, `docker_smoke_transfer.rs` 311L, `actor_rebind_bind_tests.rs` `super::super::`).

## Telemetry fixes wave-01 (2026-12-21)

- `t01`: Added `DhtCmd::Cancel(InfoHash)` on private metadata transition/stop/remove, suspended idle DHT crawl (`dht_effective_running`), bounded full-table maintenance with recent-probe dedup and independent IPv4/IPv6 budgets, capped global `PeerStorage` at `4,096`, passed `Bytes` packets with fixed `[u8; 8]` TIDs, coalesced `publish()` to 1 s, shared session `DnsHandle`, and called `DnsHandle::clear()` on network rebind.
- `t02`: Added expiring per-torrent outbound cooldown (`5–15m -> 30m`) for confirmed redundant upload-only peers (720 -> 3 dials/hr), stepped dial backoff `[10s, 60s, 5m, 15m, 60m]` (preserving 5 s transient retry for non-timeout `fail_count < 3`), returned `utp_failed` + unconsumed `DhKeypair` to `SessionActor`, skipped outbound `mse_index.clone()`, and redacted banned peer IPs in normal logs.
- `t03`: Replaced static `(2048 / peers).clamp(16, 128)` unproven bursts with a 6-request rate-aware adaptive window (`<= 128`, timeout halving + `2s..16s` backoff, `1–2` block last-peer probe), capped endgame duplicates to `<= 2` copies (oldest/slowest first + immediate `Cancel`), split `dup_completed_block_bytes` vs `late_unrequested_block_bytes` (folded in `peer/mgr/telemetry.rs`), and updated `basic_views_selection.rs` / `tib_selection.rs` to prove peer rate first.
- `t04`: Added `BlockPool::trim_idle` (`512 KiB` / `32`-buffer warm floor after `300s` idle with `shrink_to_fit`, exact `BLOCK_SIZE` recycle) and wired `upload_read_{jobs,bytes}` + `logical_disk_{read,write}_bytes`.
- `t05`: Replaced per-HTTP-job `DnsProcPool::new(2)` with shared `DnsHandle` via `resolve_counted` (`60s` TTL, re-checking family/SSRF/proxy/bind on hits), preserved `HttpStatusError` classes (`4xx`/`5xx`/other), and wired `tracker_outcomes_by_reason` (9 slots) + `tracker_latency_gt500_buckets` (4 slots) drained inside `discovery/telemetry.rs`.
- `t06`: Reused a single HTTP/1.1 connection across `409 -> 200` healthcheck challenges with close fallback and `x-transmission-healthcheck: 1` (counted in `rpc_healthcheck_probes`), moved `--healthcheck`/`--telemetry` to `current_thread` runtime, and redacted forwarded port digits from `peer_port_file.rs` logs.

## Telemetry fixes wave-02 (2026-12-21)

- `wave-02/t01`: Kept `SACK_BYTES 4 -> 8` (`62` OOO bits, BEP 29 `SackMask`) + small-packet OOO cap fix after 8-seed `1392B` lossy benchmarks showed `0.5%/40ms` `729 -> 804 KiB/s` (`+10.3%`, `rx_drops 33 -> 0`, `rto 68 -> 0`) and `0%` regression on `1472B` loopback (`13,212 KiB/s`). Dropped the `1392B` MTU ceiling/recheck cap because baseline `IPV4_MTU=1402` already converges to `1389 <= 1392` with 0 MTU drops while the `1392` cap regressed throughput `-3..15%`.

## Confirmed bug fixes (2026-12-23)

- Release keeps `panic = "abort"`: unwinding would leave a half-dead daemon after a panic in any task, so a disk-job panic is reported by the hook (DD-5), aborts the process and relies on the container restart. The lost-reply path in `actor_transfer_reply.rs` covers a dropped reply and unwinding test builds only.
- A failed wire flush clears `completed_blocks` for every piece whose check did not finish and never for a verified piece. `run_batch` publishes each finished item, so a completed move keeps its result if a later item is lost. A rejected submit reports the full queue.
- Only uTP `ST_STATE` packets count as duplicate ACKs; `DATA` and `FIN` with an unchanged `ack_nr` neither count nor trigger a fast resend, and nothing counts while no packet is in flight.
- `connect_any` limits every address but the last to `budget / (n + 1)`, clamped to 1-5 s; the last has only the outer timeout. HTTP proxy addresses follow the same rule for the TCP connect only, because a TLS, CONNECT or SOCKS handshake may be slow when its target is.
- After a rebind the kept announcer drops in-flight UDP announces, keeps their `Completed`/`Stopped`, and queues `Started` for every announcing torrent so trackers learn the new port. Connection IDs keep counting and proxied dials carry the network generation, so work from the old network never reaches a new peer.
- Close: the settle wait ends early (deadline minus the smaller of 2 s and a quarter of the time left) so a stuck disk job cannot cost the final save. Torrents with such a job have their cached blocks dropped and masked; two saves never overlap. HTTP and UDP tiers release in-flight markers, so `Stopped` goes to the tracker that got the last announce.
- A finished move is saved at once, or within 1 s when a save is running. Between the end of the move and that save a crash still boots from the old folder.
- A move is refused when a destination is one of its own files (nested folders, aliased paths). Recovery removes an old source only if its `ctime` is before the journal's last write; anything else is kept with a warning.
- Removing a torrent fails only while boot could still load it; a later resume deletion or folder sync failure is a warning.
- Piece blame names a peer or a webseed that supplied every block; mixed pieces are blamed by block diff on the good refetch. A webseed that alone served a bad piece pauses, and only a good piece resets its backoff.
- A cached layout moves into its disk job and back, so another torrent's failure cannot drop it. Webseeds use the shared DNS cache.
- Not changed: BEP-15 UDP connect retransmit (the live timeout counts by phase were not readable) and the uTP MTU probe resend (no live evidence).

## Queue stall survives restart (2026-12-25)

- QS-1 A running torrent that is queue-stalled carries `queue_stalled` in its `.resume`. After a restart it starts
  without waiting for a slot and takes none until it moves data. Upstream 4.1.4 resets every idle timer at start,
  so dead downloads fill the slots for `queue_stalled_minutes` and healthy ones show as queued. Upstream ignores
  the extra key. A manual pause clears it. The first restart after the upgrade behaves as before.

## Audit wave 1: bounded serving and telemetry schema v2 (2026-12-27)

- `ut_metadata` is served from an LRU of info dictionaries (8 entries, 8 MiB). At most 2 reads run at once; 64 requests may wait for them, 8 per peer. Rate limits: 32/s (burst 64) per peer, 128/s (burst 256) in total. Anything over is rejected.
- A peer batch and its follow-ups each get 5 ms of wall time. Unread events stay queued; unrun follow-ups are taken in turn by the next batch or timer.
- Queued uploads start before a queued verify, at most 8 in a row.
- `schema_version` 2: `utp_inflight_bytes_*` renamed `utp_buffered_bytes_*`, `disk_jobs_by_kind` grew to 8 (old indices kept), new keys added. Any further shape change bumps it.
- A `netns_rejoin` exit leaves `last-exit-reason` in the config folder; the next boot reports it once and removes it.


## Stable identity for private torrents (2026-12-27)

- Private torrents derive `peer_id` and the tracker `key` from `<config>/peer-identity` (32 random bytes, 0600) and
  the info hash, so a restart updates the tracker's peer row instead of adding one. Public torrents and magnets
  without metadata keep the per-run random pair. Upstream 4.1.4 draws a new id every run.
- An unusable secret file (symlink, directory, hard link, I/O error) is left alone and the run uses an in-memory one.
  Deleting the file changes the identity.
- A magnet that turns out private sends one best-effort `stopped` under the old pair, then `started` under the new one.
- Limit: UNIT3D-style trackers refuse a repeated `started` for a while. It is retried with the normal backoff, which
  can take tens of minutes to get through after a crash, and the old row keeps the old address until then.
- `unraid` and compose stop with a 60 s timeout. The daemon's own grace is 8 s; the rest is headroom.

## Generalized refactor (2026-12-27)

- Adopts `1um/rust` LOC/function-length limits (`rloc` 800/1000 prod, 1000/1500 test, `clippy.toml` `too-many-lines-threshold = 150`) and retires the `xtask` 300-line Rust gate (`rules_lines.rs`) and `check-dag` manifest gate (`check_dag.rs`).
- Magnet promotion retires every tracker URL that accepted an announce (ordered behind any in-flight announce via `Announcer::finish_retired`) and introduces typed `TrackerErrorKind` (`discovery/announcer/tracker_error.rs`).
- `DiskOwnership` (`session/actor_disk_ownership.rs`) encapsulates per-torrent disk job, mutation fence, and move state; `Privacy` (`torrent/state.rs`) models the tri-state privacy predicate.
