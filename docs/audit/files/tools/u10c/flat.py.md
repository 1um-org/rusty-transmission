# tools/u10c/flat.py
lines: 54 | unsafe: 0

## BUG?
- tools/u10c/flat.py:17 — `zip(syms, out)` silently truncates and misaligns when `c++filt` returns fewer lines than it was given, so every later frame is attributed to the wrong symbol.
- tools/u10c/flat.py:26 — the return code and stderr of `perf script` are ignored, so a failed perf run prints `samples 0` with no error.

## UNSAFE
- none

## RUSTIFY
- tools/u10c/flat.py:10 — `_cache` is a module-level mutable dict; passing a local dict into `demangle_all` would remove the hidden global.
- tools/u10c/flat.py:54 — `main()` runs at import time with no `if __name__ == "__main__":` guard.

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none (`main()` has about 6 branches, maximum nesting depth 3)

## REWRITE?
no — a 54-line profile summariser; fix the two bugs in place.
