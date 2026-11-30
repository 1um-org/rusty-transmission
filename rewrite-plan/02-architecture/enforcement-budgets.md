# Enforcement Rules & Resource Budgets (SSOT)

**SSOT** for `xtask` enforcement (`7` subcommands, `12` `xtask check` rules, `xtask audit`, `clippy.toml` allowlist),
binary caps, and runtime memory/thread/FD/hot-path budgets. For the `31`-file non-Rust manifest, `vendor/`, and SBOM
details, see [../04-dependencies/supply-chain.md](../04-dependencies/supply-chain.md); for `T3` benchmarks, see
[../06-verification/bench-fuzz-soak.md](../06-verification/bench-fuzz-soak.md).

## 1. `xtask` Subcommands (`7`), Safety & Clippy Configuration

- **Exact `7` `xtask` Subcommands**: `check`, `check-dag`, `audit`, `tls-floor`, `sbom [--check]`, `image`, and
  `tier <t0|t1|t2|t3> [--card <ID>] [--milestone <w0|w2..w7>] [--port-image <ref>|--waive-port-bench]`
  (default `rusty-transmission/port:ab9000611`; W0-measured targets: `<5s` T0 / `<1s` `check` at `W0-C1`).
  `.cargo/config.toml` sets `[alias] xtask = "run --package xtask --locked --offline --"` in phase-2 (phase-1 omits
  `--locked --offline` before `vendor/` exists).
- **`tier t0 --card <ID>` Zero-Test Fail**: Fails if **`0` tests executed** on a `cargo test` card (`W0-A1/B*`:
  `rules_lines.rs` in `W0-A1` + `12` modules across `W0-B*`, `W6-B1`, `W7-B2`, `W7-B3`, `W7-B4`, `W8-B1` = `13` inline
  `#[cfg(test)] mod tests`).
- **Progressive `xtask check-dag`**: Verifies full manifest ownership at `W0`, progressive on-disk presence via
  `--through-card <ID>` through **`W8-B4`** (`W0..W8-B4`), and full `1:1` on-disk equality at **`W8-C1+`** (`10`
  waves `W0..W9`, `65` cards: `W8` prep + `W9` validation-only `0`-edit gate).
- **`#![forbid(unsafe_code)]` & `fuzz/` Isolation**:
  - `[workspace.lints.rust] unsafe_code = "forbid"` plus `#![forbid(unsafe_code)]` in the top `30` lines of every
    workspace crate root and test root (`0` first-party `unsafe` blocks).
  - `fuzz/` (`edition = "2021"`, excluded): `fuzz_targets/*.rs` apply `#![forbid(unsafe_code)]` if the W0 probe
    confirms `libfuzzer_sys::fuzz_target!` compiles clean; otherwise only that macro omits `#![forbid]` while
    `xtask check` (`fuzz-unsafe`) bans explicit `unsafe` tokens across `100%` of `fuzz/**/*.rs`.
- **`0` First-Party `build.rs` & `0` Native Linux `-sys` Build Scripts**: `build-rs-ban` bans `build.rs` and
  `[package] build =` across workspace crates and `fuzz/Cargo.toml`. Transitive crates `nix`, `libc`, `serde`,
  `serde_json`, `thiserror`, and `memoffset` ship standard upstream Rust build scripts in `vendor/`, with **`0`**
  Linux native C/C++ `-sys` build scripts (only `libfuzzer-sys` links C++ in W8 excluded `fuzz/`; see §3).
- **Zero-Panic `[workspace.lints.clippy]` Deny List**: `all`, `unwrap_used`, `expect_used`, `panic`, `unreachable`,
  `todo`, `unimplemented`, `indexing_slicing`, `print_stdout`, `print_stderr` = `"deny"`.
- **`clippy.toml` `disallowed-types` & `disallowed-methods`**:
  - **Types**: `OnceLock`, `LazyLock`, `Cell`, `UnsafeCell`, `Rc`, `Once`, `Condvar`, `Arc`, `Mutex`, `RwLock`,
    `Atomic*`, `tokio::sync::Semaphore`, `tokio::task::LocalSet`.
  - **Methods**: `std::fs::File::sync_all`, `std::fs::File::sync_data`, `std::thread::spawn`,
    `std::thread::Builder::spawn`, `tokio::sync::mpsc::unbounded_channel`, `tokio::spawn`, `tokio::task::spawn`,
    `tokio::task::JoinSet::spawn`, `tokio::task::spawn_blocking`.

## 2. All `12` `xtask check` Rules

`cargo xtask check` enforces these `12` static rules across `crates/`, `xtask/`, `fuzz/`, and `rewrite-plan/`:

| # | Rule | Enforced Invariant |
|---:|---|---|
| 1 | `lines-rs` | `.rs` hard fail `>300`L, warn `>260`L across `crates/`, `xtask/`, `fuzz/` |
| 2 | `lines-md` | `.md` hard fail `>300`L or `>120` chars/line across `rewrite-plan/` |
| 3 | `forbid-unsafe` | `#![forbid(unsafe_code)]` in top `30`L of workspace crate/test roots + `0` `unsafe` |
| 4 | `fuzz-unsafe` | Bans explicit `unsafe` tokens across `100%` of `fuzz/**/*.rs` |
| 5 | `clippy-allow-audit` | Bans `static mut`; restricts `disallowed_*` & `print_*` allows to exact allowlist |
| 6 | `build-rs-ban` | Bans first-party `build.rs` & `[package] build =` across workspace + `fuzz/Cargo.toml` |
| 7 | `dead-code-ban` | Bans `allow/expect(dead_code)` and `cfg_attr(..., dead_code)` |
| 8 | `no-stubs` | Scans raw text for `"phase-a"`, `TO`+`DO`, `FIX`+`ME`, `todo!`, `unimplemented!` (2 exempt) |
| 9 | `engine-dag` | `13`-mod `ENGINE_RULES` DAG, `lib.rs` exports, `peer::utp` isolation, no `super::super::` |
| 10 | `codec-purity` | Bans `tokio`, `std::fs`, `std::net`, `std::process`, `nix` inside `crates/tr-codec/src/` |
| 11 | `non-rust-list` | Fails on tracked non-`.rs`/`.md` outside `31`-file allowlist + immutable dirs |
| 12 | `engine-boundary` | Outside `tr-engine`/`tr-harness`, only top-level `tr_engine::*` imports allowed |

- **`no-stubs` & `engine-boundary` Details**: `no-stubs` scans **raw source text** across `crates/`, `xtask/`, `fuzz/`
  (exempting ONLY `xtask/src/rules_safety.rs` and `xtask/src/check_tests.rs`). `engine-boundary` blocks callers such as
  `transmission-daemon` from importing `#[doc(hidden)]` `tr_engine` submodules.

- **Exact `clippy-allow-audit` File Allowlist** (every `Arc` is encapsulated in a `Clone` newtype in the `4` `tr-engine`
  files + `rpc/gate.rs` below so callers never import `std::sync::Arc`; `engine-dag` parses via `xtask/src/lexer.rs`):
  - `crates/tr-engine/src/log.rs` (`LogRing(Arc<...>)`, `Mutex`, `Atomic*`),
  - `crates/tr-engine/src/seams/mod.rs` + unit/integ tests (`ManualClock(Arc<...>)`, `HookRecorder(Arc<...>)`,
    `Mutex`, `Atomic*`),
  - `crates/tr-engine/src/disk/open_files.rs` (`SharedFd(Arc<File>)`),
  - `crates/tr-engine/src/net/tls.rs` (`SharedTlsConfig(Arc<ClientConfig>)`),
  - `crates/tr-engine/src/disk/{lock.rs, relocate.rs}` (`sync_all`, `sync_data`),
  - `crates/transmission-daemon/src/rpc/gate.rs` (`SharedGate(Arc<Mutex<GateState>>)` for `rpc/server.rs` tasks),
  - `crates/tr-engine/src/spawner.rs` (`tokio::spawn`, `JoinSet::spawn`, `spawn_blocking` only; zero `Arc`),
  - `crates/transmission-daemon/src/rpc/server.rs` (`tokio::spawn` for accept/connection tasks),
  - `crates/tr-harness/` (dev QA harness: `Arc`/`Mutex`/`Atomic*`/`tokio::spawn`/`std::thread`),
  - `print_stdout`/`print_stderr`: `xtask/`, `crates/tr-harness/`, and
    `crates/transmission-daemon/src/{main,cli,entrypoint,healthcheck}.rs`.
- **Immutable Excluded Trees (`non-rust-list`)**: `vendor/`, `tools/advisory-db/`, `upstream/`, `rewrite-plan/`
  (incl. `05-waves/task-dag.json`), and `crates/tr-codec/tests/fixtures/`.

## 3. `xtask audit` & Binary / Image Caps

- **Manifest & Feature Policy (`W0-B4`+)**: `W0-B4` checks every `Cargo.toml` for the fixed direct-dep allowlist and
  **zero** `rt-multi-thread` feature; full offline `cargo deny` check starts at `W0-C1` (after `W0-B5` builds
  `vendor/`).
- **Active Linux Graph vs `Cargo.lock`**: Inspects `cargo metadata --format-version 1 --locked --offline` with
  `--filter-platform x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` for **`0` `-sys` / `0` `windows-sys` /
  `0` C/C++ native crates** in active Linux release graphs (with `deny.toml` configuring Linux `[graph] targets`),
  while **separately inventorying** full `Cargo.lock` (`windows-sys` present solely as target-inactive
  `[target.'cfg(windows)'.dependencies]` of `tokio 1.54.1`, never built or linked on Linux).
- **Offline RustSec Audit**: Stages `tools/advisory-db` (RustSec `233155b4025b854c68a4b199c0e32d7fd53291a2`,
  `2026-11-17`) into temp git repo `advisory-db-3157b0e258782691` (`git fetch -q origin main` creates `FETCH_HEAD` per
  `port:scripts/ci-inner.sh:82-96`) + `<temp>/deny.toml` (`db-path`, `disable-yank-checking = true` in `[advisories]`
  of `deny.toml`/`fuzz/deny.toml`) for clean-cache offline:
  `cargo deny --config <temp>/deny.toml --offline --locked check advisories bans licenses`
  (**`0` ignored advisories**, `chrono` banned in `deny.toml`).
- **Provisional W0-Measured Targets (`audit` & `Q-02`)**: **`<=65`** product transitive external crates (`amd64` +
  `arm64`) and **`<=5,500`L** external `unsafe` across `vendor/` (prefer `sha1/2` `force-soft` or safe in-tree SHA if
  exceeded). **`Q-02` waiver**: `ring` fallback explicitly amends the `0`-C audit gate ONLY if triggered at W0
  `tls-floor`.
- **Artifact & `DT_NEEDED` Caps (Final Binding Bars)**: Stripped binary **`<=8.5 MiB`**; `DT_NEEDED` strictly
  glibc-only (`libc.so.6`, `libm.so.6`, `libgcc_s.so.1`, `ld-linux-*.so.*`); `debian:trixie-slim` image **`<=95 MiB`**.
  See [../04-dependencies/supply-chain.md](../04-dependencies/supply-chain.md) for the `31`-file list and SBOM flow.

## 4. Runtime Resource & Hot-Path Budgets (Final Binding Acceptance Bars)

All RSS, thread, FD, timing, and buffer ceilings below are **final binding acceptance bars** verified by `T3`
comparative `bench` and `24h` `soak` (see
[../06-verification/bench-fuzz-soak.md](../06-verification/bench-fuzz-soak.md)):

| Budget | Binding Bar | Allocation / Enforcement Mechanism |
|---|---:|---|
| **RSS (Idle/50t/100t)** | `12 / 44 / 66 MiB` | `0`t idle; `50`t steady xfer (`4M` cache); `100`t/`200`p |
| **OS Threads** | `<= 6` | `1` `current_thread` Tokio reactor + `DiskPool(3)` + `DnsProcPool(2)` |
| **Open FDs** | `<= 346` | `32` `OpenFiles` LRU + `200` peer + `7` listen + `64` RPC + `32` HTTP + `11` base |
| **Cache / BlockPool** | `4 MiB` / `64 MiB` | `4 MiB` steady cache; `64 MiB` non-simultaneous burst `BlockPool` cap |
| **uTP / Upload Credit** | `12 MiB` | `12 MiB` hard burst caps (`peer/utp/mod.rs`, `peer/wire/outbound.rs`) |
| **Payload Caps** | `32 / 64 / 256 MiB` | `32 MiB` RPC body (`413`), `64 MiB` HTTP fetch, `256 MiB` blocklist gunzip |

- **Steady-State `<=66 MiB` RSS vs Burst Ceilings**: The `4 MiB` active write-back cache keeps steady-state Scenario C
  RSS `<=66 MiB`; the `64 MiB BlockPool`, `12 MiB` uTP in-flight cap, and `12 MiB` upload credit cap are
  non-simultaneous hard worst-case burst backpressure ceilings, not simultaneous steady-state allocations.
- **FD Breakdown (`346` Max)**: `32` data files (`MaxOpenFiles = 32U` at `upstream/libtransmission/open-files.h:77`,
  confined `openat` LRU) + `200` peer sockets + `7` listeners (TCP/UDP v4/v6, RPC, LPD, DHT) + `64` RPC connections
  (`DIFF-49`) + `32` outbound HTTP/tracker/webseed fetches + `11` stdio/log/lock/inotify/pipes = `346`.
- **Zero-Copy Hot Path**: Piece and block payloads pass as `bytes::Bytes` and `&[u8]` slices backed by fixed
  `BlockPool` storage with zero per-block `Vec` allocation across `peer/wire/piece_io.rs`, `disk/cache.rs`, and
  `disk/inout.rs` (`FileExt::{read_at, write_at}`).
