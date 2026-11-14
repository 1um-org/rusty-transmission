# Phase 0 WIP (COORD)

Read PLAN.md, OPERATING_RULES.md, DECISIONS.md first. Branch `port`.

## Done
- Branch `port`; PLAN/OPERATING_RULES committed.
- `upstream/` submodule at 4.1.4 (`a6d907d9`), third-party submodules initialised; COPYING copied.
- DECISIONS.md D-001..D-011 (line format D-005 is the contract for line checker + rulebook).
- Root `Cargo.toml` (members `crates/*`, `tools/*`).
- Docker = OrbStack (`orb start` if daemon down). 10 CPU, 7.8 GiB RAM: cap parallel builds at -j4.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| A | C++ reference image + test run + pass list | sonnet | started | `docker/reference/`, `reference/` |
| B | Survey re-run, include graph, waves, LEDGER.csv | sonnet | started | `docs/survey-4.1.4.md`, `DEPGRAPH.md`, `LEDGER.csv`, `tools/depgraph/` |
| C | RULEBOOK.md | sonnet | started | `RULEBOOK.md` |
| D | Line checker + sample | haiku | started | `tools/line-check/` |
| E1 | Dev image + libb64/wildmat/crcany sys crates | sonnet | started | `docker/dev/`, `crates/tr-*-sys` |
| E2-E4 | Remaining sys crates | sonnet | pending E1 | |
| F | CI script + workflow | haiku | pending D,E | `scripts/ci.sh`, `.github/workflows/` |

## Next
Wait for A–E1; spawn E2–E4; then F; verify exit criteria; write `handover/phase-0.md`.
