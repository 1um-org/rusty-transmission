# 06. Verification Architecture & Invariant Assignment

This document is the **SSOT** for the 4-tier verification architecture (`T0..T3`) and single-tier invariant
ownership. All gates run via **`cargo xtask tier <t0|t1|t2|t3> [--card <ID>]`**. There are **0 optional workspace
Cargo features** (all checks run in the single default workspace configuration), and both `linux/amd64` and
`linux/arm64` execute identical `T1..T3` gates with **0 `arm64` skips**.

## Sub-Document Navigation

| Document | SSOT Scope |
|---|---|
| [upstream-differential.md](06-verification/upstream-differential.md) | `58` suites (`544`), `difftest`, `rpc-diff` |
| [swarm-smoke-privacy.md](06-verification/swarm-smoke-privacy.md) | `52`-scen `swarm`, `docker-smoke`, `V1..V8` |
| [bench-fuzz-soak.md](06-verification/bench-fuzz-soak.md) | `amd64`/`arm64` `bench`, `13` fuzz, `24h` soak, Sintel |
| [ci-gates.md](06-verification/ci-gates.md) | `xtask tier`/`audit`/`tls-floor`/`sbom`/`image` |
| [tests-assets.md](01-upstream/tests-assets.md) | Upstream `58` suites (`544` cases), `22`+`14` assets |

## 6.1 4-Tier Verification Matrix (`T0..T3`)

| Tier | Cadence / Owner | Target | Scope (`cargo xtask tier <t0\|t1\|t2\|t3> [--card <ID>]`) |
|---|---|---|---|
| **T0** | Per Card (`Wn-A/B/C`) | `<=5s` (`W0-C1`) | `fmt`, `clippy --all-targets`, `test`, `check`, `check-dag` |
| **T1** | Commit & wave exit | `<=60s` (`W0-C1`) | Workspace `fmt`/`clippy`/`test`, `xtask`, `W7+` diff |
| **T2** | Subsystem / wave gate | `2-8m` (targeted) | `W0-B5/C1`, `W2-C1`, `W5-C1`, `W6-C1`, `W7-C1` suites |
| **T3** | Release (`W9-C1`) | `>=24h` (`0` edits) | `13` fuzz (`>=1M`), `24h` soak, `bench`; user Sintel |

### Tier Scope, Wave Triggers & Exclusion Rationale

- **`T0` (`<=5s` per card, measured at `W0-C1` baseline)**:
  - Runs `cargo fmt --check`, `cargo clippy -p <crate> --all-targets -- -D warnings`,
    `cargo test -p <crate> <card_filter>`, `cargo xtask check`, and `cargo xtask check-dag --through-card <ID>`
    (`W0..W7` progressive prefix, `W8+` `1:1`).
  - `cargo xtask tier t0 --card <ID>` **fails if `0` tests executed on a `cargo test` card**; cards without
    standalone `*_tests.rs` files carry **inline `#[cfg(test)] mod tests`** (`<=225`L) across **`12` files
    (`xtask/src/rules_lines.rs` + `11` other `xtask`/`tr-harness` modules)** so `tier t0 --card <ID>` never runs `0`
    tests.
  - `--locked --offline` activates at `W0-B5`/`W0-C1` once `W0-B5` writes `Cargo.lock`, `vendor/`, and phase-2
    `.cargo/config.toml`.
- **`T1` (`<=60s` commit & wave exit, measured at `W0-C1` baseline)**:
  - Runs workspace `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`,
    `cargo test --workspace --locked --offline` (`0` skips, parallel `EngineSeams`), `cargo xtask check`,
    `cargo xtask check-dag` (`W0` manifest, `--through-card <ID>` mid-stream, full equality at `W8+`), and
    `cargo xtask audit` (`W0-B4`: fixed direct-dep allowlist + `0` `rt-multi-thread`; **`W0-C1+`** after `W0-B5` creates
    `vendor/`: full offline `cargo-deny` using staged `advisory-db-3157b0e258782691`, `vendor/` check, and
    `cargo metadata --filter-platform` for `0` Linux `-sys`/`windows-sys`).
  - `W7+` adds fast `tr-harness difftest --all` (`58` suites) and `tr-harness rpc-diff --inject-diff` (`exit 1`).
  - `W8+` (`W8-C1`) adds `cargo check --manifest-path fuzz/Cargo.toml --locked --offline`, offline `cargo deny` on
    `fuzz/`, and `soak` unit smoke.
- **`T2` (`2-8m`, targeted triggers owned by `W0-B5`/`W0-C1`, `W2-C1`, `W5-C1`, `W6-C1`, `W7-C1`)**:
  - `W0-B5`/`W0-C1` (or TLS/`vendor/`/`Cargo.lock` change): `cargo xtask tls-floor` (`amd64` + `arm64` QEMU) + C++
    `4.1.4` oracle image build.
  - `W2-C1` (or `disk/` change): `cargo test -p tr-engine --test disk_cross_open --locked --offline`.
  - `W5-C1` (or `session/`/`privacy` change): `verify_resume`, `shutdown_barrier` (sync `#[test]` w/ `current_thread`
    `Runtime` proving `Engine::close(deadline)` + caller `runtime.shutdown_timeout(remaining)` exits `<=8.0s` under
    stalled-DNS `spawn_blocking` before dropping `ConfigLock`), and `privacy_profiles`.
  - `W6-C1` (or `transmission-daemon/`/`docker/`/`xtask/{sbom,image}` change): `6` daemon integration tests +
    `cargo xtask image` (`<=95M`/`<=8.5M`, glibc `DT_NEEDED`) + `cargo xtask sbom --check`.
  - `W7-C1` (PR & release, `0` edits): `difftest`, dual-profile `rpc-diff` (`2,944` reqs), `disk-compat`
    (`--entrypoint /usr/local/bin/transmission-daemon`), `52`-scen `swarm`, `docker-smoke`, and `privacy-netns`
    (`V1..V8`).
  - **Why excluded from `T1`**: QEMU emulation, multi-arch Docker/SBOM builds, `fsync` disk/shutdown suites, `unshare`
    netns packet capture, C++ oracle swarms, and `2,944`-req RPC take `2-8m` per subsystem and break `<60s` commit
    feedback while `T1` already catches unit, codec, and wire regressions.
- **`T3` (release-only `W9-C1`, `0` file edits)**:
  - `cargo xtask tier t3`: `13` `tr-fuzz` targets (`nightly-2026-11-10`, `-seed=20261115`, `>=1,000,000` runs each, `0`
    crashes), `24h` in-process `tr-engine` `soak` over `UdpMode::Relay`, and `7`-run `amd64`+`arm64` comparative
    `bench`.
  - Manual user-only `tr-harness real-torrent` (`sintel.torrent`, `129,302,391` B) is **`NEVER` executed in CI**.

## 6.2 Single-Tier Non-Duplicated Invariant Ownership Table

Each invariant is assigned **once** to its lowest cost-effective tier (`T0..T3`) with zero overlap.

| Invariant / Parity Target | Tier & Owner | Exact Gate & Pass Criterion |
|---|---|---|
| `fmt`, `clippy`, `forbid(unsafe_code)` | **T0** | `xtask tier t0 --card <ID>` (`-D warnings`, `0`-test fail) |
| *(cont.)* Non-zero `tier t0` coverage | **T0** | `12` inline `#[cfg(test)]` modules (`rules_lines.rs` + `11` others) |
| `<=300`L `.rs`, `<=300`L/`<=120`c `.md`, `fuzz/` | **T0** | `12` `xtask check` rules (`lines-*`, `fuzz-unsafe`) |
| `ENGINE_RULES` DAG, `tr-codec` purity | **T0** | `xtask check` (`engine-dag`, `codec-purity`) |
| `engine-boundary` (outside `tr-engine`/`tr-harness`) | **T0** | Only top-level `tr_engine::*` re-exports allowed |
| `0` stubs (raw-text `no-stubs`) | **T0** | `no-stubs` (exempt `xtask/src/{rules_safety,check_tests}.rs`) |
| `0` `build.rs`, `0` dead-code, allowlist `#[allow]` | **T0** | `xtask check` (`build-rs-ban`, `clippy-allow-audit`) |
| `F-1` SOCKS, `F-25` UPnP IP, `ToSocketAddrs` | **T0** | `cargo test -p tr-engine <filter>` (`0` skips) |
| `A12-B8`, `A05-B10/11/12`, `UB-*`, `BEP 27`, `env_clear` | **T0** | `cargo test -p <crate> <filter>` (`50s`, `1402`) |
| Workspace `fmt`/`clippy`/`test`, `task-dag`, `31` | **T1** | `tier t1` (`check`, `check-dag [--through-card <ID>]`) |
| *(cont.)* `check-dag` (`T0`/`T1`) stages | **T1** | `W0` manifest, `W0..W7` prefix in `T0`/`T1`, `W8+` `1:1` |
| Direct-dep allowlist, `0` `rt-multi-thread` | **T1** `W0-B4` | `xtask audit` (allowlist, no `chrono`) |
| `0` Linux `-sys`/`windows-sys`, `vendor/` | **T1** `W0-C1+` | `xtask audit` (`--filter-platform`, `vendor/` check) |
| `0` RustSec (`0` ignored), `cargo-deny` | **T1** `W0-C1+` | `xtask audit` (staged `advisory-db-3157b0e258782691`) |
| `58` suites (`59` `.cc`, `544`, `22`+`14`), MSE wire | **T1** `W7+` | `tr-harness difftest --all` (`0` skips) |
| `rpc-diff` neg control, `fuzz/Cargo.toml` lint | **T1** `W7/W8+` | `rpc-diff --inject-diff` (`exit 1`); `fuzz/` |
| `graviola` floor (`amd64`+`arm64`, `TlsCpuFloor`) | **T2** `W0-B5/C1` | `xtask tls-floor` (pass/err, `0` `SIGILL`) |
| `openat`, `F_OFD_SETLK`, `.move.pending` | **T2** `W2-C1` | `cargo test -p tr-engine --test disk_cross_open` |
| Verify/resume, `<=8.0s` stop (stalled-DNS test) | **T2** `W5-C1` | `verify_resume`, `shutdown_barrier` |
| `8`-vector `UpstreamCompat` vs `VpnStrict` | **T2** `W5-C1` | `cargo test -p tr-engine --test privacy_profiles` |
| Image (`<=95M`/`<=8.5M`, `DT_NEEDED`, SBOM, `PSL`) | **T2** `W6-C1` | `xtask image` + `xtask sbom --check` |
| `PUID`/`PGID`, `TR_SETTING_*`, `0o600`, `401`, `404` | **T2** `W6-C1` | `6` `transmission-daemon` integration suites |
| `24` RPC/`62` sess/`80` tor/`87` cfg (`F-3`/`F-16`) | **T2** `W7-C1` | `rpc-diff` (`2,944`, `D-19090` `29` cls) |
| `{<40-hex><salt>}`, `dht.dat` (`0`/`>=40`), `F-17` | **T2** `W7-C1` | `disk-compat` |
| *(cont.)* C++ oracle `--entrypoint` binary path | **T2** `W7-C1` | `--entrypoint /usr/local/bin/transmission-daemon` |
| `52`-scen `swarm`, `hyper` RPC, `V1..V8` | **T2** `W7-C1` | `tr-harness` `swarm`, `docker-smoke`, `privacy-netns` |
| `13` fuzz (`>=1M`, `0` crash), `24h` `Relay` soak | **T3** `W9-C1` | `xtask tier t3` (`nightly-2026-11-10`, `soak`) |
| `amd64`+`arm64` `bench` (`12/44/66M`, `<=6t`, `346`) | **T3** `W9-C1` | `bench --runs 7` (`<=1.15x`, `dh768<=0.25`) |
| Public swarm (`sintel.torrent`, `129,302,391` B) | **T3** `W9-C1` | User `real-torrent` (`NEVER` CI, SHA-256) |

## 6.3 Wave Exit Gate Mapping (`W0..W9`, `10` Waves)

See [05-waves.md](05-waves.md) and [task-dag.md](05-waves/task-dag.md) for the `65` Task Cards (`9A+45B+11C`, `257`
`.rs` + `31` non-Rust), and [ci-gates.md](06-verification/ci-gates.md) for exact commands.

| Wave | Required Exit Gates (`linux/amd64` + `linux/arm64` for `T1..T3`) |
|---|---|
| **W0** | `T0` (`W0-A1..C1`) + `T1` (`xtask check/check-dag/audit`) + `T2` (`tls-floor` QEMU, oracle, baseline) |
| **W1** | `T0` (`W1-A1..C2`) + `T1` (`codec-purity`, `10` `.rs` in `tests/` = `common` + `9` parity integ suites) |
| **W2** | `T0` (`W2-A1..C1`) + `T1` + `T2` (`disk_cross_open.rs`) |
| **W3** | `T0` (`W3-A1..C1`) + `T1` (`tracker_local`, `dht_local`, `portmap_ssrf`, `webseed_redirect`) |
| **W4** | `T0` (`W4-A1..C1`) + `T1` (`peer_handshake_mse`, `utp_loopback`) |
| **W5** | `T0` (`W5-A1..C1`) + `T1` + `T2` (`verify_resume`, `shutdown_barrier`, `privacy_profiles`) |
| **W6** | `T0` (`W6-A1..C1`) + `T1` + `T2` (`6` daemon integ + `xtask image` + `xtask sbom --check`) |
| **W7** | `T0` (`W7-A1..B4`) + `T1` (`difftest`/`--inject-diff`) + `T2` (`W7-C1` `0`-edit `swarm`/`privacy-netns`) |
| **W8** | `T0` (`W8-A1..C1`) + `T1` (`W8-C1`: `fuzz/Cargo.toml` offline check/deny, `soak` smoke, full `check-dag`) |
| **W9** | `T0..T2` + `T3` (`W9-C1`, `0` edits: `tier t3` `13` fuzz `>=1M`, `24h` `soak`, `bench`; manual Sintel) |
