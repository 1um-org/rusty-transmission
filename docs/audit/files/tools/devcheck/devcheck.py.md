# tools/devcheck/devcheck.py
lines: 194 | unsafe: 0

## BUG?
- tools/devcheck/devcheck.py:23 — `next(...)` has no default, so a DEVIATIONS.md without the "append below" marker raises an uncaught StopIteration instead of a clear error.
- tools/devcheck/devcheck.py:120 — `n = length(...)` counts the empty element after the final newline, so a locator one line past EOF passes the range check.

## UNSAFE
- none

## RUSTIFY
- tools/devcheck/devcheck.py:152 — `OrderedDict` is used where a plain dict already keeps insertion order (Python 3.7+).
- tools/devcheck/devcheck.py:194 — `main()` runs at import time with no `if __name__ == "__main__":` guard, so importing the module exits the process.

## DRY / YAGNI / KISS
- tools/devcheck/devcheck.py:73-125 — `F[CHECKS[n]]` is used with bare indices 0-5 about twenty times; named constants would remove the magic numbers.
- tools/devcheck/devcheck.py:137-138, 189-190 — the `with open(...,"w") as f: f.write("\n".join(o) + "\n")` pattern is duplicated and could be one helper.

## COMPLEXITY
- tools/devcheck/devcheck.py:57 — `main()` has roughly 20 branches (loops and conditionals, nesting depth 3 around lines 113-120).
- tools/devcheck/devcheck.py:150 — `write_bundles()` has roughly 10 branches with nested loops to depth 3 (lines 155-158).

## REWRITE?
no — the checker is small and sound in intent; fix the listed items in place.
