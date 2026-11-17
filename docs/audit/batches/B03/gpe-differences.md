# B03 GPe differences (difftest-peer, B03 HEAD 78fc22e, rebased; bitfield 2111, announce 1145, scrape 163, msgs 293 re-checked): classification

Method: for every differing record (full set, from target/wt/B03/target/difftest-peer/out/*.{cpp,rs}.out and corpus/), the input was parsed
and tested against the fix condition. Every record was attributed; no differing record lacks a trigger condition. Verdict: ALL A (intended), no B.

| class | count | verdict | DEV / unit | evidence |
|---|---|---|---|---|
| announce-1 (CONNECT only) | 952 | A | announcer.652 (interval clamp 0..=i32::MAX), BUG-23, announcer_http.rs ~l.708-715 | `d8:intervali-1ee`: cpp INTERVAL -1, rust 0. `interval i4294967296`: cpp 4294967296, rust 2147483647. `i-16385`: cpp -16385, rust 0. Condition (interval or min interval <0 or >i32::MAX) holds in all 1145 announce diffs. |
| announce-2 (N, PEX) | 120 | A | announcer.657 (peer port `u16::try_from`, entry dropped), BUG-23, announcer_http.rs ~l.744 | peer dict `4:porti-1e` (or 65535+k): cpp truncates `as u16` and keeps the peer (e.g. 1.2.3.4:4464 from port -61072), rust drops that peer. Condition (peer port <0 or >65535) holds in all; in-range ports (0, 65535) agree. |
| announce-3 (CONNECT, N, PEX) | 73 | A | both of the above | records with a hostile interval and a hostile port together (`interval -9223372036854775808` plus a bad port). |
| scrape-1 (CONNECT) | 163 | A | announcer.652 (min_request_interval clamp), BUG-23, announcer_http.rs ~l.1272 | `min_request_interval i-1e`: cpp MININT -1, rust 0. All 163 inputs have min_request_interval <0 or >i32::MAX; ROWS, ERR, TIMEOUT identical. Well-formed scrape responses agree (2522/2685). |
| bitfield-1..5 | 1269+476+201+163+2 = 2111 | A | BUG-05 bitfield.001-.004 (bitfield.rs: set_raw truncate l.781, set() idx>=n l.849, hint needs bit_count>0, count/span clamp) | Every differing record carries at least one of: set_raw with more bytes than ceil(n/8) (incl. n=0), set/unset index >= n (n>0), span end > n, size-0 bitfield with has_all (counts: excess raw present in ~2070, idx>=n 1.4k, size0 105; none without a trigger). Ex: bitfield-1 `n=0, raw 6 bytes`: cpp count=16 for size 0, rust 0 (bitfield.004). bitfield-2 `n=7, raw 4 bytes ff00001a`: cpp count=11 raw=ff00001a (more bits than the 7 in the set), rust count=7 raw=fe (bitfield.004). `n=65, set 65..71`: cpp count=1 (bit past end), rust 0 (bitfield.002). bitfield-4/5 `intersects 1 vs 0`: follows from the other bitfield's over-long raw being truncated. Well-formed set_raw (len == ceil(n/8)) is NOT changed: no record without an excess/out-of-range trigger differs (918/3029 agree, incl. all such). |
| msgs-1 (EVENT) | 244 | A | peer_msgs.465 (170 alone; 465 with others 29), .472/.471 magnet Piece/Reject (~30), .464, .468-.470, .474, bitfield.001, torrent_magnet.109 | rust adds `type=14 err=90` or ignores/errs per fix; all 244 carry at least one trigger (script, 78fc22e). Alone: 465=170, 472-magnet=26, 464=2, 470=3, 474=1, 472=1, empty-bitfield-on-magnet=4. |
| msgs-2 (HAVE, INFO) | 20 | A | bitfield.001 (empty Bitfield on magnet; 3 also carry 471 magnet) | seed/all 1 vs 0 |
| msgs-3 (EVENT, HAVE) | 13 | A | peer_msgs.464 (Have >= 2^20 on magnet; 5 also 471, 2 also 465) | rust ignores |
| msgs-4 (EVENT, HAVE, INFO) | 5 | A | bitfield.001 + peer_msgs.465 (4 of 5) | empty bitfield on magnet plus oversize |
| msgs-5 (OUT) | 5 | A | torrent_magnet.109 (metadata_size > 64 MiB, 4); peer_msgs.468/469 (ut id > 255, 1) | no ut_metadata request sent / id not narrowed |
| msgs-6 (EVENT, OUT) | 4 | A | torrent_magnet.109 (3, with 472 magnet) + peer_msgs.472 magnet (1) | request not sent plus ERANGE |
| msgs-7 (EVENT, HAVE, MSGS) | 2 | A | peer_msgs.471 + .472 on magnet (Reject ignored, Piece refused) | |
| msgs total | 293 | A | all 293 carry a B03 trigger; no unexplained record | |

Mixed records (a record can carry several triggers): 465 size 172; magnet Piece/Reject 30; empty bitfield on magnet 22; metadata_size > 64 MiB 28 (with others); Have >= 1<<20 on magnet 18; LTEP ext id > 255 (468/469) 6; LTEP `p` > 65535 (470) 5; piece/offset range on non-magnet (467/471-474) 6.

Notes (not regressions, but broader than the DEV row text; for the COORD to confirm the rows cover them):
1. peer_msgs.472/471 (`piece_index_in_range(index, piece_count)`) uses `piece_count()`, which is 0 for a magnet torrent without metainfo. So on a magnet torrent EVERY Piece message (id 7) now gets ERANGE and a disconnect, and every FextReject is ignored (about 54 records: wire has id 7/16 with flag bit0). Upstream would pass an unsolicited block to the cache. We never request blocks without metainfo, so legitimate peers do not send them; the behaviour is defensible, but DEV peer_msgs.471/.472 should mention "also when no metainfo". Location: peer_msgs.rs Piece handler (~l.3785-3797) and Reject (~l.3723-3733).
2. bitfield.001 changes `has_all()` for ANY size-0 bitfield recount, e.g. an empty Bitfield on a magnet torrent (seed flag 1 -> 0). Valid peers send a non-empty bitfield (handler sizes have_ to payload*8 for magnet), so no valid input is affected. Location: bitfield.rs recount (l.666, l.905).
3. msgs ext-id/port: ltep_port keeps `p > 0` as before; only `p > 65535` is newly ignored (was truncated).

Verdict summary: announce A, scrape A, bitfield A, msgs A. No B regression found; no valid-input difference found (all differing inputs are hostile or malformed).
