# RF5a-2 applied (review-fix, VR5a V1 locator sweep)

Files: DEVIATIONS.md only. Locator field (the `<line>` column) of 10 rows in the stub files was re-pointed to the line of each `// [deviation: <id>]` tag in the current code (stubs/torrent.rs, stubs/session.rs). No row was added or removed; no other field and no `.rs` file was touched.

Cause: BF5a (3c3e70e) inserted lines in stubs/torrent.rs and stubs/session.rs; RF5a-1 swept only the 5a-owned rows.

## Rows changed (id: old -> new)

VR5a V1 list:
- torrent.001: 7, 456 -> 7, 462
- torrent.002: 563 -> 569
- torrent.003: 528 -> 534
- torrent.004: 541 -> 547
- torrent.005: 21, 572, 601, 610 -> 27, 578, 607, 616
- session.002: 29, 31, 33, 39, 45, 65, 69, 73 -> 29, 31, 33, 43, 63, 67, 71 (39 was the session.004 tag; 45, 65, 69, 73 were 1-3 lines below their tags, now exact)
- session.004: 35, 84 -> 39, 82 (35 was the session.007 tag)

Found by the final check, not in the VR5a list:
- session.001: 2, 5, 27, 656 -> 2, 5, 27, 654
- session.003: 82 -> 80 (82 is the session.004 tag)
- session.005: 682, 690 -> 680, 688

Stale locator values: 19 in 10 rows (15 in the VR5a list, 4 more above).

Rows left unchanged: session.006 (44-53), session.007 (35-38, 767-808), torrent.006 (19-23), torrent.007 (725-738). Their range starts are tag lines and the ranges cover every tag of the id in that file, so they were kept as spans.

## Final check

Script: every DEV row whose id starts with torrent_ctor., tr_udp., announcer_http., announcer_test., makemeta_test., session.00 or torrent.00. Each row's locator must equal the tag line(s) of its id in the row's `.rs` file (a range must start at a tag line and cover every tag of the id in that file), and every tag line must be named by the row. Tags of the id in any other file are also reported.

- Rows checked: 64 (torrent_ctor. 3, tr_udp. 15, announcer_http. 32, session.00x 7, torrent.00x 7; announcer_test. and makemeta_test. 0 rows).
- Mismatches left: 0.
