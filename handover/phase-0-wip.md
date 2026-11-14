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
| A | C++ reference image + test run + pass list | sonnet | DONE 2fd30ed (617 pass/0 fail/12 skip) | `docker/reference/`, `reference/` |
| B | Survey re-run, include graph, waves, LEDGER.csv | sonnet | DONE 0b77476 (229 ledger rows; D-016/D-017) | `docs/survey-4.1.4.md`, `DEPGRAPH.md`, `LEDGER.csv`, `tools/depgraph/` |
| C | RULEBOOK.md | sonnet | DONE ed46558 (example line-checked by COORD; D-018) | `RULEBOOK.md` |
| D | Line checker + sample | haiku | DONE 35f35fc (25 tests; COORD re-verified samples) | `tools/line-check/` |
| E1 | Dev image + libb64/wildmat/crcany sys crates | sonnet | DONE 0108273 | `docker/dev/`, `crates/tr-*-sys` |
| E2 | libevent/openssl/curl sys | sonnet | DONE 12700a4 | |
| E3 | libutp/dht/natpmp/miniupnpc sys | sonnet | DONE cea3a4e | |
| E4 | libdeflate/libpsl sys | sonnet | DONE f4310d7 | |
| F | CI script + workflow | haiku | DONE bef076b (clean run, 47 tests pass, ci-logs/ci-run-phase0.log) | `scripts/ci.sh`, `.github/workflows/` |

## Next
Phase 0 COMPLETE. See `handover/phase-0.md`.
