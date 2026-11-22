# RW-19d code review (107-RC19d, opus, read only, no builds)

Reviewed: branch A106-C19d, `git log d55e5221..18a879c2`: tests 0dacff0a, group A db97187c, group B 385e764e, T model 4e823735,
records cd9c61ea, logs 18a879c2. Inputs: RW-19d-design.md (2852be97), RW-19d-design-review.md (3994031c), D-19062,
handover/worker-107-C19d.md, C19d-count-booking.txt, the C19d-*.log files. Line numbers are at 18a879c2 unless a line says otherwise.

## Verdict: ACCEPT WITH CHANGES

The code does what D-19062 rules. Every changed receiver is narrowed or made raw as designed. J and K take the lock before the
`&mut` is formed. restart_timer has one block per operation. The booking is +6 production and +13 tests, and it matches the
script. H1 fails on base for the stated reason. The Miri results are reported honestly. The S4 contract is in its closed form
with the design-review corrections. The changes are MUST 1 (record) and MUST 2 (landing order). MUST 1 comes from the M5 answer
below: M5 models production code that has UB today, and that UB is wider than the rest the record names.

## M5: does it model production UB today? Yes
M5 (rw19d_model.rs:170-196) models thread S holding a protected whole-object `&Sess` without the lock while thread W writes a
field by place under the lock. Its own comment names W as "the daemon thread's tr_torrent::init adding a bandwidth group".
Production has exactly this pair today, in the daemon with a watch dir:
- **W, the daemon main thread, under the session lock:** daemon.rs:359 calls `tr_torrentNew`, which runs `tr_torrent::init`
  (torrent.rs:5235-5246, lock taken in init_dirs_). The writes into the session's inline bytes are:
  - session.rs:8337 `(*this).torrents_.add(tor)` (a Vec push);
  - session.rs:8341 `(*this).torrent_queue_.add(..)`;
  - session.rs:7188 and 7204, getBandwidthGroup's `&mut (*this).bandwidth_groups_` and `groups.push`;
  - torrent.rs:5173 `(*session).announcer_.as_mut()` (a Unique retag of the field).
- **S, the session thread, without the lock, holding a protected `&tr_session`:** these are the forms this unit
  introduces or keeps:
  - **tr_utp.rs:297** `(*session).allowsUTP()`. The `&self` is a protected argument while allowsUTP blocks at
    session.rs:6964 on the session lock. When the daemon thread holds that lock in init, the overlap is forced, not
    just possible.
  - net.rs:2047 `tr_netAccept(session: &tr_session)`, from session.rs:4194;
  - net.rs:1777 `tr_net_open_peer_socket`, from peer_io.rs:1074 and 1307;
  - session.rs:3723 `update_bandwidth(&self)`, from the alt-speed closure at session.rs:5953-5960;
  - session.rs:7823 `verify_remove(&self)`, from set_location_in_session_thread.
- **The reverse direction** is the rest the record names. The daemon thread holds shared whole-object retags
  (torrent.rs:4990, a protected argument of `tr_sessionIsIncompleteDirEnabled`; torrent.rs:5001, 5030, 5051 and 6985
  `session_ref()`; daemon.rs:57 `SessionRef::as_ref`, used at 82, 334 and 920). Meanwhile the session thread writes
  fields without the lock, for example session.rs:4930 `session_stats_.save_if_dirty()`.
- **Not a regression.** Before this unit, the S side formed a whole-session `&mut`, which is the M1 shape and worse.
  The UB is older than RW-19d. It is UB under SB and TB, as C19d-miri-ignored.log shows for M5.
- **It is not in the record.** The record (PLAN-units-rewrites RW-19d "Rests" and DEV session.625) names only the
  daemon-side shared borrows (torrent.rs:6985 and daemon.rs:82/334/920) as M5's production counterpart. It misses the
  session-thread side, and it misses torrent.rs:4990, 5001, 5030 and 5051. **This is a finding for the COORD** (rule 12;
  not numbered here).

## MUST
1. **Record the M5 rest in full** (PLAN-units-rewrites.md RW-19d "Rests"; DEV session.625's "Rest" sentence). Name both
   directions with the lines above:
   - the session thread's unlocked protected `&tr_session` (tr_utp.rs:297, net.rs:1777/2047, session.rs:3723/7823)
     against the daemon thread's locked field writes (session.rs:8337, 8341, 7188/7204; torrent.rs:5173), reached from
     daemon.rs:359;
   - the daemon side's shared retags, adding torrent.rs:4990, 5001, 5030 and 5051 to 6985.

   State that this is UB under SB and TB today in the daemon with a watch dir, that it is older than this unit, and
   that the COORD gives it a home. The S4 contract text needs no change: it speaks only of clamp's read, and that
   statement holds.
2. **Landing order with C100 (BUG-100) and C102 (BUG-101/102): the contract's last sentence must match the state at
   landing.**
   - `git merge-tree --merge-base=d55e5221 A106-C100 A106-C19d` merges session.rs with no conflict. The result keeps
     "remain open as BUG-101 ... and BUG-100 (`Box::from_raw` in tr_sessionClose before the web_ join)" at
     session.rs:681-683. C100's own contract edit (0fe29f28) beside it already describes the close path that BUG-100
     changes.
   - Whichever of RW-19d and BUG-100/BUG-101 lands second rewrites that sentence to the design sec. 5 form ("closed by
     BUG-101 and BUG-100 (commits)"), and amends CORRECTION session.620 to match.
   - **C102 and C98:** their bases (d0e7acab, d3b104db) are older than S4. The only session.rs conflict, with C19d's
     changes applied onto either tip, is the whole S4 block (session.rs:663-716), which those branches do not have. That
     is a base gap, not an overlap with RW-19d's lines. Once they rebase onto d55e5221 or later, the other C19d hunks
     (closeImplPart2 6577-6585, on_save_timer 4930, the ctor untouched) auto-merge.
   - DEVIATIONS.md conflicts with all three branches: an append conflict, keep both sides. The DEV ids do not collide:
     C100/C102 use session.617-622 and 626; C19d uses 623-625.

## SHOULD
1. **tr_utp.rs:296-297: take the lock first in the existing block**:
   `unsafe { let _l = tr_session::unique_lock(session); (*session).allowsUTP() }`.
   - This removes the forced M5 overlap at its strongest point: no protected `&tr_session` exists while the thread
     waits for the lock.
   - It is the same lock allowsUTP already takes (session.605), taken earlier, as J does. It costs 0 unsafe, it is
     re-entrant from tr_utp_init (under initImpl's lock), and it adds no edge.
   - It needs a DEV amendment to tr_utp.013.
2. **The SAFETY texts of J (session.rs:5648-5649) and K (7305-7307) overclaim.** "so no other thread uses the session
   while it lives" is not true as written:
   - the session thread's unlocked shared paths and the daemon's `SessionRef::as_ref` do not take the lock;
   - K has no thread contract, and its callers (tests only) run on the test thread.

   Write instead: "no other thread that takes the session lock uses the session; unlocked readers are the RW-19d rests;
   a caller off the session thread makes its own claim (tests only)".
3. **rw19d_regress.rs:122 (N1) forms `&mut *s` over the whole session without the lock** on the session thread while
   the hammer thread runs clamp. That is the M1 shape the unit removes. Move the call before `std::thread::spawn` at
   line 107, or take `tr_session::unique_lock(s)` around it. This is the worker's own new file.
4. **session.rs:7184: `pub unsafe fn getBandwidthGroup<'a>(..) -> &'a mut tr_bandwidth`.** The lifetime is now
   unbounded; before, it was bound to `&mut self`. Two calls with the same name yield two `&mut` to one group. Use
   `/// # Safety` doc text, as addTorrent and verify_remove do, and state the obligations there:
   - the result is not kept past the session's life;
   - it does not overlap a second result for the same name.
5. **Contract text session.rs:677-678 lists tr_torrent::init among the places where "a whole-session `&mut` is
   formed".** It forms none: it uses field places and shared retags (torrent.rs:4990-5051, 5235-5246). Drop it from
   that list, or say "field places under the lock".

## Checks that hold
- **Receivers.**
  - net.rs:1777 and 2047 are `&tr_session`, and peer_io.rs:1074 and 1307 form `&*`.
  - bandwidth.rs:262 and 320 are `&self`, behind `band_`'s mutex.
  - session.rs:3723 update_bandwidth, 6865 tr_sessionGetAllTorrents (`torrents__2`) and 7823 verify_remove are `&self`.
  - The field places: 4718/4864 `&tr_torrents`, 4930 `session_stats_`, 6579 `stats__2().save()` (`&self`) and 6585
    `open_files_`.
  - getBandwidthGroup is raw, with two disjoint field places (7188); restart_timer is raw (tr_utp.rs:288).
  - rpcimpl.rs:1685 coerces the handler's `&mut` to `*mut`. The returned group is heap memory (a `Box`), so later uses
    of the parent do not invalidate it.
- **The lock covers set and emit.**
  - **K:** `_lock` at session.rs:7311 lives to the end of the block, over `set_blocklist_enabled_quiet` (7314) and
    `emit_changed` (7315).
  - **J:** the lock at 5652 is taken before `(*session).useIncompleteDir__2` (5655). There is no emit.
  - The H1 hooks sit after the lock and before the `&mut`.
- **Lock order of K (verified myself).**
  - tr_blocklistSetEnabled has no production caller.
  - The same quiet + emit sequence already runs under the lock in rpcimpl.rs:1851-1852 (the RPC lock) and in
    setSettings__2 at 5258-5259 (lock at 5160).
  - The only production observer is peer_mgr.rs:3681-3683 -> on_blocklists_changed (3794). It takes no lock except the
    log leaf, through RefCell borrows only (`disconnect_soon` sets a flag). It does not marshal or wait.
  - `SimpleObservable::emit` (observable.rs:209) is RefCell-only.
  - RecursiveMutex re-entry covers callers that hold the lock. So K is re-entrant and adds no edge.
  - J re-enters the lock useIncompleteDir__2 already takes, so it adds no edge either.
- **No `&mut tr_session` is formed while another thread holds `&` through the clamp side.**
  - clamp is a locked field-place read, and J and K form the `&mut` under the lock.
  - The remaining exposure is the daemon side (MUST 1). The other is the test-thread K callers, which are tests only
    (SHOULD 2).
- **SAFETY lines** sit directly above each new or changed unsafe:
  - tr_utp.rs:287, 296, 330, 346 and 416;
  - session.rs 4192, 4862, 4929, 5648, 5953, 6578, 6584, 7182, 7187 and 7305;
  - torrent.rs:6993 and rpcimpl.rs:1684.

  Their content is true except SHOULD 2. The DEV markers sit above the code lines (the DEV rows cite the marker
  lines). C19d-line-check.log and C19d-devcheck.log give rc 0.
- **Booking.** It matches C19d-count-unsafe.log against I2-count-unsafe.log:
  - tr_utp 37->40: `unsafe fn` plus two blocks, one per operation, none merged (D-685);
  - session 288->290: `unsafe fn` getBandwidthGroup plus its body block;
  - rpcimpl 26->27;
  - production +6, as in D-19062.

  Tests are +13: rw19d_regress +4 (lines 21, 64, 106, 121) and rw19d_model +9. The total is 2322->2341.
- **Tests.**
  - C19d-base-fail.log:421-428: H1 fails on base with all four sites recorded `false` (the lock was not held), and N1
    passes.
  - C19d-head-pass.log:405-413: H1 and N1 pass; M2-M4 pass; M1 and M5 are ignored.
  - The module logs t-session, t-torrent, t-rpc, t-net, t-peer_io, t-tr_utp and t-bandwidth are present.
- **Miri, honestly stated.**
  - **M1:** SB UB at rw19d_model.rs:69 (clamp's read pops a protected Unique). TB is clean.
  - **M5:** SB UB ("SharedReadOnly ... strongly protected") and TB UB ("write access ... is forbidden"), both at the
    field write, line 191.
  - **M2-M4:** clean under SB and TB (C19d-miri-sb.log, -tb.log).
  - The record and the handover say the same; the TB claim of review S1 is corrected.
- **Class 4.** The 38 setters are listed by name with their reasons (PLAN-units-rewrites RW-19d "Left as is"):
  16 + 3 + 5 + 6 + 7 + 1 = 38. Upstream takes the session lock in none of them.
- **DEV ids.**
  - net.032, tr_utp.013, bandwidth.011 and session.623/624/625 are free on every A106 branch: C100/C102 hold
    617-622 and 626.
  - The CORRECTION rows for session.405, 605, 609 and 620 match the code.
- **Locked lines.** RW-19d-locked-lines.patch changes only session_test.rs:985, a call line inside an existing `unsafe`
  block (`session` is `*mut`, line 978). There is no assertion line and no new unsafe. :383 is not needed under the +6
  form.
- **BUG-103.** C103 sits on 18a879c2 (A106-C103 == 18a879c2 at review time), so there is no conflict. RW-19d itself adds
  no lock to the queue and save timers, as the handover says.
