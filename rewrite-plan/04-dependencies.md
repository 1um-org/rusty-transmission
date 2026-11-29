# 04. Dependencies, Toolchain & Supply Chain (SSOT)

Single source of truth for the toolchain baseline, local cache audit, external/in-tree dependency matrix, banned
crates, and provisional W0 caps. All `11` `port:crates/tr-<lib>-sys` wrappers are retired (`0` C/C++ or first-party
`build.rs` in product). See [upstream-replacements.md](./04-dependencies/upstream-replacements.md),
[supply-chain.md](./04-dependencies/supply-chain.md), and
[enforcement-budgets.md](./02-architecture/enforcement-budgets.md).

## 4.1 Toolchain, Workspace Baseline & Cache Audit

- **No Root `rust-toolchain.toml`**: Omitted (matching `port`), preventing offline macOS `rustc` download errors.
- **Workspace & CI Pins**: `[workspace.package]` uses `edition = "2024"`, `rust-version = "1.89"`, `resolver = "2"`;
  `docker/*/Dockerfile` and `.github/workflows/ci.yml` pin **`rust:1.100.0-trixie`** (`fuzz/` uses `edition = "2021"`).
- **Verified Local Cache (`~/.cargo/registry/cache/` & `port:vendor/`)**:
  - **Cached**: `tokio 1.54.1`, `hyper 1.12.0`, `hyper-util 0.1.21`, `http 1.5.0`, `http-body-util 0.1.5`,
    `bytes 1.12.1` (`RUSTSEC-2026-0007` fixed), `httparse 1.10.1`, `serde 1.0.229`, `serde_json 1.0.154`
    (`zmij 1.0.23`), `thiserror 2.0.21`, `miniz_oxide 0.9.1`, `adler2 2.0.1`, `nix 0.31.3`, `memoffset 0.9.1`,
    `log 0.4.35`, `base64 0.23.1`, `cargo-deny 0.21.0`.
  - **Uncached (locked & vendored in W0-B5 incl. `fuzz/`)**: `rustls 0.23.46`, `tokio-rustls 0.26.6`,
    `rustls-pki-types 1.16.0`, `rustls-webpki 0.103.16`, `rustls-graviola 0.4.0`, `graviola 0.4.5`, `getrandom`,
    `subtle 2.6.1`, `zeroize`, `untrusted`, `sha1 0.11.0`, `sha2 0.11.2`, `crypto-bigint 0.7.11`,
    `arbitrary 1.4.2`, `libfuzzer-sys 0.4.13`.

## 4.2 SSOT Dependency Matrix (`default-features = false`)

| Need | std Opt | Chosen Solution (`default-features=false`) | Cache | Pure / unsafe | Rejections & Fallback |
|---|---|---|---|---|---|
| 1. Async | std::net | tokio 1.54.1 (no rt-multi-thread) [1] | Cached | Pure (int) | Drops mio; no reactor |
| 2. HTTP | TcpStream | hyper 1.12.0 + body-util/bytes [2] | Cached | 380 unsafe | Drops reqwest/axum/tower |
| 3. TLS/CA | None | rustls 0.23.46 + rustls-graviola [3] | W0 | Rust+asm! | Drops webpki-roots/pemfile |
| 4. Syscalls | std::fs | nix 0.31.3 + memoffset 0.9.1 [4] | Cached | libc unsafe | Drops rustix 1.1.6 |
| 5. JSON | None | serde 1.0.229, serde_json 1.0.154 [5] | Cached | zmij 70u+7asm | Fixes UB-rpc-402 |
| 6. Gzip/CRC | None | miniz_oxide 0.9.1, adler2, gzip.rs [6] | Cached | forbid(unsafe) | Drops flate2 1.1.11 |
| 7. MSE DH | u128 | crypto-bigint 0.7.11 (U768) [7] | W0 | Pure (0387 fix) | Fixes port D-177 CPU |
| 8. Hash/B64 | None | sha1, sha2, base64, subtle [8] | Mixed | b64/subtle 0u | In-tree SHA fallback |
| 9. CIDR/IP | IpAddr | In-tree ~40L tr-codec IpCidr [9] | In-tree | forbid(unsafe) | Drops ipnet (std-first) |
| 10. Err/Log | Display | thiserror 2.0.21, log 0.4.35 [10] | Cached | 0 / 8u tokens | LogRing impls log::Log |
| 11. Local TZ | SystemTime | tr-codec::{tzif,tzif_posix} [11] | In-tree | forbid(unsafe) | Drops chrono/jiff |
| 12. Parsers | Strings | In-tree tr-codec modules [12] | In-tree | forbid(unsafe) | Drops url/psl/rc4/xml |
| 13. Fuzzing | None | arbitrary 1.4.2, libfuzzer-sys [13] | W0 | C++ libFuzzer | Excluded fuzz/ (W8) |

### Matrix Details, Exact Features, Rejections & Fallbacks

1. **Async I/O & actors `[1]`**: `tokio 1.54.1` (`rt,net,time,sync,io-util,signal,macros`; dev `test-util`; **no
   `rt-multi-thread`**). `std` lacks an async reactor, timers, and signals; avoids `port`'s `~1.5k`L `mio` bridge.
2. **HTTP/1.1 client & RPC `[2]`**: `hyper 1.12.0` (`server,client,http1`), `hyper-util 0.1.21` (`tokio,server,http1`),
   `http 1.5.0`, `http-body-util 0.1.5`, `bytes 1.12.1` (`RUSTSEC-2026-0007` fixed). Verified `380` `unsafe` tokens
   across these 5 crates + `httparse 1.10.1`. Prevents HTTP/1.1 smuggling; rejects `reqwest` (Happy
   Eyeballs/`GaiResolver`/global `brotli`) and `axum`/`tower*` middleware bloat.
3. **TLS 1.2/1.3 & System CA `[3]`**: `rustls 0.23.46` (`std,tls12,logging`), `tokio-rustls 0.26.6`,
   `rustls-pki-types 1.16.0` (`features = ["std"]`), `rustls-webpki 0.103.16`, `rustls-graviola 0.4.0`
   (`graviola 0.4.5`). `rustls-pki-types` `pem::PemObject::pem_file_iter` reads `CURL_CA_BUNDLE` else
   `/etc/ssl/certs/ca-certificates.crt`, failing closed if missing/empty (**NO `webpki-roots`**, **NO
   `rustls-pemfile`**). Startup CPU probe returns clean `EngineError::TlsCpuFloor` (zero `SIGILL`). **Fallback
   (`Q-02`)**: `ring 0.17.14` (`>=0.17.12`, C+asm) is permitted ONLY via an explicit W0 ADR waiver (explicitly amending
   the `0`-C audit gate only if triggered at W0 `xtask tls-floor`) if target CPUs fail `graviola`.
4. **POSIX locks, `openat`, quota, `socket`, `net`, `user`, `prctl`, netns `[4]`**: `nix 0.31.3` product features
   `["fs","dir","inotify","process","quota","socket","net","user"]` + `memoffset 0.9.1` (pulled by `nix/socket`); dev
   `tr-harness` adds `sched,mount` (`unshare` + bind-mounting temp `/etc/resolv.conf` inside test-only `CLONE_NEWNS`;
   `nix/mount` enables `nix/uio` internally with **`0` new crates**, strictly dev-only in `tr-harness`; `AF_PACKET`
   uses product `net`/`socket`). `Ipv6V6Only` requires `net` (`nix-0.31.3/src/sys/socket/sockopt.rs:1169-1178`);
   `getuid`/`getgid` requires `user` (`src/unistd.rs:1760,1780`). `disk/inout.rs` uses
   `std::os::unix::fs::FileExt::{read_at, write_at}` (no `nix/uio` in product). Linux-only syscalls gate on
   `#[cfg(target_os = "linux")]`. Rejects `rustix 1.1.6` (verified `0` `F_OFD_SETLK` and `0` `quotactl` wrappers).
5. **JSON RPC & state `[5]`**: `serde 1.0.229` (`std,derive`), `serde_json 1.0.154` (`std,float_roundtrip`;
   `zmij 1.0.23` has `70` `unsafe` + `7` `asm!`). Pure-Rust float roundtrip avoids global C `LC_ALL` mutation
   (`port:crates/libtransmission/src/shim/locale.rs:65`, eliminating `RUST_TEST_THREADS=1`) and fixes `UB-rpc-402`
   (`inf -> null`).
6. **Deflate/gzip & CRC-32 `[6]`**: `miniz_oxide 0.9.1` (`with-alloc`, `simd` OFF) + `adler2 2.0.1` (both verified
   `#![forbid(unsafe_code)]`) + in-tree `160`L `gzip.rs` (IEEE CRC-32, `64 MiB` HTTP / `256 MiB` blocklist caps).
   Rejects `flate2 1.1.11` (forces `miniz_oxide/simd` + `crc32fast` + `unsafe` in `mem.rs`/`ffi/mod.rs`).
7. **MSE DH (`D-177`) `[7]`**: `crypto-bigint 0.7.11` (`default-features = false`, `ConstMontyForm` `U768`, `>=0.7.6`
   fixes `RUSTSEC-2026-0387`). Replaces `port`'s bit-serial `wide-integer` (`D-177` 5-7x soak CPU) with constant-time
   Montgomery modpow.
8. **SHA-1 / SHA-256 / Base64 / const-eq `[8]`**: `sha1 0.11.0`, `sha2 0.11.2`, `base64 0.23.1` (`std`, `simd-unsafe`
   OFF, `#![forbid(unsafe_code)]`; used for HTTP `Authorization: Basic` credentials in `rpc/auth.rs`/`healthcheck.rs`
   and RPC `torrent_add.metainfo` / `torrent_get` `peers.peer_id`), `subtle 2.6.1` (already pulled by `graviola`, `0`
   `unsafe`) for `A12-B8` `{<40-hex><salt>}` (`upstream/libtransmission/crypto-utils.cc:46-99`). **Fallback**: safe
   in-tree SHA-1/256 (`~140`L each) if W0 crate/unsafe caps are exceeded.
9. **CIDR / IP filter `[9]`**: In-tree `~40`L `std` `IpCidr` in `tr-codec::types` shared by `blocklist.rs` and
   `net/ssrf.rs`; eliminates external `ipnet` cleanly.
10. **Error enums & log facade `[10]`**: `thiserror 2.0.21` (`0` `unsafe`) + `log 0.4.35` (`std`, `8` `unsafe` tokens);
    single `LogRing` in `tr-engine/src/log.rs` implements `log::Log` directly.
11. **Local TZ (`3` sites) `[11]`**: In-tree `tr-codec::{tzif,tzif_posix}` (`160`L+`115`L TZif v1-3 + POSIX `TZ`) serves
    all `3` upstream local-TZ sites (`log.cc:211`, `session-alt-speeds.cc:82`, `torrent.cc:416`). Rejects `chrono`
    (`RUSTSEC-2026-0543`), `libc::localtime_r`, and `jiff` (uncached + `unsafe`).
12. **URL, PSL, RC4, wildmat, UPnP XML, bencode `[12]`**: In-tree `tr-codec` (`url` `web-utils.cc:200-215` `ValidChars`,
    `psl`, `crypto::stream`, `wildmat`, `upnp_xml`, `bencode`). Rejects `url 2.5.8` (`19` `icu_*` crates),
    `publicsuffix`, `rc4`, `quick-xml` (`RUSTSEC-2026-0194/0195`).
13. **Fuzzing (W8 in `W0..W9`, `W9` `0`-edit gate) `[13]`**: `arbitrary 1.4.2` (`derive`) + `libfuzzer-sys 0.4.13` in
    excluded `fuzz/` (`13` targets, C++ libFuzzer isolated); never built or linked into workspace or shipped image.

## 4.3 Banned Crates, `xtask audit` & Provisional W0 Caps

- **`deny.toml` Bans & Rejected Alternatives**:
  - `deny.toml` configures Linux `[graph] targets` (`0` ignored advisories) and `[bans]` lists explicit rejected
    crate names (including `chrono`, `flate2`, `reqwest`, `axum`, `ipnet`, `webpki-roots`, `rustls-pemfile`, `url`,
    `publicsuffix`, `rc4`, `quick-xml`, `jiff`, `rustix`, `wide-integer`, `openssl-sys`, `curl-sys`, `aws-lc-rs`,
    `tower`, `tower-http`, `tower-service`, `tower-layer`), without wildcard globs.
- **`xtask audit` Platform & Offline DB Checks**:
  - Runs `cargo metadata --format-version 1 --locked --offline --filter-platform` for both
    `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` to enforce `0` `-sys`-suffixed, `0` `windows-sys`, and
    `0` C/C++ native crates in active Linux release graphs, while **separately inventorying** full `Cargo.lock`
    (`windows-sys` appears solely as a target-inactive `[target.'cfg(windows)'.dependencies]` of `tokio 1.54.1`, never
    built/linked on Linux).
  - Stages `tools/advisory-db` (RustSec `233155b4025b854c68a4b199c0e32d7fd53291a2`, `2026-11-17`) into temp git repo
    `advisory-db-3157b0e258782691` (per `port:scripts/ci-inner.sh:82-96`) + temp `deny.toml` `db-path` for clean-cache
    offline `cargo-deny`.
- **Non-Rust & `build.rs` Policy**: **`0` first-party `build.rs`** or `[package] build = ...` across workspace and
  `fuzz/Cargo.toml` (`build-rs-ban`). Transitive crates (`nix`, `libc`, `serde`, `serde_json`, `thiserror`, `memoffset`)
  ship standard upstream Rust build scripts in `vendor/`, with **`0` Linux native C/C++ `-sys` build scripts**; all
  non-Rust files are closed under the `31`-file manifest in [supply-chain.md](./04-dependencies/supply-chain.md).
- **Provisional W0-Measured Targets (`xtask audit` + `xtask tls-floor`, locked at `W0-B5`/`W0-C1`)**:
  - Product transitive external crates: **`<=65`** provisional target (`amd64` + `arm64`, excluding dev-only
    `nix/{sched,mount}` in `tr-harness`).
  - External `unsafe`: **`<=5,500`L** provisional target across `vendor/` (switch `sha1`/`sha2` to `force-soft` or safe
    in-tree if exceeded).
  - Native `-sys` crates in product build: **`0`**. First-party `unsafe`: **`0`** (`#![forbid(unsafe_code)]`).
