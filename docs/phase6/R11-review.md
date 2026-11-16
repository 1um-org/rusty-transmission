# R11 review: unit uf (p6-uf)

Scope: UB-torrent_metainfo-002 piece-length range check, UB-torrent_magnet-001 `ws=` webseeds saved as `url-list`. Diff reviewed: merge-base(port, p6-uf)..p6-uf.

## Verified OK
- Piece length (`torrent_metainfo.rs` Int64, ~916-927): range `1..=u32::MAX` on the i64 before the cast; 0, negative, 2^32 and above all rejected; u32::MAX accepted. Error is set only if none is set (matches other handlers), returns false. Minimal; `//@ upstream:` marker and `//|` lines unchanged (diff adds only `//` Rust-side lines, G5 ok).
- Magnet (`torrent_magnet.rs` ~500): inserts `TR_KEY_url_list` after the loop, inside the `n_webseeds > 0` guard. So no `ws=` gives no key (output identical to C++), several `ws=` give one list in order. Intent matches the dropped `webseed_vec` in torrent-magnet.cc:180-187. Keys are in a map and the benc writer orders them, so saved-file key order is not affected by insertion point.
- Before-evidence (`ci-logs/uf-before.log`): both new tests FAILED for the intended reason (parse returned true, error code 0; no `url-list`). Control case passes before.
- uf.md rows: DEV torrent_metainfo.013 / torrent_magnet.108 numbering follows .012 / .107; UPSTREAM_BUGS and LEDGER text accurate; differential differences (crafted piece length; magnet with `ws=`) named correctly.

## Findings

### HIGH
None.

### MEDIUM
None.

### LOW
1. `tests/torrent_metainfo_test.rs` (new test, ~line 476-497): only 4294983680 and -1 tested. Add 0 and 4294967296 (2^32, truncates to 0) as rejected, and 4294967295 (u32::MAX) as accepted, to pin both boundaries. Zero was previously rejected later by a different path/message; the new message is "invalid 'piece length': 0", a small unrecorded wording change (mention in DEV .013).
2. `tests/torrent_magnet_test.rs` (new test): asserts only a substring of the benc; it does not check the no-`ws=` case stays free of `url-list`, nor the full round-trip (re-parse the saved bytes and compare `webseed(i)`). Suggest adding a torrent without webseeds assertion `!contains("url-list")`.
3. `torrent_metainfo.rs` fix adds two `unsafe` blocks where one `let err = unsafe { &mut *context.error }` would do (fewer audit sites; D-608 pattern). Cosmetic.
4. DEV row line ranges (916-927, 500-501) are approximate; integrator should recompute after merge.

## Verdict
Merge (LOW items optional; add boundary tests if cheap).
