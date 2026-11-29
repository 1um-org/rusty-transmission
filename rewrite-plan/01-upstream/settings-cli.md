# Upstream 4.1.4 Settings, CLI & Daemon Runtime

Single source of truth for all `87` `settings.json` keys, `47` daemon CLI options, `tr_getopt`, client identity,
config locking, signals, and local timezone sites in `upstream/` (`4.1.4`). Accepted enum spellings live in
[enums-and-rpc-wire.md](enums-and-rpc-wire.md); for runtime parity and `DIFF-*` changes, see
[rpc-daemon.md](../02-architecture/rpc-daemon.md) and [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md).

## 1. All `87` `settings.json` Keys (`61 + 14 + 7 + 5`)

- **Load/Save (`upstream/libtransmission/session.cc:470-547`)**: `tr_sessionGetDefaultSettings()` merges
  `tr_rpc_server::Settings` (`14`), `tr_session_alt_speeds::Settings` (`7`), and `tr_session::Settings` (`61`), then
  erases `preferred_transports` (`session.cc:477-487`) so defaults do not clobber user `utp_enabled`/`tcp_enabled`.
- **Format & JSON layout (`api-compat.cc:251-391,1024-1034`, `variant-json.cc:297-308,390`)**:
  `tr_sessionLoadSettings()` converts incoming keys via `convert_incoming_data()` to `Style::Tr5` (`snake_case`).
  `tr_sessionSaveSettings()` calls `convert_outgoing_data()` (`Style::Tr4` `kebab-case` unless
  `TR_SAVE_VERSION_FORMAT=5`), then writes sorted keys (`sorted_entries()`) with `rapidjson::PrettyWriter` `4`-space
  indentation (`third-party/rapidjson/include/rapidjson/prettywriter.h:59`).
- **Notable Tr4 legacy aliases (`api-compat.cc:272,312,701-724`, `serializer.cc:225-228`)**: `cache_size_mib` <->
  `cache-size-mb`, `peer_socket_diffserv` <-> `peer-socket-tos`, and `encryption` (`"allowed"`/`"preferred"`/
  `"required"`) <-> int (`0`/`1`/`2`). `umask` (`022`) and `rpc_socket_mode` (`0750`) serialize as octal strings via
  `fmt::format("{:#03o}", val)`.
- **Daemon app defaults (`upstream/daemon/daemon.cc:402-413`)**: `app_defaults_map` sets `6` keys: `5` net new
  keys plus `rpc_enabled=true` (overriding `rpc-server.h:63` default `false`).
- **Defaults & Enum Spellings (`platform.cc:113-146,197-216`)**: `download_dir` & `incomplete_dir` default from
  `<xdgConfigHome>/user-dirs.dirs` (`XDG_DOWNLOAD_DIR`, NOT an env var), falling back to `$HOME/Downloads`. All
  accepted enum spellings (`28` diffserv names, encryption, preallocation, verify mode, transports, log levels) live
  in [enums-and-rpc-wire.md](enums-and-rpc-wire.md).

### 1.1 `tr_session::Settings` (`61` Keys, `upstream/libtransmission/session.h:428-559`)

| Tr5 Key (`snake_case`) | Tr4 / Legacy Key | JSON Type | Default |
|---|---|---|---|
| `announce_ip` | `announce-ip` | string | `""` |
| `announce_ip_enabled` | `announce-ip-enabled` | bool | `false` |
| `bind_address_ipv4` | `bind-address-ipv4` | string | `""` |
| `bind_address_ipv6` | `bind-address-ipv6` | string | `""` |
| `blocklist_enabled` | `blocklist-enabled` | bool | `false` |
| `blocklist_url` | `blocklist-url` | string | `"http://www.example.com/blocklist"` |
| `cache_size_mib` | `cache-size-mb` | uint | `4` |
| `default_trackers` | `default-trackers` | string | `""` |
| `dht_enabled` | `dht-enabled` | bool | `true` |
| `download_dir` | `download-dir` | string | `user-dirs.dirs` `XDG_DOWNLOAD_DIR` or `$HOME/Downloads` |
| `download_queue_enabled` | `download-queue-enabled` | bool | `true` |
| `download_queue_size` | `download-queue-size` | uint | `5` |
| `encryption` | `encryption` (`0`/`1`/`2` in Tr4) | str/int | `"preferred"` (`1` in Tr4) |
| `idle_seeding_limit` | `idle-seeding-limit` | uint | `30` |
| `idle_seeding_limit_enabled` | `idle-seeding-limit-enabled` | bool | `false` |
| `incomplete_dir` | `incomplete-dir` | string | `user-dirs.dirs` `XDG_DOWNLOAD_DIR` or `$HOME/Downloads` |
| `incomplete_dir_enabled` | `incomplete-dir-enabled` | bool | `false` |
| `lpd_enabled` | `lpd-enabled` | bool | `true` |
| `message_level` | `message-level` | int | `4` (`TR_LOG_INFO`) |
| `peer_congestion_algorithm` | `peer-congestion-algorithm` | string | `""` |
| `peer_limit_global` | `peer-limit-global` | uint | `200` |
| `peer_limit_per_torrent` | `peer-limit-per-torrent` | uint | `50` |
| `peer_port` | `peer-port` | uint16 | `51413` |
| `peer_port_random_high` | `peer-port-random-high` | uint16 | `65535` |
| `peer_port_random_low` | `peer-port-random-low` | uint16 | `49152` |
| `peer_port_random_on_start` | `peer-port-random-on-start` | bool | `false` |
| `peer_socket_diffserv` | `peer-socket-tos` | string | `"le"` (`0x04`) |
| `pex_enabled` | `pex-enabled` | bool | `true` |
| `port_forwarding_enabled` | `port-forwarding-enabled` | bool | `true` |
| `preallocation` | `preallocation` | int | `1` (`Sparse`) |
| `preferred_transports` | `preferred_transports` | array | `["utp","tcp"]` (stripped from defaults) |
| `proxy_url` | `proxy_url` | str\|null | `null` |
| `queue_stalled_enabled` | `queue-stalled-enabled` | bool | `true` |
| `queue_stalled_minutes` | `queue-stalled-minutes` | uint | `30` |
| `ratio_limit` | `ratio-limit` | double | `2.0` |
| `ratio_limit_enabled` | `ratio-limit-enabled` | bool | `false` |
| `rename_partial_files` | `rename-partial-files` | bool | `true` |
| `reqq` | `reqq` | uint | `2000` |
| `scrape_paused_torrents_enabled` | `scrape-paused-torrents-enabled` | bool | `true` |
| `script_torrent_added_enabled` | `script-torrent-added-enabled` | bool | `false` |
| `script_torrent_added_filename` | `script-torrent-added-filename` | string | `""` |
| `script_torrent_done_enabled` | `script-torrent-done-enabled` | bool | `false` |
| `script_torrent_done_filename` | `script-torrent-done-filename` | string | `""` |
| `script_torrent_done_seeding_enabled` | `script-torrent-done-seeding-enabled` | bool | `false` |
| `script_torrent_done_seeding_filename` | `script-torrent-done-seeding-filename` | string | `""` |
| `seed_queue_enabled` | `seed-queue-enabled` | bool | `false` |
| `seed_queue_size` | `seed-queue-size` | uint | `10` |
| `sequential_download` | `sequential_download` | bool | `false` |
| `sleep_per_seconds_during_verify` | `sleep-per-seconds-during-verify` | int (ms) | `100` |
| `speed_limit_down` | `speed-limit-down` | uint | `100` |
| `speed_limit_down_enabled` | `speed-limit-down-enabled` | bool | `false` |
| `speed_limit_up` | `speed-limit-up` | uint | `100` |
| `speed_limit_up_enabled` | `speed-limit-up-enabled` | bool | `false` |
| `start_added_torrents` | `start-added-torrents` | bool | `true` |
| `tcp_enabled` | `tcp-enabled` | bool | `true` |
| `torrent_added_verify_mode` | `torrent-added-verify-mode` | string | `"fast"` |
| `torrent_complete_verify_enabled` | `torrent_complete_verify_enabled` | bool | `false` |
| `trash_original_torrent_files` | `trash-original-torrent-files` | bool | `false` |
| `umask` | `umask` | string | `"022"` (`0o22`) |
| `upload_slots_per_torrent` | `upload-slots-per-torrent` | uint | `8` |
| `utp_enabled` | `utp-enabled` | bool | `true` |

### 1.2 `rpc-server.h` (`14`), `session-alt-speeds.h` (`7`) & `daemon.cc` (`5` Net)

| Tr5 Key (`snake_case`) | Tr4 Key | Type | Default | Source |
|---|---|---|---|---|
| `anti_brute_force_enabled` | `anti-brute-force-enabled` | bool | `false` | `rpc-server.h:62,81` |
| `anti_brute_force_threshold` | `anti-brute-force-threshold` | uint | `100` | `rpc-server.h:66,82` |
| `rpc_authentication_required` | `rpc-authentication-required` | bool | `false` | `rpc-server.h:61,83` |
| `rpc_bind_address` | `rpc-bind-address` | string | `"0.0.0.0"` | `rpc-server.h:67,84` |
| `rpc_enabled` | `rpc-enabled` | bool | `false` (daemon: `true`) | `rpc-server.h:63,85`, `daemon.cc:408` |
| `rpc_host_whitelist` | `rpc-host-whitelist` | string | `""` | `rpc-server.h:68,86` |
| `rpc_host_whitelist_enabled` | `rpc-host-whitelist-enabled` | bool | `true` | `rpc-server.h:64,87` |
| `rpc_port` | `rpc-port` | uint16 | `9091` | `rpc-server.h:74,88` |
| `rpc_password` | `rpc-password` | string | `""` (salted `{...}`) | `rpc-server.h:69,89` |
| `rpc_socket_mode` | `rpc-socket-mode` | string | `"0750"` (`0o750`) | `rpc-server.h:73,90` |
| `rpc_url` | `rpc-url` | string | `"/transmission/"` | `rpc-server.h:70,91` |
| `rpc_username` | `rpc-username` | string | `""` | `rpc-server.h:71,92` |
| `rpc_whitelist` | `rpc-whitelist` | string | `"127.0.0.1,::1"` | `rpc-server.h:72,93` |
| `rpc_whitelist_enabled` | `rpc-whitelist-enabled` | bool | `true` | `rpc-server.h:65,94` |
| `alt_speed_enabled` | `alt-speed-enabled` | bool | `false` | `session-alt-speeds.h:54,67` |
| `alt_speed_up` | `alt-speed-up` | uint | `50` | `session-alt-speeds.h:59,68` |
| `alt_speed_down` | `alt-speed-down` | uint | `50` | `session-alt-speeds.h:58,69` |
| `alt_speed_time_enabled` | `alt-speed-time-enabled` | bool | `false` | `session-alt-speeds.h:55,70` |
| `alt_speed_time_day` | `alt-speed-time-day` | uint | `127` (`TR_SCHED_ALL`) | `session-alt-speeds.h:60,71` |
| `alt_speed_time_begin` | `alt-speed-time-begin` | uint | `540` (09:00) | `session-alt-speeds.h:56,72` |
| `alt_speed_time_end` | `alt-speed-time-end` | uint | `1020` (17:00) | `session-alt-speeds.h:57,73` |
| `watch_dir` | `watch-dir` | string | `""` | `daemon.cc:405` |
| `watch_dir_enabled` | `watch-dir-enabled` | bool | `false` | `daemon.cc:406` |
| `watch_dir_force_generic` | `watch-dir-force-generic` | bool | `false` | `daemon.cc:407` |
| `start_paused` | `start_paused` | bool | `false` | `daemon.cc:409` |
| `pidfile` | `pidfile` | string | `""` | `daemon.cc:410` |

## 2. All `47` Daemon CLI Options (`upstream/daemon/daemon.cc:84-163`)

- **`tr_getopt` (`upstream/libtransmission/tr-getopt.cc:103-252`)**: Built-in `-h`/`--help` scanned first across all
  `argv` (`exit(0)`). Matches longest option (`--long`, `--long=arg`, `-short`, `-short=arg`, `-shortarg`, or next
  `argv` if not itself an option). Supports multi-char short flags (`-er`, `-ep`, `-et`, `-gsr`, `-GSR`, `-seq`,
  `-SEQ`). Unknown arg (`TR_OPT_UNK`) exits `1`; missing/unexpected arg (`TR_OPT_ERR`) hits `default:` (`exit 0`).
- **Two-pass parsing (`daemon.cc:169-186,1088-1117`)**: Pass 1 extracts `-g`/`--config-dir` (preserving `tr_optind`)
  to load `settings.json`; pass 2 resets `tr_optind = 1` and overrides `settings_`. `-d`/`--dump-settings` prints
  `settings_` JSON (omitting `preferred_transports` unless in file/CLI) and exits `0`.

| Short | Long | Arg | Effect (`daemon.cc:550-785`) |
|---|---|---|---|
| `-a` | `--allowed` | `<list>` | Set `rpc_whitelist`, `rpc_whitelist_enabled = true` |
| `-b` | `--blocklist` | — | `blocklist_enabled = true` |
| `-B` | `--no-blocklist` | — | `blocklist_enabled = false` |
| `-c` | `--watch-dir` | `<directory>` | Set `watch_dir`, `watch_dir_enabled = true` |
| `-C` | `--no-watch-dir` | — | `watch_dir_enabled = false` |
| — | `--incomplete-dir` | `<directory>` | Set `incomplete_dir`, `incomplete_dir_enabled = true` |
| — | `--no-incomplete-dir` | — | `incomplete_dir_enabled = false` |
| `-d` | `--dump-settings` | — | Dump merged `settings_` JSON to stdout and exit `0` |
| — | `--default-trackers` | `<list>` | Set `default_trackers` |
| `-e` | `--logfile` | `<filename>` | Open/append log file; record path for `SIGHUP` reopen |
| `-f` | `--foreground` | — | Do not daemonize; default log stream to `stderr` |
| `-g` | `--config-dir` | `<path>` | Config dir (pass 1 before loading `settings.json`) |
| `-p` | `--port` | `<port>` | Set `rpc_port` (`uint16_t`) |
| `-t` | `--auth` | — | `rpc_authentication_required = true` |
| `-T` | `--no-auth` | — | `rpc_authentication_required = false` |
| `-u` | `--username` | `<username>` | Set `rpc_username` |
| `-v` | `--password` | `<password>` | Set `rpc_password` |
| `-V` | `--version` | — | Print `transmission-daemon <version>` to `stderr`, exit `0` |
| — | `--log-level` | `<level>` | `off`/`critical`/`error`/`warn`/`info`/`debug`/`trace` -> `message_level` |
| — | `--log-error` | — | Deprecated (`--log-level=error`) |
| — | `--log-info` | — | Deprecated (`--log-level=info`) |
| — | `--log-debug` | — | Deprecated (`--log-level=debug`) |
| `-w` | `--download-dir` | `<path>` | Set `download_dir` |
| — | `--paused` | — | `start_paused = true` |
| `-o` | `--dht` | — | `dht_enabled = true` |
| `-O` | `--no-dht` | — | `dht_enabled = false` |
| `-y` | `--lpd` | — | `lpd_enabled = true` |
| `-Y` | `--no-lpd` | — | `lpd_enabled = false` |
| — | `--preferred-transports` | `<protocol(s)>` | Comma list -> `preferred_transports` array (`utp`/`tcp`) |
| — | `--utp` | — | Deprecated: prepend `"utp"` or `utp_enabled = true` |
| — | `--no-utp` | — | Deprecated: strip `"utp"` or `utp_enabled = false` |
| `-P` | `--peerport` | `<port>` | Set `peer_port` (`uint16_t`) |
| `-m` | `--portmap` | — | `port_forwarding_enabled = true` |
| `-M` | `--no-portmap` | — | `port_forwarding_enabled = false` |
| `-L` | `--peerlimit-global` | `<limit>` | Set `peer_limit_global` (`int64 >= 0`) |
| `-l` | `--peerlimit-torrent` | `<limit>` | Set `peer_limit_per_torrent` (`int64 >= 0`) |
| `-er` | `--encryption-required` | — | `encryption = TR_ENCRYPTION_REQUIRED` (`2`) |
| `-ep` | `--encryption-preferred` | — | `encryption = TR_ENCRYPTION_PREFERRED` (`1`) |
| `-et` | `--encryption-tolerated` | — | `encryption = TR_CLEAR_PREFERRED` (`0`) |
| `-i` | `--bind-address-ipv4` | `<ipv4 addr>` | Set `bind_address_ipv4` |
| `-I` | `--bind-address-ipv6` | `<ipv6 addr>` | Set `bind_address_ipv6` |
| `-r` | `--rpc-bind-address` | `<ip addr>` | Set `rpc_bind_address` |
| `-gsr` | `--global-seedratio` | `ratio` | Set `ratio_limit`, `ratio_limit_enabled = true` |
| `-GSR` | `--no-global-seedratio` | — | `ratio_limit_enabled = false` |
| `-seq` | `--sequential-download` | — | `sequential_download = true` |
| `-SEQ` | `--no-sequential-download` | — | `sequential_download = false` |
| `-x` | `--pid-file` | `<pid-file>` | Set `pidfile` |

## 3. Identity, Config Lock, Signals, Watchdir & Local TZ Sites

- **Client Identity (`CMakeLists.txt:95-97,128-164`, `version.h.in:5-6`, `session.h:12`, `session.cc:184-208,321-324`,
  `web.cc:213-215,621-624`)**: HTTP `User-Agent: Transmission/4.1.4` (`TR_NAME "/" SHORT_VERSION_STRING` passed to
  `CURLOPT_USERAGENT`). Peer-ID uses `-TR4140-` (`PEERID_PREFIX`) + `11` random mod-`36` alphanumeric chars + `1`
  mod-`36` check char (`session.cc:198-206`). `tr-harness` log/RPC comparison normalizer masks only the `12`-char
  tail, keeping `-TR4140-` (product `LogRing` does not mask peer IDs; see
  [seams-errors-logs.md](../02-architecture/seams-errors-logs.md)).
- **15s config lock poll (`daemon.cc:867-902`, `config-dir-lock.cc:19-33`)**: Probes `<config_dir>/lock` via
  `tr_configDirIsContended()`. If contended, logs and sleeps `1s` (`LockRetryInterval`) up to `15s` (`LockPatience`).
  `tr_sessionInit()` then acquires `tr_config_dir_lock`; if `tr_sessionConfigDirIsContended(session)`, exits `1`.
- **Daemonization & Signals (`daemon-posix.cc:34-190`, `daemon.cc:444-463,790-840,1003-1031`)**:
  Non-foreground calls `daemon(true, false)` (or `fork()`+`setsid()`+`/dev/null` stdio). POSIX handles signals via
  `signalfd` (or libevent `evsignal`): `SIGHUP` -> `reconfigure()` (reopens `log_file_name_`, reloads `settings.json`,
  reloads blocklists; deferred via `seen_hup_` if `my_session_ == nullptr`); `SIGINT`/`SIGTERM` -> `stop()`
  (`event_base_loopexit`). `sd_notify(0, "READY=1\n")` runs once before `event_base_dispatch` (`daemon.cc:1031`); a
  `1s` `periodic_update` timer pumps logs and calls `report_status()` (`sd_notify("STATUS=...")`, `daemon.cc:451-463`).
- **Watchdir (`daemon.cc:188-273,960-978`, `watchdir-inotify.cc:44,94`, `watchdir.h:64`, `watchdir-base.h:151-152`)**:
  Starts `Watchdir` when `watch_dir_enabled` (`inotify` on Linux or `1000ms` generic poll); see
  [protocols.md](protocols.md) and [rpc-daemon.md](../02-architecture/rpc-daemon.md).
- **Local TZ Call Sites (`3` `std::localtime` vs `1` `gmtime`)**:
  - `upstream/libtransmission/log.cc:207-214` (`tr_logGetTimeStr`): formats local timestamp `%FT%R:` + ms `%S` +
    `%z` (includes milliseconds) on log entries.
  - `upstream/libtransmission/session-alt-speeds.cc:82` (`is_active_minute`): maps `time_t` to local
    `(tm_wday, tm_hour, tm_min)` for the `10080`-bit weekly turtle schedule.
  - `upstream/libtransmission/torrent.cc:416` (`run_script`): formats `TR_TIME_LOCALTIME` (`%a %b %d %T %Y\n`).
  - Contrast: `upstream/libtransmission/rpc-server.cc:276-277` (`add_time_header`) uses UTC `fmt::gmtime(now)`.
