# 04.2 Supply Chain, Closed Manifest, SBOM & `tls-floor` (SSOT)

Single source of truth for the closed `31`-file non-Rust manifest, immutable directory exemptions, offline `vendor/`
and per-wave lockfiles, `xtask audit`, `xtask image` + CycloneDX 1.5 `xtask sbom`, `DT_NEEDED` / size caps,
`xtask tls-floor`, and excluded `fuzz/` isolation. See [../04-dependencies.md](../04-dependencies.md) for crate
versions/bans and [../02-architecture/enforcement-budgets.md](../02-architecture/enforcement-budgets.md) for `xtask`.

## 1. Closed `31`-File Non-Rust Manifest (Zero `.sh`/`.py`/`.jq`)

`xtask check` (`non-rust-list`) fails on any tracked non-`.rs`/non-`.md` file outside the immutable exemptions below
and these exact **`31`** files (zero root `rust-toolchain.toml`, zero root `.dockerignore`, zero shell/Python/jq):

| Category (`31` Total) | Count | Exact Paths & Wave Owner |
|---|---:|---|
| **Cargo manifests** | `6` | `Cargo.toml` (W0), `xtask/Cargo.toml` (W0), `crates/tr-codec/Cargo.toml` (W1), |
| *(cont.)* | — | `crates/tr-engine/Cargo.toml` (W2), `crates/transmission-daemon/Cargo.toml` (W6), |
| *(cont.)* | — | `crates/tr-harness/Cargo.toml` (W7) |
| **Lockfiles** | `2` | `Cargo.lock` (W0-B5), `fuzz/Cargo.lock` (W0-B5; re-resolved offline in W8-A1) |
| **Toolchain & lints** | `6` | `.cargo/config.toml` (W0), `rustfmt.toml` (W0), `clippy.toml` (W0), `deny.toml` (W0), |
| *(cont.)* | — | `fuzz/Cargo.toml` (W8), `fuzz/deny.toml` (W8) |
| **Docker & Compose** | `8` | `docker/reference/Dockerfile` (W0), `docker/reference/Dockerfile.dockerignore` (W0), |
| *(cont.)* | — | `docker/daemon/Dockerfile` (W6), `docker/daemon/Dockerfile.dockerignore` (W6), |
| *(cont.)* | — | `docker/daemon/compose.yaml` (W6), `docker/daemon/compose.vpn.yaml` (W6), |
| *(cont.)* | — | `docker/daemon/copy-sources.txt` (W6), `docker/swarm/compose.yaml` (W7) |
| **VCS, CI & license** | `4` | `.gitignore` (W0), `.gitmodules` (W0), `.github/workflows/ci.yml` (W0), `COPYING` (W0) |
| **Static data & corpora** | `5` | `crates/tr-codec/data/public_suffix_list.dat` (W1), |
| *(cont.)* | — | `crates/tr-codec/data/PSL-LICENSE` (W1, `MPL-2.0`), |
| *(cont.)* | — | `crates/tr-harness/data/rpc-corpus.jsonl` (W7), |
| *(cont.)* | — | `crates/tr-harness/data/normalise.json` (W7), `crates/tr-harness/data/allowlist.json` (W7) |

- **Manifest Notes**:
  - `docker/daemon/Dockerfile.dockerignore` (W6): workspace context exclusions for offline W6/W7+ builds are specified
    in [image-rpc-contract.md](../03-current-port/image-rpc-contract.md) §1.1.
  - `docker/daemon/copy-sources.txt` (W6) is read by `xtask/src/image.rs` to compute `source-hash.txt`.
  - `.github/workflows/ci.yml` (W0) executes `cargo xtask ...` calls only.
- **Immutable Directory Exemptions** (checked by `xtask check` `12` rules, `non-rust-list`):
  - `vendor/`: Generated at `W0-B5` for offline `--locked --offline` builds.
  - `tools/advisory-db/`: Offline RustSec snapshot copied/staged in repo at `W0-A1` (`SNAPSHOT 2026-11-17`, commit
    `233155b4025b854c68a4b199c0e32d7fd53291a2`, depth-1 worktree without `.git`); offline `cargo-deny` starts `W0-C1`.
  - `upstream/`: Read-only Transmission 4.1.4 git submodule (`a6d907d9e`).
  - `rewrite-plan/`: Plan documents including `05-waves/task-dag.json`.
  - `crates/tr-codec/tests/fixtures/`: Static binary test fixtures created by `W1-C1`.

## 2. Offline Vendoring & Per-Wave Locks

- **Phase-1 to Phase-2 `.cargo/config.toml`**:
  - `W0-A1` creates phase-1 `.cargo/config.toml` without `vendored-sources` for initial workspace bootstrap (`xtask`),
    setting `[alias] xtask = "run --package xtask --"`.
  - `W0-B5` (`xtask tls-floor`) runs a full-closure probe (including `fuzz/`), populates `vendor/`, generates
    `Cargo.lock` and `fuzz/Cargo.lock`, and updates `.cargo/config.toml` to phase-2 (`[alias] xtask =
    "run --package xtask --locked --offline --"`, `[source.crates-io] replace-with = "vendored-sources"`,
    `[source.vendored-sources] directory = "vendor"`).
  - Unlike `port:.cargo/config.toml`, **no `RUST_TEST_THREADS = "1"`** is forced (`serde_json` `float_roundtrip`
    avoids C `LC_ALL` global locale mutation at `port:crates/libtransmission/src/shim/locale.rs:65`).
- **Per-Wave Offline Lock Resolution**:
  - Every Wave `A` card (`W1-A1`, `W2-A1`, `W6-A1`, `W7-A1`, `W8-A1`) updates workspace or `fuzz/` `Cargo.toml` and
    re-resolves `Cargo.lock` / `fuzz/Cargo.lock` **`--offline`** against `vendor/` (`W8-A1` re-resolves
    `fuzz/Cargo.lock` offline). Every post-W0 build, check, and test runs `--locked --offline`.

## 3. `xtask audit`, License & Advisory Enforcement

`W0-B4` checks the direct-dep allowlist and zero `rt-multi-thread`; full `cargo xtask audit` (offline `cargo deny`)
starts at **`W0-C1`** after `W0-B5` populates `vendor/`, and runs at every `T1` gate (`<5s`/`<1s` `T0`/check targets
measured at `W0-C1`; `xtask tier t0 --card ID` fails if `0` tests ran):
- **Offline `cargo-deny` (Temp Git Staging)**: Stages `tools/advisory-db` (`SNAPSHOT 2026-11-17`, commit
  `233155b4025b854c68a4b199c0e32d7fd53291a2`) into temp git repo `advisory-db-3157b0e258782691` (`git fetch -q origin
  main` creates `FETCH_HEAD` per `port:scripts/ci-inner.sh:82-96`) + `<temp>/deny.toml` (`db-path`), then runs
  `cargo deny --config <temp>/deny.toml --offline --locked check advisories bans licenses` (`db-urls = []`,
  `disable-yank-checking = true` in `[advisories]` of `deny.toml` and `fuzz/deny.toml`, Linux `[graph] targets`).
  - **`0` ignored advisories**: `deny.toml` sets **`ignore = []`** (removing `port`'s `RUSTSEC-2024-0436` `paste`
    waiver) and explicitly bans `chrono`, `flate2`, `url`, `reqwest`, `quick-xml`, `rc4`, `publicsuffix`, `jiff`,
    `rustix`, `wide-integer`, `ipnet`, `webpki-roots`, and `rustls-pemfile` (explicit names only; `xtask audit`'s
    `cargo metadata` Linux-graph check enforces `0` `-sys`-suffixed crates on active Linux release graphs).
- **Active Linux Graph vs Full `Cargo.lock` Inventory**: Inspects `cargo metadata --format-version 1 --locked
  --offline --filter-platform` for `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` to verify **`0`
  `-sys`-suffixed**, **`0` `windows-sys`**, and **`0` C/C++ native crates** in active Linux release graphs, while
  **separately inventorying** full `Cargo.lock` (`windows-sys` present solely as target-inactive
  `[target.'cfg(windows)'.dependencies]` of `tokio 1.54.1`, never built or linked on Linux).
- **Direct-Dep Allowlist & Runtime Gate**: Verifies every `Cargo.toml` direct dependency sits inside the fixed
  allowlist and rejects `tokio` feature `rt-multi-thread`.
- **Provisional W0 Crate & `vendor/` Unsafe Caps**: Targets **`<=65`** product transitive external crates (`amd64` +
  `arm64`, excluding dev-only `nix/{sched,mount}` in `tr-harness`—`mount` enables `uio` with `0` new external crates
  while product `tr-engine` omits `uio`/`sched`/`mount`; `memoffset 0.9.1` is pulled by product `nix/socket`),
  **`<=5,500`L** external `unsafe` across `vendor/`, **`0`** `-sys` crates on Linux, **`0` first-party `build.rs`**
  files (noting `nix`/`libc`/`serde`/`serde_json`/`thiserror`/`memoffset` ship standard upstream Rust `build.rs` in
  `vendor/`, with **`0` Linux `-sys` C/C++ build scripts**), and **`0`** first-party `unsafe` blocks.

## 4. `xtask image`, `xtask sbom [--check]`, `DT_NEEDED` & Binary Caps

- **CycloneDX 1.5 SBOM (`xtask image` + `xtask sbom`, zero `jq`)**:
  - `xtask image` builds the `debian:trixie-slim` runtime container (`rust:1.100.0-trixie` builder, `tzdata`,
    `ca-certificates`), reads `docker/daemon/copy-sources.txt` to compute `/usr/share/doc/transmission/source-hash.txt`,
    and copies `COPYING` + `crates/tr-codec/data/PSL-LICENSE` (`MPL-2.0`) to `/usr/share/doc/transmission/`.
  - `xtask image` executes `dpkg-query` inside the runtime container and pipes stdout into `xtask sbom`, which merges
    OS packages with offline `cargo metadata --offline --locked --format-version 1` + `Cargo.lock` checksums to emit
    deterministic CycloneDX 1.5 `/usr/share/doc/transmission/sbom.cdx.json` (zero `jq` / `sbom.jq`).
  - `xtask sbom --check` verifies the generated SBOM matches committed manifest inputs and container packages.
- **Dynamic Linking & Size Caps (`linux/amd64` & `linux/arm64`)**:
  - **`DT_NEEDED` strictly glibc-only**: `libc.so.6`, `libm.so.6`, `libgcc_s.so.1`, `ld-linux-*.so.*` (zero `libssl`,
    `libcrypto`, `libcurl`, `libevent`, `libdeflate`, or `libsystemd`).
  - **Size caps**: Stripped `transmission-daemon` binary **`<=8.5 MiB`**; runtime container image **`<=95 MiB`**.

## 5. `xtask tls-floor` & Excluded `fuzz/` Isolation

- **W0 `xtask tls-floor` (`graviola` CPU Floor & `W0-B5` Host Pre-Stage)**:
  - During `W0-B5` online setup (before offline gates start and `.cargo/config.toml` switches offline), install and
    pre-stage pinned `nightly-2026-11-10` (`rustup toolchain install`), `cargo-fuzz`, and QEMU (`qemu-x86_64`/
    `qemu-aarch64` or native multi-arch builder) into the host/CI builder tools layer alongside `vendor/` and
    `fuzz/vendor/`, then verify readiness so `W0-C1..W9` gates remain 100% offline.
  - Runs the `W0-B5` full-closure probe and verifies `rustls-graviola` (`graviola`) under QEMU for both
    `linux/amd64` and `linux/arm64`: at-floor CPUs complete TLS handshakes; below-floor CPUs return clean
    `EngineError::TlsCpuFloor` from `tr-engine::net::tls` startup probe with zero `SIGILL`.
  - **Fallback (`Q-02`, `ring`)**: `ring >= 0.17.12` (fixes `RUSTSEC-2025-0009`, C+asm) is permitted ONLY via an
    explicit W0 ADR waiver (explicitly amending the `0`-C audit gate only if triggered at W0 `tls-floor`) if target
    CPUs fail `graviola`.
- **Excluded `fuzz/` Boundary (`W0..W9`)**:
  - `[workspace] exclude = ["fuzz"]` goes in **`W0-A1` root `Cargo.toml`**, while `fuzz/Cargo.toml` (`edition =
    "2021"`, `publish = false`, path dep `../crates/tr-codec` only) activates in **`W8-A1`** (alongside `T3` drivers;
    `W9` is the validation-only `0`-edit `T3` gate). `libfuzzer-sys` (`cc` C++ libFuzzer) and `arbitrary` are
    pre-vendored at `W0-B5` for offline `fuzz/Cargo.lock` but never built or linked into product workspace or image.
  - `fuzz/Cargo.toml` and `fuzz/deny.toml` (`tools/advisory-db/`, `0` ignores) stay inside the `31`-file allowlist;
    `fuzz/Cargo.lock` is pre-created in `W0-B5` and re-resolved offline in `W8-A1`.
  - `fuzz_targets/*.rs` keep `#![forbid(unsafe_code)]` if `libfuzzer_sys::fuzz_target!` compiles clean at the W0
    probe; otherwise they omit `#![forbid]` ONLY for that macro while `xtask check` (`fuzz-unsafe`) bans explicit
    `unsafe` tokens across `100%` of `fuzz/**/*.rs`.
