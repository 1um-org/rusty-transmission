# B03 BUG-28: resume robustness (A07-B4, A07-B5, A07-B6 resume side)

Plan: `docs/audit/batches/B03/plan-BUG-28.md` (COORD rulings binding). Branch `B03-BUG-28` on top of `B03` (which carries BUG-05 bitfield set_raw truncation).

## Changes (crates/libtransmission/src/resume.rs)
- Narrowing (DEV resume.502): file priority list (~603), ratio mode (~777), idle minutes (~804) and mode (~813), corrupt (~1452), downloaded (~1498), uploaded (~1514), max peers (~1530), bandwidth priority (~1637), sequential piece (~1668). Each value goes through `T::try_from(v).ok()` before its `if is_some()`, so an out-of-range value leaves the field unloaded.
- Legacy time_checked (DEV resume.503): `base.checked_add(offset).unwrap_or(0)` (~1238); after the loop, `n_pieces > 1 && n_pieces >= n_ll` sets time_checked 0 (~1241-1244). The one-piece / loop-never-runs case is unchanged (COORD ruling).
- Blob length (DEV resume.504): `blob_bytes = (block_count + 7) / 8` (~1308); the `blocks` string branch (~1320) and the `bitfield` raw branch (~1339) set `err` on a length mismatch (none/all/empty keywords excepted), which sends the torrent to verify.

## Tests (crates/libtransmission/src/tests/resume_test.rs, appended)
- `ResumeTest.legacyTimeCheckedShortListUnchecked`
- `ResumeTest.legacyTimeCheckedBaseOverflowUnchecked`
- `ResumeTest.outOfRangeNarrowingFieldsSkipped`
- `ResumeTest.oversizedBlocksBlobNeedsVerify`

## Evidence
- Before (each test fails on the base commit of this unit): `ci-logs/gr-B03-BUG-28-before.log`
- After: `ci-logs/gr-B03-BUG-28-after.log`
- Not observable from the test: the fields_loaded bits and the verify queue (the tests assert the visible results only).

## Record rows
DEV resume.502, resume.503, resume.504; UPSTREAM_BUGS notes for A07-B4, A07-B5, A07-B6 (resume side); DECISIONS D-1210.
