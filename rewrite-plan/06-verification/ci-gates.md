# 06d. CI Gates, Offline Policy & `xtask` Commands

Exact commit, wave-exit, and release commands for `.github/workflows/ci.yml` (`T0..T3`). For the SSOT 4-tier matrix and
invariant ownership, see [../06-verification.md](../06-verification.md); for `clippy.toml` bans and the `12`
`xtask check` rules, see [enforcement-budgets.md](../02-architecture/enforcement-budgets.md); for `31`-file manifest
and `vendor/`, see [supply-chain.md](../04-dependencies/supply-chain.md); for `task-dag.json` and `W7..W9`, see
[task-dag.md](../05-waves/task-dag.md) and [wave-07-09.md](../05-waves/wave-07-09.md).

## 1. CI Environment & Zero-Skip `arm64` Parity

- **Container & Toolchain**: `.github/workflows/ci.yml` pins **`rust:1.100.0-trixie`** (`edition = "2024"`,
  `rust-version = "1.89"`, zero root `rust-toolchain.toml`) and executes `cargo xtask ...` calls only. Post-`W0-B5`
  builds/tests run **`--locked --offline`** against `vendor/` via phase-2 `.cargo/config.toml` (defining
  `[alias] xtask = "run --package xtask --locked --offline --"`; phase-1 omits `--locked --offline`, zero
  `RUST_TEST_THREADS=1` override).
- **`W0-B5` Toolchain & Oracle Pre-Stage (Online Setup)**: Before switching `.cargo/config.toml` offline, `W0-B5`
  installs and pre-stages `nightly-2026-11-10`, `cargo-fuzz`, and `qemu-x86_64`/`qemu-aarch64` (or native builders)
  into the builder/CI tools layer alongside `vendor/`, `fuzz/vendor/`, `Cargo.lock`, and `fuzz/Cargo.lock`, and
  builds BOTH `rusty-transmission/reference:4.1.4` (`docker/reference/Dockerfile`) AND
  `rusty-transmission/port:ab9000611` (`detached git worktree` of `ab9000611` with `upstream/` @ `a6d907d9e` via
  `docker build --build-arg GIT_COMMIT=ab90006112d72e49cbbc2ffedbdd89f549486b93 --build-arg GIT_DIRTY=false -f`
  `docker/daemon/Dockerfile -t rusty-transmission/port:ab9000611 .`).
- **Zero Optional Workspace Features**: There are **0 optional workspace Cargo features** (single default workspace
  configuration — no `--all-features` / `--no-default-features` matrix).
- **Zero `arm64` Skips**: Both **`linux/amd64`** and **`linux/arm64`** execute identical `T1..T3` gates.

## 2. Exact Commands by Tier (`T0..T3`)

### `T0` (Provisional `<=5s` Target Measured at `W0-C1` Baseline, Per Task Card)

```sh
cargo xtask tier t0 --card <ID>
# Fails if 0 tests executed on a cargo test card; --locked --offline at W0-B5/W0-C1:
cargo fmt --check
cargo clippy -p <crate> --all-targets --locked --offline -- -D warnings
cargo test -p <crate> <card_filter> --locked --offline
cargo xtask check                              # post-W0 (provisional <1s at W0-C1)
cargo xtask check-dag --through-card <ID>      # W0..W8-B4 prefix, W8-C1+ 1:1
```

`cargo xtask tier t0 --card <ID>` enforces non-zero test execution (`0`-test fail on any `cargo test` card), backed by
**`13` inline `#[cfg(test)] mod tests` modules (`xtask/src/rules_lines.rs` + `12` other `xtask`/`tr-harness` files,
`<=225`L)** for cards lacking `*_tests.rs`. Phase-C cards (`W1-C1/C2`, `W2-C1..W6-C1`) run ALL suites owned by that
card (`verify_t0` runs the card's full suite list). `cargo xtask check` (provisional `<1s` at `W0-C1`) invokes internal
`cargo` commands with `--locked --offline` post-`W0-B5` without taking those CLI flags.

### `T1` (Provisional `<=60s` Target at `W0-C1`, Commit & Wave Exit — Zero T1/T2 Overlap)

```sh
cargo xtask tier t1 [--card <ID>]   # --card <ID> for W0..W8-B4 mid-stream; omit at W8-C1+
# W0-B4 audit: allowlist + 0 rt-multi-thread; W0-C1+: full audit; W7+ diff; W8-C1+ fuzz/soak:
cargo fmt --check
cargo xtask check
cargo xtask check-dag [--through-card <ID>]   # W0 manifest; W0..W8-B4 --through-card; W8-C1+ full
cargo xtask audit                              # internal --locked --offline post-W0-B5
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --lib --bins --locked --offline
cargo test -p tr-codec --tests --locked --offline                      # W1+
cargo run --locked --offline -p tr-harness -- difftest --all          # W7+
cargo run --locked --offline -p tr-harness -- rpc-diff --inject-diff   # W7+, exit 1
cargo check --manifest-path fuzz/Cargo.toml --locked --offline         # W8-C1+
# Stage fuzz/deny.toml -> <temp>/deny.toml (disable-yank-checking = true):
cargo deny --manifest-path fuzz/Cargo.toml --config <temp>/deny.toml \
  --offline --locked check advisories bans licenses                    # W8-C1+
cargo test -p tr-harness soak --locked --offline                       # W8-C1+
```

### `T2` (`2-8m`, Targeted Subsystem / Wave Gate on `amd64` + `arm64` — Zero T1/T2 Overlap)

`T2` Docker gates (`swarm`, `docker-smoke`, `privacy-netns`) run on a Docker-capable Linux CI runner (or
`rust:1.100.0-trixie` container with mounted `/var/run/docker.sock`) — no userns/seccomp override needed.

Unified trigger: `cargo xtask tier t2 [--milestone <w0|w2..w7>]` (all `--locked --offline`):

| Trigger (`W0..W7` / Subsystem) | Exact Gate Commands |
|---|---|
| `W0-B5`/`W0-C1` (TLS/`vendor/`/`Cargo.lock`) | `cargo xtask tls-floor --build-oracle` / `tier t2 --milestone w0` |
| *(W0-B5 C++ `4.1.4` oracle)* | `docker build -f docker/reference/Dockerfile -t rusty-transmission/reference:4.1.4 .` |
| *(W0-B5 `port`)* | `detached git worktree` (`ab9000611`+`a6d907d9e`) -> `rusty-transmission/port:ab9000611` |
| *(cont. `port` args)* | `--build-arg GIT_COMMIT=ab90006112d72e49cbbc2ffedbdd89f549486b93` (`GIT_DIRTY=false`) |
| `W2-C1` (`disk/`) | `cargo test -p tr-engine --test disk_cross_open --locked --offline` |
| `W3-C1` (`net/`/`discovery/`) | `cargo test -p tr-engine --test tracker_local --test dht_local` |
| *(W3-C1 cont.)* | `--test portmap_ssrf --test webseed_redirect --locked --offline` |
| `W4-C1` (`peer/`) | `cargo test -p tr-engine --test peer_handshake_mse --test utp_loopback --locked --offline` |
| `W5-C1` (`session/`/`privacy`) | `cargo test -p tr-engine --test verify_resume --test shutdown_barrier` |
| *(W5-C1 cont.)* | `--test privacy_profiles --locked --offline` |
| `W6-C1` (`daemon/`/`docker/`/`sbom`) | `cargo test -p transmission-daemon --test cli_flags --test entrypoint` |
| *(W6-C1 cont.)* | `--test healthcheck --test rpc_compat --test rpc_security --test signals --locked --offline` |
| *(W6-C1 cont.)* | `cargo xtask image` && `cargo xtask sbom --check` |
| `W7-C1` (`rpc`/`net`/`harness`) | `tr-harness rpc-diff --profiles both` && `tr-harness disk-compat` |
| *(W7-C1 cont.)* | `tr-harness swarm` && `tr-harness docker-smoke` && `tr-harness privacy-netns` |

### `T3` (Release-Only `W9-C1`, `0` Created/Modified Files, `amd64` + `arm64`)

```sh
cargo xtask tier t3 [--port-image <ref> | --waive-port-bench]
# Pure-Rust runner (xtask/src/check.rs) runs all 13 fuzz targets sequentially:
#   cargo +nightly-2026-11-10 fuzz run <target> -- -seed=20261115 -runs=1000000 \
#     -max_total_time=3600 -timeout=5 -rss_limit_mb=1024 -max_len=16777217
cargo run --release --locked --offline -p tr-harness -- soak --hours 24
cargo run --release --locked --offline -p tr-harness -- bench --runs 7 [--port-image <ref>|--waive-port-bench]
# Manual user-only acceptance (NEVER CI; live public swarm):
cargo run --release --locked --offline -p tr-harness -- real-torrent --torrent sintel.torrent
```

- **Pure-Rust `T3` Fuzz Gate (`xtask/src/check.rs`)**: Invokes all `13` targets (`bencode`, `metainfo`, `magnet`,
  `resume`, `json_rpc`, `compat`, `bt_wire`, `ltep`, `tracker_udp`, `dht_msg`, `blocklist`, `clients`, `wildmat_url`)
  sequentially, captures each target's exit status and **`stderr`**, parses libFuzzer's final `Done <N> runs in ...`
  summary line from **`stderr`**, **hard-fails if exit status != 0 OR summary missing OR `N < 1_000_000`** (catching
  early `-max_total_time` termination), and **propagates every failure across all `13` targets** (unit-tested in
  `xtask/src/check_tests.rs`).
- **Dual-Baseline `bench` & `--waive-port-bench`**: `--port-image <ref>` defaults to `rusty-transmission/port:ab9000611`
  alongside `reference:4.1.4` for both `cargo xtask tier t3` and `tr-harness bench`, verifying OCI label
  `org.opencontainers.image.revision == ab90006112d72e49cbbc2ffedbdd89f549486b93`. Passing `--waive-port-bench`
  (recorded `Q-09` user waiver in [risks-questions.md](../07-decisions-risks/risks-questions.md)) skips ONLY `port`
  columns while keeping C++ `4.1.4` and all absolute final bars binding (`0` arch skips), emits `PORT_BENCH_WAIVED`
  in stdout/JSON referencing `Q-09` (`0` files written), and exits **`0`** when remaining bars pass.

### Complete `tr-harness` Subcommand & CLI Flag Reference

| Subcommand | Supported CLI Flags & Purpose |
|---|---|
| `difftest` | `--all` (`58` suites), `--count <N>` (`3000`), `--seed <N>` (`20261115`), `--session-count <N>` |
| `rpc-diff` | `--profiles <both\|compat\|strict>`, `--inject-diff` (`T1` negative gate, `exit 1`) |
| `disk-compat` | `--profiles <both\|compat\|strict>` (bidirectional C++ `4.1.4` disk/state/lock parity) |
| `swarm`, `docker-smoke`, `privacy-netns` | `52`-scen swarm; smoke (`--local-selftest` in Step 7); Linux `V1..V8` |
| `soak` | `--hours <N>` (`24`, `UdpMode::Relay`) |
| `bench` | `--runs <N>` (7), `--cpus` (2), `--ram-mib` (2048), `--port-image <ref>` \| `--waive-port-bench` |
| `real-torrent` | `--torrent <path>` (manual user-only Sintel), `--local-selftest` (offline internal dry-run) |

## 3. Offline Supply-Chain & `cargo xtask audit` Gate (`F-5`)

- **Command**: `cargo xtask audit` splits enforcement across `W0-B4` (direct-dep allowlist + `0` `rt-multi-thread`) and
  **`W0-C1+` / every `T1`** (full offline `cargo-deny` + `vendor/` + Linux `--filter-platform`, invoking `cargo`/
  `cargo-deny` with `--locked --offline` internally post-`W0-B5`).
- **Clean-Cache Offline RustSec DB**: Stages `tools/advisory-db/` (`SNAPSHOT 2026-11-17`, commit
  `233155b4025b854c68a4b199c0e32d7fd53291a2`) into a throwaway local git repo `advisory-db-3157b0e258782691`
  (`port:scripts/ci-inner.sh:82-96`, `git fetch -q origin main` so `FETCH_HEAD` exists) and runs
  `cargo deny --config <temp>/deny.toml --offline --locked check advisories bans licenses` with
  `db-urls = []`, `disable-yank-checking = true`, and **`ignore = []` (`0` ignored advisories)**.
- **Platform Release-Graph & `-sys` Check**: Inspects `cargo metadata --filter-platform x86_64-unknown-linux-gnu`
  and `aarch64-unknown-linux-gnu` for **`0` Linux `-sys` / `windows-sys`** in release graphs, and inventories
  non-Linux `Cargo.lock` `windows-sys` entries separately.
- **Direct-Dep & Feature Gate**: Verifies every `Cargo.toml` direct dependency sits inside the fixed allowlist, enforces
  **`0` `rt-multi-thread`**, and bans `chrono` plus bloat crates (`flate2`, `url`, `reqwest`, `quick-xml`, `rc4`,
  `publicsuffix`, `jiff`, `rustix`) in `deny.toml`.
- **Provisional W0-Measured Caps**: Targets **`<=65`** product transitive external crates (`amd64` + `arm64`) and
  **`<=5,500`L** external `unsafe` across `vendor/` (`0` first-party `build.rs`, `0` first-party `unsafe`).

## 4. Exact `7` `xtask` Subcommands Reference Table

| Subcommand | Wave / Tier | Enforced Gate & Exact Thresholds (`W0` Targets / `T3` Final Bars) |
|---|---|---|
| `xtask check` | `W0+` / `T0` | `<1s` (`W0-C1`): `12` rules (`F-5`/`19`/`20`, `clippy.toml` `disallowed-*`) |
| `xtask check-dag [--through-card <ID>]` | `W0+` / `T0..T1` | `W0` manifest, `W0..W8-B4` prefix, `W8-C1+` `1:1` |
| `xtask audit` | `W0-B4` / `T1` | `W0-B4`: allowlist/`rt-multi-thread`; `W0-C1+`: `cargo-deny`/`vendor/`/`-sys` |
| `xtask tls-floor [--build-oracle]` | `W0-B5+` / `T2` | W0 probe, QEMU `graviola`, `4.1.4` + `port@ab9000611` |
| `xtask sbom [--check]` | `W6+` / `T2` | Piped `dpkg-query` + `cargo metadata` -> CycloneDX 1.5 (`--check`) |
| `xtask image` | `W6+` / `T2` | `<=95M` image, `<=8.5M` bin, glibc `DT_NEEDED`, `source-hash.txt`, `PSL-LICENSE` |
| `xtask tier <t0\|t1\|t2\|t3>` | `W0+` / `T0..T3` | `0`-test `T0`, `--milestone`, `--port-image\|--waive-port-bench` |
| *(cont.)* `T0`/`T1` `check-dag` | `W0+` / `T0..T1` | `check-dag --through-card <ID>` (`W0..W8-B4`, `W8-C1+` `1:1`) |

- **`check-dag` 3 stages**: Validates `task-dag.json` (`65` cards, `258` `.rs`, `31` non-Rust) via `W0` manifest
  ownership, `--through-card <ID>` (`W0..W8-B4` mid-stream in `T0`/`T1`), and full `1:1` on-disk equality (`W8-C1+`).
- **`F-6` `tls-floor` Parity**: Exercises both `linux/amd64` and `linux/arm64` under QEMU so at-floor CPUs pass and
  below-floor CPUs return clean `EngineError::TlsCpuFloor` with `0` `SIGILL`.
- **`F-19` / `F-5` / `F-20` Coverage**: `xtask check` (`fuzz-unsafe`) scans `100%` of `fuzz/**/*.rs`, while
  `clippy.toml` `disallowed-*` + `12` `xtask check` rules enforce `forbid(unsafe_code)`, `build-rs-ban`,
  `dead-code-ban`, raw-text `no-stubs` (exempting only `xtask/src/{rules_safety,check_tests}.rs`), `engine-dag`,
  `codec-purity`, `engine-boundary` (`tr_engine::*` re-exports only outside `tr-engine`/`tr-harness`),
  `non-rust-list`, and exact `clippy-allow-audit` files.
- **Sub-Document Links**: [upstream-differential.md](./upstream-differential.md) |
  [swarm-smoke-privacy.md](./swarm-smoke-privacy.md) | [bench-fuzz-soak.md](./bench-fuzz-soak.md).
