# tools/difftest/compare_peer.py
lines: 160 | unsafe: 0

## BUG?
- tools/difftest/compare_peer.py:84 — the loop iterates only the C++ records `a`, so a record present only in the Rust output `b` is never compared or counted; a record missing from the C++ side is silently skipped.
- tools/difftest/compare_peer.py:121-122 — the positional `sys.argv[1:4]` is unpacked before `--examples` is parsed, so `--examples` given among the first three arguments mis-assigns the paths, and `--examples` as the last argument raises IndexError at L122 with no usage message.
- tools/difftest/compare_peer.py:107 — the sort key re-opens and reads every input file (`open(...).read()`) once per comparison item; an input absent from the corpus raises FileNotFoundError and aborts the whole report.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/compare_peer.py:60,126 — module-level mutable dict `V_MASKED` used as a global counter; return the count from `compare()` instead.
- tools/difftest/compare_peer.py:22 — `open(path, 'rb').read().split(b'\n')` leaves the file handle unclosed and splits manually; `Path.read_bytes()` with a `with` block is the idiomatic form.
- tools/difftest/compare_peer.py:107,109,110,143,145 — `open(...).read()` without context managers, and the same input files are re-read several times.

## DRY / YAGNI / KISS
- tools/difftest/compare_peer.py:86 — `mix(mode, ra)` is computed twice in one statement.
- tools/difftest/compare_peer.py:131-132 and 150-151 — the `.rs.out` and `.rsdbg.out` files are loaded twice with the same loop structure over MODES (L130-136 and L148-152).
- tools/difftest/compare_peer.py:110 and 145 — the same "input=<hex>" example line is built in two places.
- tools/difftest/compare_peer.py:124 — the header string hard-codes "4.1.4" and the image tag, which will drift when the reference version changes.

## COMPLEXITY
- tools/difftest/compare_peer.py:compare (L75-117) — about 11 branch points, nesting depth 5 (mode, name, if, class item, example field).
- tools/difftest/compare_peer.py:main (L120-156) — about 9 branch points, nesting depth 4 (debug-profile loop and its inner loops).
- tools/difftest/compare_peer.py:mix (L35-54) — about 9 branch points, flat.

## REWRITE?
no — this is a small diagnostic script; the listed defects (missing-side comparison, argument parsing, input reads) are fixed in place.
