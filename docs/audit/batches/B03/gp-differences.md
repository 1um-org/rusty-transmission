# B03 GP gate: parser differential accounting (track B, COORD 9)

Source: ci-logs/GP-B03-batch.log (B03 HEAD 78fc22e), records `target/wt/B03/target/difftest/out/*.{cpp,rs}.out`, corpus `.../corpus/`. Baseline GP-B02: metainfo 49 differ / 15 classes, magnet 0.
Method: python3 -I script over all 139 differing metainfo records and 13 magnet records. "Old" = record whose `piece length` is outside 1..=u32::MAX (this is exactly the 49 of DEV torrent_metainfo.013, count verified = 49). "New" = the other 90. Each new record was checked against the fix condition by regex on the corpus bytes (`12:piece lengthi<N>e`, `6:lengthi<N>e`): condition satisfied for 90/90 metainfo and 13/13 magnet. No regression found (verdict B: none).

## Metainfo: 49 old + 90 new = 139

| Cause (fix) | Records | Verdict | DEV id | Condition checked | Example |
|---|---|---|---|---|---|
| piece length 1..16383 (piece length < BlockSize rejected) | 40 (32 ERR/ERR, 8 OK/ERR) | A | torrent_metainfo.015 | 40/40 have a piece length in 1..16383 (values 1,3,31,184,255,256,1634,16383...) | 00078_e_pl_1 (cpp 'pieces' size mismatch, rust invalid 'piece length': 1); OK/ERR: 01270_ms_e_pl_2p32m1 (pl 255) |
| negative `length` | 40 (39 new + 1 old-counted) | A | torrent_metainfo.014 (A07-B1) | 39/39 have a `6:lengthi-N` int; 1 more (00466_mb_e_v2_str: stray `i-1e` read under stale key `length`, cpp: premature end-of-dict) is the same check firing on a malformed dict | 00466_mb_e_v2_str (stray case); see class 4 records |
| block count > u32::MAX (total size > 64 TiB; no u64 sum overflow in this corpus) | 10 | A | torrent_metainfo.014 (A07-B3), block_info.001, torrent_files.008 | 10/10: sum(length)/16384 > 2^32-1 (e.g. 2^63-1, 2x2^62, 2^53); cpp ERR 'pieces' size mismatch, rust 'torrent too large' | 00074_e_len_big, 00115_e_files_len_big |
| Old (torrent_metainfo.013, unchanged) | 49 (11 OK/ERR, 38 ERR/ERR) | A (pre-existing) | torrent_metainfo.013 | 49/49 piece length outside 1..=u32::MAX | 00001-class records with pl <= 0 or > u32::MAX, e.g. 01423_ms_t_dup-files (pl -1) |

Note: of the 40 `piece length` records, 8 are cpp OK (valid-looking tiny torrents with pl 33..16383); C++ accepts them and only asserts in debug (X-DEBUG-ASSERTS, `block_info.rs:354`). All 8 are synthetic edge inputs (`_e_`), not real-world torrents. Rejection is the intended 015 behaviour. (01422_ms_e_info_dup_name has pl 33 and counts in the 8.)
Message order: the Rust parser rejects at the Int64 callback, so on records with several defects Rust reports `invalid 'length'`/`invalid 'piece length'` first, where cpp reports a later error (duplicate path, no files, size mismatch). That produces the ERR/ERR message and code (84 vs 22, 7 vs 22, 0 vs 22) classes.

## Per class (log numbering metainfo-N), old/new

| Class | Shape | Old | New | Verdict | DEV id | Note |
|---|---|---|---|---|---|---|
| 1 | ERR/ERR size mismatch => invalid 'piece length' | 5 | 14 | A | .013 / .015 | new 14 have pl 1..16383 |
| 2 | cpp OK, rust ERR | 11 | 8 | A | .013 (old), .015 (new) | new 8 listed above, pl < 16384 |
| 3 | ERR/ERR code 84 vs 22 | 4 | 13 | A | .014 / .015 | rust fails earlier with EINVAL |
| 4 | size mismatch => invalid 'length': -N | 0 | 15 | A (new class) | .014 | all 15 carry a negative length |
| 5 | no files found => invalid ... | 5 | 10 | A | .014 / .015 | |
| 6 | missing vN metadata => invalid ...: -N | 3 | 11 | A | .014 | negative length |
| 7 | size mismatch => torrent too large | 0 | 10 | A (new class) | .014 (A07-B3) | block count > u32::MAX |
| 8 | invalid X => invalid X | 8 | 0 | A | .013 | old only |
| 9 | missing vN => invalid ...: N | 2 | 2 | A | .015 | |
| 10 | no files found => ...: -N | 2 | 2 | A | .014 | |
| 11 | invalid size => ...: N | 2 | 1 | A | .015 | |
| 12 | invalid X: N => ...: -N | 2 | 1 | A | .014 | |
| 13 | code 7 vs 22 | 1 | 1 | A | .014/.015 | |
| 14 | invalid size => ...: -N | 1 | 1 | A | .014 | |
| 15 | code 0 vs 22 | 1 | 0 | A | .013 | old only |
| 16 | `invalid path []` => invalid 'piece length': 16383 | 0 | 1 | A (new class) | .015 | 01182_ms_e_path_int; piece length 16383 < 16384 |
| 17 | `duplicate path [file1.txt]` => invalid 'piece length': -1 | 1 | 0 | A | .013 | 01423_ms_t_dup-files, already differing in B02 |
| 18 | `duplicate path [a]` => invalid 'piece length': 0 | 1 | 0 | A | .013 | 01910_ms_e_files_dupname, already differing in B02 |
| Total | | 49 | 90 | | | 139; 15 -> 18 classes: new classes are 4, 7, 16 (17 and 18 are old records renumbered, not new) |

Classes 16/17/18 and BUG-26 pathIs: NOT caused by the `pathIs(..., None, ...)` change (A07-B1/UB-torrent_metainfo-003 wildcard for files[] slot). The three records are rejected by the piece length check (16383, -1, 0), which runs before the file path is validated; two of the three (-1, 0) were already differing in B02. Rejecting `path []` or duplicate path is not a B03 change: the Rust file-path validation is unchanged (cpp also rejects them); only the reported error differs because the piece length error is raised first. No record differs because of the pathIs wildcard (records with mtime/crc32/etc. under files[] still agree). Review rows: A07-B1 (negative length, size wrap), A07-B3 (block count), UB-torrent_metainfo-003 (pathIs "" slot never matches) in docs/audit/review/metainfo.md.

## Magnet: 0 old + 13 new = 13 (class magnet-1, HASH2STR)

| Class | Old | New | Verdict | DEV id | Condition checked | Example |
|---|---|---|---|---|---|---|
| magnet-1 HASH2STR (cpp '', rust 64 hex) | 0 | 13 | A | magnet_metainfo.004 (BUG-27, UB-magnet_metainfo-002) | 13/13 contain `xt=urn:btmh:1220<64 hex>`, both OK, cpp HASH2STR empty, rust HASH2STR == lowercase hash; 212 other btmh inputs (malformed/short/long) still agree | 00025_btih_btmh, 00026_btmh_btih, 00822_mm_btih_btmh |

Rust now fills `info_hash2_str_` when it sets `info_hash2_`; upstream leaves the string empty (only the hash set). This is a deliberate fix deviation, not a regression. magnet_metainfo.005 (base32 out-of-table byte) and torrent_magnet.109 (metadata size cap 64 MiB) produce no GP difference (not reachable from the parser corpus; covered by unit tests).

## Draft text for DEV torrent_metainfo.013 (append) or new row

> Count at B03 (GP, 78fc22e): the 49 differing records listed above are joined by 90 more, 139 in total (18 classes), all explained by B03 fixes and all on malformed or hostile input: 40 records with a `piece length` in 1..16383 (8 of them cpp OK / Rust ERR; torrent_metainfo.015), 40 with a negative `length` (torrent_metainfo.014, A07-B1; the Rust parser fails at the Int64 callback, so its error text/code replaces cpp's later 'size mismatch', 'no files found', 'missing vN metadata', 'duplicate path' or 'invalid path []' error, ERR/ERR on both sides), 10 with a block count above u32::MAX (total size > 64 TiB; torrent_metainfo.014, A07-B3, block_info.001; 'torrent too large'). Magnet: 13 records differ in HASH2STR only (Rust fills info_hash2_str_ for `xt=urn:btmh:1220...`, C++ leaves it empty; magnet_metainfo.004, BUG-27). No valid input differs. Valid torrents with piece length >= 16 KiB are unaffected.
