# Upstream watch (continuous track): handover

Status: set up and proven once (D-207). Nothing ported; submodule `upstream/` still pinned at 4.1.4 (a6d907d9).
## What exists

| Path | What |
|---|---|
| `scripts/upstream-watch.py` | python3, stdlib only. Diffs `<from>` (default `4.1.4`) against `<to>` inside `upstream/`, classifies every changed file using `LEDGER.csv`, maps each `-U0` hunk to a Rust line range via the `//@ upstream: <path>` section marker and the Nth `//|` line = upstream line N. Writes a per-module work list (.md) and a per-hunk .csv. Flags ledger `upstream_commit` != `<from>`, marker-count mismatches, missing `rs_path`. |
| `docs/upstream-watch/RUNBOOK.md` | How to port an upstream release under the line-format rules: check tags, fetch tags read-only, generate the work list, triage, port hunk by hunk (bottom-up), line-check against a scratch worktree of the new tag (`line-check --upstream <dir>`), CI in Docker, then move the pin, bump LEDGER `upstream_commit`, DECISIONS entry. |
| `docs/upstream-watch/worklist-4.1.x.md` / `.csv` | Dry-run output (below). |
| `docs/upstream-watch/review-1.md` | Independent review: 82/82 hunks verified, 1 high + 2 medium + 11 low; high, mediums and 6 lows fixed in c8ad543; lows 7, 10, 11, 14 left (cosmetic). |

Statuses: `applies` (ledgered and translated: port it), `defer` (ledgered, not translated: bump target commit only), `new` (added upstream after `<from>` in an in-scope dir: new LEDGER row + translation), `out-of-scope` (GUI, macOS, Windows, other trees), `not-ported-at-baseline` (existed at `<from>` without a ledger row, e.g. non-Linux backends), `build` (CMake etc.), `assets` (reused in place from `upstream/`, not copied).

## How to run

```sh
git ls-remote --tags https://github.com/transmission/transmission.git   # any tag newer than 4.1.4?
git -C upstream fetch origin --tags                                     # read-only; does not move the pin
scripts/upstream-watch.py --to <tag>            # -> docs/upstream-watch/worklist-<tag>.md + .csv
```
Then follow `docs/upstream-watch/RUNBOOK.md`. Per PLAN §5 the upstream-watch role files the work list as tasks; translators and reviewers port.

## Dry-run result

No upstream release tag after 4.1.4 exists (remote `ls-remote`, 2026-11-16), so no fetch was made. Dry run used the maintenance branch `origin/4.1.x` (53ae3d6, 2026-11-11, the 4.1.5 candidate), already in the submodule's local objects:

- 50 changed files: 22 applies, 0 defer, 0 new, 26 out-of-scope, 2 build, 0 assets; 82 hunks, 0 unmapped, 0 marker mismatches. Reproducible (re-run gives an identical list).
- 18 Rust modules touched: daemon_posix, announce_list, open_files, peer_mgr, rpcimpl, torrent, torrent_magnet, torrent_metainfo, tr_buffer, transmission, variant, utils/show, plus tests announce_list, open_files, torrent_magnet, torrent_metainfo, torrent, variant.
- 9 in-scope upstream commits (fixes #9085, #9195, #9197, #9202, #9208, #9213, #9190; perf #9209; one macOS perf commit touching a shared file).
- Scale check: `--to origin/main` ran cleanly (1054 files, 3370 hunks), output not kept.

## Open / next

- When 4.1.5 (or any newer tag) is published: fetch tags, run the script with `--to <tag>`, file the work list per module, port per the runbook.
- Rewritten modules (no `//|` markers) are mapped by the HK-11 fallback against their 1:1 text (`port-1to1-baseline` or LEDGER `last-1to1:<sha>`) and ported semantically.
- `docs/upstream-watch/worklist-4.1.x.md`: 18 lines stale from Phase 6 line motion (D-1001); regenerate on the next run.
- Review lows 7, 10, 11, 14 in `review-1.md` remain (non-blocking).
