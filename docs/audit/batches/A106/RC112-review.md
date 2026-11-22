# RC112: code review of unit BUG-112 (worker 110-RC112, COORD 110, cell A106)

Read-only review, nothing built or run (one read-only `rustfmt --check` on the new test file, one `git apply --check` of
the M1 patch). Diff `git diff 3acd1eec..4afcb7bd` (branch A106-D112, base A106-J3 3acd1eec). Inputs: design
`docs/audit/batches/A106/BUG-112-design.md` (r2), design review `fcad1d96` (A106-RD112), OWNER lines "OWNER: BUG-112" in
`target/sched/a109-notes.txt` (58, 61), D-19065. Rust paths under `crates/libtransmission/src/`; lines at the head
4afcb7bd unless named. D = the constructing thread, S = the session thread.

## Verdict: ACCEPT WITH CHANGES

The fix is right: the constructor stores `rpc_server_` (session.rs:8511) before `start()` posts start_server
(8512-8514 -> rpc_server.rs:2789), `start` takes `&self`, the normal path is unchanged, and the hook placement makes M1 a
valid kill. Three MUSTs, all mechanical: the new test does not compile (missing import), it is not rustfmt-clean, and
the expected panic line in the records is the c9b130bb line, not the line the base run will print.

## Checked and correct

- **Every constructor path.**
  - tr_sessionInit -> tr_sessionInitWithRPCCallback -> `new_with_rpc_func(.., &tr_variant::make_map(0), ..)` (session.rs:4660).
    The empty map gives `is_enabled: false` (rpc_server.rs:75), so `new_unstarted` returns `want_start == false` and the
    constructor posts nothing. This is the same as before the fix. The daemon (daemon.rs:846, WithRPCCallback form) and
    difftest (session_modes.rs:143) both go through 4660.
  - The setSettings start path (session.rs:5143-5147) is on S inside initImpl, after the store. Its source is unchanged.
    `rpc_server.start()` on the `&mut tr_rpc_server` from `as_deref_mut()` reborrows as `&self`. S calls
    `run_in_session` on itself, so start_server runs inline, as before.
  - Direct `tr_session::new` / `new_with_rpc_func` callers: the only one is the new test (bug112_regress.rs:57).
    tests/bug102_regress.rs only takes the function pointers, and their signatures are unchanged.
    `tr_rpc_server::new` has no caller left in crates/ or tools/. It is `pub` in a `pub mod`, so there is no dead-code
    warning.
- **No behaviour change on the normal path.**
  - RPC start time: same post, from the same place (setSettings).
  - The rpc-enabled toggle by session-set (`set_enabled`, rpc_server.rs:2462-2485) and the restart on port change
    (`set_port` -> `restart_server`, 2493-2513, 2411-2422) call `run_in_session` directly, not `start()`. They are
    untouched and never reach the hook.
  - The D-side log lines of `load` still all come before the post.
  - The non-test `start` body is the single `run_in_session` line, as before.
- **The cfg(test) hook** (rpc_server.rs:2790-2824).
  - The port is read in its own statement (2793), so the cfg guard is dropped before the hook runs.
  - `after_post` takes the entry out under the START_HOOKS lock and runs it after that lock is released.
  - The entry is removed when it is taken. `set` replaces an earlier entry for the same port. `free_port`'s handed-out
    list (rw31d_common.rs:20-33) keeps the port unique among free_port users.
  - On a failed run where the hook never fired, the entry stays in the static. It is harmless because its port is
    never handed out again in the process.
  - Every use is under `#[cfg(test)]`: the statement block and the module.
- **Base fail / head pass, not vacuous.**
  - "Hook never ran" and "no reply" are distinct failures (bug112_regress.rs:62-63). The pass needs status 200,
    `"result":"success"` and `"anti-brute-force-enabled":false`.
  - On the base (T = f1c43851, hook already inside `start(&mut self)`, the constructor line unchanged), the hook runs
    before the store. The 409 GET is served, because handle_request reads only the server and `sessionId()`.
  - The POST then reaches `tr_sessionGetAntiBruteForceEnabled`, and `unwrap` on None panics on S. The listener fd
    stays open, so `connect` succeeds, and `read_to_end` ends at EOF or after the 10 s timeout. The parse is None,
    so the run fails.
  - The base cannot pass, because the store comes after `start` returns, which is after the hook returns.
  - `connect` retries for 5 s while S binds (rw31d_common.rs:36-45), so the head is not racy on the bind.
- **M1** (`BUG-112-M1.patch`). `git apply --check` is clean on the head. It calls `rpc_server.start()` on the local box
  and stores afterwards. The hook therefore runs while the field is `None`, so the run fails for the base reason, not
  through a panic on D.
- **0 unsafe.** The new constructor lines sit in the existing block (session.rs:8485). `new_unstarted`, `start` and the
  hook have none. The test's one block has its own truthful SAFETY line (bug112_regress.rs:69).
- **Upstream lines.** All are verified in upstream/:
  - session.cc:607 (`make_map()`), :793 (`rpc_server_->load`), :2286 (the member initialiser), :2145-2149 (the getter).
  - rpc-server.cc:970-977 (the constructor calls `load`) and :1010-1014 (`is_enabled` -> `run_in_session_thread`).
  - rpc-server.h:63 (`is_enabled = false`) and session-thread.cc:214-223 (`run` queues when off the session thread).
- **Records.**
  - BUG-111's 8504 row: production reach is corrected to none / latent / closed by BUG-112. The severity line is
    amended.
  - BUG-101's still-open line is amended. tests/mod.rs gets one line appended at the end (rule 10).
  - No co-author or Anthropic line in the 5 commits. devcheck shows 0 findings (C112-devcheck.log).
- **Repeat script** (bug112-repeat.sh). It is a committed in-container script, as rule 6 allows.

## MUST

1. **The test does not compile.** bug112_regress.rs:34 uses `TR_LOG_ERROR`, which is defined in `crate::log` (log.rs:58).
   None of the file's imports bring it in:
   - `crate::session::*`, `super::rw31d_common::*` and `super::test_fixtures` import `crate::log::*` only privately,
     and a private import is not re-exported through a glob.
   - lib.rs and tests/mod.rs re-export nothing from `log`.
   - Every other test that uses it imports `crate::log::*` itself (c30_ses_regress.rs:3, rw19c_regress.rs:8).

   The result is E0425, and the whole lib test binary fails to build. Change: add `use crate::log::*;` after
   bug112_regress.rs:13 (`use crate::*;` stays). Then build once in the container before the base, head and M1 runs.
2. **The test is not rustfmt-clean.** tests/ modules without `rustfmt::skip` are formatted (bug112_regress has no skip
   in tests/mod.rs), and `rustfmt --edition 2021 --check` reports two hunks:
   - bug112_regress.rs:66 (`let body: String = r.body_str()...collect();`) is split into a method chain.
   - bug112_regress.rs:68 (the `anti-brute-force-enabled` assert) is split over 4 lines.

   Change: run `rustfmt --edition 2021 crates/libtransmission/src/tests/bug112_regress.rs` and commit the result.
3. **The panic line in the records is wrong for the unit's base and head.**
   - At 3acd1eec (the base of the base-fail run) and at the head, the unwrap is at session.rs:**8051** and the old
     store is at 8507. 8048 and 8504 are the c9b130bb lines, before J3b added 3 lines.
   - The run worker is told to expect `panicked at crates/libtransmission/src/session.rs:8048`. The log will say 8051.

   Change:
   - DEVIATIONS.md DEV session.640: "session.rs:8048" -> "session.rs:8051", and the lines column "8507-8515" ->
     "8507-8514" (8515 is the timer.002 comment).
   - PLAN-units-bugs.md BUG-112 "Test" line: "S panics at session.rs:8048" -> "S panics at session.rs:8051 (8048 at
     c9b130bb)".
   - BUG-112-design.md sec. 3 "Base-fail evidence": `session.rs:8048` -> `session.rs:8051`, and sec. 6, the comment
     on the base-fail command: "panic at session.rs:8048" -> "panic at session.rs:8051".

## SHOULD

- S1. DEV session.640's "rpc_server.rs 2632-2653 and 2786-2797" should read "2631-2653 (new_unstarted, new) and
  2785-2796 (start), hook module 2798-2824".
- S2. The DEV rpc_server.266 row was edited by this unit but still says "tr_session::setSettings at session.rs:5193".
  At the head that start is at session.rs:5145-5147. Its lines column "2513, 2619" also points at nothing related:
  `load` is at 2661 and `start` at 2788. Change both while the row is open.
- S3. Comment and DEV accuracy, MUST-1 residue:
  - D holds a protected shared `&tr_rpc_server` (`start(&self)`) from the post until `start` returns: in a non-test
    build only the return, in a test build the whole hook.
  - A session-set served by S in that tail forms `&mut tr_rpc_server` through `as_deref_mut()` (for example the
    anti-brute-force setter) over D's protected `&`. That is a formal SB/TB overlap.
  - It is latent (direct `tr_session::new` with rpc-enabled only), and the test sends session-get only, which reads.
  - Add one clause to the comment at rpc_server.rs:2786-2787 and to DEV session.640: "D keeps a shared `&self` until
    `start` returns; a setter served by S in that tail would form `&mut` over it (latent path only; the test sends a
    read)". As written, "no `&mut tr_rpc_server` is held on the constructing thread" is true but reads as "no overlap".
- S4. PLAN-units-bugs.md BUG-101 still-open line: the amendment splices the list. It reads "...: latent, closed by
  BUG-112, 8508-8512 and 8519-8523 the three timer field writes and arms." Change ": latent, closed by BUG-112, 8508-8512"
  to " (latent; closed by BUG-112); 8508-8512".
- S5. BUG-112-design.md sec. 0, third bullet, still says "the daemon goes through tr_sessionInit (daemon.rs)". The
  review's S8 is applied in PLAN but not there: it should read "tr_sessionInitWithRPCCallback (daemon.rs:846)".
- S6. The hook doc says "the closure runs after the registry lock is released" (rpc_server.rs:2802, 2814). Say "the
  START_HOOKS lock": "registry" names the session loop registry elsewhere in this file (2249).
- S7. bug112-repeat.sh:10 writes the per-run logs to `/tmp` inside the container, so a failed run's log is lost when
  the container goes. Write them under the repo mount, for example `target/bug112-repeat-$i.log`, and cite that path.
- S8. Head-run check that the design already names (sec. 3 step 4): this test is the first `tr_sessionClose` of a
  session that never ran initImpl. The fields close unwraps (announcer_, ip_cache_, web_, announcer_udp_, save_timer_;
  session.rs:6593-6621, 6662-6670) are all set by the constructor. If the close hangs or panics on the head, that is
  the cause to look at, not the fix.

## Fold check: stale BUG-89 wording (exact corrections owed; not part of this unit)

BUG-89's ordering still holds: the `rpc_func_` pair is set in the struct literal before any RPC start is queued.
Two points of its wording are stale. The constructor has not posted the start through tr_sessionInit since BUG-89
(empty map), and after BUG-112 the constructor no longer calls `tr_rpc_server::new` at all.

- session.rs:4614-4615. Now: "so the callback is in place before the RPC server (started inside the constructor) can
  answer". Replace with: "so the callback is in place before the RPC server can answer (it is started by setSettings
  in initImpl on the session thread; the constructor posts a start only for a direct tr_session::new with rpc-enabled,
  after rpc_server_ is stored, BUG-112)".
- session.rs:8399-8400. Now: "so it is in the session before tr_rpc_server::new queues the server start
  (tr_sessionInitWithRPCCallback)". Replace with: "so it is in the session before any start of the RPC server is queued
  (setSettings in initImpl; for a direct call with rpc-enabled, tr_rpc_server::start below, BUG-112)
  (tr_sessionInitWithRPCCallback)".
- session.rs:8444-8445. Now: "before tr_rpc_server::new below queues the server start, so no request can reach
  rpcNotify before it". Replace with: "before any RPC server start is queued (new_unstarted + start below, BUG-112, or
  setSettings in initImpl), so no request can reach rpcNotify before it".
- DEV session.613 (DEVIATIONS.md:2325). Now: "sets the pair in the struct literal, before `tr_rpc_server::new` queues
  the server start". Add a CORRECTION row rather than editing the row: "CORRECTION session.613 | BUG-112 (A106): the
  constructor posts no RPC start through tr_sessionInit (empty map; the start is posted by setSettings in initImpl);
  for a direct tr_session::new with rpc-enabled it is posted by tr_rpc_server::start after rpc_server_ is stored
  (session.640). The pair is still set before either; session.rs 4614-4615, 8399-8400, 8444-8445 reworded." Also, the
  row's lines column (2960, 3723, 4868, 4871, 4915, 7719, 8312, 8315, 8364) does not match the current constructor
  lines (8395-8446). The CORRECTION row can give them.
- D-10210 (DECISIONS.md:988): "set it before the RPC server start is queued". This still holds, so no correction is
  owed. DECISIONS is a log; a mention in the D entry that lands BUG-112 is enough.

## Findings outside the unit (not numbered)

- crates/libtransmission/src/tests/rw31d_access.rs:80 and crates/libtransmission/src/tests/rw31d_web_listener.rs:79:
  comments say the web dir is "read once, in tr_rpc_server::new". After BUG-112 it is read in
  `tr_rpc_server::new_unstarted` (rpc_server.rs:2638). These are track-B files (rule 10).
- crates/libtransmission/src/session.rs:8484: the SAFETY line of the constructor's block says "no other reference to
  the session exists yet". That has been stale since S is spawned (8410) and registered (8488) before the block's
  stores, and S can form `&mut tr_session` for an RPC request on the latent path or run armed timers. The remaining
  overlaps belong to BUG-111. The text should name that window instead of "no other reference".
- DEVIATIONS.md DEV rpc_server.266 lines column (2513, 2619) and its "session.rs:5193" citation predate this unit (see
  S2). If S2 is not taken here, they need a home.
