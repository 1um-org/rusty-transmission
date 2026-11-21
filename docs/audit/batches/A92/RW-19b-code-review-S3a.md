# RW-19b code review S3a (A92, reviewer 92-R3 opus)

Commits: 4a8d66d3 (S1 review notes N1, N2, N4) and 761c16f7 (S3a, item 35). Against `RW-19b-design.md` r3 sec. 3.2,
sec. 5 row 3a, sec. 6, and `RW-19b-S3a-note.md`. Worktree `target/wt/A92-rev` at 761c16f7.

## Verdict: ACCEPT (code), with F1 to land before or in S3b

The S3a code is correct and matches the design form statement for statement. F1 is a test gap S3a exposes (no test
pins that tr_sessionInit loads the blocklist folder at all); it needs a test file outside S3a's range, so it goes in S3b
(which already holds tests/rw18_regress.rs and rewrites the same init line) or in a small follow-up commit.

## Checks

1. **No `&mut tr_session` across the emit.** The closure (session.rs:4940-4947): `initImpl_head(&mut self)` ends with its
   statement and returns `RecursiveRawGuard`, which owns an `Arc` clone of the mutex and borrows nothing
   (`session_lock`, session.rs:2029). `blocklist_enabled(&self)` (:2296) is a shared reborrow that ends before the load.
   `(*session).blocklists_.load(&(*session).blocklist_dir_, ..)` forms `&mut Blocklists` (field place, `blocklists_:
   Blocklists` inline, :3709) and `&Vec<u8>` (other field, :3743): disjoint, no whole-session reference. The only
   `changed_` observer at init is the peer manager's (peer_mgr.rs:3697); `on_blocklists_changed(&self)` (:3808) reads
   `(*self.torrents_)`, another field; at init the table is empty, so it never reaches `&*self.blocklists_` (:3835).
   The version log, setSettings (raw receiver) and tr_utp_init are unchanged in kind. No other re-entry on the moved
   path (load_folder only logs and does file IO).
2. **Order of effects identical.** Base: lock, TR_ASSERTs, trace log, SIGPIPE, tr_logSetQueueEnabled, [getter, load +
   emit, version log] in the head, return guard, then setSettings, tr_utp_init, drop(guard), done. Now: the same with the
   bracket moved to the caller right after the head returns. Getter still evaluated before the load (session.253 stands).
   Load still after tr_logSetQueueEnabled, so its log lines are queued as before. Same guard span (the head's guard is
   held from the head's first statement to `drop(lock)`), same version text (only occurrence, :4947), `done` still sent
   after the guard drops. `initImpl_head` has one caller (:4940); no test calls it.
3. **Unsafe.** No `unsafe` token added or removed; the new lines sit inside the closure's existing block, whose `//
   SAFETY:` was extended to name the load. Nothing moved into a helper. Production Δp 0 as booked.
4. **`//|` lines.** `git diff 4a8d66d3 761c16f7 -- crates | grep '^[-+]//|'` prints nothing: none moved or changed.
5. **CORRECTION session.610** (DEVIATIONS.md:2285): accurate (head end, statements, place, guard, order; `//|` lines
   kept). 2-field form as `CORRECTION session_alt_speeds.007`. DEV session.253/255 still hold in substance.
6. **L2.** No assert, unwrap or RefCell borrow added on the session thread.
7. **4a8d66d3.** `#[must_use]` on `update_scheduler` and `check_scheduler_decide_` (both return `Option<bool>`; every
   caller uses the value, check clean per commit message); `/// # Safety` on `set_active__2` sits above the `// SAFETY:`
   line, which stays directly above the `unsafe fn`. S1 note N4 line is a plain record. No behaviour change. OK.
8. **Evidence.** Coder logs: `ci-logs/A92-S3a-before.log` / `-after.log` both `357 passed; 0 failed; 2 ignored`, same test
   names (sorted `test .. ok` lists identical). Reviewer run (container, heavyA3): `scripts/dev.sh cargo test -p
   libtransmission --lib -- blocklist rw19 rw18` rc 0, `37 passed; 0 failed`, G1a-c and G35a-b ok.

## Findings

**F1 (test gap, required before S3b lands).** Site mutation M35f = delete the init load line
`(*session).blocklists_.load(&(*session).blocklist_dir_, blocklist_enabled_now);` (session.rs:4945) survives every
stage filter: `scripts/dev.sh cargo test -p libtransmission --lib -- blocklist rw19 rw18 rpc session` rc 0, `133 passed;
0 failed` (reviewer run, `target-r3-mut.log` in this worktree, uncommitted). S3a moved this line and S3b rewrites it
(`load_quiet` + `emit_changed`), so a drop must be caught. Add, appended to `tests/rw18_regress.rs` (additions only;
file preparation before the session is not a step, sec. 4):
```rust
// G35c: tr_sessionInit loads the blocklist folder (initImpl's `blocklists_.load`, moved to the init closure by S3a).
// Kills: at S3a M35f (the init load line removed from tr_sessionInit's closure: 0 rules).
#[test]
fn rw19b_init_loads_blocklist() {
    let _g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let dir = fresh_dir("rw19b-g35c");
    std::fs::create_dir_all(format!("{dir}/blocklists")).unwrap();
    std::fs::write(format!("{dir}/blocklists/level1"), "10.5.6.7/8\n").unwrap();
    let port = free_port();
    let session = tr_sessionInit(dir.as_bytes(), false, &base_settings(&dir, port));
    let _ = rw18_trace::take(dir.as_bytes());
    let fx = Fx { dir, session, port };
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread; the closure only reads
    let got = rw19_on_session(fx.session, move || unsafe { tr_blocklistGetRuleCount(&*(sp as *const tr_session)) });
    assert_eq!(got, Some(1), "the init load read the blocklist folder");
    rw19_stop(fx, saved);
}
```
Verified by the reviewer (temporary edit, reverted with `git checkout`): at 761c16f7 `1 passed` rc 0
(`target-r3-g35c.log`); with M35f rc 101, `left: Some(0) right: Some(1)` (`target-r3-g35c-mut.log`). At S3b run M35f
on the S3b form too (drop `load_quiet`). Δt +1 (the test's `unsafe` block).
Orderings S3a could change need no further golden: load vs setSettings is not observable (load takes the default
`blocklist_enabled` either way and setSettings__2 then sets the configured flag, :5547-5553; the only init observer sees
an empty table), and load vs the version log is visible only in the process-global log queue (cross-test, not a stable
golden); both are confirmed by the diff (check 2).

**F2 (comment, stale; optional).** session.rs:5279-5280 still says setSettings and tr_utp_init run "right after this
head returns"; they now run after the blocklist load and version log. Change to: `// [deviation: session.610]
setSettings(settings, true) and tr_utp_init run in tr_sessionInit's session-thread` / `// closure, on the root pointer,
after the blocklist load and the version log, before the head's guard is dropped.` (f3c2ce21 :5264-5265, just outside
the S3a range: do it in S3b, whose session.rs range also does not cover it, or with an inflight line.)

**F3 (record; note text).** The head's doc comment edit (session.rs:5236-5239 = f3c2ce21 :5221-5223) lies 3 lines
above the published S3a range `session.rs(5224-5262)`. Comment-only and required by the change, but the S3a note says
"No edit outside the list was forced". Add to RW-19b-S3a-note.md under Form: `The head's [deviation: session.610] comment
(f3c2ce21 :5221-5223, 3 lines above the S3a range) was updated to name the moved steps; comment only.`

**N1 (residual, not an S3a defect).** S3a removes the protector conflict only. The peer manager's stored
`torrents_`/`blocklists_` pointers are taken with `addr_of_mut!` on `this` inside tr_session::new (peer_mgr.rs:4014,
session.rs:8400) before the Box round-trip and the head's whole-session `&mut self` retag; whether their tags are still
valid when the init emit reads `(*self.torrents_)` is not established (no Miri covers tr_sessionInit). Same class as C7;
home with C7/S5 provenance, no S3a change.
