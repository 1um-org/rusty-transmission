# tools/rpcdiff/gen_fixtures.py
lines: 72 | unsafe: 0

## BUG?
- tools/rpcdiff/gen_fixtures.py:15 — `only_rust = len(sys.argv) > 3` turns on rust-only mode for any fourth argument, not just the documented `only-rust-torrent`; a typo silently skips every main fixture.
- tools/rpcdiff/gen_fixtures.py:14 — `sys.argv[1]` and `sys.argv[2]` are read with no argument-count check, so a missing argument gives an IndexError traceback instead of the usage line in the docstring.
- tools/rpcdiff/gen_fixtures.py:59 — `"-t", ""` passes an empty tracker URL to transmission-create; the fixture may then carry an empty tracker entry that the RPC diff compares (unverified: check the create output).

## UNSAFE
- none

## RUSTIFY
- tools/rpcdiff/gen_fixtures.py:14-15 — manual argv indexing and length test; `argparse` gives a usage message and a named optional flag for the rust-only mode.
- tools/rpcdiff/gen_fixtures.py:70 — `open(...).read()` is never closed; use `with open(...) as f:` as the writes above already do.

## DRY / YAGNI / KISS
- tools/rpcdiff/gen_fixtures.py:51 and :64 — `make()` always passes `-s 16`, then `big` appends `-s 32`; the duplicate flag relies on last-wins option parsing in transmission-create. Pass the piece size once as a parameter.
- tools/rpcdiff/gen_fixtures.py:65-70 — three hand-written file writes (garbage, empty, truncated) repeat the same open/write pattern; one small helper covers them.

## COMPLEXITY
- none

## REWRITE?
no — a short, linear script with two clearly separated branches; the listed fixes are local.
