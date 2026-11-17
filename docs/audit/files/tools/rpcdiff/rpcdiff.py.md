# tools/rpcdiff/rpcdiff.py
lines: 645 | unsafe: 0

## BUG?
- tools/rpcdiff/rpcdiff.py:59 — `"total_size_fs"` is added to NORMALISE, but line 70 pops it again, so the entry is dead; the free_space capacity key the code actually matches is `total_size` (NORMALISE_TOP, line 67), and the comment at lines 62-63 describes a different intent.
- tools/rpcdiff/rpcdiff.py:112 — `JObj.d = dict(pairs)` keeps only the last value of a duplicated JSON key, while `keys()` (line 115) returns every duplicate, so `walk` compares the first duplicate against the wrong value and a difference in it can go unreported.
- tools/rpcdiff/rpcdiff.py:264 — `@file:` hard-codes `"/data/torrents"` instead of using `self.tdir` (line 253) built from the `--data` argument, so the path ignores `--data` and breaks any run where data is elsewhere.
- tools/rpcdiff/rpcdiff.py:277-279 — `s.index("}}", a)` raises ValueError on an unclosed `{{`, aborting the whole group run; and at line 297 a replacement containing `{{` (for example `repeat:{:n`) is re-scanned, so the template expansion can recurse on its own output.
- tools/rpcdiff/rpcdiff.py:296 — an unknown `{{kind:name}}` token is passed to `sub("@kind:name")`, which returns the literal `@kind:name` text (line 268) and sends it silently instead of failing.
- tools/rpcdiff/rpcdiff.py:375-376 — `abbrev(ref) if ref is not None else None` turns a JSON `null` value into the same `None` as "absent", so report.py line 157 prints `(absent)` for a real null.
- tools/rpcdiff/rpcdiff.py:383 — `zip(keys, row)` silently truncates rows whose length differs from the header and `if isinstance(row, list)` (same line) silently drops non-list rows, so table-format length mismatches are not reported.
- tools/rpcdiff/rpcdiff.py:422-424 — scoped normalisation is applied only when the path contains `[`; a `tracker_stats` object that is not inside an array is never normalised, so its volatile fields are compared as differences.
- tools/rpcdiff/rpcdiff.py:484-491 — `jparse` errors are caught only as `ValueError`; a deeply nested response raises `RecursionError` here (and again in the recursive `walk` at line 386), which is not caught and aborts the group.
- tools/rpcdiff/rpcdiff.py:525-537 — `settle` gives up after 80 polls (about 20 s) and returns without error while torrents are still active, so the following request runs unsettled with no record of it.
- tools/rpcdiff/rpcdiff.py:541 — `run_group` loads `legacy_keys.json` from the tool directory, while report.py line 50 loads it from the manifest directory; the two can resolve to different files.

## UNSAFE
- none

## RUSTIFY
- tools/rpcdiff/rpcdiff.py:101 — `float("nan")` is returned as a sentinel for an unparsable number; an explicit error or `Option` would make the invalid case visible to callers.
- tools/rpcdiff/rpcdiff.py:162,243,249,258,543 — `open(...)` is called without `with` (manifest/legacy loader, torrent_hash, base64 fixture, corpus reader), leaving file handles to the GC.
- tools/rpcdiff/rpcdiff.py:313-323 — the HTTP connection is closed manually on the success path only (line 323), so an exception from `getresponse` or `read` leaks the socket; a `with`/`try-finally` block would close it on every path.

## DRY / YAGNI / KISS
- tools/rpcdiff/rpcdiff.py:29-41 — the eleven timestamp keys all carry the same reason string `"wall-clock timestamp of the run"`, and the rate/speed keys at lines 43-50 repeat `"transfer rate (time dependent)"`; a grouped table would remove the repetition.
- tools/rpcdiff/rpcdiff.py:61-64 — the comment about `size_bytes` and `total_size` is written three times in a row (lines 61-62 and 63-64), with lines 69-70 then removing entries that were just added.
- tools/rpcdiff/rpcdiff.py:69-70 — the `NORMALISE.pop(...)` calls mutate the table after its definition; the two keys should simply not be in the dict, which also removes the dead entry flagged above.
- tools/rpcdiff/rpcdiff.py:337 — `socket.timeout` is listed in the `except` tuple but is already a subclass of `OSError` (also listed), so it is redundant.
- tools/rpcdiff/rpcdiff.py:483-490 and 487-490 — the body-parse logic for `ra` and `rb` is duplicated; one helper called twice would do.
- tools/rpcdiff/rpcdiff.py:525 — `settle(dm, templ)` takes a `templ` argument it never uses.
- tools/rpcdiff/rpcdiff.py:544-615 — the `ref`/`rust` pair is handled by repeated paired calls at lines 553-554, 558-559, 604-605 and 614-615; a loop over the two daemons would remove the repetition.
- tools/rpcdiff/rpcdiff.py:81-82 — the `RPCDIFF_NO_SCOPED` environment switch exists only for an evidence run that is not part of normal use; it adds a second behaviour to the normaliser.

## COMPLEXITY
- tools/rpcdiff/rpcdiff.py:compare (lines 462-510) — about 18 branch points across the transport, header, JSON and batch paths.
- tools/rpcdiff/rpcdiff.py:run_group (lines 540-623) — 84 lines and about 22 branch points, with nested loops for the await-gone and settle operations.
- tools/rpcdiff/rpcdiff.py:Differ.walk (lines 386-416) — about 10 branch points across type dispatch, key checks and array handling.
- tools/rpcdiff/rpcdiff.py:Templ.sub_raw (lines 275-298) — a while loop with a 7-way elif chain (about 9 branches).
- tools/rpcdiff/rpcdiff.py:Templ.sub (lines 255-273) — about 9 branch points, including the string-prefix chain at lines 257-267.
- tools/rpcdiff/rpcdiff.py:Differ.walk_key (lines 418-442) — about 8 branch points from the normalisation and torrents table handling.

## REWRITE?
no — this is a stdlib-only test harness; its defects are local (the items above) and do not need a rewrite. Fixing the listed bugs and splitting `compare` and `run_group` is enough.
