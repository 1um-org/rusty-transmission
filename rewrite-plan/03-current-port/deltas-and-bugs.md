# Deliberate Deltas, `port` Anti-Patterns & Preserved Bug Fixes (SSOT)

Single source of truth for deliberate behavioral deltas (`DIFF-01..DIFF-60`), `port` anti-patterns eliminated in the
pure-Rust rewrite, and preserved `UPSTREAM_BUGS.md` / `DECISIONS.md` / `DEVIATIONS.md` findings (`port` @ `ab90006`,
`GATE-F123` `aa3121a94` on code `58b65ed`, `upstream` `4.1.4` @ `a6d907d`). For `VpnStrict` 8-vector controls, see
[privacy-hardening.md](../02-architecture/privacy-hardening.md). For RPC parity, see
[rpc-catalog.md](../01-upstream/rpc-catalog.md).

---

## 1. Deliberate Delta Table (`DIFF-01..DIFF-60`, Active Beyond Stock `4.1.4`)

Strictly `1` atomic change + `1` restore rule per row. Container `entrypoint` setting `settings.json` to `0o600` on
start, positional-arg `exit 1`, and legacy paused torrent status `0` match `port`/`upstream` directly (parity, not
deltas).

| ID | Old (`4.1.4` / `port`) | New (Rewrite) | Profile | Restore |
|---|---|---|---|---|
| `DIFF-01` | `tr_sessionClose` `15s` (`transmission.h:258`) | `<=8.0s` save-first stop in `10s` grace | Both | None |
| `DIFF-02` | Default Linux `PR_SET_DUMPABLE=1` | `prctl(PR_SET_DUMPABLE,0)` (`cfg(linux)`) | Both | None |
| `DIFF-03` | `entrypoint.sh` writes raw pass until hash | `entrypoint` pre-salts `{<40-hex><salt>}` | Both | None |
| `DIFF-04` | `settings.json` saved w/ `umask` `002` | `0o600` if RPC/proxy secret (`Q-03`) | Both | None (`002` data) |
| `DIFF-05` | `subprocess-posix.cc:67,78` full env | `env_clear()`+`PATH`/`TZ`/`10` `TR_*` | Both | None |
| `DIFF-06` | `subprocess-posix.cc:35,78,126` SIGCHLD+waitpid | execvp+Child::wait() in DnsProcPool(2)* | Both | None |
| `DIFF-07` | `web.cc:647-649` accepts `socks4/4a/5` | `socks5h://`/`http(s)://` only (`F-1`) | Both | None (`F-1`) |
| `DIFF-08` | `rpc-server.cc:994-1000` wild fallback | Invalid/unavail bind fails closed | Both | Omit bind `""` |
| `DIFF-09` | Libcurl fetches any IP (`F-26`) | Blocks link-local/self-RPC/mcast* | Both | Any-target flag* |
| `DIFF-10` | `CURLOPT_AUTOREFERER=1L` (`web.cc:577`)* | Omits `Referer` on 3xx (10-hop cap kept)* | Both | None |
| `DIFF-11` | libcurl sends `Cookie` & same-host `Auth` | Strips `Cookie` & `Auth` on 3xx* | Both | None |
| `DIFF-12` | libcurl allows `https->http` 3xx | Blocks `https->http` downgrade* | Both | Origin allowlist* |
| `DIFF-13` | `miniupnpc.c:386-393` any `controlURL` | `http://` `controlURL` IP==SSDP IP (`F-25`) | Both | None |
| `DIFF-14` | `libnatpmp` uses default gw on any iface | `/proc/net/route` rejects `tun*/wg*/ppp*` | Both | None |
| `DIFF-15` | `libnatpmp` accepts RFC 6598 gateway IPs | Rejects `100.64.0.0/10` CGNAT default gws | Both | None |
| `DIFF-16` | `TR_CURL_*_NO_VERIFY` / `VERBOSE`* (`web.cc`) | `TR_CURL_*` removed (TLS verify always on) | Both | None |
| `DIFF-17` | OpenSSL system certificate store | PEM `CURL_CA_BUNDLE`/sys CA (fail closed) | Both | `CURL_CA_BUNDLE` |
| `DIFF-18` | OpenSSL CPU dispatch (`SIGILL` risk) | `rustls-graviola` probe->`TlsCpuFloor` | Both | `Q-02` (`ring`) |
| `DIFF-19` | `libcurl` Happy Eyeballs dual-stack race | Single pinned-IP `hyper` connect (no race) | Both | None |
| `DIFF-20` | `getaddrinfo` (`:881`, `tr-dht:576`)+curl* | `DnsProcPool(2)` dial-filter; proxy skips* | Both | None |
| `DIFF-21` | `libcurl` allows `ftp://`/`sftp://` add | Rejected (`UnsupportedUrlScheme`, code `8`) | Both | None |
| `DIFF-22` | Sends/recvs `DhtPort` on private torrents | BEP 27 `DhtPort` suppressed on private | Both | None |
| `DIFF-23` | `peer-msgs.cc:1388-1391` warns/parses meta* | Drops unsolicited private `ut_metadata`* | Both | None |
| `DIFF-24` | `rpc-server.cc:649` raw `404` URI (`XSS`) | `404` HTML-escapes echoed URI (`A05-B10`) | Both | None |
| `DIFF-25` | `rpc-server.cc:944` logs `{<40-hex><salt>}` | `tr_ssha1` hash never logged (`A05-B11`) | Both | None |
| `DIFF-26` | Unfiltered control chars in log lines | Control chars stripped/escaped in `LogRing` | Both | None |
| `DIFF-27` | `web-utils.cc:447` logs malformed URL | `tracker_log_name` strips query/frag/user | Both | None |
| `DIFF-28` | `unix:` RPC socket without `FD_CLOEXEC` | Enforces `CLOEXEC` (`<108B`/`0750` parity)* | Both | None |
| `DIFF-29` | `crypto-utils.cc:99` early-exit compare | `subtle` const-time XOR fold (`A12-B8`) | Both | None |
| `DIFF-30` | Global `login_attempts_` counter (`:541,575`) | Per-IP `4096`-entry LRU with `300s` decay | Both | None |
| `DIFF-31` | `libevent` unbounded HTTP RPC header limit | `16 KiB` RPC header cap -> HTTP `431` | Both | None |
| `DIFF-32` | `libevent` default HTTP RPC body limit | `32 MiB` RPC body cap -> HTTP `413` | Both | None |
| `DIFF-33` | Unbounded JSON-RPC batch | `256`-element JSON-RPC batch cap | Both | None |
| `DIFF-34` | Empty `[]` non-error (`UB-rpc-401`) | Empty batch `[] -> -32600` (`Invalid Req`) | Both | None |
| `DIFF-35` | `libevent` default HTTP RPC header deadline | `30s` HTTP RPC header read deadline | Both | None |
| `DIFF-36` | `libevent` default HTTP RPC body deadline | `15s` HTTP RPC body read deadline | Both | None |
| `DIFF-37` | Unbounded outbound HTTP fetch buffering | `64 MiB` HTTP fetch cap (`<=4 MiB` stream) | Both | None |
| `DIFF-38` | Unbounded blocklist gunzip decompression | `256 MiB` cap (`UB-rpcimpl-blocklist-001`) | Both | None |
| `DIFF-39` | `UB-rpc-402` inf/nan float JSON formatting | `serde_json` `float_roundtrip`: `inf -> null` | Both | None |
| `DIFF-40` | `UB-rpcimpl-groupset-001` negative bw limits | Rejects negative bandwidth group limits | Both | None |
| `DIFF-41` | `UB-session-552` corrupt `bandwidth-groups` | Validates/recovers `bandwidth-groups.json` | Both | None |
| `DIFF-42` | Ships `public_html` WebUI | WebUI omitted (`404` on `web/*`, `301` kept) | Both | None (`Q-04`) |
| `DIFF-43` | Ships `transmission-{remote,create,edit,show}` | `utils/` CLI binaries omitted | Both | None (`Q-04`) |
| `DIFF-44` | Ships `{entrypoint,healthcheck}.sh` + `jq` | `entrypoint` & `--healthcheck` (no `sh`/`jq`) | Both | None |
| `DIFF-45` | `healthcheck.sh` probes TCP v4/v6 only | `--healthcheck` adds `unix:` RPC probe | Both | None |
| `DIFF-46` | Fetches private LAN (`F-26`)* | Blocks private LAN (`--allow-private-fetch`)* | VpnStrict | Private/any* |
| `DIFF-47` | Follows symlinks; `nlink > 1` ok | `O_NOFOLLOW`+`nlink<=1` on `StorageRoots` | VpnStrict | Omit profile |
| `DIFF-48` | `watchdir.cc:43-48` follows symlinks | Skips symlinks in `watchdir` | VpnStrict | Omit profile |
| `DIFF-49` | `Add/loc/free/session` dirs unguarded* | Startup `StorageRoots` confined* | VpnStrict | Roots*/omit |
| `DIFF-50` | `web.cc:647-653` UDP w/ proxy | UDP trackers off when `proxy_url` set | VpnStrict | Omit profile |
| `DIFF-51` | Empty `bind_address_ipv6` auto-binds | `bind_address_ipv6=""` disables IPv6 | VpnStrict | Omit profile |
| `DIFF-52` | Announces send `&ipv4`/`&ipv6` | Omits `&ipv4=`/`&ipv6=` on HTTP announces | VpnStrict | Omit profile |
| `DIFF-53` | `ip-cache` (`ip4/ip6.transmissionbt.com`) | Blocked (`PrivacyBlocked`) | VpnStrict | Omit profile |
| `DIFF-54` | `port_test` (`portcheck`) RPC enabled | Blocked (`PrivacyBlocked`) | VpnStrict | Omit profile |
| `DIFF-55` | `dht`/`lpd`/`portmap` enabled by default | Default `false` (need explicit bind) | VpnStrict | Omit/bind |
| `DIFF-56` | `cookies.txt` enabled | `cookies.txt` disabled | VpnStrict | Omit profile |
| `DIFF-57` | Default `blocklist_url` (`example.com`) | `blocklist_url` defaults to `""` | VpnStrict | Omit profile |
| `DIFF-58` | `session_set` sets discovery/`blocklist_url` | `session_set` locks both* | VpnStrict | Omit profile |
| `DIFF-59` | `0.0.0.0` unauth RPC seed allowed | Seeds `127.0.0.1`; no unauth `0.0.0.0` | VpnStrict | Auth/ACL/omit |
| `DIFF-60` | Hook scripts & `session_set` ok | Off/locked unless `--allow-scripts`* | VpnStrict | Flag+root*/omit |

*\*Row expansions:* `DIFF-06`: `Child::wait()` in `DnsProcPool(2)` replaces global `signal(SIGCHLD)`/`waitpid(-1)`
reaping (zero `SIGCHLD` stealing, no `tokio/process`; `execvp` parity kept). `DIFF-09`/`46`: `DIFF-09` blocks `self-RPC`
(`127.0.0.1`/`[::1]` + `rpc_port`), `169.254/16`, `fe80::/10`, multicast; `DIFF-46` (`VpnStrict`) also blocks
RFC1918/loopback/ULA/CGNAT (`--allow-private-fetch=false`, restore `=true`); `--allow-any-fetch-target` disables
target-IP and self-RPC checks (`DIFF-09`/`46`) ONLY, NOT `DIFF-10`/`11`/`12`. `DIFF-10` keeps upstream `MaxRedirects=10`
(`web.cc:446,580`, `port:crates/libtransmission/src/web.rs:187,500`) and drops `CURLOPT_AUTOREFERER=1L` (`web.cc:577`).
`DIFF-11`: strips `Cookie` & same-host `Authorization` on `3xx` (libcurl already drops cross-host `Authorization`).
`DIFF-12`: `TR_ALLOWED_REDIRECT_ORIGINS` (`F-26`). `DIFF-16` drops `TR_CURL_SSL_NO_VERIFY`,
`TR_CURL_PROXY_SSL_NO_VERIFY`, and `TR_CURL_VERBOSE` (`web.cc:448-450`). `DIFF-20`: `announcer-udp.cc:881`,
`tr-dht.cc:576`; `V4Only` when IPv6 off applies in `DnsProcPool(2)` and all direct `SocketAddr` connect gates
(`net/{bind,http_client}.rs`, `peer/io.rs`, `discovery/dht.rs`, dropping `peers6`/`added6`/`nodes6`/`[ipv6]` URLs) plus
SSRF CIDR (not DNS wire); `socks5h`/`http(s)` skip local DNS and delegate target DNS/IP policy to proxy (`0` fallback),
while `rusty-vpn-sidecar` owns OS `UDP/TCP 53` + kill-switch. `DIFF-23`: `peer-msgs.cc:1388-1391` warns then falls
through (`:1398-1412`) to parse unsolicited `ut_metadata`; rewrite drops without parsing. `DIFF-28`: `<108B`
(`rpc-server.cc:101-108`) and `0o750` (`rpc-server.h:73`) are parity; delta is `FD_CLOEXEC` (`A05-B12`).
`DIFF-49`/`58`/`60`: `DIFF-49` confines `AddSource::Path`, `torrent_add.download_dir` across all `AddSource` variants
(`Metainfo`/`Magnet`/`Url`/`Path`), `set_location`, `free_space`, and `session_set.{download_dir, incomplete_dir}`
inside immutable startup `StorageRoots` (`[download, incomplete, watch]` + `TR_ALLOWED_FILE_ROOTS`, blocking `/config`
escapes); `DIFF-58` locks discovery & `blocklist_url`; `DIFF-60` uses `--allow-scripts` + `TR_TORRENT_HOOK_ROOT`
(`DIFF-05` has no restore).

---

## 2. `port` Anti-Patterns NOT to Repeat (Verified `port:` Citations)

1. **11 `crates/tr-*-sys` FFI crates & ~2.9k `unsafe`:** `port` wraps C/C++ via `11` `-sys` crates (`3` runtime + `7`
   dev-oracle + `1` excluded) and carries `2,554` scanned `unsafe` (`1,440` prod + `1,114` tests; `+ ~82` in `shim/`,
   `port:docs/audit/unsafe-final.md`; `2,917` raw `unsafe` lines in `crates/**/*.rs`). Rewrite bans `build.rs`, `-sys`,
   and sets `#![forbid(unsafe_code)]`; see [upstream-replacements.md](../04-dependencies/upstream-replacements.md).
2. **`RefCell` & `shim::Global` traps (`D-605`, `F-U5-1`):** `port` dropped `shim::Global` in
   `crates/libtransmission/src/shim/mod.rs:5` (`global.002`) yet kept `RefCell` across callbacks: `F-U5-1` panicked on
   cross-thread borrow in `crates/libtransmission/src/bandwidth.rs:498` (moved `band_` to `Mutex`; `bandwidth.rs:937`
   still uses `RefCell` `URBG`; `announcer_udp.rs:346-347` relies on `.take()`). Rewrite bans `OnceLock`/`LazyLock`/
   `Cell`/`RefCell`/`UnsafeCell`/`Rc`/`Once`/`Condvar`/`RwLock`/`static mut` and enforces `clippy-allow-audit` (`Arc`
   encapsulated in `Clone` newtypes across `5` `Arc`-allowlisted files (`4` `tr-engine` + `rpc/gate.rs`) +
   `tr-harness`) via `12` `xtask check` rules ([enforcement-budgets.md](../02-architecture/enforcement-budgets.md)).
3. **Raw `*mut` / `Box::into_raw` / `UnsafeCell` callbacks (`D-079..D-082`):** `port` leaks ownership into raw pointers
   across re-entrant callbacks (`peer_io.rs:900,2522,2550`, `session.rs:693,3363,8552`, `torrent.rs:4332,5446`) and
   hides mutability in `UnsafeCell` shims (`shim/conc.rs:74,171,282,498`, `shim/ptr.rs:11-12`). Rewrite uses
   single-owner `SessionActor` + integer `TorrentId`.
4. **Missing `Drop` on `verify.rs` (`D-609`, `DEV verify.101`):** `crates/libtransmission/src/verify.rs:220,699`
   translated `~tr_verify_worker` as `destructor(&self)` without `Drop`, causing session-close UAF until `impl Drop`
   landed at `verify.rs:728-731`. Rewrite uses `DiskPool(3)` + `<=8.0s` drain barrier.
5. **Bit-serial `wide.rs` `powm` (`D-177`):** `crates/libtransmission/src/peer_mse.rs:468,490` called
   `crates/libtransmission/src/shim/wide.rs:315` `powm`, whose bit-serial `rem` drove 5–7x soak CPU (~20x slower on
   event loop). Rewrite uses `crypto-bigint` `ConstMontyForm` `U768`.
6. **`c_char` signedness (`D-203`, `D-205`):** `aarch64` (`u8`) masked `x86_64` (`i8`) errors and sign-extension in
   `magnet_metainfo.rs:270,658-660`, `session.rs:5680`, and `crates/daemon/src/daemon.rs:424`. Rewrite uses `[u8]`/`u8`.
7. **Global C locale, `paste`, unbounded HTTP, debug `tr_assert.rs`:** `port:.cargo/config.toml:7` forces
   `RUST_TEST_THREADS=1` because `shim/locale.rs:65` mutates `LC_ALL`; `port:deny.toml:14` ignores
   `RUSTSEC-2024-0436` (`paste 1.0.15`, `crates/libtransmission/Cargo.toml:22`); `rpc_http.rs:7477-7478` leaves
   `MAX_HEADERS_SIZE = usize::MAX` / `MAX_BODY_SIZE = u64::MAX` (`UB-rpc_server-002`); `tr_assert.rs:27-58` aborts in
   debug (`D-163(c)`). Rewrite uses pure-Rust codecs, `0` ignored advisories, and `16 KiB`/`32 MiB` HTTP caps.

---

## 3. Preserved Upstream, `DECISIONS.md` & Audit Findings

### 3.1 RPC, JSON-RPC & HTTP Server
- **`UB-rpc-400` (`session_alt_speeds.005`):** Negative `alt_speed_time_end` casts to `size_t` and hangs event loop;
  clamp/bound to `[0, MinutesPerWeek]`.
- **`UB-rpc-401` (`rpcimpl.502`, `DIFF-34`):** Empty JSON-RPC batch `[]` never fires callback; return `-32600`.
- **`UB-rpc-402` (`variant_json.011`, `DIFF-39`):** Infinite `seed_ratio_limit` prints `"key":,`; map non-finite to
  `null`.
- **`UB-rpcimpl-blocklist-001` (`BUG-20`, `rpcimpl.255`, `DIFF-38`):** Unbounded gunzip OOM; enforce `256 MiB` cap.
- **`UB-rpc_server-001` (`BUG-80`, `D-7910`):** Unlocked `settings_` writes vs `isHostnameAllowed`; single-owner config.
- **`UB-rpc_server-002` (`rpc_http.rs:7477-7478`, `DIFF-31`/`32`):** `evhttp_new` unlimited; enforce `16 KiB`/`32 MiB`.
- **`UB-rpcimpl-groupset-001` (`BUG-85`, `D-19014`, `DIFF-40`):** Negative group limits wrap `u64`; reject `< 0`.
- **`UB-rpcimpl-remove-001` (`BUG-86c`, `rpcimpl.509`):** Duplicate IDs `[3,3]` / callback UAF; deduplicate `TorrentId`.
- **`UB-rpcimpl-start-001` (`BUG-92`, `rpcimpl.510`):** Inline completeness callback frees torrent; re-resolve IDs.

### 3.2 Resume, Verify, Completion & Disk I/O
- **`UB-resume-150` (`resume.501`):** Empty per-file `time_checked` indexes `ll[0]` OOB; default
  `.first().unwrap_or(0)`.
- **`BUG-28` (`resume.502-.504`):** Short legacy `time_checked`, `base+offset` overflow, 10 narrowing fields, excess
  `set_raw` bytes; use `TryFrom`, `checked_add`, and exact bitfield length.
- **`UB-verify-001` (`verify.007`, `D-609`):** Unlocked `verify_thread_id_` race + missing `Drop`; generation + barrier.
- **`UB-completion-001` (`completion.005`):** Verify mutated `blocks_`/`size_now_`/caches unlocked; update via actor.
- **`UB-file_piece_map-001` (`BUG-30`):** `file_offset()` derefs `lower_bound` at `end()`; validate `< total_size`.
- **`UB-file_posix-001..004` (`file_posix.104`):** Stale errno, missing `ENOSYS`/`EOPNOTSUPP`, bad lock `F_RDLCK`, 0-B
  EOF false; use `Result`, `F_OFD_SETLK`, explicit EOF check.
- **`UB-inout-001` & `UB-utils-114` (`inout.007`, `utils.130`, `file_posix.130`, `daemon.280`):** Discarded bool errors
  and short `read`/`write`; loop until EOF/full (`EIO` on short EOF).

### 3.3 Wire, MSE/RC4, uTP, Bitfield, Magnet, Discovery & Caps
- **`UB-peer_io-001` & `D-180` (`peer_io.121`):** Rate-limited uTP stalls 15s (identical on `4.1.4`); call
  `utp_read_drained()` after bandwidth-pulse drain.
- **`UB-peer_io-002` (`peer-io.cc:204-223,463-479`):** Cross-thread `tr_peerIo` destroy/race eliminated by single-owner
  `SessionActor` (no off-thread `Drop`/callback overlap).
- **`UB-peer_io-003` (`peer-io.cc:278-295`):** `outbuf_info_.front()` ref held across `did_write_`; update by index/pop.
- **`UB-tr_arc4-001` (`tr_arc4.001`):** Empty RC4 key divides by zero `i % key_length`; reject empty key cleanly.
- **`UB-handshake-101/-102`:** `u16` truncation of `PadA`/`PadB` len before `Maxlen`; check `usize` before framing.
- **`UB-peer_mgr_wishlist-001`:** Derefs `first`/`last` on empty `unrequested` set; guard empty set.
- **`UB-bitfield-001` & `BUG-05` (`bitfield.001-.004`):** `begin-end` wrap, 0-bit `has_all()`, `set` past `bit_count_`,
  excess `set_raw`; clamp spans & require `bit_count > 0`.
- **`UB-torrent_magnet-001`:** Parsed webseed URLs dropped from magnet metainfo; preserve into `TorrentMetainfo`.
- **`UB-magnet_metainfo-001/-002`:** Base32 LUT OOB `>=0x80` on unsigned `char`; v2 `btmh:1220` omitted `got_hash`;
  bounds-check LUT & set `got_hash`.
- **`UB-announcer_udp-001`:** IPv6 timeout fails IPv4 via `fail_all`; track per-family UDP state.
- **`UB-webseed-001` & `UB-peer_mgr-001`:** Unlocked `dead` check / stale `peer_mgr` ptr; single-owner actor +
  `TorrentId`.
- **`UB-blocklist-001/-002` (`blocklist.101`):** CIDR shift `>=32` UB & `<4B` `.bin` underflow; use
  `tr_codec::types::IpCidr` + `.strip_suffix`.
- **`UB-tr_dht-001/-002`:** `TR_ASSERT_MSG` reads `msg[msglen]` OOB; bootstrap checks `bad()` not `fail()`; safe slices.
- **`UB-port_forwarding_{upnp,natpmp}-001` (`BUG-43d`):** Null `controlURL` fmt; NAT-PMP unmap mismatch stuck
  `RecvUnmap`.
- **Resource & queue caps:** `12 MiB` upload credit (`peer/wire/outbound.rs`), `12 MiB` uTP in-flight
  (`peer/utp/mod.rs`), `64` pending handshakes (`peer/handshake/mod.rs`), and `64 MiB` `BlockPool` (`disk/cache.rs`);
  see [enforcement-budgets.md](../02-architecture/enforcement-budgets.md) and
  [tree-engine.md](../02-architecture/tree-engine.md).

### 3.4 Concurrency, Security Audit (`A05`/`A12`) & Key Decisions
- **`UB-session-550` (`session.rs:3827,3853-3854`):** Signed `char % Pool.len()` in `tr_peerIdInit`; index
  `u8 as usize`.
- **`UB-session-552` (`DIFF-41`):** `bandwidth-groups.json` wrote `77.0` and read `i64`; accept float/int JSON cleanly.
- **`UB-session-554/555/556`, `UB-torrent-002/003`, `UB-daemon-003`, `UB-timer_ev-001`:** Cross-thread close/init,
  `SIGHUP`, watchdir `tr_torrentNew`, and `EvTimer` races eliminated by single-owner `SessionActor` + `<=8.0s` barrier.
- **`A05-B10` (`rpc_server.rs:1200,1265`):** Unescaped 404 URI allowed XSS; HTML-escape 404 body.
- **`A05-B11` (`rpc_server.rs:2567-2568`):** Debug log printed `{<40-hex><salt>}` (`tr_ssha1`); never log password hash.
- **`A05-B12` (`rpc_server.rs:2057-2067`):** Long `unix:` path truncated `sun_path`; reject `>=108B` (`SUN_PATH_LEN`).
- **`A12-B8` (`crypto_utils.rs:666-682,736-746`):** Non-const-time `tr_ssha1_matches` on `{<40-hex><salt>}` (`40`-hex
  `SHA-1(pass||salt)` + variable `salt`); rewrite uses `subtle` `ct_eq`.
- **`D-177`, `D-19090`, `D-611`/`D-722`:** `D-177` 768b DH soak CPU (`crypto-bigint` `U768`); `D-19090`
  (`docs/audit/batches/F123/GATE-F123.md`, `ci-logs/GRPC-F123-results.json`: `29` RPC diff classes across `2,944` reqs
  -> `allowlist.json` `0` unapproved diffs); `D-611`/`D-722` Docker UDP needs default route (`addroute.py` /
  `tr-harness` netns).
