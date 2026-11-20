# HK-21 low-load evidence (B74-R, head c0502af0, PROJ=swb, release rebuilt from B74)

Order = A.statuses_initial | B.statuses_after_start | C.statuses | D.statuses_before (rs1 vs ref1; same = =
first-start order identical), and completion orders. Load = 1-min at start/end.

| run | scen | load start/end | waited s | A | B | C | D | completion A/B/C equal | result |
|---|---|---|---|---|---|---|---|---|---|
| 1 | u8-queue | 17.25/30.98 | 120 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 2 | u8-queue | 19.83/9.22 | 180 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 3 | u8-queue | 9.22/7.01 | 0 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 4 | u8-queue | 7.01/4.32 | 0 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 5 | u8-queue | 4.32/2.36 | 0 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 6 | u8-queue | 2.36/17.22 | 0 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 7 | u8-queue | 17.22/22.36 | 0 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 8 | u8-queue | 16.23/5.76 | 60 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 9 | u8-queue | 5.76/2.41 | 0 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 10 | u8-queue | 2.41/17.75 | 0 | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait", "download_wait"] | = ["download", "download_wait"] | === | PASS rounds=3 passed=3 |
| 1 | u8-queue-verify-race | 17.75/4.49 | 0 | 0 | | | | | PASS rounds=3 passed=3 |
| 2 | u8-queue-verify-race | 4.49/3.12 | 0 | 0 | | | | | PASS rounds=3 passed=3 |
| 3 | u8-queue-verify-race | 3.12/7.81 | 0 | 0 | | | | | PASS rounds=3 passed=3 |

verify-race first_started (info): rs1 and ref1 both A=Q1, B=Q1 in runs 1, 2, 3. u8-queue statuses/completion orders identical rs1 vs ref1 in all 10 runs (status lists do not name the torrent; completion_order names it and matched).
Load note: runs started at <20 except run 1 (17.25 ok), all starts below 20 (max 19.83); load at end rose to 31 (run 1) and 22 (run 7) from other tracks.
