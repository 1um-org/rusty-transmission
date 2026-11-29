# Upstream `4.1.4` RPC Catalog & `api-compat` SSOT

Canonical specification of `transmission-daemon 4.1.4` JSON-RPC 2.0, legacy Tr4 translation, and HTTP gate behavior
from `upstream/libtransmission/{rpcimpl.{h,cc},rpc-server.{h,cc},api-compat.{h,cc},session-id.{h,cc},crypto-utils.cc}`.
See [01-upstream.md](../01-upstream.md) for subsystem threading, [enums-and-rpc-wire.md](enums-and-rpc-wire.md) for HTTP
error bodies/`Content-Type`/JSON-RPC errors/enum spellings, [settings-cli.md](settings-cli.md) for settings/CLI,
[rpc-daemon.md](../02-architecture/rpc-daemon.md) for Rust HTTP/RPC hardening, and
[image-rpc-contract.md](../03-current-port/image-rpc-contract.md) for container RPC contract.

## 1. JSON-RPC 2.0 Dispatch, Error Codes & All `24` Methods

- **Constants** (`rpcimpl.h:14-24`, `rpcimpl.cc:182-184`): `JsonRpc::Version = "2.0"`, `TrRpcVersionSemver = "6.0.1"`
  (`Major = 6`), `RpcVersion = 19`, `RpcVersionMin = 14`, `RecentlyActiveSeconds = 60`.
- **Dispatch** (`rpcimpl.cc:2816-2986`): parses JSON; accepts request object or batch array (`tr_variant::Vector`).
  If `"jsonrpc":"2.0"` is absent (non-batch), runs `api_compat::convert_incoming_data()` and converts response back to
  `Style::Tr4` (`:220-223,2838-2851`). Notifications (`is_jsonrpc && !id.has_value()`) with `!has_side_effects`
  short-circuit (`:2899-2916`); notifications yield empty `tr_variant` (HTTP `204`). `UB-rpc-401`: empty batch `[]`
  loops `0` times in `tr_rpc_request_exec_batch` (`:2927-2958`), returning no response (callback never fires).
- **Error codes** (`JsonRpc::Error::Code`, `rpcimpl.h:28-45`, `rpcimpl.cc:59-96`; payloads and `port_test` `ip_protocol`
  in [enums-and-rpc-wire.md](enums-and-rpc-wire.md)): `-32700` `PARSE_ERROR`, `-32600`
  `INVALID_REQUEST`, `-32601` `METHOD_NOT_FOUND`, `-32602` `INVALID_PARAMS`, `-32603` `INTERNAL_ERROR`, `0` `SUCCESS`,
  `1` `SET_ANNOUNCE_LIST`, `2` `INVALID_TRACKER_LIST`, `3` `PATH_NOT_ABSOLUTE`, `4` `UNRECOGNIZED_INFO`,
  `5` `SYSTEM_ERROR`, `6` `FILE_IDX_OOR`, `7` `PIECE_IDX_OOR`, `8` `HTTP_ERROR`, `9` `CORRUPT_TORRENT`.

### Sync (`20`, `rpcimpl.cc:2780-2801`) & Async (`4`, `:2805-2810`) Methods

| Mode | Method (`TR_KEY_*`) | Handler & Line | SE | Key Arguments / Response Notes |
|---|---|---|---|---|
| Sync | `free_space` | `freeSpace` `:2729` | `false` | Arg: abs `path`; Out: `path`, `size_bytes`, `total_size` |
| Sync | `group_get` | `groupGet` `:1904` | `false` | Arg: opt `name` (str/arr); Out: `group[]` (`6` keys) |
| Sync | `group_set` | `groupSet` `:1936` | `true` | Req `name`; opt `honors_session_limits`, `speed_limit_*` |
| Sync | `queue_move_bottom` | `queueMoveBottom` `:335` | `true` | `ids`; move torrents to queue bottom |
| Sync | `queue_move_down` | `queueMoveDown` `:324` | `true` | `ids`; move torrents down one slot |
| Sync | `queue_move_top` | `queueMoveTop` `:302` | `true` | `ids`; move torrents to queue top |
| Sync | `queue_move_up` | `queueMoveUp` `:313` | `true` | `ids`; move torrents up one slot |
| Sync | `session_close` | `sessionClose` `:2767` | `true` | Fires `TR_RPC_SESSION_CLOSE`; empty result |
| Sync | `session_get` | `sessionGet` `:2708` | `false` | Opt `fields[]` (all `62` if omitted); §4 |
| Sync | `session_set` | `sessionSet` `:2679` | `true` | Sets any of `52` writable keys; `SESSION_CHANGED` |
| Sync | `session_stats` | `sessionStats` `:1985` | `false` | `{active,paused}_torrent_count`, speeds, `*_stats` |
| Sync | `torrent_get` | `torrentGet` `:983` | `false` | Req `fields[]`; opt `ids`, `format`; `80` fields (§2) |
| Sync | `torrent_reannounce` | `torrentReannounce` `:420` | `true` | `ids`; `tr_torrentManualUpdate` if eligible |
| Sync | `torrent_remove` | `torrentRemove` `:401` | `true` | `ids` + opt `delete_local_data` (def `false`) |
| Sync | `torrent_set` | `torrentSet` `:1251` | `true` | `ids` + `25` writable torrent args (§3) |
| Sync | `torrent_set_location` | `torrentSetLocation` `:1404` | `true` | Req abs `location`; opt `move` (def `false`) |
| Sync | `torrent_start` | `torrentStart` `:346` | `true` | `ids`; sorted by `CompareQueuePosition` |
| Sync | `torrent_start_now` | `torrentStartNow` `:365` | `true` | `ids`; `CompareQueuePosition`, bypasses queue |
| Sync | `torrent_stop` | `torrentStop` `:384` | `true` | `ids`; `stop_soon()` if not `TR_STATUS_STOPPED` |
| Sync | `torrent_verify` | `torrentVerify` `:437` | `true` | `ids`; calls `tr_torrentVerify(tor)` |
| Async | `blocklist_update` | `blocklistUpdate` `:1635` | `true` | Fetch `blocklistUrl()`, gunzip; `blocklist_size` |
| Async | `port_test` | `portTest` `:1507` | `false` | `portcheck`, opt `ip_protocol`; `port_is_open` |
| Async | `torrent_add` | `torrentAdd` `:1746` | `true` | `15` args (§3); `torrent_{added,duplicate}` |
| Async | `torrent_rename_path` | `torrentRenamePath` `:1454` | `true` | `1` id, `path`, `name`; Out `id,path,name` |

## 2. `torrent-get`: `80` Fields, `ids` Selectors & Output Formats

- **`ids` modes** (`getTorrents`, `rpcimpl.cc:236-290,988-1008`): (1) omitted -> all torrents; (2) integer `id`, string
  `hash_string`, or array of ints/strings; (3) `"recently_active"` (Tr4 `"recently-active"`, `60s` window) selects
  changed torrents; `removed` is populated **only** when `ids` is bare string `"recently_active"` (`:996-1008`, NOT
  inside arrays).
- **Formats** (`TrFormat`, `:186-190,973-1051`): `"object"` (default: `torrents: [{field: val, ...}]`) vs `"table"`
  (`torrents: [["field1", ...], [val1, ...]]` where row `0` is header names). Unknown `fields` entries are ignored;
  empty resolved `keys` returns `INVALID_PARAMS` (`"no fields specified"`).
- **All `80` `isSupportedTorrentGetField` keys** (`rpcimpl.cc:686-775`):
  `activity_date`, `added_date`, `availability`, `bandwidth_priority`, `bytes_completed`, `comment`, `corrupt_ever`,
  `creator`, `date_created`, `desired_available`, `done_date`, `download_dir`, `download_limit`, `download_limited`,
  `downloaded_ever`, `edit_date`, `error`, `error_string`, `eta`, `eta_idle`, `file_count`, `file_stats`, `files`,
  `group`, `hash_string`, `have_unchecked`, `have_valid`, `honors_session_limits`, `id`, `is_finished`, `is_private`,
  `is_stalled`, `labels`, `left_until_done`, `magnet_link`, `manual_announce_time`, `max_connected_peers`,
  `metadata_percent_complete`, `name`, `peer_limit`, `peers`, `peers_connected`, `peers_from`, `peers_getting_from_us`,
  `peers_sending_to_us`, `percent_complete`, `percent_done`, `piece_count`, `piece_size`, `pieces`,
  `primary_mime_type`, `priorities`, `queue_position`, `rate_download`, `rate_upload`, `recheck_progress`,
  `seconds_downloading`, `seconds_seeding`, `seed_idle_limit`, `seed_idle_mode`, `seed_ratio_limit`, `seed_ratio_mode`,
  `sequential_download`, `sequential_download_from_piece`, `size_when_done`, `source`, `start_date`, `status`,
  `torrent_file`, `total_size`, `tracker_list`, `tracker_stats`, `trackers`, `upload_limit`, `upload_limited`,
  `upload_ratio`, `uploaded_ever`, `wanted`, `webseeds`, `webseeds_sending_to_us`.
- **Nested object keys** (`rpcimpl.cc:492-660`):
  - `files` (`5`): `begin_piece`, `bytes_completed`, `end_piece`, `length`, `name`. `file_stats` (`3`):
    `bytes_completed`, `priority`, `wanted`.
  - `peers_from` (`7`): `from_cache`, `from_dht`, `from_incoming`, `from_lpd`, `from_ltep`, `from_pex`, `from_tracker`.
  - `peers` (`19`): `address`, `client_is_choked`, `client_is_interested`, `client_name`, `peer_id` (b64), `flag_str`,
    `is_downloading_from`, `is_encrypted`, `is_incoming`, `is_utp`, `is_uploading_to`, `peer_is_choked`,
    `peer_is_interested`, `port`, `progress`, `rate_to_client`, `rate_to_peer`, `bytes_to_peer`, `bytes_to_client`.
  - `trackers` (`5`): `announce`, `id`, `scrape`, `sitename`, `tier`.
  - `tracker_stats` (`28`): `announce`, `announce_state`, `download_count`, `downloader_count`, `has_announced`,
    `has_scraped`, `host`, `id`, `is_backup`, `last_announce_peer_count`, `last_announce_result`,
    `last_announce_start_time`, `last_announce_succeeded`, `last_announce_time`, `last_announce_timed_out`,
    `last_scrape_result`, `last_scrape_start_time`, `last_scrape_succeeded`, `last_scrape_time`,
    `last_scrape_timed_out`, `leecher_count`, `next_announce_time`, `next_scrape_time`, `scrape`, `scrape_state`,
    `seeder_count`, `sitename`, `tier`.

## 3. `torrent-add` (`15` Args) & `torrent-set` (`25` Args)

- **`torrent-add` (`15` args, `rpcimpl.cc:1746-1883`)**: requires `filename` (HTTP/HTTPS/FTP/SFTP URL via `isCurlURL`
  `:1724-1729`, local `.torrent` path, or magnet URI) or base64 `metainfo`; rejects relative `download_dir`
  (`PATH_NOT_ABSOLUTE`). Optional args: `download_dir`, `cookies`, `paused`, `peer_limit`, `bandwidth_priority`,
  `files_unwanted`, `files_wanted`, `priority_low`, `priority_normal`, `priority_high`, `labels` (`make_labels` `:1056`
  rejects empty or comma-containing strings -> `INVALID_PARAMS`), `sequential_download`,
  `sequential_download_from_piece`.
- **`torrent-set` (`25` args, `rpcimpl.cc:1251-1402`)**: operates on `ids` selector; empty index vectors in
  `files_{un,}wanted` or `priority_{low,normal,high}` apply to all files (`:1109-1113`). Keys: `bandwidth_priority`,
  `group`, `labels`, `files_unwanted`, `files_wanted`, `peer_limit`, `priority_high`, `priority_low`, `priority_normal`,
  `download_limit`, `sequential_download`, `sequential_download_from_piece`, `download_limited`,
  `honors_session_limits`, `upload_limit`, `upload_limited`, `seed_idle_limit`, `seed_idle_mode`,
  `seed_ratio_limit`, `seed_ratio_mode`, `queue_position`, `tracker_add`, `tracker_remove`, `tracker_replace`,
  `tracker_list` (see [enums-and-rpc-wire.md](enums-and-rpc-wire.md) for `tracker_replace` and enum spellings).

## 4. `session-get` / `session-set`: `62` Keys (`52` Writable + `10` Read-Only)

Defined in `session_accessors()` (`rpcimpl.cc:2056-2648`): `56` explicit `map.try_emplace` (`46` writable + `10`
read-only) plus `6` keys generated by iterating `tr_session::Scripts` (`session.h:1336-1342`, all `6` writable).
- **Read-only (`10`, setter = `nullptr`)**: `blocklist_size`, `config_dir`, `download_dir_free_space`, `rpc_version`,
  `rpc_version_minimum`, `rpc_version_semver`, `session_id`, `tcp_enabled`, `units` (`6` keys from `values_get_units()`
  `:2020-2047`), `version`.
- **Writable explicit (`46`)**: `alt_speed_down`, `alt_speed_enabled`, `alt_speed_time_begin`, `alt_speed_time_day`,
  `alt_speed_time_enabled`, `alt_speed_time_end`, `alt_speed_up`, `anti_brute_force_enabled`,
  `anti_brute_force_threshold`, `blocklist_enabled`, `blocklist_url`, `cache_size_mib`, `default_trackers`,
  `dht_enabled`, `download_dir`, `download_queue_enabled`, `download_queue_size`, `encryption`, `idle_seeding_limit`,
  `idle_seeding_limit_enabled`, `incomplete_dir`, `incomplete_dir_enabled`, `lpd_enabled`, `peer_limit_global`,
  `peer_limit_per_torrent`, `peer_port`, `peer_port_random_on_start`, `pex_enabled`, `port_forwarding_enabled`,
  `preferred_transports`, `queue_stalled_enabled`, `queue_stalled_minutes`, `rename_partial_files`, `reqq`,
  `seed_ratio_limit`, `seed_ratio_limited`, `seed_queue_enabled`, `seed_queue_size`, `sequential_download`,
  `speed_limit_down`, `speed_limit_down_enabled`, `speed_limit_up`, `speed_limit_up_enabled`, `start_added_torrents`,
  `trash_original_torrent_files`, `utp_enabled`.
- **Writable `Scripts` loop (`6`, `:2620-2645`)**: `script_torrent_added_enabled`, `script_torrent_added_filename`,
  `script_torrent_done_enabled`, `script_torrent_done_filename`, `script_torrent_done_seeding_enabled`,
  `script_torrent_done_seeding_filename`.

## 5. `api-compat`: Wire Envelopes, Value Maps, `212` `RpcKeys` & `139` `SessionKeys`

- **Wire envelope (`convert_jsonrpc`, `api-compat.cc:838-1009`)**:
  - **Tr5 (JSON-RPC 2.0)** <-> **Tr4 (Legacy)**: `"jsonrpc":"2.0"` added/stripped; `"id"` <-> `"tag"` (non-int `id`
    dropped in Tr4); request `"params"` <-> `"arguments"`; success response moves `"result"` object <-> `"arguments"` +
    `"result":"success"`; error response maps `error.{code,message,data.{error_string,result}}` <-> top-level `result`
    string + `arguments` (`METHOD_NOT_FOUND` uses `"no method name"`).
- **`guess_error_code` (`:412-449`)**: lowercases Tr4 `result`; `"success"` -> `0`; else first substring match across
  `14` phrases: `"absolute"`->`3`, `"couldn't fetch blocklist"`->`8`, `"couldn't save"`->`5`,
  `"couldn't test port"`->`8`, `"file index out of range"`->`6`, `"invalid ip protocol"`->`-32602`,
  `"invalid or corrupt torrent"`->`9`, `"invalid tracker list"`->`2`, `"labels cannot"`->`-32602`,
  `"no filename or metainfo specified"`->`-32602`, `"no location"`->`-32602`, `"torrent-rename-path requires 1 torrent"`
  ->`-32602`, `"unrecognized info"`->`4`, `"no method name"`->`-32601` (else `0`).
- **Value translations (`:588-835`)**:
  - `encryption`: RPC Tr5 `"allowed"` <-> Tr4 `"tolerated"` (`"preferred"`/`"required"` unchanged); settings files Tr4
    uses int `0`/`1`/`2` (`TR_CLEAR_PREFERRED`/`TR_ENCRYPTION_PREFERRED`/`TR_ENCRYPTION_REQUIRED`) <-> Tr5 strings.
  - `wanted` (`torrent-get` object & table rows): Tr5 `bool` <-> Tr4 `0`/`1` integers (`:729-809`).
  - `sort_mode` (`10`) & `filter_mode` (`8`) in settings: `snake_case` <-> `kebab-case` (`:590-632`).
  - Strings inside `method`, `fields`, `ids`, `torrents` (table row `0`) also translate via `convert_key` (`:637`).
- **Runtime `convert_key` overrides (`:517-542`)**: `download_dir` -> Tr4 `downloadDir` in `torrent-{get,set}`, else
  `download-dir`; `total_size` -> Tr4 `total_size` in `free-space` response, `totalSize` in `torrent-get`.
- **`RpcKeys` (`212` pairs, `api-compat.cc:35-249`)**:
  - **`110` `snake_case -> camelCase`**:
    `active_torrent_count`, `activity_date`, `added_date`, `announce_state`, `bandwidth_priority`, `bytes_completed`,
    `client_is_choked`, `client_is_interested`, `client_name`, `corrupt_ever`, `date_created`, `desired_available`,
    `done_date`, `download_count`, `download_limit`, `download_limited`, `download_speed`, `downloaded_bytes`,
    `downloaded_ever`, `edit_date`, `error_string`, `eta_idle`, `file_stats`, `files_added`, `flag_str`, `from_cache`,
    `from_dht`, `from_incoming`, `from_lpd`, `from_ltep`, `from_pex`, `from_tracker`, `has_announced`, `has_scraped`,
    `hash_string`, `have_unchecked`, `have_valid`, `honors_session_limits`, `is_backup`, `is_downloading_from`,
    `is_encrypted`, `is_finished`, `is_incoming`, `is_private`, `is_stalled`, `is_uploading_to`,
    `last_announce_peer_count`, `last_announce_result`, `last_announce_start_time`, `last_announce_succeeded`,
    `last_announce_time`, `last_announce_timed_out`, `last_scrape_result`, `last_scrape_start_time`,
    `last_scrape_succeeded`, `last_scrape_time`, `last_scrape_timed_out`, `leecher_count`, `left_until_done`,
    `magnet_link`, `manual_announce_time`, `max_connected_peers`, `metadata_percent_complete`, `next_announce_time`,
    `next_scrape_time`, `paused_torrent_count`, `peer_is_choked`, `peer_is_interested`, `peers_connected`, `peers_from`,
    `peers_getting_from_us`, `peers_sending_to_us`, `percent_complete`, `percent_done`, `piece_count`, `piece_size`,
    `queue_position`, `rate_download`, `rate_to_client`, `rate_to_peer`, `rate_upload`, `recheck_progress`,
    `scrape_state`, `seconds_active`, `seconds_downloading`, `seconds_seeding`, `seed_idle_limit`, `seed_idle_mode`,
    `seed_ratio_limit`, `seed_ratio_limited`, `seed_ratio_mode`, `seeder_count`, `session_count`, `size_when_done`,
    `start_date`, `torrent_count`, `torrent_file`, `total_size`, `tracker_add`, `tracker_list`, `tracker_remove`,
    `tracker_replace`, `tracker_stats`, `upload_limit`, `upload_limited`, `upload_ratio`, `upload_speed`,
    `uploaded_bytes`, `uploaded_ever`, `webseeds_sending_to_us`.
  - **`100` `snake_case -> kebab-case`**:
    `alt_speed_down`, `alt_speed_enabled`, `alt_speed_time_begin`, `alt_speed_time_day`, `alt_speed_time_enabled`,
    `alt_speed_time_end`, `alt_speed_up`, `anti_brute_force_enabled`, `anti_brute_force_threshold`, `blocklist_enabled`,
    `blocklist_size`, `blocklist_url`, `config_dir`, `cumulative_stats`, `current_stats`, `default_trackers`,
    `delete_local_data`, `dht_enabled`, `download_dir`, `download_dir_free_space`, `download_queue_enabled`,
    `download_queue_size`, `file_count`, `files_unwanted`, `files_wanted`, `idle_seeding_limit`,
    `idle_seeding_limit_enabled`, `incomplete_dir`, `incomplete_dir_enabled`, `lpd_enabled`, `memory_bytes`,
    `memory_units`, `peer_limit`, `peer_limit_global`, `peer_limit_per_torrent`, `peer_port`,
    `peer_port_random_on_start`, `pex_enabled`, `port_forwarding_enabled`, `port_is_open`, `primary_mime_type`,
    `priority_high`, `priority_low`, `priority_normal`, `queue_stalled_enabled`, `queue_stalled_minutes`,
    `recently_active`, `rename_partial_files`, `rpc_host_whitelist`, `rpc_host_whitelist_enabled`, `rpc_version`,
    `rpc_version_minimum`, `rpc_version_semver`, `script_torrent_added_enabled`, `script_torrent_added_filename`,
    `script_torrent_done_enabled`, `script_torrent_done_filename`, `script_torrent_done_seeding_enabled`,
    `script_torrent_done_seeding_filename`, `seed_queue_enabled`, `seed_queue_size`, `session_id`, `size_bytes`,
    `size_units`, `speed_bytes`, `speed_limit_down`, `speed_limit_down_enabled`, `speed_limit_up`,
    `speed_limit_up_enabled`, `speed_units`, `start_added_torrents`, `tcp_enabled`, `torrent_added`,
    `torrent_duplicate`, `trash_original_torrent_files`, `utp_enabled`, `blocklist_update`, `free_space`, `group_get`,
    `group_set`, `port_test`, `queue_move_bottom`, `queue_move_down`, `queue_move_top`, `queue_move_up`,
    `session_close`, `session_get`, `session_set`, `session_stats`, `torrent_add`, `torrent_get`, `torrent_reannounce`,
    `torrent_remove`, `torrent_rename_path`, `torrent_set`, `torrent_set_location`, `torrent_start`,
    `torrent_start_now`, `torrent_stop`, `torrent_verify`.
  - **`2` irregular pairs**: `cache_size_mib <-> cache-size-mb`, `is_utp <-> isUTP`.
- **`SessionKeys` (`139` pairs, `api-compat.cc:251-391`)**:
  - **`136` `snake_case -> kebab-case`**:
    `activity_date`, `added_date`, `alt_speed_down`, `alt_speed_enabled`, `alt_speed_time_begin`, `alt_speed_time_day`,
    `alt_speed_time_enabled`, `alt_speed_time_end`, `alt_speed_up`, `announce_ip`, `announce_ip_enabled`,
    `anti_brute_force_enabled`, `anti_brute_force_threshold`, `bandwidth_priority`, `bind_address_ipv4`,
    `bind_address_ipv6`, `blocklist_date`, `blocklist_enabled`, `blocklist_updates_enabled`, `blocklist_url`,
    `compact_view`, `default_trackers`, `details_window_height`, `details_window_width`, `dht_enabled`, `done_date`,
    `download_dir`, `download_queue_enabled`, `download_queue_size`, `downloaded_bytes`, `downloading_time_seconds`,
    `files_added`, `filter_mode`, `filter_text`, `filter_trackers`, `idle_limit`, `idle_mode`, `idle_seeding_limit`,
    `idle_seeding_limit_enabled`, `incomplete_dir`, `incomplete_dir_enabled`, `inhibit_desktop_hibernation`,
    `lpd_enabled`, `main_window_height`, `main_window_is_maximized`, `main_window_layout_order`, `main_window_width`,
    `main_window_x`, `main_window_y`, `max_peers`, `message_level`, `open_dialog_dir`, `peer_congestion_algorithm`,
    `peer_limit_global`, `peer_limit_per_torrent`, `peer_port`, `peer_port_random_high`, `peer_port_random_low`,
    `peer_port_random_on_start`, `peers2_6`, `pex_enabled`, `port_forwarding_enabled`, `prompt_before_exit`,
    `queue_stalled_enabled`, `queue_stalled_minutes`, `ratio_limit`, `ratio_limit_enabled`, `ratio_mode`,
    `read_clipboard`, `remote_session_enabled`, `remote_session_host`, `remote_session_https`,
    `remote_session_password`, `remote_session_port`, `remote_session_username`, `rename_partial_files`,
    `rpc_authentication_required`, `rpc_bind_address`, `rpc_enabled`, `rpc_host_whitelist`,
    `rpc_host_whitelist_enabled`, `rpc_password`, `rpc_port`, `rpc_socket_mode`, `rpc_url`, `rpc_username`,
    `rpc_whitelist`, `rpc_whitelist_enabled`, `scrape_paused_torrents_enabled`, `script_torrent_added_enabled`,
    `script_torrent_added_filename`, `script_torrent_done_enabled`, `script_torrent_done_filename`,
    `script_torrent_done_seeding_enabled`, `script_torrent_done_seeding_filename`, `seconds_active`,
    `seed_queue_enabled`, `seed_queue_size`, `seeding_time_seconds`, `session_count`, `show_backup_trackers`,
    `show_extra_peer_details`, `show_filterbar`, `show_notification_area_icon`, `show_options_window`,
    `show_statusbar`, `show_toolbar`, `show_tracker_scrapes`, `sleep_per_seconds_during_verify`, `sort_mode`,
    `sort_reversed`, `speed_Bps`, `speed_limit_down`, `speed_limit_down_enabled`, `speed_limit_up`,
    `speed_limit_up_enabled`, `start_added_torrents`, `start_minimized`, `statusbar_stats`, `tcp_enabled`,
    `time_checked`, `torrent_added_notification_enabled`, `torrent_added_verify_mode`,
    `torrent_complete_notification_enabled`, `torrent_complete_sound_command`, `torrent_complete_sound_enabled`,
    `trash_can_enabled`, `trash_original_torrent_files`, `upload_slots_per_torrent`, `uploaded_bytes`,
    `use_global_speed_limit`, `use_speed_limit`, `utp_enabled`, `watch_dir`, `watch_dir_enabled`,
    `watch_dir_force_generic`.
  - **`3` irregular pairs**: `cache_size_mib <-> cache-size-mb`, `peer_socket_diffserv <-> peer-socket-tos`,
    `remote_session_requires_authentication <-> remote-session-requres-authentication` (upstream typo).

## 6. HTTP Server 5-Stage Gate Order & Transport (`rpc-server.cc`)

Allowed HTTP methods: `GET`, `POST`, `OPTIONS` (`:785`); methods outside `GET|POST|OPTIONS` return **`501 Not
Implemented`** from libevent (`third-party/libevent/http.c:3484`). **`405 Method Not Allowed`** is strictly for
non-`POST` on `rpc*` (`:399`) or non-`GET` on `serve_file` (`:282`, which adds `Allow: GET`). Every response includes
`Server: Transmission`, `X-Frame-Options: SAMEORIGIN`, and `Content-Security-Policy: frame-ancestors 'self'`
(`:182-187,538-539`); `Date` (and `Expires`) use UTC `gmtime` (`:274-278`) **only** on `serve_file` web-file responses
(`:298-300`). `unix:` socket bind (`:1005-1009`) disables both IP and Host whitelists; whitelist strings parse `,`/`;`
separators with whitespace trim (`:867-883`). Exact HTTP error bodies/`Content-Type` live in
[enums-and-rpc-wire.md](enums-and-rpc-wire.md). Gate order (`:541-650`):
1. **Anti-brute-force & IP whitelist**: (a) off by default (`is_anti_brute_force_enabled = false`, `rpc-server.h:62`);
   if enabled and `login_attempts_ >= anti_brute_force_limit` (`:541-549`; default `100`, `rpc-server.h:66`), return
   **`403`**; (b) `is_address_allowed` normalizes `::ffff:` IPv4-mapped IPv6 to IPv4 before `tr_wildmat` against
   `whitelist_` (`rpc-server.cc:409-419`), else **`403`** (bypassed on `unix:` `:1005-1009`).
2. **`OPTIONS` preflight**: `OPTIONS` returns **`200`** immediately (`:560-564`) before Basic Auth.
3. **Basic Auth**: if `authentication_required`, checks `Basic <b64(user:pass)>` against `username` + `tr_ssha1`
   `salted_password` (`{<40-hex><salt>}`, literal `{` + 40 lowercase hex chars of `SHA-1(plaintext || salt)` +
   variable-length `salt`, 8-char `[0-9a-zA-Z./]` on write, `>=0` on verify; `crypto-utils.cc:46-99`,
   `rpc-server.cc:486-509`). Failure adds `WWW-Authenticate: Basic realm="Transmission"`, increments `login_attempts_`,
   and returns **`401`** (`:566-580`); success resets `login_attempts_ = 0` (`:582`).
4. **Route prefix & `web/`**: strips `{url}` (default `/transmission/`); URIs **outside** `{url}` also map
   `location = ""` (`:586`). Empty `location` or `"web"` sets `Location: {url}web/` and returns **`301`** (`:588-592`,
   NOT `404`); `"web/*"` calls `handle_web_client` -> **`404`** when UI omitted (`web_client_dir_` empty) or `..`
   traversal (`:308-365`).
5. **Host whitelist -> CSRF -> `rpc*`**:
   - **Host whitelist (`421`, `:434-477,598-614`)**: rejects DNS rebinding unless password auth enabled, host whitelist
     disabled, `Host` is IP literal (`evutil_parse_sockaddr_port`), `Host` (port stripped) is `localhost`/`localhost.`,
     `unix:` bind (`:1005-1009`), or `tr_wildmat` matches `host_whitelist_`.
   - **CSRF `X-Transmission-Session-Id` (`409`, `:479-484,616-636`)**: compares header to `session->sessionId()`
     (`48`-char `[0-9a-zA-Z]` rotating every `3600s` in `session-id.h:46-47`, `session-id.cc:95-170`); mismatch emits
     `X-Transmission-Session-Id` + `X-Transmission-Rpc-Version: 6.0.1` and **`409`**.
   - **RPC (`rpc*`, `:367-400,638-650`)**: `rpc*` is a prefix match (`:638`); `POST` dispatches (**`200`** JSON or
     **`204`** notification), non-`POST` -> **`405`** (`:399`); unknown URI inside `{url}` -> **`404`** raw URI echo
     (`:649`).
- **Response-only `gzip` (`make_response`, `:177,232-272`)**: if `Accept-Encoding` contains `gzip`, compresses via
  `libdeflate` level `6` and sets `Content-Encoding: gzip` only when `0 < compressed_len < raw_len`.
