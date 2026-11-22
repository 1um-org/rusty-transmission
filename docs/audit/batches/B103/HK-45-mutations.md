# HK-45 mutation table (COORD 111, worker 111-F1)

Runner: `scripts/hk45-mutations.sh` (committed; in the Linux dev container, project swb, image rusty-transmission/dev:latest):
`scripts/dev.sh bash /w/scripts/hk45-mutations.sh [BASE] [ids...]`. Per mutation it copies the source file aside, applies the edit (checked to
match exactly once), runs `cargo test -p libtransmission --lib -- tests::rw18_regress::<filter>`, restores the file (cmp-checked) and records
KILLED when rc != 0 with a `test result: FAILED` line and no compile error. Summary: `ci-logs/B111-hk45-mutations.log`; per mutation
`ci-logs/B111-hk45-mut-<id>.log` (+ `.rc`, `.diff` = the applied edit). `git status` showed only the granted files modified after every chunk.

The base mutations of `docs/audit/batches/A88/S0-mutations.md` and A92 (`ci-logs/A92-S0-mutations.log`, `A92-S1-mutations.log`, `A88-S4-mutations.log`)
name code that moved in RW-19 S3/S4/S6, RW-19b S1/S7a; each is re-expressed on the current code (same behaviour change, same killing golden;
the edit is in the `.diff`). Mutations recorded for the other touched tests: none. The RW-31c goldens (10, touched in rw31c_peer_io.rs) have no named
mutation anywhere in docs/audit/batches/B94 (RW-31c-design.md, W3-notes.md, GATE.md: no "mutation"/"killed" text) or in ci-logs; their
protection is the ASan group and the tests' own assertions, which are unchanged.

BASE (unmutated, new test file): `tests::rw18_regress::` 45 passed, rc 0 (`ci-logs/B111-hk45-mut-BASE.log`).

| id | what (current code) | test run | result | log |
|---|---|---|---|---|
| M2 | alt-speeds load moved above setSettings__2 (session.rs setSettings) | rw19_session_set_alt_callback_sees_new_limit_old_rpc (G2) | KILLED rc 101 | ci-logs/B111-hk45-mut-M2.log |
| M2b | rpc-server load moved above the alt-speeds load | G2 | KILLED rc 101 | ci-logs/B111-hk45-mut-M2b.log |
| M2c | `settings_ = settings` moved below the forced set_active__2 in alt-speeds load | G2 | KILLED rc 101 | ci-logs/B111-hk45-mut-M2c.log |
| M5 | set_location move closure queued (queue_session_thread) instead of inline | rw19_set_location_on_session_thread_is_inline (G5) | KILLED rc 101 | ci-logs/B111-hk45-mut-M5.log |
| M5c (= M5b) | TR_LOC_MOVING store removed in set_location_by_id (the caller's thread store; this is the site of the recorded M5b since RW-19 S4, see below) | rw19_set_location_off_thread_stores_moving (G5b) | KILLED rc 101 | ci-logs/B111-hk45-mut-M5c.log |
| X1 (extra) | TR_LOC_MOVING store removed in set_location_in_session_thread (torrent.rs:5412, the move_from_old_path=true store) | rw19_g5c_set_location_move_from_old_path_true (G5c, added by the OWNER ruling; FILT[X1] in the script now names it) | KILLED rc 101 by rw19_g5c_set_location_move_from_old_path_true (observer left [-1], right [0]); before G5c: not killed, rc 0, no golden passed true (ci-logs/B111-hk45r-mut-X1.log) | ci-logs/B111-hk45g-mut-X1.log, .diff; BASE rc 0, 46 passed: ci-logs/B111-hk45g-mut-BASE.log |
| M7 | rpcNotify (SESSION_CHANGED) moved above the setter loop in sessionSet | rw19_rpc_session_set_notifies_after_setters (G7) | KILLED rc 101 | ci-logs/B111-hk45-mut-M7.log |
| M32a | set_weekdays: field write below update_scheduler | rw19b_ (G32a, G32b, G32c + a Miri-shape test) | KILLED rc 101 | ci-logs/B111-hk45-mut-M32a.log |
| M32b | tr_sessionSetAltSpeedDay: scheduler apply removed | rw19b_ | KILLED rc 101 (G32a, G32b, G32c) | ci-logs/B111-hk45-mut-M32b.log |
| M32c | tr_sessionUseAltSpeed's set_active queued | rw19b_ | KILLED rc 101 (G32b, G32c) | ci-logs/B111-hk45-mut-M32c.log |
| M32d | tr_sessionUseAltSpeed reason User -> Scheduler (by_user false) | rw19b_ | KILLED rc 101 (G32b, G32c) | ci-logs/B111-hk45-mut-M32d.log |
| M32e | scheduler record write removed in check_scheduler_decide_ | rw19b_ | KILLED rc 101 (G32c) | ci-logs/B111-hk45-mut-M32e.log |
| M32f | check_scheduler call removed from on_now_timer | rw19b_ | KILLED rc 101 (G32c) | ci-logs/B111-hk45-mut-M32f.log |
| M32g | scheduler apply removed at on_now_timer | rw19b_ | KILLED rc 101 (G32c) | ci-logs/B111-hk45-mut-M32g.log |
| M32h | load's forced set_active__2 above update_scheduler | rw19b_ | KILLED rc 101 (G32d) | ci-logs/B111-hk45-mut-M32h.log |
| M32i | scheduler apply moved below the forced call in load | rw19b_ | KILLED rc 101 (G32d) | ci-logs/B111-hk45-mut-M32i.log |

**All recorded mutations killed, and X1 is now killed too by the new golden G5c (`rw19_g5c_set_location_move_from_old_path_true`; see HK-45-note.md).** The paragraph below is the history before G5c. The recorded M5b (docs/audit/batches/A88/S0-mutations.md:29: "the TR_LOC_MOVING store removed from set_location", base torrent.rs:5391, the caller-thread store in
set_location) moved with RW-19 S4 into `set_location_by_id`, which is the site of M5c (ci-logs/A88-S4-mutations.log:6-7: "M5c ... TR_LOC_MOVING store removed from set_location_by_id", killed, only by its golden G5b).
So M5b = M5c since S4, and M5c is killed. The other store, torrent.rs:5412 in `set_location_in_session_thread` (the `move_from_old_path=true` branch), is an extra mutant X1 that no golden reaches (no
golden passes `true`); it survives the new tests and the unchanged HEAD tests alike (rc 0: `ci-logs/B111-hk45-mut-M5b-HEADtests.log`), not a regression of this unit. History: the first run of this table
(F1) labelled that :5412 mutant "M5b" and counted it as "equivalent"; `ci-logs/B111-hk45-mutations.log` therefore has three M5b lines (new tests, HEAD tests, new tests again; all rc 0), and `ci-logs/B111-hk45-mut-M5b.log`
is the :5412 mutant on the new tests. The script id is now X1 (`ci-logs/B111-hk45r-mut-X1.log`).
