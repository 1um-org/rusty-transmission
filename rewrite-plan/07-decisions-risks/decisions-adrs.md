# Architectural Decision Records (`ADR-01..ADR-16`)

**SSOT** for all `16` architectural decisions governing the pure-Rust `transmission-daemon 4.1.4` rewrite
(`upstream/` @ `a6d907d9e`, `port:` @ `ab9000611`). For executive tables, risks, glossary, and dissent logs, see
[07-decisions-risks.md](../07-decisions-risks.md).

---

### ADR-01: Crate Topology

- **Options:** `1` crate (`daemon` only); `2` product (`tr-codec` + `daemon`); `13` micro-crates; `5+1` workspace.
- **Choice:** `5+1` topology: `tr-codec`, `tr-engine`, `transmission-daemon`, `xtask`, `tr-harness`, plus excluded
  `tr-fuzz` (`258` `.rs`, `44,940`L).
- **Rationale:** Every crate satisfies `>=2` callers or a safety/test boundary: `tr-codec` (`4` callers, `0` I/O),
  `tr-engine` (`2` callers, actor/state), `xtask` (`serde_json`-only, provisional `<1s` at `W0-C1`), `tr-harness` (QA),
  `tr-fuzz` (excluded `ed=2021` isolating C++ `libfuzzer-sys`). Rejects `1`/`2`-crate coupling and `13`-crate drift.
  See [02-architecture.md](../02-architecture.md).

### ADR-02: Engine Module DAG

- **Options:** Flat modules; `13`-mod DAG with `peer -> discovery::blocklist` forward exception; strict `13`-mod DAG.
- **Choice:** `13`-mod `ENGINE_RULES` DAG (`error`, `log`, `seams`, `stats`, `spawner`, `disk`, `net`, `bandwidth`,
  `torrent`, `discovery`, `peer`, `view`, `session`) with `#[doc(hidden)] pub mod <name>;` in
  `tr-engine/src/lib.rs` and `transmission-daemon/src/lib.rs`.
- **Rationale:** Placing `discovery` (`#10`) before `peer` (`#11`) removes the forward exception; `#[doc(hidden)]`
  exports eliminate intermediate `dead_code` without `allow(dead_code)` or stubs. `peer::utp` imports `seams,net`
  only; `super::super::` is banned. See [02-architecture.md](../02-architecture.md).

### ADR-03: Concrete EngineSeams & Clone Newtypes

- **Options:** `Arc<dyn Trait>` (`FsSeam`); `EngineSeams<C, U, H>` generics + `VerifyMode::TestScripted`; 0-generic
  value/enum `EngineSeams` + `Clone` newtypes.
- **Choice:** Zero-generic `EngineSeams` (`ClockMode`, `RngMode`, `EnvMode`, `HookMode`, `UdpMode`), single `LogRing`
  (`log::Log`), single-owner `ConfigLock(OwnedFd)` lifecycle (`recover_settings_backup` + `write_settings_atomic`,
  `EBUSY` `0o600` `.bak` + `dirfd` `fsync`, locked pre-default/pre-RPC restore, fail-closed `ConfigCorrupt` superseding
  `K-85`; [concurrency-storage.md](../02-architecture/concurrency-storage.md) §5.2), and `Arc` confined inside `Clone`
  newtypes (`LogRing`, `ManualClock`, `HookRecorder`, `SharedFd`, `SharedTlsConfig`,
  `SharedGate(Arc<Mutex<GateState>>)`) across `4` `tr-engine` + `rpc/gate.rs` (`5` files).
- **Rationale:** Drops `<2`-caller traits and viral generics while keeping parallel tests (real SHA-1 in `/tmp`
  `ConfinedDir`) and preventing direct `Arc` imports elsewhere. See
  [seams-errors-logs.md](../02-architecture/seams-errors-logs.md).

### ADR-04: Tokio Current-Thread Actor & Spawner

- **Options:** `rt-multi-thread` + `Arc<Mutex<_>>`; `std::thread` + `mio`; `current_thread` actor + `spawner.rs`.
- **Choice:** Single-owner `tokio` `current_thread` `SessionActor` + `spawner.rs` as sole `spawn`/`JoinSet`/
  `DiskPool(3)`/`DnsProcPool(2)` `spawn_blocking` site (`<=6` threads), `4` no-await rules, `env_clear()` + `execvp`
  hooks; `Engine::close(deadline)` drains `DiskPool(3)`, evicts `OpenFiles` LRU, and drops queued `DnsProcPool(2)`; the
  sync owner (`DaemonApp::run`, `tr-harness`, or `shutdown_barrier.rs` sync `#[test]`) runs `<=8.0s`
  `runtime.shutdown_timeout(remaining)` outside `block_on` (single-owner `ConfigLock` lifecycle:
  [concurrency-storage.md](../02-architecture/concurrency-storage.md) §5.2).
- **Rationale:** Prevents `port` `RefCell`/raw-pointer races, avoids disk/DNS/hook HoL blocking (per-child
  `Child::wait()` in `DnsProcPool(2)`, zero `SIGCHLD` stealing), and guarantees `10s` `stop_grace_period` exit even
  under stalled DNS. See [concurrency-storage.md](../02-architecture/concurrency-storage.md).

### ADR-05: Pure-Rust TLS & CA Store

- **Options:** OpenSSL (`-sys`); `aws-lc-rs`; `ring`; `rustls` + `tokio-rustls` + `rustls-graviola` +
  `rustls-pki-types`.
- **Choice:** `rustls 0.23.46` + `tokio-rustls 0.26.6` + `rustls-graviola 0.4.0` + `TlsCpuFloor` CPU probe;
  `rustls-pki-types` `std` `pem::PemObject` reading `CURL_CA_BUNDLE` else `/etc/ssl/certs/ca-certificates.crt` failing
  closed (`0` `webpki-roots`, `0` `rustls-pemfile`).
- **Rationale:** Zero C/C++/`-sys` build deps, no `SIGILL` on old CPUs, removes `TR_CURL_*` verification bypasses.
  `ring 0.17.14` fallback is permitted only via explicit W0 ADR waiver (`Q-02`), which amends the 0-C audit gate only
  if triggered at W0 `tls-floor`. See [04-dependencies.md](../04-dependencies.md).

### ADR-06: Linux Syscalls via Nix & FileExt

- **Options:** Raw `libc`; `rustix 1.1.6`; `nix 0.31.3` + `std::os::unix::fs::FileExt`.
- **Choice:** `nix 0.31.3` (`fs,dir,inotify,process,quota,socket,net,user`; `tr-harness` uses ONLY `["socket","net"]`
  for `getifaddrs`/`if_nametoindex`/`AF_PACKET`; `0` kernel namespace/bind-mount syscalls) + `memoffset 0.9.1`, plus
  `FileExt::{read_at,write_at}` dropping `nix/uio`; `openat`, `F_OFD_SETLK`, `quotactl`, `Ipv6V6Only`,
  `prctl(PR_SET_DUMPABLE,0)`.
- **Rationale:** `rustix` lacks `F_OFD_SETLK` and `quotactl`; `nix/net` adds `Ipv6V6Only` + `AF_PACKET` (`0` extra
  crates beyond `memoffset`), and `FileExt` avoids `nix/uio`. Linux calls gate on `#[cfg(target_os = "linux")]`. See
  [04-dependencies.md](../04-dependencies.md).

### ADR-07: Gzip via Miniz Oxide

- **Options:** `libdeflate` C FFI; `flate2 1.1.11`; `miniz_oxide 0.9.1` + `adler2` + in-tree `gzip.rs`.
- **Choice:** `miniz_oxide 0.9.1` (`with-alloc`, `simd` OFF) + `adler2 2.0.1` + `#![forbid(unsafe_code)]` `gzip.rs`
  (incl. CRC-32 IEEE) with `256 MiB` blocklist / `64 MiB` HTTP caps; drops `flate2` (`F-18`).
- **Rationale:** `flate2` forces `miniz_oxide/simd` + `crc32fast` (`26` SIMD `unsafe`) plus `4` live `unsafe` blocks
  (`F-18`). Direct `miniz_oxide` is 100% safe Rust. See [04-dependencies.md](../04-dependencies.md).

### ADR-08: Crypto Primitives & DH

- **Options:** `wide-integer` `powm` (`D-177`); hand-rolled SHA/DH; `crypto-bigint 0.6.1`; `0.7.11` + audited crates.
- **Choice:** `crypto-bigint 0.7.11` (`ConstMontyForm` `U768`), `sha1 0.11.0`, `sha2 0.11.2`, `subtle 2.6.1` (`ct_eq`
  `A12-B8`/`F-2`), `base64 0.23.1` (`simd-unsafe` OFF; needed for Basic Auth, `Proxy-Authorization`, and `torrent_add`
  `metainfo` decoding, replacing `libb64/`), in-tree RC4 + `xoshiro256**`.
- **Rationale:** Fixes `port` `D-177` 5-7x soak CPU bottleneck in constant time and closes `A12-B8` timing leak, with
  safe in-tree SHA fallback if W0 `unsafe` cap is exceeded. See [04-dependencies.md](../04-dependencies.md).

### ADR-09: In-Tree Sync Parsers

- **Options:** `chrono`/`jiff`, `url`, `publicsuffix`, `quick-xml`, `rc4`, `ipnet`; in-tree `tr-codec` parsers.
- **Choice:** In-tree `#![forbid(unsafe_code)]` `tr-codec`: `tzif`+`tzif_posix` (`3` upstream TZ sites),
  `web-utils.cc:200-215` `ValidChars` `url` + `tracker_log_name`, `psl` + `PSL-LICENSE`, `wildmat` `ABORT`, `~40`L
  `std` `IpCidr` (replacing `ipnet`), `upnp_xml`, `bencode`.
- **Rationale:** Rejects `chrono` (`RUSTSEC-2026-0543`), `jiff` (uncached+`unsafe`), `url` (`19` `icu_*`),
  `quick-xml` (`RUSTSEC-2026-0194/0195`), `publicsuffix`, `rc4`, and `ipnet`. See
  [upstream-replacements.md](../04-dependencies/upstream-replacements.md).

### ADR-10: Profiles & Sidecar Mode

- **Options:** `VpnStrict` default (`claude-codex`); `UpstreamCompat` drop-in default + opt-in `VpnStrict`.
- **Choice:** `UpstreamCompat` default (`compose.yaml`, `DIFF-01..DIFF-77`); opt-in `VpnStrict` + standalone
  `compose.vpn.yaml` (`network_mode: "container:${VPN_SIDECAR_CONTAINER:-rusty-vpn-sidecar}"`, untouched). Fail-closed
  `socks5h`/`http(s)`, `UpstreamCompat` UDP trackers unaffected by `proxy_url` vs `VpnStrict` off, UPnP IP check,
  NAT-PMP route guard, `BEP 27` (fixing `peer-msgs.cc:1388-1391` unparsed drop), `4+4` CLI/env overrides (`F-25`/
  `F-26`): `--allow-any-fetch-target` disables target-IP and self-RPC filters ONLY (preserving `10`-hop cap,
  `Cookie`/`Auth` strip, no `Referer`, and `https->http` downgrade guard).
- **Rationale:** Preserves `port` drop-in parity while providing opt-in zero-leak sidecar isolation and explicit
  SSRF/redirect restore controls. See [privacy-hardening.md](../02-architecture/privacy-hardening.md).

### ADR-11: Family-Filtered ToSocketAddrs DNS

- **Options:** Unfiltered `ToSocketAddrs`; `hickory-resolver`; `235`L custom RFC 1035; family-filtered `ToSocketAddrs`.
- **Choice:** `DnsProcPool(2)` runs `std::net::ToSocketAddrs` (`~95`L) controlling connect-time dials (`V4Only` when
  `bind_address_ipv6=""` + SSRF), delegating target DNS to proxy on `socks5h://`/`http(s)://`, while untouched
  `rusty-vpn-sidecar` netns/firewall owns OS DNS egress and route kill-switch.
- **Rationale:** Replaces the `235`L custom RFC 1035 resolver (`KISS`), drops `hickory` bloat, skips DNS under
  remote proxies, and prevents `AAAA` selection when IPv6 is off (`netns_pcap` observes both DNS UDP/TCP 53 and proxy
  traffic). See [privacy-hardening.md](../02-architecture/privacy-hardening.md).

### ADR-12: Clippy Bans & Xtask Gates

- **Options:** Ad-hoc scripts + `#[allow(dead_code)]`; `xtask` (`7` cmds) + `clippy.toml` + `12` check rules.
- **Choice:** `7` `xtask` subcommands (`check`, `check-dag`, `audit`, `tls-floor`, `sbom`, `image`, `tier`),
  `clippy.toml` `disallowed-*`, `12` `xtask check` rules (`F-5`/`F-19`/`F-20`, adding `engine-boundary` + raw-text
  `no-stubs`), `0` first-party `build.rs`, `0` optional features; `tier t0 --card <ID>` fails on `0` tests executed
  (provisional `T0` `<5s` / `xtask` `<1s` at `W0-C1`), backed by `13` modules (`xtask/src/rules_lines.rs` + `12`
  other `xtask`/`tr-harness` files) carrying inline `#[cfg(test)] mod tests` (`<=225`L). `xtask audit` checks direct-dep
  allowlist + no-`rt-multi-thread` at `W0-B4`, then from `W0-C1+` runs full offline `cargo-deny`, `vendor/` audit, and
  `cargo metadata --filter-platform` (`x86_64`/`aarch64-unknown-linux-gnu`: `0` Linux `-sys`/`windows-sys`, separate
  `Cargo.lock` `tokio` `windows-sys` inventory), staging `tools/advisory-db`
  (`233155b4025b854c68a4b199c0e32d7fd53291a2`, `2026-11-17`) into throwaway git repo `advisory-db-3157b0e258782691`
  (`port:scripts/ci-inner.sh:82-96`). `xtask check-dag --through-card <ID>` runs in both `T0` (`W0..W8-B4` progressive
  prefix, `W8-C1+` `1:1`) and `T1` (`W0` manifest + `W0..W8-B4` + `W8-C1+` `1:1`).
- **Rationale:** Mechanically enforces zero-`unsafe`, zero-singleton, `<=300`L `.rs`/`<=300`L`<=120`c `.md`, DAG
  layering, and offline `cargo-deny` caps on every commit. See
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md).

### ADR-13: Pure-Rust Daemon Ops

- **Options:** Keep `.sh`/`jq`/`utils/` + `rust-toolchain.toml` + `*_FILE`; pure-Rust daemon ops.
- **Choice:** `transmission-daemon {entrypoint,--healthcheck}` + `xtask {sbom,image}` (piped runtime `dpkg-query`, `0`
  `.sh`/`jq`/`utils/`), `PUID`/`PGID` exit `1`, `10`-key init, pre-salted `{<40-hex><salt>}` before write, `0o600`
  start+secret rewrite, `ConfigLock` (ONE `recover_settings_backup` caller/process: `entrypoint.rs` pre-`execvp`,
  `run.rs` in daemon; `config_load.rs`/`session/init.rs` do not call it; `write_settings_atomic`, `EBUSY` `0o600`
  `.bak` + `dirfd` `fsync`, fail-closed `ConfigCorrupt` on dual-corrupt superseding `K-85`, `DIFF-77`), no
  `rust-toolchain.toml`, no `*_FILE`.
- **Rationale:** Eliminates shell/`jq` surface while honoring `port:docker/daemon/` (`0o600`, bind mounts, `401` probe)
  and preventing macOS offline toolchain errors. See [image-rpc-contract.md](../03-current-port/image-rpc-contract.md).

### ADR-14: Hyper HTTP/1.1 & RPC

- **Options:** `reqwest` + `axum`/`tower`; hand-rolled HTTP; `hyper` + `hyper-util` `http1`.
- **Choice:** `hyper 1.12.0` + `hyper-util 0.1.21` `http1`, `unix:` (`<108B`, `CLOEXEC`, `rpc_socket_mode` `0o750`,
  `A05-B12`), 5-stage gate, `301` `{url}web/`, `404` HTML-escaped (`A05-B10`), no hash log (`A05-B11`), IPv4-mapped ACL,
  `4096` LRU, `24` methods, `view` attempt-3 sync snapshot always `200`, `hyper` `7`-method/`12`-field parity in
  `tr-harness`.
- **Rationale:** Prevents HTTP/1.1 smuggling, rejects `reqwest`/`axum`/`tower` bloat, and avoids `rusty-shared` linkage
  breaks. See [rpc-daemon.md](../02-architecture/rpc-daemon.md).

### ADR-15: UdpMode Relay Soak & Parity

- **Options:** `tc netem` (`CAP_NET_ADMIN`); `UdpMode::Relay` soak + `Kernel` UDP `swarm`; drop paused-load status `0`
  or `dht.dat` guard.
- **Choice:** `UdpMode::Relay` `24h` soak (`W9-C1` `T3`) vs `Kernel` UDP `swarm` (`W7-C1` `T2`); `58` suites,
  `difftest`, dual-profile `rpc-diff` (`normalise.json` masks `12`-char peer-ID tails keeping `-TR4140-`; `allowlist`
  `also` `F-3` + reviewed commits `F-16`), `disk-compat` `--entrypoint /usr/local/bin/transmission-daemon` (`F-17`),
  status `0` paused-load parity (`torrent.cc:1031-1043`, `F-4`), `dht.dat` `>=40` save guard, binding `bench`
  thresholds against C++ `4.1.4` + `port@ab9000611` (`rusty-transmission/port:ab9000611`, `Q-09`), and `tier t3`
  `>=1M` libFuzzer verification.
- **Rationale:** Runs deterministic unprivileged soak while proving kernel UDP, dual-profile RPC, paused-load parity,
  `dht.dat` integrity, and numeric `4.1.4` + `port@ab9000611` parity. See [06-verification.md](../06-verification.md).

### ADR-16: Plan DAG & Supply Chain

- **Options:** `82`-file `16`-wave plan (`claude`) or `08-audit/` (`claude-codex`); `43` `.md` + `task-dag.json`.
- **Choice:** `43` `.md` + `task-dag.json`, `10` waves (`W0..W9`), `65` stubless Phase A->B->C cards (`9A+45B+11C`;
  `258` `.rs` / `44,940`L): `W0-A1` sets `[workspace] exclude = ["fuzz"]` in root `Cargo.toml`, `W2-A1` holds full
  `tr-engine` deps, `W2-B4` (`torrent/{state,lifecycle,queue,verify}`) depends on `W2-B1` (`disk/{inout,open_files}`),
  `W7` includes `privacy_stubs.rs` (`175`L), `W8` builds `fuzz/` `13` targets + `tr-harness/{soak,bench,real_torrent}`
  + `W8-C1` compile/smoke, and `W9` `W9-C1` is validation-only `0`-edit `tier t3` (`13`x`>=1M` libFuzzer, `24h`
  `soak`, dual `4.1.4`/`port@ab9000611` `bench` per `Q-09` + manual Sintel); acyclic Phase B sub-layers (`0`
  `scaffolds`), `31`-file non-Rust manifest, `tools/advisory-db/` offline `cargo-deny`, `fuzz/` (`ed=2021`).
- **Rationale:** Eliminates cross-file duplication, guarantees conflict-free parallel Phase-B work aligned to
  `ENGINE_RULES`, and enforces offline supply-chain checks. See [05-waves.md](../05-waves.md) and
  [supply-chain.md](../04-dependencies/supply-chain.md).
