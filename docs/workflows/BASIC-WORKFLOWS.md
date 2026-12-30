# Basic & Extreme User Workflows Contract

Canonical minimum-bar workflows, extreme scaling dimensions, anti-blindspot test rules, and intentional divergences
from upstream Transmission `4.1.4` for `transmission-daemon` / `tr-engine`. Every PR, refactor, and hardening wave
must keep **Section 1 (Basic Common Usage)** green end-to-end — basic usage is the absolute minimum.

---

## 1. Basic / Common User Workflows (Absolute Minimum)

### 1.1 Install, Boot & Configuration
- **Cold boot:** Empty `/config`, `/downloads/complete`, `/downloads/incomplete`, `/watch` initializes cleanly,
  creates default `settings.json` (`0o600` when creds set), and reaches healthy RPC (`--healthcheck`) within grace.
- **Identity & perms:** Container runs non-root UID/GID `1000`; mismatched `PUID`/`PGID` fails closed (`exit 1`).
- **Config precedence:** Defaults <- `settings.json` <- `TR_SETTING_*` / `TRANSMISSION_RPC_*` <- CLI flags;
  syntax-corrupt or 0-byte `settings.json`, out-of-range numerics, or invalid numeric CLI flags fail closed (never
  silently drop or partially apply); a wrong-typed scalar in `settings.json` warns and falls back to the default,
  matching `4.1.4`; the warning (daemon log at boot and on reload) names the key and the expected/actual types only,
  never the value.
- **Single-instance lock:** Contended `/config/lock` fails closed; clean exit releases kernel OFD/flock lock.
  A stale Unix RPC socket left by a killed daemon is reclaimed at boot only if it is a socket nobody listens on.
- **Hot reload (`SIGHUP`):** Reloads valid `settings.json`, coalesces bursts, rejects 0-byte/corrupt files safely, and
  re-applies RPC credentials, whitelist, and host-whitelist to the live gate.

### 1.2 Adding & Starting Torrents
- **All ingress paths (paused AND unpaused default):**
  - RPC `torrent-add` via `filename`, base64 `metainfo`, `http(s)://` URL (with optional `cookies` in non-strict),
    and `magnet:?xt=urn:btih:...` (40-hex and 32-base32, `tr=`, `ws=`, `dn=`).
  - Watch directory: `.torrent` and `.magnet` (case-insensitive), `trash-original-torrent-files` delete vs `.added`
    rename, half-written file retry, obeying `start-added-torrents`; transient scan errors are logged and retried
    (the watcher is never disabled); symlinked `.torrent` files are ingested under `UpstreamCompat`, skipped under
    `VpnStrict`.
- **Unpaused add (`paused` omitted or `false`):** Initial verify transitions `Verifying -> Running` and **must**
  queue `AnnounceEvent::Started` so trackers/peers begin immediately with zero manual Stop/Start.
- **Paused add (`paused: true`):** Stays `Stopped` (`status = 0`) until explicit `torrent-start` (queue-respecting)
  or `torrent-start-now` (queue-bypassing).
- **Pre-existing & tampered data:** Adding a `.torrent` whose files already exist on disk verifies and transitions
  to seeding without overwriting existing bytes; starting a paused/completed torrent compares live `FileStamp`
  (`len`, `mtime`, `dev`, `ino`) and unlinked-file checks (`cursor.rs` `m.nlink() > 0`) to trigger tamper rehash.
- **Options honored at add time:** `download-dir`, `files-wanted`, `files-unwanted`, `priority-{high,normal,low}`,
  `labels`, `peer-limit`, `bandwidthPriority`, `sequentialDownload`, `sequentialDownloadFromPiece` (including across
  magnet metadata arrival).

### 1.3 Downloading, Completion & Seeding
- **Block selection:** Honors `dnd` (`files-unwanted`), file priorities (`High > Normal > Low`),
  `sequential_download` (+ `from_piece`), partial-piece completion, and rarest-first; never wastes scans on done DND.
- **Partial files & incomplete dir:** `rename_partial_files` writes `<file>.part` and strips `.part` on file
  completion; `incomplete_dir_enabled` writes in `incomplete_dir` and relocates cleanly to `download_dir` on
  completion (including completion via `torrent-verify` or marking remaining files DND).
- **Completion side effects:** Strips `.part`, moves out of `incomplete_dir`, commits verified pieces before any
  move fault, saves truthful `.resume`, queues `AnnounceEvent::Completed`, fires `script-torrent-done` once.
- **Seeding & limits:** Serves verified pieces only (`checked_pieces`), disconnects redundant seed-to-seed peers
  (LTEP `upload_only` or `HaveAll`), allocates per-torrent upload choke slots, and stops + marks `isFinished = true`
  when `seedRatioLimit` (`seedRatioMode` 0/1/2) or `seedIdleLimit` (`seedIdleMode` 0/1/2) trips; that stop is saved
  paused, stays stopped across restart (`script-torrent-done` fired once), and a later manual `torrent-start` keeps
  running.

### 1.4 User Control Operations
- **`torrent-set`:** All fields take live effect (`[]` expands to all files for `files-wanted`/`files-unwanted`/
  `priority-*`; canonical `ratio_limit` default; trimmed `group`; strict string `labels`; atomic tracker+field apply;
  `peer-limit` applies to the live swarm and per-torrent overrides survive `session-set`; torrents added at runtime
  use `peer-limit-per-torrent`).
- **`torrent-get`:** Populates live `rateDownload` / `rateUpload`, `session-stats` `downloadSpeed` / `uploadSpeed`,
  `activityDate`, `peers`, `trackerStats`, `error`/`errorString`, `eta`/`etaIdle`, `recheckProgress`,
  `metadataPercentComplete`, `desiredAvailable`, `availability`, `isFinished`, `isStalled`, `manualAnnounceTime`,
  `peerLimit`; supports `ids` (all, int/hash list in `O(|ids|)`, `"recently-active"`) and `format` (`objects`/`table`).
- **`torrent-set-location`:** `move: true` relocates data (same-fs rollback + cross-fs journal) and updates paths;
  `move: false` repoints `download_dir` and triggers `request_verify` so stale bitfields never seed zeroes; on a
  failed or rolled-back `move: true`, pre-existing destination files stay byte-identical and sources stay intact
  (a successful move may replace same-named files). Crash leftovers may remain as `.tr-reloc.*.tmp` / `.bak`
  siblings and are never auto-deleted.
- **`torrent-rename-path`:** Renames single-file, multi-file root, subdir, leaf, or `.part`; returns error
  (`AlreadyExists`) on collision without mutating `resume.filenames`.
- **`torrent-remove`:** Disconnects peers, queues `AnnounceEvent::Stopped`, removes `.torrent`/`.resume`/`.magnet`;
  with `delete-local-data: true`, deletes torrent files (incl. `.part`/`incomplete_dir`) and prunes empty torrent
  subdirs without touching unrelated user files; a failed remove leaves the torrent announcing normally.
- **Queue & utility RPC:** `queue-move-{top,up,down,bottom}`, `torrent-verify`, `torrent-reannounce`,
  `group-{set,get}`, `free-space`, `port-test`, `blocklist-update`, `session-close`.
- **Control during a flush:** `torrent-start`/`torrent-stop`, `queue-move-*` and `torrent-set` are not rejected as busy
  while a disk flush is in flight (still rejected while the torrent is relocating); `torrent-verify` stays strict and
  is rejected as busy until the flush has landed.

### 1.5 Bandwidth, Groups & Alt-Speed
- **Precedence:** Session / alt-speed, group (`honorsSessionLimits`), and per-torrent limits enforce aggregate caps
  across **all** `N >= 2` active peers (never `N * limit`).
- **Zero means paused:** Enabled `speed-limit-{down,up} = 0` or `alt-speed-{down,up} = 0` grants `0 B/s` (paused),
  never unlimited; disabled limit = unlimited.
- **Scheduled alt-speed:** `alt-speed-time-enabled` toggles automatically on live minute boundaries (incl. midnight
  wrap and weekday mask) while the daemon runs.
- **Restart parity:** Restored torrents re-attach to `BandwidthTree` at boot so per-torrent limits, groups, and
  priorities remain enforced immediately after restart.

### 1.6 Networking, Discovery & Privacy
- **Dual-stack & proxies:** HTTP dialing falls back `AAAA -> A` across permitted addresses; configured loopback/LAN
  proxies (`socks5h://127.0.0.1:9050`, VPN sidecar) work for HTTP fetches in `VpnStrict` while keeping target SSRF
  blocks; SOCKS5h emits ATYP 4 for IPv6 literals.
- **Trackers & webseeds:** HTTP/HTTPS (redirects, query `?passkey`, gzip, chunked, compact/peers6/dict), BEP 15 UDP
  (v4/v6), BEP 19 webseeds (multi-file ranges, `256 KiB` cap, fail-fast on `200 OK`; `4 MiB` announce cap).
- **Discovery & transport:** DHT, LPD, PEX (private-torrent `BEP 27` gated), MSE/PE (`required`/`preferred`/
  `allowed`), uTP + TCP fallback, O(log n) blocklist (incl. `::ffff:` IPv4-mapped).
- **Live `session-set`:** Toggling `dht-enabled`, `lpd-enabled`, `port-forwarding-enabled`, `peer-limit-global`,
  `peer-limit-per-torrent`, `trash-original-torrent-files`, and `anti-brute-force-*` applies live without restart.

### 1.7 RPC Protocol, Auth, Persistence & Shutdown
- **Dialects & security:** Both JSON-RPC 2.0 (`snake_case`) and Legacy Tr4 (`kebab-case`/`camelCase`); `409` CSRF
  header, `401` Basic Auth (passwords containing `:`), `OPTIONS` CORS preflight before auth, `403` whitelist/lockout
  (`threshold >= 1`), `421` host check, Unix socket (`unix:/path`, mode `0750`), resilient transient `accept()` retry.
- **Truthful persistence & restart:** Periodic `360s` saves and graceful `SIGTERM` (`<= 8s`) mask/clear unflushed
  `BlockCache` and unsettled move blocks from `.resume` so crashes never seed zeroes; boot and live start check file
  existence, `m.nlink() > 0`, size, `mtime`, and inode `FileStamp` against stored metadata to re-verify changed/missing
  files; transient unreadable `.resume` is never overwritten with a blank one; `stats.json`, `queue.json`,
  `bandwidth-groups.json`, `dht.dat` round-trip.

### 1.8 Telemetry Export (Schema v2, Zero-PII, Zero `/config` Writes)
- **CLI export:** `docker exec <container> transmission-daemon --telemetry > telemetry-$(date +%F).json` prints one
  pure JSON document on stdout (exit `0`) over TCP or `unix:` RPC; `TR_AUTH` supplies credentials when
  `rpc-authentication-required` is set. It reads `settings.json` (or the XDG user-dir config) read-only via `cli_settings.rs` and performs zero writes
  under `/config`.
- **HTTP export:** `GET {rpc_url}telemetry` (default `/transmission/telemetry`) passes the full RPC gate: Basic Auth
  (`401`), IP whitelist (`403`), Host whitelist (`421`), `409` CSRF (`X-Transmission-Session-Id`), and ABF lockout;
  success is `200 application/json`. Every telemetry response (`200`, `401`, `403`, `409`, `421`, `405`, `503`)
  carries `Cache-Control: no-store`. Over TCP the Host whitelist is enforced on telemetry **even when Basic Auth
  succeeds** (`421`), unlike `POST rpc` where valid Basic Auth skips it (upstream parity); Unix sockets bypass
  TCP Host/IP checks as for RPC.
- **Schema v2:** `meta.schema_version == 2` with `meta`, `process`, `reactor_disk`, `transport`, `swarm`, `discovery`,
  `network_privacy`, and `rpc` sections; every leaf is a `u64`, an array of `u64`, or `meta.{privacy_profile,
  build_commit}`. No torrent names, info-hashes, paths, peer addresses, or credentials are exported.
- **Telemetry coverage (within frozen Schema v2):**
  - `meta`: `build_commit` (`"unknown"` or `7..=12` lowercase ASCII hex from compile-time `TR_GIT_COMMIT`),
    `boot_unix_s` (fixed once at boot), `uptime_s`, `captured_unix_s`, `torrents_*` (`stalled` is the idle share of
    `downloading`), and 7 live config scalars
    (`cfg_peer_limit_global`, `cfg_peer_limit_per_torrent`, `cfg_cache_size_mib`, `cfg_upload_slots_per_torrent`,
    `cfg_encryption_mode` [`0=clear`, `1=preferred`, `2=required`], `cfg_utp_enabled`, `cfg_dht_enabled`).
  - `process`: `/proc/self/status` single-pass `rss_anon_kib_{now,peak}` (`RssAnon`), `rss_file_kib_now` (`RssFile`),
    `vm_hwm_kib` (`VmHWM`), `vm_swap_kib_now` (`VmSwap`), and `ctxt_switches_{voluntary,nonvoluntary}`; capped
    `/proc/self/io` `io_{read,write}_bytes` (`0` when unreadable; `io_read_errno` says why, and `logical_disk_*` stays
    valid); `task_ctxt_switches_*` (sum over live threads, so not monotonic) and `clk_tck` for `cpu_*_ticks`;
    `prev_exit_reason` (`1` = `netns_rejoin`); heap attribution gauges (`mem_metainfo_bytes`,
    `mem_torrent_buffers_bytes`, `mem_block_pool_bytes`, `mem_peer_buffers_bytes`, `mem_peer_mgr_bytes`,
    `mem_blocklist_bytes`); 48-hour min/max RSS rings.
  - `reactor_disk`: `reactor_busy_ms` (active `select!`-arm wall time), `reactor_wakeups` / `reactor_empty_wakeups`
    (select wakeups and no-op wakeups), `block_cache_bytes_{now,peak}`,
    `block_cache_{hits,misses,evictions}` (`BlockCache` is a write-staging buffer drained by `take_torrent_blocks`
    before `checked_pieces` becomes true, so `block_cache_hits == 0` under normal operation while
    `block_cache_misses` counts upload lookups on torrents with other unchecked blocks cached),
    `block_pool_spare_bytes`, `piece_hash_read_bytes` (disk bytes read back during completed-piece SHA-1 checks and
    folded into `process.logical_disk_read_bytes`), `disk_pool_throttled_us`, peer batch steps
    `peer_{wire,refill,flush}_us` with `peer_batch_budget_hits`, engine command `command_{queue,exec}_us` (and
    `_max_us`), and `verify_completed_no_data` (part of `verify_completed`).
  - `transport`: live `peers_{tcp,utp}_now` (`peers_now == peers_tcp_now + peers_utp_now`),
    `utp_buffered_bytes_{now,peak}` (receive and send queues), outbound `dials_{tcp,utp}_{ok,err,timeout}`, and `peer_disconnects_by_reason[8]`.
  - `swarm`: `upload_queue_depth_{now,peak}`, `upload_credit_capped`, `upload_blocks_served`, `unchoked_peers_now`,
    `block_requests_{sent,cancelled,timed_out}`, `peer_snubs`, and `metadata_{serves,serve_bytes,rejects}`.
- **Array indices:** (Full static reference in `docs/TELEMETRY-LEGEND.md` and `TELEMETRY_LEGEND_JSON`.)
  - `process.rss_kib_48h_{min,max}[48]`: 48-hour min/max RSS rings at slot `(unix_s / 3600) % 48` (current slot from
    `meta.captured_unix_s`; stale slots cleared on hour advance, zero-min and clock-regression guarded).
  - `reactor_disk.disk_jobs_by_kind[8]`: `Read` (other), `Verify`, `DurableWrite` (writes and fsync), `Io`,
    `Upload`, `Metadata`, `Layout`, `Sample`.
  - `reactor_disk.disk_{wait,run}_ms_by_kind[48]`: six latency buckets for each of those kinds, kind-major.
  - `swarm.{corrupt_bytes,piece_hash_fail}_by_source[3]`: `peer`, `webseed`, `mixed or unattributed`.
  - `reactor_disk.io_faults_by_kind[4]`: `Read`, `Write`, `Verify`, `Layout`.
  - `*_ms_buckets[6]`: `<=1ms`, `<=5ms`, `<=25ms`, `<=100ms`, `<=500ms`, `>500ms`.
  - `transport.peer_disconnects_by_reason[8]`: `0=idle_timeout`, `1=remote_eof`, `2=io_error`, `3=protocol_error`,
    `4=choke_or_limit`, `5=banned`, `6=duplicate`, `7=stop_or_shutdown`.
  - `network_privacy.ssrf_blocks_by_reason[8]`: `LocalRpc`, `RestrictedProxyHost`, `RedirectLimit`,
    `HttpsDowngrade`, `Nat64Local`, `PrivateAddress`, `NonRoutable`, reserved (`0`).
  - `discovery.portmap_natpmp_{ok,err}`: records NAT-PMP attempts and PCP fallback attempts.
  - `rpc.by_method[24]`: order of `tr_codec::rpc_types::METHODS` (`free_space` first, `torrent_rename_path` last).
  - `rpc.http_status[10]`: `200`, `204`, `301`, `401`, `403`, `404`, `405`, `409`, `421`, other.
- **48h longitudinal diff notes:** Match `meta.boot_unix_s` across snapshots before diffing cumulative counters (a new
  `boot_unix_s` indicates a daemon restart); check `meta.build_commit` and `meta.cfg_*` to separate release/config
  changes from runtime drift; compare `rss_kib_48h_min` trough trends alongside `rss_anon_kib_{now,peak}` vs
  `rss_file_kib_now` and `vm_swap_kib_now` to distinguish true heap leaks from transient page-cache or burst spikes.
- **Containers:** works unchanged in `compose.yaml` and in the `read_only` `compose.vpn.yaml` (nothing is written).

---

## 2. Extreme Scaling Dimensions (Apply to Every Basic Workflow)

- **Payload & files:** `0 B` files, `1 B` torrent, `1`-byte final block vs `10 TiB`, `100,000` files, `10,000`
  torrents -> checked arithmetic (no overflow), streaming `256 KiB` hash, `<= 75/346` FDs, RSS `<= 66 MiB`.
- **Pieces & cache:** `16 KiB` piece, `cache-size-mb = 0` or `1` vs `64 MiB` piece on `16 MiB` cache, `10 MiB`
  `.torrent` -> spill/hash succeeds, off-reactor RPC JSON parse, `add_webseed` O(1) capped at `256`.
- **Paths & names:** Unicode, spaces, depth 30, leading `/` vs case-folded `Foo.txt`/`foo.txt` (APFS), duplicate
  `info` dict -> sanitized or cleanly rejected; zero silent inode truncation or late `PathEscape`.
- **Bandwidth & RTT:** `0 KB/s` (pause), `1 KB/s` (`500 B`/pulse) vs `100 MiB/s`, `100 ms` RTT (high-BDP), `N >= 4`
  peers -> `1 KB/s` completes `16 KiB` frames, `16..128` pipeline, aggregate cap holds across all `N` peers.
- **Swarms & trolls:** `0` peers, trackerless DHT-only, 1 peer vs `950/1000` troll peers, `48+` uTP, spoofed SYNs ->
  unproductive peers evicted; honest peers never banned on local backpressure; deferred uTP `SynReceived`.
- **Lifecycle & crash:** Fast `Start->Stop` (`<100ms`), `SIGKILL` mid-DL vs restart mid-DL, `ENOSPC`, hung NFS, NTP
  `-1h`/`+10y` -> truthful `.resume`, zero silent zero-seeding, bounded shutdown `<= 8s`.

---

## 3. Anti-Blindspot Verification Rules (Non-Negotiable)

Every test suite (`tr-engine/tests`, `transmission-daemon/tests`, `tr-harness`) must obey these rules:
1. **No `paused: true`-only coverage:** Transfer and Docker smoke suites must exercise unpaused (`paused: false` /
   omitted) `.torrent` add AND watch-dir auto-start with **zero** manual `torrent_stop`/`torrent_start` workaround.
2. **No `N = 1`-only bandwidth tests:** Speed-limit tests must run with `N >= 2` active peers and verify post-restart
   enforcement of per-torrent and group limits.
3. **No silent skip-on-stall:** Helpers like `maybe_skipped` returning `Ok` when zero bytes transferred are forbidden.
4. **No pristine-only verify tests:** `torrent-verify` and boot `mtime` tests must corrupt/truncate bytes on disk and
   assert detection and re-download to exact SHA-256.
5. **No stripped `.resume` comparisons:** Disk-compat must compare piece bitfields (`pieces`), `have_valid`, and
   `percent_done` across restarts.
6. **No mode-only socket checks:** Unix-socket RPC tests must execute a real `session_get` over `/config/rpc.sock`.
7. **No dead-wire unit tests:** Every engine primitive (rates, `TorrentMetrics`, `alt-speed` timer, `is_backpressure`,
   `Outbound::stalled`, `ResponseKind::{Webseed,Announce}`, selection) must be exercised on the **live actor path**.
8. **Zero orphaned suites:** Every new integration test under `crates/*/tests/*.rs` must be auto-discovered by the full
   release gate (`cargo xtask tier t1` / `tier t2` via `--tests`) — never left orphaned in ad-hoc manual commands.

---

## 4. Intentional Divergences from Upstream `4.1.4`

Documented behavioral differences (aligned with `crates/tr-harness/data/allowlist.json`):
- **Web UI absent:** `GET /transmission/web/*` intentionally returns HTML-escaped `404` (zero static UI bundle).
- **Hardened RPC caps:** Request headers `<= 16 KiB` (`431`), body `<= 32 MiB` (`48 MiB` for `torrent-add`, `413`),
  batch array `<= 256` items, empty batch rejected.
- **Adversarial resource caps:** RPC `group-set`/`torrent-set` cap bandwidth groups at `<= 1024` and names at
  `<= 256 B` (legacy over-cap disk entries warn-and-skip); `.torrent` metainfo caps `name <= 255 B`, joined
  `path <= 4096 B` (`<= 32 MiB` total), `piece_size <= 256 MiB`, and `n_blocks <= 2^30`; magnet URIs are capped at
  `<= 1 MiB` with `<= 256` deduped `ws=` webseeds; LTEP, KRPC, and HTTP tracker bencode decoding enforces
  `MAX_NODES_NETWORK = 65_536`.
- **Blocklist caps & fail-closed boot/reload:** Blocklists cap individual files at `256 MiB` (`MAX_BLOCKLIST_BODY`)
  and the merged rule set at `2,000,000` ranges (`MAX_BLOCKLIST_RANGES`). When `blocklist-enabled: true`, startup
  fails closed (`TooLarge`) rather than booting silently unprotected; operators upgrading with oversized lists can
  set `blocklist-enabled: false` to boot and trim/split files. Live reloads (`SIGHUP` / `blocklist-update`) always
  propagate `TooLarge` and keep the active snapshot intact.
- **Strict input validation:** `ftp://`/`sftp://` URL adds rejected; invalid `bandwidth_priority`, negative group
  limits, and non-string `labels` return errors instead of silent acceptance.
- **Privacy profiles:** `VpnStrict` locks `dht_enabled`, `lpd_enabled`, `port_forwarding_enabled`, `blocklist_url`,
  `script_torrent_*`, and `port-test` (returns `-32602`). Under default `UpstreamCompat`, `proxy_url` proxies HTTP
  and TCP peers while UDP trackers/DHT/LPD remain direct (matching `4.1.4`); use `VpnStrict` for zero-leak proxying.
  `VpnNetns` (`vpn-netns`) is `VpnStrict` for a daemon inside a VPN sidecar's network namespace: DHT may run
  without an explicit bind address and `dht_enabled` defaults to `true`; LPD/port mapping still need explicit binds.
- **Preallocation:** Default `Sparse` (`1`) is O(1) everywhere; `Full` (`2`) uses `posix_fallocate` on Linux and
  synchronous zero-fill on non-Linux (macOS).
- **Paused verify:** `torrent-verify` on a paused torrent is checksum-only: it never renames to `.part` and never
  overwrites or truncates data. Pieces spanning a missing, unreadable, or wrong-length file fail; wanted `0 B`
  files must exist on disk.
- **Cross-seed hardlinks:** Under `VpnStrict`, `O_RDONLY` opens accept `st_nlink > 1` (hardlinked cross-seed data);
  every writable open still rejects `st_nlink > 1` as a path escape.
- **Strict Bitfield:** A peer `Bitfield` with non-zero spare bits is a protocol error (BEP 3); upstream masks them.
- **Hook timeout:** `script-torrent-*` hooks are killed after `30 s` on the shared 2-slot process pool (also used for
  tracker DNS); upstream never waits or kills.
- **Accepted-and-ignored settings:** `peer-port-random-on-start`, `peer-port-random-low`, `peer-port-random-high`,
  `announce-ip`, `announce-ip-enabled`, `peer-socket-tos`, `torrent_complete_verify_enabled`, and
  `sleep-per-seconds-during-verify` are parsed and round-tripped but have no effect.
- **Webseed backoff:** A webseed pauses after every failure for `5/15/45/120 s` (stepped); upstream pauses only after
  `4` consecutive failures.
- **Stored `.torrent`/`.magnet` sync:** RPC `torrent-add` writes atomically via temp+rename (matching `4.1.4`); async
  `sync_all` + `sync_dir` is scheduled on the next `500 ms` maintenance tick once the disk pool admits (plus on
  periodic save and graceful shutdown, re-queueing only failed files with bounded exponential backoff). An abrupt
  power cut before that async sync lands can drop the newly-added `.torrent`/`.magnet`. Watch-dir adds and duplicate
  watch-dir adds sync their stored `.torrent`/`.magnet` and directory synchronously before trash/rename; magnet
  metadata materialization, `settings.json`, JSON state files, and `relocate` sync atomically on write.
- **Container healthcheck (`--healthcheck`):** Bounded `10 s` JSON-RPC `session_get` probe (`0.0.0.0 -> 127.0.0.1`,
  `::`/`[::] -> ::1`, or Unix socket) with one `409` CSRF retry; `200 OK` requires a valid JSON-RPC success envelope.
  Without probe env credentials (`TR_AUTH` / `TRANSMISSION_RPC_{USERNAME,PASSWORD}`), `401 Unauthorized` counts as
  RPC listener liveness (`exit 0`, verifying the gate is up and enforcing auth without reaching `SessionActor`); when
  credentials are provided in the probe environment, `401` fails closed (`exit 1`).
- **Container seed hardening:** Fresh `entrypoint` seed writes `settings.json` (`0o600`) with
  `rpc-host-whitelist-enabled: true` (blocking DNS rebinding), `rpc-bind-address: "127.0.0.1"` under `VpnStrict`
  (`"0.0.0.0"` under `UpstreamCompat`, logging a startup warning if RPC authentication is disabled), and creates
  `/downloads/{complete,incomplete}` when writable. Non-loopback requests with auth disabled need a matching
  `rpc-host-whitelist` entry (HTTP `421` otherwise) or `rpc-authentication-required: true`.

---

## 5. Full Production Release Gate Checklist

Run once on final frozen `HEAD` (zero skips, `suites > 0 && passed > 0 && failed == 0 && ignored == 0`):
- **`cargo xtask tier t1`:** `fmt --check`, `xtask check` (12 static/safety/line rules), offline
  `xtask audit`, `clippy --workspace --all-targets -- -D warnings`, workspace `--lib --bins`, `tr-codec --tests`
  (**11** integration suites), `difftest --all`, `rpc-diff --inject-diff`, and `fuzz/` check/deny.
- **`cargo xtask tier t2` (full `--tests` auto-discovery):** `tls-floor --build-oracle`, **`tr-engine --tests`** (**30**
  integration suites) + **`transmission-daemon --tests`** (**15** integration suites) + `tr-harness --tests` when
  `crates/tr-harness/tests/*.rs` exists (**45** T2 integration suites; **56** T1+T2 total covering timing,
  basic-workflows, cross-seed/parity, persona, sweep/opt, tamper-rehash, hardening, and memleak; `--milestone w2..w6`
  retains scoped per-wave selection), `xtask image`, `sbom --check`, `rpc-diff --profiles both`, `disk-compat`,
  `privacy-netns`, `docker-smoke`, and `52`-scenario `swarm`.
- **`privacy-netns` scope note:** `privacy-netns` attaches to `container:{daemon}` after daemon start (so the brief
  pre-attach startup window is a documented residual, while `V1..V8` runtime, rebind, default-route, and NAT-PMP
  positive controls are verified).
- **`cargo xtask tier t3`:** `13` libFuzzer targets `>= 1,000,000` runs each + quiet-host 7-run `tr-harness bench`
  vs `reference:4.1.4` and `port:ab9000611` (`STABILITY = 0.05` and all caps untouched).
- **`WAITING ON USER` (manual / long-running):** quiet/overnight `tr-harness bench --runs 7` (if host noisy),
  `24h soak`, and live public `tr-harness real-torrent`.
