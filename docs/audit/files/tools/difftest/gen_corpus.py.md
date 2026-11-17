# tools/difftest/gen_corpus.py
lines: 746 | unsafe: 0

## BUG?
- tools/difftest/gen_corpus.py:123 — `re.sub(r'//[^\n]*', '', src)` strips comments without being string-aware, so any C++ literal containing `//` (e.g. a URL) is cut at that point and its closing quote is lost, corrupting `extract_literals` output; `/* */` comments are not stripped either.
- tools/difftest/gen_corpus.py:636-638 — `write_corpus` only `makedirs`; it never clears existing `NNNNN_*.bin` files, so a rerun with a smaller `--count` or changed seeds leaves stale entries that the differential harness would still consume.
- tools/difftest/gen_corpus.py:672 — default `--out` is `target/difftest/corpus`, resolved against the CWD, while `--repo` (line 675) is resolved from the script location; running from another directory writes the corpus outside the repo.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/gen_corpus.py:122,687,692 — `open(...).read()` without a context manager leaks file handles; use `with open(...) as f:`.
- tools/difftest/gen_corpus.py:700 — `uniq = lambda ...` assigned to a name (E731); use a `def` or `dict.fromkeys` inline.
- tools/difftest/gen_corpus.py:82-114 — `unescape_c` is a manual index-walking C-escape scanner; a `re.sub` with a callback over the escape pattern would express it in fewer, clearer lines.

## DRY / YAGNI / KISS
- tools/difftest/gen_corpus.py:527 — `new.replace(b'-', b'-')` is an identity call and `if new else m.group()` is never false (`new` is always non-empty); both are dead expressions.
- tools/difftest/gen_corpus.py:683-692 — the torrent and magnet directory scans repeat the same listdir/filter/read pattern; one helper taking the extension would do.
- tools/difftest/gen_corpus.py:714-738 — the four `write_corpus` + count + print blocks repeat the same shape; a loop over (mode, seeds, count, fn) would remove the copies.

## COMPLEXITY
- tools/difftest/gen_corpus.py:21 `benc_decode` — about 12 branches, 3 nested loops/conditions per type; moderate.
- tools/difftest/gen_corpus.py:82 `unescape_c` — about 14 branches across hex, octal, `\u` and table escapes with nested while-loops.
- tools/difftest/gen_corpus.py:486 `mut_bytes` — about 18 branches (10-way op dispatch plus digit-tweak sub-branches).
- tools/difftest/gen_corpus.py:548 `mut_tree` — about 22 branches across dict, list, int and bytes arms with nested random choices.

## REWRITE?
no — this is a deterministic test-corpus generator and its issues are local (the comment-stripping regex at line 123, the stale-file cleanup in `write_corpus`, and the default output path); no restructuring is needed.
