# 04.1 Upstream `third-party/` & External Library Replacements

Complete row-by-row replacement map for all `18` `upstream/third-party/` directories plus `2` macOS headers (`18+2`),
all `7` OS/external library groups from `upstream/` CMake files, and all `11` retired `port:crates/tr-<lib>-sys`
crates. For crate versions and `unsafe` counts, see [../04-dependencies.md](../04-dependencies.md); for `vendor/`,
`fuzz/`, and `DT_NEEDED`, see [./supply-chain.md](./supply-chain.md).

## 1. All `18+2` Entries in `upstream/third-party/`

| Entry (`third-party/`) | Upstream Role (`upstream/`) | Pure-Rust / Workspace Replacement |
|---|---|---|
| `dht/` | Kademlia DHT (`tr-dht.cc`, `CMakeLists.txt:540`) | `tr-engine::discovery::dht*` + `tr-codec::wire` |
| `fast_float/` | Float parse (`utils.cc:47,921`) | `str::parse::<f64>()` + `serde_json` (`float_roundtrip`) |
| `fmt/` | Formatting (`libtransmission:304`, `daemon.cc`) | `std::fmt` (`format!`, `Display`, `Write`) |
| `googletest/` | C++ unit test framework (`tests/`) | Removed; Rust `#[test]`, `cargo test`, `crates/tr-harness` |
| `libb64/` | Base64 encode/decode (`crypto-utils.cc`) | `base64` (Basic Auth + RPC `metainfo`/`peer_id`) |
| `libdeflate/` | HTTP/blocklist gzip (`CMakeLists.txt:492`) | `miniz_oxide` + `adler2` + `tr-codec::gzip` |
| `libevent/` | Event loop, `evhttp` (`CMakeLists.txt:498`) | `tokio` (`current_thread`) + `hyper` |
| `libnatpmp/` | NAT-PMP (`port-forwarding-natpmp.cc`) | `tr-engine::discovery::natpmp` (UDP/5351 + route check) |
| `libpsl/` | Public Suffix List (`CMakeLists.txt:543`) | `tr-codec::psl` + `public_suffix_list.dat` (`MPL-2.0`) |
| `libutp/` | uTP & LEDBAT (`tr-utp.cc`, `:547`) | `tr-engine::peer::utp` (`mux,conn,reorder,congestion,pkt`) |
| `madler-crcany/` | Castagnoli CRC32C BEP 40 (`:537`) | `tr-codec::crypto::stream` (`crc32c`) |
| `miniupnp/` | UPnP IGD (`port-forwarding-upnp.cc`) | `tr-engine::discovery::upnp` + `tr-codec::upnp_xml` |
| `rapidjson/` | JSON parser (`variant-json.cc:24-31`) | `serde` + `serde_json` (`float_roundtrip`, `UB-rpc-402`) |
| `rpavlik-cmake-modules/` | CMake helpers (`CMakeLists.txt:32`) | Removed; Cargo workspace replaces CMake |
| `small/` | Small containers (`rpcimpl.cc:23`) | `std::vec::Vec` + `std::collections` |
| `utfcpp/` | UTF-8 validation (`utils.cc:41`) | `std::str` (UTF-8 invariant) + `String::from_utf8` |
| `wide-integer/` | 768b MSE DH (`peer-mse.cc:12,35-109`) | `crypto-bigint` (`ConstMontyForm` `U768`, fixes `D-177`) |
| `wildmat/` | Glob matcher (`:538`, `wildmat.c`) | `tr-codec::wildmat` (safe matcher with `ABORT` guard) |
| `macosx-libevent-evconfig-private.h` | Xcode header (`project.pbxproj:3271`) | Removed; `tokio` + `hyper` portable |
| `macosx-libevent-event-config.h` | Xcode header (`project.pbxproj:3272`) | Removed; `tokio` + `hyper` portable |

*(Dotfile `upstream/third-party/.clang-format` is replaced by root `rustfmt.toml`.)*

## 2. OS & External Libraries (`upstream/` CMake & Runtime)

| Library / Interface | Upstream Role & Citation | Pure-Rust / Linux Replacement |
|---|---|---|
| `libcurl` (`CURL`) | HTTP/S fetch (`:251`, `web.cc`) | `hyper` (HTTP/1.1) + `rustls` + `DnsProcPool` (0 DNS cache) |
| OpenSSL (`crypto`/`ssl`) | SHA-1, DH, TLS (`:269`) | `sha1`, `sha2`, `crypto-bigint`, `subtle`, `rustls-graviola` |
| Linux `inotify` | Watchdir (`:601`, `watchdir-inotify.cc`) | `nix` (`inotify` `#[cfg(linux)]`) + `1000ms` rescan |
| `libquota` / `sys/quota.h` | Quota (`:764`, `file-capacity.cc:29`) | `nix` (`quotactl_get`, Linux) + `fstatvfs` |
| `tzdata` / timezone | `localtime` (`log:211`, `alt-speeds:82`) | `tr-codec::{tzif,tzif_posix}` (`tzdata` + `TZ`) |
| `glibc` / `pthreads` | C runtime (`libtransmission:278`) | `std` + `tokio` (`current_thread`); glibc `DT_NEEDED` |
| `systemd` (`libsystemd`) | `sd_notify` (`daemon/CMakeLists:18`) | `UnixDatagram` -> `NOTIFY_SOCKET` (`daemon::run`) |

## 3. Mapping of `port`'s `11` `crates/tr-<lib>-sys` Crates (`0` `-sys` in Product Build)

`port` linked `3` runtime `-sys` crates (`tr-dht-sys`, `tr-libutp-sys`, `tr-miniupnpc-sys`), `7` dev-oracle `-sys`
crates, and `1` non-member vendored `tr-libevent-sys` (plus `curl`, `curl-sys`, `openssl`). The rewrite has **`0`
`-sys` crates** and **`0` first-party `build.rs`** in active Linux `cargo metadata` graphs (full `Cargo.lock` contains
only target-inactive `windows-sys` from `tokio` Windows deps, never built on Linux); parity runs via `tr-harness`
against the C++ 4.1.4 image.

| `port` `crates/tr-<lib>-sys` | Role in `port` | Pure-Rust / Linux Replacement |
|---|---|---|
| `tr-crcany-sys` | Dev oracle (`libtransmission/Cargo.toml`) | `tr-codec::crypto::stream` (`crc32c` BEP 40) |
| `tr-dht-sys` | Runtime FFI (`libtransmission/Cargo.toml`) | `tr-engine::discovery::{dht,dht_table,dht_krpc}` |
| `tr-libb64-sys` | Dev oracle (`libtransmission/Cargo.toml`) | `base64` (Basic Auth + RPC `metainfo`/`peer_id`) |
| `tr-libdeflate-sys` | Dev oracle (`libtransmission/Cargo.toml`) | `miniz_oxide` + `adler2` + `tr-codec::gzip` |
| `tr-libevent-sys` | Non-member C (`port:Cargo.toml` exclude) | `tokio` + `hyper` (HTTP/1.1) + `DnsProcPool` |
| `tr-libnatpmp-sys` | Dev oracle (`libtransmission/Cargo.toml`) | `tr-engine::discovery::natpmp` (UDP/5351 + route) |
| `tr-libpsl-sys` | Dev oracle (`libtransmission/Cargo.toml`) | `tr-codec::psl` + `data/public_suffix_list.dat` |
| `tr-libutp-sys` | Runtime (`libtransmission/Cargo.toml`) | `tr-engine::peer::utp` (`mux,conn,reorder,congestion`) |
| `tr-miniupnpc-sys` | Runtime (`libtransmission/Cargo.toml`) | `tr-engine::discovery::upnp` + `tr-codec::upnp_xml` |
| `tr-openssl-sys` | Dev oracle (`libtransmission/Cargo.toml`) | `sha1`, `sha2`, `crypto-bigint`, `subtle`, `rustls` |
| `tr-wildmat-sys` | Dev oracle (`libtransmission/Cargo.toml`) | `tr-codec::wildmat` (`ABORT` quadratic guard) |

## 4. Parity & Safety Notes on Key Replacements

- **`wide-integer/` -> `crypto-bigint` (`U768`)**: Eliminates `port` `D-177` (5-7x soak CPU from bit-serial C++
  `powm`) with audited constant-time Montgomery modular exponentiation for 768-bit MSE DH.
- **`libutp/` -> `tr-engine::peer::utp`**: Preserves `25..75ms` random timer (`tr-utp.cc:143-169`), LEDBAT,
  `1402`/`1232` MTU binary probe, variable peer SACK mask (`utp_internal.cpp:1993`), `12 MiB` global in-flight cap, and
  `utp_read_drained` parity (`UB-peer_io-001`).
- **`dht/` -> `tr-engine::discovery::dht*`**: Preserves `MAX(max_count/2, 8)` split buckets (`dht.c:785-792`), `30d`
  node ID, `400`-token bucket, `dht.dat` `MaxNodes = 300` + `ready >= 40` guard, and BEP 27 private torrent blocks.
- **`libcurl` + OpenSSL -> `hyper` + `rustls`**: Drops `TR_CURL_SSL_NO_VERIFY`/`TR_CURL_VERBOSE`, enforces fail-closed
  `socks5h://`/`http(s)://` proxies, `10`-hop SSRF, pinned-IP HTTP/1.1 (no Happy Eyeballs), `DnsProcPool(2)`,
  literal UPnP `controlURL == SSDP IP`, and `/proc/net/route` NAT-PMP tunnel/CGNAT rejection.
- **`tzdata` -> `tr-codec::{tzif,tzif_posix}`**: Serves all `3` upstream `localtime` call sites (`log.cc:211`,
  `session-alt-speeds.cc:82`, `torrent.cc:416`) without `libc::localtime_r` or global C locale/TZ races.
