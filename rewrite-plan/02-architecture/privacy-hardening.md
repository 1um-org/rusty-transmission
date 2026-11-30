# Privacy Profiles & Zero-Leak Hardening (SSOT)

Single source of truth for the dual `PrivacyProfile` contract, external `rusty-vpn-sidecar` boundary, `12`-row
hardening matrix, and canonical `4` new CLI flags / `4` new env vars. For `DIFF-01..DIFF-77`, see
[../03-current-port/deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md).

## 1. Dual-Profile Contract & External Sidecar Boundary

- **Sidecar Boundary (`rusty-vpn-sidecar`)**: **`rusty-vpn-sidecar` is external, out of scope, and NEVER touched or
  modified.** `transmission-daemon` never runs with `CAP_NET_ADMIN`, never touches `iptables`/`nftables`, and never
  configures VPN tunnel interfaces. The external, untouched `rusty-vpn-sidecar` netns + `/etc/resolv.conf` + sidecar
  egress firewall enforce OS DNS wire transport and the VPN route kill-switch (`privacy-netns` observes resolver
  port-53 and proxy traffic independently).
- **`UpstreamCompat` (Shipped Default)**: Drop-in default for `docker/daemon/compose.yaml` (`port` parity: `init: true`,
  `127.0.0.1:9091:9091`, inherits `USER 1000:1000` with no `user:` field) while retaining mandatory memory/process/SSRF
  safety fixes (`DIFF-01..DIFF-56, DIFF-77`).
- **`VpnStrict` (Opt-In Zero-Leak)**: Enabled via `--privacy-profile vpn-strict` or `TR_PRIVACY_PROFILE=vpn-strict` and
  paired with standalone `docker/daemon/compose.vpn.yaml` (`DIFF-57..DIFF-76`):
  - `network_mode: "container:${VPN_SIDECAR_CONTAINER:-rusty-vpn-sidecar}"`
  - Zero `ports:` declarations (all ingress/egress traverses the sidecar netns)
  - `cap_drop: [ALL]`, `read_only: true`, `no-new-privileges: true`, `/tmp` `tmpfs`

## 2. Complete `UpstreamCompat` vs `VpnStrict` Hardening Matrix

| # | Vector | `UpstreamCompat` (Default) | `VpnStrict` (Opt-In) |
|---:|---|---|---|
| 1 | Compose & sidecar | `compose.yaml` (`127.0.0.1:9091`, `init`) | `compose.vpn.yaml` (`cap_drop`, `0` ports) |
| 2 | `ip-cache`, `port_test` | Enabled (`ip4`/`ip6`, `portcheck`) | **Blocked** (`PrivacyBlocked`, `0` packets) |
| 3 | Discovery & locks | `dht`/`lpd`/`portmap`/`cookies` on | All `false`; `blocklist_url=""`; `session_set` locks |
| 4 | Tracker IP params | `&ipv4=`/`&ipv6=` sent when global | **Omitted** (`0` cross-stack leaks) |
| 5 | BEP 27 (Private) | **Fixed**: `DhtPort`/`ut_metadata` off | **Fixed** (+ PEX/LPD/DHT suppressed) |
| 6 | Binds & IPv6 | `IPV6_V6ONLY=1`; `""` keeps upstream | v6 `""` **off**; v4 `""` route/`tun0`; fail closed |
| 7 | DNS, Dial, Proxy | `ToSocketAddrs`; UDP ignores `proxy_url` | `V4Only` DNS+dial/drop v6; **UDP off w/ proxy** |
| 8 | NAT-PMP/UPnP/LPD | On (`controlURL` IP + route guards) | Off by default; explicit bind + same guards |
| 9 | RPC bind & auth | `"0.0.0.0"` (`10`-key); `4096`-IP LRU | Seeds `"127.0.0.1"`; refuses unauth `"0.0.0.0"` |
| 10 | Fetch & redirects | `--allow-private-fetch=true`; `10` hops | `--allow-private-fetch=false`; blocks LAN/CGNAT |
| 11 | Hooks & hook root | `env_clear()` + `execvp` (no `/bin/sh`) | Off unless `--allow-scripts` + hook root |
| 12 | Storage & watchdir | Symlinks & `nlink>1` ok | `O_NOFOLLOW`; `S_ISREG` `nlink<=1` (files); `StorageRoots` |

## 3. Canonical Table of `4` New CLI Flags & `4` New Env Vars (SSOT)

| Flag / Env Var | `UpstreamCompat` | `VpnStrict` | Effect & Scope |
|---|---|---|---|
| `--privacy-profile` / `TR_PRIVACY_PROFILE` | `upstream-compat` | `vpn-strict` | Selects `PrivacyProfile` (CLI > env) |
| `--allow-private-fetch` | `true` (LAN ok) | `false` (LAN off) | Toggles RFC1918/loopback/ULA/CGNAT fetch & 3xx hops |
| `--allow-any-fetch-target` | `false` | `false` | Disables target-IP & self-RPC filters ONLY |
| `--allow-scripts` | `true` | `false` | Enables hooks in `VpnStrict` w/ `TR_TORRENT_HOOK_ROOT` |
| `TR_ALLOWED_REDIRECT_ORIGINS` | `""` | `""` | Comma-separated origins for downgrade/private 3xx |
| `TR_TORRENT_HOOK_ROOT` | `""` (unrestricted) | *(req w/ flag)* | Canonical directory prefix enforced on hook scripts |
| `TR_ALLOWED_FILE_ROOTS` | `""` | `""` | Extra colon-separated roots for path ops |

- **`--privacy-profile` / `TR_PRIVACY_PROFILE`**: One flag/env pair covering both enum variants (`UpstreamCompat` vs
  `VpnStrict`); together with the `3` remaining flags and `3` remaining env vars, this adds `4` CLI flags and `4` env
  vars beyond upstream/container defaults.
- **`--allow-private-fetch` vs `--allow-any-fetch-target`**: `--allow-private-fetch` (`DIFF-57`) toggles ONLY RFC1918,
  loopback, ULA, and CGNAT targets across fetches and `10`-hop redirects while keeping `self-RPC` (`127.0.0.1`/`[::1]`
  + `rpc_port`), `169.254/16`, `fe80::/10`, and multicast blocked. `--allow-any-fetch-target` disables **target-IP and
  self-RPC filters ONLY**, while **retaining** the `10`-hop redirect cap, `Cookie`/`Authorization` strip on `3xx`, no
  `Referer`, and the `https->http` downgrade guard (unless `TR_ALLOWED_REDIRECT_ORIGINS` allows the target origin).

## 4. Vector Implementation Details (`#1..#12`)

- **Compose & Sidecar (`#1`)**: `UpstreamCompat` uses `docker/daemon/compose.yaml` (`init: true`, `127.0.0.1:9091:9091`,
  `USER 1000:1000`). `VpnStrict` pairs with standalone `docker/daemon/compose.vpn.yaml`
  (`network_mode: "container:${VPN_SIDECAR_CONTAINER:-rusty-vpn-sidecar}"`, zero `ports:`, `cap_drop: [ALL]`,
  `read_only: true`, `no-new-privileges: true`, `/tmp` tmpfs).
- **Probes, Discovery & Params (`#2..#4`)**: `UpstreamCompat` retains `net/ip_cache.rs`
  (`ip4`/`ip6.transmissionbt.com`), `port_test` (`portcheck.transmissionbt.com`), discovery defaults, and
  `&ipv4=`/`&ipv6=` params. `VpnStrict` rejects `ip-cache` and `port_test` with `EngineError::PrivacyBlocked` (`0`
  packets), defaults `dht`/`lpd`/`portmap` and `cookies.txt` to off (enabling requires explicit bind), forces
  `blocklist_url = ""`, omits `&ipv4=`/`&ipv6=`, locks `blocklist_url`, discovery toggles, and script settings in
  `session_set` (`DIFF-72`, `DIFF-73`, `DIFF-75/76`), and confines `session_set.{download_dir, incomplete_dir}`
  (`DIFF-60..63`).
- **BEP 27 Private Torrents (`#5`)**: Fixed in **both** profiles (`DIFF-24`, `DIFF-25`): `private = 1` suppresses
  `DhtPort` send/recv, rejects and drops `ut_metadata` LTEP messages **without parsing** (fixing
  `upstream/libtransmission/peer-msgs.cc:1388-1391`, which warned and fell through to parse), and suppresses `ut_pex`,
  LPD, and DHT announces/lookups.
- **Scoped Binds & IPv6 (`#6`)**: Both profiles enforce `IPV6_V6ONLY = 1` (`nix::sys::socket::sockopt::Ipv6V6Only`)
  and fail closed on invalid or unavailable explicit peer bind addresses (`0` silent `0.0.0.0`/`::` fallback,
  `DIFF-51`; `DIFF-08`/`48` cover RPC bind). Empty `bind_address_ipv6 = ""` preserves upstream selection in
  `UpstreamCompat` and **disables IPv6** in `VpnStrict` (dropping `peers6`, `added6`, `nodes6`, and literal `[ipv6]`
  URLs); empty `bind_address_ipv4 = ""` preserves v4 route/interface selection inside the sidecar netns across `tun0`
  reconnects.
- **DNS, Proxy & UDP Trackers (`#7`)**: `DnsProcPool(2)` runs `std::net::ToSocketAddrs` family filtering with zero
  internal DNS cache (`DIFF-54`), and all direct `SocketAddr` connect gates (`net/{bind,http_client}.rs`, `peer/io.rs`,
  `discovery/dht.rs`) enforce `!ipv6_enabled && addr.is_ipv6()` rejection (**connect-time dial targets** `V4Only`
  enforcing `DIFF-65` when `ipv6_enabled=false`, plus SSRF IP filtering), NOT OS resolver wire transport (which is
  enforced by the external `rusty-vpn-sidecar` netns, `/etc/resolv.conf`, and sidecar egress firewall; `privacy-netns`
  checks port-53 and proxy traffic independently). `net/proxy.rs` accepts only `socks5h://` and `http(s)://` CONNECT,
  skipping `DnsProcPool(2)` (`0` local target DNS) and delegating target IP resolution and enforcement to the proxy
  (fail closed, `0` direct fallback; unsupported `socks4`/`socks4a`/`socks5` settings and `HTTP_PROXY`/`HTTPS_PROXY`/
  `ALL_PROXY` env vars fail closed, `DIFF-52`). `net/http_client.rs` uses `HTTP/1.1` only (`DIFF-53`, no HTTP/2 or
  HTTP/3). Per `upstream/libtransmission/web.cc:647-653`, `UpstreamCompat` keeps BEP 15 UDP trackers unaffected by
  `proxy_url`, whereas `VpnStrict` disables UDP trackers whenever `proxy_url` is set.
- **NAT-PMP / UPnP / LPD (`#8`)**: In both profiles, `discovery/upnp.rs` requires literal `http://` `controlURL` IP ==
  SSDP responder IP (`upstream/third-party/miniupnp/miniupnpc/src/miniupnpc.c:386-393`), and `discovery/natpmp.rs`
  parses `/proc/net/route` to reject `tun*`, `wg*`, `ppp*`, and CGNAT (`100.64.0.0/10`) gateways. `VpnStrict` leaves
  portmap and LPD off unless enabled with an explicit interface/IP bind plus the same guards.
- **RPC Bind & Outbound Fetch SSRF (`#9..#10`)**: `VpnStrict` `entrypoint` seeds `rpc-bind-address = "127.0.0.1"` when
  unauthenticated/open-ACL and refuses `"0.0.0.0"` at startup unless auth or a non-wildcard IP ACL is enabled.
  `net/{ssrf,http_fetch}.rs` caps redirects at `10` hops, strips `Cookie` and `Authorization` on `3xx`, sends no
  `Referer`, blocks `https->http` downgrade unless allowlisted in `TR_ALLOWED_REDIRECT_ORIGINS`, and enforces target IP
  filters per `--allow-private-fetch` / `--allow-any-fetch-target` (`--allow-any-fetch-target` disables target-IP and
  self-RPC filters ONLY while keeping the `10`-hop cap, header strip, no `Referer`, and downgrade guard).
- **Hooks & Storage Confinement (`#11..#12`)**: Both profiles spawn hooks via `env_clear()` + direct `execvp` (no
  `/bin/sh`, passing `PATH`, `TZ`, and `10` `TR_*` vars only) with optional `TR_TORRENT_HOOK_ROOT`. `VpnStrict`
  disables hooks unless `--allow-scripts` and `TR_TORRENT_HOOK_ROOT` are set and locks script edits in `session_set`.
  `UpstreamCompat` follows symlinks on storage and `watchdir` (`upstream/libtransmission/watchdir.cc:43-48`), allows
  `nlink > 1`, and permits arbitrary torrent file paths (`AddSource::Path`); `VpnStrict` enforces `O_NOFOLLOW` on
  directories and files plus `fstat` `S_ISREG` + `st_nlink <= 1` on opened regular files ONLY (never on directories;
  `disk/confined_fs.rs`), skips symlinks in `watchdir`, and confines (`DIFF-60..63`, `ValidatedRootPath`)
  `AddSource::Path`, `torrent_add.download_dir` across **all** `AddSource` variants (`Metainfo`/`Magnet`/`Url`/`Path`),
  `set_location`, `free_space`, and `session_set.{download_dir, incomplete_dir}` inside immutable startup `StorageRoots`
  (`[download, incomplete, watch]` + `TR_ALLOWED_FILE_ROOTS`, blocking `/config` escapes -> `EngineError::PathEscape`).
