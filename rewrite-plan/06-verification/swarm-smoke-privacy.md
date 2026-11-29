# Swarm, Container Smoke & Privacy Netns Verification

Specifies the **Tier-2 (`T2`)** behavioral, container, and zero-leak privacy gates in `crates/tr-harness/src/`. For
tier cadence and wave ownership (`W5-C1` `shutdown_barrier.rs` / `privacy_profiles.rs`, `W7-C1` `T2`, `W9-C1` `T3`
split from `W8` compile/smoke), see [06-verification.md](../06-verification.md), [ci-gates.md](./ci-gates.md),
[bench-fuzz-soak.md](./bench-fuzz-soak.md), [privacy-hardening.md](../02-architecture/privacy-hardening.md),
[image-rpc-contract.md](../03-current-port/image-rpc-contract.md), and
[deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md).

---

## 1. `52`-Scenario Real-Daemon `swarm` + `hyper` RPC Parity

`tr-harness swarm` (`crates/tr-harness/src/{swarm,swarm_servers}.rs`) drives real `transmission-daemon` binaries and
C++ `4.1.4` oracle daemons (`--entrypoint /usr/local/bin/transmission-daemon`, `port` @ `ab9000611`) over
`docker/swarm/compose.yaml` (`internal: true`, no internet route). Daemons use real **`UdpMode::Kernel`** sockets,
while loss/jitter cases interpose unprivileged userspace `udp_relay` (`crates/tr-harness/src/udp_relay.rs`, zero
`CAP_NET_ADMIN`).

### 1.1 In-Process Swarm Fixtures (`swarm_servers.rs`)

| Fixture | Ports / Transport | Protocol Role |
|---|---|---|
| Tracker | `:6969` TCP HTTP + BEP 15 UDP | Compact/non-compact HTTP + UDP announces & `/stats` |
| Webseed | `:8080` TCP HTTP | BEP 17/19 `Range` server over generated payloads + `/_stats` |
| `dhtlab` | `UDP 7001..=7012`, `TCP 7000` | `12` virtual BEP 5 nodes (`>=4` good & `>8` total threshold) + `/stats` |
| `udp_relay` | Unprivileged UDP proxy | Deterministic PRNG drop/reorder/jitter for uTP/UDP trackers |

### 1.2 Complete `52`-Scenario Matrix (`12` Core + `30` `u7-*` + `10` `u8-*`)

Every scenario checks `corrupt_ever == 0`, `have_valid == total_size`, per-file **SHA-256 == payload**, and graceful
`<=8.0s` stop (`port:tools/swarm/{scenarios,scen_u7,scen_u8}.py`, `F-10`):

| Group | # | Exact Scenario Names (`52` Total — Zero Dropped Scenarios) |
|---|---:|---|
| Core (1-6) | 6 | `rs-to-ref`, `ref-to-rs`, `ref-to-ref`, `rs-to-rs`, `mixed`, `limit-rs-seed` |
| Core (7-10) | 4 | `limit-ref-seed`, `limit-rs-rs`, `limit-rs-rs-light`, `mixed-nolimit` |
| Core (11-12) | 2 | `tracker-smoke`, `tracker-smoke-utp` |
| `u7-magnet-*` | 4 | `u7-magnet-rs-to-ref`, `u7-magnet-ref-to-rs`, `u7-magnet-ref-to-ref`, `u7-magnet-rs-to-rs` |
| `u7-enc-*` | 4 | `u7-enc-mixed`, `u7-enc-control`, `u7-enc-mixed-seeddial`, `u7-enc-control-seeddial` |
| `u7-transport-*` | 2 | `u7-transport-mixed`, `u7-transport-control` |
| `u7-trk-*` | 4 | `u7-trk-rs-to-ref`, `u7-trk-ref-to-rs`, `u7-trk-ref-to-ref`, `u7-trk-rs-to-rs` |
| `u7-pex-*` | 4 | `u7-pex-rs-sends`, `u7-pex-rs-receives`, `u7-pex-rs-found`, `u7-pex-ref-sends-rs-found` |
| `u7-ws-*` | 3 | `u7-ws-rs`, `u7-ws-ref`, `u7-ws-control` |
| `u7-lpd-*` | 4 | `u7-lpd-rs-to-ref`, `u7-lpd-ref-to-rs`, `u7-lpd-ref-to-ref`, `u7-lpd-rs-to-rs` |
| `u7-dht-*` (1-4) | 4 | `u7-dht-rs-to-ref`, `u7-dht-ref-to-rs`, `u7-dht-ref-to-ref`, `u7-dht-rs-to-rs` |
| `u7-dht-*` (5) | 1 | `u7-dht-daemons-only` |
| `u8-*` (1-5) | 5 | `u8-move`, `u8-rename`, `u8-verify`, `u8-remove`, `u8-queue` |
| `u8-*` (6-10) | 5 | `u8-queue-verify-race`, `u8-speed-down`, `u8-speed-up`, `u8-watch`, `u8-blocklist` |

- **`u8-speed-down` & `u8-speed-up` (`7` Limit Modes, `F-10`)**: Both verify tick-aligned rate (`0.95..=1.05` of limit,
  no plain-window fallback) across `session 1000`, `torrent 800`, `alt-speed 600`, `group 700`,
  `session 900 + torrent 500`, `session 400 + group 700` (honoring session), and `session 400 + group 700` (not
  honoring session).
- **`hyper` `7`-Method / `12`-Field RPC Parity**: `rusty-transmission-rpc` uses `reqwest` (excluded from offline
  `Cargo.lock`). `swarm.rs` verifies the exact `7`-method / `12`-field wire contract (`<=1` `409` CSRF retry) directly
  over `hyper` against live `transmission-daemon`, with optional external `RUSTY_SHARED_DIR` runs.

- **Subcommand surface**: `tr-harness` exposes `swarm` (covering the `tracker`, `webseed`, and `dhtlab` fixtures
  in-process) and `docker-smoke`, with **zero unused `tracker`/`webseed`/`dhtlab`/`smoke` subcommands**.

---

## 2. Container Smoke Suite (`docker-smoke`)

`tr-harness docker-smoke` (`crates/tr-harness/src/docker_smoke.rs`) replaces `port:scripts/docker-smoke.sh` (`F-21`) on
both `linux/amd64` and `linux/arm64` over an internal Docker network. Helpers (`tracker`, C++ `4.1.4` oracle) run from
`rusty-transmission/reference:4.1.4` via `--entrypoint`.

| Step | Scope | Pass Criterion |
|---|---|---|
| `1` | Non-root & arch | Running UID `1000`, `PID 1` UID `1000`, image arch == `PLATFORM` |
| `1b` | SBOM & licenses | Label `sbom-file`, CycloneDX 1.5 (`transmission-daemon`+`libc`, unique refs), `PSL-LICENSE` |
| `2` | Cold boot volumes | Fresh `/config`, `/downloads`, `/watch` reaches `healthy <= 120s` |
| `3` | `404` XSS (`A05-B10`) | `public_html` absent; `GET /transmission/web/<script>...` returns `404` HTML-escaped |
| `4` | `--healthcheck` | Pure-Rust TCP/`unix:` `session_get`, `<=1` `409` retry, `401` ok only w/o env creds |
| `5` | `TR_SETTING_*`, auth | `session_get` overrides; `TRANSMISSION_RPC_*` (`0` `*_FILE`) `{<40-hex><salt>}` `0o600` |
| `5b` | Errors, mount, `--user` | Bad `TR_SETTING_*`, `EBUSY` `.bak`/dual-corrupt exit `1` (`0` RPC); `--user` ok |
| `5c` | `PUID`/`PGID` guard | Mismatched `PUID`/`PGID` exits `1` naming `--user`; equal (`1000`, `4242`) healthy |
| `6` | Stop & persistence | `docker stop <= 8.0s` (in `10s` grace) exit `0`; `settings.json` persists on restart |
| `7` | Local dry-run selftest | `tr-harness real-torrent --local-selftest` internal net transfer + SHA-256 parity |
| `8` | Seed-on to C++ `4.1.4` | Image seeds multi-file torrent; C++ oracle gets `100%`, SHA-256 ==, `uploadedEver` ok |
| `9` | Image-to-image | Second default image downloads from seeder; files UID `1000`; SHA-256 ==; stop exit `0` |
| `VPN` | `compose.vpn.yaml` | `rusty-vpn-sidecar`, `cap_drop:[ALL]`, `read_only`, `no-new-privileges`, `Dumpable: 0` |

- **Step 5 password hashing parity**: `TRANSMISSION_RPC_USERNAME`/`TRANSMISSION_RPC_PASSWORD` (no `*_FILE` suffix env
  vars exist) pre-salts **`{<40-hex><salt>}`** (`8`-char salt on new writes, variable salt accepted on verify per
  `up:libtransmission/crypto-utils.cc:46-99`, `tests/libtransmission/crypto-test.cc:174-175`,
  `port:crates/libtransmission/src/crypto_utils.rs:666-682`) into `0o600` `settings.json`.

---

## 3. Linux User/Net Namespace Zero-Leak Audit (`privacy-netns`)

`tr-harness privacy-netns` (`crates/tr-harness/src/{privacy_netns,netns_pcap,netns_pcap_tests}.rs`) executes during
`W7-C1` (`T2`) on Linux (`#[cfg(target_os = "linux")]`) via dev-only `nix 0.31.3` (`sched,mount,net,socket`): ONE
unprivileged `CLONE_NEWUSER` (**0 host `CAP_NET_ADMIN`**, **0 inline shell**; daemon `cap_drop: [ALL]` unchanged)
owning **two** `CLONE_NEWNET` namespaces (`netns-stub` and `netns-daemon`). Frame decoding and `V1..V8` matchers are
unit-tested cross-platform in `netns_pcap_tests.rs`.

- **Two-Netns Fixture Topology (`network_namespaces(7)`/`packet(7)` boundary)**:
  - **`netns-stub`**: Holds `lo` (`127.0.0.1/8`, `::1/128`), `veth-s` (`10.200.0.1/24`, `fd00:200::1/64`) moved out of
    `netns-daemon` via pure-Rust `AF_NETLINK` (`NETLINK_ROUTE` `RTM_NEWLINK` `IFLA_NET_NS_FD`), plus stub DNS responder
    (`10.200.0.1:53` UDP+TCP returning `A`+`AAAA`), stub SOCKS5h/HTTP CONNECT proxy (`10.200.0.1:1080`), and stub
    tracker/webseed (`10.200.0.1:8080`).
  - **`netns-daemon`**: Paired `CLONE_NEWNS` (bind-mounted temp `/etc/resolv.conf` `nameserver 10.200.0.1`,
    `options timeout:1 attempts:1`), `lo`, `veth-d` (`10.200.0.2/24`, `fd00:200::2/64`) + default IPv4/IPv6 routes via
    `10.200.0.1` / `fd00:200::1` (`RTM_NEWLINK`/`RTM_NEWADDR`/`RTM_NEWROUTE`), fixture `transmission-daemon`, and
    `netns_pcap.rs` `AF_PACKET` (`ETH_P_ALL`) observer bound to `veth-d`'s interface index via
    `nix::ifaddrs::getifaddrs()` `LinkAddr`.
  - **No `RT_TABLE_LOCAL` `lo` Hairpinning**: Separating `veth-s` (`10.200.0.1`) into `netns-stub` removes
    `10.200.0.1`/`fd00:200::1` from `netns-daemon`'s `RT_TABLE_LOCAL`, forcing all DNS/proxy/tracker packets onto
    `veth-d <-> veth-s` as real captured frames and ensuring `V7` `RTM_DELROUTE`/link-down on `veth-d` fails closed
    with zero `lo` fallback.
  - **Sidecar boundary (`rusty-vpn-sidecar` untouched)**: `netns_pcap` independently observes **both DNS resolver
    traffic (`:53`) AND proxy traffic (`:1080`)** across `UpstreamCompat` vs `VpnStrict`. Daemon dial/proxy policy
    (`DnsProcPool(2)` `ToSocketAddrs` family filter; `socks5h://`/`http(s)://` target resolution delegation) complements
    the untouched `rusty-vpn-sidecar` netns/firewall, which owns OS DNS egress and the route kill-switch.
  - **Mandatory Positive-Control Preflight**: Before accepting ANY zero-packet silence assertion, the harness MUST
    observe real decoded frames on `veth-d` for DNS `:53`, proxy `:1080`, and `UpstreamCompat` control probes
    (LPD/SSDP/DHT/IPv6); `0` observed control frames fails immediately with exit `1`.

| Vec | Probe / Control | `UpstreamCompat` (Control) | `VpnStrict` (Zero-Leak) | Exit |
|---|---|---|---|---:|
| `V1` | LPD (`BEP 14`) | `239.192.152.143:6771` emitted | `0` multicast LPD packets | `10` |
| `V2` | UPnP SSDP (`F-25`) | SSDP ok; spoofed `controlURL` blocked | `0` SSDP `1900`; spoof blocked | `11` |
| `V3` | NAT-PMP route | Rejects `tun*`/`wg*`/`ppp*`/CGNAT | `0` UDP/5351; route guard ok | `12` |
| `V4` | DHT & `BEP 27` | DHT ok; `0` private `DhtPort`/metadata | `0` DHT KRPC & `0` private leak | `13` |
| `V5` | Proxy/SSRF (`F-1`/`F-26`) | `ip-cache`+LAN ok; `socks4/5` fail | `ip-cache`/`port_test` `0`; `--allow` | `14` |
| `V6` | `DnsProcPool` & `:53` | `ToSocketAddrs` A/AAAA; proxy no `:53` | `V4Only` AAAA+v6 (`v6=""`), `0` `:53` | `15` |
| `V7` | Binds, auth & route loss | Bad bind err; `RTM_DELROUTE` ok | `""` v6 off; fail-closed route loss | `16` |
| `V8` | OS / FS / hooks | `Dumpable: 0`, `0o600`, `env_clear` | `O_NOFOLLOW`, `S_ISREG` `st_nlink<=1` | `17` |

- **Vector coverage notes**: `V5` verifies `--allow-private-fetch` / `--allow-any-fetch-target` (`F-26`) and
  fail-closed `socks4/4a/5` (`F-1`); `V6` probes both `DnsProcPool` AAAA and literal IPv6 dials; `V7` covers scoped
  binds/unauth `0.0.0.0` rejection AND **tunnel / route-loss** (`RTM_DELROUTE` deletes default routes / sets `veth-d`
  down while active transfers/announces run, proving fail-closed zero fallback dials, zero unproxied DNS/IPv6/multicast
  leak, and clean `<=8.0s` shutdown); `V8` enforces `Dumpable: 0`, `0o600` secret `settings.json`, `rpc_socket_mode`
  `0o750` default (`unix:` `<108B`/`CLOEXEC`), `VpnStrict` `O_NOFOLLOW` on dirs & files + regular-file `S_ISREG`
  `st_nlink <= 1` (nested dirs `st_nlink >= 2` accepted), watchdir symlink skip, and `/config` escape `PathEscape` on
  `AddSource::Path`, `torrent_add.download_dir`, and `session_set.{download_dir, incomplete_dir}`.
- **Exit codes**: `0` (all `V1..V8` pass across both profiles), `10..=17` (exact failing vector `V1..=V8`), `1`
  (namespace/setup or positive-control preflight failure).
