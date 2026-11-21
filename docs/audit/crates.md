# Crate supply-chain table (PD-2, UNS-00)

Every crates.io crate in `Cargo.lock` (vendored in `vendor/`, build offline with `--locked --offline`). Gate: `scripts/ci-inner.sh` step [h], `cargo deny check advisories` against the vendored RustSec snapshot `tools/advisory-db` (commit 233155b4, 2026-11-17). Each adopting unit adds or re-checks its rows.

Date checked: 2026-11-17 (UNS-00).

Own unsafe: no cargo-geiger (not installed; the gate does not need it). Figure = number of lines containing the word `unsafe` in the crate's `.rs` files under `vendor/` (includes comments, tests and docs), counted with a regex `\bunsafe\b`. Approximate; not a `forbid(unsafe)` audit.

| crate | version | purpose | advisories (deny, 2026-11-17) | own unsafe (lines) | date checked |
|---|---|---|---|---|---|
| adler2 | 2.0.1 | Adler-32 checksum (miniz_oxide dep; `#![forbid(unsafe_code)]`) | none | 1 | 2026-11-17 |
| aho-corasick | 1.1.5 | multi-pattern string search (regex engine dep) | none | 227 | 2026-11-17 |
| base64 | 0.22.1 | base64 encode/decode behind tr_base64_* (libtransmission direct dep, UNS-21; `#![forbid(unsafe_code)]`, no dependencies) | none | 3 | 2026-11-17 |
| bindgen | 0.72.1 | generates Rust FFI bindings from C headers (build-time, tr-*-sys) | none | 187 | 2026-11-17 |
| bitflags | 2.13.2 | bit flag macros (regex, bindgen) | none | 3 | 2026-11-17 |
| cc | 1.11.2 | drives the C compiler from build.rs (build-time) | none | 36 | 2026-11-17 |
| cexpr | 0.6.0 | C expression parser (bindgen) | none | 6 | 2026-11-17 |
| cfg-if | 1.0.5 | cfg conditional macro | none | 0 | 2026-11-17 |
| clang-sys | 1.9.1 | libclang bindings (bindgen, build-time) | none | 10 | 2026-11-17 |
| cmake | 0.1.58 | drives CMake from build.rs (build-time) | none | 1 | 2026-11-17 |
| crc32fast | 1.5.5 | CRC-32 for the gzip trailer (flate2 rust_backend dep) | none | 26 | 2026-11-17 |
| either | 1.19.0 | Either sum type | none | 2 | 2026-11-17 |
| find-msvc-tools | 0.1.15 | locates MSVC tools (cc, Windows build-time) | none | 55 | 2026-11-17 |
| flate2 | 1.1.11 | gzip/deflate streams behind RPC response compression and blocklist decompression (libtransmission direct dep, UNS-23; default features off, `rust_backend` = miniz_oxide, no C code) | none | 38 | 2026-11-17 |
| foreign-types | 0.3.2 | safe wrappers for FFI handle types (openssl) | none | 13 | 2026-11-17 |
| foreign-types-shared | 0.1.1 | shared traits of foreign-types (openssl) | none | 3 | 2026-11-17 |
| glob | 0.3.4 | file path glob matching (build-time) | none | 0 | 2026-11-17 |
| itertools | 0.13.0 | iterator adaptors (bindgen) | none | 9 | 2026-11-17 |
| libc | 0.2.191 | raw OS/libc bindings (FFI, all Unix) | none | 811 | 2026-11-17 |
| libloading | 0.8.9 | dynamic library loading (clang-sys) | none | 112 | 2026-11-17 |
| log | 0.4.35 | logging facade | none | 8 | 2026-11-17 |
| memchr | 2.8.3 | fast byte search (regex, nom) | none | 340 | 2026-11-17 |
| minimal-lexical | 0.2.1 | float parsing helper (nom) | none | 44 | 2026-11-17 |
| miniz_oxide | 0.9.1 | pure-Rust DEFLATE engine (flate2 backend; `#![forbid(unsafe_code)]`) | none | 3 | 2026-11-17 |
| mio | 1.2.5 | OS readiness poll (epoll) for the libevent bridge (RW-31b, PD-7; libtransmission direct dep, features os-poll + os-ext, default features off) | none | 164 | 2026-11-18 |
| nom | 7.1.3 | parser combinators (bindgen, cexpr) | none | 6 | 2026-11-17 |
| openssl | 0.10.82 | safe bindings to the system libssl/libcrypto: SHA-1, SHA-256, RAND_bytes behind tr_sha1/tr_sha256/tr_rand_buffer_crypto (libtransmission direct dep, UNS-25, PD-5; same system library, vendored feature not used) | none | 1245 | 2026-11-17 |
| openssl-macros | 0.1.1 | proc macro (openssl, build-time) | none | 0 | 2026-11-17 |
| openssl-sys | 0.9.118 | raw OpenSSL FFI, finds the system library via pkg-config (openssl) | none | 197 | 2026-11-17 |
| paste | 1.0.15 | identifier pasting macro (libtransmission direct dep) | RUSTSEC-2024-0436 (unmaintained, accepted in deny.toml) | 0 | 2026-11-17 |
| pkg-config | 0.3.34 | locates system libraries (build-time) | none | 0 | 2026-11-17 |
| prettyplease | 0.2.37 | formats syn syntax trees (bindgen) | none | 35 | 2026-11-17 |
| proc-macro2 | 1.0.107 | proc-macro token types (syn, quote) | none | 6 | 2026-11-17 |
| quote | 1.0.47 | quasi-quoting for proc macros | none | 0 | 2026-11-17 |
| regex | 1.13.1 | regular expressions (bindgen) | none | 1 | 2026-11-17 |
| regex-automata | 0.4.18 | regex engine (regex) | none | 57 | 2026-11-17 |
| regex-syntax | 0.8.11 | regex parser (regex) | none | 0 | 2026-11-17 |
| rustc-hash | 2.1.3 | fast non-cryptographic hasher (bindgen) | none | 0 | 2026-11-17 |
| shlex | 1.3.0 | shell word splitting (cc, cmake; build-time) | none | 5 | 2026-11-17 |
| shlex | 2.0.1 | shell word splitting (build-time) | none | 7 | 2026-11-17 |
| simd-adler32 | 0.3.10 | SIMD Adler-32 (miniz_oxide dep) | none | 36 | 2026-11-17 |
| syn | 2.0.119 | Rust syntax parser (proc macros, bindgen) | none | 98 | 2026-11-17 |
| unicode-ident | 1.0.27 | Unicode identifier tables (proc-macro2) | none | 2 | 2026-11-17 |
| vcpkg | 0.2.15 | locates vcpkg libraries (openssl-sys, Windows build-time) | none | 0 | 2026-11-17 |
| wasi | 0.11.1+wasi-snapshot-preview1 | WASI bindings (mio target dep, wasm only; never built here) | none | 62 | 2026-11-18 |
| windows-link | 0.2.1 | Windows link attributes (Windows only) | none | 0 | 2026-11-17 |
| windows-sys | 0.61.2 | Windows API bindings (mio target dep, Windows only; never built here; 18 MB of generated bindings, its unsafe count is the generated extern declarations) | none | 12530 | 2026-11-18 |

Total lines with `unsafe` in vendored crates: 2172 (37 crates; UNS-23 added adler2, crc32fast, flate2, miniz_oxide, simd-adler32: +104).
Total lines with `unsafe` in vendored crates: 3526 (38 crates).

UNS-24 (D-2004) adopted no crate for the public-suffix lookup: `publicsuffix` 2.x was rejected (it pulls `idna` 1.x and `icu_*`, and implements the standard algorithm rather than libpsl's quirks). `getSiteName` uses an in-tree safe port of libpsl's builtin-list lookup, so no new rows.

UNS-23 (D-2204) adopted `flate2` 1.1 (default features off, `rust_backend`) for libdeflate: the established gzip crate (plan step 2), pure Rust via miniz_oxide (`#![forbid(unsafe_code)]`); the unsafe line counts of flate2, crc32fast and simd-adler32 are approximate and mostly belong to C-zlib backends, SIMD paths and tests (no zlib/libz-sys is built). Cargo.lock only adds the 5 crates; no existing crate changed.
HK-14 (D-2202): `vendor-miri/` (31 crates, 19 MB) is NOT part of the product build and not in `Cargo.lock`: it is the nightly rust-src `library/Cargo.lock` dependency set (cfg-if 1.0.4, cc 1.4.3, ...) that `scripts/miri.sh` uses offline to build the Miri sysroot (std). Regenerate it when NIGHTLY changes (command in `scripts/miri.sh`). Not covered by the advisories gate (it only builds std for Miri runs).


RW-31b (D-6720) adopted `mio` 1.2.5 (default features off; `os-poll`, `os-ext`) for the libevent bridge: std has no epoll/kqueue readiness poll and the only alternative in tree is libevent itself. Established (tokio ecosystem foundation, 1.x stable, active releases, no open RustSec advisory in the snapshot), its own unsafe is the syscall layer (164 lines, vendored crate count). Cargo.lock only adds mio, wasi and windows-sys (target-specific deps of mio, never compiled on Linux/macOS, but cargo needs their sources in the directory source); no existing crate changed.

RW-31e (D-9301, D-9302) adopted four vendored crates for daemon signal handling: `signal-hook-mio` 0.2.5 (signals delivered to a `mio::Poll`, feature `support-v1_0`), `signal-hook` 0.3.18 (its dependency), `signal-hook-registry` 1.4.8 (its dependency, the signal handler registration) and `errno` 0.3.14 (its dependency). Unsafe line counts (grep, D-685, approximate, not audited): signal-hook-mio 0, signal-hook 47, signal-hook-registry 42, errno 12. The signal-hook crates were chosen over a raw signalfd because the parked `tr-signals` thread must unblock the signal set for itself only, and mio is already a direct dependency of libtransmission (RW-31b). Cargo.lock adds these four entries and mio's `log` edge; 32 metadata files that `cargo vendor` rewrote in existing vendor directories were restored (D-9302).
