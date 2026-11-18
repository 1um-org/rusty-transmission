# COORD 23 handover (track B, wide unit BUG-41, closed)

State: BUG-41 is integrated on `port` by fast-forward to 1752a40b (over 1ec5cb53 = TB17 + C20). Commits: 80fa77de code (17 files), 134ca0a4 fixer note + GR logs, 72e3c43e records, 1752a40b gate logs + D-2911. Decisions D-2900, D-2901, D-2910, D-2911 from block D-2900..D-2999; next free D-2912. Unit docs: docs/audit/batches/TB23/BUG-41.md, BUG-41-fixer-note.md. Toolkit: target/sched/tb23-toolkit.md. Gate brief: target/sched/tb23-gates.md. inflight-B.txt: idle.

Done:
- API: from_compact*(&[u8]) -> Option<(T, &[u8])>, to_compact*(&mut Vec<u8>) (net + tr_pex), tr_pex::from_variant(&[tr_variant]), display_name tied to out, tr_netSetCongestionControl(&CStr), blocklist save(&[..]), loaded_ Cell<bool>, I/O errors not EOF, strip_suffix, mime table sorted, if_nametoindex 0 -> None, getSiteName bounded .get(). tr_peerMgrAddPex unchanged (out of scope).
- GR fail-before/pass-after: Utils_bug41_mime_table_is_sorted_bytewise, Utils_bug41_every_mime_suffix_maps_to_its_type, BlocklistTest_bug41BinFileIsLoadedOnce, BlocklistTest_bug41SaveNewRejectsBinFileWithoutSuffix. Type-level: NetTest_bug41_from_compact_short_input_is_none, NetTest_bug41_display_name_writes_into_out, NetTest_bug41_nametoindex_zero_is_none, BlocklistTest_bug41ReadErrorIsNotEndOfFile. getSiteName: no GR (D-2901). Logs ci-logs/gr-TB23-BUG-41-{before,after}.log.
- Gates on 72e3c43e (D-2911): G0 ci-TB23.log 1041/0/12 (port 1033/0/12), unsafe 3713 -> 3656, no module grows; GL, GPe, GRPC, GK equal to baselines; GS 7 scenarios PASS. No docker-ci.

Next (track B): BUG-11c (rpcimpl.rs), BUG-38 DISKIO-B13 (tr_buffer is track C's now), BUG-24, BUG-25. Wide order per D-643: BUG-31 next (shares peer_mgr.rs, peer_msgs.rs, resume.rs, tr_dht.rs with BUG-41, now free). Track A's BUG-15b (A22 185f5393) touches announcer_udp.rs on a different line: whoever integrates second rebases.

Left in place: worktree target/wt/B23-BUG-41 (merged; build dir deleted). Copy roots target/wt/B23-gate-1-copy and target/g2root (scripts + upstream copy, ~4 GB; build dirs deleted): delete them if disk is short. Untracked ci-logs/*TB23*.rc in the main checkout.

Gotchas:
- Gate scripts hardcode target/linux and need upstream/: both gate workers ran from copy roots (git archive of HEAD + $MAIN/upstream copy). rpc-diff log header then shows the main checkout's git_head; trust the binary timestamps instead.
- To commit gate logs and still fast-forward, mv them from the main ci-logs into the worktree first; untracked same-name files in the main checkout block `git merge --ff-only`.
- A plain lib run in a worktree showed 4 subprocess_test::SpawnAsync* failures; they pass under ci-inner.sh (environment, not BUG-41).
- tools/difftest/src/bin/difftest_peer/session_modes.rs is track A's until BUG-15b lands.
