# BUG-100 / BUG-101 design review (106-RD100)

Reviewer 106-RD100, read only. Reviewed: `BUG-100-design.md` and `BUG-100-miri-model.rs` at A106-D100 69e566ef,
against product code at 15212a09 and `upstream/libtransmission/session.{h,cc}`. Every claim below was re-derived from
the code; nothing was built or run.

## Verdicts

| bug | verdict |
|---|---|
| BUG-100 (close-side whole-object Box retag, session.rs:6503) | **ACCEPT WITH CHANGES** (M1-M4) |
| BUG-101 (ctor round trip, session.rs:8016/8133/8143, caller 4544) | **ACCEPT** (S3 wording only) |
| F-100a (MediatorRef keeps the `&mut` tag, web.rs:733, session.rs:8088) | real; **fold into BUG-100**, with the addr_of_mut form only (M3) |

## Checks

**(1) `drop_in_place(session)` on a type without a Drop impl.** The claim is right. `core::ptr::drop_in_place`'s
Safety section says that while it runs, parts of `*to_drop` may be accessed only through the `&mut self` handed to the
`Drop::drop` calls it makes. The curl thread (web_mediator_, torrents_) and the session thread (announcer_) access
parts of `*session` during that call, so the OWNER's form violates the contract whatever a given Miri does with the
shim's argument. The glue for a struct with no Drop impl retags each field only when the field's type has a Drop impl
(`&mut field`, FnEntry with protector). No whole-object `&mut` is formed. Sec. 1 gets this right.

**(2) Per-field form.**
- Order. I checked the port's 54 fields (3314-3375, count 54) one by one against session.h 1340-1510. The port's
  declaration order is exactly the reverse of upstream's, so the Rust drop order (declaration order) equals C++'s
  member destruction order (reverse declaration). Examples: rpc_server_, dht_, announcer_, announcer_udp_, lpd_,
  peer_mgr_, cache, web_, web_mediator_, ip_cache_, torrents_; bound_ipv6_ before bound_ipv4_; the callbacks
  alt_speed .. queue_start; timer_maker_ before session_thread_; config_dir_ last. Today's Box drop uses the same
  glue order, so writing the order out changes no effect. Correct.
- Layout and dealloc. 8016 is `Box::into_raw(Box::new(Self{..}))`, i.e. the Global allocator with
  `Layout::new::<tr_session>()`, so `dealloc(session.cast(), Layout::new::<tr_session>())` matches. Correct.
- Compile guard. An exhaustive `let tr_session { f: _, .. }` pattern with no `..` does fail to build when a field
  is added (E0027) or removed. **But it does not tie the drop list to the struct.** A field added to the struct and
  the guard but forgotten in the drop list builds and leaks. A wrong order in either list also builds. Sec. 1's
  "closed at compile time" overstates it (S1).
- **Unwind: a behaviour change on a designed path (M1).** Today the glue keeps dropping the remaining fields when one
  field's drop panics, and the Box frees the allocation. `tr_session_thread_impl::drop` deliberately re-raises a
  session-thread panic after the join (`resume_unwind`, session_thread.rs ~471, review 104-RV9), and
  `TR_ASSERT!`s in that drop panic in test and debug builds. In the proposed straight-line block, a panic in
  `session_thread_`'s drop skips blocklist_dir_, torrent_dir_, resume_dir_ and **config_dir_lock_** (the config-dir
  lock is then held until process exit), plus config_dir_ and the dealloc. Sec. 2's "no effect is added, removed or
  moved" is false on this path.

**(3) "No real race once BUG-99 is in".**
- Curl side: verified. web_ (3327) comes before web_mediator_ (3328), ip_cache_ (3330), torrents_ (3331) and
  session_mutex_ (3347). `tr_web::drop` (web.rs:802-810) calls startShutdown(0) and then joins. The closer's own
  startShutdown read goes through web_mediator_, which is not inside the field being dropped.
- Session side: **not shown (M2).** Sec. 3 and the SAFETY text cover only the announcer done closures (X1) and
  BUG-99's ip-cache closure. On the deadline exit, the curl thread's last turn posts **every** running task's done
  function to the session thread (`WebMediator::run`, session.rs:4064-4071). That includes rpcimpl's
  `onPortTested` / `onBlocklistFetched_owned` (rpcimpl.rs:1301, 1359) and `tr_sessionFetch` client callbacks.
  - `onBlocklistFetched_owned` on a 200 response forms a whole-object `session_ref(session)` (`configDir()`) and
    writes `blocklists_` through `tr_blocklistSetContent`.
  - Every rpc path ends in `tr_rpc_idle_done` -> the RPC response callback (rpc_server_ is dropped at 3319).
  - These run on the session thread while the closer drops the fields before session_thread_ (3370). Possibly a real
    race. It is probably upstream-same (upstream destroys in the same order), but the design has to enumerate it.
- The per-field contract also covers `session_thread_` itself. A late closure that reads
  `(*session).session_thread_` (amInSessionThread asserts, run_in_session_thread) accesses part of `to_drop` while
  `drop_in_place(&session_thread_)` runs. The design should state whether any late closure does that.

**(4) BUG-101.** The two lineages are re-derived correctly:
- T0 is `this_ptr` (8016), copied into the timer closures (8100-8104) and the mediators (8080-8098).
- T9 is Box::into_raw at 4544, a child of the Box retag at 8143.
- A write through T0 pops T9 under SB.

The fix keeps the order of effects (upstream 2291-2293 before 2299). The 8133 replacement is exactly the getter's body
(session.rs:1713). The only caller is 4544: `tr_session::new` (7990) has no caller, and no test calls either
constructor directly (git grep at 15212a09). Unsafe delta -1 is right. DEV numbers session.618/619 are free (617 is
BUG-99). Wording problem: sec. 8's "All session pointers are then T0 copies; SB sees no conflict" is too strong (S3).

**(5) Miri model.**
- close_old FAIL: right. The Box argument of `drop` is protected while the glue runs, and the curl read through T0
  pops it.
- close_fields PASS: right.
- ctor_roundtrip FAIL and ctor_raw PASS: right.
- **close_drop_impl is mis-predicted (M4).** `S2::drop` has an empty body, and its protected `&mut self` ends before
  the field glue runs `Web::drop`. The curl read comes later and goes through T0 itself, which is the granting item
  below the `&mut`, so it is not popped. Expected result: **PASS**, not FAIL.
- The model's `build` uses the raw addr_of_mut mediator. It therefore does not reproduce the real web.rs:733 Unique
  tag (F-100a), and close_fields' PASS says nothing about the real code until F-100a is fixed (S2).
- Running it: scripts/miri.sh runs only crate tests (module list, one Miri process per test, results tsv). The
  simplest route is to put the cases as `#[test]`s in a new `src/tests/bug100_miri_model.rs` and run
  `MIRI_ONLY=bug100_miri_model scripts/miri.sh tests::bug100_miri_model`, then once more with `MIRI_TREE=1`. This
  needs a heavy slot and the dev container. Under plain `cargo test` every case passes, so it is harmless there.

**(6) F-100a.** Real under SB:
- The transmute (web.rs:733) keeps the Unique child tag of `&mut (*this).web_mediator_` (8088) and does no raw retag.
- The next whole-object `&tr_session` read pops it. `timerMaker()` at 8100 is one, only microseconds after the curl
  thread is spawned at web.rs:736. From then on every `mediator.get()` (web.rs:218) on the curl thread is SB-UB.
- No UB under TB, because nothing writes those bytes.
- It must be fixed for BUG-100's SB claim to mean anything, so fold it in.
- Use only the `addr_of_mut!((*this).web_mediator_)` raw form, which carries T0 (`tr_web::create` takes `*mut dyn`).
  **Reject `ptr::from_mut(mediator)`.** It gives a SharedRW child of the `&mut` tag, which any later whole-object
  `&mut tr_session` pops, and session.rs has about 96 `&mut self` methods (e.g. `torrents(&mut self)` at 1624).

**(7) X1 upstream.** The port side is right: dropping a None `Option<Box<dyn>>` writes nothing. On the upstream
side the design undersells it. libstdc++'s `~unique_ptr` stores `nullptr` into the member even when it is already
null, so upstream has a formal data race (a non-atomic write against the session thread's read), not just a read
after the member's lifetime ended. It is benign (null over null). It merits a one-line UPSTREAM_BUGS **note**
(deadline exit only). Combine it with M2's rpc done-function findings if those prove upstream-same.

## Must-fix
- **M1** Keep the unwind behaviour. Run each field drop under `catch_unwind(AssertUnwindSafe(..))`, keep the first
  payload, drop all remaining fields, dealloc, then `resume_unwind`. Or document the leak (incl. the config-dir lock)
  in DEV session.618 and get the COORD's acceptance.
- **M2** Sec. 3 and the SAFETY text must enumerate every web done-function owner that can run late on the deadline
  exit (rpcimpl port test, blocklist update, `tr_sessionFetch` clients, the announcer, ip_cache), say which fields
  each reads or writes and when, and say whether any late closure reads `session_thread_`. A real late access to
  blocklists_, rpc_server_ or settings_ becomes a separate finding to the COORD. The SAFETY line must not claim
  more than is shown.
- **M3** Fold F-100a into BUG-100 with the addr_of_mut / `*mut dyn` form only (reasons in (6)).
- **M4** Fix close_drop_impl's expected result (PASS). Or make the model show what sec. 1 claims: drop the fields
  inside `S2::drop` (through `&mut self`), so the curl read happens under the protector, and then FAIL is expected.

## Should-fix
- **S1** Generate the drop list and the guard pattern from one macro field list, so that they cannot diverge. Word
  the guard's claim as "added or removed field forces an edit", not "closed at compile time"; the order stays
  review-checked.
- **S2** Add a model case with the real transmuted `&mut` mediator plus one whole-object `&*s` read after `build`
  (expected FAIL under SB), and the same case with the addr_of_mut fix (expected PASS).
- **S3** Narrow sec. 8's "SB sees no conflict". Whole-object `&mut self` calls on the session thread (protected
  Unique) that overlap curl-thread reads through T0 remain SB-UB. That residual class is not closed by BUG-100 or
  BUG-101; say so and point at the existing work item.
- **S4** Run the model through scripts/miri.sh as crate tests (see (5)). Commit the SB and TB logs before landing.
