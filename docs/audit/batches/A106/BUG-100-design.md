# BUG-100 and BUG-101 design: whole-object Box retags of tr_session while other threads hold raw pointers into it

Worker 106-D100, design only (no product code, no build). Base C100-R 15212a09 + BUG-95/BUG-99 notes (branch A106-D99).
Line numbers are those of 15212a09. This note extends the shared close-path analysis in **BUG-99-design.md** (sec. 2.1
close sequence, sec. 2.3 items X1-X7); it is a separate file so that BUG-99's note stays as reviewed. BUG-99 and
BUG-100 share the review and the silent local test server (BUG-99 sec. 4). BUG-101 (OWNER scope add) is the same
whole-object retag at the other end of the session's life (sec. 8).

Reduced Miri model: `docs/audit/batches/A106/BUG-100-miri-model.rs` (written, **not run**, sec. 5).

## 0. Summary

- `tr_session` has **no `Drop` impl**. The OWNER's `ptr::drop_in_place(session)` + `dealloc` does avoid the Box's
  whole-object Unique retag in today's drop glue, but it is **not an adequate fix**: std's contract for
  `drop_in_place` says that while it runs, the parts of `*to_drop` may be accessed only through the `&mut self` that
  the `Drop::drop` calls receive. The curl thread (until the `web_` join) and the session thread (until the
  `session_thread_` join) read parts of the session during that call. Proposed form: per-field `drop_in_place` in
  declaration order, plus an exhaustive-pattern compile guard, plus `dealloc` (sec. 1, 6).
- **No real data race** (with BUG-99 landed): every field the curl thread reads is declared after `web_` and is
  dropped after the join; the only field the session thread reads late (`announcer_`) is None and its drop glue
  writes nothing (sec. 3). BUG-100 is an aliasing-model defect (Stacked Borrows UB; LLVM `noalias` on the Box in
  principle), port-only.
- BUG-101: the constructor's `Box::from_raw` (8143) + the caller's `Box::into_raw` (4544) split the pointer lineage
  for the whole life of the session, not only the timer-start window: every write through the constructor's `this`
  (mediators, timer closures) invalidates the API pointer under SB, and under TB if Miri retags Box (sec. 8). Fix:
  the constructor returns the raw pointer.

## 1. Drop impls, and what `drop_in_place` does

- `impl Drop for tr_session`: **none** (grep over crates/: session.rs has `impl Drop` only for
  `tr_session__peer_mgr_unique_ptr` (3290) and `tr_session__BoundSocket` (4205)).
- Fields with their own Drop impls on the close path: `web_` -> `tr_web::drop` (web.rs:802-810, startShutdown(0) +
  join of the curl thread); `peer_mgr_` (3290, null since Part2: no-op); `bound_ipv4_/v6_` (4205);
  `session_thread_` -> `tr_session_thread_impl::drop` (session_thread.rs:427-458: loopexit, wait, loopexit, join);
  `ip_cache_` (Rc, BUG-99); the rest are std containers (Box, Vec, Arc, Option, Mutex) and plain values.
- **Without a `Drop` impl** (today), `drop_in_place::<tr_session>` is compiler drop glue: the shim's argument gets a
  Raw retag (no uniqueness), and each field is dropped in declaration order; a field type with a `Drop` impl gets
  `<F as Drop>::drop(&mut field)`, a `&mut` (FnEntry retag with protector) of **that field only**. So no
  whole-object `&mut` is formed by the glue.
- **With a `Drop` impl** (if `tr_session` ever gets one), the glue first calls `Drop::drop(&mut self)`: that **is**
  a whole-object `&mut` with a protector for the call. Under SB the Unique retag is a write access over all of the
  session's bytes, which pops every other tag (the curl thread's MediatorRef, the closures' `this`): the next read
  by the curl or session thread is UB, exactly like today's Box. Under TB it is a protected Reserved: foreign reads
  pass, a foreign write would be UB. The model's case `close_drop_impl` reduces this.
- **But std's contract** (`core::ptr::drop_in_place`, Safety): "While `drop_in_place` is executing, the only way to
  access parts of `to_drop` is through the `&mut self` references supplied to the `Drop::drop` methods that
  `drop_in_place` invokes." `drop_in_place(session)` therefore makes the curl thread's reads of `web_mediator_` /
  `torrents_` and the session thread's reads of `announcer_` (X1) contract violations, whatever a given Miri
  version flags (the shim's Raw retag would pass the model's `close_new` today). The OWNER's form is not sound by
  contract.
- **Form that avoids it:** `drop_in_place(addr_of_mut!((*session).<field>))` for each of the 54 fields in
  declaration order (3314-3375), then `dealloc(session.cast(), Layout::new::<tr_session>())`. Each call's
  `to_drop` is one field; the other threads touch only other fields while it runs (sec. 3 table). It is the same
  order of effects as the drop glue (Rust drops struct fields in declaration order).
  - Cost: about 55 Rust lines under one `[deviation]` tag in place of `drop(Box::from_raw(session))`, and a
    maintenance risk (a new field not added = a leak). The risk is closed at compile time by a guard function with
    an exhaustive struct pattern (no `..`), which fails to build when a field is added or removed:
    `#[allow(dead_code)] fn _tr_session_field_guard(s: tr_session) { let tr_session { utp_timer: _, ..., config_dir_: _ } = s; }`
    (54 more lines, no unsafe).
  - 1:1 shape: upstream's `delete session;` (session.cc:1533) is one `//|` line; the field list sits under it,
    like DEV session.357's current single line.
  - Rejected alternative: drop `web_` first (`drop((*session).web_.take())`) and keep the Box. It reorders 12
    fields (utp_timer .. cache, incl. `verifier_` and `cache`) after `web_`, and the session thread still runs
    (X1) until `session_thread_`, so the Box retag would still alias its reads. It fixes neither part.

## 2. Order of effects

| | upstream ~tr_session (session.cc:1533 `delete session`) | port today (6503) | proposed |
|---|---|---|---|
| thread | caller of tr_sessionClose | same | same |
| order | members in reverse declaration order (session.h); `web_` (1460) before `web_mediator_` (1459) and `torrents_` (1452); `session_thread_` (1356) last but the dirs | fields in declaration order; the struct is declared reversed (3313), so the same order | the same field order, written out |
| curl join | in `~tr_web` (web.cc:227-231) | in `tr_web::drop` (web.rs:806-808) | same |
| session thread stop | `~tr_session_thread_impl` | `session_thread_` drop (session_thread.rs:427-458) | same |
| free | `operator delete` | Box dealloc | `dealloc` with `Layout::new::<tr_session>()` (the layout `Box::new` used at 8016) |

No effect is added, removed or moved. The only change is the kind of pointer the drops go through.

## 3. Who reads what, and when the last read happens

**Curl thread.** It holds `MediatorRef` (web.rs:211), the address of `web_mediator_` taken at session.rs:8088 and
transmuted at web.rs:733, plus `web_mediator_.session_` (the constructor's `this`).
- Each loop turn starts with `deadline_reached()` (web.rs:614 -> 294), which calls `mediator.now()` once a deadline
  exists (`MediatorRef::get` forms `&web_mediator_`, web.rs:218).
- `end` -> `complete` -> `mediator.run` (web.rs:561 -> session.rs:4064-4071) reads `web_mediator_.session_` and
  posts through the registry (address only, session.rs:1606).
- `clamp` (web.rs:338 -> session.rs:4032-4041) reads the registry mutex (address only, 1670; fallback field read of
  `session_mutex_` at 1674 on a registry miss) and `torrents_`.
- `fetch`'s mediator reads (`proxyUrl` -> `settings_`, `bind_address_V4/V6` -> ip cache; web.rs:745-746) run on the
  caller's thread, not on the curl thread.
- **Last read:** on the final turn after `startShutdown(0)` from `tr_web::drop` (web.rs:805), `deadline_reached`
  (294) and then, for each running task, `run` (561); then `break` and thread exit. The closer's own
  `startShutdown(0)` also reads through the MediatorRef (web.rs:791) inside the drop. The join (web.rs:808) orders
  all of these before the closer's later field drops.

**Session thread** (runs until `session_thread_`'s drop). It holds `this` copies in the late closures: X1 reads
`(*session).announcer_` (announcer.rs:3414 and the announce/scrape siblings); BUG-99's closure reads `ip_cache_`.

| field | decl. line | position vs `web_` (3327) | read by | dropped | race? |
|---|---|---|---|---|---|
| announcer_ | 3321 | before | session thread (X1) | before the join, glue reads the None tag only | no: None since Part2, no write by the glue |
| web_ | 3327 | - | not read by others (the curl thread holds `Arc<Shared>`) | joins curl | - |
| web_mediator_ | 3328 | after | curl thread (294, 561, 338 via `&self`) | after the join; no drop glue (raw pointer) | no |
| ip_cache_ | 3330 | after | session thread (BUG-99 closure) | after the join, on the closer | **yes, BUG-99** (fixed there) |
| torrents_ | 3331 | after | curl thread (clamp) | after the join | no |
| session_mutex_ | 3347 | after | curl thread only on a registry miss (1674) | after the join | no |
| settings_ | 3368 | after | not on the curl thread (fetch is on the caller's thread) | after the join | no |
| session_thread_ | 3370 | after | (the session thread's own loop uses its heap object, not the field) | joins the session thread | - |

No field the curl thread reads is destroyed before the `web_` join, and the session thread's late reads touch only
`announcer_` (None) once BUG-99 is in. **No real race**; BUG-100 is the aliasing model only.

## 4. X1 and X7 (BUG-99 note sec. 2.3)

- **X1** (late announcer/scrape done closures, announcer.rs:3410-3419, 3561; announcer_http.rs:550-611, 1118):
  - The aliasing part (the session thread reads through `this` while the Box retag invalidates it) is
    **BUG-100**, closed by the per-field form.
  - The read itself is of a field whose drop glue already ran (`announcer_`, 3321, is dropped before `web_`).
    It is sound in Rust (a None `Option<Box<dyn _>>` is still a valid value; no write). Upstream does the same:
    `announcer_` (session.h:1487) is destroyed before `web_` (1460), so the closures read a member whose lifetime
    has ended (formally UB in C++, benign). Not a separate port finding; see Q2.
- **X7** (the closer's field drops while the session thread runs X1 and BUG-99's closure):
  - `ip_cache_`'s Rc drop: **BUG-99** (session.rs:3330, 6503 -> ip_cache.rs:720).
  - The rest (the drops of `web_mediator_`, `torrents_`, `settings_`, ... under a whole-object Box):
    **BUG-100** (session.rs:6503). No separate finding.

## 5. Evidence: test vs reasoning

- **Test, reduced Miri model** (`BUG-100-miri-model.rs`, std only). Three fields in the port's order (`web` whose
  drop joins a "curl" thread, `med` holding the session pointer, `torrents`); the second thread reads `med` and
  `torrents` through raw pointers after a flag that `Web::drop` sets, so the order is deterministic (no race needed
  for the signal). Expected under SB: `close_old` fails (the read after `Box::from_raw`'s Unique retag),
  `close_fields` passes, `close_drop_impl` fails, `close_new` toolchain-dependent (passes with today's Raw-retagged
  drop shim, so a pass does **not** show soundness: sec. 1 contract). Run once more under `-Zmiri-tree-borrows`;
  expected: the close cases pass (the closer writes only `web`'s bytes before the join), so BUG-100 is SB-only.
  - **Not run in this design:** the named heavy slot `target/heavyA3.lock` was held (`mkdir: File exists`, 10:56),
    and no Miri sysroot exists under target/linux-nightly (scripts/miri.sh builds it, a heavy job). The fix worker
    runs it (heavy slot, dev container) and commits the log; the expected results above are reasoning until then.
- **Reasoning only:** that the real code has the same pattern (Miri cannot run libcurl, libevent and the session
  threads); the field table of sec. 3; the drop order of sec. 2; that today's codegen does not miscompile it.
- **Container non-regression test** (shares BUG-99's silent server, BUG-99 sec. 4): new
  `src/tests/bug100_regress.rs` (+ one `pub mod` line in src/tests/mod.rs):
  `tr_sessionFetch` to the silent `127.0.0.1:<port>` listener (accept, never answer), then
  `tr_sessionClose(session, 1)`. It asserts that close returns within 1-3 s, that the done function ran once on the
  session thread with `did_timeout`, and that the process stays clean under ASan (`scripts/asan.sh test tests`).
  It passes on the base and after the fix: it guards the close path (join, field drops, dealloc), it cannot show the
  aliasing defect. bug99_regress on the same build is the second guard. Hang-loop row:
  `"bug100_regress|libtransmission|tests::bug100_regress|--lib|15|8|"`.
- **Compile-time evidence:** the field guard (sec. 1) builds, and fails when a field is added.

## 6. BUG-100 fix

Edit list (session.rs, 15212a09):
- 6501-6503: replace the comment, SAFETY line and `drop(unsafe { Box::from_raw(session) });` with:
  ```rust
  //|     delete session;
  // [deviation: session.618] BUG-100: the members are dropped one by one, in declaration order (the struct is
  // declared in reverse of the C++ order, so this is ~tr_session's order), each through its own field place, and the
  // allocation is freed after; no whole-object Box or &mut is formed, because the curl thread (until web_'s join)
  // and the session thread (until session_thread_'s join) still read other fields while these drops run
  // SAFETY: session is the live session from tr_sessionInit (Box::new layout); each field is dropped exactly once, in
  // declaration order; while one field drops, the curl and session threads read only fields that are not being
  // dropped (BUG-100 design sec. 3); both threads are joined (web_, session_thread_) before the fields they read are
  // dropped, and before the dealloc
  unsafe {
      std::ptr::drop_in_place(std::ptr::addr_of_mut!((*session).utp_timer));
      // ... the 54 fields, 3314-3375, in this order ...
      std::ptr::drop_in_place(std::ptr::addr_of_mut!((*session).config_dir_));
      std::alloc::dealloc(session.cast::<u8>(), std::alloc::Layout::new::<tr_session>());
  }
  ```
  (If the existing `//| delete session;` line is elsewhere in the block, keep it where it is.)
- After the struct (3376): the `_tr_session_field_guard` function of sec. 1, under the same tag.
- 3313 struct comment `[gap: drop order]`: add "tr_sessionClose drops the fields in this order by hand (BUG-100)".
- DEVIATIONS.md: amend DEV session.357's text ("frees it with `Box::from_raw`" -> "frees it field by field, see
  session.618"), and add:
  `DEV session.618 | crates/libtransmission/src/session.rs | <line of the field drops> | p6-fix | libtransmission/session.cc:1533 | BUG-100: tr_sessionClose drops the session's members one by one through their field places, in declaration order (= ~tr_session's reverse member order), then deallocates; it used Box::from_raw, whose whole-object Unique retag (and noalias) covered fields that the curl thread (until web_'s join) and the session thread (until session_thread_'s join, late announcer closures) still read through raw pointers: UB under Stacked Borrows and against drop_in_place's contract had the whole object been passed to it; no real data race (every field those threads read is dropped after their join; BUG-99 moved ip_cache_). Port-only (upstream's delete has no aliasing model). Same order of effects. A compile-time guard with an exhaustive struct pattern keeps the list complete. Evidence: docs/audit/batches/A106/BUG-100-miri-model.rs; test tests::bug100_regress.`
- **Unsafe delta: 0** in product (one block replaced by one block). Test file: about 3 blocks (`tr_sessionFetch`,
  `tr_sessionClose`, the session pointer), each with its own SAFETY line.
- **UPSTREAM_BUGS: no row.** Upstream's `delete` has no whole-object aliasing claim. The X1 read of a destroyed
  member is upstream-same and benign (Q2).

## 7. Separate finding for the COORD (not numbered, not fixed here)

**F-100a, web.rs:733 + session.rs:8088.** The MediatorRef is a transmuted `&mut` of `web_mediator_`, so it carries a
Unique tag. Under SB, any later read of those bytes through the session pointer pops it: a whole-object `&self` call
such as `timerMaker()` (8100-8104, 1543) or `configDirLockStatus()` (8133), or any `&self` method for the rest of the
session's life. So the curl thread's every `mediator.get()` (web.rs:218) is SB-UB from construction on, whether or
not BUG-100 is fixed. TB: no UB (no foreign write to those bytes).
Fix: hand `tr_web::create` a raw pointer from `addr_of_mut!((*this).web_mediator_)` (SharedRW), or keep the `&mut`
parameter and store `ptr::from_mut(mediator)` (a raw retag) instead of the transmute. It is one line each, in
BUG-100's or a separate unit. The model's `build` already uses the raw form.

## 8. BUG-101: the constructor round trip (session.rs:8016, 8111-8115, 8133, 8143; caller 4544)

**Pointers.**
- The constructor makes `this_ptr = Box::into_raw(Box::new(...))` (8016). Every loop-thread holder gets copies of
  it (same tag T0): the three timer closures (8100-8104: `on_now_timer`/`on_queue_timer`/`on_save_timer(this)`),
  and the mediators of alt_speeds, port forwarding, ip cache, web, announcer_udp, announcer, peer_mgr and rpc
  server (8080-8098).
- The timers are started at 8111-8115, the first fire after 1 s.
- The constructor's last whole-object uses: `(*this_ptr).configDirLockStatus()` (8133, a `&self` of the whole
  session), then `Box::from_raw(this_ptr)` (8143, a Unique retag).
- tr_sessionInit then makes `session = Box::into_raw(box)` (4544, tag T9, a child of the Box tag). Every API caller
  and `tr_sessionClose` use T9 from then on.

**Hazard.**
- Under SB, any write through T0 after 8143 pops the Box tag and T9. Timer writes count (on_now_timer:
  alt_speeds_ via `set_active__2`), and so do mediator writes for the whole life of the session (peer_mgr,
  announcer, ...). The next API use of T9 is then UB.
- Under TB, if Miri retags Box (as `&mut`), a foreign write through T0 disables the Box tag. T9 is that tag, so
  the result is the same UB.
- The 8133 `&self` retag is a read access over the whole object. Under SB it pops a Unique the loop thread holds at
  that instant: on_now_timer's `&mut now_timer_` (4640). That only happens if a timer fires within the microseconds
  between 8111 and 8143, so in practice only after a preemption of more than 1 s.
- **No real data race:** 8133 reads `config_dir_lock_` and 8139 reads `config_dir_`; no loop-thread code writes
  either, and the Box retags read nothing. It is the aliasing model only. It does not end with the timer window:
  the split lineage lasts as long as the session.

**Fix** (smallest change that keeps the order of effects):
- `new` (7990) and `new_with_rpc_func` (7996) return `*mut Self`; 8142-8143 become `this_ptr` (the comment and
  unsafe block go).
- 4544 becomes `let session = tr_session::new_with_rpc_func(...)` with no `Box::into_raw`. These are the only
  callers (grep over crates/ and tools/). The 7986 comment "the constructor ends with `Box::from_raw`" is updated.
- 8133: `(*this_ptr).configDirLockStatus()` becomes `(*this_ptr).config_dir_lock_.status()`. That is the getter's
  body (1713) on the field place, so no whole-object reference is formed after the first timer start.
- All session pointers are then T0 copies; SB sees no conflict between users of the same tag.
- Moving the timer starts after the warning would also close 8133. I reject it: it reorders `//|`-mapped upstream
  lines (session.cc:2291-2293 before 2299), and it does not touch the lineage split, which is the larger part.
- Upstream (session.cc:2275-2310): `new tr_session` returns the raw pointer with no ownership retag, and the
  constructor also starts the timers (2291-2293) before `configDirLockStatus()` (2299). The order of effects is
  kept exactly. **No UPSTREAM_BUGS row**: there is no aliasing model in C++, and the plain member read has no
  concurrent writer. The arming of the session-thread timers from the constructing thread is BUG-98's subject (F-1).
- **Unsafe delta:** -1 (the 8143 block); 8133 stays inside its existing block.
- **DEV row:** `DEV session.619 | crates/libtransmission/src/session.rs | 4544, 7990, 7996, 8133, <ctor return line> | p6-fix | libtransmission/session.cc:2275, libtransmission/session.cc:2299, libtransmission/session.cc:607 | BUG-101: tr_session::new / new_with_rpc_func return the raw pointer made by Box::into_raw at construction (upstream: new tr_session), and tr_sessionInit uses it as is; they returned Box<Self> via Box::from_raw, and tr_sessionInit took Box::into_raw again, so the API pointer descended from a Box retag made after the timers had started, while the timer closures and the mediators kept the constructor's pointer: every write through the latter invalidated the former under Stacked Borrows (and under Tree Borrows when Box is retagged). The warning's lock status is read on the field place (the getter's body), so no whole-object reference is formed after the first timer start. No real data race; same order of effects. Evidence: docs/audit/batches/A106/BUG-100-miri-model.rs cases ctor_roundtrip/ctor_raw.` (DEV session.613's "keeps its signature" note for `tr_session::new` is amended: the return type changes, and it has no caller outside session.rs.)
- **Evidence:** the model's `ctor_roundtrip` (expected to fail under SB, and under TB if Box is retagged) and
  `ctor_raw` (expected to pass). The real constructor is reasoning only. The existing session tests (every test
  that calls tr_sessionInit) are the non-regression set, and no new container test is needed (no behaviour
  change).

## 9. Order with BUG-99, BUG-95, BUG-98

BUG-99, then BUG-100, then BUG-95 (row 5 text), as BUG-99 sec. 5. BUG-101 is independent of BUG-100 (different
lines: 4544/7990-8143 vs 6501-6503). BUG-98 touches 8086-8104 near BUG-101's 8133/8143; whoever integrates second
rebases (D-647). BUG-100's SAFETY text relies on BUG-99 (no late `ip_cache_` user): land BUG-99 first.

## Questions for the COORD

1. F-100a (sec. 7): fold the one-line MediatorRef fix into BUG-100's unit, or file it separately?
2. X1's read of a destroyed member during ~tr_session is upstream-same (formally UB in C++, benign). Add an
   UPSTREAM_BUGS note, or leave it to the design notes?
3. The Miri model was not run (heavyA3 held, no Miri sysroot built). Should the fix worker run it, or a separate
   heavy job?
