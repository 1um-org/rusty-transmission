# BUG-100 note: tr_sessionClose frees the session field by field (A106, worker 107-C100)

Branch A106-C100 (from A106 head d55e5221 + the A106-C102 picks d0e7acab..ee15cb2e). Design:
BUG-100-101-102-drop-design.md sec. 6-7 and 10; reviews BUG-100-101-102-drop-review.md (107-RD102), A106-RD100
0ede0e53 (M1-M4, S1-S4), C102-xthread-drop-review.md (107-RX102), BUG-102-closed-flag-addendum-review.md sec. 7
(T2). OWNER rulings D-19061/D-19062 and COORD 107's brief. DEV session.618 (new), session.357 (amended).
Line numbers are those of the fix commit on A106-C100.

## The bug

`drop(unsafe { Box::from_raw(session) })` at the end of tr_sessionClose formed a whole-session `Box` (a protected
Unique retag of the whole object for the drop) while other threads could still read the session through older raw
pointers. After BUG-102 (C102, session.621) and its closed flag (session_thread.017) the curl half is gone: web_ is
joined on the session thread in closeImplPart2 before the promise, and no closure runs on the session thread after the
close guard. What is left is the retag itself, and the session thread, which lives until session_thread_'s drop (field
49) joins it. Upstream: `delete session` (session.cc:1533), member destructors in reverse declaration order.

## The fix (session.rs)

- 3361: struct comment: "tr_sessionClose drops them in this order by hand, field by field (BUG-100, ...)".
- 3425-3439 `with_tr_session_fields!`: the one list of the 54 fields, in declaration order (= ~tr_session's order:
  session.h reversed, as the struct already is, R4.7).
- 3443-3451 `tr_session_field_guard!` + `_tr_session_field_guard`: `let tr_session { f1: _, ..., f54: _ } = s;` from
  the same list. A field added to or removed from tr_session without an edit of the list fails to build (E0027); a
  field listed twice fails (E0025). The compiler does not check the order; test T0 does (from the source text).
- 3454-3461 `tr_session_drop_fields!`: per field
  `catch_unwind(AssertUnwindSafe(|| drop_in_place(addr_of_mut!((*session).f))))`; the first payload is kept.
- 6687-6707 tr_sessionClose: one `unsafe` block expands the list into the drops, then
  `dealloc(session, Layout::new::<tr_session>())` (the layout of the constructor's `Box::new`, 8251); after the block
  the first panic, if any, is re-raised with `resume_unwind`. `# Safety` of tr_sessionClose: "frees the session (field
  by field, then dealloc; BUG-100)".

## Panic behaviour (OWNER: keep today's)

- One panicking field (in practice session_thread_'s drop re-raising a session-thread panic, session_thread.rs:472):
  the remaining fields are dropped (blocklist_dir_, torrent_dir_, resume_dir_, config_dir_lock_ releases the lock
  file, config_dir_), the memory is freed, the panic continues out of tr_sessionClose. Same as the glue (T1 pins the
  glue's behaviour; T2 shows it for the session).
- A second panicking field: the process aborts (`std::process::abort()`, SIGABRT), as the glue does (a panic while
  unwinding: "panic in a destructor during cleanup"; OWNER ruling after review RC100 M2: today's behaviour is kept, the
  earlier catch-and-discard is removed). T3 asserts the abort in a child process; T1b shows the same case on a plain Box.
  Argument that both cases equal the Box drop: the glue drops fields in order, and a panic in a field drop continues the
  unwind through the remaining drops; a panic in one of those is a panic in a destructor during cleanup, which aborts.
  The macro runs each drop under `catch_unwind`, so the first panic is stopped at its field, the later fields are
  dropped (and freed) normally, and the payload is re-raised after the dealloc: remaining fields dropped, memory
  freed, panic continues. A drop that panics while `first_panic` is already set is the "panic while unwinding" case, and
  the macro calls `abort()` for it: the same observable result (SIGABRT, no unwind). T1 (first panic) and T1b (second
  panic, child process, SIGABRT) pin the glue; T2 and T3 show the session's behaviour for the same two cases.
- panic=abort profiles: unchanged (no unwinding at all).

## F-100a: removed by RW-19c S4, no fallback commit

Before S4 the curl thread reached web_mediator_ through a transmuted `&mut (*this).web_mediator_` (a Unique child tag
that a whole-session retag pops; RD100 (6)). S4 (3c4a47a3, DEV web.613 and session.620) removed it:
- web.rs:697 `tr_web::create(mediator: Box<dyn tr_web__Mediator + Send + Sync>)`; web.rs:726 stores the Box in
  `MediatorRef` (web.rs:210), no transmute; `MediatorRef::get` (212) derefs the web object's own Box.
- session.rs:8324 `tr_web::create(Box::new(tr_session__WebMediatorSend(tr_session__WebMediator::new(this))))`, `this`
  being the constructor's raw pointer (`this_ptr`, 8251; BUG-101 session.619 keeps it as the only lineage).
- So the curl thread holds no reference into a session field (review A106-RC45, RW-19c-wave2-code-review.md "Drop order
  and threads of the owned mediators"); the S4 SAFETY text (session.rs:666-677, comment commit 0fe29f28) names
  closeImplPart2's `web_.take()` drop (session.621) as the close path. Model pair: fa_transmute FAIL / fa_owned PASS
  (written; see Miri below).

## T2 redesign (rationale)

Design sec. 7.2 drove the session-thread panic with a closure `R` that requeued itself with `queue_session_thread`
until hook H1 set a flag. H1 runs after the close promise, and the promise follows `post_final` (BUG-102 closed flag,
session_thread.017): every post after the close guard is refused and its closure dropped unrun on the posting thread.
So R's first requeue after the guard is refused and R never panics after the promise; the test would test nothing (the
addendum review, sec. 7, SHOULD 3). Redesign, as the review suggested: the panic comes from a timer on the session's
event base (`EvTimerMaker::new(SessionLoops::event_base(addr))`, the rpc_server.rs:2142 pattern). Timers are loop
events, not registry posts, so the closed flag does not gate them. The timer is created on the session thread before
the close, repeats every 1 ms, and is kept in a thread-local of the session thread. When H1 sets `go`, its callback
(1) drops its own timer (BUG-83: the callback is freed by handleTimer after it returns, so the unwound frame leaves no
dangling `running_alive_`), (2) tells H1, (3) panics. H1 waits for (2), so the panic is under way before the closer
reaches session_thread_'s drop: deterministic. That drop joins the panicked thread and re-raises (session_thread.rs:
472-473); BUG-100 catches it, drops fields 50-54 (config_dir_lock_ releases the lock file) and frees the session.
- T2 `bug100_close_with_panicking_session_thread_releases_config_dir_lock`: Err("bug100-T2") from tr_sessionClose,
  and `tr_configDirIsContended(sandbox)` is false after the close (true before it). Passes on the base (the glue keeps
  dropping). Kills mutation C100-M1 (per-field drops without catch_unwind): the panic stops the drops before
  config_dir_lock_, the lock stays held, the session leaks (LSan).
- T3 `bug100_second_panicking_field_aborts`: timer_maker_ (field 48) is wrapped so its drop frees the maker and
  panics; the session thread panics as in T2 (field 49). The test re-runs itself in a child process (`--exact`, env
  BUG100_ABORT_CHILD, Linux only) and asserts that the child died of signal 6 (SIGABRT); a filter that matches no test
  exits 0 and fails the assertion. Head: pass (C100b-head-bug100.log). With the abort removed (catch and discard) it
  fails: the child exits with status 101 (C100b-mutation-discard.log). Before this commit the test was
  `bug100_second_panicking_field_is_caught_not_aborted` and asserted the catch (head pass in C100e-head.log; the base
  glue aborted, C100e-base-T3.log, signal not named in that log).
- "Memory freed" is shown by LeakSanitizer in the container ASan run (a leaked session is a rust-project leak).

## Tests (crates/libtransmission/src/tests/bug100_regress.rs, one `pub mod` line each in tests/mod.rs)

| test | where | base (0fe29f28), log | head, log |
|---|---|---|---|
| T0 `bug100_field_list_is_the_struct_declaration_order` | portable | fails, list empty (C100e-base.log) | pass (C100e-head.log, C100b-head-bug100.log) |
| T1 `bug100_box_drop_keeps_dropping_after_a_panicking_field` | portable (a caught panic) | pass (C100e-base.log) | pass (same) |
| T1b `bug100_box_drop_aborts_on_a_second_panicking_field` | linux (child process) | not run on the base (new in C100b; it tests a plain Box, no session code) | pass (C100b-head-bug100.log) |
| T2 `bug100_close_with_panicking_session_thread_releases_config_dir_lock` | linux (container) | pass (C100e-base.log) | pass (same); mutation C100-M1 fails it at bug100_regress.rs:247 (C100e-M1.log) |
| T3 `bug100_second_panicking_field_aborts` | linux (container, child process) | the earlier catch version aborted the process on the base (C100e-base-T3.log); this version not run on the base | pass (C100b-head-bug100.log); fails with the abort removed (C100b-mutation-discard.log) |

## Miri model (tests::bug100_miri_model)

The cases of BUG-100-miri-model.rs as crate tests (`#[cfg_attr(not(miri), ignore)]`: the unsound cases must not run in
plain or ASan builds). Expected (model header, M4): close_old FAIL [TB PASS], close_new toolchain-dependent,
close_fields PASS, close_drop_impl PASS, ctor_roundtrip FAIL, ctor_raw PASS, fa_transmute FAIL [TB PASS], fa_owned
PASS, fa_raw PASS, late_old FAIL (SB and TB), late_drained PASS.
Status: **run** (cell A106, worker 109-C100; logs C100e-miri-sb.log / C100e-miri-tb.log, tsv C100e-miri-*.tsv).
SB: UB rows close_old, close_new, close_drop_impl, ctor_roundtrip, fa_transmute, late_old; clean: close_fields, ctor_raw,
fa_owned, fa_raw, late_drained. TB: UB rows close_old, ctor_roundtrip, late_old; the other 8 clean.
Differs from the model header: close_drop_impl is UB under SB (expected PASS, review M4 not borne out on this toolchain:
strongly protected Unique at the drop_in_place of a type with a Drop impl); close_new is UB under SB (toolchain-dependent
case); close_old is UB under TB too (dealloc through the old tag forbidden; expected PASS). close_fields, the pattern the
fix uses, is clean under both.

## Unsafe (D-685)

Production 0: the `Box::from_raw` block in tr_sessionClose is replaced by one block (the macro expansion and the
dealloc are inside it); the guard has none. scripts/count-unsafe.sh: session.rs 287 before and after (host count,
unformatted). Tests: bug100_regress.rs 4, bug100_miri_model.rs 14 (each with its SAFETY line).

## Evidence

Built and run in the dev container (PROJ swa), logs docs/audit/batches/A106/C100e-*.log:
- compile fix (own commit): the with_tr_session_fields! expansion needs a trailing `;` in statement position, item call
  uses braces (session.rs 2 lines); rustfmt only on the two test files plus the dealloc wrap (C100e-fmt.log).
- base (0fe29f28 session.rs): T0 FAIL, T1 and T2 pass (C100e-base.log); T3 aborts, SIGABRT (C100e-base-T3.log).
- mutation C100-M1: T2 FAILS on the lock assertion (bug100_regress.rs:247), T3 fails too (C100e-M1.log).
- head: 4 passed (C100e-head.log); 20 of 20 repeats pass (C100e-repeat.log); modules session/web/rpc/ip_cache/torrent/
  torrents 90 passed 2 ignored, bug99/bug102 modules 13 passed (C100e-mod-*.log).
- ASan full path of tests::bug100_regress: 4 passed; the only leaks are the harness's shim::gtest::begin (3 sites, 208 B),
  none from the session, timer or web code (C100e-asan.log, C100e-asan.leaks.log, C100e-asan-raw.log).
- devcheck rc 0, line-check rc 0, count-unsafe: session.rs 287/293 before and after (production delta 0), tests +18.
