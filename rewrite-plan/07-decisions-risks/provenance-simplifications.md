# Provenance & Simplifications (SSOT)

Canonical 3-branch plus hybrid provenance honoring **OWNER ruling `D-6`**: `origin/claude-rusty-rewrite` evaluated at
effective fixed baseline `f4587bc79` + `fix-list.md` `F-1..F-26`, `reply-8.2.md`, `review-aligned-26d28df01.md`, and
`review-hybrid-9f8e87268.md`, synthesized with `gemini`, `codex`, and `claude-codex`. See
[07-decisions-risks.md](../07-decisions-risks.md) and [decisions-adrs.md](./decisions-adrs.md).

## 1. Source Branch Baseline Inventory

| Ref / Baseline | Commit | `.md` | Lines | `>120`c | Role in `final-rusty-rewrite` |
|---|---|---:|---:|---:|---|
| **Fixed `claude`** + `F-1..F-26` | `f4587bc79` | 82 | 10,579 | 4,055 | Parity catalogs, `xtask`, `F-1..F-26` |
| **`gemini`** (`Option 1`) | `7b440c4ae` | 44 | 6,326 | 0 | `5+1` crates, `13`-mod DAG, compat |
| **`codex`** draft | `dff507690` | 22 | 1,169 | 422 | Initial pins (`0.6.1`/`0.38.4`), omitted `24/57` |
| **`codex`** reviewed head | `17d8a79d3` | 25 | 1,412 | 513 | `0.7.11`/`0.41.0`, `57+2` TU, relay, `openat`/OFD |
| **`claude-codex`** + `08-audit/*` | `9f8e87268` | 50 | 7,921 | 0 | `08-audit` closures, `privacy_netns`, `2,944` RPC |

---

## 2. Branch-by-Branch Kept vs Dropped Ledger

### 2.1 Fixed `claude` (`origin/claude-rusty-rewrite` @ `f4587bc79` + `F-1..F-26`)

| Item / Area | Verdict | Target / Replacement |
|---|---|---|
| `0` unsafe/C++/`build.rs`, pure codec | **Kept** | `xtask check`: `forbid-unsafe`, `build-rs-ban`, `codec-purity` |
| `F-1` SOCKS fail-closed (`ERR` log, `0` direct, proxy env vars) | **Kept** | `net/proxy.rs` + `DIFF-07` |
| `F-2` const-time `ssha1::verify` (`ct_eq`, `{<40-hex><salt>}`) | **Kept** | `tr-codec/src/crypto/` + `A12-B8` |
| `F-3`/`F-16` explicit `also` pointers; reviewed `allowlist.json` | **Kept** | `rpc_diff.rs` + `allowlist.json` |
| `F-4` status `0` parity (`torrent.cc:1031-1043` paused load) | **Kept** | Status `0` chosen (`K-83` delta dropped) |
| `F-5`/`F-19`/`F-20` `sync_*`, dep list, `chrono`, `fuzz/` | **Kept** | `12` rules, `clippy.toml`, `deny.toml` |
| `F-6` `arm64` `tls-floor` QEMU; `F-7` `clients/{table,formatters}` | **Kept** | `xtask tls-floor`; `131` entries |
| `F-8`/`F-11` split `api.md`; `include_bytes!` (`:904`,`:1342`) | **Kept** | `<=120`c SSOT; `tr-codec/tests/` |
| `F-9`/`F-10`/`F-23` `D-19090` (`29`), `52` swarms, `2,944`-req RPC | **Kept** | `rpc-corpus.jsonl`; `swarm.rs` |
| `F-12`/`F-13`/`F-14` `404` escape, `A05-B11`, `tracker_log_name` | **Kept** | `rpc/gate.rs`, `log.rs`, `url.rs` |
| `F-15` `env_clear()` + `execvp` hooks (`/bin/sh` in image) | **Kept** | `scripts.rs`; `#!/bin/sh` user scripts |
| `F-17` `--entrypoint /usr/local/bin/transmission-daemon` | **Kept** | `disk_compat.rs` (avoids `0o600` rewrite) |
| `F-18` `miniz_oxide` (`simd` OFF) + `adler2` over `flate2` | **Kept** | `tr-codec/src/gzip.rs` (`0` `unsafe`) |
| `F-21` Rust `entrypoint`/`--healthcheck` + `docker-smoke` | **Kept** | `transmission-daemon`; `docker_smoke.rs` |
| `F-22` offline `vendor/` vs `K-81` no-`vendor/`/`SBOM` | **Replaced** | Offline `vendor/` + `xtask sbom` (`W0-B5`) |
| `F-24` `DnsProcPool(2)` multi-slot DNS; `F-25` UPnP IP check | **Kept** | `spawner.rs`; `discovery/upnp.rs` |
| `F-26` visible upstream/image defaults & restore flags (`Q-08`) | **Kept** | `UpstreamCompat` + `--allow-*-fetch*` |
| `58` suites / `59` `.cc` (`57+1+1`, `544`), `22+14`, `--inject-diff` | **Kept** | `tests-assets.md` + `rpc_diff.rs` |
| `16` seq waves without Phase A->B->C cards | **Dropped** | `W0..W9` `9A+45B+11C` (`65` cards) |
| `82`-file/`4,055` `>120`c (`api.md` `4,032`c), `391`L cut | **Dropped** | SSOT `<=120`c layout; `2,944`-req corpus |
| `jiff` (uncached + `unsafe`), `K-81` (no SBOM/`vendor`) | **Dropped** | `tr-codec::{tzif,tzif_posix}`, `vendor/` |

- **Explicit `D-6` / `F-1..F-26` Clarifications**:
  - `F-4` selects the upstream status `0` parity option (`torrent.cc:1031-1043`: paused loaded torrents without usable
    `blocks` remain status `0`), dropping `K-83`'s verify delta cleanly.
  - `F-5` + `F-20` enforce `sync_all`/`sync_data` bans, zero `rt-multi-thread`, fixed direct-dep allowlist, `chrono` ban
    in `deny.toml`, bans on `OnceLock`/`LazyLock`/`Cell`/`Rc`/`Condvar`/`Once`, `[package] build =`,
    `expect(dead_code)`, `fuzz-unsafe` over 100% of `fuzz/**/*.rs` (`F-19`), and `spawn_blocking` scoped strictly to
    `spawner.rs`.
  - `F-15` uses `env_clear()` + direct `execvp` for hooks (zero `/bin/sh` wrapper), while `debian:trixie-slim` keeps
    `/bin/sh` (`R-24`/`K-90`) so user scripts with `#!/bin/sh` still execute.
  - `F-16` forbids gates from regenerating `allowlist.json`; entries are explicit reviewed-commit literals.
  - `F-26` surfaces all upstream/image defaults in `Q-08` plus `--allow-private-fetch`, `--allow-any-fetch-target`, and
    `TR_ALLOWED_REDIRECT_ORIGINS`.
  - SSOT: [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
    [tests-assets.md](../01-upstream/tests-assets.md),
    [upstream-differential.md](../06-verification/upstream-differential.md),
    [workflows.md](../01-upstream/workflows.md).

### 2.2 `gemini` (`origin/gemini-rusty-rewrite` @ `7b440c4ae`)

| Item / Area | Verdict | Target / Replacement |
|---|---|---|
| `5+1` crates (`tr-codec`, `tr-engine`, `daemon`, `xtask`, `harness`) | **Kept** | Plus excluded `fuzz/` (`tr-fuzz`) |
| `13`-mod `ENGINE_RULES` DAG & `<=120`c `.md` hygiene (`0` `>120`c) | **Kept** | `tr-engine` DAG + `lines-md` gate |
| `DiskPool(3)`/`DnsProcPool(2)` (`<=6` threads, HoL & `SIGCHLD` safe) | **Kept** | `tr-engine/src/spawner.rs` |
| `<=8.0s` stop, `0o600` secret `settings.json`, `EBUSY` `.bak` | **Kept** | `session/shutdown.rs`, `disk/lock.rs` |
| `CURL_CA_BUNDLE` + `/etc/ssl/certs/ca-certificates.crt` CA trust | **Kept** | `net/tls.rs` (`rustls-pki-types` PEM) |
| `50s` (`4`-pass) unchoke & `dht.dat` `>=40` ready guard | **Kept** | `peer/choke.rs`, `discovery/dht_persist.rs` |
| Rust `entrypoint`, `--healthcheck`, `xtask sbom` (`dpkg`) | **Kept** | `transmission-daemon`, `xtask/src/sbom.rs` |
| `UpstreamCompat` default (`Option 1`) + opt-in `VpnStrict` | **Kept** | `PrivacyProfile` (`Q-01`) |
| `EngineSeams<C, U, H>` generic trait soup | **Dropped** | Concrete 0-generic `EngineSeams` |
| Hand-rolled SHA-1/256/`dh768`/Base64 | **Dropped** | `sha1`, `sha2`, `crypto-bigint`, `base64` |
| Cross-file doc dup; omitted `rusty-vpn-sidecar` & A->B->C cards | **Dropped** | SSOT + named sidecar + `65` cards |
| `*_FILE` suffix env vars, `torrent_get` `503`, `webpki-roots` | **Dropped** | `4+4` env/CLI; always `200`; `std` PEM |

- SSOT: [02-architecture.md](../02-architecture.md),
  [concurrency-storage.md](../02-architecture/concurrency-storage.md),
  [image-rpc-contract.md](../03-current-port/image-rpc-contract.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md).

### 2.3 `codex` (`dff507690` -> reviewed head `17d8a79d3`)

| Item / Area | Verdict | Target / Replacement |
|---|---|---|
| `0` stub/placeholder discipline & `D-*` port bug forensics | **Kept** | `no-stubs` gate + `deltas-and-bugs.md` |
| `nix` `openat`, `F_OFD_SETLK`, `<hash>.move.pending`, `quotactl` | **Kept** | `tr-engine/src/disk/` |
| `64 MiB` `BlockPool` & `SELF=1` oracle discipline | **Kept** | `disk/cache.rs`, `tr-harness/src/oracle.rs` |
| `cap_drop: [ALL]`, `no-new-privileges`, `PR_SET_DUMPABLE=0` | **Kept** | `compose.vpn.yaml`, `run.rs` |
| `17d8a79d3` `crypto-bigint 0.7.11`, `base64`, `subtle` | **Kept** | `tr-codec/src/crypto/` (`0.7.11` > `0.6.1`) |
| `17d8a79d3` `57+2` `tagged-catalog.md` & bounded UDP relay | **Kept** | `tests-assets.md`, `udp_relay.rs` |
| `dff507690` `0.6.1`/`0.38.4`, no `24/57` suites, no relay | **Superseded** | Fixed in `17d8a79d3`; `upnp_xml` |
| `17d8a79d3` `2`-crate collapse, `rust-toolchain`, `5` fuzz | **Dropped** | `5+1` crates; no pin; `13` fuzzers |
| `17d8a79d3` `reqwest`/`ring`/`flate2`/`jiff`/`url`/`xml` | **Dropped** | `hyper`/`graviola`/`miniz_oxide`/in-tree |
| `17d8a79d3` `513` `>120`c lines, external-only `VpnStrict` | **Dropped** | `<=120`c SSOT; daemon `PrivacyProfile` |

- **Codex Revision Distinction**: `17d8a79d3` already upgraded `crypto-bigint 0.7.11` and `quick-xml 0.41.0`
  (`04-dependencies.md:27,31`), mapped `57` compiled translation units plus `2` other source roles
  (`06-verification/tagged-catalog.md`), and specified the bounded userspace UDP relay (`06-verification/fixtures.md:
  65-66`, `repeatability.md:44`). Earlier draft `dff507690` carried `crypto-bigint 0.6.1`, `quick-xml 0.38.4`, omitted
  `24/57` CMake suites until W1 ledger, and lacked the userspace relay.

### 2.4 `claude-codex` (`origin/claude-codex-rusty-rewrite` @ `9f8e87268` + `08-audit/*`)

| Item / Area | Verdict | Target / Replacement |
|---|---|---|
| `A05-B10/11/12`, `A12-B8`, `tracker_log_name`, `Child::wait()` hooks | **Kept** | `rpc-daemon.md`, `spawner.rs` |
| `--entrypoint` oracle, `udp_relay`, pure-Rust `privacy_netns` | **Kept** | `tr-harness` (`oracle`, `netns_pcap`) |
| `2,944`-req / `52`-scen corpora & `ValidChars` `url` check | **Kept** | `rpc_diff.rs`, `swarm.rs`, `url.rs` |
| `VpnStrict` as default (breaking `port` drop-in) | **Dropped** | `UpstreamCompat` default (`Q-01`) |
| `08-audit/` outside §3, relaxed bars, skipped default parity | **Dropped** | SSOT layout; bar `0` + `also` allowlist |
| `concurrency-ban` mismatch, inline CI netns shell | **Dropped** | `spawner.rs` sole site; `netns_pcap` |
| `30s` unchoke, dropped `CURL_CA_BUNDLE`, missing catalogs | **Dropped** | `50s` (`4`-pass); `CURL_CA_BUNDLE`; SSOT |

- SSOT: [rpc-daemon.md](../02-architecture/rpc-daemon.md),
  [swarm-smoke-privacy.md](../06-verification/swarm-smoke-privacy.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md).

---

## 3. KISS / YAGNI Simplifications Table (v2 + `D-11` / `D-12`)

| Area | Rejected Complexity | Applied KISS / YAGNI Simplification |
|---|---|---|
| Wave layout | `16` seq waves; `scaffolds`; `W8` mix | `W0..W9` (`65` cards `9A+45B+11C`) `ENGINE_RULES` aligned |
| `W8`/`W9` split | Coupled build + `T3` edits | `W8` builds `fuzz/`+`soak`; `W9` `0`-edit `T3`; `--through-card` |
| Phase A/B | `"phase-a"` stubs, `#[allow(dead_code)]` | Stubless Phase A/B sub-layers; `#[doc(hidden)] pub mod` |
| `EngineSeams` | `EngineSeams<C,U,H>`, `FsSeam`, bare `Arc` | `0`-generic; `4` `tr-engine` + `rpc/gate.rs` (`5`) |
| POSIX & `nix` | `nix/uio` FFI; missing `net`/`user` | `nix 0.31.3` `net,socket,user` (`sched` dev); `std` `FileExt` |
| DNS & CIDR | `235`L RFC 1035 DNS; external `ipnet` | `~95`L `ToSocketAddrs` family-filtered; `~40`L `std` `IpCidr` |
| TLS CA trust | `webpki-roots` + `rustls-pemfile` | `rustls-pki-types` `std` PEM on `CURL_CA_BUNDLE`/system CA |
| `xtask`/Clippy | `14` rules; separate `daemon/src/log.rs` | `clippy.toml` `14->12`; `tier`/`audit`; `1` `LogRing` |
| Build & CLI | Optional Cargo features; `*_FILE` env | `0` optional features; `4+4` flags/env (`Q-08`/`F-26`) |
| Close/parity | `spawn_blocking` hang; `K-83`; `DIFF-10` | `shutdown_timeout`; status `0` (`F-4`); `DIFF-10`/`16` |

- **V2 + `D-11` Simplification Details**:
  - **`Arc` encapsulation (`4` `tr-engine` files + `rpc/gate.rs`, `5` files total)**: `LogRing`, `ManualClock`,
    `HookRecorder`, `SharedFd`, `SharedTlsConfig`, and `SharedGate(Arc<Mutex<GateState>>)` wrap `Arc` strictly inside
    `tr-engine/src/{log.rs, seams/mod.rs, disk/open_files.rs, net/tls.rs}` and `transmission-daemon/src/rpc/gate.rs`.
  - **DAG & unified CLI**: `xtask check-dag` checks the full declared manifest at `W0`, progressive on-disk presence via
    `--through-card`, and full on-disk equality at `W8+`; `cargo xtask tier` and unified `xtask audit` (`x86_64` /
    `aarch64` Linux graph filter + separate `Cargo.lock` inventory) replace split commands.
  - **Shutdown & parity cuts**: `Engine::close(deadline) -> (CloseReport, ConfigLock)` drains `DiskPool(3)`, evicts
    `OpenFiles` LRU, and drops queued `DnsProcPool(2)`, then the sync caller runs `runtime.shutdown_timeout(remaining)`
    outside `block_on` before dropping `ConfigLock`. `DIFF-10` covers omitted `Referer` only (`MaxRedirects=10` is
    parity), while `DIFF-16` documents removed `TR_CURL_SSL_NO_VERIFY`, `TR_CURL_PROXY_SSL_NO_VERIFY`, and
    `TR_CURL_VERBOSE`.
- **`D-12` / `v2.1` Refinements**:
  - **Gates & timing**: `14->12` `xtask check` rules (adding `engine-boundary` + raw-text `no-stubs`); `tier t0 --card`
    fails on `0` tests executed, backed by `12` inline `#[cfg(test)] mod tests` modules (`xtask/src/rules_lines.rs` +
    `11` other `xtask`/`tr-harness` files, `<=225`L); `T0` & `T1` both run `xtask check-dag --through-card <ID>`
    (`W0..W7` prefix, `W8+` `1:1`; `T1` also checks `W0` manifest); `xtask audit` checks allowlist /
    no-`rt-multi-thread` at `W0-B4` and runs full offline `cargo-deny`/`vendor/`/`--filter-platform` from `W0-C1+`;
    `T0` `<5s` and `xtask` `<1s` are measured at `W0-C1`.
  - **Waves & harness**: `W0-A1` adds `[workspace] exclude = ["fuzz"]` to root `Cargo.toml`, `W2-A1` holds full
    `tr-engine` deps, and `W2-B4` (`torrent/{state,lifecycle,queue,verify}`) adds dependency on `W2-B1`
    (`disk/{inout,open_files}`); `docker-smoke` subcommand normalization (replacing `smoke`) and dropping unused
    `tracker` / `webseed` / `dhtlab` subcommands; `normalise.json` masks `12`-char peer-ID tails (keeping `-TR4140-`).
  - **Lifecycle & parity**: `DIFF-01..60` (`v2.1` strict `1`-change-per-row split); `ConfigLock(OwnedFd)` chain
    (`acquire_config_lock` -> `Engine::start` -> `Engine::close(deadline)` -> `(CloseReport, ConfigLock)` -> sync
    caller `runtime.shutdown_timeout(remaining)` -> `drop(lock)`); `--allow-any-fetch-target` disables target-IP/
    self-RPC filters ONLY (preserving `10`-hop cap, `Cookie`/`Auth` strip, no `Referer`, `https->http` downgrade
    guard); `BEP 27` fixes `peer-msgs.cc:1388-1391` unparsed drop.

See [seams-errors-logs.md](../02-architecture/seams-errors-logs.md), [04-dependencies.md](../04-dependencies.md), and
[wave-07-09.md](../05-waves/wave-07-09.md).
