# Upstream Protocols, Wire Formats & On-Disk State (`4.1.4`)

Verified against `upstream/` (`4.1.4`). Detailed wire layouts live in [wire-mse-utp.md](wire-mse-utp.md) and
[dht-tracker-lpd.md](dht-tracker-lpd.md); for deltas see [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
and for Rust replacements see [upstream-replacements.md](../04-dependencies/upstream-replacements.md).

## 1. Peer Wire, Handshake & Extensions

- **Handshake & Framing (`handshake.h:103-131`, `peer-msgs.cc:178,1794-1821`):** `68`B BT handshake (`19` +
  `"BitTorrent protocol"` + `8`B flags `LtepFlag=43`/`FextFlag=61`/`DhtFlag=63` + `20`B `info_hash` + `20`B
  `peer_id`); `<4B BE len><1B id><payload>` with `KeepaliveIntervalSecs = 100`.
- **Bounds & BEP 27 Private Gate (`peer-msgs.cc:792-793,1137,1214-1216,1265,1388-1391`, `torrent-magnet.h:26-38`):**
  Upstream checks `len >= 2U` for `Ltep` and `size > 0` for metadata (`1 MiB` LTEP / `32 MiB` metadata caps in
  rewrite). On private torrents, `peer-msgs.cc:1388-1391` warns without returning on unsolicited `ut_metadata`
  (**`DIFF-25`**). BEP 3/5/6/fast-ext message IDs and per-message length rules (`peer-msgs.cc:70-96,760-797`)
  live in [wire-mse-utp.md](wire-mse-utp.md) §3, while LTEP (`Handshake`/`ut_metadata`) and PEX (`ut_pex`) layouts
  live in [dht-tracker-lpd.md](dht-tracker-lpd.md) §3.

## 2. MSE/PE (`peer-mse.{h,cc}`, `handshake.{h,cc}`)

- `768`-bit Oakley DH (`KeySize = 96`B, `g = 2`, `20`B secret), `PadA..D <= 512` (`UB-handshake-101/102` before-cap
  `u16` truncation), `SHA1("keyA"|"keyB" | S | info_hash)` + RC4 `discard(1024)`, `VC = 8 * 0x00`, and
  `TR_ENCRYPTION_{REQUIRED,PREFERRED}` / `TR_CLEAR_PREFERRED`. Full wire flow in [wire-mse-utp.md](wire-mse-utp.md).

## 3. uTP (`tr-utp.cc`, `peer-io.cc`, `third-party/libutp/`)

- **Timer (`tr-utp.cc:76,143-169`):** `utp_timer` is a **single-shot timer re-armed at random `25..75ms`**
  (`UtpInterval * 0.5..1.5`; `2..3s` when uTP is disabled).
- **Transport & Drain (`utp_internal.cpp`, `peer-io.cc:455-458,755`):** `PACKET_SIZE = 1435`, binary MTU bisect
  (`<= 16`B step), variable peer SACK (`selack_ptr[-1]`), and `utp_read_drained()` fix for `UB-peer_io-001`.
  Full constants and MTU/SACK rules live in [wire-mse-utp.md](wire-mse-utp.md).

## 4. DHT (`tr-dht.cc`, `third-party/dht/dht.c`)

- **Routing & Persistence (`tr-dht.cc:143-172,251-272,415-487`, `dht.c:340,785-792,1789`):** Mainline BEP 5/32
  (`30`-day `20`B ID, `dht.dat` `MaxNodes = 300`/family saved when `may_write_config_dir()` and `good >= 40`).
  Initial bucket has `max_count = 128`; **only** the bucket holding our ID splits, giving our half
  `MAX(b->max_count / 2, 8)` while the sibling keeps the old `max_count`.
- **BEP 27 Private Gate (`session.cc:220`, `tr-dht.cc:337`, `peer-msgs.cc:322,1555`):** `on_announce_timer()` filters
  via `torrents_allowing_dht()`, requiring `tor->is_running() && tor->allows_dht()`; `peer-msgs.cc` omits
  `is_public()` on `DhtPort` (**`DIFF-24`**, paired with **`DIFF-25`**). Details in
  [dht-tracker-lpd.md](dht-tracker-lpd.md).

## 5. Choking & Unchoke (`peer-mgr.cc`)

- **Timers (`peer-mgr.cc:1151-1153,1211-1213`):** `BandwidthTimerPeriod = 500ms`,
  `RechokePeriod = 10s` (`rechokeSoon` sets `100ms`), `PeerInfoPeriod = 1min`.
- **Optimistic Unchoke (`peer-mgr.cc:2081-2194`):** `OptimisticUnchokeMultiplier = 4`
  keeps the optimistic peer immune for `4` `rechokeUploads()` passes, rotating
  on the `5th` pass (`~50s`). Upload-only/seed peers are choked (`:2110`).

## 6. PEX, LPD, Portmap, Webseeds, Blocklists, Wildmat, URL/Proxy & Watchdir

- **PEX (`peer-msgs.cc:191,752`):** `ut_pex` (`SendPexInterval = 90s`, `MaxPexPeerCount = 50U`), BEP 27 gated;
  payloads in [dht-tracker-lpd.md](dht-tracker-lpd.md) §3.
- **Trackers & LPD (`announcer*.cc`, `tr-lpd.cc`):** Tiered HTTP/HTTPS & BEP 15 UDP announces, multiscrape, retry
  backoff, and BEP 14 multicast LPD (`tor->allows_lpd()`); full spec in [dht-tracker-lpd.md](dht-tracker-lpd.md).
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
    `userinfo`) is a deliberate delta (**`DIFF-29`**), not upstream parity.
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
| `stats.json` | JSON (`stats.cc:42,63-71`) | Cumulative counters only |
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
