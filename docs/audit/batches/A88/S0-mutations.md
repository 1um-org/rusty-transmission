# RW-19 stage 0: base mutation runs (A88, worker 88-C1)

Base: branch A88-RW19 at 70b1baa3 (= `port` b04c6882 + design docs) with the S0 goldens of
`crates/libtransmission/src/tests/rw18_regress.rs` applied. Each mutation (design r3 sec. 3 / sec. 7) was applied to the
source by a script, the named golden run in the Linux dev container (`scripts/dev.sh cargo test -p libtransmission --lib
<filter>`; the host has no cmake, and a mutated session may crash, so no run was on the macOS host), and the file reverted
with `git checkout -- <path>`; `git status` was clean (only the golden file modified) after each revert.

**Killed 12 of 12.** Every golden passes on the unmutated base (14/14 in `tests::rw18_regress`: 2 rw18 + 12 rw19).

Logs (review S01 MEDIUM-1): the 12 mutation runs and the two base runs are in `ci-logs/A88-S0-mutations.log` (one header
line per run: mutation id, command, rc; full logs, none trimmed); the Miri base runs in `ci-logs/A88-S0-miri-base.log`
(compile lines trimmed, as its header says). None was lost; nothing was re-run.

Failing line = the assert of the committed file that fired (the runs were made before `cargo fmt`; the message text is the
same, the line is mapped to the formatted file).

| mutation | file:line (base) | test that failed | failing line (rw18_regress.rs) and observed value |
|---|---|---|---|
| M1: settings write moved below `blocklist().set_enabled` | session.rs:2281 | rw19_blocklist_set_enabled_observer | 766: records `[(false, true)]`, want `[(true, true)]` |
| M1b: `changed_.emit` moved above the setEnabled loop | blocklist.rs:1225 (+ removed at :1235) | rw19_blocklist_set_enabled_observer | 766: `[(true, false)]` |
| M1d: emit removed from `Blocklists::set_enabled` | blocklist.rs:1234 | rw19_blocklist_set_enabled_observer, rw19_session_set_blocklist_observer, rw19_rpc_session_set_blocklist_observer (also rw19_miri_blocklists_emit_reads_through_raw) | 766, 785, 804: `[]`; 1129: `None` |
| M2: alt-speeds load moved above setSettings__2 | session.rs:5295 (+ removed at :5299) | rw19_session_set_alt_callback_sees_new_limit_old_rpc | 861: `[(100, 9091, true)]`, want `[(111, 9091, true)]` (old speed limit) |
| M2b: rpc-server load moved above the alt-speeds load | session.rs:5298 (+ removed at :5306) | rw19_session_set_alt_callback_sees_new_limit_old_rpc | 861: `[(111, 51413, true)]` (new RPC port) |
| M2c: `settings_ = settings` moved below `set_active__2` in `load` | session_alt_speeds.rs:554 (+ :560) | rw19_session_set_alt_callback_sees_new_limit_old_rpc | 861: `[(111, 9091, false)]` (old is_active) |
| M3: `tr_peerMgrAddTorrent` moved above `init_id` in addTorrent | session.rs:8400 (+ removed at :8409) | rw19_add_torrent_swarm_keyed_by_new_id | 922: "the swarm is keyed by the torrent's id" (`swarm_ptr()` null) |
| M4: `run_for_torrent` in tr_torrentStop replaced by `queue_session_thread` | torrent.rs:4590 | rw19_stop_on_session_thread_is_inline | 952: `Some(true)`, want `Some(false)` |
| M5: the set_location move closure queued | torrent.rs:5402 (+ :5411) | rw19_set_location_on_session_thread_is_inline | 980: `Some(0)` (TR_LOC_MOVING), want `Some(1)` (TR_LOC_DONE) |
| M5b: the TR_LOC_MOVING store removed from set_location | torrent.rs:5391 | rw19_set_location_off_thread_stores_moving | 1014: `-1`, want `0` (TR_LOC_MOVING) |
| M6: the tr_torrentVerify closure queued | torrent.rs:6080 (+ :6128) | rw19_verify_on_session_thread_is_inline | 1047: `(STOPPED, STOPPED)`, want `(STOPPED, CHECK_WAIT)` |
| M7: rpcNotify moved above the setter loop in sessionSet | rpcimpl.rs:2098 (+ removed at :2109) | rw19_rpc_session_set_notifies_after_setters | 1100: `[false]`, want `[true]` |

Site mutations M1c, M1e, M1f (S3), M5c (S4) and M1g (S6) run on their stage commits.

## Miri (base)
`scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly MIRI_ONLY=rw19_miri bash /w/scripts/miri.sh
rw18_regress` (miri.sh's own body, run in the dev container under `timeout 570`; nightly-2026-11-10, miri 0.1.0
ac8310ba64). Both tests end in the expected Stacked Borrows error on the base (evidence of the UB S3 removes):
- rw19_miri_blocklists_emit_reads_through_raw: "not granting access to tag .. because that would remove [Unique ..]
  which is strongly protected (i.e. it is in use as a function argument)" at rw18_regress.rs:1123 (the observer's
  `(*bl).num_rules()`; the protected tag is `set_enabled(&mut self)`).
- rw19_miri_alt_load_mediator_reads_owner: the same error at rw18_regress.rs:1149 (the mediator's
  `(*owner).speed_limit(TR_UP)`; the protected tag is `load(&mut self)`).
Log: `ci-logs/A88-S0-miri-base.log`. After S3 both must be rc 0 under the same command.
