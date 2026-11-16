# scripts/soak-long.sh
lines: 175 | unsafe: 0

## BUG?
- scripts/soak-long.sh:13 — the default `root` is computed from `$0`, so a copy run directly from target/soak-long/ (as cmd_watch does via SOAK_ROOT) resolves to the wrong directory unless SOAK_ROOT is set.
- scripts/soak-long.sh:32 — `SRC_BIN` is joined to `$root` unconditionally, so an absolute SRC_BIN becomes `$root//abs/path` and fails the binary check at L33.
- scripts/soak-long.sh:38 — `rm -rf "$BIN_DIR" "$SOAK_DIR"` wipes the previous run's data at start without requiring `collect` first; only a running soak is protected (L31).

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/soak-long.sh:16-175 — this is a near-fork of scripts/soak.sh: the status heredoc (L114-143 vs scripts/soak.sh:80-109), the BIN_DIR copies (L39-44 vs scripts/soak.sh:33-38), the samples header and start-info block (L51-69 vs scripts/soak.sh:47-64) and the container names are duplicated; soak.sh could take PROJ and the data root from env instead.
- scripts/soak-long.sh:46-48 — the compose file is rewritten by sed rather than parametrised.

## COMPLEXITY
- scripts/soak-long.sh:30-81 — `cmd_start`, about 6 branch points, nesting depth 2.

## REWRITE?
yes — It is a sed-renamed fork of scripts/soak.sh; parametrising soak.sh by project name and data root would remove about 100 duplicated lines.
