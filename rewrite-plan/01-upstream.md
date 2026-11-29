# Upstream Transmission `4.1.4` Baseline

Baseline: Transmission `4.1.4` (`upstream/` @ `a6d907d9ea2313143af714d7830feb6c1b60b84c`;
`upstream/CMakeLists.txt:95-99`: `TR_VERSION_MAJOR "4"`, `MINOR "1"`, `PATCH "4"`, `DEV FALSE`).
This chapter documents the C++17 `libtransmission` + `daemon` baseline targeted by the pure-Rust rewrite.

**Upstream Reference Set & Target Mapping:**
- [workflows.md](01-upstream/workflows.md) — Startup/stop, add/magnet, RPC, announce, piece/verify, resume flows.
- [protocols.md](01-upstream/protocols.md) — Wire protocols (BT, MSE, uTP, DHT, PEX, LPD, portmap) & formats.
- [wire-mse-utp.md](01-upstream/wire-mse-utp.md) — Peer wire/LTEP/PEX, MSE/PE DH+RC4, uTP, and framing/metadata caps.
- [dht-tracker-lpd.md](01-upstream/dht-tracker-lpd.md) — DHT, HTTP/UDP trackers, LPD, portmap, webseeds, blocklists.
- [rpc-catalog.md](01-upstream/rpc-catalog.md) — SSOT: `24` RPC methods, `80`/`62`/`15`/`25` schemas, `api-compat`.
- [enums-and-rpc-wire.md](01-upstream/enums-and-rpc-wire.md) — RPC HTTP bodies, JSON-RPC errors, and enum spellings.
- [settings-cli.md](01-upstream/settings-cli.md) — SSOT: `87` `settings.json` keys, `47` CLI options, signals, TZ.
- [tests-assets.md](01-upstream/tests-assets.md) — SSOT: `58` suites (`59` `.cc`), `22` + `14` test assets.
- `upstream/third-party/` (`18` dirs + `2` macOS headers + `.clang-format` = `21` entries) is documented in
  [protocols.md](01-upstream/protocols.md) and mapped row-by-row in
  [upstream-replacements.md](04-dependencies/upstream-replacements.md).
- Target Rust design lives in [02-architecture.md](02-architecture.md), [04-dependencies.md](04-dependencies.md), and
  [06-verification.md](06-verification.md).

---

## 1. Subsystem Map & Boundaries (`upstream/libtransmission/` & `upstream/daemon/`)

- **`daemon`** (`upstream/daemon/daemon.{h,cc}` `tr_daemon`, `daemon-posix.cc`, `libtransmission/watchdir*.{h,cc}`):
  Process entry, `47` CLI flags, `15s` lock poll, pidfile, `SIGHUP`/`SIGINT`/`SIGTERM`, `Watchdir` ingestion.
- **`session`** (`upstream/libtransmission/session.{h,cc}` `tr_session`, `session-id.{h,cc}`, `ip-cache.{h,cc}`):
  Central owner of settings, torrents, peer manager, announcer, DHT/LPD/portmap, RPC server, cache, and stats.
- **`settings`** (`session.h:391` `tr_session::Settings`, `session.cc:505,529,784` `tr_sessionLoadSettings`,
  `tr_sessionSaveSettings`, `setSettings`): `settings.json` load/merge/save, live bind/limit apply, `umask`, groups.
- **`torrent`** (`torrents.{h,cc}` `tr_torrents`, `torrent.{h,cc}` `tr_torrent`,
  `torrent-{ctor,magnet,files,queue}.{h,cc}`, `completion.{h,cc}`):
  Swarm item FSM, `tr_ctor` staging, BEP 9 `tr_metadata_download`, `.part` naming, `queue.json` ordering.
- **`peer-mgr`** (`peer-mgr.{h,cc}` `tr_peerMgr`/`tr_swarm`, `transmission.h:153,155` `200`/`50` caps,
  `peer-mgr-wishlist.{h,cc}` `Wishlist`): rechoke/optimistic unchoke, rarest-first & endgame `Wishlist`.
- **`peer-msgs` / `handshake` / `MSE`** (`peer-msgs.{h,cc}` `tr_peerMsgsImpl`, `peer-io.{h,cc}` `tr_peerIo`,
  `handshake.{h,cc}` `tr_handshake`, `peer-mse.{h,cc}` `DH`):
  BT wire/LTEP framing, TCP/uTP socket wrapper, 68B BT handshake, 768-bit DH / RC4 `drop1024` MSE.
- **`ut_pex`** (`peer-msgs.cc:633-642,752,955-965` `parse_ut_pex`, `send_ut_pex`, `SendPexInterval = 90s`):
  LTEP `ut_pex` compact IPv4/IPv6 peer-diff exchange; disabled on private (BEP 27) torrents.
- **`webseed`** (`webseed.h` `tr_webseed`, `webseed.cc:160` `tr_webseed_impl`, `peer-common.h`):
  HTTP/HTTPS BEP 17/19 `Range` downloader attached as a virtual `tr_peer` backed by `tr_web`.
- **`announcer` / `web`** (`announcer.{h,cc}`, `announcer-{http,udp}.cc`, `announce-list.{h,cc}`, `web.{h,cc}`):
  Tiered HTTP/HTTPS & BEP 15 UDP tracker scheduler, multiscrape, async libcurl-multi `tr_web` worker.
- **`tr-dht`** (`tr-dht.{h,cc}` `tr_dht`, `tr_dht_impl`, `upstream/third-party/dht/`):
  Mainline UDP DHT routing/bootstrap (`dht.dat` saved when `may_write_config_dir && ready >= 40`), BEP 27 gated.
- **`tr-utp` / `tr-udp`** (`tr-utp.{h,cc}` `tr_utp_init`/`tr_utp_packet`, `tr-udp.cc` `tr_udp_core`,
  `third-party/libutp/`): shared dual-stack UDP core demuxing uTP/DHT/BEP 15; `25..75ms` random single-shot timer
  (`UtpInterval * 0.5..1.5`, `tr-utp.cc:143-169`) + `utp_read_drained`.
- **`lpd`** (`tr-lpd.{h,cc}` `tr_lpd`, `tr-lpd.cc:218` `tr_lpd_impl`):
  BEP 14 multicast local peer discovery on LAN UDP sockets (suppressed on private torrents).
- **`port-forwarding`** (`port-forwarding.{h,cc}`, `port-forwarding-{upnp,natpmp}.{h,cc}`):
  Periodic UPnP IGD (`miniupnpc`) + NAT-PMP (`libnatpmp`) port mapping & shutdown unmap.
- **`bandwidth`** (`bandwidth.{h,cc}` `tr_bandwidth`, `session-alt-speeds.{h,cc}`):
  Hierarchical `session -> group -> torrent -> peer` `500ms` byte allocator and alt-speed schedule.
- **`disk-io` / `cache`** (`cache.{h,cc}` `Cache`, `inout.{h,cc}` `tr_ioRead`/`Write`/`TestPiece`,
  `open-files.{h,cc}` `tr_open_files`, `file*.{h,cc}`):
  Write-back block cache, coalesced contiguous writes, `32`-FD LRU handle pool, sparse/full prealloc.
- **`verify`** (`verify.{h,cc}` `tr_verify_worker`, `VerifyMediator`):
  Priority-ordered (`priority`, then smaller size) sequential `256 KiB` SHA-1 piece verifier.
- **`resume`** (`resume.{h,cc}` `tr_resume::load`, `tr_resume::save`):
  Per-torrent `.resume` bencode state, bitfields, file mtimes, limits, and legacy format migration.
- **`blocklist`** (`blocklist.{h,cc}` `Blocklists`, `Blocklist`):
  Binary `.bin` v3 (`blocklist.cc:48`) + PeerGuardian/DAT/CIDR parser & sorted range lookup over peer/RPC IPs.
- **`rpc-server` / `rpcimpl` / `api-compat`** (`rpc-server.{h,cc}` `tr_rpc_server`, `rpcimpl.{h,cc}`,
  `api-compat.{h,cc}`): `evhttp` TCP/Unix listener, 5-stage HTTP gate, gzip, `24` RPC handlers, Tr4<->Tr5 translator.

---

## 2. Threading, Event Loops, Locks & Canonical Timers

- **Single `libtransmission` Session Thread (`upstream/libtransmission/session-thread.{h,cc}`):**
  `tr_session_thread_impl` (`session-thread.cc:157-307`) spawns one thread running `libevent` (`evbase_`) with
  `EVLOOP_NO_EXIT_ON_EMPTY` (`:253`). Cross-thread callers enqueue closures via `queue()` (`work_queue_mutex_` +
  `event_active` on `work_queue_event_`). Shutdown sets `is_shutting_down_ = true`, exits the steady-state loop,
  drains pending events up to `Deadline = 5s` (`:301`), and `thread_.join()`s (`:192`).
- **Daemon Event Loop (`upstream/daemon/daemon.cc`):** The main thread runs a separate `ev_base_` (`:847`) for
  signals (`daemon-posix.cc:111-113`), `1s` status logging (`:1005-1006`), and `Watchdir` (`inotify`/poll on
  `ev_base_`, `:974-976`), posting torrent/config mutations to `session` via `tr_torrentNew` or RPC.
- **Worker Threads & Subprocesses:**
  - `tr_web::Impl::curl_thread` (`web.cc:219,460,839`): dedicated `std::thread` running `curl_multi`, guarded by
    `tasks_mutex_`; completions post to the session thread via `tr_session::WebMediator::run` (`session.cc:359`).
  - `tr_verify_worker` (`verify.h:27-105`, `verify.cc:132-206`): detached on-demand `std::thread` guarded by
    `verify_mutex_` + `stop_current_cv_`, sleeping `sleep_per_seconds_during_verify_` per second (`100ms/s` def)
    and posting `on_verify_done` back to the session thread (`torrent.cc:1697`).
  - `subprocess` (`subprocess-posix.cc:30,115-175`): `fork`/`execvp` hook launcher installing a process-global
    `SIGCHLD` handler calling `waitpid(-1, nullptr, WNOHANG)`.
- **Locks & Ownership:**
  - `tr_session::session_mutex_` (`session.h:1403`, `std::recursive_mutex`) serializes external API/RPC callers
    entering `tr_session` (`tr_sessionLock`, `session.cc:464`; `tr_rpc_request_exec`, `rpcimpl.cc:2963`).
  - `tr_config_dir_lock` (`config-dir-lock.{h,cc}`, `lock-file.{h,cc}`) takes a `0600` non-blocking exclusive
    OS lock on `<config_dir>/lock` (`LockFilename = "lock"`, `config-dir-lock.cc:19`). `daemon.cc:867-886` polls
    `tr_configDirIsContended` every `1s` up to `LockPatience = 15s` before `tr_sessionInit`.
- **Canonical Timers:** `now_timer_` (`1s`+`10ms`, `session.cc:619-636`), `queue_timer_` (`QueueInterval = 1s`,
  `session.cc:2234`), `save_timer_` (`SaveInterval = 360s`, `session.cc:2235`), `peer-mgr`
  (`BandwidthTimerPeriod = 500ms`, `PeerInfoPeriod = 1min`, `RechokePeriod = 10s`,
  `OptimisticUnchokeMultiplier = 4` -> `~50s` rotation, `peer-mgr.cc:1151-1153,2081-2103`), `announcer`
  (`UpkeepInterval = 500ms`, `announcer.cc:225`), `utp_timer` (`25..75ms` random single-shot,
  `UtpInterval * 0.5..1.5`, `tr-utp.cc:76,143-169`), `SendPexInterval = 90s` (`peer-msgs.cc:752`), `tr_dht`
  `periodic_timer_` & `1s` `announce_timer_` (`tr-dht.cc:136-155`).

---

## 3. Out-of-Scope Frontends & Utilities (`DIFF-44`, `DIFF-45`, `Q-04`)

| Upstream Path | Contents | Scope Decision & Rationale |
|---|---|---|
| `upstream/gtk/` | GTK GUI (`Application.cc`, `main.cc`) | **Omitted** — daemon-only scope |
| `upstream/qt/` | Qt GUI (`Application.cc`, `.ui`) | **Omitted** — daemon-only scope |
| `upstream/macosx/` | macOS AppKit client (`.mm`, `.xib`) | **Omitted** — daemon-only scope |
| `upstream/android/` | Android Gradle/JNI app (`src/`) | **Omitted** — daemon-only scope |
| `upstream/cli/` | Standalone `transmission-cli` (`cli.cc`) | **Omitted** — superseded by daemon |
| `upstream/libtransmission-app/` | Desktop app wrapper (`app.cc`) | **Omitted** — GUI-only helper |
| `upstream/web/` | WebUI JS/HTML (`src/`, `public_html/`) | **Omitted** (`DIFF-44`/`Q-04`); `404` HTML-escaped |
| `upstream/utils/` | `{create,edit,remote,show}.cc` | **Omitted** (`DIFF-45`/`Q-04`); `entrypoint`/`--healthcheck` |

For `DIFF-44`, `DIFF-45`, and `Q-04` project decisions, see [deltas-and-bugs.md](03-current-port/deltas-and-bugs.md)
and [risks-questions.md](07-decisions-risks/risks-questions.md).
