# tools/realtorrent/rt_driver.py
lines: 511 | unsafe: 0

## BUG?
- tools/realtorrent/rt_driver.py:327,503 — with `--download-dir ''` (documented at line 502) the daemon keeps its own default, but --check-dir still defaults to /dl (line 503), so the file checks at 417-427 look in the wrong place and fail spuriously.
- tools/realtorrent/rt_driver.py:74,417-418 — torrent-supplied path components are joined without rejecting `..` or absolute parts; an absolute component makes os.path.join discard check_dir, so a hostile torrent can make `run` open and hash files outside check_dir (read-only, impact low).
- tools/realtorrent/rt_driver.py:433-436 — for single-file torrents `rel = fn` keeps only the basename while os.walk recurses into subdirectories, so files of other torrents in check_dir are counted as extras; the "no-leftover-files" check at 436 then looks only at `.part` extras although its detail prints all extras, so the name overclaims.
- tools/realtorrent/rt_driver.py:227-231 — scrape_complete (line 202-206) is called without try/except; a transient tracker error raises out of cmd_seed instead of logging "SEED FAIL" and returning 1.
- tools/realtorrent/rt_driver.py:215-216 — `(res.get("torrent_added") or res.get("torrent_duplicate"))["hash_string"]` raises TypeError when neither key is present, instead of a logged failure.
- tools/realtorrent/rt_driver.py:197,216 — `assert` is used for input validation (info-hash mismatch, seeder tid mismatch); under `python -O` these checks are removed and the mismatch passes silently.
- tools/realtorrent/rt_driver.py:469-474 — cmd_compare only compares `rs[0]` and `rs[1]` (lines 473-474); a third result file is ignored without a message.
- tools/realtorrent/rt_driver.py:38-60 — bdecode takes a `depth` argument (lines 47, 54) but never limits it, so a deeply nested hostile .torrent raises RecursionError in `info` instead of a clean error.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/realtorrent/rt_driver.py:38-63 — bdecode duplicates the bencode reader in tools/diskcompat/compare.py:35-57 (bdec/bparse).
- tools/realtorrent/rt_driver.py:91-116 — Rpc.call repeats the 409 handshake of tools/realtorrent/smoke_http.py:61-86 and tools/diskcompat/scenario.py:70-96.
- tools/realtorrent/rt_driver.py:132-134 — http_get is a second urllib wrapper (no HTTPError handling) beside the one in smoke_http.py:21-26.
- tools/realtorrent/rt_driver.py:237-257 — hash_file always builds sha256 (line 238) and then also adds it from algos; minor.
- tools/realtorrent/rt_driver.py:165-166 and 169-199 — TEST-ONLY: cmd_gen and SELFTEST_FILES exist only for the selftest (docstring line 8).
- tools/realtorrent/rt_driver.py:209-233 — TEST-ONLY: cmd_seed is used only by the selftest and docker-smoke (docstring line 9).

## COMPLEXITY
- cmd_run, lines 281-463: about 60 branch points (if/for/while, conditional expressions, comprehension filters), nesting depth 4 (while, if, for, if); the largest unit in this file.
- bdecode, lines 38-63: about 8 branch points, recursive.
- cmd_compare, lines 467-481: about 6 branch points.
- hash_file, lines 237-257: about 6 branch points.

## REWRITE?
no — a procedural test driver; cmd_run would read better split into download, verify and file-check phases, but nothing needs a rewrite.
