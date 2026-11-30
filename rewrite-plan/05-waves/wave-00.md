# Wave 0 (`W0`): Workspace Bootstrap, `xtask`, `audit` & `tls-floor`

## Wave Summary

- **Goal**: Establish workspace root policies, `xtask` (`7` subcommands, `12` static rules, `check-dag`, `audit`,
  `tls-floor`), offline `vendor/` + `Cargo.lock` + `fuzz/Cargo.lock`, `rustls-graviola` QEMU floor (`amd64`/`arm64`),
  C++ `4.1.4` oracle image, and baseline `T0`/`T1`/`check` timings.
- **Depends On**: *(none — root wave)*.
- **Totals**: `11` `.rs` (`1,840`L), `14` non-Rust (`+` immutable `tools/advisory-db/` & `vendor/`),
  `7` cards (`1A + 5B + 1C`).
- **Concurrency / Sub-Layers (`MaxW = 1`)**: Strict linear chain
  `W0-A1 -> W0-B1 -> W0-B2 -> W0-B3 -> W0-B4 -> W0-B5 -> W0-C1` (each card updates `xtask/src/main.rs` or `check.rs`).
- **Wave Exit Gates**:
  - `T0`: `cargo xtask tier t0 --card <ID>` (non-zero inline `#[cfg(test)]` in `W0-A1..B5`, `--offline` at `W0-B5`,
    `--locked --offline` at `W0-C1`).
  - `T1`: `cargo xtask tier t1` (`fmt`, `xtask check`, `xtask check-dag`, full offline `xtask audit` from `W0-C1+`,
    `clippy --workspace --all-targets --locked --offline -- -D warnings`,
    `cargo test --workspace --lib --bins --locked --offline`).
  - `T2`: `cargo xtask tier t2 --milestone w0` (`cargo xtask tls-floor --build-oracle` on `amd64` + `arm64` QEMU,
    verifying/using BOTH `rusty-transmission/reference:4.1.4` and `rusty-transmission/port:ab9000611` built during
    `W0-B5` online setup) (`W0-B5`/`W0-C1`).
- **Main Risks**: [R-01](../07-decisions-risks/risks-questions.md) (`graviola` CPU floor / W0 lock),
  [R-02](../07-decisions-risks/risks-questions.md) (`W0`-measured `<=65` crates, `<=5,500`L `vendor/` `unsafe`, Linux
  `-sys` graph).

---

### `W0-A1` (`W0` / Phase A | Role: `Arch` | LoE: `med`)
- **Depends On**: *(none)*
- **Owns (.rs)**: `xtask/src/main.rs` (`130`L), `xtask/src/check.rs` (`215`L), `xtask/src/rules_lines.rs` (`145`L)
  (`490`L)
- **Owns (non-Rust)**: `Cargo.toml`, `xtask/Cargo.toml`, `.cargo/config.toml`, `rustfmt.toml`, `clippy.toml`,
  `deny.toml`, `.gitignore`, `.gitmodules`, `.github/workflows/ci.yml`, `COPYING`
- **Modifies**: *(none)*
- **Read-Only Inputs**: [02-architecture.md](../02-architecture.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md), [04-dependencies.md](../04-dependencies.md),
  [supply-chain.md](../04-dependencies/supply-chain.md), [06-verification.md](../06-verification.md),
  [ci-gates.md](../06-verification/ci-gates.md)
- **Objective & Edge Cases**: Bootstrap root workspace (`edition = "2024"`, `rust-version = "1.89"`, `resolver = "2"`,
  zero `rust-toolchain.toml`, **`[workspace] exclude = ["fuzz"]`** so `W8-A1` activates `fuzz/` without root
  `Cargo.toml` edits). Stage immutable `tools/advisory-db/` (`233155b4025b854c68a4b199c0e32d7fd53291a2`, depth-1
  worktree sans `.git`). Write `xtask` (`serde_json` only), phase-1 `.cargo/config.toml`
  (`[alias] xtask = "run --package xtask --"`, zero `RUST_TEST_THREADS=1`), `deny.toml` (`disable-yank-checking = true`,
  `ignore = []`, Linux `[graph] targets`), `clippy.toml` `disallowed-*`,
  and `ci.yml` (`rust:1.100.0-trixie`). `check.rs` implements `xtask check` + `tier` runner (dispatching `audit`,
  `tls-floor`, `image`, and `sbom --check` via `std::env::current_exe()` gated on completed cards with zero
  compile-time module imports, plus non-zero test check from `W0-A1` onward); `rules_lines.rs` enforces `.rs <=300`L
  (warn `>260`L), `.md <=300`L/`<=120`c, and `31`-file allowlist, with inline `#[cfg(test)] mod tests`.
- **Verify (T0)**: `cargo test -p xtask rules_lines`

### `W0-B1` (`W0` / Phase B | Role: `Arch` | LoE: `med`)
- **Depends On**: `W0-A1`
- **Owns (.rs)**: `xtask/src/rules_dag.rs` (`155`L), `xtask/src/lexer.rs` (`135`L) (`290`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `xtask/src/check.rs`, `xtask/src/main.rs`
- **Read-Only Inputs**: [02-architecture.md](../02-architecture.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md)
- **Objective & Edge Cases**: Implement `engine-dag`, `engine-boundary`, and `codec-purity` rules over `lexer.rs`
  (strip comments/strings cleanly): validate `13`-mod `ENGINE_RULES` import DAG, `peer::utp` isolation (`seams, net`),
  `super::super::` ban, `#[doc(hidden)]` export boundary outside `tr-engine`/`tr-harness`, and zero I/O crates in
  `crates/tr-codec/src/`. Include inline `#[cfg(test)] mod tests` so `tier t0` runs non-zero tests.
- **Verify (T0)**: `cargo test -p xtask rules_dag`

### `W0-B2` (`W0` / Phase B | Role: `Arch` | LoE: `med`)
- **Depends On**: `W0-B1`
- **Owns (.rs)**: `xtask/src/rules_safety.rs` (`195`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `xtask/src/check.rs`, `xtask/src/main.rs`
- **Read-Only Inputs**: [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [supply-chain.md](../04-dependencies/supply-chain.md)
- **Objective & Edge Cases**: Implement `forbid-unsafe` (top `30`L `#![forbid(unsafe_code)]` on crate/test roots),
  `fuzz-unsafe` (zero `unsafe` tokens across `100%` of `fuzz/**/*.rs`), `clippy-allow-audit` (exact allowlist, zero
  `static mut`), `build-rs-ban` (including `[package] build =` and `fuzz/Cargo.toml`), `dead-code-ban`, and raw-text
  `no-stubs` (`"phase-a"`, `TO`+`DO`, `FIX`+`ME`, `todo!`, `unimplemented!`, exempting only `rules_safety.rs` and
  `check_tests.rs`). Include inline `#[cfg(test)] mod tests`.
- **Verify (T0)**: `cargo test -p xtask rules_safety`

### `W0-B3` (`W0` / Phase B | Role: `Arch` | LoE: `low`)
- **Depends On**: `W0-B2`
- **Owns (.rs)**: `xtask/src/check_dag.rs` (`155`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `xtask/src/main.rs`, `xtask/src/check.rs`
- **Read-Only Inputs**: [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [tree-codec-app.md](../02-architecture/tree-codec-app.md), [tree-engine.md](../02-architecture/tree-engine.md),
  [supply-chain.md](../04-dependencies/supply-chain.md), [task-dag.md](./task-dag.md)
- **Objective & Edge Cases**: Parse [task-dag.json](./task-dag.json) via `serde_json` and enforce the `5` Schema-v2
  `check-dag [--through-card <ID>]` rules: acyclic `depends_on` & `ENGINE_RULES` phase order, `0` overlap across
  `owns_rs U owns_non_rust U modifies` + strict-ancestor `modifies`, full `258`/`44,940`/`31`/`65` manifest union,
  progressive on-disk presence (`W0..W8-B4`), and `1:1` on-disk equality (`W8-C1+`). Update `check.rs` to wire
  `check_dag` into `tier` (before `W0-B3`, `tier t0` runs `fmt`/`clippy`/`test`/`check`). Include inline
  `#[cfg(test)] mod tests`.
- **Verify (T0)**: `cargo test -p xtask check_dag`

### `W0-B4` (`W0` / Phase B | Role: `Arch` | LoE: `med`)
- **Depends On**: `W0-B3`
- **Owns (.rs)**: `xtask/src/audit.rs` (`170`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `xtask/src/main.rs`
- **Read-Only Inputs**: [04-dependencies.md](../04-dependencies.md),
  [supply-chain.md](../04-dependencies/supply-chain.md), [ci-gates.md](../06-verification/ci-gates.md)
- **Objective & Edge Cases**: Implement `cargo xtask audit` and inline `#[cfg(test)] mod tests`. At `W0-B4`
  (pre-`vendor/`), enforce fixed direct-dep allowlist and `0` `tokio/rt-multi-thread` across `Cargo.toml` files; from
  `W0-C1+`, run full offline `cargo deny --config <temp>/deny.toml --offline --locked check advisories bans licenses` by
  staging `tools/advisory-db/` into temp repo `advisory-db-3157b0e258782691` (`git fetch -q origin main` so
  `FETCH_HEAD` exists), inspect `cargo metadata --filter-platform` (`amd64`/`arm64`) for `0` Linux `-sys`/`windows-sys`
  (separately inventorying `Cargo.lock` Windows-only `windows-sys`), and check `W0`-measured `<=65` crates /
  `<=5,500`L `vendor/` `unsafe`.
- **Verify (T0)**: `cargo test -p xtask audit`

### `W0-B5` (`W0` / Phase B | Role: `QA` | LoE: `high`)
- **Depends On**: `W0-B4`
- **Owns (.rs)**: `xtask/src/tls_floor.rs` (`195`L)
- **Owns (non-Rust)**: `Cargo.lock`, `fuzz/Cargo.lock`, `docker/reference/Dockerfile`,
  `docker/reference/Dockerfile.dockerignore`
- **Modifies**: `.cargo/config.toml`, `xtask/src/main.rs`
- **Read-Only Inputs**: [04-dependencies.md](../04-dependencies.md),
  [supply-chain.md](../04-dependencies/supply-chain.md), [ci-gates.md](../06-verification/ci-gates.md),
  [upstream-differential.md](../06-verification/upstream-differential.md),
  [bench-fuzz-soak.md](../06-verification/bench-fuzz-soak.md)
- **Objective & Edge Cases**: Install/pre-stage `nightly-2026-11-10`, `cargo-fuzz`, and `qemu-x86_64`/`qemu-aarch64`
  (or native multi-arch builders) into the builder/CI tools layer during `W0-B5` online setup alongside `vendor/` and
  `fuzz/vendor/` before switching `.cargo/config.toml` offline. Run transient full-closure probe (including `fuzz/`
  `arbitrary` + `libfuzzer-sys` and `#![forbid(unsafe_code)]` macro check) populating immutable `vendor/` and
  `fuzz/Cargo.lock`. Remove transient manifests, switch `.cargo/config.toml` to
  phase-2 `vendored-sources` + `[alias] xtask = "run --package xtask --locked --offline --"`, and run
  `cargo generate-lockfile --offline` for `W0` `members = ["xtask"]` so `W0-C1 --locked` passes. Add C++ `4.1.4` oracle
  `docker/reference/Dockerfile{,.dockerignore}` (`-ffp-contract=off` on `variant-json.cc`). `W0-B5` online setup builds
  BOTH `rusty-transmission/reference:4.1.4` (`docker/reference/Dockerfile`) AND `rusty-transmission/port:ab9000611`
  (`detached git worktree` of `ab9000611` with `upstream/` @ `a6d907d9e` — since `ab9000611`'s Dockerfile copies
  `upstream/{third-party,web/public_html}` and `upstream` is a gitlink):
```sh
docker build --build-arg GIT_COMMIT=ab90006112d72e49cbbc2ffedbdd89f549486b93 \
  --build-arg GIT_DIRTY=false -f docker/daemon/Dockerfile -t rusty-transmission/port:ab9000611 .
```
  Implement `xtask tls-floor` (`--build-oracle` builds/uses `rusty-transmission/reference:4.1.4` and
  `rusty-transmission/port:ab9000611`) to probe `rustls-graviola` directly in the transient (verifying at-floor pass and
  below-floor CPU-floor error wrapped into `EngineError::TlsCpuFloor` in `W3-B2`, `0` `SIGILL`) with inline
  `#[cfg(test)] mod tests`.
- **Verify (T0)**: `cargo test -p xtask tls_floor --offline`

### `W0-C1` (`W0` / Phase C | Role: `QA` | LoE: `med`)
- **Depends On**: `W0-B5`
- **Owns (.rs)**: `xtask/src/check_tests.rs` (`165`L), `xtask/src/rules_tests.rs` (`180`L) (`345`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `xtask/src/main.rs`
- **Read-Only Inputs**: [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [06-verification.md](../06-verification.md), [ci-gates.md](../06-verification/ci-gates.md),
  [task-dag.md](./task-dag.md)
- **Objective & Edge Cases**: Test the `12` rules, `task-dag.json` (`check-dag` `W0..W8-B4` prefix / `W8-C1+` `1:1`),
  and `tier` non-zero test enforcement in `check_tests.rs`/`rules_tests.rs` (`check_tests.rs` exempt in `no-stubs`
  alongside `rules_safety.rs`; zero `check.rs` edit in `W0-C1`). Start full offline `cargo xtask audit` checking the
  `W0` workspace (`advisory-db` staging, Linux `-sys` graph check, and `W0`-measured `<=65`-crate / `<=5,500`L `vendor/`
  `unsafe` targets against `W0-B5`'s full-closure probe/`vendor/`), run `T2` (`cargo xtask tier t2 --milestone w0`:
  `xtask tls-floor --build-oracle` probing `graviola` and using/building BOTH `rusty-transmission/reference:4.1.4` and
  `rusty-transmission/port:ab9000611` from `W0-B5`'s online setup), and measure/record `W0`-measured targets (`<1s`
  `xtask check`, `<=5s` `T0`, `<=60s` `T1`, `<=65` crates, `<=5,500`L `vendor/` `unsafe` on `W0`).
- **Verify (T0)**: `cargo test -p xtask --locked --offline`
