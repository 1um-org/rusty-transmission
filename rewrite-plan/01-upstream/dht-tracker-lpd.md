# Upstream DHT, Trackers, LTEP/PEX, UDP Demux & LPD (`4.1.4`)

Verified against `upstream/libtransmission/` and `upstream/third-party/dht/dht.c`.
Source paths below omit `upstream/` for brevity (`dht.c` = `upstream/third-party/dht/dht.c`;
all others = `upstream/libtransmission/`).

## 1. Mainline DHT (`dht.c`, `tr-dht.cc`, `session.cc`)

### 1.1 Routing Table, Bucket Split & Lifetimes (`dht.c`)

- **Initial Buckets & Asymmetric Split (`dht.c:762-795,918-955,1785-1799`):** IPv4 (`buckets`) and IPv6
  (`buckets6`) each start with one bucket of `max_count = 128` (`:1789,1797`). When `b->count >= b->max_count`,
  `new_node()` scans `b` for a dubious node (`!node_good`) and pings the first not pinged in `15s`; it splits
  **only** when `mybucket && !dubious` (`:941-947`), otherwise caching the incoming node in `b->cached`. When `b`
  splits into lower `b` and upper `new`:
  - If `in_bucket(myid, b)`: `new->max_count = b->max_count`, `b->max_count = MAX(b->max_count / 2, 8)`.
  - Else (`myid` in `new`): `new->max_count = MAX(b->max_count / 2, 8)` while sibling `b` keeps its
    old `b->max_count` (`:787-792`).
- **Node Health & Maintenance (`dht.c:601-608,904,1014,1964,2340-2342`):**
  - Good node: `pinged <= 2 && reply_time >= now - 7200 && time >= now - 900` (`2h` reply, `15m` heard).
  - Replaceable bad node: `pinged >= 3 && pinged_time < now - 15` (`:904`).
  - Expiry sweep every `120 + rand() % 240` s (`:1014`); bucket refresh after
    `MAX(600 / (max_count / 8), 30)` s (`:1964`); confirm cadence `5..14` s (soon) or `60..179` s (`:2340`).
- **Search, Storage, Tokens & Rate Limit (`dht.c:165-214,270-340,1053-1426,1519,1553-1611,1897-1910`):**
  - Search (`insert_search_node`/`search_send_get_peers`/`search_step`/`dht_search`, `:1053-1426`):
    `SEARCH_NODES = 14`, `DHT_INFLIGHT_QUERIES = 4`, `DHT_SEARCH_RETRANSMIT = 10` s,
    `DHT_SEARCH_EXPIRE_TIME = 62 * 60` s (`3720` s), `DHT_MAX_SEARCHES = 1024`.
  - Storage: `DHT_MAX_PEERS = 2048` per hash, `DHT_MAX_HASHES = 16384`, peer expiry `32 * 60` s (`:1519`).
  - Parse caps (`:270-275`): `PARSE_TID_LEN = 16`, `PARSE_TOKEN_LEN = 128`, `PARSE_NODES_LEN = 26 * 16`,
    `PARSE_NODES6_LEN = 38 * 16`, `PARSE_VALUES_LEN = 2048`, `PARSE_VALUES6_LEN = 2048`.
  - Blacklist size `DHT_MAX_BLACKLISTED = 10` (`:331`; `dht_blacklisted()` returns `0` in `tr-dht.cc:60`).
  - Token secret (`8` B `secret` / `oldsecret`, `TOKEN_SIZE = 8` via `SHA1(secret|ip|port)`): rotated by
    `rotate_secrets()` every `900 + rand() % 1800` s (`15..45` min, `:1557`).
  - Inbound request rate limiter: `MAX_TOKEN_BUCKET_TOKENS = 400` (`:340`), refills `100` tokens/s
    when `token_bucket_tokens == 0` (`:1897-1910`).

### 1.2 Bootstrap, Swarm Thresholds, Announce & `dht.dat` (`tr-dht.cc`, `session.cc`)

- **State File `dht.dat` (`tr-dht.cc:135,169-172,415-530`):** Bencoded dict with keys `id` (`20` B),
  `id_timestamp` (`IdTtl = 30 * 24 * 60 * 60` s = `30` days, `:487`), `nodes` (`6` B compact IPv4),
  `nodes6` (`18` B compact IPv6), capped at `MaxNodes = 300` per family (`:415`). Reuses stored `id` only while
  `id_timestamp + IdTtl > now` (`:491-499`). Saved on teardown only if
  `may_write_config_dir() && (is_ready(AF_INET) || is_ready(AF_INET6))` (`:169-172`).
- **Bootstrap & Periodic Timer (`tr-dht.cc:143-155,198-206,274-315,357-365,543-562`):** Loads `dht.dat` nodes,
  then queues `2` sources: `<config>/dht.bootstrap` (`<host> <port>` lines; malformed lines warn and skip,
  `:543-562`) and `dht.transmissionbt.com:6881` (`:145-146`). Initial shot at `100` ms (`:147`), then
  `bootstrap_interval(n_added)`: `2s` (`< 8`), `15s` (`< 16`), `40s` (`>= 16`). Because `is_ready()` requires
  **both** `is_ready(AF_INET) && is_ready(AF_INET6)` (`:274-277`), with IPv6 off bootstrap walks its entire queue
  (upstream IPv4-only behavior preserved, `:304`). `on_periodic_timer()` (`:154-155,198-206,357-365`) re-arms a
  single-shot timer at `call_again_in_n_secs + rand(0..1000ms)`.
- **Swarm Status & Thresholds (`tr-dht.cc:224-277`):**
  - `Stopped`: invalid UDP socket. `Broken`: `good < 4 || good + dubious <= 8`.
  - `Poor`: `good < 40`. `Firewalled`: `good >= 40 && incoming < 8`. `Good`: `good >= 40 && incoming >= 8`.
  - `is_ready(af)` requires `status >= Firewalled` (`good >= 40`, `:264-272`).
- **Announce & Filtering (`tr-dht.cc:152,319-353,380-391`, `session.cc:213-228`, `torrent.h:676-679`):**
  - `announce_timer_` ticks every `1s`; skipped if both families `< Poor` (`:331`).
  - Per-torrent target list `torrents_allowing_dht()` requires `tor->is_running() && tor->allows_dht()`,
    where `allows_dht() = is_public() && session->allowsDHT()` (`session.cc:221`, `torrent.h:678`).
  - Next announce: `5s + rand(5s)` if `search() < 0`, else `25m + rand(3m)` (`tr-dht.cc:323-324`).
  - `remove_bad_pex()` drops returned DHT peers with port `1` (`:380-391`).

## 2. Trackers: HTTP/S & BEP 15 UDP

### 2.1 Announcer Scheduler & Backoff (`announcer.cc`, `announcer-common.h`, `announce-list.cc`)

- **Schemes & Scrape Derivation (`web-utils.cc:217-221`, `announce-list.cc:137-159`):** Valid schemes
  are `http`, `https`, `udp`. `announce_to_scrape()` (`:146-148`) replaces the last `/announce` with `/scrape`;
  otherwise scrape is disabled, except `udp:` URLs without `/announce` keep themselves as scrape URL.
- **Scheduler, Intervals & Multiscrape (`announcer.cc:54-64,225,534-537,1026-1040,1300-1313`,
  `announcer-common.h:178-181`):**
  - `UpkeepInterval = 500ms`; `MaxAnnouncesPerUpkeep = 20`, `MaxScrapesPerUpkeep = 20`.
  - Defaults: `DefaultAnnounceIntervalSec = 600` (`10m`), `DefaultAnnounceMinIntervalSec = 120` (`2m`),
    `DefaultScrapeIntervalSec = 1800` (`30m`), `Numwant = 80` (`0` when `stopped`, `announcer.cc:943`).
  - `TrAnnounceTimeoutSec = 45s`, `TrScrapeTimeoutSec = 30s`, `TrMultiscrapeMax = 60U`. On announce response,
    non-zero `interval`/`min interval` update `announceIntervalSec`/`announceMinIntervalSec` and set
    `manualAnnounceAllowedAt = now + announceMinIntervalSec` (`:1026-1040`). Scrape-too-long errors step
    `multiscrape_max` down by `TrMultiscrapeStep = 5` once per batch down to `1` (`:64,1300-1313`).
- **Stepped Retry Backoff (`announcer.cc:257-282,868-921`):**
  - `getRetryInterval()` by `consecutive_failures`: `0 -> 0s`, `1 -> 20s`, `2 -> 5m + rand(60s)`,
    `3 -> 15m + rand(60s)`, `4 -> 30m + rand(60s)`, `5 -> 60m + rand(60s)`, `6+ -> 120m + rand(60s)`.
  - `on_announce_error()` increments `current_tracker->consecutive_failures`, rotates via
    `useNextTracker()`, drops if `"unregistered torrent"` / `"torrent not registered"` (`:868-875`),
    else schedules retry using `max(interval, next_tracker->getRetryInterval())` (`:908`).

### 2.2 HTTP/S Tracker Wire Format (`announcer-http.cc`)

- **Announce Query Params (`:184-256`):** GET `{url}{?|&}` with exact parameter order:
  1. `info_hash`: `20`B SHA-1 percent-encoded (`tr_urlPercentEncode`, uppercase hex, unreserved kept).
  2. `peer_id`: `20`B inserted raw (not percent-encoded).
  3. `port`, `uploaded`, `downloaded`, `left` (`INT64_MAX` if no metainfo, `announcer.cc:941`),
     `numwant` (`80` or `0`), `key` (`%08X` uppercase hex), `compact=1`, `supportcrypto=1`.
  4. Optional in order: `&requirecrypto=1` (if encryption required), `&corrupt=<n>` (`!= 0`),
     `&event=<started|completed|stopped|paused>` (`paused` when `partial_seed && !stopped`, `:82-85`),
     `&trackerid=<raw>`, `&ipv4=<pct-encoded>`, `&ipv6=<pct-encoded>`, `&ip=<raw>` (`:253-256,304`).
- **Dual-Stack Dispatch (`:145-175,282-322`):** `45s` timeout, `4096`B `sndbuf`/`rcvbuf`; sends `1` default-family
  request if `announce-ip-enabled` (or curl `< 7.77.0`), else `2` requests (forced V4 + V6). First
  `handleAnnounceResponse` success delivers response immediately (`on_response` + `succeeded = true`); errors
  deliver the best failed response (`compare_failed`) only once all sent requests reply (`:145-175`).
- **Announce & Scrape Responses (`:73,117-123,325-680`):** `MaxBencDepth = 8`. HTTP status `!= 200`
  fails (`Tracker HTTP response {code} ({msg})`). Announce keys: `interval`, `min interval`,
  `complete`, `incomplete`, `downloaded`, `failure reason`, `warning message`, `tracker id`, `peers`
  (compact `6`B or list of `{ip, port}`), `peers6` (compact `18`B), `external ip` (`4`B BEP 24).
  Scrape appends `?info_hash=...&info_hash=...` and parses `files/<20B hash>/{complete,downloaded,
  incomplete,downloaders}`, `flags/min_request_interval`, `failure reason`.

### 2.3 BEP 15 UDP Tracker Protocol (`announcer-udp.cc`)

- **Actions, Constants & No Retry (`:67,76-82,154,315,551,567,668-669,730-805`):** `TAU_ACTION_CONNECT = 0`,
  `TAU_ACTION_ANNOUNCE = 1`, `TAU_ACTION_SCRAPE = 2`, `TAU_ACTION_ERROR = 3`. `TauConnectionTtlSecs = 45s`,
  `ConnectionRequestTtl = 30s`, `DnsRetryIntervalSecs = 3600s`. **Zero retransmission and zero `15*2^n` backoff:**
  single UDP send per request, then timeout fail at `45s` announce / `30s` scrape and `30s` connect
  (`:154,315,551,567`); replies match by `transaction_id` only (`:730-805`).
- **Packet Wire Layout (big-endian):**
  - **Connect Req (`16`B, `:493-497`):** `u64(0x41727101980LL)` + `u32(0)` + `u32(transaction_id)`.
  - **Connect Resp (`== 16`B, `:410-414,833`):** `u32(0)` + `u32(tid)` + `u64(connection_id)`.
  - **Announce Req (`98`B, `:243-263,630-634`):** `u64(conn_id)` + `u32(1)` + `u32(tid)` +
    `20B info_hash` + `20B peer_id` + `u64(down)` + `u64(left)` + `u64(up)` +
    `u32(event: 0=none,1=completed,2=started,3=stopped)` + `u32(ipv4 announce_ip or 0)` +
    `u32(key)` + `u32(numwant)` + `u16(port)`.
  - **Announce Resp (`>= 20`B, `:287-304,838`):** `u32(1)` + `u32(tid)` + `u32(interval)` +
    `u32(leechers)` + `u32(seeders)` + compact `6`B (`TR_AF_INET`) or `18`B (`TR_AF_INET6`) peers.
  - **Scrape Req (`16 + 20*N`B, `:99-104`):** `u64(conn_id)` + `u32(2)` + `u32(tid)` + `N * 20B hash`.
  - **Scrape Resp (`>= 20`B, `:133-144,843`):** `u32(2)` + `u32(tid)` + `N * (u32 seeders, downloads, leechers)`.
  - **Error Resp (`>= 8`B, `:147,308,419,848`):** `u32(3)` + `u32(tid)` + UTF-8 error message.
- **Per-Family Tracking (`:652-666,691-694,740-784`):** Each `tau_tracker` tracks independent
  `[TR_AF_INET, TR_AF_INET6]` slots for `connecting_at`, `connection_id`,
  `connection_expiration_time`, `connection_transaction_id`, resolved `addr_`, and `addr_pending_dns_`
  (`std::async` `getaddrinfo` rejecting IPv4-mapped IPv6, `:896-908`). `announce()` queues one
  request per family sharing `tau_announce_data`.

## 3. LTEP, PEX & BEP 27 Private Rules (`peer-msgs.cc`)

- **IDs, Caps & Intervals (`:145,157-191,752,1032-1033,1407,2159`, `session.h:461`, `torrent-magnet.h:26`):**
  `LtepMessages::Handshake = 0`, `UT_PEX_ID = 1`, `UT_METADATA_ID = 3`, `SendPexInterval = 90s`,
  `MaxPexPeerCount = 50U`, `MaxPexAdded = 50U`, `MaxPexDropped = 50U`. `reqq = 2000` default (`session.h:461`;
  `PeerReqQDefault = 500` when peer omits `reqq`, `peer-msgs.cc:182,2159`), `MetadataReqQ = 64` (`:180,1407`),
  `ut_metadata` `msg_type`: `0 = Request`, `1 = Data`, `2 = Reject` (`:169-171`), and `MetadataPieceSize = 16384`B
  (`torrent-magnet.h:26`).
- **Outbound LTEP Handshake Dict (`:1126-1226`):**
  - `e`: bool (`encryptionMode() != TR_CLEAR_PREFERRED`).
  - `ipv4` (`4`B) / `ipv6` (`16`B): `global_address` if peer is global unicast, else `bind_address`
    (omitted if unset or `any`).
  - `metadata_size`: int (`info_dict_size`, only if `tor_.is_public() && has_metainfo() && > 0`).
  - `p`: `advertisedPeerPort().host()`. `reqq`: `client_reqq()`.
  - `yourip`: `4`B or `16`B compact peer address. `v`: `"Transmission 4.1.4"`.
  - `upload_only`: bool (`tor_.is_done()`).
  - `m`: `{ut_metadata: 3}` (if `tor_.is_public()`) and/or `{ut_pex: 1}` (if `tor_.allows_pex()`);
    `m` is omitted entirely if neither is allowed (`:1210-1223`).
- **Inbound LTEP Handshake (`:1228-1368`):** Extracts `e`, `m.ut_pex` / `m.ut_metadata` (gated on
  `tor_.is_public()`), `m.ut_holepunch` (sets `utp_supported` and `holepunch_supported`),
  `metadata_size`, `upload_only`, `v`, `yourip` (BEP 40 priority), `p`, `ipv4`/`ipv6` (incoming
  connections only, added via `TR_PEER_FROM_LTEP`), and `reqq`.
- **PEX Wire Payload (`:976-1124`):** Bencoded dict with `added`/`added.f`/`dropped` (IPv4 `6`B +
  `1`B flags) and `added6`/`added6.f`/`dropped6` (IPv6 `18`B + `1`B flags). Both send and recv cap
  entries at `MaxPexPeerCount = 50U`; `parse_ut_pex()` (`:976-1022`) ignores `dropped`/`dropped6`.
- **BEP 27 Private Torrent Gates & Upstream Gaps:**
  - `ut_pex`: gated by `tor_.allows_pex()` (`is_public() && session->allows_pex()`, `torrent.h:671-674`)
    on handshake send/recv, `send_ut_pex()`, and `parse_ut_pex()` (`peer-msgs.cc:639,978,1140,1259`).
  - `ut_metadata`: omitted from `m` and `parse_ltep_handshake()` on private torrents (`:1137,1214,1265`),
    **but `parse_ut_metadata()` (`:1388-1391`) logs a warning without `return;`** and still executes
    `set_metadata_piece()` / `Request` handling on unsolicited frames.
  - `BtPeerMsgs::DhtPort`: send (`:322-325`) checks only `session->allowsDHT() && io_->supports_dht()`,
    and recv (`:1554-1571`) has no private check—omitting `tor_.allows_dht()` / `tor_.is_public()`.

## 4. UDP Socket Demux & LPD (`tr-udp.cc`, `tr-lpd.cc`, `session.cc`)

### 4.1 UDP Demux (`tr-udp.cc:33-156`)

- **Socket Buffers (`:33-84`):** When uTP is enabled (`large = true`), sets `SO_RCVBUF = 4 MiB` and
  `SO_SNDBUF = 1 MiB` (vs `32 KiB` otherwise).
- **Packet Dispatch Loop (`:86-156`):** Reads up to `8191` B into an `8192`-byte buffer per `recvfrom`:
  1. `buf[0] == 'd'` (`100`): sets `buf[n_read] = '\0'` and dispatches to `dht_->handle_message()`.
  2. `else if n_read >= 8 && buf[0] == 0 && buf[1] == 0 && buf[2] == 0 && buf[3] <= 3`: dispatches
     to `announcer_udp_->handle_message()`.
  3. `else if session->allowsUTP() && utp_context != nullptr`: dispatches to `tr_utp_packet()`,
     setting `got_utp_packet = true`.
  4. When `recvfrom <= 0` and `got_utp_packet`: calls `tr_utp_issue_deferred_acks(session)`.

### 4.2 Local Peer Discovery — BEP 14 (`tr-lpd.cc`, `session.cc`)

- **Multicast Groups & Socket Setup (`tr-lpd.cc:67,301-448,654,681-682`):**
  - IPv4 `239.192.152.143:6771`, IPv6 `[ff15::efc0:988f]:6771` (`McastSockAddr`, `:67`).
  - Binds wildcard `:6771` (`SO_REUSEADDR`/`SO_REUSEPORT`, `IPV6_V6ONLY`), joins multicast group, sets
    `AnnounceScope = TtlSameSubnet = 1`, enables `IP_MULTICAST_LOOP`/`IPV6_MULTICAST_LOOP`, and
    generates a `12`-char `[0-9a-zA-Z]` `cookie_` (`:54-65,654`) to ignore own loopback packets.
- **Wire Message Format (`:74-81,89-119,130-214,511-516`):**
  ```text
  BT-SEARCH * HTTP/1.1\r\n
  Host: <239.192.152.143:6771 | [ff15::efc0:988f]:6771>\r\n
  Port: <port>\r\n
  Infohash: <40-char UPPERCASE HEX>\r\n   (repeated while <= 1400 B)
  cookie: <12-char cookie>\r\n
  \r\n\r\n
  ```
  Parser requires `major == 1 && minor >= 1 && cookie != cookie_` (`:512`).
- **Timers, DoS Cap & Private Gate (`:471,503,534,545,659,665-680`, `session.cc:258-305`, `torrent.h:681-684`):**
  - `AnnounceInterval = 1min` (`:665`), `TorrentAnnounceIntervalSec = 240U` (`4` min per torrent, `:680`),
    `MaxDatagramLength = 1400` (`:659`). Prioritizes `DOWNLOAD` before `SEED` (`:558-571`).
  - `DosInterval = 5s` (`:673`), `MaxIncomingPerSecond = 10` (`:675`), `MaxIncomingPerUpkeep = 50`
    (`:676-677`); excess datagrams after `50` in a `5s` window are dropped before parsing (`:503`).
  - Private gate: requires `mediator_.allowsLPD()` and per-torrent `allows_lpd`
    (`tor->is_public() && session->allowsLPD()`, `torrent.h:681-684`) for both outbound
    announcements (`:545`) and `LpdMediator::onPeerFound()` (`session.cc:267`).

### 4.3 Portmap: NAT-PMP & UPnP IGD (`port-forwarding-*.{h,cc}`)

- **NAT-PMP (`port-forwarding-natpmp.h:67-68`, `.cc:65,159,175`):** `LifetimeSecs = 3600` (`1h`) and
  `CommandWaitSecs = 8`s per request; renews at `lifetime / 2` (`:175`).
- **UPnP IGD (`port-forwarding-upnp.cc:215`, `port-forwarding.cc:130-141`):** `upnp_discover(2000, multicastif)`
  runs a `2000ms` SSDP discovery timeout; coordinator pulses every `333ms` while busy or `1min` idle.
