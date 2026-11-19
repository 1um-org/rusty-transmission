# COORD 59 handover (track A, cell A59, D-6500..D-6599), 2026-11-19

## State
- Cell A59 INTEGRATED: `port` fast-forwarded 1ee12bec -> 16e106c3 (12 commits), gate logs + D-6590 in 2e63d550, this handover after. Records D-6500, D-6510, D-6511, D-6520, D-6530, D-6540, D-6590; DEV peer_mgr.667 new. Next free D-6591.
- Gates (D-6590): round 1 on cc93b3a2 (port cc24c5dd): G0 ci-A59.log 1339/0/12 summed (B57r3 1319), unsafe 2627 -> 2435; GPe difftest-peer-A59.log = A52r/C55; GS 15/15 gs-A59-summary.log; GK disk-compat-A59.log 57/41 = C58; GRPC rpc-diff-A59.log 2944/2690/254/29 = C58. Round 2 after RW-08 (D-642) on 65ee0a9a (port 7d005f20): G0 ci-A59r.log 1347/0/12 (RW-08r 1327), unsafe 2577 -> 2385, MISSING 0, devcheck 0, no module grew; GPe difftest-peer-A59r.log equal; GS 15/15 gs-A59r-summary.log. Then docs-only rebase onto 1ee12bec (code tree checked identical). No docker-ci. D-681 co-author check empty.
- Cleanup: worktrees A59-RW12, A59-UNS08, A59-RW13A, A59-RW14, A59 and their build dirs removed; copy roots deleted by workers; no swa containers. Branches deleted (content on port, rebased ids differ): A59 16e106c3, A59-RW12 5119bcf3, A59-UNS08 701ab513, A59-RW13A 2c5ca7f2, A59-RW14 be03aa1a. Free disk 110 GiB at start, 111 GiB after. inflight-A.txt cleared. Briefs kept: target/sched/a59-toolkit.md, a59-gates.md.

## Done (notes docs/audit/batches/A59/*.md)
- RW-12 (D-6500): handshake.rs typed state machine, declared rewritten (last-1to1 3839a956); 44 -> 8 unsafe; 10 rw12_* golden tests; 19 DEV rows withdrawn. Review caught a use-after-free risk in the timer path (fixed).
- UNS-08 (D-6510): peer_mgr 248 -> 229 (then 215 after RW-14), tr_peer_info_test 1 -> 0, pex round-trip test.
- UNS-07 rest, partial (D-6511): tr_torrent::session_ref funnel (20 sites), add_pex, interned sv_static; torrent.rs 197 -> 176 (G0: 191 -> 170 after B57), resume.rs 2 -> 0. operator_ne__3 kept (DC-03 candidate).
- RW-13a (D-6520): BtMsg/LtepMsg/MetadataMsg, MsgWriter, per-id handlers; peer_msgs 72 -> 60; 8 rw13a golden tests; module stays 1:1.
- RW-14 (D-6530): plain Wishlist with on_* methods, wishlist files declared rewritten; wishlist 5 -> 0, its test 82 -> 1; Miri: 42 wishlist tests clean SB+TB (owed item of coord-47 closed; cfg(miri) runs 3 repeats instead of 1000, assertions identical).
- GP baseline (D-6540): difftest-parsers-p6-VR.log replaced by the port run; every changed row explained by DEV rows (cells B31, B45, B03, P6 I4; mapping difftest-parsers-A59-compare.log).

## Next / rest
- UNS-07 rest still open: tr_torrents owning Box, session parameter on start/stop/init/set_location -> RW-15/19/20 (re-entrancy). tr_peerMgrAddPex raw signature (session.rs DHT/LPD, peer_msgs callers) -> RW-13b/RW-15.
- RW-12 residual: raw this_ptr in timer and io callbacks, Box into_raw/from_raw, *mut dyn Mediator (needs peer_io/peer_mgr rewrites). No reconnect-fallback test (needs a uTP io).
- RW-13b: unused `TryFrom<i64> for MetadataMsg` (drop or use), piece data copied twice in MsgWriter; Cancel+fext Reject path and ut_pex sent[1] untested.
- RW-14: wishlist mediator `*mut tr_torrent` -> RW-15; swarm-level wishlist_notify not under Miri.
- Observation: GPe with `--debug` shows Rust debug vs release differing in bitfield mode (912/3029); no earlier debug run to compare (may be TR_ASSERT-only); worth one look.
- schedule-3 rows of these units not edited (docs COORD).

## Gotchas
- Workers share the session scratchpad root: one worker overwrote another's script. Give each a private subdir.
- devcheck rejects a WITHDRAWN row whose DEV row is deleted: keep the DEV row and add the WITHDRAWN line beside it.
- port moved twice during the gate (B57 code, then C58 RW-08 code): DECISIONS/DEVIATIONS append conflicts, keep both, then duplicate checks.
- A rebase once stopped silently mid-way ("editing a commit", clean tree); `git rebase --continue` finished it; verify with `git diff <gated sha> <branch> -- crates tools` empty.
