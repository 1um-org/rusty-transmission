# RW-19c wave 2 code review (A106, reviewer 107-RC45 opus, read only, no builds)

Reviewed: branch A106-S45, `git log e29cc3a2..59fc501d`: S5 03a5f8e2, S4 68e43cb0, R cbd89e47, U 59fc501d. Inputs:
docs/audit/batches/A106/RW-19c-wave2-design.md, RW-19c-wave2-design-review.md (RD19), S4-locked-lines.patch/.txt,
D-685, D-697, D-19062, branch A106-C102 (BUG-101/102, F-102a). Lines are 59fc501d unless marked "base" (e29cc3a2).

## Verdict: ACCEPT WITH CHANGES

One must-fix, a stale SAFETY text. S4, S5, R and U are sound, keep upstream's structure and order, and the unsafe
deltas match the design and D-685. S4 removes F-100a. S4 merges cleanly with A106-C102 in code; only DEVIATIONS.md
has an append conflict.

## Must-fix
- M1, tr_lpd.rs:559: the constructor's SAFETY text still says "and the mediator outlives this object as in upstream".
  After S5 the object owns the mediator. The mediator is dropped by field drop with the object (tr_lpd.rs:550, 631,
  1347), so it does not outlive the object, and the text is false (worker rules 11). This is RD19 SF-4. The
  coord-106 notes list it (line 21: "needs D-647 line"), but no commit of the wave took it. Fix: reword the line, for
  example "the object owns its mediator (mediator_, dropped with it)". This needs the D-647 grant for
  tr_lpd.rs:559. Comment only; the unsafe count does not change.

## Should-fix
- S1, rpcimpl.rs:332 (R, SF-3). The text claims only the lock and drops "(session thread)", as SF-3 asked. Its first
  sentence still says "no other reference to it is live for the expression", but its last sentence admits that for a
  test-thread caller the session thread's unlocked work reads the session at the same time. The production caller is
  only rpc_server.rs:1575, which runs on the session thread. No other crate calls `tr_rpc_request_exec*`, so the
  overlap is limited to tests. Fix: name that limit, and name RW-19d/BUG-103 (unlocked session-thread reads,
  D-19062) as the open item, as S4's contract does. The text is not false today, because it names the reader, but it
  does not say the reader is unresolved.
- S2, rpcimpl.rs:326 (`session_ref`, outside R's D-647 lines): its SAFETY text still says "(session thread)". R now
  routes the two table reads (339, 889) through it, and tests call those paths from the test thread
  (rpc_test.rs:46 `exec_sync` calls `tr_rpc_request_exec` from the test thread; W7/W8 run on S). Fix:
  align it with 332 in a later grant (for the COORD).
- S3, when S4 and A106-C102 are combined: the S4 contract (session.rs:666-668) says the wrapper is dropped "on the
  thread that drops web_ after joining the curl thread (... web_ is declared before torrents_, session_mutex_ and
  session_thread_ ...)". After BUG-102 (C102 dd74974a, `drop(unsafe { (*this).web_.take() })` at the tail of
  closeImplPart2), that thread is the session thread inside closeImplPart2, before any field drop. The text stays
  true: the declaration-order clause still covers a session dropped without a close. It should still name
  closeImplPart2/session.621 as the normal path. Whoever lands second updates it.

## Integration conditions (not code defects)
- I1: the branch's library test build does not compile without docs/audit/batches/A106/S4-locked-lines.patch. The
  test callers still pass `&mut mediator`: bug54_regress.rs:28, web_test.rs:135/162/187/222, bug40_regress.rs:14/57/96,
  uns06b_regress.rs:141, bug99_web_fetch_regress.rs:45. The patch applies cleanly (`git apply --check` on 59fc501d).
  It must be applied for every build until the rebase, and committed at the rebase (D-19062).
- I2: the patch touches bug99_web_fetch_regress.rs:41 and :45. That file is newer than the design, so these two
  lines are not in design sec. 7's D-647 list. They need the COORD's/OWNER's grant (rule 10).
- I3: `git merge-tree 59fc501d A106-C102` shows a conflict only in DEVIATIONS.md, at the tail append: S4's web.613,
  session.620 and show.190 rows against C102's session.619, .621 and .622 rows. Keep both sides. session.rs merges
  cleanly: S4's hunks at 663 and 8196 are disjoint from C102's 4553, 6510-6628 and 8107-8274.

## Nits (DEV locators; devcheck passes them)
- DEV tr_lpd.204 (reworded by S5) still gives the locator "611, 691, 1478". The markers are at tr_lpd.rs:549 and 631
  and the field at 1347. The staleness predates S5, but the row was rewritten, so fix it now.
- DEV web_test.002 (reworded) gives lines 137, 164, 189. The markers are at web_test.rs:134/161/186 and the create
  lines at 135/162/187. The staleness predates S4.
- DEV show.190 cites utils/show.cc:326, which is a blank line. `tr_web::create(mediator)` is at show.cc:325.

## Checks (all hold unless noted above)

### SF-2 (S4 contract names the whole-session `&mut` condition, RW-19d OPEN): holds
- The text at session.rs:666-675 has the following parts:
  - It claims what holds today: `now` does not touch the session (session.rs:4124-4130).
  - `clamp` takes the registry lock, then reads `torrents_` by field place (4079-4091).
  - The table's writers hold the same lock. These are `addTorrent` at session.rs:8286 under the `# Safety` lock
    contract, and `remove` at torrent.rs:4299 "under `lock`".
  - `run` posts by address (4108-4119 to 1646-1648 `SessionLoops::run(this as usize, ..)`).
  - It then states the condition as "NOT established today ... OPEN as RW-19d".
- The overlap predates S4. On base, web.rs:209-216 MediatorRef claimed "its methods are threadsafe" with the same
  hidden condition. The session API still has 39 `session: &mut tr_session` functions in session.rs. One example is
  `tr_sessionLimitSpeed` (session.rs:5993-5999): any embedder thread can call it without the lock, and it writes
  `settings_` while the curl thread's `clamp` reads `torrents_`.
- The Sync text (677) refers to Send and claims only `&self` access. D-19062 ("S4 goes in with its contract naming
  RW-19d as the open condition") is satisfied. DEV session.620 repeats the condition.

### SF-3 (`session_mut` SAFETY uses the lock argument only): holds, see S1
- rpcimpl.rs:332 claims the lock (`unique_lock` at 2377, bound to `lock` until the end of `tr_rpc_request_exec`, the
  batch included at 2378-2381), and that `clamp` takes the same lock first.
- It drops "(session thread)" and does not call `clamp` the only reader.
- The comment at 2337 names the same lock.
- 339 and 889 use `session_ref(..).torrents__2()`. `get`, `get_matching`, `get__4`, `get_all`, `size` and
  `removedSince` are `&self`, and nothing in `getTorrents` (337-375) writes the session while the borrow lives.

### F-100a is gone (S4)
- Base web.rs:733 transmuted `&mut dyn tr_web__Mediator` into `*mut (dyn .. + 'static)` and kept it in
  `Arc<Shared>`. Base web.rs:220 dereferenced it on the curl thread into the inline session field `web_mediator_`
  (session memory).
- Now web.rs:210 has `struct MediatorRef(Box<dyn tr_web__Mediator + Send + Sync>)`, 213 `&*self.0` (no unsafe), and
  726 `MediatorRef(mediator)`. The field `web_mediator_` (session.rs:3374) has no production reader left; its readers
  are a91_r3_bandwidth_share.rs:152-154 and 163 only, on the test thread.
- What the curl thread reaches:
  - The Box (`tr_session__WebMediatorSend`, a raw `session_` only), through `Shared`. Its clones are at web.rs:454,
    616 and 728, all owned by the worker or the local loop.
  - `now` at web.rs:287 reads no session memory.
  - `clamp` at 331: `unique_lock(self.session_)`, a registry hit by address (session.rs:1708-1716, no deref), then a
    temporary `&tr_torrents` auto-ref of `(*self.session_).torrents_` for `bandwidth_share(&self)` (torrents.rs:466).
    This is a field-place borrow that lasts one statement under the lock.
  - `run` at 554 forms no session reference.
- The curl thread holds no lasting reference into session fields. `userAgent`/`cookieFile` are copied into owned
  `Vec`s in `create` (723-724). `proxyUrl`/`bind_address_*` are copied in `fetch` (746) on the fetching thread.

### Drop order and threads of the owned mediators
- Web: the mediator Box lives in `Arc<Shared>`.
  - `Drop for tr_web` (web.rs:803-810) runs `startShutdown(0)` and then `join`. The worker's `Arc` clones die on the
    curl thread before `join` returns.
  - The tr_web's own `shared` field is the last `Arc`, so the Box drops by field drop on the thread that drops the
    `tr_web`. The wrapper's drop is trivial (a raw pointer).
  - On this branch that thread is the `tr_sessionClose` caller: `drop(Box::from_raw(session))` at session.rs:6611,
    with `web_` (3373) declared before `torrents_` (3377), `session_mutex_` (3393) and `session_thread_` (3416).
  - With BUG-102 (C102 dd74974a) it is the session thread at the tail of closeImplPart2, before the ip cache and
    before any member drop. C102's SAFETY text ("the curl thread holds only its Arc of the web's shared state") stays
    true with S4's owned Box. The join's deadlock argument is unchanged: the curl thread takes only the session lock
    in `clamp` and posts non-blocking.
  - No conflict between S4 and BUG-102. S4 also removes a hazard that a BUG-100 field-by-field drop would otherwise
    have to order: `web_mediator_` before `web_`.
- LPD: `mediator_: Box<dyn tr_lpd__Mediator>` (tr_lpd.rs:1347) is moved in before `Box::into_raw` (546-550) and never
  moved after.
  - The object is dropped where `lpd_` is cleared, on the session thread: session.rs:5357 (setSettings) and 6411
    (closeImplPart1).
  - The Box drops by field drop right after the Drop body (627-633), after `self_` and `cookie_` and before
    `mcast_sockets_`, `events_` (already None) and the two timers. The timers' closures hold only `this_sp`
    (564-571) and are not run during drop.
  - This is the same thread as before S5. The free moves from the end of the body to the following field drop, with
    no reader in between. W5 and G12 (once) pass (S45-S5-t-rw19c.log, S45-S5-t-lpd.log).

### DEV rows
- web.613 (web.rs:694, web.h:176): correct.
- session.620 (session.rs:663, 8196; session.h:1459-1460): correct. The number moved from the design's 617 because
  session.617 is BUG-99's (session.rs:6554). It is unique.
- show.190 (show.rs:641): correct, except for the upstream line (nit).
- tr_lpd.200: reworded correctly.
- tr_lpd.204: the text is correct and states the field order rule (R-S5-1); the locator is stale (nit).
- web_test.002: the text is correct; the locator is stale (nit).
- devcheck rc 0, findings 0 (S45-S4-devcheck.log, S45-RU-devcheck.log).

### Locked test lines (D-697, D-19062)
- The patch matches the list: web_test 14 lines (128, 135, 155, 162, 184, 187, 204, 222-223, 229, 234-237), bug40
  6, bug54 2, uns06b 2, bug99 2.
- Every hunk is a binding (`let mut` to `let`), a `create(Box::new(..))` call, a derive (`Clone, Copy` /
  `Clone, Default`), the `rw09_create` helper, or the `Med` counter fields wrapped in `Arc`.
- No assertion line, no `//|` line and no `[deviation: web_test.002]` marker changes.
- The `Med` readers (web_test.rs:356-358, 448, 450) read the shared `Arc`s through deref, with their text unchanged.
  `deny_clamps`, `ua` and `proxy` are copied but never written after `create`. The 15 `rw09_create(&mut med)` lines
  are byte-identical.
- With the patch applied, the stage logs pass: S45-S4-t-web.log 85 passed, rc 0; regress, session and rpc logs rc 0.

### SAFETY placement and counts (D-685)
- Every new or changed SAFETY line sits directly above its `unsafe`: session.rs:666-675 above `unsafe impl Send`
  676 and 677 above `unsafe impl Sync` 678, rpcimpl.rs:332/333, tr_udp.rs:470/471. M1 is the one stale text.
- Measured (count-unsafe logs, base = I1-count-unsafe.log, the same tree as e29cc3a2 for code):
  - S5: tr_lpd.rs 16 to 13 (-3). These are real removals: the free at base 631 and the derefs at base 645 and 650.
  - S4: web.rs 9 to 5 (-4) and session.rs 286 to 288 (+2), net -2. Booked under D-685 as the two Send/Sync impls
    moved from MediatorRef to `tr_session__WebMediatorSend`, plus two real removals (base deref 220, transmute 733).
  - R and U: 0.
  - Wave total -5 (2327 to 2322), as designed. Tests 0: the patch adds no unsafe.
- `//|` lines: none added or removed in `git diff e29cc3a2..59fc501d -- crates` or in the patch.
- Line-check rc 0.

### Goldens (W0)
- `crates/libtransmission/src/tests/rw19c_wave2_regress.rs` is blob b094b0a5 at both d1ecc2c4 and 59fc501d, so it
  is unchanged.
- It includes W4b (SF-1, bind_address_V6, lines 262-277). All eight forwarders exist (session.rs:679-704), so SF-1's
  checklist holds.
- W1, W2, W4, W4b, W5, W7 and W8 pass at S4 (S45-S4-t-regress.log, rc 0).

### Other
- No commit in the range carries a co-author or Anthropic line (`git log -i --grep`, empty).
- tr_udp.rs:470 (U) is comment only, and its claim matches design sec. 4 as RD19 verified it.
