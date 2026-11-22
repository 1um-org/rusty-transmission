# Review: BUG-102 closed-flag addendum (107-RA102)

Reviewer 107-RA102 (opus, read only, no builds), COORD 107, cell A106. Subject: BUG-102-closed-flag-addendum.md
(A106-D102b e9af8afe) on BUG-102's head 2193e455 (record BUG-102-note.md). Lines are those of 2193e455.
Also covers the OWNER's added requirement (COORD 107 message): a refused post in tr_sessionLoadTorrents returns at once
with the empty result, with a DEV row and a test.

## Verdict

**ACCEPT WITH CHANGES.** The `post_final` form is right: the queue must close when the guard is *enqueued*, not when it
runs (sec. 0 of the addendum; checked, see T6/M2 below). With MUST 1 (the tr_sessionLoadTorrents change) all three
conditions hold.

- **(a) no new unsafe: holds.** `post_final` (sketch, addendum sec. 6) has no `unsafe`. session.rs:6531-6533 drops one
  `unsafe` block (the call becomes the safe `SessionLoops::post_final`; session_thread.rs `pub(crate)` fns are safe).
  Under D-685 this is a real removal, not a move: `queue_session_thread` (session.rs:1589-1594) is `unsafe fn` only by
  convention (its SAFETY line: "`this` is only the session loop registry key, never dereferenced"); its body does no
  unsafe operation, so nothing is moved into a macro or helper. `ClosePromiseGuard::drop` (6538-6544) keeps its block.
  MUST 1 removes one more block (6808-6815) by the same reasoning (`session_load_torrents`, 6732, is a safe `pub fn`).
  Net production unsafe: **-1** for the addendum, **-2** with MUST 1, relative to 2193e455.
- **(b) no in-tree waiter can hang on a refused post: holds only with MUST 1.** Without it, tr_sessionLoadTorrents
  (6801-6817) is a waiter that would hang on a refusal (see sec. 2). Every other waiter returns (mpsc Err) or cannot be
  refused (sec. 2 table).
- **(c) the normal path is unchanged: holds.** On a normal close the only post after `post_final` would be one made by
  a closure already in the guard's batch (C1-C10, the timer drop from 6494). None of them queues in production
  (sec. 3), no session timer or socket event is alive after closeImplPart2 (sec. 3), and no member Drop on the closer
  posts. The on-thread `run` arm stays inline.

## 1. Every API that posts to the session thread

Production posters (grep `queue_session_thread|run_in_session_thread|SessionLoops::(post|run)`, excluding tests):
session.rs 1593 (`queue_session_thread` -> `SessionLoops::post`), 1606 (`run_in_session_thread` -> `SessionLoops::run`),
4074 (web mediator, curl thread), 4570 (init), 5377 (set), 5625 (four toggles), 5904 (alt speeds), 6494 (Part2 timer
drop), 6533 (guard), 6583 (close Part1), 6810 (load torrents), 6865 (pex), 7202 (port forwarding), 7934 (cache_read);
torrent.rs 4442, 5734, 6292, 6488, 6573; webseed.rs 289 (via 304, 678), 764; torrent_magnet.rs 751; rpc_server.rs 712;
daemon.rs 466. tr_lpd.rs:1587, tr_udp.rs:293, peer_io.rs:2471/2538, torrent.rs:8525 and session_thread.rs:1005-1179
are in `#[cfg(test)]` modules. No production caller uses `tr_session_thread_impl::queue/run` directly (only the trait
defaults 108/112 and tests 906-951, bug84_regress.rs:18, rw31f_thread_cases.rs:151), so gating only the registry is
enough, as the addendum says.

The other registry readers (`session_mutex` 1670, `am_in_session_thread` 6570 and rpc_server.rs:645, `event_base`
rpc_server.rs:2142/2250, tr_udp.rs:68, peer_io.rs:1158) ignore `closed`. Correct: they are not posts.

## 2. Waiters

| API | waits on | refused post | verdict |
|---|---|---|---|
| tr_sessionInit 4570/4602 | mpsc `recv()` | Sender dropped with the closure, Err | no hang; cannot happen (no close yet) |
| tr_sessionSet 5377/5388 | mpsc `recv()` | Err, returns without applying | no hang |
| tr_sessionClose 6583/6590 | stack `shim::Promise` `wait()` | a second close would hang | excluded (double free; first close's guard is the only `post_final`) |
| **tr_sessionLoadTorrents 6810/6816** | stack `shim::Promise` `wait()`; closure holds raw pointers only | promise neither set nor dropped (Broken only by `Promise::drop`, conc.rs:461-468) | **hangs: MUST 1** |
| daemon `raw_speed_on_session_thread` 461-475 | `recv_timeout(5 s)` | Err, 0.0 | no hang; caller is the main thread = closer |
| tests (torrent.rs:8526, tr_lpd.rs:1591-1596, tr_udp.rs:297-302, session_thread.rs R1 1150-1199, bug102_regress.rs:132-149) | mpsc | none of them runs during a close | no hang |

The contract the addendum cites exists: session.rs:6565 (tr_sessionClose `# Safety`: "... with no other reference to
it live") and 6799 (tr_sessionLoadTorrents: "point at a live object ... for the whole call"). A load that races a close
cannot have the session live "for the whole call". Upstream transmission.h:250-258 and 695-701 state no such rule; it
is implicit (session.cc:1533 `delete session`). In-tree callers that can reach tr_sessionLoadTorrents during a close:
**none**. daemon.rs:86 (`load_torrents`) runs on the daemon main thread at start-up; the same thread closes
(`SessionGuard::drop`, daemon.rs:96-102), so the two never overlap. utils: no session API. rpc_server: none.
Tests: rw19c_regress.rs:201 and session_test.rs:769, both on a live fixture session, not near a close.
So the addendum's claim is right as a contract argument, but the OWNER now requires the call not to wait: MUST 1.

## 3. Where refused closures drop; interaction with the normal close

- Drop point: `missed` (session_thread.rs:821-824) on the posting thread, after the registry lock is released
  (840-845, 868-870). A Drop that posts again is refused again; no lock re-entry. Agreed.
- Late callback C (session thread, before the guard): W and its captures (Rc/`rc::Weak` in Send wrappers, `SessionPtr`
  without drop glue) are dropped on their home thread while every member is still live. Sound. Agreed.
- Closer during member drops: no Drop impl in the poster list (checked webseed.rs:764 `request_blocks`,
  torrent_magnet.rs:751, session.rs:7934 `cache_read`: all are methods, none in a Drop). Their owners are freed in
  Part1 (rpc_server_, dht_, lpd_, port_forwarding_, torrents, cache: session.rs:6350-6410) or Part2 (announcer_,
  peer_mgr_, udp_core_, web_, ip_cache_). Agreed.
- Timers and events: every session timer field (utp_timer 3318, save_timer_ 3320, queue_timer_ 3321, now_timer_ 3322)
  is None after Part1/Part2; listeners (`bound_ipv4/6_`) and the UDP sockets are gone. So nothing on the loop can run
  after the guard batch, and nothing that the normal close relies on (curl join, port forwarding, DHT/LPD/UDP shutdown,
  announcer stops) posts after `post_final`: all of them finish or are queued before it (the curl thread is joined by
  web_'s drop, 6522, before 6533).
- RW-31f registry: `register` (session_thread.rs:743-751) and `remove` (partition by `Arc::ptr_eq`) are unaffected by
  the flag; lock order (registry -> work_queue_ -> bridge state) unchanged since `post_final` is `post` plus one bool
  store under the same lock. shim/conc.rs and ev_loop.rs: no change needed. `tr_session_thread_impl`'s destructor
  (426-470) posts nothing.
- Late C posting with `run_in_session_thread` on the session thread stays inline (the `am_in_session_thread` arm is
  checked before `closed`, sketch). Correct and needed for (c).

## 4. Tests T6/T7, mutations M1/M2

- T6 ordering is structural, so deterministic: the curl thread pushes C while the session thread is inside
  closeImplPart2 (it cannot drain), then `post_final` pushes the guard; the next drain is one batch [timer drop, C,
  guard]. Fixed: C's `queue_session_thread(W)` is refused inside `done`, the probe drops on the session thread before
  H1. M1 (no `closed = true`) and M2 (closed in the guard's body) both accept W into the fresh queue, so W runs after
  H1: deterministic failures.
- T6 on 2193e455: the deterministic failure is `!w_ran` (W always runs, after the guard). The ASan use after free is
  likely but timed: `settings_` (3372) is dropped two fields before `session_thread_` (3374); the read comes 300 ms
  after H1, so it only reads freed memory if fields 1-47 drop within 300 ms. (They do in practice; the closer then
  blocks in `session_thread_`'s drop on W.) See SHOULD 1.
- T6 must stay `#[cfg(target_os = "linux")]` and in the container (a freed read on the base; D-19004). Agreed.
- T7 is deterministic (channels with timeouts, single loop). Use a fake address from a live `Box` as
  rw31f_s4c_registry_hits_and_misses_without_a_session (session_thread.rs:992-995) to stay unique under parallel tests.
- T6 needs `silent_server`/`accept_within`: bug102_regress.rs is an existing test file, held by track B (worker rule
  10). Copy them, as the addendum proposes; do not make them `pub` there without a COORD ruling.

## 5. Upstream

Checked: session-thread.cc:205-212 `queue`, 214-224 `run`, 175-192 destructor (two loopexits, `Deadline` wait, join),
262 the second loop, 290 `work_queue_`; libevent event.c:2901 `event_active`, 1980-1985 exit on empty, 777-840
free paths. The addendum's account is correct: upstream has no closed state and runs late work during ~tr_session.
The deviation is stated (UB-session-554 gains a sentence). For MUST 1, upstream's tr_sessionLoadTorrents during a
close would run the load during ~tr_session (or use freed memory after `session_thread_`'s destruction); the port
returns 0. That is a deviation and needs its row.

## 6. Records

- DEV session.621 amended (same unit, not on `port`): fine. Its line list must be refreshed after the edit (6531,
  6533 move).
- DEV session_thread.017: **free** (absent from DEVIATIONS.md on `port`, C100-R and every A106* branch; only cited in
  the addendum and target/sched/a107-notes.txt).
- MUST 1 needs a row. session.618-625 are allocated by COORD 107 (a107-notes.txt: 617 BUG-99, 618 BUG-100, 619 BUG-101,
  620 RW-19c S4, 621 BUG-102, 622 F-102a, 623-625 RW-19d). **session.626 is free** on every branch; or fold the text
  into the session.621 amendment. COORD decides.

## 7. BUG-100 T2

Confirmed: drop design sec. 7.2 (A106-D102:docs/audit/batches/A106/BUG-100-101-102-drop-design.md) has `R` requeue
itself with `queue_session_thread` until H1 sets the flag. H1 runs after the promise, which follows `post_final`, so
R's first requeue after the guard is refused and dropped unrun; R never panics after the promise. T2 must be
redesigned. Suggestion (SHOULD 3): drive the panic from a test timer on the session's base
(`SessionLoops::event_base` + `EvTimerMaker`, as rpc_server.rs:2142), which the registry does not gate.

## MUST

1. **tr_sessionLoadTorrents returns the empty result on a refused post** (OWNER). The addendum's form allows it with no
   new unsafe and no normal-path change, because a refusal is known synchronously: `SessionLoops::run` returns false
   only on a miss or a closed entry, and `missed` has already dropped the closure (the only holder of `promise_p`)
   before it returns. Lines: session.rs:6806-6816 (keep the `//|` line 6791 above). Sketch:
   ```rust
   let (session_p, ctor_p, promise_p) = (/* unchanged */);
   // [deviation: session.626] BUG-102: a refused post (the loop closed by the close guard, session_thread.017, or gone)
   // drops the closure on this thread before `run` returns; nothing then sets the promise, so return the empty result
   if !crate::session_thread::SessionLoops::run(
       session as usize,
       Box::new(move || load_torrents_helpers::session_load_torrents(session_p.get(), ctor_p.get(), promise_p.get())),
   ) {
       return 0;
   }
   loaded_future.wait();
   ```
   This is the same call `tr_session::run_in_session_thread(session, f, ())` makes (1606, `Args::apply` of `()`), so
   the normal path is identical (on the session thread inline, off it queued, both return true). It removes the
   `unsafe` block 6808-6815 (-1 more). Do not change `tr_session::run_in_session_thread`'s return type (tail-position
   callers such as torrent.rs:5734 would change). Also the 1603 SAFETY text ("a miss or a closed loop ...").
   - DEV row (session.626 or in session.621): "tr_sessionLoadTorrents returns 0 without waiting when the session loop
     refuses the post (closed after the close guard, or gone); upstream would run the load during ~tr_session".
   - Test **T8 `bug102b_load_torrents_after_final_guard_returns_empty`** (`#[cfg(target_os = "linux")]`, in
     bug102b_regress.rs): fixture session taken out (as T3), a `.torrent` copied into the torrent dir, `ctor` made
     before the close. H1 spawns a helper thread that calls `tr_sessionLoadTorrents(s, ctor)` and sends the result;
     H1 waits with `recv_timeout(5 s)` and stores the outcome (no assert inside the hook). After `tr_sessionClose`:
     outcome is `Ok(0)` within the bound. H1 is off the session thread and after the guard, so the post is always
     refused: deterministic. "Fails before" is the closed-flag commit without this change (timeout: the hang), **not**
     2193e455 (there the post is accepted and the load runs during the member drops; F-102a then makes it load
     nothing, so it may pass by accident). Record that base. Free `ctor` only on the Ok path.
2. Update the addendum's sec. 3 row for tr_sessionLoadTorrents and the BUG-102 entry's waiter list to the MUST 1
   behaviour; the class can be called closed only with MUST 1 in.

## SHOULD

1. T6 record: name `!w_ran` as the deterministic base failure; the ASan report is supporting evidence with a 300 ms
   margin, not the stated reason alone.
2. session.rs:6799 `# Safety` says "the caller holds the session thread"; the function works on or off it. Reword when
   the function is touched (MUST 1).
3. BUG-100 T2: redesign as sec. 7 (COORD owns it, per OWNER).
4. `missed` log text: "no session loop or a closed one" so a refused post is visible in a debug log.
5. Note in BUG-102's record: a second, concurrent tr_sessionClose would now hang on its refused Part1 post instead of
   using freed memory; excluded by 6565, no in-tree caller.

## Finding outside the task (rule 12, not fixed, not numbered)

`load_torrents_helpers::session_load_torrents` (session.rs:6732) is a safe `pub fn` that dereferences three raw
pointers (6735 onwards); a safe caller can pass a dangling pointer. Pre-existing.
