# worker-107-C102c handover (opus fixer, COORD 107, cell A106): BUG-102 closed flag

State: **UNBUILT**. Code, tests and records are committed; nothing was compiled or run (heavyA2.lock and heavyA3.lock
both taken when tried; no slot was held, none to release). Worktree target/wt/A106-C102 has no target/ dir.

## Commits on A106-C102 (from 2193e455)
- c8dbd14f, 24539bff, 7b17a78d, 83de2366: cherry-picks of e9af8afe (addendum), 58d90a23 (RA102), 82bb0e80 (RC102), d566503b (RX102)
- 44197d8f tests (unbuilt): src/tests/bug102b_regress.rs (T6 linux, T7 portable, T8 linux) + `pub mod bug102b_regress;` in src/tests/mod.rs
- 31f0106d fix (unbuilt): A (SessionPoster.closed, post/run refuse a closed entry, new post_final; closeImplPart2 calls
  post_final), B (tr_sessionLoadTorrents `if !SessionLoops::run(..) { return 0; }`), C (guard built right before the
  web_ drop: no unsafe), SHOULD 4 (missed log text), SHOULD 2 (# Safety of tr_sessionLoadTorrents)
- 2babbb65 records (unbuilt): D (R-5 in tr_sessionClose `# Safety`), S2/R-1/R-6, R-2, S4 (bug102_regress.rs release_when_closing),
  DEV session.621 amended, session.619 lines, new session.626 + session_thread.017, UB-session-554, addendum row,
  BUG-102 entry (PLAN-units-bugs.md, appended) and note: class CLOSED, evidence marked pending
- last commit: scratch patches docs/audit/batches/A106/C102c-{base-stub,M1,M2,noB}.patch, this file

## Next (a builder with a heavy slot; apply BUG-95-locked-lines.patch for builds, `git apply -R` before each commit)
1. Build `scripts/dev.sh cargo test -p libtransmission --lib --no-run`; fix compile errors if any (only my own files).
2. Base fail: checkout 44197d8f's session_thread.rs + session.rs (code = 2193e455): without a stub the test build fails
   (no post_final: log it); with C102c-base-stub.patch (post_final = post, the guard still queued by plain post) run
   tests::bug102b_regress plain (T6 fails `!w_ran`, T7 fails `post after the final post was accepted`; T8 may pass:
   review MUST 1 says its base is the flag without B) and T6 under ASan (`scripts/asan.sh test tests::bug102b_regress`:
   expect heap-use-after-free in W's read).
3. T8 fail: head + C102c-noB.patch: T8 fails (`None`/Timeout, the helper hangs). Head: T6/T7/T8 pass.
4. M1 = head + C102c-M1.patch, M2 = head + C102c-M2.patch: T6 must fail in each (plain run is enough; `!w_ran`).
5. fmt in container (rustfmt the touched files: bug102b_regress.rs is not rustfmt-formatted yet), line-check,
   `python3 -I tools/devcheck/devcheck.py . session` / `session_thread` (rc 0 on host already; full: the 23 known
   timer.002), scripts/count-unsafe.sh (expect production -2 vs 2193e455: session.rs guard queue block and the
   LoadTorrents block), modules session/web/rpc/ip_cache/torrent, all bug101*/bug102* tests, 20-run repeat of
   bug102b (in-container script like c102-repeat.sh), ASan filtered bug101/bug102/bug102b with its duration (S5: then
   check both rows in C102-hang-row.txt).
6. Then remove the "Pending (C102c)" line in PLAN-units-bugs.md BUG-102 entry and "(pending ...)" in BUG-102-note.md.

## Gotchas
- T6 replaces the session's timer_maker_ with a forwarding wrapper whose Drop signals W: `timer_maker_` is declared
  right after `settings_`, so W's read after the signal is a sure UAF on the base (no 300 ms margin; SHOULD 1).
- T8 on a failing build leaves one helper thread blocked forever (by design; the process still exits).
- Line numbers in DEV/entry/note are those of 2babbb65; recheck if a compile fix moves session.rs.
- Slip: one host `for` loop (printing old lines with sed; no waiting, no process control) against worker rule 6.
- Not done: COORD's "7247/7253/7257" did not match any commit; the rows use 7251/7257/7261 (d0e7acab, verified) and
  7321/7327/7331 (head).
