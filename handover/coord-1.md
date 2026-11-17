# COORD 1 handover (B01 wave 1)

State: B01 wave 1 done. Six units closed and integrated on `port`: HK-01, HK-02, HK-03, HK-04, HK-05, HK-09. Detail, commits, evidence and gotchas: `handover/audit-batch-B01-wip.md`.

Done: decisions D-700..D-713 recorded; test litter stopped (temp_dir fallback, TMPDIR, .gitignore) and removed; ci-logs evidence committed; devcheck is CI step [g]; swarm auto-routes `u7-*`; scratch and finished build dirs removed (D-730 rule). G0: `ci-logs/ci-B01-HK-02.log` and wave-end `ci-logs/ci-B01-w1.log`, 836/0/14, unsafe 3830.

Next (wave 2, one COORD): HK-06, HK-11, UNS-00 (all sonnet), then GDC both platforms, `handover/audit-batch-B01.md`, PLAN.md unit status column. Next free D-724 (units), D-732 (COORD).

Gotchas: no `timeout` on the host (perl alarm); `upstream/` submodule empty in worktrees; see the wip file.
