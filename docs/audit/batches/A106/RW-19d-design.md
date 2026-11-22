# RW-19d design: no whole-session `&mut tr_session` without the session lock where another thread reads the session (A106, worker 106-D19d opus; no code)

Base: 15212a09. Branch A106-D19d starts at A106-A19d 377b2b3e, which adds only docs. All line numbers are at 15212a09
unless a line says otherwise. The input is RW-19d-reach.md (the classes, the counts and the caller traces; they are not
repeated here). The scope is the OWNER ruling in a106-notes line 31: the 8 class-3 items, `on_queue_timer` 4799, the
raw wrappers 5571 and 7148, and class 4 decided per function by upstream's form. Classes 1 and 2 are recorded only.

## 0. Summary
- **Forms used.** There are three:
  - (N) Narrow the receiver or parameter to `&tr_session` / `&self`. The body only reads, or writes through a lock it
    owns.
  - (F) Field place: only the field the body needs is borrowed, through the raw session pointer. This is the RW-19b
    C6s / session_alt_speeds.009 pattern, already used at session.rs:4614, 4799 and 4868.
  - (R) Raw receiver (`this: *mut tr_session`, `unsafe fn`). Its body is made of field places. This is the D-19050 S7
    "form B" precedent: upstream's member stays one function.
- **The session lock is added nowhere new.** The one lock change is at 5571 (J). There, the lock that
  `useIncompleteDir__2` already takes (DEV session.605, BUG-15a) is taken one call level earlier, before the `&mut` is
  formed. Upstream takes the session lock in none of the class-4 functions in scope, so none of them gets it.
- **Unsafe, production.** Chosen forms: **+9**. C +3, H +3 and K +3; every other item is 0. This is above the D-19045
  cap of +6, so it goes to the OWNER as Q1, with the alternatives costed: +6 and +5.
- **The S4 contract can be closed by the RW-19d commit.** The text is in sec. 5. It names BUG-100 and BUG-101 as
  separate windows while they are open.
- **One finding outside scope, not numbered: F-1 (sec. 8).** The `torrents_` table is read without the lock on the
  session thread while the daemon main thread adds a torrent under the lock. Upstream has the same shape.

## 1. Facts used (verified at 15212a09)
- **The session mutex is recursive.**
  - It is `RecursiveMutex` (shim/conc.rs:237-311), so taking it again on a thread that holds it does not deadlock.
  - It records the owner thread (`Owner.thread`, conc.rs:229-233). A `held_by_current_thread()` test hook needs no
    new state.
- **Lock order.**
  - The session lock is taken before the web state lock: `tr_sessionFetch` runs under the lock from an RPC handler,
    then takes `Shared::lock`.
  - The curl thread calls `clamp` from `TaskHandler::write` (web.rs:338) inside `multi.perform()` (web.rs:658). The
    web state lock is not held there: it is taken and dropped at 623-634.
  - So there is no reverse edge. No item below adds an edge.
  - The bandwidth node mutex (`band_`, bandwidth.rs:263/320) is taken under the session lock by `clamp`, and by
    `update_bandwidth` without it. Its order is session lock -> `band_`, and it is unchanged.
- **The bandwidth tree is a handle.**
  - `tr_bandwidth` is `{ node: Arc<Node> }` with `Mutex` fields (bandwidth.rs:736-750).
  - `clamp` walks parent nodes on the heap (bandwidth.rs:1090-1105). It does not read `top_bandwidth_`'s inline
    bytes; it reads only the `Arc` pointer value through the share.
  - `set_limited` (318) and `set_desired_speed` (261) lock `band_`. They are `&mut self` only because they mirror
    upstream's non-const members.
- **Getters that take the lock.** `allowsUTP` and `useIncompleteDir` take the session lock (DEV session.605).
  `allowsTCP` does not.
- **The `Timer` trait keeps `&mut self`** (BUG-98 design r1, sec. 3 item 2). So a timer restart needs `&mut` of the
  timer field, not of the session.
- **The lint is off at 15212a09.** lib.rs:26 is `#![allow(unsafe_op_in_unsafe_fn)]`, and RS-01 pass 2 in this cell
  turns it on. The counts below assume it is on: every unsafe operation in an `unsafe fn` is in its own block. If the
  lint is still off when RW-19d is coded, the in-body blocks of C, H and K are not needed (-2 each). The
  `unsafe fn` keywords stay.
- **Locked test lines that call the methods whose receivers change.** These are track-B or held files, so the
  receivers must stay callable from them or get a grant (Q2):
  - session_test.rs:985 calls `(*session).getBandwidthGroup(..)`.
  - session_test.rs:383 calls `(*session).set_blocklist_enabled_quiet(..)`.
  - session_test.rs:249 and bug15a_regress.rs:182 call `useIncompleteDir__2`. J leaves this method's receiver as it
    is, so these need no grant.
  - All other changed signatures stay call-compatible: `&mut T` coerces to `&T` at an argument, and method autoref
    follows the receiver.

## 2. Per item (classes 3, the adjacent 4799, the two raw wrappers)
"Unsafe" counts `unsafe` keywords as scripts/count-unsafe.sh does, in production.

### A. tr_netAccept (net.rs:2045; caller session.rs:4136, listener accept callback, session thread without the lock)
- **Upstream:** net.cc:412 `tr_netAccept(tr_session* session, ..)`. It reads the session only through
  `tr_peer_socket::limit_reached(session)`. session.cc:393-403 passes the raw pointer.
- **Current:** `session: &mut tr_session`. 4136 forms `&mut *session` and keeps it for the whole call. The body needs
  only `limit_reached(&tr_session)` (peer_socket.rs:527) and the `TR_ASSERT`.
- **Chosen:** (N).
- **Edits:**
  - net.rs:2045: `session: &tr_session`. The `TR_ASSERT` at 2049 is unchanged, because the cast also compiles for `&`.
  - session.rs:4135-4136: `tr_netAccept(&*session, fd)`. The SAFETY text becomes "a shared borrow for the accept;
    the session is the listener's user data and outlives the call (as upstream); no `&mut tr_session` is formed
    (RW-19d)".
- **Unsafe:** 0.
- **DEV:** new net.032: `tr_netAccept` and `tr_net_open_peer_socket` take `&tr_session` (upstream `tr_session*`,
  net.cc:242, 412). The body only reads; a whole-session `&mut` would overlap the curl thread's locked `clamp` read
  (RW-19d).
- **Test:** see sec. 4. The model test M2 shows that a shared borrow next to `clamp`'s locked field read is clean
  under Miri SB and TB. That the accept path reaches here without the lock is shown by reasoning only (reach sec. 2b).

### B. tr_net_open_peer_socket (net.rs:1776; peer_io.rs:1303 `reconnect`, session thread without the lock; also 1070, under the lock)
- **Upstream:** net.cc:242, `tr_session*`. The body calls `allowsTCP`, `bind_address` and `tr_peer_socket` (by
  `&tr_session`). peer-io.cc:165 and 252 pass `session_`.
- **Current:** `&mut tr_session`. peer_io.rs:1070 and 1303 form `&mut *session` / `&mut *self.session_`, and the same
  reference is then passed to `tr_peer_socket::new__2(&tr_session, ..)` (peer_socket.rs:339).
- **Chosen:** (N).
- **Edits:**
  - net.rs:1776: `session: &tr_session`.
  - peer_io.rs:1069-1070: `let session = unsafe { &*session };`. The SAFETY text keeps "this one reference serves
    both calls" and adds "shared".
  - peer_io.rs:1301-1302: the same change to `&*self.session_`.
- **Unsafe:** 0.
- **DEV:** net.032 (as A). There is no peer_io row: the Rust line now matches upstream's pointer pass more closely.
- **Test:** M2, as for A.

### C. restart_timer (tr_utp.rs:285; caller 342 `timer_callback`, uTP timer, session thread without the lock; 410 `tr_utp_init`, under the initImpl lock)
- **Upstream:** tr-utp.cc:143 `void restart_timer(tr_session* session)`. It reads `allowsUTP()` and calls
  `session->utp_timer->start_single_shot(..)`. The callers at tr-utp.cc:176 and 208 pass the pointer.
- **Current:**
  - `fn restart_timer(session: &mut tr_session)`. 342 and 410 call `restart_timer(unsafe { &mut *session })`.
  - `allowsUTP` takes the session lock inside (session.605). So the whole-session `&mut` is live while the thread
    waits for a lock that `clamp` may hold. That is the exact overlap.
- **Chosen:** (R).
  - `restart_timer` takes `*mut tr_session`, which is upstream's own parameter type, and becomes an `unsafe fn` with
    a function SAFETY note.
  - Two field-place blocks: `unsafe { (*session).allowsUTP() }`, a shared temporary, and
    `unsafe { (*session).utp_timer.as_mut().unwrap().start_single_shot(interval) }`, a place borrow of `utp_timer`
    only.
  - The order of effects is unchanged: the random draw, then the `allowsUTP` read, then the timer call.
- **Edits:**
  - tr_utp.rs:283-326: the signature, the function note and the two blocks.
  - tr_utp.rs:340-342 and 408-410: `unsafe { restart_timer(session) }`. Same block count, and the SAFETY text is
    reworded ("no `&mut tr_session` is formed").
- **Unsafe:** +3: `unsafe fn` +1 and two body blocks +2. With one block covering lines 296-326 instead: +2 (Q1).
- **DEV:** new tr_utp.013: an `unsafe fn` over the raw session (upstream `tr_session*`). The timer is reached by a
  field place, so no whole-session `&mut` overlaps `clamp` (RW-19d).
- **Interplay:**
  - BUG-95 row 18 edits tr_utp.rs:402-405 (the timer closure). That is adjacent to 410, so the second lander rebases.
  - BUG-98: EvTimer's own state is made thread-safe there. This item does not depend on it, because the trait call
    keeps `&mut` of the field.
- **Test:** M3 (field place next to a locked read).

### D. update_bandwidth (session.rs:3666; callers 5866/5867 in the `is_active_changed` closure, session thread without the lock, from the alt-speed timer or a `tr_sessionUseAltSpeed*` marshal)
- **Upstream:**
  - session.cc:160 `void tr_session::update_bandwidth(tr_direction)`, non-const. It writes only `top_bandwidth_` via
    `set_limited` and `set_desired_speed`, which are constexpr non-const (bandwidth.h:162, 194).
  - session.cc:1206-1223: the closure runs `session->update_bandwidth(..)` on the session thread without the lock.
- **Current:** `&mut self`. The closure calls `(*session).update_bandwidth(TR_UP/TR_DOWN)`, an autoref
  `&mut *session`.
- **Chosen:** (N).
  - `update_bandwidth(&self)`. `set_limited` and `set_desired_speed` become `&self`: they lock `self.node.band_`, so
    nothing needs `&mut`.
  - The closure text is unchanged. Autoref now forms `&*session`.
  - Callers that hold `&mut` (2678, 5067/5068, 5941, 5969) compile unchanged.
- **Edits:**
  - bandwidth.rs:261 and 318: the receivers become `&self`, with `// [deviation: bandwidth.011]`.
  - session.rs:3666: the receiver.
  - session.rs:5864: the SAFETY text, "shared borrows only; update_bandwidth takes `&self` (RW-19d)".
- **Unsafe:** 0.
- **DEV:**
  - New bandwidth.011: `set_limited` and `set_desired_speed` take `&self`, because the band is behind its mutex
    (bandwidth.002).
  - New session.619 (see G): `update_bandwidth(&self)`.
- **Residual (record):**
  - The user callback `alt_speed_active_changed_func_` (5873) runs on the session thread without the lock, as in
    upstream. If it calls a class-4 setter, that setter's `&mut` is its caller's claim (sec. 3).
  - `tr_sessionUseAltSpeed*` writes `alt_speeds_` on the caller thread by field place before it marshals, as
    upstream does. That is upstream-shaped and is not a whole-session `&mut`.
- **Test:** M2. N1 (sec. 4) toggles alt speed while a thread calls `clamp` repeatedly. It shows that nothing
  deadlocks and the limits are unchanged; it cannot show aliasing.

### E. stats (session.rs:2264; callers 4864 `on_save_timer` and 6444 `closeImplPart2`, both on the session thread without the lock)
- **Upstream:** session.cc:750 `stats().save_if_dirty();` and 1508 `stats().save();`. The non-const accessor is at
  session.h:910.
- **Current:** `unsafe { (*this).stats().save_if_dirty() }` (4864) and `(*this).stats().save()` (6444). Each is an
  autoref `&mut *this` over the whole session.
- **Chosen:** (F) at 4864 and (N) at 6444.
  - 4864: `unsafe { (*this).session_stats_.save_if_dirty() }`. `save_if_dirty` writes `is_dirty_`, so it needs
    `&mut` of that field only. This matches the next line, 4868, which already uses `torrent_queue_` by field.
  - 6444: `(*this).stats__2().save()`. `save` is `&self` (stats.rs:315); `stats__2` is upstream's const overload.
- **Edits:** session.rs:4863-4864 (code and SAFETY text) and 6444.
- **Unsafe:** 0.
- **DEV:** new session.618: on the session thread's unlocked timer and close paths, field places or the const
  overload replace the non-const accessors `stats()`, `openFiles()` and `torrents()`. Lines 4799, 4864, 6444, 6447.
  The accessors stay for the locked callers.
- **Test:** M3.
- **Interplay:** BUG-99 edits closeImplPart2 6423-6430 and its end. The lines are adjacent, so the second lander
  rebases.

### F. openFiles (session.rs:2077; caller 6447 `closeImplPart2`, session thread without the lock, only after the close deadline expired with tagged transfers in flight)
- **Upstream:** session.cc:1510 `openFiles().close_all();`.
- **Chosen:** (F): `(*this).open_files_.close_all();`.
- **Edits:** session.rs:6447.
- **Unsafe:** 0. closeImplPart2 is an `unsafe fn` with a bare body today. If the RS-01 lint is on by then, 6447 falls
  inside the block that RS-01 adds; it adds no block of its own.
- **DEV:** session.618.
- **Note:** closeImplPart2 (6419-6448) has no `//|` lines at 15212a09. That is a D-695 gap outside RW-19d: reported
  to the COORD (rule 12), not fixed here.
- **Test:** M3 only. The window needs an expired close deadline with tagged webseed transfers, which no test can
  hold steady.

### G. verify_remove (session.rs:7664; caller torrent.rs:5421 `set_location_in_session_thread`, session thread without the lock; also torrent.rs:4572, 4620 and 6298, under the lock)
- **Upstream:** session.cc:2154. It is non-const and reads only `verifier_` (`verifier_->remove(..)`).
- **Current:** `pub unsafe fn verify_remove(&mut self, tor)`. The body uses `self.verifier_.as_deref()`.
- **Chosen:** (N): `&self`. The four callers write `(*session).verify_remove(..)` and keep their text; autoref
  follows.
  - Side benefit: `tr_verify_worker::remove` may wait for the worker, and the worker reaches the session through the
    torrent's VerifyMediator. A shared borrow is the honest form there.
- **Edits:**
  - session.rs:7661-7664: the receiver, and the `# Safety` text "the session is live (shared borrow); `tor` points at
    a live torrent of this session; the caller is on the session thread".
- **Unsafe:** 0.
- **DEV:** new session.619: `update_bandwidth`, `verify_remove` and `tr_sessionGetAllTorrents` take a shared receiver
  or parameter where upstream's member or parameter is non-const. Each body only reads, or writes behind its own
  lock (RW-19d).
- **Test:** M2.

### H. getBandwidthGroup (session.rs:7035; caller torrent.rs:6994 `set_bandwidth_group`, reached from resume.rs:595 `load_group` in `tr_torrent::init`, on the daemon main thread under the lock for watch-dir adds, daemon.rs:359)
- **Upstream:**
  - session.cc:1798 `tr_bandwidth& tr_session::getBandwidthGroup(std::string_view name)`, non-const, no lock.
  - torrent.cc's `set_bandwidth_group` holds the lock, and so does `tr_torrent::init` (torrent.cc:904).
- **Concurrent party:** the session thread's unlocked paths (A-G, and all of its unlocked work). `clamp` is excluded,
  because it takes the lock.
- **Current:** `&mut self`. torrent.rs:6994 `(*session).getBandwidthGroup(group_name)` and session.rs:3560 form a
  whole-session `&mut`. rpcimpl.rs:1684 does the same under the lock on the session thread (class 1).
- **Chosen:** (R).
  - `pub unsafe fn getBandwidthGroup<'a>(this: *mut tr_session, name: &[u8]) -> &'a mut tr_bandwidth`.
  - One block binds the two field places:
    `let (groups, top_bandwidth) = unsafe { (&mut (*this).bandwidth_groups_, &(*this).top_bandwidth_) };`. It goes
    directly under `//| auto& groups = this->bandwidth_groups_;`, so upstream's `groups` alias comes back.
  - The index search (`position`, then index) stays for the borrow checker.
  - Only `bandwidth_groups_` (exclusive) and `top_bandwidth_` (shared, read for its address) are borrowed.
- **Edits:**
  - session.rs:7032-7056: the body.
  - torrent.rs:6993-6994 and session.rs:3559-3560: `tr_session::getBandwidthGroup(session, ..)` inside the existing
    blocks, with reworded SAFETY text.
  - rpcimpl.rs:1684: `unsafe { tr_session::getBandwidthGroup(session, name) }`. `&mut tr_session` coerces to a raw
    pointer. Its SAFETY line: "the RPC session under the lock (tr_rpc_request_exec); field places only".
  - session_test.rs:985, a call line only: `tr_session::getBandwidthGroup(session, b"p6group").set_limits(..)`. This
    needs a grant (Q2).
- **Unsafe:** +3: `unsafe fn` +1, the body block +1, rpcimpl +1. If the grant is refused, the fallback keeps
  `pub fn getBandwidthGroup(&mut self, ..)` as a one-line delegate to a raw `getBandwidthGroup__raw` (precedent
  `setDefaultTrackers__raw`). That costs +4 and needs no test edit.
- **DEV:**
  - New session.620: `getBandwidthGroup` and `set_blocklist_enabled_quiet` take a raw receiver, and their bodies use
    field places. The reason is that they are reached off the session thread, or without the lock, while another
    thread uses the session (D-19050 form B).
  - CORRECTION session.405: "the `groups` alias is bound again (field place); the index search stays".
- **Residual (record):**
  - torrent.rs:6990, in the empty-group branch, reads `self.session_ref().top_bandwidth_`: a whole-session `&` temporary
    on the daemon thread. It is clean under Tree Borrows. Under Stacked Borrows a whole-object shared retag runs at
    the same time as the session thread's unlocked field writes, such as `alt_speeds_` and `session_stats_`.
  - It is the same class as the daemon's `SessionRef::as_ref` at daemon.rs:82, 334 and 920 (reach sec. 1). It is not
    in the 8, so it is listed, not fixed (Q6).
- **Test:**
  - M3 models a field-place write by another thread under the lock, next to a shared borrow on the session thread.
  - The SB caveat is shown, not hidden: M5 is marked `#[ignore]`. It is the shared whole-object retag next to a write
    to another field. Miri SB reports it and TB passes it, as evidence of the residual.

### I. on_queue_timer (session.rs:4799; queue timer, session thread without the lock), adjacent
- **Upstream:** session.cc:723 `get_next_queued_torrents(torrents(), dir, n_wanted)` with a `tr_torrents&` parameter
  (session.cc:642). The body only calls `get_matching`, which is const.
- **Current:** `get_next_queued_torrents(&mut (*this).torrents_, ..)`. That is a field `&mut` over the very table
  `clamp` reads.
- **Chosen:** (N) on the helper: `torrents: &tr_torrents` (`get_matching(&self)`, torrents.rs:182). The call
  becomes `&(*this).torrents_`.
- **Edits:** session.rs:4654 (parameter) and 4796-4799 (call and SAFETY text: "a shared place borrow of the field").
- **Unsafe:** 0.
- **DEV:** session.618 (as E).
- **Test:** M2. F-1 (sec. 8) concerns this same read against the daemon's locked writer. That is a byte race, not
  aliasing, and outside scope.

### J. tr_sessionSetIncompleteDirEnabled (raw wrapper, session.rs:5571; `(*session).useIncompleteDir__2(enabled)` at 5577)
- **Upstream:** session.cc:1051 `session->useIncompleteDir(enabled);`. It takes no lock; useIncompleteDir is
  `constexpr` (session.h:705).
- **Current:** the port's `useIncompleteDir__2(&mut self)` takes the session lock inside (DEV session.605, BUG-15a).
  The whole-session `&mut` is formed at the call, before that lock, and stays live while the thread waits for the
  lock. That overlaps a `clamp` that holds it.
- **Chosen:** take the lock first.
  - Inside the existing block:
    `unsafe { let _lock = tr_session::unique_lock(session); (*session).useIncompleteDir__2(enabled) }`.
  - The lock that the port already takes (session.605) is now taken before the `&mut` is formed. The inner
    `session_lock()` re-enters the recursive mutex.
  - No new lock and no new lock-order edge: the body writes one bool.
  - Re-entrancy: a caller that already holds the lock (an RPC handler, or a callback under the lock) re-enters, which
    is safe.
  - Under the wrapper's contract (the caller is on the session thread), every other user of the session is then
    excluded: `clamp`, and `tr_torrent::init` on the daemon thread.
- **Edits:** session.rs:5575-5577 (code and SAFETY text).
- **Unsafe:** 0.
- **DEV:** CORRECTION session.605: "tr_sessionSetIncompleteDirEnabled takes the lock before it forms the `&mut`
  (RW-19d); lines + 5577".
- **Strict alternative (Q3):** (R) for `useIncompleteDir__2`. It costs +3 and needs grants for session_test.rs:249
  and bug15a_regress.rs:182.
- **Test:**
  - H1 (sec. 4) is a lock-held assertion hook, run in the container. It fails before the edit and passes after.
  - M4 models the lock taken first.

### K. tr_blocklistSetEnabled (raw wrapper, session.rs:7148; `(*session).set_blocklist_enabled_quiet(enabled)` at 7157)
- **Upstream:** session.cc:1854 `session->set_blocklist_enabled(enabled);`. It takes no lock, and neither does the
  member (session.h:739).
- **Current:** `set_blocklist_enabled_quiet(&mut self)` (1932) is port-only (DEV session.609). It writes
  `settings_.blocklist_enabled` and calls `self.blocklist().set_enabled_quiet(..)` (`&mut blocklists_`).
- **Chosen:** (R).
  - `pub unsafe fn set_blocklist_enabled_quiet(this: *mut tr_session, is_enabled: bool)`.
  - One block holds both field places: `(*this).settings_.blocklist_enabled = ..` and
    `(*this).blocklists_.set_enabled_quiet(..)`. The second replaces the `blocklist()` accessor.
  - The order is unchanged: the settings write, then `set_enabled`, then the caller's emit.
- **Edits:**
  - session.rs:1925-1938.
  - 5187 and 7157: `tr_session::set_blocklist_enabled_quiet(this/session, ..)` inside the existing blocks.
  - rpcimpl.rs:1850: `unsafe { tr_session::set_blocklist_enabled_quiet(tgt, val) }` (+1).
  - session_test.rs:383, a call line only (Q2).
- **Unsafe:** +3: `unsafe fn` +1, the body block +1, rpcimpl +1. If the grant is refused, the twin fallback costs +4.
- **DEV:** session.620 (as H), and CORRECTION session.609 (the receiver is now raw).
- **Alternative (Q1):** take the lock in the wrapper. It costs 0 and is sound under the wrapper's contract, but it
  adds a lock that neither upstream nor the port takes there. That is the form-C objection in D-19050, so it is not
  chosen.
- **Test:** M3, and the existing blocklist_test, rw18_regress G1a and session_test loops, which run the wrapper and
  check the order of effects.

### Unsafe ledger (production; lint on)
| item | A | B | C | D | E | F | G | H | I | J | K | class 4 | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| chosen | 0 | 0 | +3 | 0 | 0 | 0 | 0 | +3 | 0 | 0 | +3 | 0 | **+9** |
| Q1 alt. (C single block, K lock first) | | | +2 | | | | | +3 | | | 0 | | **+5** |

Tests: about +8 in the new test files (model `Send`/`Sync` impls and raw derefs). The changed test lines at 383 and
985 already sit inside `unsafe` blocks, so they add 0.

## 3. Class 4: C-API entries, per function by upstream's form
Upstream session.cc takes the session lock in none of these functions. Its only takers are `clamp` (348),
`tr_sessionLock` (466), `tr_sessionInit` (612), `initImpl` (756), `setSettings` (798) and `tr_blocklistSetContent`
(1870). So none of them gets the lock.

Each one takes `session: &mut tr_session`, so the caller forms the `&mut` (the function forms none). Its production
callers are the RPC handlers, which hold the lock on the session thread (class 1), or there are none.

| function (def) | body | decision | reason |
|---|---|---|---|
| tr_sessionGetAllTorrents 6720 | reads `torrents()` | **narrow** to `session: &tr_session`, body `session.torrents__2().get_all()`. Unsafe 0; DEV session.619. The doctest at 6718 passes `&mut *p` and coerces. | Only reads (upstream session.cc:1629 reads `torrents()`). |
| tr_sessionSetEncryption 4113, ..IncompleteFileNamingEnabled 5525, ..PeerPortRandomOnStart 5683, ..RatioLimited 5735, ..RatioLimit 5745, ..IdleLimited 5777, ..IdleLimit 5787, ..PeerLimit 6167, ..PeerLimitPerTorrent 6202, ..Paused 6224, ..DeleteSource 6247, ..CompleteVerifyEnabled 6948, ..QueueSize 7504, ..QueueEnabled 7538, ..QueueStalledMinutes 7565, ..QueueStalledEnabled 7578 | writes one plain `settings_` field | **leave** | `&self` cannot write a plain field. The field-level form needs a `*mut` parameter: about 60 locked test call lines (reach sec. 4) and +1 per RPC call site (18 functions are RPC-used). Upstream writes the same field from the caller's thread without the lock. |
| tr_sessionLimitSpeed 5935, tr_sessionSetAltSpeed_KBps 5966, tr_sessionSetSpeedLimit_KBps 5902 | writes `settings_` / `alt_speeds_`, then `update_bandwidth` | **leave** | As above. After D, the `update_bandwidth` part needs only `&`. |
| tr_sessionSetDownloadDir 5471, tr_sessionSetIncompleteDir 5547, tr_sessionSetScriptEnabled 7439, tr_sessionSetScript 7463, tr_blocklistSetURL 7205 | `&mut self` setters plus C-string copies | **leave** | Plain-field writes (settings plus the D-111(b) copies). No production caller except the RPC rows under the lock. |
| tr_sessionSetAltSpeedFunc 6139, tr_sessionSetQueueStartCallback 7826, ..RatioLimitHitCallback 7834, ..IdleLimitHitCallback 7842, ..MetadataCallback 7850, ..CompletenessCallback 7858 | writes a callback slot | **leave** | Plain-field writes. The callbacks are read on the session thread without the lock (upstream identical). Tests only. |
| tr_sessionSetRPCWhitelist 7334, ..WhitelistEnabled 7355, ..Password 7375, ..Username 7396, ..PasswordEnabled 7417, tr_sessionSetAntiBruteForceThreshold 7611, ..Enabled 7635 | `rpc_server_` setters (`&mut self`, rpc_server.rs:358 ... 2606) | **leave** | Narrowing would need the rpc_server setters to become `&self` (interior mutability in tr_rpc_server): an RW-scale change outside the ruling. DEV session.402 already records the upstream `const`. |
| tr_sessionClearStats 7883 | `stats().clear()` (`&mut`) | **leave** | Plain-field write. Tests only. |
| The 7 "4 only" methods (setQueueStartCallback 2135 ... useRpcWhitelist 7239) | bodies of the rows above | **leave** | Reached only through a parameter that is already `&mut`. Nothing is formed there. |
| torrent_queue 1644, useAnnounceIP__2 2116, add_file_created 2302; setDefaultTrackers 6962 | no caller / tests only | **leave** | No production `&mut` is formed. |

What is left, in one line: **38 C-API functions keep `&mut tr_session`** (plus the 7 methods reached only through them
and the 4 with no production caller). In production, each of them is reached only under the session lock on the
session thread. Any other caller makes the whole-session exclusivity claim itself, and test-thread callers are
test-only and recorded (reach sec. 4, SF-3). Changing them takes a raw-pointer C-API layer (about 60 test lines, +14 or
more in production). That is a unit for the OWNER (Q6), not part of this ruling.

### Classes 1 and 2 (record only, no code change)
- **Class 1:** 51 functions. A whole-session `&mut` is formed under the session lock on the session thread. The lock
  excludes `clamp` and the daemon's `tr_torrent::init`. They still overlap the daemon main thread's unlocked
  `SessionRef::as_ref` (daemon.rs:82, 334, 920) at the SB level. That is the same residual as in H, recorded in Q6.
- **Class 2:** `initImpl_head` (4569/4881), `bandwidthGroupRead` (3560 on the init caller thread) and `restart_timer`
  at tr_utp.rs:410. Nothing else touches the session at those points. 3560 and 410 change anyway (H, C), as callers
  of a changed function.

## 4. Tests and evidence
New files: `src/tests/rw19d_model.rs` (worker T) and `src/tests/rw19d_regress.rs` (coder B), plus two appended lines in
src/tests/mod.rs. No existing test line changes, except the two granted call lines (Q2).

### 4.1 Miri models (rw19d_model.rs; native, and under Miri SB and TB in the container: `MIRI_ONLY=rw19d scripts/miri.sh tests::rw19d_model`, then again with `MIRI_TREE=1`)
- **Setup:** a reduced model with no production code: `struct Sess { torrents: Vec<u32>, settings: u64, groups:
  Vec<u32>, timer: Option<Box<u32>>, lock: std::sync::Mutex<()> }`, behind a `SendPtr(*mut Sess)`.
- **Thread C** plays `clamp`: it takes `lock`, then reads `(*p).torrents.len()` by field place.
- **Thread S** plays the session thread. It enters the function under test, sets `inside`, waits until C has read
  (`read_done`), and returns. This forces the overlap, so the result does not depend on the schedule.
- The models show the aliasing rule. They do not show that production reaches the overlap; that is reasoning (reach
  sec. 2-3).

| test | S's form | expected | covers |
|---|---|---|---|
| M1 `whole_mut_unlocked_vs_locked_read` (`#[ignore]`, base form) | `fn f(s: &mut Sess)` without the lock, reads `s.settings` | SB: UB (a foreign read of a protected Unique). TB: clean (Reserved, never written at `torrents`). Run with `--ignored`; the log is the "before" evidence. | A-K before |
| M2 `shared_unlocked_vs_locked_read` | `fn f(s: &Sess)` | clean under SB and TB | A, B, D, G, I, tr_sessionGetAllTorrents |
| M3 `field_place_unlocked_vs_locked_read` | `&mut (*p).settings`, `&mut (*p).groups`, `(*p).timer.as_mut()` | clean under SB and TB | C, E, F, H, K |
| M4 `lock_first_then_whole_mut` | `lock` taken, then `fn f(s: &mut Sess)`; C blocks until S releases | clean under SB and TB | J |
| M5 `shared_whole_vs_field_write` (`#[ignore]`) | S holds `&Sess` (protected); another thread writes `(*p).groups` by field place under `lock` | SB: UB. TB: clean. Documents the H residual. | H residual, Q6 |

Before the fixes, M2-M4 pass as well, because they model the target forms. The "fails before" evidence is M1, run with
`--ignored` under SB. M5 under SB is the documented residual, not a failure of this unit.

### 4.2 Real code (rw19d_regress.rs; native and in the ASan group, in the container)
- **H1 `incomplete_dir_wrapper_forms_mut_under_lock`:**
  - The hook: `#[cfg(test)] pub(crate) static RW19D_HOOK: Mutex<Option<fn(*mut tr_session)>>`, called at session.rs
    5577, right before the `(*session).useIncompleteDir__2` call.
  - A new `#[cfg(test)] RecursiveMutex::held_by_current_thread()` in shim/conc.rs reads `Owner.thread`.
  - The test sets the hook to record `SessionLoops::session_mutex(addr).held_by_current_thread()`. It runs the
    wrapper on the session thread through `run_in_session_thread`, as rw19c_regress's helper does, and asserts that
    the recorded value is true and that `tr_sessionIsIncompleteDirEnabled` reads back the value.
  - Before the fix it records false and fails. After the fix it passes.
  - The hook and the test land first, in their own commit with no behaviour change.
- **N1 `clamp_hammer_vs_unlocked_session_paths`:**
  - A `TEST_F` session with one torrent. Thread X calls `tr_session__WebMediator::new(s).clamp(id, 1)` 2000 times
    (100 under Miri is not attempted: the session is not built under Miri).
  - Meanwhile, the session thread runs `tr_sessionUseAltSpeed` on/off (D), `tr_session::on_save_timer` and
    `on_queue_timer` through `run_in_session_thread` (E, I), the J wrapper and the K wrapper, all in a loop.
  - Asserts: the test ends within 60 s (no lock-order deadlock), the alt-speed limits read back as set, and the
    blocklist flag reads back as set.
  - It passes before and after. It is behaviour and deadlock evidence only: neither native runs nor ASan can see
    aliasing (no invalid memory).
- **Existing tests to run after the edits:**
  - session_test, blocklist_test, rw18_regress (G1a, order of effects), bug15a_regress, bug86_regress, utp_test
    (restart_timer), peer_io tests and handshake_test (reconnect), net tests, bandwidth_test, rpc_test,
    rs06_rpcimpl_golden (groupSet, blocklist and incomplete-dir rows), move_test (set_location -> verify_remove),
    resume_test (load_group), rw19c_regress, and the S4 W1/W2 tests (tagged fetch drives `clamp`).
  - ASan groups: session_test, rw19d_regress.

### 4.3 Shown by reasoning only
- That each listed path runs without the lock concurrently with `clamp` (reach sec. 2-3).
- That after the edit no whole-session `&mut` is formed on these paths. Static check for the record:
  `grep -nE "&mut \*(self\.)?session(_)?\b|\(\*(this|session)\)\.(stats|openFiles|torrents|getBandwidthGroup|set_blocklist_enabled_quiet)\(" crates/libtransmission/src/{net,peer_io,tr_utp,session,torrent}.rs`.
  Expected hits: only class-1 sites and the rpcimpl handlers. The coder lists the output in the unit record.
- The lock order (sec. 1). The re-entrancy of J through the recursive mutex.
- That the Tree Borrows claim holds: no edited unlocked path writes `torrents_` bytes.

## 5. S4 contract, closed form (the RW-19d commit replaces S4's "open" condition)
S4 lands first, with a sentence that names RW-19d as open (a106-notes 31). The RW-19d commit replaces that sentence on
the `unsafe impl Send for tr_session__WebMediatorSend`. The S4 contract from wave-2 design sec. 2.3 stays as written up
to "... the curl thread's whole life, so `unique_lock` never takes its field fallback there." and is then followed by:

> "While the curl thread can call `clamp`, no thread holds a `&mut tr_session` over the whole session without the
> session lock (RW-19d). The session thread's unlocked paths borrow the session shared or by field place only:
> tr_netAccept and tr_net_open_peer_socket (net.rs), restart_timer (tr_utp.rs), update_bandwidth, verify_remove,
> on_queue_timer, on_save_timer, closeImplPart2 and getBandwidthGroup. A whole-session `&mut` is formed only under the
> session lock: the RPC handlers, setSettings, initImpl, tr_torrent::init and the incomplete-dir wrapper. It is also
> formed by a caller of a C-API function that takes `&mut tr_session`; that caller makes the exclusivity claim itself,
> and in production every such caller holds the lock. So `clamp`'s locked field-place read of `torrents_` overlaps
> only shared or disjoint borrows. Construction and destruction are separate windows: BUG-101 (the curl thread starts
> in the constructor) and BUG-100 (`Box::from_raw` in tr_sessionClose before the `web_` join)."

The last sentence takes the form that matches the state at the time of the commit:
- When BUG-100 and BUG-101 have landed, it reads "... are closed by BUG-101 and BUG-100 (their commits)".
- While either is open, it reads "... remain open as BUG-101 / BUG-100".

The Sync line becomes: "SAFETY: as above: `now` and `run` touch no session memory, and `clamp` reads under the session
lock only what no unlocked borrow covers exclusively (RW-19d)."

Record: CORRECTION session.617 (contract closed; lines). The BUG-100 and BUG-101 design notes are not on A106-D100 at
writing: that branch equals A106-D99, ea18f6fd. So their windows are named, not described.

## 6. File groups for coders (non-overlapping files)
- **Coder A (sonnet):** net.rs (1776, 2045), peer_io.rs (1068-1070, 1300-1303), tr_utp.rs (283-342, 408-410),
  bandwidth.rs (261, 318).
  - Items A, B and C, and D's bandwidth part.
  - The commit compiles alone, because `&mut` coerces to `&` at session.rs:4136.
  - BUG-95 holds tr_utp.rs:402-405 and peer_io.rs ~985/~1160. RS-01 pass 2 holds peer_io.rs. The second lander
    rebases (D-647 pattern; the COORD names the order).
- **Coder B (sonnet):** session.rs, torrent.rs (6993-6994), rpcimpl.rs (1684, 1850), shim/conc.rs (the test-only
  `held_by_current_thread`) and new src/tests/rw19d_regress.rs (H1, N1), plus the two granted test lines.
  - session.rs lines: 1925-1938, 3559-3560, 3666, 4135-4136, 4654, 4796-4799, 4863-4864, 5187, 5575-5577, 5864, 6444,
    6447, 6720-6723, 7032-7056, 7157, 7661-7664, and the S4 contract lines at the time of the commit.
  - Items D (session part) and E-K, plus tr_sessionGetAllTorrents.
  - Commit order:
    1. The H1 hook and the test (it fails).
    2. The fix commits, one per item group: D+G+getAll; E+F+I; H; J; K.
    3. The contract text.
  - Overlaps to rebase: BUG-99 (closeImplPart2 ~6423-6448), BUG-95 / BUG-98 / RS-05 (ctor ~8086-8143, not touched
    here), S4 (the wrapper insert at ~663 and its contract lines; RW-19d edits those lines after S4 lands), RS-01
    pass 2 (session.rs lint blocks). If RS-01's lint blocks land in session.rs first, B rebases.
- **Worker T (sonnet):** new src/tests/rw19d_model.rs (M1-M5). This file has no dependencies and goes first. One line
  in src/tests/mod.rs per new file; T appends both.
- **Paperwork (haiku):**
  - DEVIATIONS: net.032, tr_utp.013, bandwidth.011, session.618-620, and CORRECTION session.405, 605, 609 and 617.
  - PLAN-units-rewrites RW-19d: status and the leave list of sec. 3.
  - LEDGER, as the cell does.
  - DEV numbers are the next free ones at writing: session.617 is taken by S4. The COORD confirms against the cell
    branch.
- **Reviews:** an opus code review per coder diff, as the OWNER asked for RW-19d.

## 7. Risks
- **R1. SB vs TB.**
  - The fix removes every overlap the reach named between `clamp` and a protected whole-session Unique.
  - Shared whole-object borrows on the session thread (A, B, D, G, I) are still retags over the whole struct. If
    another thread writes any session byte at the same time, Stacked Borrows flags it and Tree Borrows does not.
  - In production, those writers are the daemon thread's locked `tr_torrent::init` (field places after H) and C-API
    callers off the session thread, as in upstream. Stated in M5 and Q6; not hidden.
- **R2. Grants.** H and K need session_test.rs:985 and :383 (Q2). If they are refused, the twin fallbacks cost +1
  each.
- **R3. Lint state.** If RS-01 has not turned `unsafe_op_in_unsafe_fn` on by RW-19d coding time, the in-body blocks
  are optional, and the counts in sec. 2 fall by 1 each for C, H and K.
- **R4. `set_limited` and `set_desired_speed` as `&self`.** They are public on tr_bandwidth. Any caller that relied on
  `&mut` for exclusivity of the band now relies on the mutex, as bandwidth.002 already does for the getters. No
  behaviour change.
- **R5. J's ordering.** The lock is now held across the `useIncompleteDir__2` call, which is a bool write plus its
  own lock and unlock. No callback runs under it, so no lock-order hazard.
- **R6. Rebase load.** session.rs is shared with BUG-99, BUG-100, BUG-101, S4, RS-01 and RS-05 in this cell. RW-19d
  lands last in the wave by the OWNER's plan. The line numbers in sec. 6 are at 15212a09; the coder re-locates them
  by content.

## 8. Finding outside scope (for the COORD; not numbered, not fixed, rule 12)
- **F-1: the `torrents_` table is read without the lock while another thread writes it under the lock.**
  - The session thread reads it without the lock: on_save_timer's snapshot at 4857, on_queue_timer's `get_matching`
    at 4799 (I), and the other timer and pulse paths that do not take the lock.
  - The daemon main thread adds a watch-dir torrent with `tr_torrentNew` (daemon.rs:359). That runs `tr_torrent::init`
    and `addTorrent` (session.rs:8175) under the lock, and the push can reallocate the table.
  - Upstream has the same shape: torrent.cc:904 takes the lock in init on the caller thread, and session.cc:723/747
    read without it (daemon.cc:242 calls `tr_torrentNew` from the daemon's own event base).
  - This is a possible use-after-free of the table's buffer, not aliasing. The reach's "no byte-level race" covered
    `clamp` only.
  - Proposed home: a BUG unit with an ASan stress test (watch-dir adds against the save timer). UPSTREAM_BUGS row if
    confirmed.
- **closeImplPart2 (session.rs:6419-6448) has no `//|` lines** (D-695 gap; upstream session.cc:1490-1516).

## 9. OWNER questions
- **Q1. Unsafe +9 is above the D-19045 cap of +6.** Choose one:
  - (a) Accept +9 (rule-strict forms).
  - (b) +5: C with one block (+2), and K with the lock taken in the wrapper (0). K's lock is not upstream's and not
    the port's (the D-19050 form-C objection), but it is sound under the wrapper's session-thread contract.
  - (c) +6: only K by lock.
  - The recommendation is (a). If the cap must hold, (c).
- **Q2. D-647 grant for two test call lines.**
  - session_test.rs:985 becomes `tr_session::getBandwidthGroup(session, b"p6group")`.
  - session_test.rs:383 becomes `tr_session::set_blocklist_enabled_quiet(session, value)`.
  - Call lines only; no assertion line changes. If refused, use the `__raw` twins (+1 each).
- **Q3. J takes the lock first, at 0** (the lock session.605 already takes, moved before the `&mut`). The strict
  alternative narrows `useIncompleteDir__2` to a raw receiver (+3, plus grants for session_test.rs:249 and
  bug15a_regress.rs:182). The recommendation is to take the lock first.
- **Q4. bandwidth.rs is outside the published RW-19d file list.** It changes 2 receivers to `&self` (D). Is adding it
  to inflight-A accepted?
- **Q5. F-1 home** (sec. 8): a new BUG unit?
- **Q6. Leave list.** It has two parts:
  - The 38 class-4 functions that keep `&mut tr_session` (sec. 3).
  - The whole-object shared borrows that remain: daemon.rs:82, 334 and 920, torrent.rs:6990 `session_ref()`, and
    the class-1 overlap with the daemon thread.
  - Both are SB-only, and both are upstream-shaped. Record them as RW-19d rests for a later "raw C-API layer" unit,
    or close them as accepted?
