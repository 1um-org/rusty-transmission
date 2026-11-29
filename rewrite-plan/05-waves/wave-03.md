# Wave 3: `tr-engine` Network, Proxy/TLS/SSRF & Discovery (`net` || `discovery`)

## Wave Summary

- **Goal**: Implement `ENGINE_RULES` `#7` (`net`) and `#10` (`discovery`) in `crates/tr-engine`: fail-closed socket
  binds, `DualUdpSockets`, `DnsProcPool(2)` connect-time dial filtering, `socks5h`/`http(s)` proxy delegation, `10`-hop
  SSRF, `rustls-graviola` CPU probe + `hyper` HTTP/1.1, Mainline DHT, LPD, UPnP/NAT-PMP portmap, and HTTP/UDP
  announcers.
- **Depends On**: `W2-C1` (see [wave-02.md](wave-02.md), [task-dag.json](task-dag.json)).
- **Totals**: `7` cards (`1A + 5B + 1C`), `33` `.rs` files (`6,095` LOC), `0` non-Rust files, MaxWidth = `2`
  (`W3-B1..B2` `net` || `W3-B3..B4` `discovery`, joining at `W3-B5`).
- **`ENGINE_RULES` & `Cargo.toml`**: `net` (`#7`, imports `seams, spawner`) and `discovery` (`#10`, imports
  `seams, stats, spawner, disk, net`); `W2-A1` already declared full `tr-engine/Cargo.toml` deps, so NO `W3..W5` card
  edits `Cargo.toml` or `Cargo.lock`.
- **Wave Exit Gates**:
  - `T0` (per card): `cargo xtask tier t0 --card <ID>` (`fmt`, `clippy --all-targets -D warnings`, card test, `check`,
    `check-dag --through-card <ID>`).
  - `T1` (wave exit): `cargo xtask tier t1` (workspace `fmt`/`clippy`/`test` incl. `tracker_local`, `dht_local`,
    `portmap_ssrf`, `webseed_redirect`, `xtask check`, `check-dag --through-card W3-C1`, `audit`).
  - `T2`: None owned by `W3` (`W3` behavior feeds `W5-C1` `privacy_profiles` and `W7-C1` `swarm`/`privacy-netns`).
- **Main Risks**: `R-01` (`graviola` CPU floor), `R-03` (`upnp_xml` / HTTP parity), `R-04` (`VpnStrict` DNS/proxy and
  sidecar leaks) in [risks-questions.md](../07-decisions-risks/risks-questions.md).

---

## Task Cards (`W3-A1`..`W3-C1`)

### `W3-A1` — `net` & `discovery` Facades, Socket Bind, UDP Mux, IP Cache & Blocklist

- **Wave / Phase / Role / LoE**: `W3` / `A` / `Arch` / `med` | **Depends On**: `W2-C1`
- **Modifies**: `crates/tr-engine/src/lib.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [02-architecture.md](../02-architecture.md),
  [tree-engine.md](../02-architecture/tree-engine.md), [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [04-dependencies.md](../04-dependencies.md)
- **Owns (.rs)** (`6` files, `985`L):
  - `crates/tr-engine/src/net/mod.rs` (`110`L)
  - `crates/tr-engine/src/net/bind.rs` (`185`L)
  - `crates/tr-engine/src/net/udp_mux.rs` (`195`L)
  - `crates/tr-engine/src/net/ip_cache.rs` (`195`L)
  - `crates/tr-engine/src/discovery/mod.rs` (`120`L)
  - `crates/tr-engine/src/discovery/blocklist.rs` (`180`L)
- **Objective & Edge Cases**: Register `#[doc(hidden)] pub mod {net, discovery};` in `lib.rs`. Enforce fail-closed
  v4/v6 binds (`nix::sys::socket::sockopt::Ipv6V6Only`, `SO_RCVBUF`/`SO_SNDBUF`, `DIFFSERV`; `VpnStrict` disables IPv6
  when `bind_address_ipv6 == ""`, `DIFF-08`/`DIFF-51`). `DualUdpSockets` uses non-blocking `try_send_to` dropping on
  `WouldBlock` with zero `.await`. `ip_cache` is active in `UpstreamCompat` and returns `EngineError::PrivacyBlocked`
  (`0` packets) in `VpnStrict` (`DIFF-53`). `blocklist.rs` reloads via `tr-codec::blocklist` (`256 MiB` gunzip cap,
  `DIFF-38`).
- **Verify (T0)**: `cargo check -p tr-engine --tests --offline`

### `W3-B1` — `DnsProcPool(2)` Filter, Fail-Closed Proxy Dialer & `10`-Hop SSRF Guard

- **Wave / Phase / Role / LoE**: `W3` / `B` / `Net` / `high` | **Depends On**: `W3-A1`
- **Modifies**: `crates/tr-engine/src/net/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`5` files, `865`L):
  - `crates/tr-engine/src/net/dns.rs` (`95`L)
  - `crates/tr-engine/src/net/proxy.rs` (`215`L)
  - `crates/tr-engine/src/net/ssrf.rs` (`190`L)
  - `crates/tr-engine/src/net/bind_ip_tests.rs` (`180`L)
  - `crates/tr-engine/src/net/net_ssrf_tests.rs` (`185`L)
- **Objective & Edge Cases**: `dns.rs` runs `std::net::ToSocketAddrs` on `DnsProcPool(2)` as a connect-time dial target
  filter (`V4Only` rejects IPv6 in `DnsProcPool(2)` + SSRF CIDR filtering, not OS DNS wire transport; proxy skips
  local DNS, `DIFF-20`; direct `SocketAddr` gates also enforce `V4Only`). `proxy.rs` implements `F-1`: accepts only
  `socks5h://` and `http(s)://` CONNECT, delegating target DNS/IP
  policy to the proxy with `0` direct fallback (`socks4`/`4a`/`5` and `HTTP(S)_PROXY`/`ALL_PROXY` fail closed,
  `DIFF-07`). `ssrf.rs` enforces `10`-hop redirect cap, self-RPC block (`127.0.0.1`/`[::1]` + `rpc_port`), `169.254/16`,
  `fe80::/10`, multicast, `https->http` downgrade guard (`TR_ALLOWED_REDIRECT_ORIGINS`), and `F-26`:
  `--allow-private-fetch` toggles RFC1918/loopback/ULA/CGNAT while `--allow-any-fetch-target` disables target-IP and
  self-RPC filters ONLY (`DIFF-09`/`DIFF-46`). `bind_ip_tests` & `net_ssrf_tests` cover binds, `ip_cache`, proxy, SSRF.
- **Verify (T0)**: `cargo test -p tr-engine net_ssrf_tests --offline`

### `W3-B2` — `rustls-graviola` Probe, `SharedTlsConfig`, `hyper` Pinned Client & `64M` Fetch

- **Wave / Phase / Role / LoE**: `W3` / `B` / `Net` / `high` | **Depends On**: `W3-B1`
- **Modifies**: `crates/tr-engine/src/net/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md), [04-dependencies.md](../04-dependencies.md)
- **Owns (.rs)** (`4` files, `780`L):
  - `crates/tr-engine/src/net/tls.rs` (`180`L)
  - `crates/tr-engine/src/net/http_client.rs` (`215`L)
  - `crates/tr-engine/src/net/http_fetch.rs` (`205`L)
  - `crates/tr-engine/src/net/http_tls_tests.rs` (`180`L)
- **Objective & Edge Cases**: `tls.rs` probes `rustls-graviola` CPU floor on startup (returning
  `EngineError::TlsCpuFloor` with `0` `SIGILL`, `DIFF-18`), encapsulates `Arc<ClientConfig>` inside `SharedTlsConfig`
  (`Clone` newtype), and loads `CURL_CA_BUNDLE` or `/etc/ssl/certs/ca-certificates.crt` via `rustls-pki-types` (`0`
  `TR_CURL_*` bypass flags, `DIFF-16`, `DIFF-17`). `http_client.rs` enforces `V4Only` at its `SocketAddr` gate
  (rejecting literal `[ipv6]` URLs when `v6=""` in `VpnStrict`) and connects `hyper` HTTP/1.1 over a single pinned IP
  or proxy (no Happy Eyeballs, `DIFF-19`). `http_fetch.rs` enforces `64 MiB` cap (`<=4 MiB` streaming, `DIFF-37`),
  `Range`, `10`-hop cap, strips `Cookie`/same-host `Authorization` on `3xx`, omits `Referer`, blocks `https->http`
  downgrade (`DIFF-10`/`11`/`12`), and gates `cookies.txt` in `VpnStrict` (`DIFF-56`).
- **Verify (T0)**: `cargo test -p tr-engine http_tls_tests --offline`

### `W3-B3` — Mainline DHT (BEP 5/32/27, Split Buckets & `dht.dat` Guard)

- **Wave / Phase / Role / LoE**: `W3` / `B` / `Net` / `high` | **Depends On**: `W3-A1`
- **Modifies**: `crates/tr-engine/src/discovery/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`5` files, `965`L):
  - `crates/tr-engine/src/discovery/dht.rs` (`195`L)
  - `crates/tr-engine/src/discovery/dht_table.rs` (`205`L)
  - `crates/tr-engine/src/discovery/dht_krpc.rs` (`195`L)
  - `crates/tr-engine/src/discovery/dht_persist.rs` (`175`L)
  - `crates/tr-engine/src/discovery/dht_tests.rs` (`195`L)
- **Objective & Edge Cases**: Disjoint from `W3-B1`/`W3-B2` (uses `net::{bind,udp_mux}` from `W3-A1` and receives
  resolved bootstrap `SocketAddr`s without importing `W3-B1` `net::dns`, enabling `net` || `discovery` concurrency).
  Every `dht*.rs` file is `<=205`L. Implements `MAX(max_count/2, 8)` split buckets, `30`-day `20`B ID (`IdTtl`),
  `400`-token bucket, `dht.bootstrap` + `dht.transmissionbt.com:6881`, `dht.dat` (`id`, `id_timestamp`, `nodes`,
  `nodes6`, `MaxNodes=300` per family, saving only when `may_write && ready>=40`), enforces `V4Only` at its `SocketAddr`
  gate (dropping `nodes6` when `v6=""` in `VpnStrict`), BEP 27 private suppression, and `UB-tr_dht-001/2`.
- **Verify (T0)**: `cargo test -p tr-engine dht_tests --offline`

### `W3-B4` — LPD & UPnP/NAT-PMP Portmap (`F-25` `controlURL` & `/proc/net/route`)

- **Wave / Phase / Role / LoE**: `W3` / `B` / `Net` / `med` | **Depends On**: `W3-B3`
- **Modifies**: `crates/tr-engine/src/discovery/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`5` files, `950`L):
  - `crates/tr-engine/src/discovery/lpd.rs` (`190`L)
  - `crates/tr-engine/src/discovery/portmap.rs` (`155`L)
  - `crates/tr-engine/src/discovery/upnp.rs` (`215`L)
  - `crates/tr-engine/src/discovery/natpmp.rs` (`195`L)
  - `crates/tr-engine/src/discovery/lpd_portmap_tests.rs` (`195`L)
- **Objective & Edge Cases**: `upnp.rs` speaks plain HTTP/1.1 SOAP via `tokio::net::TcpStream` (`hyper` client1) +
  `tr_codec::upnp_xml` directly to the literal SSDP responder IP (`F-25`, `DIFF-13`) with **zero `W3-B2` `http_fetch`
  dependency** (disjoint from `net`, preserving `W3-B1..B2` || `W3-B3..B4`). `natpmp.rs` parses `/proc/net/route` to
  reject `tun*`/`wg*`/`ppp*` and `100.64.0.0/10` CGNAT gateways (`DIFF-14`/`15`, `UB-port_forwarding_*-001`). `lpd.rs`
  gates multicast (`239.192.152.143:6771`, `[ff15::efc0:988f]:6771`) on private torrents and `VpnStrict` explicit binds
  (`DIFF-55`). `portmap.rs` enforces `<=2.0s` unmap on shutdown.
- **Verify (T0)**: `cargo test -p tr-engine lpd_portmap_tests --offline`

### `W3-B5` — Announcer Scheduler, HTTP/HTTPS & BEP 15 UDP Trackers

- **Wave / Phase / Role / LoE**: `W3` / `B` / `Net` / `med` | **Depends On**: `W3-B2`, `W3-B4`
- **Modifies**: `crates/tr-engine/src/discovery/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md), [workflows.md](../01-upstream/workflows.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`4` files, `830`L):
  - `crates/tr-engine/src/discovery/announcer.rs` (`215`L)
  - `crates/tr-engine/src/discovery/tracker_http.rs` (`210`L)
  - `crates/tr-engine/src/discovery/tracker_udp.rs` (`215`L)
  - `crates/tr-engine/src/discovery/tracker_tests.rs` (`190`L)
- **Objective & Edge Cases**: `announcer.rs` schedules tier announces (`20`/tick) and scrapes using `tracker_log_name`
  redaction (`DIFF-27`). `tracker_http.rs` announces via `W3-B2` `http_fetch`, omitting `&ipv4=`/`&ipv6=` in `VpnStrict`
  (`DIFF-52`) and stepped tracker backoff (`announcer.cc:257-282`). `tracker_udp.rs` implements BEP 15 with per-family
  failure tracking (`UB-announcer_udp-001`): `UpstreamCompat` remains unaffected by `proxy_url`, while `VpnStrict`
  disables UDP trackers whenever `proxy_url` is set (`DIFF-50`).
- **Verify (T0)**: `cargo test -p tr-engine tracker_tests --offline`

### `W3-C1` — Wave 3 Integration Suites (Local Trackers, DHT, Portmap SSRF & Webseed Redirect)

- **Wave / Phase / Role / LoE**: `W3` / `C` / `QA` / `med` | **Depends On**: `W3-B5`
- **Modifies**: *(none)* | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [06-verification.md](../06-verification.md), [ci-gates.md](../06-verification/ci-gates.md)
- **Owns (.rs)** (`4` files, `720`L):
  - `crates/tr-engine/tests/tracker_local.rs` (`190`L)
  - `crates/tr-engine/tests/dht_local.rs` (`175`L)
  - `crates/tr-engine/tests/portmap_ssrf.rs` (`180`L)
  - `crates/tr-engine/tests/webseed_redirect.rs` (`175`L)
- **Objective & Edge Cases**: Loopback integration tests covering local HTTP/TLS/UDP trackers + `socks5h` mock
  (`0` fallback), 40-node DHT bootstrap + `dht.dat` save + BEP 27 gate, spoofed SSDP `controlURL` + NAT-PMP tunnel
  rejection, and `net::http_fetch` `Range` + `3xx` SSRF / `https->http` downgrade / `Cookie`+`Auth` strip
  (`DIFF-10..12`).
- **Verify (T0)**: `cargo test -p tr-engine --test webseed_redirect --offline`
