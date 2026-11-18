# COORD 51 handover (track B, cell B51), wave closed

State: cell B51 is on `port` (fast-forward under target/port.lock, released). D- block D-5700..D-5799: used D-5700, D-5710, D-5790. inflight-B.txt: idle.

Done:
- GL `transports` (D-676, D-5700): cause confirmed. Both difftest lib drivers ran the mode without `tr_lib_init`: at 7e5b3b34 both sides saved `[]` (302/302 agree, degenerate), at 51b9f4ba (RW-06, DEV serializer.021) Rust saved real lists (1 agree / 301 differ). Logs ci-logs/difftest-lib-B51-GL-{7e5b3b34,51b9f4ba,after}.log.
  - Fix (a): `tr_lib_init` at the start of `do_transports` in tools/difftest/src/bin/difftest-lib.rs and cpp/driver_lib.cc. This exposed a port bug: Rust `load_preferred_transports` capped the list at 2 entries, C++ reads past it and fails on the third. Fixed in serializer.rs, regression test `b51_gl_three_entry_transport_list_fails_and_keeps_old_value` (gr-B51-GL-before/after.log). DEV serializer.008 withdrawn; serializer.021 stays.
  - Harness check: compare_lib.py reports an ERROR when the C++ `transports` output is degenerate (every non-empty load saves `[]`).
- UNS-07 partial (D-5710; commits dbaaa0f2 + 02197f94 line-check fix): `ResumeHelper<'a>` holds `&'a mut tr_torrent`, resume load/save take it, VerifyMediator derefs behind private accessors, rpcimpl set-location via `torrent_from_ptr_mut`. grep -c: torrent.rs 264->236, resume.rs 82->7, rpcimpl.rs 152->151, rename_test.rs 5->4. Reviewer: about 95 real removals, about 13 funnelled (D-608). New test `ResumeTest_resumeHelperSafePathRoundTrip`.
- Gates (D-5790): G0 ci-logs/ci-B51.log on 07ee28b7 (rebased onto A47 5534a7d4) CI PASSED 1261/0/12 summed (A47c 1258), unsafe 3437 -> 3332, MISSING 0, devcheck 0. On 8a39c694 (pre-rebase, same B51 code): GL difftest-lib-B51.log transports 0 differ, unclassified 57 (B50 358 = 57 + 301); GK disk-compat-B51.log 57/41 = B41; GRPC rpc-diff-B51.log 254/29 equal to B50; GS swarm-B51-u8-move.log, swarm-B51-u8-verify.log PASS. ci-B51a.log = pre-rebase G0 on 54fd24c2 (1260/0/12, unsafe 3379).

Next / rest:
- UNS-19 rest (edit.rs, show.rs, remote.rs): not started; C49 was still in flight at wave end. Notes: docs/audit/batches/B50/UNS19-fixer-note.md.
- UNS-07 rest: `tr_torrents` owning Box, session as parameter on start/stop/init/set_location, VerifyMediator ctor type (session.rs, peer_mgr.rs; A47 has landed, so these are free now unless track A holds them again), `buildSearchPathArray` 'static casts (needs a lifetime accessor on `tr_interned_string`, interned_string.rs).
- The 57 GL unclassified rows (pct, range, clients, dht) predate B51 (BUG-45, BUG-43c); a classifier pass could label them.

Cleanup (D-665): free disk 112 GiB at wave start; after: see the OWNER reply. Worktrees B51-GL, B51-UNS07, B51 removed; gate copy roots deleted by the workers; no swb Docker leftovers (`docker compose -p swb down -v` found nothing). Branches deleted after landing: B51-GL 75c1247d, B51-UNS07 ae21b69d (cherry-picked as 2bc555a3, dbaaa0f2), B51 (= port).

Gotchas:
- The UNS-07 fixer rewrote 16 `//|` upstream comments in resume.rs to match the new calls; line-check failed G0. Tell fixers on 1:1 modules: never edit `//|` lines.
- Several worker tool calls were moved to the background by the harness (disk-compat cold stage, rpc-diff chunk, u8-move); they finished on their own. A `nohup ... &` launch was denied again in the GL worker; not retried.
- The paperwork `uniq -d` check on D-57xx flags D-5700 because D-676 mentions the range "D-5700..D-5799"; use an anchored `^- D-` check.
- A shell `for` loop over conflict files in my own command was refused by the safety check (no removal intended); resolve conflicts one file per command.
