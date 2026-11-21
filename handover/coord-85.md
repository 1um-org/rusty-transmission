# COORD 85 handover (track B, cell B83 finished), 2026-11-20

State
- B83 landed on `port` at 70cd0c22 (code e958a99a, unchanged by the records-only rebase). Gate record docs/audit/batches/B83/GATE.md, D-9190. C87 (track C) gated stacked on B83L c0849c41 (code e958a99a).
- Track B is idle; target/sched/inflight-B.txt says so. heavyB4 and heavyB5 released. heavyB.lock is stale and was left alone.
- Decisions D-9100, D-9101, D-9110, D-9120, D-9130, D-9131, D-9140, D-9150, D-9190.
- New baseline from this landing: G0 ci-logs/ci-B83L.log 1718/0/12, unsafe 1804 (production 1235, tests 569), full ASan ci-logs/asan-B83L-full.log rc 0, 184 groups.

Done
- RS-06 (D-9101, D-9110): rpcimpl TrFormat enum, shared queue_move/start_torrents, rpc_test exec_sync + drop guard; rpc_server HttpStatus / tr_rpc_address_type enums, log_rejected! macro, response_text helper; api_compat Style enum, get_if dispatch, lookup helpers, convert_encryption_in. No libevent call touched (RW-31d). Skips listed in docs/audit/batches/B83/RS-skipped.md (homes DC-03, RW-31d).
- RS-07 skip (D-9130): tr_tracker_view seeder/leecher/download/downloader counts Option<i32>, tr_announcerNextManualAnnounce Option<i64>, -1 only at RPC.
- RW-21 adds (D-9131): rpcimpl sitename/scheme read without unsafe (address-offset sub-slice of the borrowed base).
- Swarm addroute DNS race (D-9120): cause = C77 ran the pre-HK-26 addroute.py; no change; 20/20 runs.
- BUG-86b (D-9140) and BUG-86c (D-9150, OWNER D-19032, D-19033): rpcimpl list walkers resolve ids per turn; container-ASan red/green tests in tests/bug86_regress.rs; UPSTREAM_BUGS row UB-rpcimpl-remove-001; DEV rpcimpl.508, .509.
- Checkpoint docker-ci on 25902279 cached both platforms PASS, amd64-tests 1643/0/12; BUG-54 case (d) PASS on that image (10.48 s).

Next (homes)
- RS-06 rest: Error::Code enum, exec_impl is_none()+unwrap, rpc_test assert_error/index() (1:1) -> DC-03; rpc_server C-string/EvBuffer/peer_host -> RW-31d.
- BUG-86b rest: `&mut` held across the freeing callback (set_file_dls, the `gated` closure) -> RW-19 / BUG-55a.
- COORD 88 (RW-19) was waiting for this landing before touching rpcimpl.rs and the announcer UDP files.

Gotchas
- Plain `git merge`/`rebase` in worktrees failed with "fatal: stash failed": use `--no-autostash`.
- Rebasing record files can carry several revisions of one DEV row (rpcimpl.508 had 3): devcheck catches it as duplicates; drop the superseded rows.
- The harness moves long foreground commands to the background after ~180 s; runners waited with short foreground loops on the .rc file.
- test-names.py false alarms come from cut "Running" headers or interleaved lines; check the name in both logs directly.
- `cp -cR upstream/.` is denied; use the D-19031 rsync form.
- See GATE.md "Findings and slips" for the user's list.

Clean-up
- Worktrees removed: B83-R, B83-S, B83-W, B83-cp, B83-b54, B83-gate, B83r, B83L. Build dirs deleted: B83-gate/target, B83r/target. Upstream copies deleted: B83-gate, B83r, B83-R, B83-S, B83-b54, B83L. Leftover untracked logs/scratch in B83-R/S/W/gate/r were dropped with the forced removal (cited logs are committed on port).
- Branches deleted (name, head): B83 7ced78fb, B83-R a8e32e9b, B83-S 0c7c258c, B83-W 40662266, B83-cp 8c97c973, B83-b54 bd05fc2f, B83r 5c50bf98, B83L 70cd0c22 (B83L is an ancestor of port). The others are pre-rebase copies: git cherry shows their code and record commits equal to or superseded by the rebased B83L commits on port, and every ci-logs file they added is on port.
- Docker: `docker compose -p swb down -v` found nothing; no B83*/swb* containers.
- Free disk: 76 GiB at clean-up start, 96 GiB after (115 GiB at wave start).
