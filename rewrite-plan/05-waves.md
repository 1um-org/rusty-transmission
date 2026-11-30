# 05. Implementation Waves & Parallel Execution Plan

**SSOT index** for the `10` stubless implementation waves (`W0..W9`), `65` atomic cards (`9A + 45B + 11C`), Crate x Wave
LOC rollup (`258` `.rs` / `44,940`L + `31` non-Rust), and multi-AI parallel execution protocol. Machine-checked graph
SSOT: [05-waves/task-dag.json](05-waves/task-dag.json) and [05-waves/task-dag.md](05-waves/task-dag.md).

## 1. Wave Index (`W0..W9`, Aligned to `ENGINE_RULES`)

Every wave maps strictly to [02-architecture.md](02-architecture.md) `ENGINE_RULES` layers so all `crate::` imports
exist before use (`0` stubs, `0` forward imports). **`W9` (`W9-C1`) is strictly validation-only (`0` edits)**.

|Wave|Scope (`ENGINE_RULES` / Crate)|A+B+C|MaxW|.rs|LOC|NR|Detail|
|---|---|---|---:|---:|---:|---:|---|
|**W0**|`xtask`, `audit`, `tls-floor` (`T0..T2`)|1+5+1|1|11|1,840|14|[wave-00.md](05-waves/wave-00.md)|
|**W1**|`tr-codec` (`10` `tests/`, `fixtures/`) (`T0..T1`)|1+8+2|5|58|10,060|3|[wave-01.md](05-waves/wave-01.md)|
|**W2**|`tr-engine` `#1..6,#8,#9` disk/bw/tor (`T0..T2`)|1+5+1|3|36|6,585|1|[wave-02.md](05-waves/wave-02.md)|
|**W3**|`tr-engine` `#7,#10` `net` \|\| `discovery` (`T0..T2`)|1+5+1|2|33|6,095|0|[wave-03.md](05-waves/wave-03.md)|
|**W4**|`tr-engine` `#11` `peer`/MSE/wire/uTP (`T0..T2`)|1+5+1|4|27|5,045|0|[wave-04.md](05-waves/wave-04.md)|
|**W5**|`tr-engine` `#12,#13` `view` \|\| `session` (`T0..T2`)|1+4+1|2|22|4,155|0|[wave-05.md](05-waves/wave-05.md)|
|**W6**|`transmission-daemon`, `sbom`, `image` (`T0..T2`)|1+5+1|3|38|6,860|6|[wave-06.md](05-waves/wave-06.md)|
|**W7**|`tr-harness` `rpc-diff`/`swarm`/`netns` (`T0..T2`)|1+4+1|1|17|2,950|5|[wave-07-09.md](05-waves/wave-07-09.md)|
|**W8**|`tr-fuzz` (`13`) \|\| `soak`/`bench` (`T0..T1`)|1+4+1|2|16|1,350|2|[wave-07-09.md](05-waves/wave-07-09.md)|
|**W9**|Validation-only `T3` (`W9-C1`: `0` edits)|0+0+1|1|0|0|0|[wave-07-09.md](05-waves/wave-07-09.md)|
|**ALL**|**Total (`65` cards, `T0..T3`)**|9+45+11|5|258|44,940|31|[task-dag.md](05-waves/task-dag.md)|

## 2. Crate x Wave Rollup (`.rs` / Budget LOC + Non-Rust)

All counts match [tree-codec-app.md](02-architecture/tree-codec-app.md),
[tree-engine.md](02-architecture/tree-engine.md), [supply-chain.md](04-dependencies/supply-chain.md), and
[task-dag.json](05-waves/task-dag.json) `1:1`.

|Crate|W0|W1|W2|W3|W4|W5|W6|W7|W8|W9|Total|
|---|---|---|---|---|---|---|---|---|---|---|---|
|`tr-codec`|-|58/10060|-|-|-|-|-|-|-|-|**58/10,060**|
|`tr-engine`|-|-|36/6585|33/6095|27/5045|22/4155|-|-|-|-|**118/21,880**|
|`transmission-daemon`|-|-|-|-|-|-|36/6490|-|-|-|**36/6,490**|
|`xtask`|11/1840|-|-|-|-|-|2/370|-|-|-|**13/2,210**|
|`tr-harness`|-|-|-|-|-|-|-|17/2950|3/565|-|**20/3,515**|
|`tr-fuzz`|-|-|-|-|-|-|-|-|13/785|-|**13/785**|
|**Total .rs**|11/1840|58/10060|36/6585|33/6095|27/5045|22/4155|38/6860|17/2950|16/1350|0/0|**258/44,940**|
|Non-Rust|14|3|1|0|0|0|6|5|2|0|**31**|
|Cards (`65`)|7|11|7|7|7|6|7|6|6|1|**65**|

## 3. Stubless Phase A -> B -> C Model & Zero-Stub Exit Gate

`task-dag.json` Schema v2 has **zero `"scaffolds"` keys**: every card compiles and passes tests at commit time.

- **Phase A (Contracts, Upfront Deps & `#[doc(hidden)] pub mod` Roots)**:
  - Creates real shared leaf types/errors (`CodecError`, `EngineError`, `DaemonError`), locks workspace deps (`W2-A1`
    sets all `tr-engine` deps upfront so `W3..W5` never edit `Cargo.toml`/`Cargo.lock`), and registers only the modules
    introduced in that wave (`W2-A1` `#1..6,#8,#9`; `W3-A1` `#7,#10`; `W4-A1` `#11`; `W5-A1` `#12,#13`; `W6-A1`
    `{cli, rpc}`; with `W6-B3` adding `{entrypoint, healthcheck, #[doc(hidden)] config_load}` and `W6-B5` adding
    `#[doc(hidden)] {signals, watchdir, run}`).
  - `tr-engine/src/lib.rs` and `transmission-daemon/src/lib.rs` export internal
    modules as `#[doc(hidden)] pub mod` only as those A and B cards add them (zero
    non-existent module declarations in `W6-A1`), alongside public re-exports,
    eliminating `--all-targets -D warnings` `dead_code` warnings with **zero** `"phase-a"` markers and **zero**
    `#[allow(dead_code)]` (`xtask check` `engine-boundary` blocks external callers from importing `#[doc(hidden)]`
    `tr-engine` submodules).
- **Phase B (Disjoint & Acyclic `ENGINE_RULES` Sub-Layers)**:
  - Disjoint `*/mod.rs` subtrees execute concurrently (`MaxW` up to `5` in `W1`, `4` in `W4`), while shared-file updates
    (`lib.rs`, `main.rs`, `mod.rs`, `cli.rs`) serialize via explicit `depends_on` edges into acyclic Phase B sub-layers.
    In `W3`, `W3-B3` depends on `W3-A1, W3-B1` (keeping `MaxW = 2`: `W3-B2` || `W3-B3 -> W3-B4`).
  - Every module imports only existing `ENGINE_RULES` predecessors (`0` forward imports, `0` `super::super::`).
- **Phase C (Integration Suites & Wave Exit Gates)**:
  - Lands cross-module integration tests (`W1..W6`, each Phase-C card runs ALL suites owned by that card), full
    oracle/harness runs (`W7-C1`, `0` edits), `fuzz/` offline check (`W8-C1`, `0` edits), and release `T3` (`W9-C1`, `0`
    edits).
- **Zero-Stub Exit Gate (`cargo xtask ...`, per [06-verification.md](06-verification.md) &
  [ci-gates.md](06-verification/ci-gates.md))**:
  - `cargo xtask check`: enforces all `12` static rules (`<=300`L `.rs`, `<=300`L/`<=120`c `.md`, `forbid-unsafe`,
    `fuzz-unsafe`, `clippy-allow-audit`, `build-rs-ban` with `0` first-party `build.rs`, `dead-code-ban`, raw-text
    `no-stubs`, `engine-dag`, `codec-purity`, `non-rust-list`, `engine-boundary`).
  - `cargo xtask check-dag [--through-card <ID>]`: verifies full manifest (`W0`), progressive on-disk prefix
    (`W0..W8-B4`), and exact `1:1` on-disk equality (`W8-C1+`).
  - `cargo xtask tier t0 --card <ID>`: runs `fmt`, `clippy --all-targets -D warnings`, card test filter (**fails if `0`
    tests execute**, backed by **`13` inline `#[cfg(test)]` modules** in `xtask` and `tr-harness`), `xtask check`,
    and `xtask check-dag --through-card <ID>`.
  - `cargo xtask tier t1` (workspace `--lib --bins` + `tr-codec --tests` + `audit` + `W7+` diff + `W8-C1+`
    `fuzz/`/`soak`), `cargo xtask tier t2` (`W0-B5/C1`, `W2-C1`, `W3-C1`, `W4-C1`, `W5-C1`, `W6-C1`, `W7-C1` running
    `tr-engine` / `transmission-daemon` `--test` suites and `tr-harness` on `amd64`+`arm64`, zero overlap!), and
    `cargo xtask tier t3` (`W9-C1` `0`-edit `13` fuzz `>=1M`, `24h` `soak`, `bench`).

## 4. Vendor-Agnostic Multi-AI Parallel Execution Protocol

Any mix of Gemini, Claude, and OpenAI coding agents can execute ready cards concurrently without merge conflicts:

1. **Select Ready Cards**: Query [05-waves/task-dag.json](05-waves/task-dag.json) for unclaimed cards whose `depends_on`
   ancestors are all verified (`T0` + merged). Concurrent cards have **`0` file overlap** across
   `owns_rs U owns_non_rust U modifies` (enforced by `xtask check-dag`).
2. **Scope Context Strictly**: Each agent reads ONLY its card's `read_only` SSOT files and existing ancestor `.rs`
   interfaces—zero speculative edits outside `owns_rs U owns_non_rust U modifies`. An agent may also read the
   upstream/ paths and line ranges cited in its card, read-only, for behavior only (zero guesswork).
3. **Respect `>300`L Split & Budget Rules**: Target `<=225`L per `.rs` file (`max 240L` in `disk/lock.rs`, warn `>260`L,
   hard fail `>300`L). If a file exceeds `300`L, split cohesive helpers into a sibling `<=220`L file in the same
   module/wave and update parent `mod.rs`, `02-architecture/tree-*.md`, and `05-waves/task-dag.json` in the same
   commit.
4. **Run Card Gate (`T0`)**: Execute the card's `verify_t0` command and `cargo xtask tier t0 --card <ID>`
   (`--locked --offline` from `W0-B5`/`W0-C1` onward) before handoff.
5. **Merge & Close Wave (`T1`/`T2`)**: Merge completed independent cards onto the wave branch, run `cargo xtask tier t1`
   (plus `cargo xtask tier t2` on `W0-C1`, `W2-C1`, `W3-C1`, `W4-C1`, `W5-C1`, `W6-C1`, `W7-C1`), and open the next
   wave only after all wave exit gates pass on `linux/amd64` and `linux/arm64`.
