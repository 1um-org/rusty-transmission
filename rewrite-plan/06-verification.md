# 06. Verification Architecture & Invariant Assignment

This document is the **SSOT** for the 4-tier verification architecture (`T0..T3`) and single-tier invariant
ownership. All gates run via **`cargo xtask tier <t0|t1|t2|t3> [--card <ID>] [--milestone <w0|w2..w7>]
[--port-image <ref>|--waive-port-bench]`** (`--port-image` defaults to `rusty-transmission/port:ab9000611`). There are
**0 optional workspace Cargo features** (all checks run in the single default workspace configuration), and both
`linux/amd64` and `linux/arm64` execute identical `T1..T3` gates with **0 `arm64` skips**.

## Sub-Document Navigation

| Document | SSOT Scope |
|---|---|
| [upstream-differential.md](06-verification/upstream-differential.md) | `58` suites (`544`), `difftest`, `rpc-diff` |
| [swarm-smoke-privacy.md](06-verification/swarm-smoke-privacy.md) | `52`-scen `swarm`, `docker-smoke`, `V1..V8` |
| [bench-fuzz-soak.md](06-verification/bench-fuzz-soak.md) | `amd64`/`arm64` `bench`, `13` fuzz, `24h` soak, Sintel |
| [ci-gates.md](06-verification/ci-gates.md) | `xtask tier`/`audit`/`tls-floor`/`sbom`/`image` |
| [tests-assets.md](01-upstream/tests-assets.md) | Upstream `58` suites (`544` cases), `22`+`14` assets |

## 6.1 4-Tier Verification Matrix (`T0..T3`)

| Tier | Cadence | Target | Scope (`tier [--card] [--milestone] [--port-image <ref>\|--waive-port-bench]`) |
|---|---|---|---|
| **T0** | Per Card (`Wn-A/B/C`) | `<=5s` (`W0-C1`) | `fmt`, `clippy --all-targets`, `test`, `check`, `check-dag` |
| **T1** | Commit & wave exit | `<=60s` (`W0-C1`) | `--lib --bins`, `tr-codec --tests`, `xtask`, `W7+` diff |
| **T2** | Subsystem / wave gate | `2-8m` (targeted) | `W0-B5/C1`, `W2..W7-C1` `tr-engine`/`daemon`/`tr-harness` |
| **T3** | Release (`W9-C1`) | `>=24h` (`0` edits) | `13` fuzz (`>=1M`), `24h` soak, `bench`; user Sintel |

### Tier Scope, Wave Triggers & Exclusion Rationale

- **`T0` (provisional `<=5s` per card, measured at `W0-C1` baseline)**:
  - Runs `cargo fmt --check`, `cargo clippy -p <crate> --all-targets -- -D warnings`,
    `cargo test -p <crate> <card_filter>`, `cargo xtask check`, and `cargo xtask check-dag --through-card <ID>`
    (`W0..W8-B4` progressive prefix, `W8-C1+` `1:1`). Phase-C cards (`W1-C1/C2`, `W2-C1..W6-C1`) run ALL suites owned by
    that card (`verify_t0` runs the card's full suite list).
  - `cargo xtask tier t0 --card <ID>` **fails if `0` tests executed on a `cargo test` card**; cards without
    standalone `*_tests.rs` files carry **inline `#[cfg(test)] mod tests`** (`<=225`L) across **`13` files
    (`xtask/src/rules_lines.rs` + `12` other `xtask`/`tr-harness` modules)** so `tier t0 --card <ID>` never runs `0`
    tests.
  - `--locked --offline` activates at `W0-B5`/`W0-C1` once `W0-B5` online setup installs/pre-stages
    `nightly-2026-11-10`, `cargo-fuzz`, and `qemu-x86_64`/`qemu-aarch64` (or native builders) into the builder/CI
    tools layer, pre-fetches `fuzz/vendor/`, and writes `Cargo.lock`, `vendor/`, and phase-2 `.cargo/config.toml`
    (`[alias] xtask = "run --package xtask --locked --offline --"`).
- **`T1` (provisional `<=60s` commit & wave exit, measured at `W0-C1` baseline — zero T1/T2 overlap)**:
  - Runs workspace `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`,
    `cargo test --workspace --lib --bins --locked --offline` + `cargo test -p tr-codec --tests --locked --offline`
    (`0` skips, parallel `EngineSeams`), `cargo xtask check`, `cargo xtask check-dag` (`W0` manifest,
    `W0..W8-B4` `--through-card <ID>`, full equality at `W8-C1+`), and `cargo xtask audit` (`W0-B4`: fixed direct-dep
    allowlist + `0` `rt-multi-thread`; **`W0-C1+`** after `W0-B5` creates `vendor/`: full offline `cargo-deny` using
    staged `advisory-db-3157b0e258782691`, `vendor/` check, provisional `<=65` crates / `<=5.5k` unsafe, and
    `cargo metadata --filter-platform` for `0` Linux `-sys`/`windows-sys`).
  - `W7+` adds fast `tr-harness difftest --all` (`58` suites) and `tr-harness rpc-diff --inject-diff` (`exit 1`).
  - `W8-C1+` adds `cargo check --manifest-path fuzz/Cargo.toml --locked --offline`, offline `cargo deny` on
    `fuzz/`, and `soak` unit smoke.
- **`T2` (`2-8m`, targeted triggers owned by `W0-B5`/`W0-C1`, `W2-C1..W7-C1` — zero T1/T2 overlap)**:
  - `W0-B5`/`W0-C1` (or TLS/`vendor/`/`Cargo.lock` change): `W0-B5` online setup (`tls-floor --build-oracle` /
    `cargo xtask tier t2 --milestone w0`, `amd64` + `arm64` QEMU) builds BOTH
    `rusty-transmission/reference:4.1.4` (`docker/reference/Dockerfile`) AND `rusty-transmission/port:ab9000611`
    (`detached git worktree` of `ab9000611` with `upstream/` @ `a6d907d9e`, since `port:docker/daemon/Dockerfile`
    copies `upstream/{third-party,web/public_html}` and `upstream` is a gitlink, via `docker build --build-arg`
    `GIT_COMMIT=ab90006112d72e49cbbc2ffedbdd89f549486b93 --build-arg GIT_DIRTY=false -f docker/daemon/Dockerfile`
    `-t rusty-transmission/port:ab9000611 .`), so `W6` never clobbers the pinned baseline, cached by local OCI digest.
  - `W2-C1` (or `disk/` change): `cargo test -p tr-engine --test disk_cross_open --locked --offline`.
  - `W3-C1` (or `net/`/`discovery/` change): `cargo test -p tr-engine --test tracker_local --test dht_local --test
    portmap_ssrf --test webseed_redirect --locked --offline`.
  - `W4-C1` (or `peer/` change): `cargo test -p tr-engine --test peer_handshake_mse --test utp_loopback --locked
    --offline`.
  - `W5-C1` (or `session/`/`privacy` change): `verify_resume`, `shutdown_barrier` (sync `#[test]` proving `<=8.0s`
    stalled-DNS `ConfigLock` shutdown lifecycle per [concurrency-storage.md](02-architecture/concurrency-storage.md)
    §5.2), and `privacy_profiles`.
  - `W6-C1` (or `transmission-daemon/`/`docker/`/`xtask/{sbom,image}` change): `transmission-daemon` (`6` `--test`
    suites) + `cargo xtask image` (`<=95M`/`<=8.5M`, glibc `DT_NEEDED`) + `cargo xtask sbom --check`.
  - `W7-C1` (PR & release, `0` edits): dual-profile `rpc-diff --profiles both` (`2,944` reqs), `disk-compat`
    (`--entrypoint /usr/local/bin/transmission-daemon`), `52`-scen `swarm`, `docker-smoke`, and `privacy-netns`
    (`V1..V8`).
  - **Why excluded from `T1`**: QEMU emulation, multi-arch Docker/SBOM builds, loopback/fsync/shutdown `tr-engine`
    and `transmission-daemon` `--test` suites, 2-network Docker netns packet capture, C++ oracle swarms, and
    `2,944`-req RPC take `2-8m` per subsystem and break `<60s` commit feedback while `T1` covers unit, codec, and
    `difftest` suites.
- **`T3` (release-only `W9-C1`, `0` file edits)**:
  - `cargo xtask tier t3 [--port-image <ref>|--waive-port-bench]` (`--port-image` defaults to
    `rusty-transmission/port:ab9000611`, verifying
    `org.opencontainers.image.revision == ab90006112d72e49cbbc2ffedbdd89f549486b93`; `--waive-port-bench` skips
    `port` columns only under a recorded `Q-09` user release waiver, emits `PORT_BENCH_WAIVED` with `0` files
    written, and exits `0` when remaining bars pass): runs all `13` `tr-fuzz` targets sequentially
    (`nightly-2026-11-10`, `-seed=20261115`, `-runs=1000000`, `0` crashes), where `xtask/src/check.rs` parses
    libFuzzer `stderr` for `Done <N> runs >= 1_000_000` (exit status `0`, multi-target failure propagation across all
    `13` targets); `24h` in-process `tr-engine` `soak` over `UdpMode::Relay`; and `7`-run native `amd64`+`arm64`
    host `bench` — max 3 CV > 5% reruns (4 total attempts; hard-fail exit 1 if 4th attempt exceeds CV > 5%) — against
    **final binding acceptance bars** for C++ `4.1.4` (`<=1.15x` CPU, `>=0.85x` rate) AND `port` @ `ab9000611`
    (`<=1.10x` CPU, `>=0.95x` rate, `<=1.05x` RSS, `<=1.10x` RPC `p95`), plus `12/44/66 MiB` steady-state RSS
    (`4 MiB` active cache vs `64+12+12 MiB` worst-case burst ceilings), `<=6` threads, and `<=346` FDs.
  - Manual user-only `tr-harness real-torrent` (`sintel.torrent`, `129,302,391` B) is **`NEVER` executed in CI**.

## 6.2 Single-Tier Non-Duplicated Invariant Ownership Table

Each invariant is assigned **once** to its lowest cost-effective tier (`T0..T3`) with zero overlap.

| Invariant / Parity Target | Tier & Owner | Exact Gate & Pass Criterion |
|---|---|---|
| `fmt`, `clippy`, `forbid(unsafe_code)` | **T0** | `xtask tier t0 --card <ID>` (`-D warnings`, `0`-test fail) |
| *(cont.)* Non-zero `tier t0` coverage | **T0** | `13` inline `#[cfg(test)]` modules (`rules_lines.rs` + `12` others) |
| `<=300`L `.rs`, `<=300`L/`<=120`c `.md`, `fuzz/` | **T0** | `12` `xtask check` rules (`lines-*`, `fuzz-unsafe`) |
| `ENGINE_RULES` DAG, `tr-codec` purity | **T0** | `xtask check` (`engine-dag`, `codec-purity`) |
| `engine-boundary` (outside `tr-engine`/`tr-harness`) | **T0** | Only top-level `tr_engine::*` re-exports allowed |
| `0` stubs (raw-text `no-stubs`) | **T0** | `no-stubs` (exempt `xtask/src/{rules_safety,check_tests}.rs`) |
| `0` 1st-party `build.rs`, `0` dead-code, allow `#[allow]` | **T0** | `xtask check` (`build-rs-ban`, `clippy-allow`) |
| `F-1` SOCKS, `F-25` UPnP IP, `ToSocketAddrs` | **T0** | `cargo test -p tr-engine <filter>` (`0` skips) |
| `A12-B8`, `A05-B10/11/12`, `UB-*`, `BEP 27`, `env_clear` | **T0** | `cargo test -p <crate> <filter>` (`50s`, `1402`) |
| Workspace `--lib --bins`, `tr-codec --tests` | **T1** | `tier t1` (`fmt`/`clippy`/`check`, `check-dag`) |
| *(cont.)* `check-dag` (`T0`/`T1`) stages | **T1** | `W0` manifest, `W0..W8-B4` prefix in `T0`/`T1`, `W8-C1+` `1:1` |
| Direct-dep allowlist, `0` `rt-multi-thread` | **T1** `W0-B4` | `xtask audit` (allowlist, no `chrono`) |
| `0` Linux `-sys`/`windows-sys`, `vendor/` (prov `65`/`5.5k`) | **T1** `W0-C1+` | `xtask audit` (`--filter-platform`) |
| `0` RustSec (`0` ignored), `cargo-deny` | **T1** `W0-C1+` | `xtask audit` (staged `advisory-db-3157b0e258782691`) |
| `58` suites (`59` `.cc`, `544`, `22`+`14`), MSE wire | **T1** `W7+` | `tr-harness difftest --all` (`0` skips) |
| `rpc-diff` neg control, `fuzz/Cargo.toml` lint | **T1** `W7/W8-C1+` | `rpc-diff --inject-diff` (`exit 1`); `fuzz/` |
| `graviola` floor (`amd64`+`arm64`), oracle | **T2** `W0-B5/C1` | `tls-floor --build-oracle` (`4.1.4`+`port`) |
| `openat`, `F_OFD_SETLK`, `.move.pending` | **T2** `W2-C1` | `cargo test -p tr-engine --test disk_cross_open` |
| Tracker/DHT/UPnP/NAT-PMP/webseed loopback | **T2** `W3-C1` | `tracker_local`, `dht_local`, `portmap_ssrf`, `webseed` |
| TCP/MSE peer exchange, uTP loopback & SACK | **T2** `W4-C1` | `peer_handshake_mse`, `utp_loopback` |
| Verify/resume, `<=8.0s` stop (stalled-DNS test) | **T2** `W5-C1` | `verify_resume`, `shutdown_barrier` |
| `8`-vector `UpstreamCompat` vs `VpnStrict` | **T2** `W5-C1` | `cargo test -p tr-engine --test privacy_profiles` |
| Image (`<=95M`/`<=8.5M`, `DT_NEEDED`), SBOM, `PSL` | **T2** `W6-C1` | `xtask image` + `xtask sbom --check` |
| `PUID`/`PGID`, `TR_SETTING_*`, `0o600`, `401`, `404` | **T2** `W6-C1` | `transmission-daemon` (`6` `--test` suites) |
| `24` RPC/`62` sess/`80` tor/`87` cfg (`F-3`/`F-16`) | **T2** `W7-C1` | `rpc-diff --profiles both` (`2,944`, `29`c) |
| `{<40-hex><salt>}`, `dht.dat` (`0`/`>=40`), `F-17` | **T2** `W7-C1` | `disk-compat` |
| *(cont.)* C++ oracle `--entrypoint` binary path | **T2** `W7-C1` | `--entrypoint /usr/local/bin/transmission-daemon` |
| `52`-scen `swarm`, `hyper` RPC, `V1..V8` | **T2** `W7-C1` | `tr-harness` `swarm`, `docker-smoke`, `privacy-netns` |
| `13` fuzz (`Done>=1M`, fail all), `soak` | **T3** `W9-C1` | `xtask tier t3` (`nightly-2026-11-10`, `24h`) |
| `amd64`+`arm64` `bench` (`4.1.4`+`port`) | **T3** `W9-C1` | `bench --runs 7 [--port-image\|--waive-port-bench]` |
| Public swarm (`sintel.torrent`, `129,302,391` B) | **T3** `W9-C1` | User `real-torrent` (`NEVER` CI, SHA-256) |

## 6.3 Wave Exit Gate Mapping (`W0..W9`, `10` Waves)

See [05-waves.md](05-waves.md) and [task-dag.md](05-waves/task-dag.md) for the `65` Task Cards (`9A+45B+11C`, `258`
`.rs` + `31` non-Rust), and [ci-gates.md](06-verification/ci-gates.md) for exact commands.

| Wave | Required Exit Gates (`linux/amd64` + `linux/arm64` for `T1..T3`) |
|---|---|
| **W0** | `T0` (`W0-A1..C1`) + `T1` (`check/check-dag/audit`) + `T2` (`tls-floor --build-oracle`, `tier t2`) |
| **W1** | `T0` (`W1-A1..C2` full) + `T1` (`codec-purity`, `tr-codec --tests` = `10` `.rs`: `common` + `9` parity) |
| **W2** | `T0` (`W2-A1..C1`) + `T1` (`--lib --bins`, `tr-codec --tests`) + `T2` (`disk_cross_open.rs`) |
| **W3** | `T0` (`W3-A1..C1` full) + `T1` + `T2` (`tracker_local`, `dht_local`, `portmap_ssrf`, `webseed_redirect`) |
| **W4** | `T0` (`W4-A1..C1` full) + `T1` + `T2` (`peer_handshake_mse`, `utp_loopback`) |
| **W5** | `T0` (`W5-A1..C1` full) + `T1` + `T2` (`verify_resume`, `shutdown_barrier`, `privacy_profiles`) |
| **W6** | `T0` (`W6-A1..C1` full) + `T1` + `T2` (`transmission-daemon` `6` `--test` suites, `image`, `sbom --check`) |
| **W7** | `T0` (`W7-A1..B4`) + `T1` (`difftest`/`--inject-diff`) + `T2` (`W7-C1`: `rpc-diff`/`disk-compat`/`swarm`) |
| **W8** | `T0` (`W8-A1..C1`) + `T1` (`W8-C1`: `fuzz/Cargo.toml` offline check/deny, `soak` smoke, full `check-dag`) |
| **W9** | `T0..T2` + `T3` (`W9-C1`, `0` edits: `tier t3` `13` fuzz `>=1M`, `24h` `soak`, `bench`; manual Sintel) |
