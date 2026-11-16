# scripts/count-unsafe.sh
lines: 75 | unsafe: 0

## BUG?
- scripts/count-unsafe.sh:34 — raw byte strings `br"..."` are not blanked (the `r` is preceded by `b`, so the alnum guard rejects it), so an escaped quote inside one can desynchronize the string scan; low impact.
- scripts/count-unsafe.sh:59 — SAFETY is counted from raw lines, so a `// SAFETY:`-looking text inside a string literal is counted as a note.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/count-unsafe.sh:13-17 — crate walk and exclusions duplicate scripts/count-stubs.sh:12.

## COMPLEXITY
- scripts/count-unsafe.sh:19-51 — `strip()`, about 10 branch points, nesting depth 3.

## REWRITE?
no — The scanner is a reasonable best-effort lexer for a CI check; only the byte-raw-string gap is worth fixing.
