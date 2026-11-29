# Upstream `4.1.4` End-to-End Workflows

Parent overview: [01-upstream.md](../01-upstream.md). Protocol details live in [protocols.md](protocols.md),
[wire-mse-utp.md](wire-mse-utp.md), and [dht-tracker-lpd.md](dht-tracker-lpd.md); RPC/enums/CLI tables live in
[rpc-catalog.md](rpc-catalog.md), [enums-and-rpc-wire.md](enums-and-rpc-wire.md), and
[settings-cli.md](settings-cli.md).

---

## 1. Startup and Shutdown

1. **CLI & Daemon Bootstrap (`upstream/daemon/daemon.cc:532,842-887,1088`):** `tr_daemon::init` loads
   defaults + `settings.json` (`tr_sessionLoadSettings`, `session.cc:505`) and applies `47` CLI overrides
   (`parse_args`). `tr_daemon::start` initializes `ev_base_` (`:847`), installs `SIGHUP`/`SIGINT`/`SIGTERM`
   (`daemon-posix.cc:111-113`), and polls `tr_configDirIsContended(config_dir_)` (`config-dir-lock.cc:28`)
   every `1s` up to `LockPatience = 15s` (`daemon.cc:867-886`).
2. **Session Init (`upstream/libtransmission/session.cc:582-617,754-782,2275-2308`):** `tr_sessionInit` merges
   `settings.json` + client settings, constructs `tr_session` (taking `tr_config_dir_lock` on `<config>/lock`
   at `:2277`, creating `resume/`/`torrents/`/`blocklists/`, spawning `tr_session_thread_impl`, `peer_mgr_`,
   `rpc_server_`, `now_timer_`/`queue_timer_`/`save_timer_`, loading cumulative `stats.json`, `stats.cc:38-60`), calls
   `bandwidthGroupRead` (`:608`), and blocks
   on `data.done_cv` while `initImpl` runs on the session thread. `initImpl` loads blocklists (`:771`), calls
   `setSettings(settings, true)` (`:776`, binding TCP `:851-865`, `tr_udp_core` `:884-887`, `port_forwarding_`
   `:874-882`, `tr_lpd` `:891-901`, `tr_dht` `:903-910`), and calls `tr_utp_init` (`:778`, `tr-utp.cc:180`).
3. **Torrents, Watchdir & Loop (`daemon.cc:893-1044`, `session.cc:1565-1627`):** `tr_daemon::start` aborts
   (`tr_sessionClose(session, 1)`) if `tr_sessionConfigDirIsContended(session)` (`:893-902`), saves settings
   (`:906`), writes optional pidfile (`:916-944`), starts `Watchdir` (`:960-978`), calls `tr_sessionLoadTorrents`
   (`:989` -> `torrent_queue().from_file()` + remaining `.torrent`/`.magnet` files, `session.cc:1592-1600`),
   creates `1s` status timer (`:1003-1029`), and dispatches `ev_base_` (`:1034`).
4. **Shutdown (`daemon.cc:837,1045-1085`, `transmission.h:258`, `session.cc:1428-1534`,
   `session-thread.cc:176-193,301`):** `SIGINT`/`SIGTERM` calls `tr_daemon::stop()` -> `event_base_loopexit`.
   Cleanup tears down watchdir/signals, saves settings (`daemon.cc:1061`), and calls `tr_sessionClose`
   (`transmission.h:258` default `timeout_secs = 15`; `session.cc:1518`). `closeImplPart1` (`:1428`) stops
   timers, `verifier_`, `rpc_server_`, `dht_` (`dht.dat` saved only if `may_write_config_dir() &&
   (is_ready(AF_INET) || is_ready(AF_INET6))`, i.e., `good >= 40`, `tr-dht.cc:169-172,251-267`), `lpd_`,
   `port_forwarding_` (unmaps), listeners, writes `queue.json` (`:1448`), closes torrents sorted by
   `bytes_downloaded_.ever()` descending (`:1454-1467`; saves `.resume` & queues `event=stopped`), starts
   `announcer_->startShutdown()`/`:ip_cache_->try_shutdown()`/`:web_->startShutdown(10s)` (`:1473-1481`), and
   polls `closeImplPart2` every `50ms` until idle or `deadline` (`:1486-1501`), then saves `stats()` (cumulative
   counters only to `stats.json`, `stats.cc:63-71`), closes
   files/uTP/UDP, and deletes `session` (`~tr_session_thread_impl` drains up to `Deadline = 5s` and joins,
   `session-thread.cc:189-192,301`).

---

## 2. Add Torrent or Magnet Through to Seeding

1. **Ingress (`daemon/daemon.cc:188-273`, `watchdir.cc:43-60`, `watchdir.h:64`, `rpcimpl.cc:1647-1780`):**
   - *Watchdir:* `isRegularFile` (`watchdir.cc:43-48`) stats via `tr_sys_path_get_info(..., 0)` (follows
     symlinks); `Watchdir::create` (`inotify` on Linux) and `Watchdir::create_generic` (`1000ms` poll,
     `watchdir.h:64`) are alternatives selected via `watch_dir_force_generic` (`daemon.cc:975-976`).
     `onFileAdded` (`daemon.cc:189-270`) matches case-insensitive `.torrent`/`.magnet` suffixes (`:190-192`),
     reads via `tr_ctorSetMetainfoFromFile`/`tr_ctorSetMetainfoFromMagnetLink`, returns `Watchdir::Action::Retry`
     if unreadable (`:236-240`), calls `tr_torrentNew` (`:242`), and deletes or renames to `.added` (`:251-268`).
   - *RPC `torrent-add`:* `torrentAdd` (`rpcimpl.cc:1746`) decodes base64 `metainfo`, fetches `http`/`https`/
     `ftp`/`sftp` URL via `tr_web` (`onMetadataFetched`, `:1693-1722`), or reads `filename`, calling
     `add_torrent_impl` -> `tr_torrentNew` (`:1652`).
2. **Construction & Paused Resume Parity (`torrent.cc:900-1095`, `transmission.h:1436`):** `tr_torrentNew` rejects
   empty/duplicate hashes (`:1075-1089`) and runs `tr_torrent::init` (`:900`): allocates maps
   (`on_metainfo_updated`, `:858`), adds to `session->addTorrent` (`:932`, `session.cc:2315`), loads `.resume`
   (`resume.cc:1056`), saves canonical `.torrent`/`.magnet` (`:1004-1027`), registers with `announcer_` (`:1029`),
   and branches at `torrent.cc:1031-1043`: new torrent with metainfo calls `on_metainfo_completed()` (`:869`);
   else if `start_when_stable_` (`paused` false) calls `start(bypass_queue = !has_metainfo)` (`:1037`); else
   (`!start_when_stable_`) stays stopped (`TR_STATUS_STOPPED = 0`, `transmission.h:1436`), preserving paused
   legacy resume files at status `0`.
3. **BEP 9 Magnet Metadata (`torrent-magnet.cc:195-266`, `torrent.cc:1052`):** Once all `ut_metadata` pieces
   arrive, `on_have_all_metainfo` -> `use_new_metainfo` verifies SHA-1 == `info_hash()` (`:203`), parses bencoded
   `info` dict, saves `<hash>.torrent` (`:235`), deletes `.magnet` (`:241`), and calls `set_metainfo`
   (`torrent.cc:1052`) -> `on_metainfo_completed()`.
4. **Verify, Preallocate, Download & Seed (`torrent.cc:869-898,1808-1868,2179-2201`, `inout.cc:90-110`):**
   - `on_metainfo_completed` triggers `TR_SCRIPT_ON_TORRENT_ADDED` (`:874`) and calls `tr_torrentVerify` unless
     `!shouldFullyVerifyAddedTorrents() && is_new_torrent_a_seed()` (`:876-882`).
   - On write (`inout.cc:91-106`), `open_files.get` creates `<file>.part` (`torrent-files.h:174`) in
     `current_dir()` (`incomplete_dir_` or `download_dir_`) with `preallocate_file_{sparse,full}`
     (`open-files.cc:33,73,206-215`).
   - Completed pieces (`on_piece_completed`, `torrent.cc:2179`) strip `.part` per finished file
     (`on_file_completed` -> `update_file_path`, `:1618,2176`). When `completion_.status()` transitions to seed,
     `recheck_completeness` (`:1808`) closes files (`:1838`), emits `tr_announcerTorrentCompleted` (`:1845`),
     moves from `incomplete_dir_` via `set_location(..., true)` (`:1851`), saves `.resume` (`:1864`), runs
     `TR_SCRIPT_ON_TORRENT_DONE` (`:1865`), and seeds.

---

## 3. RPC Request Lifecycle

1. **HTTP / Unix Socket Accept (`upstream/libtransmission/rpc-server.cc:657,775-829`):** `start_server` creates
   `evhttp` on `session->event_base()` and binds either `bindUnixSocket` (`unix:` path) or `tr_evhttp_bind_socket`
   (TCP v4/v6), routing requests to `handle_request` (`:511`).
2. **5-Stage Security Gate (`rpc-server.cc:537-650`):** Applies `Server` + clickjacking headers, then enforces
   anti-brute-force (`403`), IP whitelist (`403`, off on `unix:` `:1005-1009`), `OPTIONS` (`200`), Basic Auth
   (`401`), `web/` redirect/404 (`:310-324`), Host DNS-rebinding (`421`), and CSRF `X-Transmission-Session-Id`
   (`409`) — full specification in [rpc-catalog.md](rpc-catalog.md).
3. **Parse, Compat & Dispatch (`rpc-server.cc:367-395`, `rpcimpl.cc:2816-2986`, `api-compat.cc:1024-1034`):**
   `handle_rpc` pulls the `POST` body and calls `tr_rpc_request_exec` (`rpcimpl.cc:2974`), which acquires
   `session->unique_lock()` (`:2963`), splits batch arrays (`tr_rpc_request_exec_batch`, `:2927`), detects
   `"jsonrpc":"2.0"` vs legacy Tr4 (`convert_incoming_data`, `rpcimpl.cc:2851`), checks JSON-RPC notification
   (`!data->id.has_value()` -> `204 No Content`, `:2894,374-377`), and invokes either `async_handlers` (`4`
   methods) or `sync_handlers` (`20` methods).
4. **Response & Gzip (`rpcimpl.cc:208-232`, `rpc-server.cc:235-272,380-385`):** `tr_rpc_idle_done` formats
   JSON-RPC 2.0 or calls `api_compat::convert(..., Style::Tr4)` (`:222`). `make_response` (`rpc-server.cc:235`)
   compresses with `libdeflate_gzip_compress` if `Accept-Encoding` contains `gzip` and compressed length shrinks.

---

## 4. Tracker Announce and Scrape

1. **Tier Scheduling (`upstream/libtransmission/announcer.cc:60,126-129,225,1558-1627`, `announce-list.cc:161`):**
   `tr_announcer_impl` runs `upkeep()` every `UpkeepInterval = 500ms`, flushing queued `stopped` announces
   (`:1618`), running `multiscrape` first (`:1585`), then sorting due tiers (`compareAnnounceTiers`) capped at
   `MaxAnnouncesPerUpkeep = 20` (`:60,1589-1606`).
2. **HTTP/HTTPS Announce (`announcer-http.cc:236-323`, `web.cc:647-653`):** `announce_url_new` appends `&ipv4=` /
   `&ipv6=` when `session->global_address()` is known (`:236-250`). Unless `useAnnounceIP()` or old curl,
   `tr_tracker_http_announce` dispatches **both** an IPv4 and an IPv6 `tr_web` request (`:312-322`), where
   `web.cc:647-653` sets `CURLOPT_PROXY` from `proxy_url`, and parses bencoded `peers`/`peers6`.
3. **BEP 15 UDP Announce (`announcer-udp.cc:396,482-560,674-750`, `tr-udp.cc:288`):** Sends directly via
   `tr_udp_core::sendto` (`tr-udp.cc:288`), **unaffected by `web.cc:647-653` `proxy_url`**. Acquires per-family
   `connection_id` via `TAU_ACTION_CONNECT` (`0x41727101980LL`), then sends announce/scrape datagrams
   (`ConnectionRequestTtl` timeout -> `on_connection_response`).
4. **Retry Backoff (`announcer.cc:257-282,908,1268`):** `tr_tracker::getRetryInterval()` escalates by
   `consecutive_failures`: `0s` (`0`), `20s` (`1`), `5m+rand(60s)` (`2`), `15m+rand(60s)` (`3`), `30m+rand(60s)`
   (`4`), `60m+rand(60s)` (`5`), `120m+rand(60s)` (`6+`).

---

## 5. Piece Request, Receive, Verify, Write

1. **Block Selection (`upstream/libtransmission/peer-mgr-wishlist.cc:52-90,185,575-635`, `peer-mgr.cc:1313`):**
   `tr_peerMgrGetNextRequests` queries `Wishlist::next`. `Candidate::compare` (`:614-635`) sorts pieces by
   fewest `unrequested` blocks (finishing partial/endgame pieces first), higher `priority`, lower swarm
   `replication` (rarest-first), and random `salt` (or sequential order). Sent spans are removed via
   `requested_block_span` (`:185`) and restored on peer disconnect/timeout.
2. **Wire Request & Receive (`peer-msgs.cc:1725-1766,1905-1924`, `peer-io.cc:358-460,755`):**
   `maybe_send_block_requests` queues `BT_REQUEST` frames up to `desired_request_count_`. Inbound piece slices
   pass through `tr_peerIo::try_read` (`can_read_wrapper` + `utp_read_drained`), assemble into `BlockData`, and
   call `client_got_block` (`peer-msgs.cc:1744`).
3. **Cache & Disk Write (`peer-msgs.cc:1757`, `cache.cc:131-250`, `inout.cc:54-160`):** `session->cache->write_block`
   inserts the block into `Cache::blocks_` (or writes directly via `tr_ioWrite` if `max_blocks_ == 0`). When
   exceeding `max_blocks_`, `cache_trim` flushes the largest contiguous run (`write_contiguous` -> `tr_ioWrite` ->
   `write_entire_buf` short-write loop, `inout.cc:54-71`) to `<file>.part` via `open_files`.
4. **Per-Piece Check & Worker Verify (`peer-mgr.cc:904-914`, `torrent.cc:1994,2214-2248`, `verify.cc:34-130`):**
   `ClientGotBlock` cancels duplicate peer requests (`cancel_all_requests_for_block`, `peer-mgr.cc:908`) and
   calls `tor->on_block_received` (`torrent.cc:2214`), updating `completion_.add_block` (`:2227`) and running
   `check_piece` (`tr_ioTestPiece`, `:1996`) once all piece blocks arrive. Explicit/startup checks run on
   `tr_verify_worker` (`verify.cc:47-129`), hashing `256 KiB` chunks (`:47`) with `tr_sha1` and
   `sleep_per_seconds_during_verify` (`100ms/s` def, `session.h:470`).
5. **Completion & `HAVE` Broadcast (`torrent.cc:2179-2212`, `peer-mgr.cc:796-815`, `peer-msgs.cc:447,677`):**
   On SHA-1 pass, `on_piece_completed` updates `completion_`, strips `.part` on completed files, and emits
   `piece_completed_`, causing `tr_swarm::on_piece_completed` (`peer-mgr.cc:796`) to send `BT_HAVE` via
   `protocol_send_have` (`peer-msgs.cc:677`) to every peer. Failures call `on_piece_failed` (`torrent.cc:2203`).

---

## 6. Resume Save and Load

1. **Triggers (`upstream/libtransmission/session.cc:738-752,1466,2235`, `torrent.cc:724,1730,1864`):** `.resume`
   saves every `SaveInterval = 360s` (`on_save_timer`, only if `tor->is_dirty() && mayWriteConfigDir()`, alongside
   cumulative-only `stats.json` via `stats().save_if_dirty()`, `stats.cc:63-71`), on
   completion (`torrent.cc:1864`), on pause/stop (`:724`), and during `tr_sessionClose` (`closeImplPart1`,
   `session.cc:1466`).
2. **Bencoded Fields & Save (`resume.cc:526-579,1071-1124`):** `tr_resume::save` encodes `50`-capacity dict with
   `seeding_time_seconds`, `downloading_time_seconds`, `activity_date`, `added_date`, `corrupt`, `done_date`,
   `destination`, optional `incomplete_dir`, `downloaded`, `uploaded`, `max_peers`, `bandwidth_priority`, `paused`,
   `sequential_download`, `sequential_download_from_piece`, `peers2`/`peers2_6` (`peers2-6` on disk,
   `resume.cc:104-131`, `quark.cc:381-383`), `priority`/`dnd`, `progress`
   (`mtimes`, `pieces`, `blocks` as `"none"`/`"all"`/raw bitfield, `:526-579`), speed/ratio/idle limits,
   renamed `files`, `name`, `labels`, and `group`, converts via `api_compat::convert_outgoing_data` (`:1118`),
   and writes `<hash>.resume` (`:1120`).
3. **Load Order, `mtime` Re-Verify & Paused Status (`resume.cc:455-522,601-744,748-1069`,
   `torrent.cc:1031-1043,2588-2610`):** `tr_resume::load` applies `TR_FORCE` ctor fields -> `.resume` file
   (`load_from_file`, converting keys with `api_compat::convert_incoming_data`, `:769`) -> `TR_FALLBACK` ctor
   fields (`:1062-1066`). `load_filenames` (`:455-522`) runs before `load_progress` (`:601`, handling legacy
   `time_checked` and `bitfield`). `ResumeHelper::load_checked_pieces` (`torrent.cc:2588-2610`) unsets
   `checked_pieces_` for any file where disk `mtime == 0` or `mtime != mtimes[file]` so `tr_verify_worker`
   re-hashes it. Loading `paused` sets `start_when_stable_` (`resume.cc:837-840`); at `torrent.cc:1031-1043`,
   paused legacy resume files remain stopped (`TR_STATUS_STOPPED = 0`).
