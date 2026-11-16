# crates/libtransmission/src/tests/announcer_test.rs
lines: 445 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/announcer_test.rs:134,190 — `if response.pex.len() == 1 { ... }` guards the `pex[0]` access with a C++-style check; a slice pattern (`let [peer] = response.pex.as_slice() else { panic!(...) }`) states the same precondition directly.
- crates/libtransmission/src/tests/announcer_test.rs:276,278,280,352,354,356,414,416,418 — each scrape test hand-indexes `response.rows[N].info_hash.fill(...)` per row; `for (row, b) in response.rows.iter_mut().zip(*b"abc") { row.info_hash.fill(b); }` removes the manual index loop.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/announcer_test.rs:63-72,113-122,169-178,219-228 — the interval/min_interval/seeders/leechers/downloads assertion block is repeated verbatim in all four announce-parse tests; extract a helper taking the expected values.
- crates/libtransmission/src/tests/announcer_test.rs:275-282,351-358,413-420 — the identical three-row `info_hash` fill and `row_count = 3` setup is repeated across the three scrape tests; extract a helper.
- crates/libtransmission/src/tests/announcer_test.rs:286-305,362-381,424-443 — the per-row seeders/leechers/downloads assertion triples are repeated across the three scrape tests; a helper taking `(row, seeders, leechers, downloads)` expectations would cover all three.
- crates/libtransmission/src/tests/announcer_test.rs:44,94,144,200,242,311,387 — the closure parameter `this` is never referenced in any test body.

## COMPLEXITY
- none

## REWRITE?
no — This is a one-to-one port of upstream `announcer-test.cc` with no unsafe code; the only worthwhile changes are small helper extractions and a slice pattern in place of the length guard.
