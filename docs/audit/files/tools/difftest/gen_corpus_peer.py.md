# tools/difftest/gen_corpus_peer.py
lines: 548 | unsafe: 0

## BUG?
- tools/difftest/gen_corpus_peer.py:281,324 — `md_id` is hard-coded to 3, but the handshake advertises `ut_metadata` from `ext_m` (random among 2, 9, 0, 255 at line 261), so generated metadata frames use an extension id the peer never advertised; `ut_pex` (line 280) correctly uses the advertised id.
- tools/difftest/gen_corpus_peer.py:343-362 — `special_msgs` advertises `ut_metadata: 2` in the handshake (line 343) but every BEP 9 frame (lines 344-362, `ltep(3, ...)`) is sent on id 3, so the `meta_*` and `metareq*` sessions do not exercise the advertised metadata path they are meant to test.
- tools/difftest/gen_corpus_peer.py:459-461,466 — `outgoing_enc_vector` silently returns `b''` when the regex finds no `sendB64ToClient` chunks (no assert or error), so the `outenc_*` handshake seeds become empty without any signal if the upstream test changes.
- tools/difftest/gen_corpus_peer.py:520 — default `--out` is `target/difftest-peer/corpus`, resolved against the CWD, while `--repo` resolves from the script location; running from another directory writes the corpus outside the repo.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/gen_corpus_peer.py:35,143,456 — `open(...).read()` without a context manager leaks file handles; use `with open(...) as f:`.
- tools/difftest/gen_corpus_peer.py:234 — `b'd5:filesle e'.replace(b' ', b'')` builds a literal with a stray space and strips it; write `b'd5:fileslee'` directly.

## DRY / YAGNI / KISS
- tools/difftest/gen_corpus_peer.py:43-46 — `mutate()` is defined but never called (`build` passes `fn` directly); dead function.
- tools/difftest/gen_corpus_peer.py:440 — `ABCDE = None` is an unused module constant.
- tools/difftest/gen_corpus_peer.py:528 — `raw_torrent` is unpacked and never used.
- tools/difftest/gen_corpus_peer.py:531 — `blobs` is assigned in `build()` and never read.
- tools/difftest/gen_corpus_peer.py:509 — `rnd.randrange(256) & ~0x00` is an identity mask.
- tools/difftest/gen_corpus_peer.py:215-216 — `seeds_scrape` re-imports hashlib and recomputes sha1 inline instead of using the `sha1()` helper at line 443.

## COMPLEXITY
- tools/difftest/gen_corpus_peer.py:254 `mseq` — about 40 branches: a 14-way if/elif chain inside a loop, many inline ternaries for optional handshake keys, and nested choice trees.
- tools/difftest/gen_corpus_peer.py:385 `mut_msgs` — about 22 branches across the mutation dispatch, with nested try/except and frame-level edits.
- tools/difftest/gen_corpus_peer.py:464 `seeds_handshake` — about 20 branches over three loops with repeated reserved-bit ifs.
- tools/difftest/gen_corpus_peer.py:182 `seeds_announce` — about 20 branches from ten optional-key ifs inside one loop.
- tools/difftest/gen_corpus_peer.py:110 `seeds_bitfield` — nesting depth 5 (for n, for k, for ops, if/elif op chain, inner sub-op ifs), about 12 branches.

## REWRITE?
no — a deterministic corpus generator; the defects are local (the MSE/ut_metadata id mismatch, the silent empty-seed path, the default output path) and the rest is cleanup.
