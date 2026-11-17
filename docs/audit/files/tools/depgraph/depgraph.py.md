# tools/depgraph/depgraph.py
lines: 717 | unsafe: 0

## BUG?
- tools/depgraph/depgraph.py:554-555 — `max(len(c) for c in big)` and `max(big, key=len)` raise ValueError when the full graph has no SCC with more than one module, so `graph` crashes instead of writing the report.
- tools/depgraph/depgraph.py:483-484 — the test-module pass overwrites `w[n]` in place in name order, so a test that depends on another test reads either the updated or the original wave depending on sort order; the result is order-dependent.
- tools/depgraph/depgraph.py:685-699 — `graph` rewrites LEDGER.csv from scratch with translated/line_checked/compiles/tests_pass/reviewed reset to "no", so regenerating the graph silently erases recorded progress.
- tools/depgraph/depgraph.py:521-531, 569 — waves are hardcoded to 1..5; a module assigned wave 6 would raise KeyError at `colors[wave[n]]` (line 531) or be silently dropped from the wave tables (line 569).
- tools/depgraph/depgraph.py:705-707 — `subprocess.run(["git", ...])` has no check and no error handling; a missing git binary raises FileNotFoundError, and a non-git upstream returns an empty HEAD that is reported as a generic commit mismatch.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/depgraph/depgraph.py:346-347 — `Mod.name` property has no caller in this file (TEST-ONLY: no; dead code).
- tools/depgraph/depgraph.py:693-694 — `if len(mods[n].files) > 1 and not notes: pass` is a no-op.
- tools/depgraph/depgraph.py:208-212 — `resolve` appends `inc + ".in"` and a `version.h.in` candidate under two separate conditions that overlap; the second `version.h` check (line 211) makes the first (line 209) redundant for the same input.
- tools/depgraph/depgraph.py:247-251 and 264-266 — the same `kinds`/`first_paren` scanning logic is repeated for namespace and class detection; a single helper would shorten the block.
- tools/depgraph/depgraph.py:236-241 and 226-232 — `count_lines` is re-run over the same files in several survey rows (`tot` and the direct sums); caching per file would remove the duplicate reads.
- tools/depgraph/depgraph.py:330-334 — `POSIX_HDRS` is defined after `survey()` but only used inside it; move it next to the other constants.

## COMPLEXITY
- tools/depgraph/depgraph.py:graph (line 431-701) — roughly 60 branch points, nesting up to 4 (wave assignment, DOT output, DEPGRAPH.md, LEDGER.csv).
- tools/depgraph/depgraph.py:survey (line 220-328) — roughly 25 branch points including a lambda table and nested comprehensions.
- tools/depgraph/depgraph.py:tarjan (line 380-425) — roughly 12 branch points, nesting 4, iterative state machine.
- tools/depgraph/depgraph.py:in_scope_files / resolve / build (line 176-378) — each under 10 branches; no single hotspot.

## REWRITE?
no — the tool is small, deterministic and stdlib-only; the defects above are localised fixes (empty-SCC guard, ledger merge, wave bounds) rather than a design problem.
