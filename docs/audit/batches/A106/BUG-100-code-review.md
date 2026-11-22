# BUG-100 code review (worker 109-RC100, COORD 109, cell A106)

**Verdict: ACCEPT WITH CHANGES** (4 MUST, 5 SHOULD). No blocker in the code itself; the MUSTs are an evidence trap in
the run plan, an unruled behaviour change, un-run results written as facts, and the contract text to change at landing.

## Scope

- Reviewed: branch A106-C100, the BUG-100 commits inside `ee15cb2e..c637cc2f`: 0fe29f28 (S4 contract comment),
  09d7bdd3 (tests T0-T3, Miri model), 6c350fc5 (fix), 0531b45a (records), c637cc2f (host logs, C100-M1.patch,
  c100-repeat.sh, handover). The rest of that range (A106 pre-cell commits, the C102 picks 75d3acd4..f8796892) is not
  part of this review.
- Head reviewed **unbuilt**. After the review started two commits followed on A106-C100: cd05fad1 (compile fix: `;` at
  the end of the list in `with_tr_session_fields!`, brace call for the item-position guard) and a7efafb5 (rustfmt). Read
  only for impact: no logic change; T0's parser still works with `config_dir_);` (it stops at the first `)`), and
  C100-M1.patch still applies by offset (its context lines are unchanged).
- Inputs read: BUG-100-101-102-drop-design.md sec. 6-7, BUG-100-note.md, handover/worker-107-C100.md, DEV session.618 and
  session.357 (amended), PLAN-units-bugs.md BUG-100 entry, D-19062 (DECISIONS.md:1055 on port), upstream
  libtransmission/session.h:1347-1508, session_thread.rs:427-486, timer_ev.rs:338-375, shim/gtest.rs:785-795,
  scripts/miri.sh.
- Line numbers are those of c637cc2f unless marked.

## Checks

| check | result |
|---|---|
| field list vs struct | **holds.** The 54 names of `with_tr_session_fields!` (session.rs:3428-3439) equal the struct's 54 fields (3361-3424) in the same order (mechanical diff of both lists). The guard (3443-3451) is an exhaustive `let tr_session { f: _, .. }` from the same list: a missing field fails E0027, a duplicate E0025, so every field is dropped exactly once. |
| order vs upstream | **holds.** Reverse of session.h:1347-1508 member order: utp_timer, verifier_, save/queue/now timers, rpc_server_, dht_, announcer_, announcer_udp_, lpd_, peer_mgr_ (h:1468), cache, web_, web_mediator_, ip_cache_, torrents_, ... session_thread_, the dirs, config_dir_lock_, config_dir_. Upstream's mediator members (dht/announcer_udp/lpd/ip_cache/alt_speed/port_forwarding/torrent_queue mediators) have no Rust field. Rust-only fields incomplete_dir_c_..blocklist_url_c_ (positions 42-46, C-string caches, no drop dependency) sit between queue_start_callback_ and settings_; covered by the struct's R4.7 comment. |
| panic behaviour vs D-19062 | **one panicking field: holds** (remaining fields dropped, dealloc, first payload re-raised with `resume_unwind`, 6701-6706). **Second panicking field: changed** (glue aborts; now caught and discarded): see M2. |
| no whole-session retag while the curl thread may read | **holds.** After the promise (`closed_future.wait()`, 6682) tr_sessionClose forms no `&tr_session`/`&mut tr_session`/Box: each drop is `drop_in_place(addr_of_mut!((*session).f))` (a retag of that field only), then `dealloc` of the raw pointer. The curl thread is joined before the promise on the normal path (closeImplPart2 `web_.take()`, 6612; guard made at 6598 and posted last). F-100a is gone with S4 (the curl thread holds its own boxed mediator). |
| dealloc layout | **holds.** Constructor: `Box::into_raw(Box::new(Self {..}))` (8251); `Layout::new::<tr_session>()` is that layout; global allocator on both sides. |
| SAFETY texts | mostly hold; 6698-6699 overclaims (S1). Test SAFETY lines (bug100_regress.rs:118, 174, 252, 257) say what holds. |
| `//|` lines | **kept.** `//|     delete session;` stays in the upstream block above tr_sessionClose; the diff removes no `//|` line. |
| unsafe booking | **true.** `scripts/count-unsafe.sh` (host, Python, no build), run by this review: base 0fe29f28 session.rs 287 unsafe / 293 SAFETY, head c637cc2f 287 / 293 (production 0); tests bug100_regress.rs 4, bug100_miri_model.rs 14 (+18); rc 0 (no unsafe without SAFETY). |
| T0 base-fail reason | **right reason.** On the base `listed_fields` finds no `macro_rules! with_tr_session_fields` and returns `[]`; the assertion message names the missing list. |
| T3 base-fail reason | **right reason (reasoning).** Glue: timer_maker_ (48) panics, unwinding continues into session_thread_ (49), whose Drop re-raises the session thread's panic (session_thread.rs:472-473) during cleanup: "panic in a destructor during cleanup", abort. H1 waits for `fired`, sent just before the timer's `panic!`, and the join waits for the thread, so the panic is always there. Linux-only (cfg), so no abort on the macOS host. But see M1: the planned base command selects no test. |
| T2 / mutation | **kills C100-M1 (reasoning).** Without catch_unwind the session_thread_ panic leaves tr_sessionClose before config_dir_lock_ (53): the payload assertion still passes, the lock assertion fails. T2 passes on the base by design (glue keeps dropping). Payload identity holds: session_thread_ re-raises the original Box (`resume_unwind(payload)`), so `"bug100-T2"` arrives as `&str`. |
| T2 redesign | sound: loop timers are not gated by the closed flag; the callback drops its own timer first (BUG-83 path, timer_ev.rs:355-375), so the unwound frame leaves no dangling `running_alive_`; the thread-local is per session thread (T2/T3 in parallel do not share it). |
| Miri model | crate copy equals docs/audit/batches/A106/BUG-100-miri-model.rs except `main` and the per-case `#[test]`s (diff checked). `cfg_attr(not(miri), ignore)`; not in miri.sh's DEFAULT_MODULES and no script runs `--ignored`/`--include-ignored`, so the expected-UB cases do not run in plain, ASan or the default Miri gate. **Written, not run** (record says so). |
| record words | commit subjects say "(unbuilt)"; note "Evidence: Pending"; PLAN "unbuilt, not landed"; Miri "written, not run". But see M3. |
| co-author / signature | none in 0fe29f28~1..c637cc2f. |

## MUST

- **M1** handover/worker-107-C100.md:31-33 (run plan step 3): `--exact tests::bug100_regress::bug100_second_panicking_field_is_caught_not_aborted`
  matches no test. TEST_F names the function `<fixture>_<name>` (shim/gtest.rs:785-795), so the test is
  `tests::bug100_regress::SessionTest_bug100_second_panicking_field_is_caught_not_aborted`. With the planned filter the
  base run prints `running 0 tests` and exits 0: the "base aborts" evidence would be vacuous. Use the full name, and the
  log must show `running 1 test` and the abort. (The `--skip bug100_second` filter and c100-repeat.sh's
  `tests::bug100_regress` filter are substrings and do match.) The same applies to every `--exact` in C100's logs.
- **M2** session.rs:3454-3461 / 6686-6690, DEV session.618: a second panicking field is caught and discarded, where the
  glue aborts. D-19062 rules "keeps today's behaviour on a panicking field drop"; this change goes beyond the ruling and
  no decision line accepts it (the handover lists it as owed to the COORD). Before landing: a decision line (COORD range
  or OWNER) accepting it, or the else branch aborts (`std::process::abort()` after the second payload, T3 changed to
  match).
- **M3** BUG-100-note.md:84-87 (test table columns "base"/"head": "fails (no list)", "abort", "pass; M1 fails", "pass")
  and PLAN-units-bugs.md:684 ("fails on base", "mutation C100-M1 fails it", "base aborts") state results that no run has
  produced. Mark them "expected (unbuilt)" or replace them with log citations when the builder's logs exist (handover
  step 10). The Status line (PLAN:686) and "Evidence: pending" (685) are correct.
- **M4** Contract text that still calls BUG-100 open, to change in BUG-100's landing commit (RW-19d lands first on A106;
  A106-C19d numbering):
  - A106-C19d session.rs:682-684, now: "Construction and destruction are separate windows and remain open as BUG-101
    (the constructor's whole-object read and `Box::from_raw` after the timers were started) and BUG-100 (`Box::from_raw`
    in tr_sessionClose before the web_ join)." Replace with: "Construction and destruction are separate windows: the
    constructor returns its `Box::into_raw` pointer with no Box round trip (BUG-101, session.619); on the close path the
    curl thread is joined in closeImplPart2's `web_.take()` drop before the close promise (BUG-102, session.621), and
    tr_sessionClose then drops the members field by field with no whole-session Box or `&mut` (BUG-100, session.618)."
    (Both the BUG-101 clause and "before the web_ join" are already stale once the C102 picks are on A106.)
  - A106-C19d session.rs:666-668 still has the pre-0fe29f28 wording ("drops it on the thread that drops web_ after
    joining the curl thread (Drop for tr_web; web_ is declared before torrents_, ...)"). The rebase of A106-C100 onto
    RW-19d must keep 0fe29f28's close-path wording (closeImplPart2's `web_.take()`, session.621; the declaration-order
    clause only for a session dropped without a close) inside RW-19d's rewritten paragraph.
  - DEVIATIONS.md (A106-C19d:2453) `CORRECTION session.620`, sentence "Construction and destruction remain open as
    BUG-101 and BUG-100.": add a new row (records append only), e.g. `CORRECTION session.620 | BUG-100 (A106):
    construction and destruction are closed: BUG-101 (session.619), BUG-102 (session.621), BUG-100 (session.618);
    session.rs <new lines of the contract paragraph>.`
  - Nothing else on A106-C19d or A106-C100 under crates/, DEVIATIONS.md, UPSTREAM_BUGS.md or the PLAN files names
    BUG-100 as open (git grep "BUG-100" on both branches).

## SHOULD

- **S1** session.rs:6694-6699 (SAFETY of the drop block): "the session loop accepts no post after the close guard
  (session_thread.017), so no closure runs on the session thread while the members drop" is true of posts only. Loop
  events (timers, fd watches) are not gated and still fire until session_thread_'s drop; T2 relies on exactly that. Say
  what holds: no post runs after the guard, and Part1/Part2 removed every session timer and event (design sec. 6 step 8),
  so nothing left on the loop reads session memory. Also scope "the curl thread is joined" to the path where the guard's
  closure ran (on the unwind path of the guard made at 6598 the promise is set from the guard's drop during web_'s drop).
- **S2** No hang-loop row proposed for tests::bug100_regress (design sec. 7.2 gives
  `"bug100_regress|libtransmission|tests::bug100_regress|--lib|15|8|"`). T2 and T3 each wait about 5 s in
  session_thread_'s Deadline; add a C100-hang-row.txt like C102-hang-row.txt, checked against the ASan pass time.
- **S3** session.rs:670 (0fe29f28): the S4 SAFETY paragraph breaks after "of the registry entry. The curl" and goes on in
  the next line; reflow when M4 merges it with RW-19d's paragraph.
- **S4** After the run: check that the existing Miri rows of session_test (in miri.sh's DEFAULT_MODULES, using
  tr_sessionClose) do not change class with the per-field form; it is the real-code complement of the model.
- **S5** If M2 keeps "catch and discard": the discarded second payload is lost silently except for the panic hook's
  message; one `tr_logAddError` line in the else branch would keep it visible. Optional.

## Findings outside BUG-100 (rule 12: reported, not fixed, not numbered)

- session.rs:6603-6606 (BUG-102's SAFETY of closeImplPart2's `web_.take()`): "it holds its Arc of the web's shared state
  and the mediator's raw pointer to web_mediator_, and in clamp reads torrents_ by place; both are session fields that
  tr_sessionClose drops later". Stale after S4 (session.620): the curl thread holds its own boxed
  `tr_session__WebMediatorSend` (the session address), not a pointer to web_mediator_. Comment only.
- Already reported by 107-C100 (handover "Finding"): timer_ev.rs:360-373, a timer callback that panics without dropping
  its timer leaves `running_alive_` pointing at the unwound `alive`; a later EvTimer::drop (415-426) writes through it.
