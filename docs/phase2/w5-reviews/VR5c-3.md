# VR5c-3: verification of RF5c-4 (2bd765e) against D-112, and restore commit 45ca415

Role R (verification, small). Read: `git show 2bd765e` (full diff), `git show 45ca415`, D-112 (DECISIONS.md:141), VR5c-2 W1-W5, C1-C2, the touched code in torrent.rs and stubs/session.rs at the new locations. No file edited except this report.

## Verdict

SIGN-OFF for RF5c-4 as ruled by D-112. Restore commit 45ca415 confirmed. Two cosmetic findings (F1, F2), no rule violation.

## Checks

- **W1 (6 sites)**: done. `unsafe { &*… }` hoisted to `let tor_ref` / `let this_ref` at torrent.rs 3256, 3781, 3798, 4276, 5979, 5993; SAFETY line kept above each. Verified in the diff.
- **W2 (9 emit sites)**: done. SAFETY notes at torrent.rs 1542, 1576, 2461, 4899, 6376, 6612, 6787, 6969, 7027 now name the `&mut self` receiver as a second re-entry path (`session->torrents().get(id)`). Form unchanged, as ruled.
- **W3 (`doomed_.emit`)**: done. torrent.rs:4028 has the torrent.552 tag and Miri-list wording.
- **W4 (`_ => {}` in start)**: done. Comment at torrent.rs:4120 (C-enum u8 newtype, as upstream switch has no default).
- **W5 (stubs/session.rs tr_peerIdInit)**: done. `let tail = unsafe {...}` with one SAFETY line; duplicate SAFETY removed (stubs/session.rs around 933).
- **C1 (tr_torrentSetFileDLs)**: done. SAFETY at torrent.rs:6415 extended with observer re-entry path and Miri list. Other wrappers untouched, as ruled.
- **C2 (on_verify_done, torrent.558)**: accepted. Tag at torrent.rs:6131; DEV row torrent.558 (DEVIATIONS.md:1040) carries the residual text and the Miri-list note.
- **No `//|` or `//@` line changed**: `git show 2bd765e -- crates/ | grep '^-' | grep '//[|@]'` returns nothing (only context lines touched).
- **No test changed**: 2bd765e touches no file under tests/ or `*test*`.
- **Locators**: DEV torrent.552 row lists 1539, 1573, 2459, 4028, 4235, 4291, 4903, 6382, 6618, 6793, 6975, 7033; the 12 `deviation: torrent.552` tags are at exactly those lines (count 12). torrent.558 row 6131 matches its tag. The other torrent.* rows were re-pointed by the same shift (e.g. torrent.202 3290, torrent.350 5304); not individually re-checked.
- **Restore (45ca415)**: DEVIATIONS.md:605 `DEV session_id.005 ...` and :636 `DEV webseed.003 ...` are byte-identical to the pre-2bd765e file (`git show 2bd765e^:DEVIATIONS.md`). The WITHDRAWN rows at :613 (session_id.005) and :649 (webseed.003) are unchanged and stand. 45ca415 touches only DEVIATIONS.md (+2).

## Findings

- F1 (cosmetic) — DEVIATIONS.md:605 and :636 — the restored active rows still point to code that no longer carries a tag (the WITHDRAWN rows say so). Both are the two devcheck MISMATCH rows VR5c-2 noted. RF5c-4-applied.md (`checked 303, bad 11, 0 mismatches`) was written before the restore, so its DEV-locator line is stale: at HEAD the expected count is bad 13 (11 NOFILE + 2 MISMATCH). Fix in a later sweep: delete the superseded active rows or teach devcheck to honour the later WITHDRAWN row. Not a 5c blocker.
- F2 (cosmetic) — RF5c-4-applied.md, "Housekeeping" and "DEV locators" — the report's judgement (delete rather than re-point) is superseded by 45ca415 (restore). The report should carry a note; the restore commit message gives the reason. Not a code issue.

## Evidence

- `ci-logs/ci-run-p2w5-RF5c-4.log` last non-empty line: `CI PASSED`; `TOTAL unsafe=3034 SAFETY=3024`.
- cargo test `test result` lines: 47 lines, summed passed=571, failed=0, ignored=9 (matches the commit subject 571/0/9).
- `target/host/debug/line-check --upstream upstream crates/libtransmission/src/torrent.rs`: `OK crates/libtransmission/src/torrent.rs (2 sections, 4171 lines)`.
- devcheck.py was not re-run: it is not in the repo, and a filesystem search for it was stopped (slow). DEV-row checks above are by grep and diff, not devcheck.
