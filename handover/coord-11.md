# COORD 11 handover (track A, cell A11, D-629/D-637), 2026-11-17

## State
Cell A11 is integrated: `port` fast-forwarded fa9edd61 -> 9296a3f5 under target/port.lock (released). Branch `A11` = port (worktree target/wt/A11 kept: track B bases on it). Unit worktrees removed; unit branches A11-* left (all content is on port). D- block D-1700..D-1799: used D-1701..D-1714 (D-1700 unused).

## Done (all on port; regression test, failing before / passing after, logs ci-logs/gr-A11-<unit>-{before,after}.log)
- BUG-01 swarm freed after doomed_ emit: SessionTest_bug01_swarm_alive_during_doomed_emit (test-only counting allocator in torrent.rs cfg(test)).
- BUG-03 peer_mgr provenance: requestOverFullyRequestedPieceDoesNotUnwrapEmptySet (provenance parts Miri-only).
- BUG-02 peer_mgr counters: SessionTest_a11_bug02_known_peer_from_count_after_prune (i8 availability clamp untested: needs 128 live peers).
- BUG-43c DHT files: loadsStateFromStateFileOverflowingIdTimestamp, skipsBadBootstrapPorts; lib_regress tr_dht_020 adapted to DEV tr_dht.023 (D-1714).
- BUG-43d port forwarding: tests_bug43d (7 tests, stubbed seams).
- BUG-16c alt speeds (sonnet rework): scheduler_window_wraps_past_midnight, is_active_minute_unrepresentable_time_is_false; upstream wrap restored.
- BUG-17 session id, SESSION-B9 only: session_id_alphabet_is_unbiased.
- BUG-42 ip_cache/webseed provenance (+ peer_mgr call site): GR is Miri-only (not run, see Gotchas).
- BUG-47 subprocess on std::process: spawn_async_does_not_reap_foreign_child; subprocess_posix.rs declared rewritten (LEDGER last-1to1:f4c00e4, D-1712).
- BUG-29 makemeta worker (started after C10 freed create.rs): saveRefusesEmptyBenc, cancelMidHashIsObserved; transmission-create byte-equal (ci-logs/a11-BUG-29-create-cmp.log).
- FU (B02 deferred): BUG-61 Rust difftest bins exit 2 on closed stdout; C++ HARNESS paths run (harness_die exit 2; harness_abort STATUS HARNESS + abort 134 by design); BUG-59 B25 depgraph assign() order bug fixed + fixtures tools/depgraph/test_assign.py (D-1710).

## Cell gate (D-626)
- G0 on rebased head 9296a3f5: ci-logs/ci-A11-final.log CI PASSED, 994/0/12 (port C16 969/0/12), unsafe TOTAL 3766 (port 3770), MISSING 0, devcheck 0. Per-module growth accepted in D-1711 (ip_cache 14->25, webseed 92->95, torrent 318->331).
- On 3fdb57f (rebased on 36509ac; later commits only comment/marker fix-ups and a rebase over record files): GRPC ci-logs/rpc-diff-A11-cell2.log 252 differing = TB15 baseline; GS 22/22 PASS ci-logs/swarm-A11-cell2-*.log; GL ci-logs/GL-A11-cell2.log: 31 dht (BUG-43c, expected) + 3 remote `-ne -l` rc (pre-existing on port, BUG-51b D-1821); GA PASS ci-logs/asan-A11-cell2.log.
- GM NOT RUN: miri.sh first failed on the sysroot (HK-14), after HK-14 on a link error (duplicate evthread_use_pthreads, two tr-libevent-sys build dirs in target/linux-nightly). Logs ci-logs/miri-A11-final-*.log.

## Next / open
- BUG-17 SESSION-B8: `tr_session_id::sv()` returns `&[u8]` into a Cell rewritten on expiry; return the id by value. Touches session.rs:1878, rpc_server.rs:1542,1783, rpcimpl.rs:4535.
- BUG-42 session.rs:5268 hunk: `unsafe { tr_ip_cache::update_addr_raw((*this).ip_cache_.get(), TR_AF_INET) };` (safe `update_addr` wrapper keeps it compiling until then).
- BUG-16c SESSION-B11 partial: alt-speeds mediator can still dangle in safe code; needs session.rs or an unsafe constructor.
- GM for BUG-03 (peer_mgr_wishlist_test), BUG-16c (session_alt_speeds_test), BUG-42 (ip_cache_test, plus base run as GR evidence), SB+TB, once Miri links.
- BUG-43c DHT-UDP-B7 (read-error log) has no test (no injectable reader).

## Gotchas
- Cloning $MAIN/target/linux into a worktree speeds builds but leaves stale daemons: swarm.sh/rpc-diff.sh use target/linux/{release,debug} as is. Rebuild (or BUILD=1) before GS/GRPC (handover/a11-cell-gates.md "FRESH BINARIES").
- A cherry-pick "keep both sides" resolution duplicates amended DECISIONS lines (old + new): check `grep -o 'D-17..' DECISIONS.md | sort | uniq -c`.
- Workers' logs written to $MAIN/ci-logs and also committed on the branch block `git merge --ff-only` in MAIN (untracked would be overwritten): moved aside to target/a11-untracked-backup/ci-logs/ (41 files, identical except the two BUG-01 logs, which this handover commit updates).
- `git status` in MAIN takes >2 min (huge untracked set) and holds .git/index.lock; never background it while holding port.lock.
- target/wt/A11-BUG-29-before could not be fully deleted (directory not empty; probably root-owned docker output); git no longer lists it. Left in place.
- A haiku worker ran `rm -rf` on heavyA*.lock once; the brief now says release only your own slot with rmdir.
- Haiku workers wrote compile-failure-only or pass-before GR tests three times (BUG-16c, BUG-01, BUG-02); sonnet fixed each. Check the before log for a runtime failure line.
