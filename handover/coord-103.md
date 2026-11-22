# COORD 103 handover (track B, cell B103), 2026-11-22

Ended by the harness while holding for the OWNER's base commit. Nothing running; no heavy slot of track B held (heavyB4, heavyB5 released; target/heavyB.lock is an old stale lock, not ours).

## Done
- Job 1 (B101 finding): rw31d_access a48 "expected one response, got 0" = class (a), test-helper defect, home HK-35 (D-10900). Evidence branch B103-rep 57176633 ci-logs/repeat-B103/h1: e1 container has only lo ::1, getaddrinfo("::", AI_ADDRCONFIG) = EAI_ADDRFAMILY; e2 a48 alone skips silently 5/5; e3 port-steal stress 90/100 failures (accepted-closed 46+44 = failures), control 0/100. Repeat counts: 9cfddafc par 300/0, ser 300/0 (B103-rep 1b00757c); port 34b6d4e3 par 300/0, ser 207/0 CUT by usage limit (B103-repP 932ecd28, CUT.md).
- Job 2: B101 LANDED, port 6c9357fc (code = 9cfddafc; fmt/devcheck/count-unsafe 0, 1970). GB on ea48bceb clean (D-10901; GB-diff-conditions.md f1dac3bf).
- HK-35 part 2 (B103-v6 7cf6d1c5): IPv6 container, a48 and w18 pass on old 94740e65 and new 9cfddafc; no difference. HK-40 (record only): IPv6 slowness = session-close wait for the global-IP query (ip_cache.rs:684, session.rs:6377, web.rs:785-792/:293; upstream same), evidence B103-v6 ffe24e3b; tests make the outbound ip4/ip6.transmissionbt.com lookup on a network that allows it: for the user's final report.

## Cell B103 (RS-17, HK-35, HK-36, HK-37, HK-40) — ready, NOT gated
- Branch B103-int, head = this handover commit on 2c542b11, base 15212a09 (C100-R gated head). OWNER: do NOT gate on 15212a09; wait for C100's final head (HK-38, HK-41, HK-42, timing fixes in rw31f_* tests, tr_udp/tr_lpd test modules, dht_test/announcer_udp_test cfg(miri), ev_loop.rs cfg(test) counter, Miri allow list M-02 row narrowed -> meets HK-37's scripts/miri.sh edits at the rebase). Rebase with `git rebase --onto <C100 final> 15212a09`; their assertions win.
- Reviews: RS-17 design (3a751201) + review applied; code review 103-V2 ACCEPT (fixes 9a734919, d855d8a2, 319f530f); HK-35 103-V3 ACCEPT WITH CHANGES (note evidence 9fe2fd69; IPv6 run d29183c2: a48/w18 20/20 with and without stress, no skip line).
- HK-35 evidence: a48 90/100 -> 0/100; w19 19/20 -> 0/20 (free_port held, dcc5bc9d); whole rw31d_ under stress 5/5 -> 0/5.
- Unit runs (103-T1): touched groups 466 ok base = new; ASan bug40, move, resume, rename, blocklist, bug88, bug91, rw19c, buffer_test, rw31d_access clean. "a91_r3" was a wrong group name passed by T1 (real group a91_r3_bandwidth_share runs in G0; the gate's full ASan covers it).
- Pre-checks on 2c542b11: fmt 0, devcheck 0, count-unsafe 0; unsafe 2128 = production 1220 (= base) + tests 908 (base 922, -14).
- Records: D-10902..D-10906, PLAN-units-hk.md HK-35/36/37/40, RS-17 status (P5 skipped, OWNER accepted).
- Gate to run (tell OWNER before): fmt, devcheck, count-unsafe, G0 with test-names, full ASan (harness-class groups clean), Miri with the fixed mark (expect formerly hidden leaks to show: findings to OWNER), hang loops 60+30, HK-36 real build under a private name with product image ids before/after.

## For the user's list (slips)
- GDC try1 of 101-GB/103-GB2 retagged rusty-transmission/transmission:arm64 and :latest c8f2e1cecb77 -> d560810d7af5 (code ea48bceb); wrong brief line: target/sched/b101-gate-brief.md GDC command gave IMAGE_REPO without IMAGE (fixed by HK-36). OWNER: tags stay; final step rebuilds.
- GDC of 101-GB ran without gdc.lock (F2); two agents in one worktree.
- Landing worker wrote /tmp/rb.out (left). Main checkout `git status` fails "bad object HEAD" in upstream submodule.
- 103-V7 ran a failed `rmdir` on a non-empty log dir (harmless).

## Unhomed (OWNER)
- rw18_regress harness-test:14 leak; peer_io / rw31c_peer_io 136 leaks.

## Cleanup still owed (after B103 lands)
Worktrees: target/wt/B103-17, B103-17-P1..P4, B103-hk35, B103-hk36, B103-hk37, B103-rep, B103-repP, B103-v6new, B103-land, B103-int, plus B101 leftovers B101, B101-b96, B101-D, B101-g1, B101-g3, B101-gate, B101-gate2, B101-gate3. Branches: B103-*, B101, B101-b96 5678b2e5, B101-D 25cb1c13, B101-g1 fad67791, B101-g3 1db6ce48, B101-r3 9984b288, B101g 0a81389c, B101g2 32648f94, B101g3 13efbdd1 (all B101 ones are on port via 6c9357fc's rebase content). Disk 85 GiB free at writing.
