# Risk Register & Open Questions (SSOT)

Canonical risk register (`R-01..R-10`) and open questions with assumed defaults (`Q-01..Q-08`) for
`final-rusty-rewrite`. See [07-decisions-risks.md](../07-decisions-risks.md) and
[provenance-simplifications.md](./provenance-simplifications.md).

---

## 1. Risk Register (`R-01..R-10`)

| ID | Risk Summary | L / I | Mitigation Summary | Gate |
|---|---|---|---|---|
| **R-01** | `graviola` floor / W0 lock | M / H | `tls-floor` + `TlsCpuFloor`; `ring` ADR | `W0-B5/C1`, `T2` |
| **R-02** | W0 crate/unsafe/graph audit | M / M | Linux graph filter, `advisory-db` stage | `W0-B4/C1`, `T1` |
| **R-03** | Parser/uTP/HTTP parity bugs | M / H | `58` suites, `utp_loopback`, `13` fuzzers | `T1`, `W9-C1` |
| **R-04** | `VpnStrict` sidecar/DNS leak | M / H | `ToSocketAddrs` filter, `Ipv6V6Only`, `netns` | `W3/5/7-C1` |
| **R-05** | `openat`/OFD/`EBUSY` mounts | M / M | Linux OFD/quota, `EBUSY` `.bak`, `openat` | `W2-C1`, `W6-C1` |
| **R-06** | `<=8.0s` shutdown overrun | L / H | `DiskPool(3)` drain + `shutdown_timeout` | `W5-C1`, `W9-C1` |
| **R-07** | `arm64` vs `amd64` ABI/QEMU | L / M | `0` raw FFI, native `amd64`+`arm64` `T1..T3` | `T1..T3` |
| **R-08** | `0`-diff `allowlist` drift | L / H | `also` (`F-3`), `F-16` commit, `--inject-diff` | `T1`, `W7-C1` |
| **R-09** | `Relay` vs `Kernel` UDP gap | L / M | `swarm` (`52`) & `utp_loopback` use `Kernel` | `W7-C1`, `W9-C1` |
| **R-10** | `T3` soak/fuzz & `HK-60` | M / L | Isolated `W9-C1`; manual Sintel + `HK-60` | `W9-C1` |

### Mitigation & Gate Details (`R-01..R-10`)

- **R-01 (`graviola` floor):** `graviola` crates are uncached locally; `W0-B5` `xtask tls-floor` locks and vendors
  them and runs `amd64` + `arm64` QEMU at-floor and below-floor tests (`0` `SIGILL`, clean `EngineError::TlsCpuFloor`).
  Fallback to `ring 0.17.14` (`>=0.17.12`) requires an explicit W0 ADR waiver (`Q-02`), which amends the 0-C audit gate
  only if triggered at W0 `tls-floor`. Gate: `W0-B5/C1` (`T2`), [ci-gates.md](../06-verification/ci-gates.md).
- **R-02 (Provisional W0 caps & `xtask audit`):** Caps (`<=65` product external crates, `<=5,500`L `vendor/` `unsafe`)
  are provisional W0-measured targets until `W0-B5` lock (`<=8.5 MiB` bin / `<=95 MiB` image / `66 MiB` steady-state
  RSS w/ `4 MiB` cache vs `64+12+12 MiB` burst ceilings are provisional W7-measured targets); `sha1`/`sha2` switch to
  `force-soft` or safe in-tree SHA (`~140`L each) if exceeded. `xtask audit` enforces direct-dep allowlist + `0`
  `rt-multi-thread` at `W0-B4`, then runs full offline `cargo-deny`, `vendor/` audit, and active Linux release graph
  filtering (`x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` for `0` `-sys`/`windows-sys`, separately
  inventorying `Cargo.lock` target-gated `windows-sys` in `tokio 1.54.1`) from `W0-C1` after `W0-B5`, staging
  `tools/advisory-db` (`233155b4025b854c68a4b199c0e32d7fd53291a2`) into `advisory-db-3157b0e258782691`. Gate:
  `W0-B4/C1`, [supply-chain.md](../04-dependencies/supply-chain.md).
- **R-03 (Parser/uTP/HTTP):** Covers `bencode`, `tzif`, `url`, `upnp_xml`, `mse`, `utp` (`1402`/`1232` MTU, variable
  peer SACK `utp_internal.cpp:1993`), and `hyper` HTTP/1.1. Gated by `W1-C1/C2`, `W4-C1` (`utp_loopback`), `difftest`,
  and `W8` build -> `W9-C1` `13`-target fuzzing (`>=1M` runs each). See
  [bench-fuzz-soak.md](../06-verification/bench-fuzz-soak.md).
- **R-04 (`VpnStrict` & `rusty-vpn-sidecar`):** `rusty-vpn-sidecar` is external and untouched (`compose.vpn.yaml` drops
  `ports:`, sets `cap_drop: [ALL]`). `ToSocketAddrs` family filter (`DnsProcPool(2)`) controls connect-time dials
  (`V4Only`/SSRF); `socks5h://`/`http(s)://` delegates target DNS to the proxy; untouched `rusty-vpn-sidecar` owns OS
  DNS egress and route kill-switch; `nix::sys::socket::sockopt::Ipv6V6Only` prevents dual-stack leaks; and
  `privacy-netns` (`netns_pcap`) independently observes both DNS (UDP/TCP 53) and proxy traffic. Gates: `W3-C1`,
  `W5-C1` (`privacy_profiles`), `W7-C1` (`T2` `privacy-netns` `V1..V8`,
  [swarm-smoke-privacy.md](../06-verification/swarm-smoke-privacy.md)).
- **R-05 (Confined FS & bind mounts):** `nix` `F_OFD_SETLK` and `quotactl` compile under `#[cfg(target_os = "linux")]`
  with macOS stubs; `EBUSY`-safe pinned-inode `.bak` handles bind-mounted `settings.json`; `openat` enforces
  `O_DIRECTORY|O_CLOEXEC` (adding `O_NOFOLLOW` + `nlink<=1` in `VpnStrict`). Gates: `W2-C1` (`disk_cross_open`),
  `W5-C1`, `W6-C1`, and `W7-C1` (`docker-smoke`).
  See [concurrency-storage.md](../02-architecture/concurrency-storage.md).
- **R-06 (`<=8.0s` shutdown):** `Engine::close(deadline)` flushes `4 MiB` `BlockPool`, unmaps portmap (`<=2.0s`), saves
  `dht.dat` (`ready>=40`), drains `DiskPool(3)`, evicts `OpenFiles` LRU, and drops queued `DnsProcPool(2)`, then the
  sync caller runs `runtime.shutdown_timeout(remaining)` (`<=8.0s` inside `10s` `stop_grace_period`) outside `block_on`
  before dropping `ConfigLock` ([concurrency-storage.md](../02-architecture/concurrency-storage.md) §4/§5.2). Gates:
  `W2-C1`, `W5-C1` (sync `#[test]` in `shutdown_barrier.rs`), `W9-C1`.
- **R-07 (`arm64` vs `amd64` & provisional W7 targets):** Avoids `c_char` signedness via `[u8]`/`u8` and
  `#![forbid(unsafe_code)]`; enforces identical native `amd64` and `arm64` `T1..T3` gates (`0` skips) and `CV<=5%` in
  `bench` (provisional W7 targets: `<=1.15x` C++ CPU, `>=0.85x` transfer rate, `12/44/66 MiB` steady-state RSS w/
  `4 MiB` active cache vs `64+12+12 MiB` burst ceilings). See [06-verification.md](../06-verification.md).
- **R-08 (`allowlist.json` drift):** Dual-profile `2,944`-req `rpc-diff` enforces bar `0` plus pointer-scoped `also`
  (`F-3`). Stale entries fail CI, `T1` runs `--inject-diff` (`exit 1`), and new entries require reviewed-commit
  literals (`F-16`, never regenerated by gates). Gates: `T1`, `W7-C1` (`T2`),
  [upstream-differential.md](../06-verification/upstream-differential.md).
- **R-09 (`UdpMode::Relay` fidelity):** `tr-harness soak` runs in-process over `UdpMode::Relay`, whereas `W4-C1`
  `utp_loopback`, `W7-C1` `52`-scen `swarm`, and `docker-smoke` test real `transmission-daemon` binaries over `Kernel`
  UDP sockets.
- **R-10 (`W9-C1` `T3` & `HK-60`):** `24h` `soak`, `13`x`>=1M` `fuzz` (`W8` builds, `W9` validates), and `7`-run `bench`
  run only in validation-only `W9-C1` (`0` edits, `cargo xtask tier t3`); `--local-selftest` is `T2` `docker-smoke` Step
  7 on an isolated Docker network, whereas manual user-only `real-torrent --torrent sintel.torrent` (`129,302,391` B,
  `NEVER` CI) validates live public swarm + `HK-60` UDP tracker backoff checks. See
  [wave-07-09.md](../05-waves/wave-07-09.md).

---

## 2. Open Questions & Assumed Defaults (`Q-01..Q-08`)

`Q-01..Q-08` surface every default and override path, explicitly accounting for `F-26` upstream/image parity defaults.

| ID | Open Question | Assumed Default (Plan) | Override / Alternative |
|---|---|---|---|
| **Q-01** | Default `PrivacyProfile`? | **`UpstreamCompat`** (`port` drop-in) | `--privacy-profile vpn-strict` / env |
| **Q-02** | `W0` TLS fallback? | **`rustls-graviola`** (`0` `-sys`, `asm!`) | `ring 0.17.14` (0-C waiver if W0 fails) |
| **Q-03** | `settings.json` perms? | **`0o600`** start + cred/proxy rewrite | `umask` (`002`) downloads/non-secret |
| **Q-04** | Web UI & `utils/`? | **Omitted** (`404` XSS; `301` `{url}web/`) | Rust `entrypoint`/`--healthcheck` |
| **Q-05** | `--allow-scripts` strict? | **Off** (`session_set` locks; `execvp`) | `--allow-scripts` + hook root env |
| **Q-06** | `rpc_bind_address` def? | **`"0.0.0.0"`** compat / **`"127.0.0.1"`** | `TR_SETTING_RPC_BIND_ADDRESS` |
| **Q-07** | Empty `bind_address_*`? | v4 `""` route; v6 `""` compat / **off** | Explicit IP bind (fail-closed) |
| **Q-08** | `F-26` defaults & fetch? | Compat defaults on; LAN fetch on | `--allow-private-fetch` / `--allow-any-*` |

### Assumed Defaults & Override Details (`Q-01..Q-08`)

- **`Q-01` (Default `PrivacyProfile`):** **`UpstreamCompat`** is the shipped default (`compose.yaml`, drop-in for
  `port`); `VpnStrict` is opt-in via `--privacy-profile vpn-strict` or `TR_PRIVACY_PROFILE=vpn-strict`
  ([privacy-hardening.md](../02-architecture/privacy-hardening.md)).
- **`Q-02` (`W0` TLS Provider Fallback):** **`rustls-graviola`** (pure Rust + `asm!`); switch to `ring 0.17.14` only
  via explicit W0 ADR waiver (which explicitly amends the 0-C audit gate only if `W0-B5` `xtask tls-floor` fails
  target `amd64`/`arm64` CPUs; [04-dependencies.md](../04-dependencies.md)).
- **`Q-03` (`settings.json` Secret Permissions):** **`0o600`** on `entrypoint` start (which sets `0o600` on start and
  writes pre-salted `{<40-hex><salt>}`) and on daemon rewrite when holding RPC credentials or proxy secrets; downloads
  and non-secret saves honor `umask` (`002`) ([image-rpc-contract.md](../03-current-port/image-rpc-contract.md)).
- **`Q-04` (Web UI & `utils/`):** **Omitted** (`404` HTML-escaped on `web/*`, `301` `{url}web/` kept); pure-Rust
  `entrypoint` and `--healthcheck` replace shell scripts and `transmission-remote`.
- **`Q-05` (`--allow-scripts` in `VpnStrict`):** **Off** by default (`session_set` locks script paths); always
  `env_clear()` + direct `execvp` (no `/bin/sh`, while `debian:trixie-slim` keeps `/bin/sh` for `#!/bin/sh` user
  scripts per `F-15` and `TR_TORRENT_HOOK_ROOT` scopes strict mode).
- **`Q-06` (`rpc_bind_address` Default):** **`"0.0.0.0"`** under `UpstreamCompat` (`127.0.0.1:9091` in
  `compose.yaml`); **`"127.0.0.1"`** under `VpnStrict` when unauthenticated/open ACL.
- **`Q-07` (Empty Bind Behavior):** IPv4 `""` preserves upstream route selection; IPv6 `""` preserves upstream in
  `UpstreamCompat` and **disables IPv6** in `VpnStrict`.
- **`Q-08` (`F-26` Defaults & Restore Overrides):** RPC binds `"0.0.0.0"` with both whitelists off; `ip4`/`ip6` probes
  and DHT/LPD/PEX/uTP/portmap default on under `UpstreamCompat`; LAN fetch is allowed (`--allow-private-fetch=true`)
  while `self-RPC`, `169.254/16`, `fe80::/10`, multicast, and `https->http` downgrade guards remain active.
  `--allow-any-fetch-target` disables target-IP and self-RPC filters ONLY (keeping the `10`-hop cap, `Cookie`/`Auth`
  strip, no `Referer`, and `https->http` downgrade guard); `TR_ALLOWED_REDIRECT_ORIGINS` overrides downgrade/private
  redirect origins.
