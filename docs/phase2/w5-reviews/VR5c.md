# VR5c: verification of RF5c-1 (517f3f1) and RF5c-2 (d4dec27) against D-111 and R5c-1..R5c-7 (incl. 1b, 2b, 6b)

Role R (verification). Partial pass: the code and DEV checks below were run; the full CI, cargo test and pass-compare runs were NOT executed in this pass (see Evidence). No file edited except this report. No sub-agent, no background process.

## Verdicts

| File | Verdict | Blocking | Other |
|---|---|---|---|
| crates/libtransmission/src/torrent.rs | SIGN-OFF for the D-111(a) sites checked; partial (spot-check, not a full line review) | 0 | 1 COORD (V-C1) |
| crates/libtransmission/src/tests/torrent_queue_test.rs | NOT CHECKED in this pass | - | - |
| crates/libtransmission/parts/torrents_test.cc.01.rs.part | SIGN-OFF (SAFETY notes read, 12/12) | 0 | 0 |
| crates/libtransmission/src/stubs/session.rs | NOT CHECKED in detail (count only) | - | 1 COORD (V-C3) |
| DEVIATIONS.md (torrent.*, resume, session rows) | SIGN-OFF (devcheck: 0 mismatches in torrent/resume/session) | 0 | peer_mgr locators (V-F1) |
| crates/libtransmission/src/peer_mgr.rs | REJECT (cosmetic, locator drift introduced by 5c) | 0 | V-F1 |

## Findings

- V-F1 — crates/libtransmission/src/peer_mgr.rs:5608 (5c change, commit d4dec27: one line added for the torrent.557 tag) — DEV locator rule (tags, §8) — the +1 line shifted the tags of peer_mgr.400 (now 6157), .604 (now 3788 area / 5965, 6109), .605 (6239), .650 (5802), .651 (6222), .404 (6727): DEVIATIONS.md rows still give 6156, 6726, 5964, 6238, 5801, 6221. RF5c-2 checked only torrent/resume/session. Severity: cosmetic (locators only). Fix: re-point these rows from a tag scan of peer_mgr.rs.
- V-C1 — crates/libtransmission/src/torrent.rs:3344, 3376, 3403, 3441, 3468, 3523, 3550, 6412, 6518, 6541 (`let tor = unsafe { &mut *tor };` in the C-API free functions tr_torrentSetSpeedLimit_KBps, tr_torrentUseSpeedLimit, tr_torrentSetFileDLs and similar) — D-111(a) — these `&mut tr_torrent` are NOT in the D-111(a) listed sites; each calls a member and is correct only if that member does not re-enter the torrent. Not verified member by member in this pass. Severity: COORD (add to the Phase 4 Miri review or check each member's callee list).
- V-C2 — D-111(a) sites read and found in the raw form: set_sequential_download, set_files_wanted__2, set_metainfo (got_metainfo_), recheck_completeness (done_), set_file_priorities (priority_changed_), on_tracker_response (swarm_is_all_upload_only_), on_piece_completed, on_piece_failed, start_in_session_thread, stop_now, on_verify_done (torrent.558 take/restore at 6119-6135, DEV row present), VerifyMediator::on_piece_checked (6006-6011, raw place expressions, SAFETY present), announcer callback (4843-4850, raw pointer derived once, torrent.556). No finding.
- V-C3 — crates/libtransmission/src/stubs/session.rs — count-stubs gives 197 items (VR5b recorded 166). The +31 is not explained by the reports read in this pass. Severity: COORD (confirm that the 5c session stubs are the intended ones).

## Status of the RF items (checked by code reading or grep)

- D-111(a): listed sites raw, as above. No new `&mut tr_torrent` across a re-entrant call found in the listed sites.
- D-111(b): NUL-terminated copies error_c_, file_subpath_c_, comment_c_, creator_c_, source_c_ (torrent.352): present in RF5c-1 report; not re-read in this pass.
- D-111(c): seed_ratio_ f32 unchanged (rejected as ruled).
- D-111(e): write_volatile on the three stores (torrent.554): RF5c-1 report only, not re-read.
- D-111(f): torrent.357 on all 29 value sites (RF5c-1 report says so); not counted in this pass.
- D-111(g): torrents_test part SAFETY: 12 unsafe lines, 12 SAFETY lines (grep), each note read (`// SAFETY:` above each unsafe block). Notes state the fixture-lifetime or queue-walk invariant. OK.
- D-111(h): host rustfmt not a finding (no change).

## Evidence (this pass)

- devcheck (`python3 -I .../tools/devcheck.py . torrent resume session`): checked 116, bad 2 (session_id.005 at session_id.rs 288 and torrents.001 NOFILE stubs/torrents.rs): both pre-existing, not in 5c. torrent.* 0 mismatches.
- devcheck peer_mgr: 17 bad across peer_mgr (see V-F1 for the 5c-caused subset).
- scripts/count-unsafe.sh: TOTAL unsafe=3034 SAFETY=3025 (9 gap = multi-unsafe lines); no MISSING line shown.
- scripts/count-stubs.sh: 2 stub files (session 197, rpcimpl 1), total 198 items. Matches the expected 2 files; the session count is V-C3.
- line-check torrent.rs: `OK crates/libtransmission/src/torrent.rs (2 sections, 4171 lines)`.
- NOT RUN in this pass: full CI `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (ci-logs/ci-run-p2w5-5c-final.log), cargo test totals (ci-logs/cargo-test-p2w5-5c-final.log), pass-compare (ci-logs/pass-compare-p2w5-5c-final.log). Reason: the run exceeds the foreground tool limit (10 min) and background jobs are not allowed for this task. These three logs must be produced by a run that can wait for the 3000 s timeout; the RF5c-2 report's CI PASSED claim (ci-logs/ci-run-p2w5-RF5c-2.log) is not re-verified here.

## Commit

This report is committed as a pathspec commit (docs/phase2/w5-reviews/VR5c.md only).
