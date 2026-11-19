# COORD 56 handover (track A, cell A56, D-6200..D-6299), 2026-11-18

## State
- Cell A56 INTEGRATED: `port` fast-forwarded b437c48b -> e531ab98 (13 commits), gate logs + D-6290 in 820a8f13, this handover after. Records D-6200, D-6210, D-6220, D-6230, D-6240, D-6290. Next free D-6291.
- Gates (D-6290): on d574f2e1 (port ae1ce980) G0 ci-A56.log 1305/0/12 summed (B54r 1285), unsafe 3144 -> 3076; GL = B54; GP = port base (difftest-parsers-A56-base.log); GK 57/41 = C55; GRPC 2944/2690/254/29 = B54; GS 15/15. After rebase on C55 (D-642): G0 ci-A56r.log 1305/0/12 (C55r 1285), unsafe 3023 -> 2955, MISSING 0, devcheck 0; GK disk-compat-A56r.log 57/41. No docker-ci.
- Cleanup: worktrees A56-UNS11, A56-RW27, A56-FIX, A56 and their build dirs removed; copy roots deleted by the gate workers; no swa containers or volumes. Branches deleted (content on port, rebased ids differ): A56 e531ab98, A56-FIX fc71d2dc, A56-RW27 2fa1d8bb, A56-UNS11 c3d94d1f. Free disk 120 GiB at start, 110 GiB after. inflight-A.txt cleared. Briefs kept: target/sched/a56-toolkit.md, a56-gates.md.

## Done (notes docs/audit/batches/A56/*.md)
- UNS-11 (D-6200): unit files 62 -> 18 unsafe (resume 7->2, torrent_files 2->0, magnet_metainfo 7->4, tests mostly 0); golden tests (base32 vs hex, magnet round trip, toupper 256 bytes, move).
- RW-16 (D-6210): resume.rs rewritten (1998 -> ~737 lines; Loader::field, FileListAlignment, shared per-file prelude), `//@ rewritten-from:`, last-1to1 9f9a6ba0 (pre-rebase id); 11 rw16* golden tests pin save bytes and load edge cases; .resume bytes unchanged (GK).
- RW-27 (D-6220): torrent.rs 226 -> 197 (G0 count): set_queue_position &mut self, set_metainfo in steps + set_metainfo_raw, init split in 4 ordered steps, verify_done_callback_ take/restore, segmented raw receivers; 8 golden tests tests/rw27_regress.rs.
- RW-23 flake (D-6230): cause was the test helper `rw23_free_port` handing out the same ephemeral port twice (bind-and-drop); test-only fix, 50/50 runs.
- UNS-01 rest (D-6240): shim/global.rs removed with its Rc test (planned).

## Next / rest
- RW-27 rest: raw-receiver fns stop_if_seed_limit_reached, start_in_session_thread, stop_now, rename_path_in_session_thread keep a raw `this` (announcer/session callbacks re-enter) -> RW-19/RW-20. BUG-11c rest: set_metainfo(&mut self) still drains under the caller's `&mut` (torrent_magnet callers reached via peer_msgs `&mut *(*this).tor_`) and the wishlist-mediator `*mut tr_torrent` (peer_mgr.rs) -> RW-15 / RW-19.
- RW-16 rest: `load(&mut tr_torrent)` call shape not adopted (setters on ResumeHelper); 2 unsafe left in resume.rs (tr_peerMgrAddPex, session resumeDir) -> peer_mgr/session units. Legacy per-file time_checked lists and mtimes realignment have no golden test (equivalence by review).
- UNS-11 rest: magnet_metainfo tr_urlPercentEncode x3 + scheme (web_utils), torrent_magnet 5 (variant/session/peer_msgs), torrent_magnet_test run_in_session_thread sites.
- GP baseline: committed difftest-parsers-p6-VR.log is stale (base differs: benc 178, json 27, metainfo 170, magnet 13); use difftest-parsers-A56-base.log / C55's GP base log as the new baseline.
- schedule-3 rows of these units not edited (docs COORD).

## Gotchas
- Separate worktrees per unit with disjoint file lists cherry-picked cleanly; only DECISIONS.md and resume.rs (C55's two statements) conflicted.
- Reviewers caught weakened assertions (dropped non-null checks) and a lost DEV tag: keep asking reviewers for "assertions identical".
- GS under a 540 s alarm runs in segments; GK in a fresh copy root needs BUILD=1.
