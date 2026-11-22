# COORD 98 handover (track A, cell A98 = A95 landing + RW-19b wave 3, D-10400..D-10411), 2026-11-22

## State
- **A95 landed** on port fe45e0ea (D-19034 form, code = gated 56aa9951, 40 commits, no conflicts).
- **A98 landed** on port fc1681f2 (fast-forward; code = gated dadc8199; stacked on B99 5639d2ab, rebased `--onto port 5639d2ab`, own diff byte-identical). Gate record: docs/audit/batches/A98/GATE.md.
- **RW-19b is complete** (D-10411). Wave 3 closed: S8a, S8b, S8c (items 27, 28, 26d, CL, read-path flush error, S2 own-path frames; rests stop_mut, do_idle_work, init_files_wanted drain, which was UB at every tr_torrentNew), S9 (webseed handle, form W2 RootCell; UNS-06b (d) closed), S10 = BUG-94 (form Q1h, 0 unsafe), BUG-91, BUG-93. Production unsafe 1150 -> 1160 (S8 +8 of +11 booked, S9 +2, S10 0, BUG-91 0); tests 758 -> 788.
- D-ids used: D-10400..D-10411. Next free: D-10412.

## Gate (on c8a872f2; G0 re-run on 2bac6406 after the rebase; .rc files read by the COORD)
- G0 ci-A98g-r2.log rc 0, CI PASSED, 2252/0/12 (first G0 rc 1 = track C's inherited rpc_http.rs line-check, fixed in d7419826); test-names missing 0.
- Unsafe 1948 = 1160 + 788 (B99 1150 + 758). Full ASan rc 0, 211 groups; new group bug91_regress is LEAK(harness): same 3 gtest.rs:640-642 sites as bug88_regress, none in the test body (ci-logs/asan-A98g-bug91.leaks, -bug88.leaks).
- Miri 3/3 (S9) and 7/7 (rw19b) clean. Hang loops 90/90. GPe byte-identical to A95g. GRPC 2701/243 same rows. GS 52/52. No findings.

## Next (for A91: RS-02 + RS-04)
- RS-04 first step, must-fix (D-10404, D-10411): R3 of BUG-94: `WebMediator::clamp` (web.rs ~337 -> session.rs ~4404) forms a whole-torrent `&mut` via `bandwidth(&mut self)` (torrent.rs ~514) on the curl thread. No shared-receiver read is sound against the session thread's `&mut` (BUG-94-S10-note.md, code review A); this needs a design. It is written into the RS-04 plan entry (PLAN-units-rustify-dc.md).
- R1 (curl-thread `&mut session_thread_` retag) is in RW-31f (track C, C100).
- RW-19c (per-call session context in 8 mediators and the announcer; D-19056) is defined by track C's records.
- DC-02 candidate: the uncalled `set_files_wanted` is unchanged.
- Precondition notes kept in SAFETY texts: P10 (S10 helper: a queued closure needs a live session thread; tests with a null session run inline under `#[cfg(test)]`), and the `&mut self` set_sequential/file-priority wrappers are sound only with no wishlist and no cached block (S8 design review F1).

## Left for the user (refused deletes, D-10405 and OWNER ruling)
- target/wt/A98-S9 (branch A98-S9, 01c75b13; build dir ~2.9 GB): `rm -rf /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A98-S9/target` was refused.
- target/wt/A98-S8 (detached at c8a872f2; build dirs target/linux, target/linux-asan, ~4+ GB, plus an rsync'd upstream/): `rm -rf /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A98-S8/target` was refused.
- Neither worktree is removed by any other command. All their content is on port.

## Clean-up done
- Removed worktrees: A95-gate, A98-D8, A98-D9, A98-D10, A98-B91, A98-S8r, A98-RW.
- Deleted branches: A95-B88 82848dbc, A95-D 166ecb9d, A95-RS5 14656f7f, A95-RS6 656c08df, A95-RS7a 32040efe, A95-RS7b 3db8f729, A95-RS7c 75030944, A95-RS7d 3fca2c99, A95-RS7e fb3ccdc2, A95-RW 25d12699, A95-gate fe45e0ea, A95-gate2 93e1821f, A98-B91 023ce9e6, A98-D10 055c1064, A98-D8 b7477520, A98-D9 3630c62f, A98-RW fc1681f2, A98-RW-pre 4123f0a3, A98-S8 a443f919.
- No swa-98 Docker objects. heavyA2/heavyA3 released.
- Free disk: 75 GiB before the gate, 67 GiB before the clean-up, 82 GiB after.

## Gotchas
- Workers asked to delete their build dirs get refused by the permission classifier. The worker rules file (target/sched/a98-worker-rules.md) now says workers delete nothing; only the COORD's clean-up deletes, with `git worktree remove` (it was not refused).
- The host lacks cmake: workers build and test in the container `rusty-transmission/dev:latest`.
- Gate runners still slip into no-op `for` loops (two this wave). Gate runners also report "rc 0" loosely, so the COORD reads every .rc file and greps "CI PASSED" itself (D-19055).
- When stages run in parallel, a later paperwork worker on a branch without the sibling stage can reuse a DEV id (webseed.014 clash; S8's row became webseed.016). Check DEV ids on the merged branch.
- A reviewer in a detached read-only worktree, with its review commits cherry-picked, worked well next to a coder on the branch.
