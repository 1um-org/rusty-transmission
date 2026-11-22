# A105 unit record: RS-01 pass 1, RS-04 getters rest, RS-05 rest items 2 and 5

COORD 105, worker 105-P1. Booking form D-685. Decisions D-11100 (clippy narrow allow) and D-11101 (pass 1 summary).

## Scope

- RS-01 pass 1 (lint hygiene, unsafe_op_in_unsafe_fn and utils/daemon clippy).
- RS-04 getters rest: `name`, `file_subpath`, `webseed` return `&[u8]`.
- RS-05 rest items 2 (user agent from the version macro) and 5 (`tr_direction` as a real enum).
- Code base e6f81dcc (A91 tip, code 3d05d338). Head 609f66ce.
- Commits: `git log --oneline e6f81dcc..HEAD`

```
609f66ce A105: rustfmt
56414636 A105: DEV rows version.001, transmission.002; userAgent comment (105-RV2)
99dc9a5a A105: RS-01 pass 1 lint-on evidence (I2)
51e685e9 A105: remote.rs apply_set_opt comment fix
28234f03 A105 G6b: RS-05 item 5, tr_direction as a real enum (+ resume_test.rs:956 forced call form, OWNER D-647)
43252ca9 A105 G6c: user agent from concat! of the version macro; drop the const-loop static; test in tests/
f646a317 A105 G6a: tr_torrent name/file_subpath/webseed return &[u8]; userAgent built from TR_NAME and SHORT_VERSION_STRING
8205bbaa A105: RS-01 pass 1 review fixes (105-RV1)
ff7ed8f5 A105 I1: RS-01 pass-1 integration logs
393d026c A105 G5: fix RS-01 clippy hits in utils edit/remote/show and tr_assert
6a884a5d A105 RS-01 pass 1 (G4): unsafe blocks in peer_mgr.rs, rw18_regress.rs
516a1ef0 A105 RS-01 pass 1: unsafe blocks in port_forwarding.rs, shim/slice.rs, shim/strings.rs
d7c85c96 A105 RS-01 pass 1: tr_utp.rs unsafe blocks inside unsafe fns
ef81c7f5 A105 G1: RS-01 pass 1, unsafe blocks in peer_msgs.rs unsafe fns
35609fe9 A105: RS-04 getters and RS-05 items 2/5 map
32021b9e A105: RS-01 lint scan hit list on e6f81dcc
```

## RS-01 scan (RS-01-hits-summary.md)

Source: `docs/audit/batches/A105/RS-01-hits-summary.md` (scan at e6f81dcc), with `RS-01-hits.txt`, `RS-01-scan-check.log`, `RS-01-scan-clippy.log`.

- `unsafe_op_in_unsafe_fn`: 333 hits.
- `unused_must_use`: 0. No `Result` site to rule on, so the list is empty.
- `static_mut_refs`: 0. The allow is stale and is removed in pass 2.
- `unused_unsafe`: 0.
- utils and daemon clippy: 80 hits, of which `needless_return` is 59. `needless_return` stays a narrow allow (D-11100, OWNER accepted). Other clippy hits in the scan: 2 `unused_unit` in `tr_assert.rs` (libtransmission, not utils/daemon).
- Total: 415 = 333 unsafe_op + 82 clippy (80 utils/daemon + 2 tr_assert).

Note: the brief gave 84 for utils/daemon clippy. The scan file gives 80 (82 counting tr_assert). The per-file table in the summary sums to the same totals, so the brief figure is most likely a counting slip. The record uses 80.

## Booking under D-685

Counts from `scripts/count-unsafe.sh` on the base snapshot (`git archive e6f81dcc crates`) and on the head. Output in the worktree files `cu-base.txt` and `cu-head.txt`. Only the five changed files differ.

"Lint blocks" are the blocks added for `unsafe_op_in_unsafe_fn` inside existing unsafe fns. "Everything else" = after - before - lint blocks, which must be 0 or negative.

| file | unsafe before | unsafe after | lint blocks | everything else | SAFETY before -> after |
|---|---:|---:|---:|---:|---|
| crates/libtransmission/src/peer_msgs.rs | 32 | 76 | +44 | 0 | 37 -> 80 |
| crates/libtransmission/src/tr_utp.rs | 9 | 37 | +28 (26 + 2 from the review fix splitting one block; the closure's own pre-existing block kept) | 0 | 10 -> 37 |
| crates/libtransmission/src/port_forwarding.rs | 9 | 24 | +15 | 0 | 9 -> 24 |
| crates/libtransmission/src/peer_mgr.rs | 176 | 190 | +14 | 0 | 181 -> 195 |
| crates/libtransmission/src/tests/rw18_regress.rs | 90 | 95 | +5 | 0 | 90 -> 95 |
| crates/libtransmission/src/shim/slice.rs (not counted by count-unsafe) | raw keyword 3 | raw keyword 5 | +2 | 0 | not counted |
| crates/libtransmission/src/shim/strings.rs (not counted by count-unsafe) | raw keyword 5 | raw keyword 6 | +1 | 0 | not counted |
| **TOTAL (count-unsafe)** | **1969** | **2075** | **+106** | **0** | 2028 -> 2132 |

Checks:
- Per-file diff of count-unsafe output: exactly the five rows above change; the TOTAL line goes 1969 -> 2075, matching the brief.
- Lint blocks sum: 44 + 28 + 15 + 14 + 5 = 106. Everything else = 0 in every row.
- The shim rows use a raw keyword grep (includes comment words), not the script; the delta +3 agrees with the brief.
- SAFETY column: the SAFETY delta is +104, not +106. The 2-line gap (peer_msgs.rs +44 unsafe vs +43 SAFETY; tr_utp.rs +28 vs +27) was not traced. count-unsafe exits 0, so every unsafe block has a SAFETY note above it.

## Files fixed in pass 1

Lint-on evidence: `ci-logs/RS01-A105-i2-check.log` and `ci-logs/RS01-A105-i2-clippy.log`. Neither contains a hit in the pass-1 files (peer_msgs.rs, tr_utp.rs, port_forwarding.rs, peer_mgr.rs, tests/rw18_regress.rs, shim/slice.rs, shim/strings.rs). Hits that remain in those logs are in pass-2 files (session.rs:6444 and others).

Utils clippy fixes (G5, commit 393d026c, list in its message and diff): `edit.rs`, `remote.rs`, `show.rs`, and `tr_assert.rs` (unused_unit). Review fixes: 8205bbaa (105-RV1, 2 must-fixes); 51e685e9 comment fix; 56414636 DEV rows and comment (105-RV2).

Test evidence: `ci-logs/RS01-A105-i2-test.log`: libtransmission 454 passed, 0 failed, 2 ignored. `ci-logs/RS01-A105-i2-utils-test.log`: 13 passed, 0 failed.

## Pass 2 list (what each still needs)

Each item still needs its own change after RW-31f:

- `unsafe_op_in_unsafe_fn`:
  - peer_io.rs 112
  - session.rs 45
  - session_thread.rs 15
  - timer_ev.rs 9
  - tr_dht.rs 4
  - src/tests/dht_test.rs 4
  - crates/daemon/src/daemon.rs 1 (plus clippy: needless_return allowed narrowly, 2 needless_borrow, 1 reserve_after_initialization)
- Crate roots:
  - tools/gen-mods/gen_mods.py and the generated libtransmission lib.rs: drop `allow(unused_must_use)`, drop `static_mut_refs` from the allow, make `unsafe_op_in_unsafe_fn` warn.
  - crates/utils/src/lib.rs and crates/daemon/src/lib.rs: same, plus drop `unused_unsafe`, narrow `clippy::all` to `allow(clippy::needless_return)`; fix deprecated_cfg_attr (4 in utils lib.rs, 2 in daemon lib.rs).
- `tr_direction` users in pass-2 files: none need a change (map `docs/audit/batches/A105/RS-0405-map.md`).

## RS-04 getters (rest)

`name`, `file_subpath`, `webseed` now return `&[u8]` (commit f646a317). Lines: torrent.rs 3959, 7831, 7921; rpcimpl.rs 594, 799; resume.rs 356, 694, 696; inout.rs 260. Granted by OWNER D-647.

Evidence: `ci-logs/RS01-A105-i2-test.log` (454 passed, 0 failed, 2 ignored).

## RS-05 items 2 and 5

- Item 2 (user agent): built from the macro `tr_short_version_string` in `crates/libtransmission/src/version.rs` (DEV version.001). Commit 43252ca9. Test: `tests::a105_user_agent_test::a105_user_agent_is_name_slash_short_version` (file `tests/a105_user_agent_test.rs`). The brief named it `tests::a105_user_agent_test`; the full path is as given here.
- Item 5 (`tr_direction`): real enum (DEV transmission.002). Commit 28234f03. 12 `.0 as usize` lines removed. Test: `tests::rs05_direction_enum::tr_direction_values_and_aliases` (the brief named `tests::rs05_direction_enum`).
- Changed existing test line (forced call form, OWNER D-647): `crates/libtransmission/src/tests/resume_test.rs:956`, `d.0` -> `d as u8`, same output. Reason: the enum has no `.0`.

## Reviews

- 105-RV1: 2 must-fixes applied in 8205bbaa.
- 105-RV2: tags and DEV rows applied in 56414636. The `_` arm in peer_msgs.rs stays: the crate root allows `unreachable_patterns`, so there is no warning.
