# Upstream Protocols, Wire Formats & On-Disk State (`4.1.4`)

Verified against `upstream/` (`4.1.4`). For bug/hardening deltas see
[deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md); for Rust library
replacements see [upstream-replacements.md](../04-dependencies/upstream-replacements.md).

## 1. Peer Wire, Handshake & Extensions

- **68-Byte Handshake (`handshake.h:103-131`):** `19` + `"BitTorrent protocol"`
  (`20`B) + `8`B reserved flags + `20`B SHA-1 `info_hash` (`IncomingHandshakeLen`
  = `48`B) + `20`B `peer_id` (`HandshakeSize` = `68`B). Reserved bits:
  `LtepFlag = 43` (BEP 10), `FextFlag = 61` (BEP 6), `DhtFlag = 63` (BEP 5).
- **Framing & Keepalive (`peer-msgs.cc:178,1794-1821`):** `<4B BE len><1B id><payload>`;
  len `0` is keepalive (`KeepaliveIntervalSecs = 100`).
- **Message IDs (`peer-msgs.cc:71-173`):**
  - BEP 3: `Choke=0`, `Unchoke=1`, `Interested=2`, `NotInterested=3`, `Have=4`,
    `Bitfield=5`, `Request=6`, `Piece=7`, `Cancel=8`.
  - BEP 5: `DhtPort=9` (`3`B frame).
  - BEP 6 (Fast Ext): `FextSuggest=13`, `FextHaveAll=14`, `FextHaveNone=15`,
    `FextReject=16`, `FextAllowedFast=17`.
  - BEP 10 (LTEP): `Ltep=20`, `LtepMessages::Handshake=0`, `UT_PEX_ID=1`,
    `UT_METADATA_ID=3`; BEP 9 `MetadataMsgType::{Request=0, Data=1, Reject=2}`
    with `MetadataPieceSize = 16 KiB` (`torrent-magnet.h:26`), `MetadataReqQ = 64`
    (`peer-msgs.cc:180`).
- **Frame & Metadata Bounds:** Upstream `is_message_length_correct` checks
  `len >= 2U` for `Ltep` (`peer-msgs.cc:792-793`) and `is_valid_metadata_size`
  checks `size > 0` (`torrent-magnet.h:35-38`, unbounded). Rewrite enforces `1 MiB`
  LTEP cap and `32 MiB` metadata cap (vs `port` `64 MiB` `MaxMetadataSize`).
- **BEP 27 Private `ut_metadata` Gate:** Upstream already omits `ut_metadata` from
  LTEP advertise/accept on private torrents (`peer-msgs.cc:1137,1214-1216,1265`);
  its only gap is `peer-msgs.cc:1388-1391`, which logs a reject warning without
  `return;` and still parses unsolicited `ut_metadata` frames (fixed by `DIFF-23`).

## 2. MSE/PE (`peer-mse.{h,cc}`, `handshake.{h,cc}`)

- **DH Key Exchange (`peer-mse.h:37-41`, `peer-mse.cc:75-114`):** `768`-bit
  (`KeySize = 96`B) Oakley prime `P`, generator `g = 2`, `160`-bit
  (`PrivateKeySize = 20`B) private key.
- **Padding Bounds & `UB-handshake-101/102`:** `handshake.h:145-148` defines
  `PadaMaxlen = PadbMaxlen = PadcMaxlen = PaddMaxlen = 512`. Senders transmit
  `PadA`/`PadB` lengths `0..=511` (`tr_rand_int(maxlen)` in
  `send_public_key_and_pad`, `handshake.h:241-252`, `peer-mgr.cc:123`) and
  `PadC`/`PadD = 0` (`handshake.cc:119,555`); receivers enforce accept limit
  `<= 512` (`handshake.cc:206,487`). In `read_yb`/`read_ya`, upstream truncates
  `size_t read_buffer_size()` into `uint16_t` `pad_b_len_`/`pad_a_len_`
  (`handshake.h:343-344`, `handshake.cc:80-81,386-387`) before checking `> 512`
  (`UB-handshake-101/102`); rewrite compares `usize <= 512` first.
- **`keyA`/`keyB` Roles & VC Scan (`peer-mse.cc:117-134`, `handshake.cc:150-185`):**
  Keys derive as `SHA1("keyA" | S | info_hash)` and `SHA1("keyB" | S | info_hash)`,
  each followed by RC4 `discard(1024)`. Incoming peers decrypt with `keyA` and
  encrypt with `keyB`; outgoing peers swap (decrypt `keyB`, encrypt `keyA`).
  Initiator scans up to `512` bytes of `PadB` for `ENCRYPT(VC)` (`VC = 8 * 0x00`,
  `handshake.h:154-155`, `handshake.cc:150-185`); responder verifies decrypted
  `VC == 0` (`handshake.cc:474-480`).
- **`crypto_provide` / `crypto_select` (`handshake.h:138-139`, `handshake.cc:748-798`):**
  `0x01` (`CryptoProvidePlaintext`), `0x02` (`CryptoProvideRC4`). Modes:
  `TR_ENCRYPTION_REQUIRED` (`RC4` only), `TR_ENCRYPTION_PREFERRED` (offers
  `RC4`, selects `RC4` then plaintext), `TR_CLEAR_PREFERRED` (offers both,
  prefers plaintext then `RC4`).

## 3. uTP (`tr-utp.cc`, `peer-io.cc`, `third-party/libutp/`)

- **Tick & Constants (`tr-utp.cc:76`, `utp_internal.cpp:58,1446`, `utp_utils.cpp:222-235`):**
  - `UtpInterval = 50ms` periodic tick (`tr-utp.cc:76`).
  - `PACKET_SIZE = 1435`, `MAX_EACK = 128`, `UDP_IPV4_MTU = 1402`
    (`1500 - 20 - 8 - 24 - 8 - 2 - 36`), `UDP_TEREDO_MTU = 1232` (`1280 - 40 - 8`).
- **Binary MTU Probe (`utp_internal.cpp:904-926,1150-1164,1296-1314`):**
  Probes with `UTP_UDP_DONTFRAG` bisecting `[mtu_floor, mtu_ceiling]` via
  `mtu_last = (mtu_floor + mtu_ceiling) / 2` until `mtu_ceiling - mtu_floor <= 16`.
- **Variable SACK & Drain (`utp_internal.cpp:1991-1994`, `peer-io.cc:455-458,755`):**
  - Peer SACK mask length is variable from `selack_ptr[-1]` (never assume `4`B).
  - `utp_read_drained()` (`peer-io.cc:755`) re-opens receive window; upstream's
    rate-limited `can_read_wrapper` drain (`peer-io.cc:455-458`) omits it,
    shrinking the receive window to `0` (`UB-peer_io-001`; fixed in rewrite).

## 4. DHT (`tr-dht.cc`, `third-party/dht/dht.c`)

- **Protocols & Buckets (`tr-dht.cc:487`, `dht.c:340,785-792`):** Mainline BEP 5
  (IPv4) + BEP 32 (IPv6 `nodes6`/`want`); `MAX_TOKEN_BUCKET_TOKENS = 400`; `30`-day
  (`IdTtl`) `20`B node ID; bucket split caps `max_count = MAX(b->max_count / 2, 8)`.
- **Bootstrap & `dht.dat` (`tr-dht.cc:143-146,169-172,251-272,415-461`):**
  Loads `dht.dat` then queues `2` bootstrap sources (`dht.bootstrap` +
  `dht.transmissionbt.com:6881`). `dht.dat` stores bencoded keys `id`,
  `id_timestamp`, `nodes`, `nodes6` capped at `MaxNodes = 300` per family.
  Shutdown saves `dht.dat` only when `may_write_config_dir() &&
  (is_ready(AF_INET) || is_ready(AF_INET6))` (`is_ready` needs `good >= 40`).
- **BEP 27 Private Gate:** `on_announce_timer()` filters via
  `torrents_allowing_dht()` (`tor->is_public()`, `tr-dht.cc:337`,
  `torrent.h:678`), whereas `peer-msgs.cc:322,1555` omits `is_public()` on
  `BtPeerMsgs::DhtPort` send/recv (`DIFF-22`, paired with `DIFF-23` on
  `peer-msgs.cc:1388-1391` for unsolicited `ut_metadata`).

## 5. Choking & Unchoke (`peer-mgr.cc`)

- **Timers (`peer-mgr.cc:1151-1153,1211-1213`):** `BandwidthTimerPeriod = 500ms`,
  `RechokePeriod = 10s` (`rechokeSoon` sets `100ms`), `PeerInfoPeriod = 1min`.
- **Optimistic Unchoke (`peer-mgr.cc:2081-2194`):** `OptimisticUnchokeMultiplier = 4`
  keeps the optimistic peer immune for `4` `rechokeUploads()` passes, rotating
  on the `5th` pass (`~50s`). Upload-only/seed peers are choked (`:2110`).

## 6. PEX, LPD, Portmap, Webseeds, Blocklists, Wildmat, URL/Proxy & Watchdir

- **PEX (`peer-msgs.cc:191,752,1089-1140,1259`):** `ut_pex` (`UT_PEX_ID = 1`),
  `SendPexInterval = 90s`, `MaxPexPeerCount = 50U`, compact `added`/`added.f`/`dropped`
  diff, gated by `tor_.allows_pex()` (`is_public()`, BEP 27).
- **LPD (`tr-lpd.cc:67,665-680`):** BEP 14 multicast `239.192.152.143:6771` and
  `[ff15::efc0:988f]:6771`, `AnnounceInterval = 1min`, `DosInterval = 5s`,
  `TorrentAnnounceIntervalSec = 240U`, private gate `tor->allows_lpd()`
  (`torrent.h:681-684`, `session.cc:267,289`).
- **Portmap (`port-forwarding*.cc`):** UPnP IGD (`miniupnpc`) and NAT-PMP
  (`libnatpmp` UDP/5351, `renew_time` at `lifetime / 2`,
  `port-forwarding-natpmp.cc:175`; `333ms` retry / `1min` poll at
  `port-forwarding.cc:130-141`).
- **Webseeds (`webseed.cc:151-184,348,422-474`):** HTTP BEP 17/19 `Range`
  requests (expects `206`, `MaxConnections = 4`, `TimeoutIntervalSecs = 120`,
  `IdleTimerInterval = 2s`, multi-file trailing-`/` URL join).
- **Blocklists (`blocklist.cc:48-218`):** Binary `.bin` v3 prefix
  `"-tr-blocklist-file-format-v3-"`; text parsers for PeerGuardian
  (`comment:a-b`), eMule DAT (`a - b , ...`), and CIDR (`ip/prefix`, IPv4 only
  upstream; v4+v6 `tr_codec::types::IpCidr` in rewrite).
- **`wildmat` (`third-party/wildmat/wildmat.c:43-88`):** `?`, `*`, `[]`, `[^...]`,
  `\` escapes, and `ABORT = -1` preventing quadratic backtracking.
- **URL, DNS & Proxy (`web-utils.cc:200-229,440-449`, `web.cc:647-653`):**
  - `urlCharsAreValid()` enforces ASCII `ValidChars`: `RFC 2396` (`alnum`, mark
    `-_.!~*'()`, reserved `;/?:@&=+$,`) plus delims `<>#%"` (`<>#%<"` literal) and
    unwise `{}|\^[]\``. `tr_isValidTrackerScheme()` allows `http`/`https`/`udp`.
  - `tr_urlTrackerLogName()` (`:440-449`) formats `{scheme}://{host}:{port}`,
    but returns the raw unredacted string on parse failure; rewrite
    `tracker_log_name` redacting malformed URLs (`?query`/`#fragment`/
    `userinfo`) is a deliberate delta (**`DIFF-27`**), not upstream parity.
  - Upstream DNS uses OS `getaddrinfo` (`announcer-udp.cc:881`, `tr-dht.cc:576`)
    plus `libcurl` (**no `evdns`**). `CURLOPT_PROXY` (`web.cc:647-653`) applies
    `proxy_url` to HTTP/HTTPS curl handles only; UDP trackers
    (`announcer-udp.cc`) bypass `tr_web` and are unaffected by `proxy_url`
    (preserved in `UpstreamCompat`; off in `VpnStrict`).
- **Watchdir (`watchdir.cc:43-48`, `watchdir.h:64`, `watchdir-base.h:151-152`,
  `daemon.cc:189-270`):** Follows symlinks via `tr_sys_path_get_info(..., 0)`
  (skipped in `VpnStrict`); matches case-insensitive `.torrent`/`.magnet`
  suffixes; returns `Retry` (`5s` retry / `15s` timeout) on failed parse;
  renames to `.added` or deletes per setting; uses `inotify` on Linux or `1000ms`
  generic rescan (`generic_rescan_interval_`).

## 7. On-Disk Formats & `<config-dir>` Layout

| Path under `<config-dir>` | Format & Upstream Source | Notes |
|---|---|---|
| `settings.json` | JSON (`session.cc:517`, `variant-json.cc:297-391`) | 4-space sorted writer (`PrettyWriter`) |
| `stats.json` | JSON (`stats.cc:42,71`) | Cumulative & session counters |
| `bandwidth-groups.json` | JSON (`session.cc:72`) | Named group speed limits |
| `queue.json` | JSON array (`torrent-queue.cc:21`) | Ordered `store_filename()` list |
| `dht.dat` / `dht.bootstrap` | Benc / text (`tr-dht.cc:135,145`) | `dht.dat` guarded by `ready>=40` |
| `cookies.txt` | Netscape cookie file (`session.cc:311`) | Web/tracker cookies (off in strict) |
| `lock` | Lockfile (`config-dir-lock.cc:19`) | Single-instance config dir lock |
| `torrents/` (`Torrents/` Mac/Win) | `.torrent` / `.magnet` (`session.cc:2248`) | Stored metainfo / magnet URIs |
| `resume/` (`Resume/` Mac/Win) | Bencoded `.resume` (`resume.cc`) | Per-torrent state & bitmasks |
| `blocklists/` | Source text + `.bin` v3 (`blocklist.cc`) | Compiled sorted IP range caches |

- **`.part` & `queue.json`:** `PartialFileSuffix = ".part"` (`torrent-files.h:174`)
  is appended to incomplete files when enabled and stripped on completion.
  Queue order lives in `queue.json` (`torrent-queue.cc:21`), not inside `.resume`.
- **Legacy Paused Resume Parity (`resume.cc:714-741,837-840`, `torrent.cc:1031-1043`):**
  When loading a legacy `.resume` file that lacks usable `blocks` (or `bitfield`)
  while `paused = true` (`start_when_stable_ = false`), upstream does not
  auto-start verification and leaves the torrent paused at status `0`
  (`TR_STATUS_STOPPED`). Rewrite preserves this parity exactly.

## 8. `upstream/third-party/` Inventory (`18+2` + `.clang-format` = `21` Entries)

Total `21` filesystem entries: `18` library subdirectories + `2` macOS libevent
headers (`18+2`) + `.clang-format`. SSOT for Rust replacements:
[upstream-replacements.md](../04-dependencies/upstream-replacements.md).

| Entry | Type | Upstream Purpose |
|---|---|---|
| `dht/` | Subdir (`1/18`) | Juliusz Chroboczek C11 Mainline DHT (`tr-dht.cc`) |
| `fast_float/` | Subdir (`2/18`) | Header-only float parser (`utils.cc:921`) |
| `fmt/` | Subdir (`3/18`) | Formatting library across `libtransmission` and `daemon` |
| `googletest/` | Subdir (`4/18`) | Upstream unit test framework (`tests/CMakeLists.txt:1`) |
| `libb64/` | Subdir (`5/18`) | Base64 encode/decode (`crypto-utils.cc:20-21`) |
| `libdeflate/` | Subdir (`6/18`) | Gzip/deflate for RPC responses and blocklists |
| `libevent/` | Subdir (`7/18`) | Event loop, timers, and `evhttp` RPC HTTP server |
| `libnatpmp/` | Subdir (`8/18`) | NAT-PMP UDP/5351 port mapper (`port-forwarding-natpmp.cc`) |
| `libpsl/` | Subdir (`9/18`) | Public Suffix List matching (`web-utils.cc:20`) |
| `libutp/` | Subdir (`10/18`) | C++ uTP transport over UDP (`tr-utp.cc`, `peer-io.cc`) |
| `madler-crcany/` | Subdir (`11/18`) | CRC32C for BEP 40 peer priority (`crypto-utils.cc:244`) |
| `miniupnp/` | Subdir (`12/18`) | `miniupnpc` SSDP/SOAP UPnP IGD port mapper |
| `rapidjson/` | Subdir (`13/18`) | JSON parser/writer (`variant-json.cc:24-31`) |
| `rpavlik-cmake-modules/` | Subdir (`14/18`) | CMake helper modules (`CMakeLists.txt:32`) |
| `small/` | Subdir (`15/18`) | Small-buffer `vector`/`map`/`set` containers |
| `utfcpp/` | Subdir (`16/18`) | UTF-8 validation/conversion helpers (`utils.cc:41`) |
| `wide-integer/` | Subdir (`17/18`) | `768`-bit DH modular exponentiation (`peer-mse.cc:12`) |
| `wildmat/` | Subdir (`18/18`) | Glob matcher with `ABORT` guard (`wildmat.c`) |
| `macosx-libevent-evconfig-private.h` | macOS hdr (`1/2`) | Pre-generated libevent private config header for Xcode |
| `macosx-libevent-event-config.h` | macOS hdr (`2/2`) | Pre-generated libevent public config header for Xcode |
| `.clang-format` | Config (`1/1`) | Upstream C/C++ formatting config for `third-party/` |
