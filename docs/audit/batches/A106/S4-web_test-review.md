# S4 review: crates/libtransmission/src/tests/web_test.rs (commit 49e11002e, reviewer 114-RS4)

Verdict: ACCEPT

Diff checked (`git diff 49e11002e^ 49e11002e -- web_test.rs`, +14/-13): zero changed lines contain assert/EXPECT (check 1 passes). Only helper setup changed: 3 `let mut mediator` -> `let mediator`, 3 `create(&mut mediator)` -> `create(Box::new(mediator))`, `#[derive(Clone, Copy)]` on the unit mediator (web_test.rs:204), `rw09_create` signature/body (:222-223), `Clone` on Med (:229) and Arc around 4 Med fields (:234-237). No Cargo/other-file change in this file.

## Hunks 6-11 (non-rw09 tests)
- destroyWhileIdleDoesNotHang (:127-136): same path (create, is_idle, drop, n_done); mediator is a stateless unit struct, Copy makes `Box::new(mediator)` in the loop legal; EXPECT_TRUE!(web.is_idle()) unchanged and observes the web, not the mediator.
- startShutdownThenDestroyDoesNotHang (:154-163): same path (create, startShutdown(0ms), drop); only the mediator ownership changed, no mediator state is read or asserted.
- destroyWithTaskInFlightDoesNotHang (:183-196): same path (create, fetch to TEST-NET-1, drop with task in flight); mediator used once (moved), no state read; assertions (none on mediator) unchanged.
- tr_web__Mediator__Default derive (:204): Clone+Copy on a fieldless struct; behaviour identical (all methods defaulted).

## Hunks 12-15 (rw09_golden)
- rw09_create (:222): `&mut Med` + `Box::new(m.clone())`. Tests keep `rw09_create(&mut med)` unchanged; the web gets an owned clone.
- Med fields read by tests: proxy_threads (:357), run_threads (:358,359), clamp_calls (:449), clamp_threads (:451) are all `Arc<...>`: the clone records into the same counters/vectors the test reads (check passes). Non-shared fields ua, proxy, deny_clamps are plain config set before create and only read by the mediator (:241,245,249), never read back by a test and never mutated after create, so copying them is equivalent. `Arc` is imported in the module (:215).

## Per-test lines for each rw09_create user (tests at :340,373,394,416,439,458,479,491,514,551,570,582,596,611,635)
Pre-edit form was the same body with `tr_web::create(m)` over `&mut dyn`; every test body is untouched in the diff, so each exercises the same create/fetch/drop path now with an owned mediator copy. All of them see mediator-recorded state through shared Arcs; the ones that read it:
- :340 test (proxy_threads, run_threads, :357-359): same path; reads shared Arc fields, ua/proxy copied at create as intended.
- :439 test (clamp_calls, clamp_threads, :449-451): same path; deny_clamps copied (value 1), clamp_calls shared so the `>= 2` assertion sees calls made by the clone.
- :373,394,416,458,479,491,514,551,570,582,596,611,635: same path; read no mediator state (551 and 570 pass ua/proxy as config, copied into the clone, so the web sees the same values).

## Findings
None blocking. Note (info, no action): the mediator's `Med` is no longer borrowed for the web's lifetime, so a test could now drop `med` before `web`; none does.
