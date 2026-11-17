# tools/rpcdiff/gen_corpus.py
lines: 1103 | unsafe: 0

## BUG?
- tools/rpcdiff/gen_corpus.py:161 — the TR_KEY scan only reads the 60000 characters after `session_accessors()`, so any key past that window is silently dropped from the session key list and `session_get` coverage shrinks with no error.
- tools/rpcdiff/gen_corpus.py:35 — the table end is found by searching for the literal `} };` after the start; if that marker is missing `src.index` raises, and if it is found far away the slice reads extra `TR_KEY` pairs into the mapping.
- tools/rpcdiff/gen_corpus.py:59 — an unknown legacy name only prints a warning, and the bad mapping is still written to `legacy_keys.json` (line 1028), so the RPC diff compares against a wrong key name without failing.
- tools/rpcdiff/gen_corpus.py:315 — `"magnet:?xt=urn:btih:@HASH:single"[:0]` slices to an empty string, so the `@HASH:single` text is discarded and the case only sends MAGNET1; any intended hash placeholder is lost.
- tools/rpcdiff/gen_corpus.py:707 — `[{...}][:0]` is always `[]`, so "batch-empty-again" duplicates the empty batch of line 696 and never sends the single `session_close` request the expression was written for.

## UNSAFE
- none

## RUSTIFY
- tools/rpcdiff/gen_corpus.py:28-29 — `open(...).read()` twice without closing the handles; use `with open(...) as f:`.
- tools/rpcdiff/gen_corpus.py:159 — same unclosed `open(...).read()` in `session_keys()`.
- tools/rpcdiff/gen_corpus.py:1096 — `open(...)` inside the counting generator is never closed; use a `with` block.
- tools/rpcdiff/gen_corpus.py:869-870 — `import base64` and a `lambda` bound to `b` inside `group_auth`; move the import to module top and make `b` a named `def`.

## DRY / YAGNI / KISS
- tools/rpcdiff/gen_corpus.py:47-48 — the second `is_utp_camel_APICOMPAT` check is unreachable because line 38 already returns "isUTP"; delete it.
- tools/rpcdiff/gen_corpus.py:365 — `t = {"ids": [1]}` is assigned and never read.
- tools/rpcdiff/gen_corpus.py:315 — dead `[:0]` slice expression (see BUG); the literal is just MAGNET1.
- tools/rpcdiff/gen_corpus.py:419 — `torrent_stop` and `torrent_start` each appear twice in the loop tuple, so those cases run twice.
- tools/rpcdiff/gen_corpus.py:1040-1042 — the `main-legacy` manifest entry is hand-built beside `add()` for the same `main.jsonl` file; it could use the same helper with `style="legacy"`.

## COMPLEXITY
- tools/rpcdiff/gen_corpus.py:270 — `group_main`: about 290 lines, roughly 12 loops and nested blocks plus the `tset` closure; flat and sequential but hard to scan.
- tools/rpcdiff/gen_corpus.py:37 — `legacy_name`: about 6 branches with a nested regex and camel/kebab switch.
- tools/rpcdiff/gen_corpus.py:1025 — `main`: about 8 branches, a nested `add` closure, and manifest assembly in one function.
- tools/rpcdiff/gen_corpus.py:603 — `group_protocol`: about 115 lines of straight-line calls with 5 loops; acceptable but long.

## REWRITE?
no — it is a one-shot generator whose logic is sound apart from the listed bugs; fix those in place (silent truncation, dead slices, unclosed files) rather than restructure.
