# Upstream 4.1.4 Enums, Wire Formats & Runtime Quirks

Canonical reference for enum spellings, `torrent_get` value types, HTTP/JSON-RPC wire quirks, and config/log
runtime behavior in `upstream/`. Complements [rpc-catalog.md](rpc-catalog.md) and [settings-cli.md](settings-cli.md).

## 1. Accepted Enum Spellings

`serializer::Field::load` silently keeps the default on wrong JSON types or unparsable strings
(`upstream/libtransmission/serializer.h`). String matching trims (`tr_strv_strip`) and lowercases (`tr_strlower`).

- **`encryption`** (`tr_encryption_mode`, `upstream/libtransmission/serializer.cc:99-151`, `transmission.h:74-79`,
  `api-compat.cc:395-401,694-725,821-829`): writes `"required"` / `"preferred"` / `"allowed"` (Tr4 settings file writes
  int `2` / `1` / `0`); loads `"required"`=`2`, `"preferred"`=`1`, `"allowed"`=`0`, or int `0..2`. Legacy RPC mapping is
  bidirectional: `Tr5` incoming `"tolerated"` -> `"allowed"` AND `Tr4` outgoing `"allowed"` -> `"tolerated"`
  (`api-compat.cc:821-829`).
- **`preallocation`** (`tr_open_files::Preallocation`, `upstream/libtransmission/serializer.cc:268-312`,
  `open-files.h:27-32`): writes int `0`/`1`/`2`; loads `"off"`/`"none"`=`0`, `"fast"`/`"sparse"`=`1`, `"full"`=`2`, or
  int `0..2`.
- **`preferred_transports`** (`tr_preferred_transport`, `upstream/libtransmission/serializer.cc:316-406`,
  `peer-io.h:55-60`, `session.h:408-418`, `session.cc:489,940-985`): writes `["utp","tcp"]`; loads array (loop runs over
  `min(size, 2)` at `serializer.cc:358`, so `>2` items truncate to first two and succeed if valid without duplicates;
  `[]` is valid; any invalid/duplicate item in first two rejects the field) or single `"utp"`=`0` / `"tcp"`=`1` / int
  `0..1`. Presence precedence (`session.h:408-418`): when key `preferred_transports` is present in loaded map,
  `fixup_from_preferred_transports()` derives booleans from list; when absent, `fixup_to_preferred_transports()`
  rebuilds list from booleans (`utp` first, `tcp` last).
- **`message_level` / `--log-level`** (`tr_log_level`, `upstream/libtransmission/serializer.cc:155-201`,
  `log.cc:306-341`, `log.h:17-42`, `upstream/daemon/daemon.cc:735-745`): writes int `0..6`; loads `"off"`=`0`,
  `"critical"`=`1`, `"error"`=`2`, `"warn"`=`3`, `"info"`=`4`, `"debug"`=`5`, `"trace"`=`6`, or int `0..6`.
- **`torrent_added_verify_mode`** (`tr_verify_added_mode`, `upstream/libtransmission/serializer.cc:493-542`,
  `transmission.h:64-72`): writes `"fast"` / `"full"`; loads `"fast"`=`0` (`TR_VERIFY_ADDED_FAST`), `"full"`=`1`
  (`TR_VERIFY_ADDED_FULL`), or int `0..1`.
- **`umask` & `rpc_socket_mode`** (`upstream/libtransmission/serializer.cc:205-228`, `session.h:485`,
  `rpc-server.h:73`): writes octal `"{:#03o}"` (`"022"`, `"0750"`); loads octal string (`tr_num_parse(..., 8)`) or JSON
  int.
- **`seed_ratio_mode` & `seed_idle_mode`** (`tr_ratiolimit` / `tr_idlelimit`,
  `upstream/libtransmission/transmission.h:1012-1040`, `rpcimpl.cc:903-908,1354-1367`): not in `serializer.cc`; RPC
  `torrent_get`/`torrent_set` use unchecked int `0` (`GLOBAL`), `1` (`SINGLE`), `2` (`UNLIMITED`).
- **`sort_mode` & `filter_mode`** (`upstream/libtransmission/api-compat.cc:590-632`): GUI settings only (not in
  `serializer.cc`); `api_compat` converts `10` sort strings (`sort_by_{activity,age,eta,id,name,progress,queue,ratio,`
  `size,state}` <-> `sort-by-*`) and `8` filter strings (`show_{active,all,downloading,error,finished,paused,seeding,`
  `verifying}` <-> `show-*`).

### `peer_socket_diffserv`: All `28` Names & Numeric Rules (`upstream/libtransmission/net.h:642-701`)

- **22 DSCP names**: `cs0` (`0x00`), `le` (`0x04`), `cs1` (`0x20`), `af11` (`0x28`), `af12` (`0x30`), `af13` (`0x38`),
  `cs2` (`0x40`), `af21` (`0x48`), `af22` (`0x50`), `af23` (`0x58`), `cs3` (`0x60`), `af31` (`0x68`), `af32` (`0x70`),
  `af33` (`0x78`), `cs4` (`0x80`), `af41` (`0x88`), `af42` (`0x90`), `af43` (`0x98`), `cs5` (`0xa0`), `ef` (`0xb8`),
  `cs6` (`0xc0`), `cs7` (`0xe0`).
- **6 legacy TOS names**: `routine` (`0x00`), `lowcost` (`0x02`), `mincost` (`0x02`), `reliable` (`0x04`),
  `throughput` (`0x08`), `lowdelay` (`0x10`).
- **Numeric & canonical output (`upstream/libtransmission/serializer.cc:464-489`, `net.cc:114-145`)**:
  `tr_diffserv_t::from_string` trims/lowercases, checks `Names`, else parses decimal `int` (`tr_num_parse<int>`, no
  range check); `to_diffserv_t` also accepts JSON `int64_t`. `toString()` returns the *first* matching entry in `Names`
  (`0x00` -> `"cs0"`, `0x04` -> `"le"`, `0x02` -> `"lowcost"`) or decimal string if unnamed.

## 2. `torrent_get` Value Types & Status/Error Enums (`upstream/libtransmission/`)

- **`status` (`tr_torrent_activity`, `transmission.h:1434-1443`)**: `0` `TR_STATUS_STOPPED`, `1` `TR_STATUS_CHECK_WAIT`,
  `2` `TR_STATUS_CHECK`, `3` `TR_STATUS_DOWNLOAD_WAIT`, `4` `TR_STATUS_DOWNLOAD`, `5` `TR_STATUS_SEED_WAIT`,
  `6` `TR_STATUS_SEED`.
- **`error` (`tr_stat_errtype`, `transmission.h:1461-1471`)**: `0` `TR_STAT_OK`, `1` `TR_STAT_TRACKER_WARNING`,
  `2` `TR_STAT_TRACKER_ERROR`, `3` `TR_STAT_LOCAL_ERROR`.
- **Other enums**: `bandwidth_priority` / `priority` (`tr_priority_t`, `transmission.h:81-86`): `-1` `LOW`,
  `0` `NORMAL`, `1` `HIGH`; `announce_state` / `scrape_state` (`tr_tracker_state`, `:1265-1278`): `0` `INACTIVE`,
  `1` `WAITING`, `2` `QUEUED`, `3` `ACTIVE`; `eta`/`eta_idle`: `-1` `TR_ETA_NOT_AVAIL`, `-2` `TR_ETA_UNKNOWN`
  (`:1455-1459`); `upload_ratio`: `-1` `TR_RATIO_NA`, `-2` `TR_RATIO_INF` (`:88-92`).
- **`removed` field (`rpcimpl.cc:996-1008`)**: populated in `torrent_get` response ONLY when `ids` is bare string
  `"recently_active"` (or Tr4 `"recently-active"` converted by `api_compat`), NOT when `ids` is an array or omitted.
- **All `80` `torrent_get` field JSON value types (`rpcimpl.cc:455-684,777-948`)**:
  - **bool (`7`)**: `download_limited`, `honors_session_limits`, `is_finished`, `is_private`, `is_stalled`,
    `sequential_download`, `upload_limited`.
  - **double (`6`)**: `metadata_percent_complete`, `percent_complete`, `percent_done`, `recheck_progress`,
    `seed_ratio_limit`, `upload_ratio`.
  - **string (`13`)**: `comment`, `creator`, `download_dir`, `error_string`, `group`, `hash_string`, `magnet_link`,
    `name`, `pieces` (base64 bitfield, `""` if no metainfo), `primary_mime_type`, `source`, `torrent_file`,
    `tracker_list`.
  - **int (`42`)**: `activity_date`, `added_date`, `bandwidth_priority`, `corrupt_ever`, `date_created`,
    `desired_available`, `done_date`, `download_limit` (kB/s), `downloaded_ever`, `edit_date`, `error`, `eta`,
    `eta_idle`, `file_count`, `have_unchecked`, `have_valid`, `id`, `left_until_done`, `manual_announce_time`,
    `max_connected_peers`, `peer_limit`, `peers_connected`, `peers_getting_from_us`, `peers_sending_to_us`,
    `piece_count`, `piece_size`, `queue_position`, `rate_download` (B/s), `rate_upload` (B/s), `seconds_downloading`,
    `seconds_seeding`, `seed_idle_limit` (min), `seed_idle_mode`, `seed_ratio_mode`,
    `sequential_download_from_piece`, `size_when_done`, `start_date`, `status`, `total_size`, `upload_limit` (kB/s),
    `uploaded_ever`, `webseeds_sending_to_us`.
  - **int[] (`3`)**: `availability`, `bytes_completed`, `priorities`.
  - **bool[] (`1`)**: `wanted` (Tr4 `0`/`1` ints via `api-compat.cc:729-809`).
  - **string[] (`2`)**: `labels`, `webseeds`.
  - **object (`1`)**: `peers_from` (`7` int keys).
  - **object[] (`5`)**: `file_stats` (`bytes_completed` int, `priority` int, `wanted` bool), `files` (`begin_piece` int,
    `bytes_completed` int, `end_piece` int, `length` int, `name` str), `peers` (`19` keys: `peer_id` b64, `address`/
    `client_name`/`flag_str` str, `port`/`rate_to_*`/`bytes_to_*` int, `progress` double, rest bool), `tracker_stats`
    (`28` keys), `trackers` (`5` keys).

## 3. RPC HTTP & JSON-RPC 2.0 Wire Behavior

- **HTTP bodies & headers (`upstream/libtransmission/rpc-server.cc:182-204,232-305,380-384,538-539`)**:
  - Every `handle_request` reply adds `Server: Transmission`, `X-Frame-Options: SAMEORIGIN`, and
    `Content-Security-Policy: frame-ancestors 'self'`.
  - `send_simple_response` (`rpc-server.cc:189-204`) emits `<h1>%d: %s</h1>%s` via `tr_webGetResponseStr(code)`
    (`web-utils.cc:39-149`): `401` empty body (`:578`), `421` DNS-rebinding HTML (`:600-613`), `409` CSRF HTML
    (`:619-635`), and `404` raw URI echo (`:649`).
  - JSON RPC replies emit `Content-Type: application/json; charset=UTF-8` (`:382`); `make_response` (libdeflate level
    `6`) adds `Content-Encoding: gzip` if `Accept-Encoding` contains `"gzip"` and `0 < compressed < raw` (`:232-272`).
  - `serve_file` emits UTC `Date` and `Expires` (`now + 86400`) via `fmt::gmtime(now)` with `"{:%a %b %d %T %Y%n}"`
    (ends in `\n`, `:274-278,298-300`).
- **HTTP methods (`501` vs `405`, `upstream/libtransmission/rpc-server.cc:282-288,390-399,785`,
  `upstream/third-party/libevent/http.c:3481-3486`)**:
  - `evhttp_set_allowed_methods(httpd, GET | POST | OPTIONS)` rejects any other method (`PUT`, `DELETE`, `HEAD`, etc.)
    with **`501 Not Implemented`** inside libevent before `handle_request` runs (`http.c:3484`).
  - **`405 Method Not Allowed`** is emitted strictly for non-`POST` on `rpc*` (`rpc-server.cc:399`, no `Allow` header)
    and non-`GET` on `serve_file` (`:285-286`, adds `Allow: GET`).
- **`301` redirect (`upstream/libtransmission/rpc-server.cc:584-593`)**: `location` is `uri` after `rpc_url`, or `""`
  when `uri` does not start with `rpc_url` (`:586`). Both `""` (outside `rpc_url` or exact `{url}`) and `"web"` redirect
  **`301`** with `Location: {url}web/`.
- **Whitelists & `unix:` socket (`upstream/libtransmission/rpc-server.cc:402-477,867-883,1005-1009`)**:
  - `parse_whitelist` splits on `,;` (`tr_strv_sep`), trims whitespace (`tr_strv_strip`), skips empty items, and matches
    with `tr_wildmat`. `is_address_allowed` unmaps `::ffff:` IPv4-mapped IPv6 before matching (`:411-419`).
  - Controlled by `rpc_whitelist_enabled` (`403`) and `rpc_host_whitelist_enabled` (`421` `Misdirected Request`); when
    `rpc_bind_address` is `unix:...`, both flags are forced `false` (`:1005-1009`).
- **Bind retry (`upstream/libtransmission/rpc-server.cc:653-655,704-715,796-816`)**: retries up to
  `ServerStartRetryCount = 10` times with delay `min(5s * counter, 60s)`; on exhaustion, logs error and leaves the
  session running without RPC.
- **JSON-RPC 2.0 dispatch, envelope, errors & `[]` batch
  (`upstream/libtransmission/rpcimpl.cc:59-177,208-232,2816-2887,2927-2958,2974-2986`)**:
  - Envelope: `{"jsonrpc":"2.0","result":{...},"id":...}` or `{"jsonrpc":"2.0","error":{"code":N,"message":"...",`
    `"data":{"error_string":"...","result":{...}}},"id":...}` (`data` omitted when empty).
  - Error `message` strings (`rpcimpl.cc:59-96`): `"Parse error"`, `"Invalid Request"`, `"Method not found"`,
    `"Invalid params"`, `"Internal error"`, `"success"`, `"error setting announce list"`, `"Invalid tracker list"`,
    `"path is not absolute"`, `"unrecognized info"`, `"system error"`, `"file index out of range"`,
    `"piece index out of range"`, `"HTTP error from backend service"`, `"invalid or corrupt torrent file"`.
  - Valid `id`: string, number (int/double), or `null`; invalid `id` yields `-32600` (`INVALID_REQUEST`) with
    `"id":null`. Absent `jsonrpc` (non-batch) runs Tr4 `api_compat` translation (`:2849-2865`).
  - Notifications (`is_jsonrpc && !id.has_value()`) with `!has_side_effects` short-circuit (`:2899-2916`); all
    notifications yield empty `tr_variant` -> HTTP **`204`** (`rpc-server.cc:374-378`).
  - Empty batch `[]`: `tr_rpc_request_exec_batch` loops `0` times (`:2929-2956`), never invoking callback (no reply).
- **`port_test`, `torrent_add` & `tracker_*` (`upstream/libtransmission/rpcimpl.cc:1176-1249,1389-1396,1507-1547,
  1848-1874`):**
  - `port_test` (`:1507-1547`): fetches `https://portcheck.transmissionbt.com/{port}` (`20s` timeout), checks body
    starts with `'1'`. Optional `ip_protocol` `"ipv4"`/`"ipv6"` is echoed; other strings return `INVALID_PARAMS`
    `"invalid ip protocol string"`.
  - `torrent_add` (`:1848-1874`): `filename` precedence is curl URL -> existing file -> magnet link; `metainfo` base64
    is used **only** when `filename` is empty.
  - `tracker_add` (`:1176-1198`) calls `ann.add(url)` per string and `tracker_remove` (`:1227-1249`) calls
    `ann.remove(id)` per int (`SET_ANNOUNCE_LIST` if unchanged); `tracker_replace` (`:1200-1225`) iterates flat
    `[id0, url0, id1, url1, ...]` (`i += 2`); `tracker_list` (`:1389-1396`) calls `set_announce_list()`
    (`INVALID_TRACKER_LIST` on failure).

## 4. Config, Stats & Logging Runtime Details

- **`download_dir` / `incomplete_dir` default (`upstream/libtransmission/session.h:477-478`,
  `platform.cc:103-145,197-216`)**: both initialize from `tr_getDefaultDownloadDir()`, which reads
  `XDG_DOWNLOAD_DIR="..."` from `$XDG_CONFIG_HOME/user-dirs.dirs` (or `$HOME/.config/user-dirs.dirs`), expanding literal
  `$HOME` inside the value to `getHomeDir()`, and otherwise falls back to `$HOME/Downloads` (or `getpwuid_r` home).
  It does NOT read an `XDG_DOWNLOAD_DIR` environment variable.
- **`stats.json` persistence (`upstream/libtransmission/stats.cc:29-35,62-72`)**: saves only `cumulative()` counters
  (`downloaded_bytes`, `files_added`, `seconds_active`, `session_count`, `uploaded_bytes`) converted via
  `convert_outgoing_data` (Tr4 keys unless `TR_SAVE_VERSION_FORMAT=5`).
- **Log timestamp format (`upstream/libtransmission/log.cc:207-214`)**: `tr_logGetTimeStr` formats `std::localtime` +
  `chrono::milliseconds` with `"{0:%FT%R:}{1:%S}{0:%z}"` (ISO-8601 local date/time including milliseconds and numeric
  TZ offset).
