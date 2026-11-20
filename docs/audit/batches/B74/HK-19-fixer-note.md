# HK-19 fixer note (B74-A)

Cause: `classify()` called any leak whose first project frame is under `/tests/` a `harness` leak, so a leak made by a test body was silent. The non-lib group (`--bins --tests`) also ran the lib unit-test executable, already run per module.

Changes (scripts only, no production code):
- `scripts/asan-leaks.py`: class decided by the FIRST project frame only. `harness` = fixture files (`shim/gtest.rs`, `test_fixtures`, `/tests/fixtures/`, `/tests/mod.rs`); new `harness-test` = first project frame in another file under `/tests/` or in a function of a test module (`tests::`, `*_tests::`, `*_test::`); else the old rules (production code called from a test stays `rust-project`). `harness-test` is printed with its test name per site.
- `scripts/asan.sh`: `harness-test` accepted like `harness` (rc unaffected), summary shows `LEAK(harness-test:N)` (N = leaked objects); the prebuilt-exe list of a `--bins` selection drops targets of kind `lib`.
- `scripts/tests/asan-leaks-fixture.txt`, `scripts/tests/asan-leaks-selftest.sh`: fixture report with a fixture, a test-body and a production-under-test leak.

Test-change table: none (no existing test changed; the temporary leak in quark_test.rs was reverted, `git diff` empty, `ci-logs/asan-temp-revert-B74-A-3.log`).

Evidence:
1. Self-test: `ci-logs/asan-leaks-before-B74-A-1.log` (old: test body = harness) vs `ci-logs/asan-leaks-after-B74-A-1.log` (harness / harness-test / rust-project).
2. Temporary leak in `tests::quark_test`: `ci-logs/asan-temp-leak-B74-A-2.log` (before: 4096 B silent under harness; after: `== harness-test`, named `...bug34_concurrent_new_quark_is_consistent`); group line in `ci-logs/asan-groups-B74-A-1.log`: `LEAK(harness,harness-test:1)`.
3. Groups run after the fix (`ci-logs/asan-groups-B74-A-1.log`, load in `asan-run-B74-A-1.uptime`): `ip_cache` identical to ci-logs/asan-B72f-full.log (allowed rust-project row BUG-75-unrun matches; LEAK-EXIT rc=1 as before, group verdict pass). `libtransmission:non-lib` now rc=0 clean (B72f: LEAK-EXIT harness,rust-project): its leaks came only from the lib executable, which it no longer runs; it now runs 2 executables (subprocess_test, log_queue). The row `BUG-75c-unrun-whole-lib` in docs/audit/asan-allow.txt (group non-lib) is now unused; not edited (outside this unit's files), a paperwork follow-up may remove it.
4. Coverage: `ci-logs/lib-coverage-B74-A-4.log`: 1292 lib tests; union of the 137 per-module group lists = 1292; no test covered only by the non-lib group, no `lib-rest` group needed.

## Rework 1 (B74-A19r, after review REJECT, HK-19-review1.md)

Ruling unchanged: a leak's class is decided by its FIRST (allocating) project frame only; classes harness / harness-test / rust-project.

| Finding | Change | Evidence |
|---|---|---|
| 1 HIGH: test-module regex searched the whole demangled name (generic args) | `own_path()` in scripts/asan-leaks.py: for `<X as Y>::m` take X, drop `{closure#N}`/`{shim:..}`/`{impl#N}`, drop balanced `<...>` groups, drop `::h<16 hex>`; the last segment (the fn name) is excluded; a test module = a remaining segment `tests` or `*_tests`. A frame is test code only if its file is under `/tests/` (non-fixture) or its own module path has a test module. `*_test` names are not module names in production files (`tr_ssha1_test`, `print_port_test`, `take_event_for_test` are functions). Production generics instantiated with a test type (benc::parse::<0, ..benc_test::ContextHandler>, tr_web__Mediator default method with `bug40_regress::M`, `<Cache<..cache_test::Key> as Default>`) stay rust-project. | fixture cases 201-206 expected rust-project, 207-210 expected harness-test; old code (1bf2830a) fails the self-test (`asan-leaks-selftest-B74-A19r-1.log`, rc=1: 201-204, 206 classed harness-test), new code rc=0 (`-2.log`) |
| 2a LOW: top-25 cut | removed the `[:25]` cut: every site of every class is printed, so asan.sh's allow-row check and `LEAK(harness-test:N)` count see all sites | code diff |
| 2b LOW: unanchored `test_fixtures` | FIXTURE_FILE anchored to `/src/shim/gtest.rs$`, `/src/tests/test_fixtures.rs$`, `/src/tests/fixtures/`, `/src/tests/mod.rs$` (the real paths, checked with `find crates`) | code diff |
| 2c LOW: no symbolized production frame before a test frame | If the class would be harness/harness-test and a frame ahead of the first project frame is unknown (function `?`/empty, a module under /w/target, or a file-less libtransmission/daemon frame; allocator shims, /rustc, libc and malloc-family interceptors are skipped), the leak is classed `other`: it fails without an allow row. Safe side. Residual: the offline symbolizer runs with `--inlining=false`, so a production allocation inlined into a test body is reported at the outer (test) frame and is classed harness-test; not changed here (old behaviour was harness, not a regression; enabling inlining changes the 2-line-per-address parse). | fixture case 211 expected `other` |
| 3 self-test only printed | `scripts/tests/asan-leaks-selftest.sh` compares (class, bytes) per fixture leak with an expected list, exit 1 on mismatch; optional `$1` = classifier script to run an old version | logs above |
| 3 real-output regression | `asan-leaks-real-compare-B74-A19r-1.log`: old (1bf2830a) vs new script over the 60 leak-bearing saved per-test outputs of the first fixer (target/wt/B74-A/target/linux-asan/asan-out/test-*.txt): zero per-file output differences, so no class change on any production site; totals harness 6 / harness-test 2 (quark temp not in this saved set; p6_ue_regress) / other 1 (libc/unsymbolized, host has no llvm-symbolizer; same in both) / rust-project 1 (ip_cache row). ci-logs/asan-B72f-full.log holds only group summary lines, no leak sections (0 records), so it is not usable. | log |
| 4 dead allow row | removed `BUG-75c-unrun-whole-lib` and its comment from docs/audit/asan-allow.txt (non-lib no longer runs the lib exe; the row could mask a real ip_cache.rs:498 leak from integration tests) | diff |
| 6 coverage command not recorded | union check: `FULL=$(cargo test -p libtransmission --lib -- --list 2>/dev/null \| sed -n 's/: test$//p' \| sort)`; `GROUPS=$(echo "$FULL" \| sed -E 's/^(tests::[a-z_0-9]+\|[a-z_0-9]+)::.*/\1/' \| sort -u)` (the exact group derivation of scripts/asan.sh:144-146); a test is covered iff it starts with `<group>::` for some group; `echo "$FULL" \| grep -vc '::'` must be 0. Result in lib-coverage-B74-A-4.log (1292 = 1292, uncovered none). | existing log |

## Rework 2 (escalation, B74-A19e, after review 2 REJECT)

Option chosen: option 1 of target/sched/b74/HK-19-options.md (classify by FILE:LINE only); it passed its acceptance, options 2 and 3 not needed. Frame NAMES are no longer parsed for the test/production decision (`own_path`, `in_test_module`, `TEST_MOD_SEG` deleted): they are used only to skip allocator-forwarding frames (ALLOC_FWD, incl. the `CountingAlloc` global allocator that lives in a cfg(test) mod of torrent.rs) and to detect unknown lead frames.

Rule (scripts/asan-leaks.py, first project frame after the skips): fixture file (anchored FIXTURE_FILE) -> harness; file under `crates|tools/<c>/(src/tests|tests)/` or declared by a `#[cfg(test)] mod x;` chain (`#[path]` honoured; `src/tests/subprocess_test_program.rs` excluded: helper of a bin target, not test code) -> harness-test; line inside a `#[cfg(test)]`/`#[cfg(all(test,..))]`/`#[test]` item range -> harness-test; missing/stale/unlexable file, line past EOF, no line, unparsable `cfg(..test..)` attribute above the line -> other; else rust-project. Ranges come from a string/raw-string/char-literal/nested-comment aware lexer; `cfg(any/not(..))`, statement-level `#[cfg(test)] {..}` and attributes on non-items (fields, variants) count as production (safe side). The unknown-lead-frame guard (HK-19r) stays, now also for `??`/`??:0`.

Path mapping: ASan output carries container paths `/w/crates/..` and `/w/tools/..`. `SRC_ROOT` = `$ASAN_SRC_ROOT` or the parent of `scripts/`; `/w/<rel>` -> `$SRC_ROOT/<rel>`. asan.sh runs the script inside the container as `/w/scripts/asan-leaks.py`, so SRC_ROOT is `/w` (identity, no setting needed; checked on the host with the default root: `ci-logs/asan-leaks-real-compare-B74-A19e-1.log`, ip_cache). On a host or for old outputs set ASAN_SRC_ROOT to the tree the binary was built from. Optional `ASAN_SRC_MANIFEST` (TSV sha256<TAB>rel path): a file whose hash differs is `other` (asan.sh does not write one: in the container the sources are the build's own; asan.sh is HK-22's file).

| Finding | Change | Evidence |
|---|---|---|
| R2-1 HIGH `<M as Trait>::m` default-method / blanket impl with a test Self type classed harness-test in a production file | name never consulted: file:line of web.rs:120 is outside every test range -> rust-project | fixture cases 301-304 (real `<X as Y>::m`, `::{closure#0}`, `&T`, `[T]` spellings); old b89f3987 fails the self-test: `ci-logs/asan-leaks-selftest-B74-A19e-2.log` (rc=1), new rc=0: `-1.log` |
| R2-2 MEDIUM `->` in generic args | same (no name parsing) | cases 305, 306 |
| R2-3 LOW legacy `{{closure}}` | same | case 307 |
| R2-4 LOW `??`/`??:0` lead frame skipped | `is_unknown()` treats `??` fn or file as unknown -> other | case 308 (+211, 338) |
| review 1 forms (generics, `*_test` prod fns, print_port_test shim) | unchanged outcome by file:line | cases 201-210 kept |
| option 1 fixture (27 cases): boundaries, lexer traps (braces in strings/chars/raw strings/block comments), cfg forms, out-of-line `mod x;`/`#[path]`/nested, missing/EOF/stale/unparsable, ip_cache real record shape, integration test dirs, fixture files | new fixture sources `scripts/tests/asan-leaks-src/` (generated padding lines keep line numbers fixed), report cases 301-340, expected list in the self-test; manifest guard test (right hashes = same result, tampered hash = other); real-tree scan check (297 files lex, 714 test attributes, no unparsable attribute, every src/tests dir declared by a cfg(test) mod or a Cargo `[[test]]`) | `ci-logs/asan-leaks-selftest-B74-A19e-1.log`: 53 cases ok, rc=0 |
| real-output regression | old (1bf2830a) vs new over all saved outputs (60 B74-A + 59 main = 119 files with leak records): 0 class changes, totals identical (harness 218, harness-test 3, rust-project 1 = ip_cache.rs:498 with its BUG-75-unrun row, other 42 = unsymbolized frames, host has no llvm-symbolizer, same in both). No site newly FAILs: nothing new in rust-project/other. asan-B72f-full.log has only group summary lines (no leak records) so the comparison stands on the saved outputs | `ci-logs/asan-leaks-real-compare-B74-A19e-1.log` |

Residuals: offline symbolization still runs with `--inlining=false` (inlined production code in a test body is reported at the outer frame); ~60 saved outputs have unsymbolized frames that only a container with llvm-symbolizer can resolve, so they do not exercise the new rule here; a production fn defined inside a cfg(test) range is test code by definition. Test-change table: none (no existing test changed).

## Rework 3 (B74-A19f, after review 3 REJECT, target/sched/b74/HK-19-review3.md)

| Finding | Change | Evidence |
|---|---|---|
| 1 MEDIUM: inner `#![..]` and outer `#[..]` attributes taken as one group; `#![allow(..)]` then `#[cfg(test)] item` made the whole file test; inner `#![cfg(test)]` inside an inline mod made the rest of the file test | `scan_source`: the attribute chain ends when it switches between inner and outer, so each kind is its own group. `#![cfg(test)]` gives the whole file only at brace depth 0 (a stack of open `{` is kept); inside a block it marks only that block (its `{` line to its closing `}`) | fixture cases 341-346 (innerouter.rs, innermod.rs, wholetest.rs); 5bc917d1 code fails them: `ci-logs/asan-leaks-selftest-B74-A19f-2.log` (rc=1: 342, 345 and others wrongly harness-test); new code rc=0: `-1.log` (66 cases) |
| 2 LOW: `#[cfg(test)]` on a macro invocation without `;` (block-tail `m! {..}` / `m!(..)` / `println!(..)`) ran on to the next `;` and covered the following production fn | `_item_end`: an identifier macro invocation ends at the closing bracket of its argument group (plus a trailing `;`); in the generic walk `d < 0` (the enclosing group closed) returns None (production) | fixture cases 347-353 (macrotail.rs: production before and after each of the three shapes stays rust-project, the macro lines harness-test); old code fails (`-2.log`: 349, 353 wrong) |
| real-output regression | 5bc917d1 vs new script over the same 119 leak-bearing saved outputs (60 B74-A + 59 main): 0 per-file output differences | `ci-logs/asan-leaks-real-compare-B74-A19f-1.log` (rc=0); real-tree scan inside the self-test: 297 files lex, 714 test attributes, problems 0 |

Known residuals (review 3, not changed): item 3 (LOW): a container-resolved `(/lib/..so+0x..)` frame with file `??` makes `is_unknown` class the record `other`, so a test-body leak through an unnamed libc/ld.so frame can newly FAIL in the container; this is the safe side and the host compare cannot show it. Item 4 (LOW): `asan.sh` writes no source manifest (`ASAN_SRC_MANIFEST` stays optional); the gate classifies on the same tree it builds, within one run; follow-up for HK-22 is to write the manifest at build time (matters for `asan.sh verdict FILE` on old outputs). Test-change table: none.

## Rework 4 (B74-A5, HK-19g)

Finding: in the container a test-body `Box::leak(vec![7u8;4096].into_boxed_slice())` was classed `other` (failed): llvm-symbolizer gives no file for the std frame `alloc::raw_vec::RawVecInner::try_allocate_in` ahead of the first project frame, so the unknown-lead-frame guard fired.

| Change | Evidence |
|---|---|
| `STD_FRAME` (name starts `alloc::`, `core::`, `std::`, `hashbrown::`, `<alloc::`/`<core::`/`<std::`/`<hashbrown::`, `__rust_*`, `__rustc::__rust_*`, `__rdl_*`, `__rg_*`) frames are skipped in the guard exactly like allocator frames, even without file. Skipping only moves to the next frame: the class is still decided by that frame's FILE:LINE; a std name never makes a project frame test. A file-less non-std frame (`??`, unknown module, project crate without file) still gives `other`. | fixture cases 354-362 (vec!/String/Box/HashMap lead in a test body -> harness-test; same via production fn -> rust-project; `??` lead -> other); self-test rc 0, 75 cases: `ci-logs/asan-leaks-selftest-B74-A5-1.log` |
| Container, TEMPORARY edit (reverted, `git diff -- crates` empty): `Box::leak(vec![7u8;4096]..)` in tests::quark_test body | `ci-logs/asan-B74-A5-vecleak-test.log`: `tests::quark_test rc=1 LEAK-EXIT+LEAK(harness,harness-test:1)`, no UNALLOWED, docker rc=0; load 34.98 -> 15.82 |
| Container, TEMPORARY edit (reverted): same leak at the top of production `tr_quark_new` | `ci-logs/asan-B74-A5-vecleak-prod.log`: `UNALLOWED rust-project: libtransmission::quark::tr_quark_new @ quark.rs:3046`, `LEAK(harness,rust-project)`, group fails (docker rc=123) |

Note: the host has no llvm-symbolizer, so the host fixture cannot reproduce the file-less (`??`) form of the std frame (case 355 is the only one old code misclassed there); the container runs are the real check. Test-change table: none.

## Rework 5 (B74-A6, HK-19h)

Finding (review 5, HIGH): `STD_FRAME` matched the Self type only, so `<alloc::vec::Vec<u8> as libtransmission::x::Trait>::m` (production trait impl body, no file) was skipped and the test frame behind it decided the class (harness-test instead of other). The std skip also ran before `is_unknown`, so `??:0` could be skipped.

| Change | Evidence |
|---|---|
| `is_std_frame()` replaces `STD_FRAME`: `<A as B>::m` is std only when trait B is std-rooted (alloc/core/std/hashbrown) AND A is std-rooted or a primitive/slice/tuple (after stripping `&`, `&mut`, `*const`); `<A>::m` needs std-rooted A; plain names as before. This also skips `<str as alloc::string::ToString>`, `<[T] as alloc::slice::..>`, `<&String as core::fmt::Display>` (LOW 2). | fixture cases 363-371 |
| Guard order: a frame with function `??`/`?`/empty or file `??` gives `other` BEFORE the allocator/std skip. | case 364, 366 |
| New fixtures: production trait on std type (363 Vec, 365 Option, 364 with `??:0`) -> other; `??:0` lead -> other; std trait on std/prim/ref/slice (367-370) -> harness-test; project Self with std trait (371) -> other. | self-test rc 0, 84 cases: `ci-logs/asan-leaks-selftest-B74-A6-1.log` |
| bbcc4700's script on the new fixture | `ci-logs/asan-leaks-selftest-B74-A6-2.log`: rc 1, mismatch (it lacks `other 363`..; it skips the production-trait frame) |

Test-change table: none (existing 75 cases unchanged and passing).

## Rework 6 (B74-A7, HK-19i)

Findings (review 6, MEDIUM 2 and 3, latent): the `->` in a Self generic ended the bracket scan early, and a std trait with a workspace type in its generics or in Box/& wrappers was skipped; either let a file-less production frame be skipped.

| Change | Evidence |
|---|---|
| `is_std_frame()` returns False whenever the name contains a workspace crate path anywhere (`WS_PATH`, not preceded by a word char or `::`). `WS_CRATES` is hard-coded from every `name =` in crates/*/Cargo.toml and tools/*/Cargo.toml, `-` -> `_`. Only makes skipping stricter. | fixtures 372 (`Vec<fn() -> u8> as libtransmission::x::T`), 373 (`Vec<u8> as From<libtransmission::x::L>`), 374 (`Box<libtransmission::x::L> as Display`), all `other`; self-test rc 0, 87 cases: `ci-logs/asan-leaks-selftest-B74-A7-1.log` |
| 9c1e64f2's script on the new fixtures | `ci-logs/asan-leaks-selftest-B74-A7-2.log`: rc 1, lacks `other 372`..`374` |

Test-change table: none (the 84 existing cases unchanged and passing).
