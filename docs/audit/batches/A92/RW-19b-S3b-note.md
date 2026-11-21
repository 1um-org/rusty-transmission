# RW-19b S3b: item 35b (A92, coder 92-C4b)

Design: `RW-19b-design.md` r3, sec. 3.2 item 35b, sec. 5 row 3b, sec. 6 S3b ranges (blocklist.rs 1240-1262,
1325-1385; session.rs 4930-4945, 7452-7535 of f3c2ce21, located by content; tests/rw18_regress.rs the S0 Miri call
line). Base 7e170c39 (A92-RW rebased onto B89 1c022e10). Files: blocklist.rs, session.rs, tests/rw18_regress.rs, plus
the record row in `DEVIATIONS.md`. No edit outside the list was forced.

The previous coder (92-C4) left this diff uncommitted when cut off. It was reviewed hunk by hunk against sec. 3.2: every
hunk matches the design form, none carries a mutation; it was kept unchanged (saved as a patch, the four files reset to
7e170c39 for the step-1 and "before" runs, then re-applied; `git diff` after equals the saved patch byte for byte). No
earlier log is cited: every run below was re-run by 92-C4b.

## Step 1: rebase check (7e170c39, before any S3b edit)
- `scripts/dev.sh cargo check --workspace --tests` rc 0, no warnings (`ci-logs/A92-S3b-rebase-check.log`).
- `scripts/dev.sh cargo test -p libtransmission --lib -- rw19b uns07b rename rw18 alt_speed cache inout blocklist` rc 0:
  `test result: ok. 78 passed; 0 failed; 0 ignored; 0 measured; 1645 filtered out` (`ci-logs/A92-S3b-rebase-tests.log`).

## Form
- blocklist.rs: `Blocklists::load` -> `load_quiet(&mut self, folder, is_enabled)` (:1254) and `update_primary_blocklist`
  -> `update_primary_blocklist_quiet(&mut self, external_file, is_enabled) -> Option<usize>` (:1337; `None` = upstream's
  early `return 0U`, `Some(n_rules)` = added or replaced). Neither emits; the `//| changed_.emit();` lines stay in place
  with a `[deviation: blocklist.108]` comment (:1261, :1382). `emit_changed(&self)` (:1241, A88) is reused.
- session.rs, all in existing `unsafe` blocks:
  - tr_sessionInit's init closure (:4947-4948, the S3a line): `load_quiet(..)` then `(*session).blocklists_.emit_changed()`.
  - tr_sessionReloadBlocklists (:7509-7510): `load_quiet(..)` then `emit_changed()`.
  - tr_blocklistSetContent (:7584-7590): `match update_primary_blocklist_quiet(..) { None => 0, Some(n) => {
    emit_changed(); n } }`, still under the session lock.
- Same steps, same order: the emit runs right after the lists are stored, as upstream; only `&Blocklists` is live
  across it, so the peer manager's observer (which reads `blocklists_` through its stored pointer) no longer reads under
  a protected `&mut Blocklists`.

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17 rw19b rpc` (one libtest binary, Linux dev container):
- before (7e170c39): `test result: ok. 363 passed; 0 failed; 2 ignored; 0 measured; 1358 filtered out`
  (`ci-logs/A92-S3b-before.log`)
- after: `test result: ok. 363 passed; 0 failed; 2 ignored; 0 measured; 1358 filtered out` (`ci-logs/A92-S3b-after.log`)
- Sum before = after = 365 (363 passed + 2 ignored); the sorted test-name lists are identical. Order of effects
  unchanged: G35a `rw19b_reload_blocklists_observer`, G35b `rw19b_set_content_observer` and
  `rw19b_init_loads_blocklist` pass in both runs, unchanged.

## Mutations (S3b, sec. 4): killed 3/3
Applied to session.rs by exact-text script from a saved copy, run with `scripts/dev.sh cargo test -p libtransmission
--lib -- rw19b` in the Linux dev container, file restored from the copy after each run (byte-identical, checked with
`diff`). Log with each diff, failing test and assert: `ci-logs/A92-S3b-mutations.log`.

| M | mutation | killed by | snapshot under the mutation |
|---|---|---|---|
| M35c | emit removed in tr_sessionReloadBlocklists | G35a, rw18_regress.rs:1439 | `(true, [])` |
| M35d | emit removed in tr_blocklistSetContent's `Some` arm | G35b, rw18_regress.rs:1473 | `(1, [], 0, [])` |
| M35e | emit made unconditional in tr_blocklistSetContent | G35b, rw18_regress.rs:1473 | `(1, [(t,t)], 0, [(t,t), (t,t)])` |

Each run: rc 101, 14 passed, 1 failed (the named golden). All mutations reverted; `git diff` equals the kept S3b diff.

## Miri
`MIRI_ONLY=rw19b_miri_blocklists scripts/miri.sh rw18_regress` (Linux dev container, nightly miri ac8310ba64
2026-11-09, `-Zmiri-disable-isolation`) rc 0: `tests::rw18_regress::rw19b_miri_blocklists_load_emit_reads_through_raw
clean`, failing rows 0 (`ci-logs/A92-S3b-miri.log`, the run's rows of `ci-logs/miri-p4.log`; that tracked log was
restored with `git checkout`).

## Checks
`scripts/dev.sh cargo check --workspace --tests` rc 0, no warnings; `scripts/dev.sh cargo fmt --all --check` rc 0;
`python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1856 DEV rows, 293 WITHDRAWN, active 1563, findings
0`); `scripts/count-unsafe.sh` rc 0. All in `ci-logs/A92-S3b-checks.log`.

## Unsafe (scripts/count-unsafe.sh, 7e170c39 -> this commit)
The two outputs are identical: session.rs 269 -> 269 unsafe (277 SAFETY), rw18_regress.rs 69 -> 69, blocklist.rs no
unsafe. TOTAL unsafe 1804 -> 1804, SAFETY 1862 -> 1862. Production delta 0 (booked 0), tests delta 0. The new lines
sit in existing blocks (the reload and set-content blocks stay one block each).

## Records
- `DEV blocklist.108` (blocklist.rs :1252, :1335; upstream blocklist.cc:515, :559): load / update_primary_blocklist
  are quiet; the session callers emit via `emit_changed` (blocklist.107).

## Changed lines of existing tests (D-697)
- tests/rw18_regress.rs:1689-1692 (`rw19b_miri_blocklists_load_emit_reads_through_raw`): `unsafe { (*bl).load(folder
  .as_bytes(), true) };` -> `unsafe { (*bl).load_quiet(folder.as_bytes(), true); (*bl).emit_changed(); }` (4 lines).
  Reason: the S0 Miri call line the design names for S3b (sec. 4, sec. 6): `load` no longer exists; the test now runs
  the S3b form (quiet load, then the emit with only `&Blocklists` live). Assert unchanged.
No test removed; no other test line changed.
