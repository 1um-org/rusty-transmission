# Phase 6 unit U-F: worklist bug fixes (torrent_metainfo piece length, torrent_magnet webseeds)

Unit `uf`, branch `p6-uf` (from `port` dbc2684). Bugs from `docs/phase6/U0-ub-triage.md` section 3 (U-F). Both fixed with one regression test each; each test fails before the fix and passes after. Bug fixes only: the `//@ upstream:` marker and every `//|` line stay in order, so line-check passes.

## 4.1.x check

`git -C upstream log --oneline 4.1.4..origin/4.1.x -- libtransmission/torrent-metainfo.cc libtransmission/torrent-magnet.cc` gives one commit, `5b2c079f4` (#9213, "serve valid metadata after editing trackers"). It changes `save_announce_list`, `parse_benc` error reporting and the `use_new_metainfo` error message. It does not touch the `piece length` handler (`torrent-metainfo.cc:234`) or the magnet webseed block (`torrent-magnet.cc:180-187`). `docs/upstream-watch/worklist-4.1.x.md` lists both files as "applies" for test hunks only. So there is no 4.1.x fix for these two bugs; the fix here follows the triage and upstream 4.1.4.

## Fixes

| Bug | File | Fix | Regression test | Before the fix | After |
|---|---|---|---|---|---|
| UB-torrent_metainfo-002 | `torrent_metainfo.rs` `MetainfoHandler::Int64` (`piece length`) | a value outside `1..=u32::MAX` sets `context.error` to `EINVAL "invalid 'piece length': <value>"` (only if no error is set yet, as the other handlers do) and returns false; the `u32` cast only runs for in-range values | `TorrentMetainfoTest.p6PieceLengthOutOfRangeIsRejected` (torrent_metainfo_test.rs, appended): control with `piece length` 16384 parses; 4294983680 (2^32 + 16384) and -1 are rejected with EINVAL and the message | FAILED: `parse_benc` returns true for both (the value was truncated to 16384 and to 4 GiB), error code 0 | ok |
| UB-torrent_magnet-001 | `torrent_magnet.rs` `set_metadata_piece_helpers::build_metainfo_except_info_dict` | the built webseed list is inserted as `TR_KEY_url_list` (upstream intent, torrent-magnet.cc:182-187) after the loop, instead of being dropped | `TorrentMagnetTest.p6WebseedsAreSavedAsUrlList` (torrent_magnet_test.rs, appended): parses `webseed-getright-list.torrent` (2 webseeds), builds the saved metainfo, serialises it to benc, checks the bytes contain `8:url-listl27:http://www.webseed-one.com/23:http://webseed-two.com/e` | FAILED: no `url-list` in the output | ok |

To let the test call the builder, `set_metadata_piece_helpers` changed from `mod` to `pub(crate) mod` (Rust line only; the function was already `pub`).

Test imports added to torrent_magnet_test.rs: `crate::tr_strbuf::*` (tr_pathbuf) and `crate::variant::*` (tr_variant_serde).

## R11 review follow-up

Fixes for the four LOW findings in `docs/phase6/R11-review.md`:

1. Boundary tests (`TorrentMetainfoTest.p6PieceLengthOutOfRangeIsRejected`): rejected values now 0, -1, 4294967296 (2^32) and 4294983680 (2^32 + 16384); u32::MAX (4294967295) is accepted. The 0 case gives the message `invalid 'piece length': 0` (the value was previously rejected later by another path with a different message; recorded in DEV torrent_metainfo.013).
2. Magnet without `ws=`: new test `TorrentMagnetTest.p6NoWebseedsNoUrlList` parses `ubuntu-18.04.6-desktop-amd64.iso.torrent` (0 webseeds) and asserts the synthetic metainfo has no `url-list`.
3. The `piece length` handler now has one `unsafe` block (`let err = unsafe { &mut *context.error };`) instead of two, with one SAFETY note.
4. DEV row line ranges recomputed from the file as it stands: torrent_metainfo.rs 917-926 (was 916-927), torrent_magnet.rs 500-501 (unchanged).

## Evidence

- Before (unfixed code, new tests only): `ci-logs/uf-before.log`. Both tests FAILED as described above. The control assertion in the piece-length test passed, so the failure is the missing rejection only.
- After: `ci-logs/uf-after.log`. Both tests `ok` (the boundary and no-`ws=` tests were added in the R11 follow-up and pass in the gate run below).
- Full gate (after R11 follow-up): `ci-logs/ci-p6-uf.log`, last line `CI PASSED`, rc 0. No SIGSEGV in torrent_magnet tests; the U19 flake did not occur, so no rerun.

## CI numbers

- Tests: **803 passed / 0 failed / 14 ignored** (the three new tests included; no test weakened, ignored or deleted).
- count-unsafe: **TOTAL unsafe=4048 SAFETY=4036**, MISSING 0 (gate passed). These totals are for the `port` head this worktree was cut from (dbc2684), which already contains other P6 units; the U0 baseline numbers (4274 / 4258) do not apply to this tree. The change in this unit adds 1 `unsafe` block in `torrent_metainfo.rs` `Int64`, with a `// SAFETY:` note; the magnet fix adds none.
- fmt, clippy -D warnings, line-check (163 translated files), stubs and devcheck: all pass in the gate.

## Expected differences vs the C++ reference (for G3 on `port`)

- `scripts/difftest-parsers.sh` (torrent_metainfo): a crafted .torrent with `piece length` 4294983680 or -1 is accepted by the C++ reference (truncated piece size) and rejected by the Rust port. Expected, a recorded bug-fix difference (row torrent_metainfo.013 below). A real torrent with a valid piece length has no difference.
- `scripts/difftest-parsers.sh` / magnet paths: for a magnet URI with `ws=` webseeds, the saved `.torrent` produced by the Rust port now contains `url-list`; the C++ reference does not. Expected bug-fix difference (row torrent_magnet.108). Magnets without `ws=` produce identical bytes.
- No difference expected in `scripts/swarm.sh` or `scripts/real-torrent.sh`.

## Rows for the integrator (do not paste from here; integrator appends)

### DEVIATIONS.md (category `p6-fix`)

```
DEV torrent_metainfo.013 | crates/libtransmission/src/torrent_metainfo.rs | 917-926 | p6-fix | libtransmission/torrent-metainfo.cc:234 | MetainfoHandler::Int64 for 'piece length': a value outside 1..=u32::MAX is rejected with EINVAL "invalid 'piece length': <value>" instead of being truncated to uint32_t (2^32 + 16384 became 16384, -1 became 4 GiB); fixes UB-torrent_metainfo-002 (P6 U-F)
DEV torrent_magnet.108 | crates/libtransmission/src/torrent_magnet.rs | 500-501 | p6-fix | libtransmission/torrent-magnet.cc:182 | build_metainfo_except_info_dict: the webseed list is inserted as url-list in the saved metainfo (upstream builds webseed_vec and drops it, so ws= webseeds are lost from the synthetic .torrent); fixes UB-torrent_magnet-001 (P6 U-F)
```

### LEDGER.csv notes

- torrent_metainfo.rs: `P6 U-F bug fix (piece length range, UB-torrent_metainfo-002), 1:1 mapping kept (//| lines unchanged)`
- torrent_magnet.rs: `P6 U-F bug fix (url-list, UB-torrent_magnet-001), 1:1 mapping kept; set_metadata_piece_helpers made pub(crate) for the test`

### UPSTREAM_BUGS.md ("Fixed in Phase 6" notes; replace `status:`)

- UB-torrent_metainfo-002: `status: fixed in P6 (U-F): piece length outside 1..=u32::MAX rejected with EINVAL; regression test TorrentMetainfoTest.p6PieceLengthOutOfRangeIsRejected; DEV torrent_metainfo.013. Not in 4.1.x (checked: 5b2c079f4 does not touch this block).`
- UB-torrent_magnet-001: `status: fixed in P6 (U-F): webseeds saved as url-list in the synthetic metainfo; regression test TorrentMagnetTest.p6WebseedsAreSavedAsUrlList; DEV torrent_magnet.108. Not in 4.1.x (checked: 5b2c079f4 does not touch this block).`

### Other integrator notes

- Run `scripts/difftest-parsers.sh` on `port` after integration; expect the piece-length difference above (C++ accepts, Rust rejects).
- Worklist: these hunks are in `torrent_metainfo.rs` and `torrent_magnet.rs`, both on the 4.1.x worklist. When the watch application runs, the 4.1.x hunks (torrent-metainfo.cc `save_announce_list`, torrent-magnet.cc error message) do not overlap these lines.
