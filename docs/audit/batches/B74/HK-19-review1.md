# HK-19 review 1 (R-19, COORD 74 track B) — commit 1bf2830a (B74-A)

Verdict: REJECT (finding 1; all else acceptable or follow-up).

Method: read-only `git show 1bf2830a[:path]`; ran old (1bf2830a~1) and new scripts/asan-leaks.py (copies in scratchpad)
over the saved per-process outputs in target/wt/B74-A/target/linux-asan/asan-out (no build, no docker). Frames in these
outputs are v0-demangled (generic args shown, e.g. `::<...>`, `{closure#0}`).

## Findings

1. HIGH — scripts/asan-leaks.py:18,59: TESTMOD_FUNC is searched over the whole demangled name, including generic
   arguments. With v0 mangling a PRODUCTION function instantiated with a test type carries the test path inside `<...>`:
   `libtransmission::benc::parse::<0, libtransmission::tests::benc_test::ContextHandler>` (benc.rs, generic over Handler;
   benc_test implements it), `libtransmission::web::tr_web__Mediator::<default method>::<libtransmission::tests::bug40_regress::M>`
   (bug40/bug54 `impl tr_web__Mediator for M {}` uses only default methods), `<...Cache<...tests::cache_test::...>>::new`.
   Verified: the regex returns True on all three forms. A leak allocated there (first project frame in a production
   file) is classed harness-test, i.e. accepted without an ASAN_ALLOW row — exactly what the ruling forbids. Same
   class of false positive for closures/nested items of production fns whose name ends `_test`/`_tests`
   (`crypto_utils::tr_ssha1_test::{closure#0}` exists; `utils::remote::print_port_test`, `timer_ev::take_event_for_test`).
   Fix: decide test-module membership on the function's own path only: strip every `<...>` group (balanced) and
   `{closure#N}`/`{shim...}` suffixes first, for `<A as B>::m` use A's path, then require a `tests`/`*_tests`/`*_test`
   segment that is a MODULE (followed by `::<ident>`, not the last fn segment before `::{closure`); and/or require the
   frame's file to be under `/tests/` or the frame line to lie inside a `#[cfg(test)] mod` (stronger). Add the benc
   generic form and a `foo_test::{closure#0}` production form to scripts/tests/asan-leaks-fixture.txt as rust-project cases.

2. LOW — scripts/asan-leaks.py:57 (rule order): FIXTURE_FILE is matched first, so frames attributed to shim/gtest.rs are
   harness even when the function is test code (gtest-macro glue lines report gtest.rs:735-802 with fn names
   `tests::<x>_test::Suite_name`; shim's own `shim::gtest::tests::*`). Consistent with "fixture file -> harness" as worded;
   note only. `test_fixtures` is an unanchored substring (only tests/test_fixtures.rs today) — anchor to `/tests/test_fixtures.rs`.

3. LOW (pre-existing, now load-bearing) — scripts/asan-leaks.py:93 prints only the top 25 sites per class; asan.sh's
   `detail` awk and the new harness-test count read the printed lines only. A 26th rust-project site is never checked
   against ASAN_ALLOW, and LEAK(harness-test:N) undercounts past 25 sites. Fix: print all sites for rust-project/other/
   harness-test (or emit a machine-readable section asan.sh consumes).

4. LOW — inlining / missing file info: scripts/asan-leaks.py:55 keeps only frames with a /w/crates|/w/tools file; the
   offline symbolizer runs with `--inlining=false`. A production allocation inlined into a test body, or a production
   frame left unsymbolized, makes the test frame "first" -> harness-test. Not a regression (old code said harness), but
   the first-frame rule is only as good as symbolization: use `--inlining=true` and treat a leading unsymbolized
   /w/target module frame as unknown -> rust-project/other, not skip.

5. INFO — asan.sh class/count awk (asan.sh:43): correct for multiple sections (dedupe by `seen`, per-class sum of `N obj`,
   `test:` lines not counted); detail awk still lists rust-project/other only, so the verdict still fails on either
   without a row. OK apart from 3.

6. INFO — --bins filter (asan.sh:175): `sys.argv[1]` is `$sel` (python -c: argv[0]='-c'); only the
   `-p libtransmission --bins --tests` selection contains `--bins`; [lib] has no crate-type, so kind == ["lib"] and only that
   executable is dropped (exes/1.tsv: subprocess_test, log_queue; exes/2.tsv: libtransmission). Coverage: group names are
   derived from the same `--lib -- --list` output and run with substring filter `g::`, so every test containing `::` is
   covered by construction; 137 lib groups + 15 pkg + 1 non-lib = 153 = B72f group count. Proof sound, but
   lib-coverage-B74-A-4.log does not record the command used for the union — add it.

7. MEDIUM-follow-up — docs/audit/asan-allow.txt row `BUG-75c-unrun-whole-lib  libtransmission:non-lib  ip_cache.rs:498` is
   now dead (non-lib no longer runs the lib executable; new run: non-lib rc=0 clean). It should be removed with this
   unit: the integration tests (log_queue) link libtransmission and a real leak at ip_cache.rs:498 there would be masked.

8. INFO — base log asan-B72f-full.log: no accepted leak changes verdict (harness-test is accepted). Re-classifying the
   saved outputs, only quark_test (the temp leak) and an old Nov-17 test-bash.txt (p6_ue_regress.rs:32, 216 B; B72f
   shows tests::p6_ue_regress clean) move harness -> harness-test; ip_cache stays rust-project with its row.

9. INFO — evidence real: test-tests__quark_test.txt (19:41) contains frame #13 quark_test.rs:79; new script on it gives
   harness + harness-test as logged; test-ip_cache.txt / test-libtransmission_non-lib.txt (19:39, 0 leaks) match
   asan-groups-B74-A-1.log; self-test before/after consistent with the fixture. Revert of quark_test.rs not in the commit
   (stat shows no test file), revert log says empty diff.
