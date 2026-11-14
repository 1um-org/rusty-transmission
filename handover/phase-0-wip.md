# Phase 0 WIP (COORD)

Read PLAN.md, OPERATING_RULES.md, DECISIONS.md first. Branch `port`.

## Done
- Branch `port`; PLAN/OPERATING_RULES committed.
- `upstream/` submodule at 4.1.4 (`a6d907d9`), third-party submodules initialised; COPYING copied.
- DECISIONS.md D-001..D-013 (line format D-005 is the contract for line checker + rulebook; D-012 crate layout; D-013 toolchain `rust:1.100.0-trixie`).
- OrbStack stopped once unexpectedly during setup; workers told to `orb start` if needed.
- Root `Cargo.toml` (members `crates/*`, `tools/*`).
- Docker = OrbStack (`orb start` if daemon down). 10 CPU, 7.8 GiB RAM: cap parallel builds at -j4.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| A | C++ reference image + test run + pass list | sonnet | started | `docker/reference/`, `reference/` |
| B | Survey re-run, include graph, waves, LEDGER.csv | sonnet | started | `docs/survey-4.1.4.md`, `DEPGRAPH.md`, `LEDGER.csv`, `tools/depgraph/` |
| C | RULEBOOK.md | sonnet | started | `RULEBOOK.md` |
| D | Line checker + sample | haiku | DONE 35f35fc (25 tests; COORD re-verified samples) | `tools/line-check/` |
| E1 | Dev image + libb64/wildmat/crcany sys crates | sonnet | DONE 0108273 | `docker/dev/`, `crates/tr-*-sys` |
| E2 | libevent/openssl/curl sys | sonnet | started | |
| E3 | libutp/dht/natpmp/miniupnpc sys | sonnet | started | |
| E4 | libdeflate/libpsl sys | sonnet | started | |
| F | CI script + workflow | haiku | pending D,E | `scripts/ci.sh`, `.github/workflows/` |

## Next
Wait for A–E1; spawn E2–E4; then F; verify exit criteria; write `handover/phase-0.md`.
