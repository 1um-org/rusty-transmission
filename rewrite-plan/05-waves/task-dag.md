# 05a. Machine-Checked Task DAG Specification (`task-dag.json`)

**SSOT** for Schema v2 of [task-dag.json](task-dag.json), card field semantics, the `5` `xtask check-dag`
validation rules, and `ENGINE_RULES` wave/concurrency alignment across `65` atomic cards (`9A + 45B + 11C`, `W0..W9`).
For wave index rollup, see [../05-waves.md](../05-waves.md); for card narratives, see [wave-00.md](wave-00.md),
[wave-01.md](wave-01.md), [wave-02.md](wave-02.md), [wave-03.md](wave-03.md), [wave-04.md](wave-04.md),
[wave-05.md](wave-05.md), [wave-06.md](wave-06.md), and [wave-07-09.md](wave-07-09.md).

## 1. Schema v2 Top-Level & Card Fields (Zero `scaffolds`)

[task-dag.json](task-dag.json) is parsed directly by `xtask/src/check_dag.rs` (`serde_json` only). There is **no**
`"scaffolds"` key: Phase A creates real shared leaves/contracts, `#[doc(hidden)] pub mod` exports avoid stubs, and all
created files sit in `owns_rs` or `owns_non_rust`.

- **Top-level keys**:
  - `"schema_version"`: integer `2`.
  - `"waves"`: `["W0", "W1", "W2", "W3", "W4", "W5", "W6", "W7", "W8", "W9"]` (`10` waves; `W9` is validation-only).
  - `"totals"`: `{"rs_files": 258, "loc_budget": 44940, "non_rust_files": 31, "cards": 65}`.
  - `"cards"`: `65` card objects ordered `W0-A1..W9-C1`.
- **Card keys (exact `11` keys per object)**:
  - `"id"`: unique `Wn-<A|B|C><k>` identifier (`W0-A1..W9-C1`).
  - `"wave"`: wave tag (`W0..W9`).
  - `"phase"`: `"A"` (contract/deps/shared leaves), `"B"` (parallel/layered leaves), or `"C"` (integration/gate).
  - `"role"`: owner role (`Arch`, `Codec`, `Engine`, `Net`, `Daemon`, `QA`).
  - `"loe"`: effort estimate (`low`, `med`, `high`).
  - `"depends_on"`: explicit array of ancestor card IDs (all ranges expanded, e.g., `W1-B4..B8` listed individually;
    `W2-B4` includes `["W2-A1", "W2-B1"]`; `W3-B3` depends on `["W3-A1", "W3-B1"]`, keeping `MaxW = 2` in `W3`).
  - `"read_only"`: array of existing `rewrite-plan/.../*.md` SSOT paths required by that card (no bare wave numbers
    or card IDs), plus any upstream/ paths and line ranges cited in the card, read-only, for behavior only (zero
    guesswork).
  - `"owns_rs"`: array of `{"path": "<repo-rel>", "loc": <int>}` matching `02-architecture/tree-*.md` `1:1`
    (`<=240L planned`: `<=225L` target, max `240`L in `disk/lock.rs`, `<=300L` hard gate).
  - `"owns_non_rust"`: array of repo-relative paths matching the `31`-file allowlist in
    [supply-chain.md](../04-dependencies/supply-chain.md) (excludes immutable dir exemptions `vendor/`,
    `tools/advisory-db/`, `upstream/`, `rewrite-plan/`, and `crates/tr-codec/tests/fixtures/`).
  - `"modifies"`: array of existing repo-relative paths updated by that card (every entry must be owned by a strict
    ancestor in `depends_on`). `W2-A1` sets full `tr-engine` deps so `W3..W5` never edit `Cargo.toml`/`Cargo.lock`;
    `W8-A1` edits `fuzz/Cargo.lock` + `crates/tr-harness/src/cli.rs` (zero root `Cargo.toml` edit);
    `W7-C1`/`W8-C1`/`W9-C1` have empty `owns_rs`, `owns_non_rust`, and `modifies`.
  - `"verify_t0"`: exact Tier-0 command (`cargo xtask tier t0 --card <ID>` fails if `0` tests execute on test cards;
    Phase-C cards run ALL suites owned by that card).

## 2. The `5` `cargo xtask check-dag [--through-card <ID>]` Rules

`xtask check-dag` runs inside every `T0` and `T1` gate ([ci-gates.md](../06-verification/ci-gates.md)), with `0`
first-party `build.rs` (`build-rs-ban`) and zero `T1`/`T2` overlap (`T1` runs `--lib --bins` + `tr-codec --tests`;
`T2` runs `tr-engine` / `transmission-daemon` `--test` suites and `tr-harness`):

1. **Acyclic `depends_on` & Phase Order**: `depends_on` forms a strict DAG; Phase B depends on Phase A or earlier
   Phase B sub-layers aligned with `ENGINE_RULES`; Phase C depends on Phase B (or `W8-C1 -> W9-C1`).
2. **Disjoint Concurrency & Ancestor `modifies`**: Any two concurrent cards (neither is an ancestor of the other in
   `depends_on`) have **`0` overlap** across `owns_rs U owns_non_rust U modifies`. Every `modifies` target must appear
   in a strict ancestor's `owns_rs U owns_non_rust`.
3. **Full Declared Manifest (`W0+`)**: Union of `owns_rs` equals exact `258` `.rs` files (`44,940`L, each `<=300`L);
   union of `owns_non_rust` equals exact `31` non-Rust allowlist; `totals` matches (`258`/`44940`/`31`/`65`).
4. **Progressive On-Disk Presence (`--through-card <ID>`, `W0..W8-B4`)**: Every file in `owns_rs U owns_non_rust` for
   `<ID>` and its topological ancestors exists on disk mid-stream without requiring future-wave files yet.
5. **Full `1:1` On-Disk Equality (`W8-C1+`)**: At `W8` close (`W8-C1`) and `W9-C1`, tracked on-disk `.rs` and non-Rust
   files outside immutable exemptions equal the exact `258` `.rs` + `31` non-Rust union `1:1`.

## 3. `ENGINE_RULES` Wave Alignment & Concurrency Widths

Each wave introduces only `ENGINE_RULES` modules whose allowed `crate::` imports already exist (`0` forward imports,
`0` stubs). Disjoint `*/mod.rs` subtrees run in parallel while shared-file updates (`lib.rs`, `main.rs`, `cli.rs`,
`Cargo.toml`) serialize into explicit Phase B sub-layers:

| Wave | Scope (`ENGINE_RULES` / Crate) | A+B+C | MaxW | .rs | LOC | NR | Doc |
|---|---|---|---:|---:|---:|---:|---|
| **W0** | `xtask`, `audit`, `tls-floor`, locks | 1+5+1 | 1 | 11 | 1,840 | 14 | [wave-00.md](wave-00.md) |
| **W1** | `tr-codec` (`10` `tests/`, `fixtures/`) | 1+8+2 | 5 | 58 | 10,060 | 3 | [wave-01.md](wave-01.md) |
| **W2** | `tr-engine` `#1..6,#8,#9` (disk/bw/tor) | 1+5+1 | 3 | 36 | 6,585 | 1 | [wave-02.md](wave-02.md) |
| **W3** | `tr-engine` `#7,#10` (`net` \|\| `discovery`) | 1+5+1 | 2 | 33 | 6,095 | 0 | [wave-03.md](wave-03.md) |
| **W4** | `tr-engine` `#11` (`peer`/MSE/wire/uTP) | 1+5+1 | 4 | 27 | 5,045 | 0 | [wave-04.md](wave-04.md) |
| **W5** | `tr-engine` `#12,#13` (`view` \|\| `session`) | 1+4+1 | 2 | 22 | 4,155 | 0 | [wave-05.md](wave-05.md) |
| **W6** | `transmission-daemon`, `sbom`, `image` | 1+5+1 | 3 | 38 | 6,860 | 6 | [wave-06.md](wave-06.md) |
| **W7** | `tr-harness` (`rpc-diff`/`swarm`/`netns`) | 1+4+1 | 1 | 17 | 2,950 | 5 | [wave-07-09.md](wave-07-09.md) |
| **W8** | `tr-fuzz` (`13`) \|\| `soak`/`bench` | 1+4+1 | 2 | 16 | 1,350 | 2 | [wave-07-09.md](wave-07-09.md) |
| **W9** | Validation-only `T3` (`W9-C1`: `0` edits) | 0+0+1 | 1 | 0 | 0 | 0 | [wave-07-09.md](wave-07-09.md) |
| **ALL** | **Total (W0..W9)** | **9+45+11** | **5** | **258** | **44,940** | **31** | [05-waves.md](../05-waves.md) |
