# tools/soak/analyse.py
lines: 374 | unsafe: 0

## BUG?
- tools/soak/analyse.py:21-22 — `COUNTER_FOR` has no entry for the `VERIFY-FAILED` and `LIMITS-FAILED` events that the driver emits (driver.py:477, 722), so the lookup at L311-312 yields `None` and the reference column prints `n/a` even though `verifies_failed` and `speed_failed` exist in the counters.
- tools/soak/analyse.py:225 and 232 — `ct / since` (L225) divides by a value that is zero or negative when `start_epoch` is missing or later than the samples, and `cpu_total["rs1"] / cpu_total["ref1"]` (L231-232) raises `ZeroDivisionError` when a reference daemon reports zero CPU; the report aborts instead of printing `n/a`.
- tools/soak/analyse.py:193 — the "no usable samples" row has 12 cells against the 11-column header at L186-188, so the table renders misaligned.
- tools/soak/analyse.py:53-54 — `read()` returns `""` on `OSError`, so a missing daemon log, `driver.log` or `samples.csv` is reported as zero lines/zero events in section 7 (L361-363) instead of being flagged as missing.
- tools/soak/analyse.py:363 — `re.search(r"panicked|RefCell|abort", l)` also matches ordinary text such as "aborted", so the panic column can overcount.

## UNSAFE
- none

## RUSTIFY
- tools/soak/analyse.py:52, 96, 102, 370 — files are opened with bare `open(...)` and never closed explicitly (`json.load(open(...))`, `csv.DictReader(open(...))`, `open(a.out, "w").write(text)`); `with` blocks are the idiomatic form.
- tools/soak/analyse.py:28-29, 46-47 — `float("nan")` is used as the "no value" sentinel (`f()` tests `x != x`); `Optional[float]` with an explicit `None` check would be clearer.

## DRY / YAGNI / KISS
- tools/soak/analyse.py:142-144 and 155-156 — epoch extraction and the gap computation (`zip(ep, ep[1:])`, `> 120` threshold) are written twice, once for the table and once for the gap notes.
- tools/soak/analyse.py:107 and 100-102 — `usable` is a filtered copy of `rows` built from the same CSV data; one list plus a filter at use sites would do.
- tools/soak/analyse.py:139-140 — the zero-sample row is written as a hand-counted run of `|` separators (`"| %s | %s | | | %d | | | | | | |"`), which is where the column mismatch at L193 comes from; a generated row would prevent it.

## COMPLEXITY
- `main` (tools/soak/analyse.py:87-370) — about 60 decision points (loops, conditionals, comprehensions with conditions) across seven report sections, nesting depth up to 4 (for/if/if inside the failure loop at L299-330 and L331-348).

## REWRITE?
no — a single-purpose report generator; splitting `main` into one function per report section and fixing the lookup, division and missing-file handling is enough.
