# RW-19 code review, stage S5 (A88, worker 88-R8 opus; no build)

Reviewed: code commit c70df0a2 and note commit d112ba63 (parent 3a9e8c45), branch A88-RW19.
`git diff 3a9e8c45 d112ba63`: DECISIONS.md, DEVIATIONS.md, timer.rs, timer_ev.rs, session.rs, handshake.rs, tr_lpd.rs,
ip_cache.rs, port_forwarding.rs, tr_dht.rs, peer_mgr.rs, tests/{dht_test, handshake_test, ip_cache_test, lpd_test}.rs,
tools/difftest/src/lib_dht.rs, tools/difftest/src/bin/difftest_peer/session_modes.rs,
docs/audit/batches/A88/RW-19-code-note.md. Against: RW-19-design.md stage 5 (r3) and RW-19-design-review-r3.md (L1,
L2), the "Stage 5" section of RW-19-code-note.md, all read with `git show d112ba63:<path>`. Lines are of d112ba63,
`crates/libtransmission/src/` unless named.

## Verdict: ACCEPT

0 BLOCKER, 0 HIGH, 0 MEDIUM, 3 LOW (text and comment only; none blocks the gate).

## Checks

### 1. S5 matches the design
- Files: exactly the S5 list of design sec. 6 (9 production files, 4 test files, 2 difftest files) plus records. None
  of the "source-compatible, not edited" files is in the diff (announcer.rs:621, rpc_server.rs:2092, peer_io.rs:911,
  peer_msgs.rs:2644, tr_utp.rs:383, webseed.rs:357, watchdir_*.rs, crates/daemon). No B83 or track C file touched.
- timer.rs:150-161: `create`, `create__2`, `create__3` take `&self`; default bodies unchanged. timer_ev.rs:62-66 and
  :466-469: trait impl and inherent `EvTimerMaker::create(&self)`.
- session.rs:1895-1897: `tr_session::timerMaker(&self) -> &dyn TimerMaker` via `as_deref().unwrap()` (the existing
  unwrap, only `_mut` dropped). Four session mediators (Dht :391/:431, PortForwarding :490/:537, Lpd :712/:748,
  IPCache :823/:847): inherent + trait impl take `&self`, body `(*self.session_).timerMaker()` in the existing block.
- Mediator traits handshake.rs:55, tr_lpd.rs:109, ip_cache.rs:91, port_forwarding.rs:64, tr_dht.rs:260 -> `&self`
  returning `&dyn TimerMaker`.
- peer_mgr.rs:1489, :3651 take `*const (dyn TimerMaker + 'static)`; :1492 field built with `cast_mut()`; :1534-1537
  `as_ref()` in the existing block; :1587 trait impl; :4014 `(*session).timerMaker() as *const dyn TimerMaker` in the
  existing block. tr_peerMgr::new uses the parameter only as `(*timer_maker).create__2(..)` (:3682, :3686, :3693),
  shared access. Matches design "`*mut dyn` storage -> `*const dyn`/`NonNull` from `&dyn`".

### 2. Precondition "no maker mutates state on create"
Every `impl TimerMaker for` in the tree (`git grep` over crates and tools, d112ba63; there are exactly six):
- `EvTimerMaker` (timer_ev.rs:62, :466): `Box::new(EvTimerHandle::new(self.event_base_))`; reads the `*mut event_base`
  field only (the libevent base is reached through the raw pointer, as before; no maker field written). Struct is
  `Copy`, no cell.
- port_forwarding.rs:655 `MockMaker` (tests_bug43b): clones two `Rc`s.
- tests/dht_test.rs:756 `DhtTest__MockTimerMaker`: wraps `self.real_timer_maker_.create()` (EvTimerMaker, `&self`).
- tests/ip_cache_test.rs:63 `IPCacheTest__MockTimerMaker`: unit struct.
- tests/handshake_test.rs:1272 `Rw12ManualTimerMaker`: `Arc::clone(&self.slot)`; the slot Mutex is written only by
  the timer's `set_callback`, not by create.
- tools/difftest/src/lib_dht.rs:106 `MockTimerMaker`: wraps its EvTimerMaker.
Every `timer_maker()`/`timerMaker()` accessor (session mediators, HandshakeMediator, handshake/lpd/ip_cache/dht/
port_forwarding test mediators, Rw12TimerMediator, difftest MediatorMock/MockMediator, the five ip_cache_test local
mediators delegating to `self.base`) returns a field reference or `(*session).timerMaker()`; none writes. Holds.

### 3. No `&mut` across re-entry; interior mutability
- No interior mutability added (no Cell/RefCell/UnsafeCell in the diff; timer_ev.rs:398 `running_alive_` is
  pre-existing and unrelated). Nothing becomes Sync or Send: `dyn TimerMaker` has no Sync bound, so `&dyn TimerMaker`
  is `!Send` and cannot cross a thread without a raw pointer, as before.
- The change only weakens borrows: every former transient `&mut tr_session` (via `(*session_).timerMaker()`) and
  `&mut` maker is now shared. handshake.rs:225 and tr_lpd.rs:565/:569 go through `mediator()` (`&*self.mediator_`,
  handshake.rs:247, tr_lpd.rs:646) instead of `mediator_mut()`; the shared borrow ends with the statement (create
  returns an owned Box), before the field store. session.rs:6717, :8360-8364 assign the field after the
  `timerMaker()` borrow ends. tr_dht.rs:548-552 unchanged text, now shared.
- HandshakeMediator's pointer now derives from `&dyn` (SharedReadOnly) and is only read (`as_ref`, create(&self)); the
  old `*mut` from `&mut dyn` was strictly stronger. Sound. See LOW-3 for the field type.

### 4. No behaviour change
Same calls in the same order: ip_cache.rs:498 still makes two timers before the move; tr_peerMgr::new bandwidth,
peer_info, rechoke in order; lpd announce then dos; dht announce/bootstrap/periodic; handshake timer then start. Timer
ownership and drop points unchanged (only receivers and return types change). Review r3 L1: `git diff 3a9e8c45
c70df0a2 | grep -E '^[-+][[:space:]]*//\|'` is empty. L2: no assert/unwrap/panic added.

### 5. Extra edits beyond the line list
handshake.rs:225 (`mediator()`), tr_lpd.rs:565/:569 (`mediator()`), ip_cache.rs:495 (`mut` dropped on
`mediator_in`, which `timer_maker(&self)` no longer needs) are in S5 files, harmless, and recorded in the note and
D-9450.

### 6. D-697 (changed existing-test lines)
All 29 changed test lines are listed with reasons, line numbers checked against `git diff -U0 3a9e8c45 c70df0a2`
(old side): dht_test 742, 757, 832, 834, 899; handshake_test 164, 246, 1273, 1284; ip_cache_test 55, 64, 150, 152,
165, 274, 393, 447, 554, 639; lpd_test 125, 195; port_forwarding.rs 655, 676-677; lib_dht 107, 149-150;
session_modes 570. Each is a receiver/return type forced by the trait; no expectation changed, no test removed.

### 7. Unsafe
`scripts/count-unsafe.sh` (read first) on `git archive` copies of `crates` at 3a9e8c45 and d112ba63: both rc 0,
`TOTAL unsafe=1833 SAFETY=1890`, per-file output identical (`diff` empty); split by path (`/tests/`, `_test.rs`)
production 1230, tests 603 on both. Note's figures (measured Δp 0 / Δt 0, booked 0 / 0) confirmed.

### 8. Records
- DEV timer.001: upstream refs all correct (timer.h:65 `create() = 0`, timer-ev.h:28, session.h:569, handshake.h:74,
  tr-lpd.h:52, ip-cache.h:53, port-forwarding.h:34, tr-dht.h:102, peer-mgr.cc:116, each the non-const declaration);
  timer.rs:150 is the tag line. One text error: LOW-1.
- DEV peer_io.118 text fix: accurate (peer_io.rs:911 in `tr_peerIo::new` now forms `&tr_session`). The SAFETY comment
  above the same lock was not updated: LOW-2.
- D-9450: accurate (files, extra edits, unsafe 1230/603, note pointer).

## Findings

### LOW-1. "five session mediators" should be "four"
DEVIATIONS.md:2253 (DEV timer.001) and RW-19-code-note.md:307 ("the five session mediators' inherent ...", listing 8
lines = 4 mediators x 2). session.rs has four mediators with a maker accessor (Dht, PortForwarding, Lpd, IPCache).
Required: replace "five" with "four" in both places (with S6's records or the cell paperwork).

### LOW-2. Stale SAFETY comment at peer_io.rs:945
It still reads "the `&mut tr_session` call in `new` (`timerMaker`)"; since S5 that call forms `&tr_session` (the DEV
row peer_io.118 was updated, the comment was not). peer_io.rs is outside the S5 file list, so not fixable in S5.
Required: reword to "the `&tr_session` call in `new` (`timerMaker`)" when peer_io.rs is next held (RW-19b or any cell
holding it), or note it as a known stale comment in the code note.

### LOW-3. HandshakeMediator keeps a mutable-typed pointer from a shared source
peer_mgr.rs:1492/:1566 store `NonNull<dyn TimerMaker>` built with `cast_mut()` from a `&dyn`-derived pointer. Sound
today (only `as_ref` at :1537), but a future `as_mut()` would compile and be UB. Optional: a one-line comment on the
field (":1566, read only; derived from `&dyn TimerMaker`, never `as_mut`"), or a `*const` field later (RW-19b). No
unsafe change either way.
