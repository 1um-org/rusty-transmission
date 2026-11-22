# C100 rebase onto A105 (worker 104-R1, COORD 104, 2026-11-22)

`git rebase --onto 3a2f1ce3 34b6d4e3 C100-R`: 59 commits of C100-S5 (8e55e9fe, base 34b6d4e3) onto the OWNER's
final base 3a2f1ce3 (A105: RS-01 pass 1 + getters + `tr_direction` enum, on A91 3d05d338, on B101 9cfddafc).
Rebased chain head e5f44d33 (= 8e55e9fe), plus one fix-up commit 2dab28b7 and the records/logs commit.

## Conflicts (4 hunks in 4 commits; all mechanical)

| # | commit (old) | file | hunk | choice | reason |
|---|---|---|---|---|---|
| 1 | aec7307a D-10600 | DECISIONS.md | ~1034, after D-10411 | both sides kept: base's D-10700..D-10706, D-10800..D-10804, D-11100, D-11101 (14 lines) then ours D-10600 (1 line) | append-only record; no duplicate D- id (checked over the whole file) |
| 2 | afb5d286 S4c | crates/libtransmission/src/session.rs | `new_with_rpc_func`, the constructor's `unsafe` block (~8075 now, 8499 before) | our two added lines (the S4c registry comment and `register_session_loop(this as usize, ...)`) kept; base's removal of `(*this).torrent_queue_mediator_ = tr_session__QueueMediator::new(this);` kept (not reintroduced) | B101 RW-19c S2 removed the field (per-call queue mediator); that line was only context of our hunk. Our registry registration still runs first in the block, before anything can queue, as the design requires. No test touched |
| 3 | e68d4d60 S5 DEVIATIONS | DEVIATIONS.md | ~2391, after `CORRECTION webseed.013` | both sides kept: base's 9 rows (transmission.001/.002, version.001, peer_mgr.300/350/351/401/403 corrections, torrents.003) then our 19 CORRECTION rows | append-only record |
| 4 | 7f3c4c42 S5 PLAN | docs/audit/PLAN-units-bugs.md | ~622, after BUG-94 | both sides kept: base's BUG-94 A91 status line and the BUG-96 entry, then our BUG-95 entry | append-only plan entries, different units |

Auto-merged without conflict (both sides touched): tests/dht_test.rs, tests/mod.rs, tr_dht.rs, session.rs (other
hunks), PLAN-units-rewrites.md, PLAN-units-rustify-dc.md. No `cfg!(miri)` early return present after the merge.

## Post-rebase fixes (commit 2dab28b7)

- DEV id collision: B101 created `DEV session.615` (per-call QueueMediator, session.rs:554); C100 S5b had also
  created `DEV session.615` (SessionLoops for queue/run/unique_lock). devcheck would flag a duplicate DEV. Ours is
  renumbered to `session.616` (next free id) in the anchor comment (session.rs:1590, comment only), the DEVIATIONS row,
  and RW-31f-unit-record.md sec. 9 (2 lines). The row's line field is re-located to the rebased lines 1591, 1604, 1666
  (was 1945, 1958, 2020; the base removed about 350 lines above them). Row text unchanged.
- PLAN-units-rewrites.md: the C100 add-line from RW-31f-unit-record.md sec. 8 placed as the last line of B101's RW-19c
  entry ("- Adds (C100, D-10600 Q1): ..."), joined to one line.

## Duplicate checks (after the rebase)

- DECISIONS.md: no duplicate `- D-` id.
- DEVIATIONS.md: duplicate ids only among CORRECTION lines (inout.003, peer_io.111, session.453/459, torrent.557/590,
  web.010/017/027, web_utils.001, webseed.010/013), the same set as on 3a2f1ce3 and on 8e55e9fe (repeated corrections
  are allowed); the one new DEV duplicate (session.615) fixed as above. devcheck 0 findings.
- LEDGER.csv, UPSTREAM_BUGS.md, PLAN-units-*.md: no new duplicate lines.

## Identity check

- `git range-diff 34b6d4e3..8e55e9fe 3a2f1ce3..C100-R` (ci-logs/C104-R-rangediff.log): 47 `=`, 3 `!` (afb5d286: the
  conflict 2 context; e68d4d60 and 7f3c4c42: only the context lines of conflicts 3 and 4), 3 unpaired `<`/`>` pairs
  (aec7307a, 0579be2a, da82f1fb: DECISIONS.md one-line appends whose context changed; their added lines are
  byte-identical to the originals, checked with `git show` +/- lines), and `> 60` = the fix-up commit 2dab28b7.
- `diff <(git diff 34b6d4e3 8e55e9fe -- crates scripts tools Cargo.toml Cargo.lock .cargo) <(git diff 3a2f1ce3 C100-R -- ...)`
  (ci-logs/C104-R-owndiff.log, made at 2dab28b7): only index hashes and hunk offsets, the conflict 2 context (the
  removed mediator line, base's `alt_speeds_` lines), and the one changed line `[deviation: session.615]` ->
  `[deviation: session.616]`. No other code difference.

## Checks on the rebased head (logs in ci-logs/C104-R-*)

build rc 0 (0 warnings); fmt --check rc 0; clippy -D warnings rc 0; line-check rc 0 (148 translated files OK, self-test
good/altered as expected); devcheck 0 findings; count-unsafe rc 0, TOTAL unsafe=2142 SAFETY=2202 (base 2075, +67);
path split (`tests/` in path) production 1220 + tests 922 (base 1243 + 832: -23 / +90; the unit record counts in-file
test modules as tests: -38 / +105). Tests: --lib rw31f 100 passed; session_thread filter set (session_thread,
SessionThread, rw31f_s4c, rw31fS4c, as S4c) 39 passed (37 + B101's 2 rw19c tests); -p daemon 29 passed; --lib dht_test
21 passed (incl. both BUG-96); --lib announcer_udp 25 passed; --lib lpd 15 passed (3 ignored). Miri BUG-96: S4d-record.md
"Part 2 result". Load 4-12 throughout; disk 53-58 GiB free.
