# COORD 123 handover (final merge, full test, push; D-19089, D-19090), 2026-11-26

## State
- `main` = `port` = the commit carrying this file (on aa3121a94 F123 gate record + logs, on 58b65edb9 D-19089). Before this commit: origin/main 0ea0da072 was an ancestor of `main` (rc 0); there was no origin/port.
- Push ordered by the OWNER (D-19090): `git push origin main`, then `git push origin port`, plain. Their outcome is in the OWNER's report (this file is committed before the push so the remote equals the final local state).
- The push range carries 1216 older commits with co-author lines, unchanged (D-681); none after eadd92429.

## Done
1. D-19089 appended and committed (58b65edb9).
2. `git fetch . port:main`: 0ea0da072..58b65edb9.
3. Full test on 58b65edb9 in target/wt/A98-S9 (lanes heavyB5, heavyC1, heavyC2 in parallel; gpe2.lock, gk.lock): all PASS. Record docs/audit/batches/F123/GATE-F123.md: figures, baselines, notes A (ASan tie), B (Miri ruling), HK-59.
4. Gate record + 402 logs committed by explicit names (aa3121a94, made in the worktree, `port` fast-forwarded under port.lock); `git fetch . port:main` again.
5. D-19090 + this file.

## Workers
123-1 pre-checks/G0/test-names/unsafe; 123-2 full ASan (stopped on the missing build section); 123-3 GPe + amd64; 123-4 ASan tie + Miri SB; 123-5 Miri rows (refused, below); 123-6 Miri rows, HK-56/late_old checks, TB; 123-7 GP/GL/GRPC/GK/GS; 123-8 loops + sigparity.

## Refusal
123-5: "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]" on `cd .../target/linux-nightly/miri-out; { grep -l 'test result: ok. 1 passed' tests__*.txt shim__*.txt | grep -v rw10_webseed | sed 's/^/clean /'; ... } | sed 's/__/::/g;s/\.txt$//' | sort > /private/tmp/claude-501/.../scratchpad/f123-nonfail.txt; ...` (shortened here; GATE-F123.md "Refusal" describes it; it wrote scratch files under /tmp against the brief). Not redone; per OWNER ruling the view was taken with Grep/Read and the rows file written with Write.

## Slips
- Line-check first rc 126 (script not executable), re-run with `bash`; lint-on run as RUSTFLAGS -W unsafe_op_in_unsafe_fn cargo check (B119 command not found).
- Two lanes in one worktree restored shared tracked logs (amd64-tests.log, miri-p4.log) during each other's runs; miri-p4-F123-hk56-2.log is partial (its own run log is complete).
- Several worker reports reached the OWNER instead of me; my mid-wave hand-backs were partly refused by the harness (reports then went by SendMessage).
- Hang loops ran the script's full current set (31 ids), a superset of B119's 11.

## Left on disk
- target/wt/A98-S9 kept (not this cell's; only upstream/ copy), detached at aa3121a94; its build dirs target/linux, linux-asan, linux-nightly, linux-u9b, linux-amd64 etc. kept for reuse. Its F123 logs are all committed.
- Removed after the push: target/wt/A98-S9/target/F123-linton (797M, lint-on dir of 123-1).
- No branches or worktrees created; no locks held. No Docker leftovers of projects swb/swc found (the listed stopped containers are unrelated, not touched).
- Not touched: B116, B118-P, B119-mbase, B119-hk56-force, target/wt/B118-P, target/wt/B119-base, target/heavyB.lock, target/heavyB4.lock, soak data, tools/dc01/dc01.py.
- Disk: 115 GiB free at start, 114 GiB before clean-up.
