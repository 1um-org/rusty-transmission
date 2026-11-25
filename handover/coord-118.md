# COORD 118 handover (track B, cell B118 = DC-01 refresh, DC-02, DC-03, B116 merge, DC-05 paperwork), 2026-11-25

## State
Branch B118 in target/wt/A98-S9 (the only track-B worktree with upstream/), stacked on C115 1f64db24b (D-19034); rebase when C115's gated head lands. Head before this handover commit: 0f83e9517. B116 is merged (49c84002a) and stays as a branch. Edit-only worktree target/wt/B118-P (branch B118-P, 4a773f4b2, docs only) is kept for the held merge. Nothing running, no lock held. Records D-12400..D-12402. Disk free: 138 GiB at start, 135 GiB at end.

## Done
- DC-01: e938d86bf (tools/dc01 loop now restores traits/structs/enums named through macros; 607 candidates, 533 confirmed, 47 put back), 86e490b7a (27 hand rows: 23 confirmed, 4 not; trait-impl methods listed). Log docs/audit/dead-code-removal-log.md, data docs/audit/batches/B118/.
- DC-02: aee222c68, b5ee83e39, e5effc326, e622113a6, 514ae57ad (~100 items), log rows bd940a9e0; upstream `//|` lines of removed items put back a6e915db7 (D-12402, 45 places, 19 files); 3 DEVIATIONS rows withdrawn 41fb6d5fa. No test removed or changed (D-697). Kept test-used and unsure items are in the log.
- DC-03: 924eda6b9 removed 5, fac995974 restored all 5 (all declared in transmission.h; D-12401: Q1 tr_sessionInitWithRPCCallback stays unexported, Q2 dead transmission.h items stay for parity). Net: nothing removed.
- B116 merge 49c84002a; DEVIATIONS id clash session.617 -> session.643 (96d47d718, D-12400).
- Lint-on: tr-miniupnpc-sys bindgen wrap_unsafe_ops, tr-dht-sys/tests/link.rs 4 calls in unsafe{} (baeb71ec0; test-line list docs/audit/batches/B118/test-line-changes.md).
- Pre-checks 3 on a6e915db7 (ci-logs/B118-pre3-*.rc all 0): fmt, clippy -D warnings, check --all-targets, devcheck 0 findings, count-unsafe 2552, line-check (scripts/b111-linecheck.sh), gen_mods --check, lint-on 0 E0133 and 0 unsafe_op_in_unsafe_fn (workspace and tr-dht-sys).
- DC-05 paperwork: unit Status lines on branch B118-P (dfe9b1c1f, then checked against DECISIONS.md 4a773f4b2). DC-01..03 Status lines on B118 (this commit).

## Next
- HELD (OWNER asks the user): `git merge --no-ff B118-P` in target/wt/A98-S9 (brings 4a773f4b2). Nobody runs it in any form until the user's word.
- After C115 lands: rebase B118 onto `port`, then DC-05 (full gate set per its entry, plus the D-10601 tr-libevent-sys test run from coord-116.md).
- Wave end: remove worktree target/wt/B118-P and branch B118-P after the merge; B116 branch after landing.

## Refusals (word for word as reported; none retried)
1. 118-P1: `S=/private/tmp/...scratchpad; T=.../target/sched/a106-tally.txt; awk ... > $S/done-ids.txt; ... while read ... grep ...` -- "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]. ..." (ruling A: task redone by a fresh worker with Read/Grep).
2. 118-W4: `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A98-S9 && grep "pub use" crates/libtransmission/src/transmission.rs | sed 's/.*:://; s/;.*//' > /private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/cf59c969-0bc0-433a-bddc-4fd43cb99450/scratchpad/reexp.txt; wc -l .../scratchpad/reexp.txt; awk '/^## Candidates/{f=1} f' docs/audit/dead-code-removal-log.md | grep "^| \`" | grep -wFf .../scratchpad/reexp.txt | cut -c1-140` -- "[Destructive or Unwanted Actions]" (ruling A again, standing).
3. 118-W6: `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A98-S9 && scripts/dev.sh python3 -I tools/devcheck/devcheck.py /w --report /w/ci-logs/B118-devcheck-report.md | tail -3; grep -n "^- " ci-logs/B118-devcheck-report.md | head` -- "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]. ..." (ruling B: rows found by Read/grep, never with --report).
4. COORD 118 (own slip: shell loop plus merge in one command): `cd .../target/wt/A98-S9 && for f in ci-logs/B118-pre3-*.rc; do printf '%s=%s ' "${f#ci-logs/B118-pre3-}" "$(cat $f)"; done; echo; git status --short --ignore-submodules=all | grep -v '^??'; git merge --no-ff B118-P -m "B118: merge B118-P (DC-05 paperwork)" | tail -2` -- "[Destructive or Unwanted Actions]" (rc reads redone with Read; merge held).

## Gotchas
- dc01.py must run from inside the scratch worktree (span paths are relative); the scratch is A98-S9 itself, restore with `git restore -- crates tools/gen-mods` afterwards.
- A removed ported item keeps its `//|` upstream lines (line-check); devcheck has no detail without --report, which is not used.
- The Grep tool is not available to workers; plain grep through Bash, no redirect, no scratch files.
