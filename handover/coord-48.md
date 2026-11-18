# COORD 48 handover (track B, cell B48), wave closed

State: cell B48 (RW-05, RW-06) is on `port`. I fast-forwarded port from 0e62c82c (C46) to 51b9f4ba, then committed the gate logs, D-5490 and this handover, all under target/port.lock, which is now released. D- block D-5400..D-5499: used D-5400, D-5410 and D-5490; DEV serializer.021 is new. inflight-B.txt: idle.

Done:
- RW-05 (D-5400; fd86d710, then the review follow-up ecf9e600): the variant.rs API layer is rewritten.
  - `enum Val` has named variants, and `From<T>` replaces `tr_variant__Val`, which stays as a blanket compat trait over `Into<Val>`.
  - There is now one accessor, one holds and one find.
  - New Option forms: `tr_variantDictGet` (a shared borrow) and `Map::get`.
  - `get_if__3/__4` and the `AltAt` table are removed.
  - `//|` and `//@ upstream:` are kept (not a wholesale rewrite), unsafe stays at 1, and 4 rw05_golden tests were added.
- RW-06 (D-5410; 06beaf6e, then the follow-up 4f6902c9): serializer.rs is rewritten wholesale (`//@ rewritten-from:`, last-1to1 7e1271f2), going from 1965 to 570 lines.
  - It has a `Convert` trait, one `table_lookup` and one recursive `fields_tuple!` macro.
  - Unsafe stays at 0, and 7 rw06_golden tests were added.
  - Behaviour change, DEV serializer.021: built-in converters are now static, so they also work before `tr_lib_init`, and a custom `add` on a built-in type takes precedence over the built-in. This is not reachable in production.
- Records: 401d8edc (D-5400/D-5410, LEDGER, DEV line numbers) and 51b9f4ba (the serializer.021 anchor).
- Gates (D-5490):
  - Round 1, on base 7e1271f2: G0 1226/0/12 with unsafe 3220. GP had 0 differences, GRPC was equal to B45, and GS tracker-smoke and rs-to-ref passed.
  - Round 2, after rebasing over C46: G0 ci-B48b.log 1250/0/12 with unsafe 3504. GRPC rpc-diff-B48b.log was equal, and GS tracker-smoke passed.

Next / deferred (compat wrappers kept for callers in files held by A47/C46 during this wave; details in docs/audit/batches/B48/RW05-fixer-note.md and RW06-fixer-note.md):
- variant.rs still has these old forms:
  - `get_if`, `get_if__2` and `find__2`, used in session.rs, resume.rs, rpcimpl.rs, peer_mgr.rs, daemon.rs, rpc_test.rs and quark_test.rs.
  - The Map `begin`/`begin__2`/`cbegin`/`end`/`end__2`/`cend` forwarders.
  - The `*const c_char` assignment, the only unsafe left in the file.
  - The out-param `tr_variantDictFind*` and `GetRaw__2` forms, used by peer_msgs.rs, tr_dht.rs, edit.rs and show.rs.
  - The `tr_variant__Val` impls in resume.rs, rpcimpl.rs and api_compat.rs.
  - A later unit (or the DC sweep) can migrate those callers to `Map::get`/`tr_variantDictGet`/`as_*` and drop the wrappers.
- serializer.rs still has an empty `Converters::ensure_default_converters` (its caller is utils.rs:1869) and `From<tr_preferred_transport> for Val` (used by settings_test.rs).
- handover/schedule-3.md is not updated: RW-05 and RW-06 are now done, and RW-16 follows after UNS-11.

Cleanup (D-665): free disk was 68 GiB at wave start and 62 GiB during the wave; "after" is given in my reply. Removed: worktree target/wt/B48, the copy root target/b48-gate-copy (removed by the gate worker), and the build dirs. Branches deleted: B48 at 51b9f4ba (= port) and B48-pre-rebase at e285b0f1 (its content landed through the rebase). No swb project, containers or images are left.

Gotchas:
- Workers now use detached `docker run -d` plus foreground waits under 170 s. The harness moves foreground calls longer than about 180 s to the background. The `nohup ... &` form was not used.
- rpc-diff.sh does not fit into one 560 s call: use `rpc-diff.sh run <groups>` in chunks, then `report`.
- C46 ran no GRPC, so rpc-diff-B48b.log is now the GRPC baseline for port.
- The paperwork worker cannot add code anchors for new DEV rows (the brief forbids crates/), so the COORD added the serializer.021 anchor itself. Next time, let the fixer place the anchor. It also left a helper script, target/sched/.b48-paper.py, which I deleted.
