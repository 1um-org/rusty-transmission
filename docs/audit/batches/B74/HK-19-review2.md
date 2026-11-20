# HK-19 review 2 (R-19b, COORD 74 track B) — rework commit b89f3987 (B74-A19r)

Verdict: REJECT (finding 1).

Method: read-only `git diff b6458e0c b89f3987`; self-test in the worktree (`asan-leaks selftest ok`); base (b6458e0c), and
rework scripts copied to scratchpad and run over the saved outputs target/wt/B74-A/target/linux-asan/asan-out (60 leak
files) and target/linux-asan/asan-out (59); 14 crafted frames (scratchpad r19b/fx.txt) run through the rework classifier.

## Review-1 findings
- 1 (generic args): closed for `path::<..>` and inherent `<Type<..>>::m` forms; NOT closed for the trait-qualified form (finding 1 below).
- 2 (top-25 cut, anchored fixture paths): closed. 3 (asserting self-test, real-output compare): closed.
- 4 (unsymbolized lead frame): guard added (`other`), one gap (finding 4); inlining residual documented, accepted as before.
- 6 (coverage command recorded): closed. 7 (dead row BUG-75c): closed.

## Findings

1. HIGH — scripts/asan-leaks.py:31-43 (`own_path`, `<X as Y>::m` -> path of X) with :55 (`is_test_frame`). In v0 a
   trait DEFAULT method (v0 `Y` path, "<T as Trait> (trait definition)") and a blanket/generic trait impl (v0 `X`
   path, self type substituted) both demangle as `<SelfType as Trait>::method`, file = the production trait/impl file.
   With a test type as Self, the frame's "own path" becomes the test type's path -> harness-test. This is the real
   repo case review 1 named: tests/bug40_regress.rs:9 and bug54_regress.rs:15 `impl tr_web__Mediator for M {}` use
   only default methods of web.rs. Crafted, all classed harness-test (expected rust-project):
   `<libtransmission::tests::bug40_regress::M as libtransmission::web::tr_web__Mediator>::notify @ web.rs:120`,
   the same `::{closure#0}`, `<&libtransmission::tests::x::T as libtransmission::Trait>::m @ trait.rs`,
   `<[libtransmission::tests::x::T] as libtransmission::Trait>::m`. Fixture case 202 tests an invented form
   (`<libtransmission::web::tr_web__Mediator>::default_method::<M>`) that rustc does not emit, so the self-test passes.
   Fix: a frame in a production file (not under /tests/) must never take its test-ness from the `<X as Y>` self type;
   either class every trait-qualified frame in a production file rust-project, or (stronger, covers all forms) decide
   production-file frames by source: harness-test only if the frame line lies inside a `#[cfg(test)] mod` block of that
   file. Replace fixture 202 with the real `<M as Trait>::method` form (+ a `&T` blanket case) expected rust-project.
2. MEDIUM — scripts/asan-leaks.py:21-27,36-41: `_strip_generics` and the `<...>` scan count the `>` of `->` as a closing
   bracket. `libtransmission::run::<fn() -> libtransmission::tests::x::Y> @ run.rs` and
   `<libtransmission::Cache<fn() -> u8> as libtransmission::tests::x::T>::m @ run.rs` -> harness-test (production file).
   Fix: skip `>` when preceded by `-` in both scans; add one fixture case.
3. LOW — scripts/asan-leaks.py:42-44: legacy `{{closure}}` leaves `{}` as last segment, so the fn name is counted as a
   module: `libtransmission::log::run_tests::{{closure}}::h<hash> @ log.rs` -> harness-test. No production fn named
   `tests`/`*_tests` today and v0 is in use; fix by removing `\{+[^{}]*\}+` (or loop the sub) and dropping empty `{}`.
   `<impl X for Y>::m` (rustc DefPath style, not emitted by demanglers) is likewise taken as test via Y.
4. LOW — scripts/asan-leaks.py:115-116: the fail-safe guard tests `f[0] in ('', '?')`; offline llvm-symbolizer prints
   `??` / `??:0` for an unknown frame, so such a lead frame is skipped and the leak stays harness-test (verified with a
   `?? ??:0` frame). Fix: also treat `??` (function or file) as unknown.

## Checks that pass
- (3) fail-safe `other` vs real runs: base vs rework over 119 saved outputs: only harness -> harness-test moves
  (quark_test temp leak, p6_ue_regress 216 B); no site newly rust-project or other; matches
  asan-leaks-real-compare-B74-A19r-1.log (harness 6 / harness-test 2 / other 1 / rust-project 1; the `other` is the
  host's missing llvm-symbolizer, same in base).
- (4) docs/audit/asan-allow.txt: only the BUG-75c comment and row removed; BUG-75-unrun (ip_cache) kept; nothing else changed.
- (5) scripts/asan.sh:45 detail awk excludes only harness/harness-test/c-library/intentional-static: rust-project and
  other without a row still fail the group. `--bins` lib-kind drop unchanged from review 1 (sound).
- Integration-test crates (crates/*/tests, tools/*/tests), `#[cfg(test)] mod *_tests`/`tests` in production files
  (v0 and legacy), nested generics `Box<dyn FnOnce() -> T>` (balanced), `Bar<tests::T> as Drop` -> correct classes.
  All `*_tests`/`tests` modules in crates/ and tools/ are cfg(test); no `*_test` module exists (excluding it is safe-side).
