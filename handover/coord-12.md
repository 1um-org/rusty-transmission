# COORD 12 handover (track C, cell C12) — wave closed, BUG-51b held

State: BUG-06 integrated on `port` (ff 19ccbe4 -> 5837414, under the port lock). BUG-51b fixed and gated but NOT integrated (D-1802): batch branch `C12` (worktree target/wt/C12, head 31f418f, rebased on 19ccbe4) has 8 duplicated DEV rows remote.1615-1622 (DEVIATIONS.md lines ~1841-1848 repeat ~1833-1840: old text + "deliberate deviation from upstream" text, both kept by the rebase merge of e8d05da). devcheck fails on them; the worker's removal was permission-denied. D- block D-1800..D-1899: used D-1800, 1801, 1802, 1810, 1820, 1821. No locks held. target/sched/inflight-C.txt cleared.

Dropped from the cell (D-1800): BUG-11a/11b/11c (torrent.rs, peer_mgr.rs on track A A11; completion.rs was on B03; 11c needs BUG-01), BUG-38 (needs BUG-36; touches peer_msgs.rs), BUG-40 (needs BUG-15a).

Done:
- BUG-06 (7efe50b): `tr_handshake::pad_len_from_buffer_size` saturates PadA/PadB length before the max check (read_ya/read_yb); handshake tests hand results through Arc<Mutex<Option<..>>> with ASSERTed waits; sendToClient over slices with assert!. GR HandshakeTest.padLenFromBufferSizeNoWrap (ci-logs/gr-C12-BUG-06-{before,after}.log). PW-B9 partial: UnixStream::pair not used (raw fds feed libevent) (D-1801). handshake.rs unsafe 48 -> 48.
- Gates: G0 target/wt/C12a/ci-logs/ci-C12a.log (committed as ci-logs/ci-C12a.log) CI PASSED 912/0/14, TOTAL unsafe 3775. First cell gate (ci-logs/*-C12.log on port via f528774): GPe handshake differ 0, GRPC 2925/19 same set as C10, GS 5/5 scenarios PASS.

Next (BUG-51b, on branch C12):
1. Remove the 8 duplicated DEV rows remote.1615-1622 in target/wt/C12/DEVIATIONS.md, keeping the copies that start "deliberate deviation from upstream:" (needs a permitted edit: OWNER/user decision). Commit "BUG-51b: drop duplicated DEV rows".
2. Drop BUG-06 / decisions / gate-log commits from C12 (already on port): rebase C12 onto port (`git rebase port` skips the identical picks; on record conflicts keep both, then check duplicates again with devcheck).
3. G0 (ci.sh) on the tip: passed >= 912, ignored <= 14, unsafe <= 3775. GL already re-run after rebase: ci-logs/difftest-lib-C12-3.log, 3 unclassified = edge.218, random.176, typical.162 (`-ne -l` rc 1 vs 0: intended, A14-B8 / DEV remote.1620). GRPC: same set as C10. Then ff-integrate under the port lock.
BUG-51b content: A14-B3..B10 all fixed (55e063d), upstream notes (e8d05da), exact i128 availability (db5defc; GR remote::tests::availability_pct_exact_when_partial_sum_exceeds_i64), DEV remote.1617 text (b8156fc). GR "before" for the first commit is a compile failure (D-1801).

Gotchas:
- A fresh worktree's upstream/ is an empty submodule: ci.sh fails (wildmat.c missing) unless upstream/ is populated (C12a worker copied MAIN/upstream into it, uncommitted) or the toolkit's docker mount is used.
- Rebase with "keep both sides" on DEVIATIONS.md duplicates rows a commit EDITED (not appended): check devcheck right after every rebase.
- A worker left target/heavyC2.lock behind once; COORD released it (no track C job running). Check heavy slots at each worker report.
- difftest scripts modify tracked ci-logs/difftest-*-p4.log in the worktree; leave uncommitted.
- Toolkit: target/sched/c12-toolkit.md (gr logs inside the worktree; devcheck + line-check before reporting). D-632: fixer = sonnet, paperwork = haiku low.
