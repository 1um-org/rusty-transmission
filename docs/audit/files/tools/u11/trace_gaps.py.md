# tools/u11/trace_gaps.py
lines: 29 | unsafe: 0

## BUG?
- tools/u11/trace_gaps.py:15-17 — the block index is computed with a hard-coded 2097152-byte piece size, so a torrent with another piece size gets wrong block numbers without any warning.
- tools/u11/trace_gaps.py:5 — `datetime.timestamp()` on naive times uses the local time zone, so a DST change inside the log shifts the per-second buckets by an hour.

## UNSAFE
- none

## RUSTIFY
- tools/u11/trace_gaps.py:10 — the log file is opened without a `with` block.

## DRY / YAGNI / KISS
- tools/u11/trace_gaps.py:16 — the `n` (length) field from `mm.groups()` is unpacked and never used (YAGNI).

## COMPLEXITY
- none

## REWRITE?
no — a 29-line trace helper; the fix is one parameter for piece size.
