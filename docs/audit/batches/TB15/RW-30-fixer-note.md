# RW-30 fixer note (scripts only)

What: `scripts/soak.sh` is now the single engine, parametrised by env; `scripts/soak-long.sh` is a 10-line wrapper that sets long mode (`SOAK_MODE=long`) and the long defaults and execs it; `docker/soak/compose.yml` takes project, container-name prefix and image tags from env (no `sed`).

Env (defaults unchanged): `PROJ` (soak; wrapper soaklong), `SOAK_DIR`/`BIN_DIR` (target/soak, target/soak-bin; wrapper `$SOAK_LONG_DIR/data|bin`, `SOAK_LONG_DIR=target/soak-long`), `SOAK_OUT` (ci-logs/soak-p4; wrapper ci-logs/soak-long), `SOAK_RESULTS`, `COMPOSE`, `SOAK_TIMEOUT` (28800; wrapper 259200), `REF_IMAGE`/`DEV_IMAGE` (compose defaults) and in long mode `REF_TAG`/`DEV_TAG` derived from `PROJ` (`reference:soak-4.1.4`, `dev:soak-latest` for soaklong, `...:<PROJ>-...` otherwise), `SRC_BIN` (may be absolute), `SOAK_ROOT`. Safety: the wrapper refuses a non-default `PROJ` with the default `SOAK_LONG_DIR`; `clean` removes only its own `PROJ` containers/network/tags/pids.

Behaviour kept: short mode output/paths identical to port; long mode `start` snapshots scripts (both), tools, binary and the compose file (plain copy now, was sed). The snapshot's `soak-long.sh watch` runs the snapshot `soak.sh`. Minor, intended: usage/FAIL texts use `$(self)`; `stop` time_to_exit uses one prefix-based helper for both modes; short `start` no longer creates the ci-logs dir (collect does).

Evidence: `ci-logs/soak-TB15-RW-30-compose-diff.txt` (`docker compose config` port vs new, defaults, both modes: diff empty, 469 lines each); start-info keys identical (15) to the port's `ci-logs/soak-long/start-info.txt`; runs with PROJ=soakb15, SOAK_TIMEOUT=300, SOAK_NTORRENTS=10, SRC_BIN=main release build: `ci-logs/soak-TB15-RW-30-short.log` (soak.sh), `ci-logs/soak-long-TB15-RW-30-long.log` (soak-long.sh): start, status, stop (4 daemons exit 0, 0.6-2.1 s after session_close), collect, clean; afterwards no soakb15 container, network or image.

Behaviour changes needing DEV rows: none (tooling only). `shellcheck` not installed; `bash -n` clean.
