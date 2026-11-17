# tools/gen-mods/gen_mods.py
lines: 166 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- tools/gen-mods/gen_mods.py:128 — `STUBBED_TESTS` is a module-level list read from `gen_lib` and `gen_tests`; passing it as a parameter would make the D-030 rule explicit.
- tools/gen-mods/gen_mods.py:96-98 — environment-variable switches are read inside `ordered()`; reading them once in `main()` and passing them in would be clearer.

## DRY / YAGNI / KISS
- tools/gen-mods/gen_mods.py:118-139 — `gen_lib` and `gen_tests` both emit the header, the `mod_block` loop and the stub-directory check; a shared helper would remove the duplicate.

## COMPLEXITY
- none (`main()` has about 6 branches, maximum nesting depth 2)

## REWRITE?
no — a short generator with a clear contract; only the duplication above is worth touching.
