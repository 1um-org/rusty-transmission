# Final Pure-Rust Rewrite Plan (`transmission-daemon 4.1.4`)

Single-source execution plan for the pure-Rust Linux/Docker drop-in rewrite of `transmission-daemon 4.1.4`
(`upstream/` @ `a6d907d9e` / `port` @ `ab9000611`) on branch `final-rusty-rewrite`. Serves HTTP JSON-RPC 2.0 only
(omitting `public_html` WebUI and `utils/` CLI binaries), ships **`UpstreamCompat`** as the default drop-in profile
with `DIFF-01..77` hardening/safety fixes, and provides opt-in **`VpnStrict`** zero-leak mode behind the external,
out-of-scope **`rusty-vpn-sidecar`** (never modified).

**Priority Hierarchy**:
`Safety & Privacy > Stability & Correctness > Simplicity (KISS/DRY/YAGNI) & Maintainability > Low Resources > Speed`.

## Headline Numbers & Budgets (Reconciled SSOT)

- **Topology**: `5+1` crates (`tr-codec`, `tr-engine`, `transmission-daemon`, `xtask`, `tr-harness`, excl. `tr-fuzz`) —
  [02-architecture.md](02-architecture.md)
- **Source & LOC**: `258` `.rs` / `44,940`L (`<=225`L target, max `240`L, fail `>300`L; `.md <=300`L/`<=120`c) —
  [tree-engine.md](02-architecture/tree-engine.md)
- **Non-Rust**: `31` closed non-Rust files (`0` `.sh`/`.py`/`.jq`) + `5` immutable dir exemptions —
  [supply-chain.md](04-dependencies/supply-chain.md)
- **Plan DAG**: `10` waves (`W0..W9`), `65` atomic cards (`9A + 45B + 11C`; `W9` validation-only `T3`) —
  [05-waves.md](05-waves.md)
- **Safety & Deps**: `0` first-party `unsafe`, `0` Linux `-sys`, `0` first-party `build.rs`, provisional W0 `<=65` prod
  crates (`<=5.5k` unsafe) — [enforcement-budgets.md](02-architecture/enforcement-budgets.md)
- **Gates**: `DIFF-01..77` (`1` delta group/row), `12` `xtask check` rules, `7` `xtask` cmds, `4` tiers (`T0..T3`) —
  [06-verification.md](06-verification.md)
- **Runtime Caps**: `<=6` threads, `<=12/44/66 MiB` steady-state RSS, `<=346` FDs, `<=8.5 MiB` bin /
  `<=95 MiB` img, `<=8.0s` stop — [bench-fuzz-soak.md](06-verification/bench-fuzz-soak.md)

## Complete `rewrite-plan/` File Index (`44` Files: `43` `.md` + `task-dag.json`)

- **Index (`1`)**: [README.md](README.md) — Executive summary, priority hierarchy, headline numbers, `44`-file index.
- **01 — Upstream 4.1.4 Baseline (`9`)**:
  - [01-upstream.md](01-upstream.md) — Subsystem map, threading/locks/timers, UI/CLI deletions.
  - [workflows.md](01-upstream/workflows.md) — Startup/stop, add/magnet, RPC, announce, verify, resume.
  - [protocols.md](01-upstream/protocols.md) — Peer wire, MSE (`PadA..D`), uTP, DHT (`dht.dat`), PEX/LPD.
  - [wire-mse-utp.md](01-upstream/wire-mse-utp.md) — BT peer wire, LTEP, MSE (`PadA..D`), uTP framing & LEDBAT.
  - [dht-tracker-lpd.md](01-upstream/dht-tracker-lpd.md) — Mainline DHT/`dht.dat`, HTTP/UDP trackers, LPD, UPnP/NAT-PMP.
  - [enums-and-rpc-wire.md](01-upstream/enums-and-rpc-wire.md) — Upstream enums, status codes, JSON-RPC 2.0 wire.
  - [rpc-catalog.md](01-upstream/rpc-catalog.md) — SSOT: `24` RPC, `80`/`62` fields, `212`/`139` compat.
  - [settings-cli.md](01-upstream/settings-cli.md) — SSOT: `87` settings (`61+14+7+5`), `47` CLI, TZ (`3`).
  - [tests-assets.md](01-upstream/tests-assets.md) — SSOT: `58` suites / `59` `.cc` (`544`), `22+14` assets.
- **02 — Target Architecture (`8`)**:
  - [02-architecture.md](02-architecture.md) — `5+1` crate DAG, `13`-mod `ENGINE_RULES` DAG, crate APIs.
  - [tree-codec-app.md](02-architecture/tree-codec-app.md) — SSOT: `tr-codec`, daemon, `xtask`, harness, fuzz.
  - [tree-engine.md](02-architecture/tree-engine.md) — SSOT `.rs` tree/LOC: `tr-engine` (`118`) + Grand Rollup (`258`).
  - [concurrency-storage.md](02-architecture/concurrency-storage.md) — `current_thread`, pools, `openat`, `F_OFD_SETLK`.
  - [seams-errors-logs.md](02-architecture/seams-errors-logs.md) — `EngineSeams`, `thiserror`, `LogRing`, newtypes.
  - [rpc-daemon.md](02-architecture/rpc-daemon.md) — `hyper` + `unix:`, 5-stage gate (`404` XSS), `entrypoint`, probe.
  - [privacy-hardening.md](02-architecture/privacy-hardening.md) — SSOT: `UpstreamCompat` vs `VpnStrict`, `4+4` flags.
  - [enforcement-budgets.md](02-architecture/enforcement-budgets.md) — SSOT: `7` cmds, `12` rules, `clippy.toml`, caps.
- **03 — Current Port & Deltas (`3`)**:
  - [03-current-port.md](03-current-port.md) — Port assessment, kept vs changed, item-by-item plan impact.
  - [image-rpc-contract.md](03-current-port/image-rpc-contract.md) — SSOT: container `10`-key/`0o600` & RPC.
  - [deltas-and-bugs.md](03-current-port/deltas-and-bugs.md) — SSOT: `DIFF-01..77`, `port` anti-patterns, `UB-*`.
- **04 — Dependencies & Supply Chain (`3`)**:
  - [04-dependencies.md](04-dependencies.md) — SSOT: toolchain, cache, dep matrix, `rustls-graviola`, `nix`.
  - [upstream-replacements.md](04-dependencies/upstream-replacements.md) — `18+2` `third-party` & OS replacements.
  - [supply-chain.md](04-dependencies/supply-chain.md) — SSOT: `31` non-Rust, `vendor/`, `advisory-db`, `audit`, SBOM.
- **05 — Wave Plan & Task DAG (`11`)**:
  - [05-waves.md](05-waves.md) — Wave index (`W0..W9`), stubless Phase `A->B->C`, crate x wave rollup.
  - [task-dag.md](05-waves/task-dag.md) — SSOT: Schema v2 (`0` `scaffolds`), `5` `check-dag` rules, widths.
  - [task-dag.json](05-waves/task-dag.json) — Machine-checkable JSON DAG (`65` cards, `258` `.rs`, `31` non-Rust).
  - [wave-00.md](05-waves/wave-00.md) — `W0`: `xtask`, `audit`, `tls-floor`, `vendor/`, lockfiles, oracle.
  - [wave-01.md](05-waves/wave-01.md) — `W1`: `tr-codec` pure sync codecs, `10` `tests/`, `tests/fixtures/`.
  - [wave-02.md](05-waves/wave-02.md) — `W2`: `tr-engine` `#1..#6,#8,#9` (`disk`, `bandwidth`, `torrent`).
  - [wave-03.md](05-waves/wave-03.md) — `W3`: `tr-engine` `#7,#10` (`net` TLS/proxy/SSRF || `discovery`).
  - [wave-04.md](05-waves/wave-04.md) — `W4`: `tr-engine` `#11` (`peer`, MSE `PadA..D`, `utp/*`, `webseed`).
  - [wave-05.md](05-waves/wave-05.md) — `W5`: `tr-engine` `#12,#13` (`view` || `session`, barrier/privacy).
  - [wave-06.md](05-waves/wave-06.md) — `W6`: `transmission-daemon`, `xtask/{sbom,image}`, Docker, `6` integ.
  - [wave-07-09.md](05-waves/wave-07-09.md) — `W7` (`tr-harness`), `W8` (`tr-fuzz`/`soak`), `W9` (validation-only `T3`).
- **06 — Verification (`5`)**:
  - [06-verification.md](06-verification.md) — SSOT: 4-tier matrix (`T0..T3`), invariant ownership.
  - [upstream-differential.md](06-verification/upstream-differential.md) — `58` suites, `difftest`, `rpc-diff`, disk.
  - [swarm-smoke-privacy.md](06-verification/swarm-smoke-privacy.md) — `52` `swarm`, `docker-smoke`, `V1..V8`.
  - [bench-fuzz-soak.md](06-verification/bench-fuzz-soak.md) — `amd64`/`arm64` `bench`, `13` fuzz, `24h` `soak`, Sintel.
  - [ci-gates.md](06-verification/ci-gates.md) — Exact `cargo xtask` cmds (`0` optional features, `0` `arm64` skips).
- **07 — Decisions, Risks & Governance (`4`)**:
  - [07-decisions-risks.md](07-decisions-risks.md) — ADR index, risk summary, `Q-01..Q-09` summary, clean glossary.
  - [decisions-adrs.md](07-decisions-risks/decisions-adrs.md) — SSOT: `ADR-01..ADR-16` (options, choice, rationale).
  - [provenance-simplifications.md](07-decisions-risks/provenance-simplifications.md) — SSOT: `3`-branch & KISS.
  - [risks-questions.md](07-decisions-risks/risks-questions.md) — SSOT: `R-01..R-10` risks & `Q-01..Q-09` defaults.
