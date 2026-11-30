# 07. Decisions, Risks & Open Questions

Executive index of architectural decisions (`ADR-01..ADR-16`), risk register (`R-01..R-10`), assumed-default open
questions (`Q-01..Q-09`), clean external/port glossary, and peer governance logs.

## Sub-Document Index

| Sub-Document | SSOT Scope |
|---|---|
| [decisions-adrs.md](07-decisions-risks/decisions-adrs.md) | **SSOT**: `ADR-01..ADR-16` (Options/Choice/Rationale) |
| [provenance-simplifications.md](07-decisions-risks/provenance-simplifications.md) | **SSOT**: 3-branch & KISS |
| [risks-questions.md](07-decisions-risks/risks-questions.md) | **SSOT**: `R-01..R-10` & `Q-01..Q-09` |

## 1. Executive ADR Index (`ADR-01..ADR-16`)

- [ADR-01](07-decisions-risks/decisions-adrs.md#adr-01-crate-topology):
  `5+1` crates, `258` `.rs` / `44,940`L (`>=2` callers or test/safety boundary).
- [ADR-02](07-decisions-risks/decisions-adrs.md#adr-02-engine-module-dag):
  `13`-mod `ENGINE_RULES` DAG (`discovery` < `peer`), `#[doc(hidden)]` exports, `peer::utp` isolated.
- [ADR-03](07-decisions-risks/decisions-adrs.md#adr-03-concrete-engineseams--clone-newtypes):
  0-generic `EngineSeams`, `LogRing`, `ConfigLock` (locked `.bak` restore + fail-closed `ConfigCorrupt`),
  `Arc` newtypes (`4` `tr-engine` + `rpc/gate.rs`, `5` total).
- [ADR-04](07-decisions-risks/decisions-adrs.md#adr-04-tokio-current-thread-actor--spawner):
  `current_thread` actor, sole `spawner`, `DiskPool(3)`/`DnsProcPool(2)`, `<=8s` `shutdown_timeout`.
- [ADR-05](07-decisions-risks/decisions-adrs.md#adr-05-pure-rust-tls--ca-store):
  `rustls-graviola` + `TlsCpuFloor`, `pem::PemObject` CA (`CURL_CA_BUNDLE` / system PEM).
- [ADR-06](07-decisions-risks/decisions-adrs.md#adr-06-linux-syscalls-via-nix--fileext):
  `nix 0.31.3` (`net`/`user`; `tr-harness` `["socket","net"]`, `0` extra `nix` features) + `memoffset` +
  `FileExt::{read_at,write_at}`.
- [ADR-07](07-decisions-risks/decisions-adrs.md#adr-07-gzip-via-miniz-oxide):
  `miniz_oxide` (`simd` off) + `adler2` + `#![forbid(unsafe_code)]` `gzip.rs` (`256M`/`64M` caps).
- [ADR-08](07-decisions-risks/decisions-adrs.md#adr-08-crypto-primitives--dh):
  `crypto-bigint` `U768` (`D-177`), `sha1/2`, `subtle` (`A12-B8`), `base64`, RC4, `xoshiro256**`.
- [ADR-09](07-decisions-risks/decisions-adrs.md#adr-09-in-tree-sync-parsers):
  `tr-codec` parsers: `tzif`, `ValidChars` `url`, `psl`, `wildmat`, `std` `IpCidr`, `upnp_xml`, `bencode`.
- [ADR-10](07-decisions-risks/decisions-adrs.md#adr-10-profiles--sidecar-mode):
  `UpstreamCompat` + `VpnStrict` (`rusty-vpn-sidecar`), fail-closed proxy, UPnP/NAT-PMP, `BEP 27`, `4+4`.
- [ADR-11](07-decisions-risks/decisions-adrs.md#adr-11-family-filtered-tosocketaddrs-dns):
  `ToSocketAddrs` `V4Only` dial filter, proxy DNS bypass, sidecar OS DNS & kill-switch boundary.
- [ADR-12](07-decisions-risks/decisions-adrs.md#adr-12-clippy-bans--xtask-gates):
  `7` `xtask` cmds, `clippy.toml`, `12` rules (`engine-boundary`, raw-text `no-stubs`), non-zero `tier t0` (`13` inline
  `#[cfg(test)]` files), `--filter-platform`, `advisory-db`, `--through-card`.
- [ADR-13](07-decisions-risks/decisions-adrs.md#adr-13-pure-rust-daemon-ops):
  Rust `entrypoint`/`--healthcheck`/`sbom`, `{<40-hex><salt>}`, `0o600` secrets, `ConfigLock` + `EBUSY` `.bak`,
  locked restore & fail-closed `ConfigCorrupt`.
- [ADR-14](07-decisions-risks/decisions-adrs.md#adr-14-hyper-http11--rpc):
  `hyper` `http1`, `unix:` `<108B`, 5-stage gate, `24` RPC, sync `view` `200`, `7`-method parity.
- [ADR-15](07-decisions-risks/decisions-adrs.md#adr-15-udpmode-relay-soak--parity):
  `UdpMode::Relay` soak vs `Kernel` `swarm`, `58` suites, dual `rpc-diff`, `F-4`, `dht.dat` `>=40`.
- [ADR-16](07-decisions-risks/decisions-adrs.md#adr-16-plan-dag--supply-chain):
  `43` `.md` + `task-dag.json` (`W0..W9`, `65` cards, `W9` `T3`), `31` non-Rust, `fuzz/` (`ed=2021`).

## 2. Risk Register Executive Summary (`R-01..R-10`)

Full triggers, likelihood/impact, and gates live in [risks-questions.md](07-decisions-risks/risks-questions.md).

| ID | Risk Summary | Primary Mitigation / Gate |
|---|---|---|
| `R-01` | `rustls-graviola` CPU floor / W0 lock | `xtask tls-floor` (`amd64`+`arm64`), `TlsCpuFloor`, `ring` waiver |
| `R-02` | Provisional W0 `<=65` crates / `<=5.5k` unsafe | `simd` off, `sha1/2` soft fallback, `xtask audit` |
| `R-03` | Parser, uTP MTU/SACK, or HTTP/1.1 edge cases | `58` suites, `difftest`, `utp_loopback`, `13` fuzzers |
| `R-04` | `VpnStrict` DNS, bind, or sidecar leak | `compose.vpn.yaml`, `ToSocketAddrs` family filter, `V1..V8` |
| `R-05` | `openat` / `F_OFD_SETLK` / `EBUSY` bind mount | `S_ISREG` `nlink<=1`, locked `.bak` restore/`ConfigCorrupt` |
| `R-06` | `<=8.0s` stop overrun on DNS stall | `DiskPool(3)` drain + `shutdown_timeout`, `shutdown_barrier` |
| `R-07` | `arm64`/`amd64` ABI & dual `bench` | `<=1.15x` C++/`<=1.10x` `port` CPU, `<=66M`/`<=1.05x` `port` RSS |
| `R-08` | `allowlist.json` drift across dual profiles | Pointer `also` (`F-3`), reviewed commits, `--inject-diff` |
| `R-09` | `UdpMode::Relay` soak vs `Kernel` UDP parity | `swarm` (`52` scens) & `utp_loopback` use `Kernel` UDP |
| `R-10` | `W9-C1` `T3` soak/fuzz & `HK-60` variance | Isolated `W9-C1` `T3`; manual Sintel (`NEVER` CI, `HK-60`) |

## 3. Open Questions Summary (`Q-01..Q-09`)

All `9` open items carry deterministic assumed defaults in [risks-questions.md](07-decisions-risks/risks-questions.md).

| ID | Question | Assumed Default (Override Path) |
|---|---|---|
| `Q-01` | Default `PrivacyProfile` | `UpstreamCompat` (`--privacy-profile vpn-strict` opt-in) |
| `Q-02` | `W0` TLS provider fallback | `rustls-graviola` (`ring 0.17.14` amends 0-C gate iff W0 fails) |
| `Q-03` | `settings.json` secret perms | `0o600` on secret rewrite + pre-salted `{<40-hex><salt>}` |
| `Q-04` | Web UI & `utils/` binaries | Omitted (`404` HTML-escaped; Rust `entrypoint`/`--healthcheck`) |
| `Q-05` | `--allow-scripts` in `VpnStrict` | Off by default (`session_set` locks paths; `env_clear()`+`execvp`) |
| `Q-06` | `rpc_bind_address` first boot | `"0.0.0.0"` (`UpstreamCompat`); `"127.0.0.1"` (`VpnStrict` unauth) |
| `Q-07` | Empty bind (`""`) behavior | IPv4 `""` route selection; IPv6 `""` off in `VpnStrict` |
| `Q-08` | `F-26` fetch defaults | LAN on (`--allow-private-fetch`); override flags/env below |
| `Q-09` | `port@ab9000611` `bench` gate | Required (`rusty-transmission/port:ab9000611` / `--waive-port-bench`) |

`Q-08` overrides: `--allow-private-fetch`, `--allow-any-fetch-target`, and `TR_ALLOWED_REDIRECT_ORIGINS` (`F-26`).

## 4. Clean Glossary of External, Upstream & Port IDs

- `A05-B10` / `A05-B11` / `A05-B12`: Port security items: HTML-escaped `404` URI (`DIFF-26`), no salted hash logging
  (`DIFF-27`), and `unix:` `<108B` / `CLOEXEC` / `rpc_socket_mode` `0o750` default (`DIFF-30`).
- `A12-B8`: Port security item requiring constant-time `subtle::ConstantTimeEq` password checks (`DIFF-31`, `F-2`).
- `D-6`: OWNER ruling (`DECISIONS.md`) treating `origin/claude-rusty-rewrite` + `fix-list.md` (`F-1..F-26`) as
  effective fixed baseline.
- `D-163` (`D-163(c)`): Port `tr_assert.rs` debug-abort / check rule replaced by typed errors and
  `#![forbid(unsafe_code)]`.
- `D-177`: Port decision fixing 5-7x soak CPU from `wide-integer` 768b DH `powm` using `crypto-bigint` `U768`.
- `D-079..D-082` / `D-171` / `D-180` / `D-203` / `D-205` / `D-605` (`F-U5-1`) / `D-609` / `D-611` / `D-722` / `D-7910` /
  `D-19014`: Port ledger IDs referenced across `03-current-port/`: raw-pointer callbacks (`D-079..D-082`), `RefCell`
  re-entrancy & cross-thread panic fix in `bandwidth.rs` (`D-171`, `D-605` / `F-U5-1`), `utp_read_drained` (`D-180`),
  `c_char` signedness (`D-203`/`D-205`), `verify` `Drop` (`D-609`), Docker UDP default route (`D-611`/`D-722`), RPC
  settings race (`D-7910`), negative group limits (`D-19014`).
- `D-19090` / `D-19091`: Port verification milestones (`GATE-F123`: `2,944` RPC reqs / `29` diff classes; `2,465` tests,
  Sintel parity).
- `HK-60`: Port verification item (`port:docs/audit/PLAN-units-hk.md:395`): UDP tracker backoff and live Sintel
  tracker checks.
- `BUG-05` / `BUG-28` / `UB-*`: Upstream defect IDs (`UPSTREAM_BUGS.md`): `BUG-05` bitfield wrap,
  `BUG-28` resume bounds, and `104` `UB-*` classes.
- `BUG-20` / `BUG-30` / `BUG-43d` / `BUG-80` / `BUG-85` / `BUG-86c` / `BUG-92`: Port/upstream bug IDs
  (`UPSTREAM_BUGS.md`) alongside `BUG-05`/`BUG-28`: gunzip `256M` cap (`BUG-20`), `file_offset` bounds (`BUG-30`), null
  `controlURL`/NAT-PMP (`BUG-43d`), unlocked RPC settings (`BUG-80`), negative group limits (`BUG-85`), duplicate remove
  IDs (`BUG-86c`), start callback UAF (`BUG-92`).
- `F-1..F-26`: `claude` `fix-list.md` remediations (`F-1` SOCKS, `F-2` `ct_eq`, `F-3`/`F-16` allowlist,
  `F-4` status `0`, `F-5`/`F-19`/`F-20` `xtask`, `F-17` `--entrypoint`, `F-18` `miniz_oxide`, `F-25` UPnP IP, `F-26`
  defaults/restore).
- `K-81..K-90` & `R-24`: Prior `claude` ledger: `K-81` dropped SBOM/label -> `F-22` (`xtask sbom`/`vendor/`); `K-82`
  SOCKS direct fallback -> `F-1` fail-closed (`DIFF-07`); `K-83` legacy resume reverify -> dropped for `F-4` status `0`;
  `K-84` `serde_json` sorted keys; `K-85` corrupt `settings.json` -> `.bad` rename + defaults **superseded** by locked
  `.bak` restore (`recover_settings_backup`) + fail-closed `EngineError::ConfigCorrupt` (`ADR-13`/`R-05`); `K-86` gzip
  bytes differ -> decoded parity (`F-18`); `K-87` peer upload queue cap -> `12 MiB` global cap; `K-88` `64`-conn RPC
  cap; `K-89` OFD/POSIX `<config>/lock` (`F_OFD_SETLK`); `K-90`/`R-24` `debian:trixie-slim` glibc + `/bin/sh` for
  `#!/bin/sh` user scripts (`F-15` runs hooks via `env_clear()` + `execvp`).
- `RUSTSEC-*`: RustSec advisory IDs gated by offline `tools/advisory-db/` (`cargo-deny` `0` ignored advisories).
- `DIFF-01..77`: Deliberate `1-focused-delta-group-per-row` deltas vs upstream 4.1.4/`port` (`DIFF-11` omits `Referer`,
  `MaxRedirects=10` is parity; `DIFF-17` removes `TR_CURL_SSL_NO_VERIFY`, `TR_CURL_PROXY_SSL_NO_VERIFY`,
  `TR_CURL_VERBOSE`).
- `V1..V8`: Linux `privacy-netns` `AF_PACKET` zero-leak vectors (`LPD`, `UPnP`, `NAT-PMP`, `DHT`, `Proxy`, `DNS`,
  `Bind`, `Scripts`).
- `T0..T3`: 4-tier verification cadence (`T0` card `<5s` & `T1` commit `<60s` provisional at `W0-C1`; `T2`
  milestone `2-8m`, `T3` release soak/fuzz/bench).

## 5. Peer Minority Dissent & 2/3 Governance Log

Per OWNER governance (`max 2 debate rounds -> 2/3 majority decides + minority logged in 07`), no unresolved minority
dissents remain open prior to final pre-push review. Pre-push 3-AI blind-spot audit sign-off is tracked in branch
review logs prior to publication.

| Topic | Minority Peer | Position | Majority Choice (2/3) | Status |
|---|---|---|---|---|
| Pre-push review | None | Tracked in branch review logs | `ADR-01..ADR-16` (`v2.1`, `D-11`/`D-12`) | Active |
