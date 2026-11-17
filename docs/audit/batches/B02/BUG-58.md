# B02 BUG-58: rpcdiff and diskcompat harness (HK12-B13..B22)

Decision: D-1412. Tools only (tools/rpcdiff, tools/diskcompat); no product crate touched.

## Changes (file:line in the worktree)
- HK12-B13 tools/rpcdiff/capture_remote.py: `for ... else: sys.exit("daemon not ready")`; silent non-`--exit` commands recorded, exit 1 without writing OUT.
- HK12-B14 tools/rpcdiff/rpcdiff.py `Templ.sub_raw` / `Templ.sub`: unknown token kinds raise ValueError.
- HK12-B15 tools/rpcdiff/rpcdiff.py `Differ.walk`, torrents table branch: `array-length` diff per row whose length differs from the keys.
- HK12-B16 tools/rpcdiff/rpcdiff.py `settle` returns a bool; run_group records `settle_timeout` per step; tools/rpcdiff/report.py prints `SETTLE-TIMEOUT <id>`.
- HK12-B17 tools/rpcdiff/report.py: `!! group X: no result file`, count line, `sys.exit(1)`.
- HK12-B18 tools/rpcdiff/report.py resume line: `"absent" if rl is None else ...`.
- HK12-B19 tools/diskcompat/compare.py: `cum_stats` returns {} on a missing key; `ntorrents()` helper, missing list -> `error` row; session_count/restart checks guarded against None.
- HK12-B20 tools/diskcompat/compare.py `diff_views(..., extra_ignore)` / `view_pair(..., extra_ignore)`; cold2 passes `("peer_port",)`.
- HK12-B21 tools/diskcompat/scenario.py: `Rpc.call` skips calls with a None id (recorded as failed); `main` returns 1 when any call failed.
- HK12-B22 tools/diskcompat/scenario.py: one `Daemon(..., timeout=60)` passed to `Rpc(dm, log)` and `wait_ready`.

## Evidence
- ci-logs/gr-B02-BUG-58-before.log, ci-logs/gr-B02-BUG-58-after.log: report.py on target/rpc-diff/results-release (before = port tree, after = worktree): 2944 requests / 2925 identical / 19 differing / 3 classes in both (totals unchanged); fixture with one group json removed: before rc=0 silent, after rc=1 with `!!` line; resume without ratio-limit prints `absent`; unit checks B14 (raise), B15 (`['array-length']` vs `[]`), B16 (False vs None), B19 (FAIL row), B20 (0 diffs vs peer_port diff), B21 (0 calls, log ok=False vs 1 call).
- Limits of the unit check: B19 was only run with the key missing on the "after" side; B22 is checked on `Rpc` itself, not on `main` (the old `rpc.dm = dm` swap is removed by reading the diff); capture_remote B13 was py_compile only (needs the Linux image).
- ci-logs/devcheck-B02-BUG-58.log: `findings 0`. Run on a scratch view (symlinks to the worktree, upstream/ linked from the main tree) because the worktree's upstream/ is an empty gitlink dir.
- py_compile: all five files compile.
- Review fixes: capture_remote.py terminates the daemon before the silent-command exit; report.py duplicate `if missing` removed; corpus check of Templ.sub over all 38 corpus files (1986 steps) gives 0 errors (ci-logs/gr-B02-BUG-58-corpus.log); report.py totals unchanged 2944/2925/19/3.

## G0 (unit)
- `python3 tools/devcheck/devcheck.py <repo>`: findings 0 (see log above).
- py_compile of the five files: OK.

## Batch gates (run by the COORD, not by the worker; D-626)
- GRPC: `scripts/rpc-diff.sh` (all groups, then report). Expected: difference counts unchanged except the settle-timeout and row-length entries it explains. Check `ci-logs/rpc-diff-p4.log` totals against the previous run.
- GK: `scripts/disk-compat.sh` (holding target/gk.lock). Expected: the cold2 `peer_port` diff disappears; the rest unchanged.
- Not run by the worker: no differential gate, no ci-inner, no docker.

## Record rows added
- DECISIONS.md: D-1412. No DEVIATIONS, UPSTREAM_BUGS or LEDGER rows (tool bugs, D-1406).
