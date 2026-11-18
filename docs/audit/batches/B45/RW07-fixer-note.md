# RW07 fixer note (B45): `MetainfoHandler` rewrite (metainfo R1)

last-1to1 sha for the .cc part of torrent_metainfo.rs: bd7484fe (`git show bd7484fe:crates/libtransmission/src/torrent_metainfo.rs`). The base of this branch is B45 fe17edeb (= port bd7484fe + RW-03).

## What changed
- `torrent_metainfo.rs` (rewritten from the `namespace { MaxBencDepth }` line to the end of the handler; file 2091 -> 1148 lines):
  - `MetainfoHandler<'a> { base: BasicHandler, tm: &'a mut tr_torrent_metainfo, info_span: Option<(usize, usize)>, piece_size, length, tier, file_subpath, file_length, total_size, state }`. No raw pointer, no `unsafe`; `encoding_` (parsed, never read) is gone; `State` is a private enum.
  - The 64 one-constant impl blocks and the `pathIs/pathStartsWith` if/else chains are two const tables, `INT_RULES` and `STR_RULES`, entries `(Match::{Is,Prefix,PrefixAtDepth}, &[PathKey], Action)`, first match wins, in the order of the old chains. Two tables, not one: the old ignore lists differ for ints and strings (a string at `duration` still warns), so one shared table would change the warnings.
  - Callbacks (`start_dict`, `end_dict`, `start_array`, `end_array`, `on_int`, `on_string`, `finish_info_dict`, `finish`, `add_file`, `set_pieces`) return `Result<(), tr_error>`: `Err(e)` with a set `e` fails with that message, an unset `e` fails without message (the old bare `return false`). `adapt` copies a set error into `context.error` and returns `Cancel`. The `benc::Handler` trait impl only calls these.
  - BUG-26 checks are kept in `finish` / `on_int` / `add_file` (negative lengths, u64 total overflow, block count > u32::MAX, piece length < 16384, `[deviation: torrent_metainfo.012..015]` anchors kept).
  - `Handler__Context<'a,'_>` is used through a local alias `Context<'a, 'e>`; the type itself lives in benc.rs (RW-03 file, not mine) and is shared with announcer_http.rs.
  - `parse_benc`: only the stack/handler lines (`MAX_BENC_DEPTH`).
  - The `//@ upstream: ...torrent-metainfo.cc` marker is replaced by a plain comment `// rewritten-from: ...` and every `//|` line after it is dropped (comments only; line-check cannot cope with a half-mirrored section, and rejects a `//@ rewritten-from:` line in a file that still has the `.h` `//@ upstream:` section, so the `.h` section stays checked).
- `tests/torrent_metainfo_test.rs`: appended `rw07_golden` module and test `TorrentMetainfoTest.rw07_infohash_golden` (no existing line touched; the tr_ctorNew / tr_ctorSetMetainfoFromFile lines untouched).

## Golden test (written and generated on the unmodified base, then passed unchanged after)
`rw07_infohash_golden` parses 101 inputs: every `*.torrent` under the test assets dir (recursive, 19 files), tools/difftest/repro (1) and tools/realtorrent (1), plus 80 synthetic bencoded cases (all key paths of the tables, v1 multi-file, ignored keys, file tree, piece layers, magnet-info, BUG-26 rejections, malformed benc). Per input it compares ok/error (code and message) and, for ok: v1 and v2 info-hash hex, name, file count, file path/size digest, total size, piece count and size, private, comment, creator, source, date, info dict offset/size, announce list with tiers, webseeds. Set `RW07_GEN=1` to print the table. Magnet links: no corpus of magnet strings exists for this module (magnet_metainfo.rs is not changed); the `magnet-info` benc dict is in the synthetic table.

## Evidence
- Filters benc_test variant_test torrent_metainfo_test torrent_magnet_test magnet_metainfo_test announcer: before (base + golden) 111 passed, after 111 passed, 0 failed, same test names (diff of the `ok` lines empty). RW-03 note had 110 before: +1 is `rw07_infohash_golden`. Logs: ci-logs/ut-B45-RW07-{before,after}.log.
- `cargo check --workspace --all-targets`, `clippy --workspace --all-targets -D warnings`, `fmt --check`: clean. line-check OK on torrent_metainfo.rs (.h section) and tests/torrent_metainfo_test.rs. devcheck: 1 finding (`benc.001: no anchor`, RW-03's, not mine).
- Unsafe (`grep -c unsafe`): torrent_metainfo.rs 39 -> 0; tests/torrent_metainfo_test.rs 7 -> 7.

## Behaviour changes
None for any fresh `tr_error`. One corner: the old `fail_einval` and the `finish` error sites kept an already-set `context.error` ("first error wins"); `adapt` now always writes the new error, like the other 9 sites did. This differs only if a caller passes `parse_benc` an error that is already set (no caller does; parse_torrent_file passes the error of a successful read). No DEV row proposed. `encoding` (stored, unused) is no longer stored.

## DEV anchors moved (locators need updating by paperwork; lines in torrent_metainfo.rs)
torrent_metainfo.001: 875; .002: 946; .003: 934; .004: 958; .005: 980; .006: 1020; .007: 1029; .012: 766, 988 (third anchor, in the old StartDict `info_dict_begin_off_` assignment pair, merged: now 2); .013: 856-857; .014: 717, 838, 863, 961, 1011, 1023 (the `fail_einval` helper line is gone: 7 -> 6); .015: 857. .008-.011 (parse_benc, parse_torrent_file) moved by the file shrink; grep them. Suggest LEDGER note `1:1 mapping dropped for the .cc part (RW07), last-1to1:bd7484fe`.

## DEFERRED
- benc.rs / announcer_http.rs / variant_benc.rs: rename `Handler__Context<'a,'e>` to the one-lifetime `Context<'a>` form (needs the context to own or hide its `error` borrow; touches files of other units). torrent_metainfo.rs uses a local alias `Context<'a, 'e>`.
- announcer_http.rs: its inherent bool callbacks stay (not mine, compiles unchanged).
- Design says one const table; two tables kept for the reason above.

Follow-up: adapt() kept the first error again (an already-set tr_error is not overwritten, as fe17edeb fail_einval and the finish guards); test rw07_preset_error_kept (failed before, ok after; logs ci-logs/gr-B45-RW07-{before,after}.log); module filters torrent_metainfo 22, torrent_magnet 5, magnet_metainfo 4, benc 6 pass, clippy and fmt clean, unsafe in torrent_metainfo.rs 0. Behaviour change vs RW07 d4d5da5f only (restores parent); DEV rows none.
