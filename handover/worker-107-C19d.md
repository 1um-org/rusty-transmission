# Worker 107-C19d handover (RW-19d coder, wide unit; COORD 107, cell A106)

State: branch A106-C19d on d55e5221, worktree target/wt/A106-C19d. Heavy slot target/heavyA2.lock (released at the end of the run).

Done (commits on A106-C19d):
- 0dacff0a tests: rw19d_regress H1 (fails on base, both wrappers record lock not held) and N1; cfg(test) hook RW19D_HOOK (session.rs) and RecursiveMutex::held_by_current_thread (shim/conc.rs).
- db97187c group A: net.032, tr_utp.013, bandwidth.011; unsafe +3 (tr_utp.rs).
- 385e764e group B: session.623/624/625, CORRECTION session.405/605/609/620 (S4 contract closed, BUG-100/101 named open); unsafe +3 (session.rs +2, rpcimpl.rs +1). session_test.rs:985 as docs/audit/batches/A106/RW-19d-locked-lines.patch (+ .txt), applied uncommitted for builds.
- 4e823735 T: tests::rw19d_model M1-M5 (+ C19d-miri-ignored.sh for M1/M5 with --ignored).
- records commit (DEVIATIONS rows, PLAN-units-rewrites RW-19d entry), then the logs commit (this file with it).

Miri: M2-M4 clean SB and TB; M1 UB SB, clean TB; M5 UB under SB and TB (the Q6 rest is not SB-only).
Evidence: docs/audit/batches/A106/C19d-*.log (base-fail, head-pass, t-<module>, fmt, line-check, devcheck, count-unsafe, miri-sb/tb/ignored).
Next: opus code review; COORD rebase onto the test cell, then commit RW-19d-locked-lines.patch's line (D-647).

Production unsafe: 2322 -> 2328 (+6, D-19062 Q1 form). Tests +13 (rw19d_regress 4, rw19d_model 9).

Builds need all three patches applied uncommitted: BUG-95-locked-lines.patch, S4-locked-lines.patch, RW-19d-locked-lines.patch; revert before every commit.

BUG-103 overlap: none. The on_queue_timer call (session.rs ~4861) and on_save_timer (~4913 snapshot, ~4928 stats) take no lock after RW-19d; they are only narrowed to shared / field places.

Gotchas: worktree needs upstream/ (rsync form in RULEBOOK-OPS); scripts/miri.sh appends to tracked ci-logs/miri-p4.log (restore it before committing); tr_utp has no own tests (filter `utp`).
