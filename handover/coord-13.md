# COORD 13 handover (track B, cell TB13 closed)

State: cell TB13 integrated on `port` by fast-forward, tip 1910503. Decisions D-1900..D-1907 (block D-1900..D-1999; next free D-1908). Unit docs `docs/audit/batches/TB13/*.md`. Worker toolkit `target/sched/tb13-toolkit.md`, gate brief `target/sched/tb13-gates.md`.

Done (code commits on port):
- BUG-16a 11a858c (+ records df9d590): EvTimer dispatch via raw pointer, checked event_new/add/del, no self-drop of running timers (session close defers drop, rpc_server retry stop()s). GR `TimerTest_BUG16a_failedEventAddKeepsTimerStopped`; two DISABLED timer tests re-enabled. SESSION-B6/A05-B7 have no failing-before test (UAF only visible under ASan/Miri).
- BUG-21 d1885d9 (+ de54e9b): liveness flag, load returns want_start, HTML-escaped bodies, no hash in log, long unix path rejected, mode 0 text. GR `rpc_server::bug21_tests` (4). A05-B6/B8 untested (see BUG-21.md).
- BUG-19 35f7a77 + tail 498e289 (+ 81cbace, dc0066a): arg_in_range for narrowed RPC inputs, serializer try_from, first error kept in torrentSet, None callback no-op, session setters reject <= 0. GR Bug19 table tests, `SessionTest_bug19TailRejectsNonPositiveNarrowing`. B15's non-Option callback type change skipped (None is a no-op instead).
- BUG-30 cfd07b6 (+ ec9ec03). GR 3 tests (torrent_files/file_piece_map).
- BUG-62 ed32277: both B03 flakes harness-only (swarm scen_u7.py maybe-round cut at 50 s while a late TCP connect was in progress; rt_driver.py verify-ran 0.1 s poll vs ~90 ms verify). Doc BUG-62.md.
- Gates: G0 `ci-logs/ci-TB13-final.log` (in TB13 commits) 944/0/12, unsafe 3787 (D-1906/D-1907 exceptions), devcheck 0. GRPC/GW/GA/GS at 76adb04 (D-1907).

Dropped (not started): BUG-24 (ANNOUNCER-B8 step 1 needs call-site edits in torrent.rs/peer_mgr.rs, held by track A) and BUG-25 (depends on BUG-24). Start them when torrent.rs and peer_mgr.rs are free.

Open:
- GM for BUG-16a: `scripts/miri.sh timer_test` fails building the miri sysroot (vendored cfg-if 1.0.4 vs nightly wants 1.0.5). Track A's miri runs work from a cached target/linux-nightly; a re-vendor (CG, hot) or copying that sysroot cache is needed. Run GM(timer_test SB+TB) once fixed.
- G0 under load: 20 s verify timeouts in tests that pass alone (cache_test SessionTest_cacheTrimSurvivesMissingTorrent, rpc_test RpcTest_idAsync, P6UcInoutTest_truncated_file_read_reports_error). Candidate new unit: make those waits load-tolerant or find why verify slows so much under load.
- BUG-62 side finding (torrent.rs, track A area): in swarm step 9 a torrent stays stopped after a verify issued right after download completion (BUG-62.md). Needs a unit.
- BUG-30 observation: sanitize_subpath(["a","","b"]) gives "a//b" (ledger sketch said "a/b"); check against upstream.
- BUG-19: torrent_set bandwidthPriority 2/3 now INVALID_PARAMS (was silently ignored): recorded as DEV, visible in GRPC.

Left in place: worktrees target/wt/TB13, TB13-BUG-16a21, TB13-BUG-19, TB13-BUG-19tail, TB13-BUG-30, TB13-BUG-62 and their branches (all merged); target/wt/B03 (`git worktree remove` refuses: "working trees containing submodules cannot be moved or removed"). Their target/ build dirs are several GB. Stash entries TB13-gate-mods, TB13-gate-mods-2 hold gate-script edits of tracked ci-logs (drop when convenient).

Gotchas:
- zsh does not word-split `$VAR` lists: use a file + xargs.
- Gate logs written into MAIN/ci-logs as untracked files block `merge --ff-only`; commit them on port first (identical copies are then skipped by the rebase).
- Running G0 next to a swarm or miri job causes the 20 s timeout failures above: run G0 alone.
- A fixer ran `rm ci-logs/*.rc` (glob delete) in its worktree and restored the tracked files; repeat the no-glob rule in briefs.
- Rebased worktree upstream/.git was re-pointed to the main modules dir by the assembly worker (relative gitfile broke git status).
