# tools/pass-compare/pass_compare.py
lines: 206 | unsafe: 0

## BUG?
- tools/pass-compare/pass_compare.py:1 — the shebang `#!/usr/bin/env python3 -I` passes `python3 -I` as one program name, so direct execution fails (the usage lines show it is meant to be run as `python3 -I ...`).
- tools/pass-compare/pass_compare.py:96 — when no test module matches the file's stem, `pool` falls back to the whole log, so a same-named test from another binary counts as this file's pass.
- tools/pass-compare/pass_compare.py:107 — the plain-test check accepts a status list of `ok` plus `ignored` (no `FAILED`) as a pass, contrary to the docstring at line 14 which says `ignored` counts as failed.
- tools/pass-compare/pass_compare.py:83 — `run_ctest` has the same flaw: `ignored` alongside `ok` is counted as a pass.
- tools/pass-compare/pass_compare.py:174 — the self-test relies on `assert` (lines 174-183), which `python3 -O` strips, so the self-test would pass vacuously.

## UNSAFE
- none

## RUSTIFY
- tools/pass-compare/pass_compare.py:82-84, 105-108, 119-121 — test statuses are stringly typed (`"ok"`, `"FAILED"`, `"ignored"`) instead of an enum.
- tools/pass-compare/pass_compare.py:25, 39, 55, 65 — files are opened with `open(...)` and never closed explicitly; a `with` block is the idiomatic form.

## DRY / YAGNI / KISS
- tools/pass-compare/pass_compare.py:83-84 and 107-108 — the same ok/FAILED classification is duplicated; one helper would serve both.

## COMPLEXITY
- tools/pass-compare/pass_compare.py:91 — `compare()` has roughly 14 branches, with nested loops reaching depth 4 at lines 116-121.

## REWRITE?
no — the parser and matcher are adequate; fix the logic flaws listed above in place.
