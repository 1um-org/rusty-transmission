# HK-19 classifier options (think-only, COORD 74 escalation step 2)

Inputs read: B74-A19r scripts/asan-leaks.py + scripts/tests/asan-leaks-{fixture.txt,selftest.sh}; HK-19-review1.md,
HK-19-review2.md, HK-19-fixer-note.md; saved outputs target/wt/B74-A/target/linux-asan/asan-out/test-*.txt.

## What real frames carry (from the saved outputs)
- Runtime-symbolized frames: `#N 0xPC in <v0-demangled fn> /w/crates/<crate>/src/<file>.rs:LINE:COL`. Inlined frames ARE
  present (same PC repeated, e.g. #7/#8 `alloc::alloc::alloc` + `Global::alloc_impl_runtime`), each with its own file:line.
- std frames carry `/usr/local/rustup/toolchains/.../library/...` or `/rustc/<sha>/library/...`.
- Some outputs are fully unsymbolized at run time: `#N 0xPC  (/w/target/.../libtransmission-<hash>+0xOFF) (BuildId: ..)`;
  these go through the offline `llvm-symbolizer --inlining=false` path (inline frames are lost there; host has no
  symbolizer -> `?`).
- Trap seen in test-ip_cache.txt: a `#[global_allocator]` lives in a `#[cfg(test)] mod bug01_doomed_swarm_tests`
  (torrent.rs:8065ff). Every allocation of that test binary runs through
  `<libtransmission::torrent::bug01_doomed_swarm_tests::CountingAlloc as core::alloc::global::GlobalAlloc>::alloc
  /w/crates/libtransmission/src/torrent.rs:8080` and `__rustc::__rust_alloc .../torrent.rs:8095` -- both lines are INSIDE a
  cfg(test) range. A pure file:line rule without the allocator-forwarding skip would class the real ip_cache.rs:498
  production leak harness-test. The ALLOC_FWD skip must stay (a skip only moves the decision outward to the caller).
- The classifier runs inside the container (scripts/asan.sh:41, repo at /w), so `/w/...` is the live tree there.

Repo facts relevant to a source scanner: 92 `#[cfg(test)]` sites; one `#[cfg(all(test, target_os = "linux"))]`
(daemon.rs:2281); `#[cfg(not(test))]` items (peer_io.rs:1634, shim/locale.rs:56/62) are production; out-of-line test
modules `#[cfg(test)] #[macro_use] mod tests;` (libtransmission lib.rs:542), `#[cfg(test)] #[path="../tests/support/mod.rs"]
mod support;` (tools/line-check/src/lib.rs:290); production `#[path]` includes from tests dirs: src/bin/subprocess-test.rs
-> ../tests/subprocess_test_program.rs (not cfg(test): a test helper binary; decide and document) and the reverse
tools/difftest/tests/lib_regress.rs -> ../src/common.rs (production file, correctly production by file). `shim/gtest.rs`
is a non-cfg(test) `pub mod` (fixture rule -> harness, as worded; note only). `syn` is in Cargo.lock.

---

## Ranked options (best first)

### 1. RECOMMENDED -- FILE:LINE only, source-scanned cfg(test) item ranges, fail closed
Approach: ignore symbol names entirely for the test/production decision. First project frame = first frame (after the
existing ALLOC_FWD / libc-interceptor / toolchain skips) whose file is under `/w/crates/` or `/w/tools/`. Then:
fixture file -> harness; file is test-only (tests dir or out-of-line cfg(test) module file) -> harness-test; LINE inside a
test-only item range of that file -> harness-test; anything else -> rust-project. Unknown/unsure -> other.
Decides test-vs-prod: purely (path, line) against the source the binary was built from; the `<X as Y>`, `->`, `{{closure}}`,
generic-args problems disappear because the name is never parsed.
Failure modes: lexer bugs (strings/raw strings/char literals/comments containing braces) -> mitigated by a lexer, not a
regex, plus fail-closed on any unparsed `#[cfg(test)]`; stale source (saved outputs re-classified on a changed tree) ->
manifest check -> other; macro-expanded code whose line points at the macro definition (production macro used in a test
body -> rust-project: safe side; TEST_F! bodies outside cfg(test) mods -> rust-project: safe side); offline symbolization
without inlining -> fix with JSON+inlining; statement-level `#[cfg(test)]` inside a production fn -> treated as production
(safe side).
Test: fixture source tree + fixture report (cases below), selftest asserts class per case; real-output compare old vs new
over the 119 saved outputs with ASAN_SRC_ROOT pointing at the tree they were built from (target/wt/B74-A); a
repo-wide scanner self-check (every `#[cfg(test)]`/`#[test]` in crates/ tools/ resolves to a range, count = grep count).

Sketch (scripts/asan-leaks.py, stdlib only):
```
SRC_ROOT = Path(os.environ.get('ASAN_SRC_ROOT') or Path(__file__).resolve().parents[1])
def local_path(p):              # '/w/crates/x/src/a.rs' -> SRC_ROOT/'crates/x/src/a.rs'; None if not project
    for pre in ('/w/crates/', '/w/tools/'):
        if p.startswith(pre): return SRC_ROOT / p[len('/w/'):]
    return None
TEST_DIR = re.compile(r'^(crates|tools)/[^/]+/(src/tests|tests)/')   # on the repo-relative path
FIXTURE   = (existing anchored FIXTURE_FILE)

@lru_cache(None)
def file_info(rel):             # -> ('missing'|'stale'|'ok', nlines, ranges[(a,b)], whole_file_test, unparsed_from)
    text = read; verify sha256 against MANIFEST[rel] if a manifest exists (else accept: in-container same-tree run)
    toks = lex(text)            # tokens with line numbers; skips // and nested /* */ comments, "..", b"..",
                                # r#".."#, br#".."#, char/byte literals ('{', '\'', '\u{7b}') vs lifetimes ('a)
    ranges = []
    for each outer attribute group (#[...] sequence, doc comments allowed) preceding an item:
        if any attr is cfg(P) with test_only(P) or the attr is #[test]:
            item_end = end of the item: next top-level '{'..matching '}' (mod/fn/impl/trait/macro!{}) or ';'
                       (mod x; -> also mark resolved file whole-file-test: #[path] or x.rs / x/mod.rs)
            ranges.append((line of first attr, line of item_end))
        an attr that is cfg(...) mentioning `test` but not parsable -> unparsed_from = its line (fail closed)
    return ...
def test_only(P): P == test | all(..., Q, ...) with any test_only(Q) ; any(...)/not(...)/other -> False
def frame_class(f):             # f = (fn, file, line)
    rel = repo-relative path
    if FIXTURE.search(file): return 'harness'
    st, n, ranges, whole, unp = file_info(rel)
    if st != 'ok' or not line or int(line) > n: return 'other'
    if TEST_DIR.match(rel) or whole: return 'harness-test'      # out-of-line modules via `mod x;` handled in file_info
    if unp and int(line) >= unp: return 'other'
    return 'harness-test' if any(a <= L <= b for a, b in ranges) else 'rust-project'
```
- Whole-file test set: crates/*/src/tests/**, crates/*/tests/**, tools/*/tests/**, plus files reached from a cfg(test)
  `mod x;` (resolve `#[path]` relative to the declaring file's dir; recurse into that module's own `mod y;` children).
  Self-check: each `src/tests/` dir must be declared by a cfg(test) `mod tests;` -- assert, else the dir rule is off for it.
- Decide the subprocess-test.rs case explicitly (tests/subprocess_test_program.rs compiled into a bin): harness-test by the
  dir rule; document it, or exclude that file from TEST_DIR so it becomes rust-project (safer).
- Unknown-frame guard (option 14): before the first project frame, any frame with fn in ('', '?', '??'), file '' / '??' /
  '??:0', or a module under /w/target that is not an interceptor name -> `other`. Keep ALLOC_FWD skip (CountingAlloc).
- Offline symbolization: `llvm-symbolizer --output-style=JSON --inlining=true` and expand each address into its inline
  chain (innermost first) -> no 2-line parse to break; frames get FileName/Line per inline level.
- Caching: lru_cache per repo-relative path (a few hundred files max, each lexed once per process).
- Stale-source guard: asan.sh writes asan-out/src-manifest.tsv (sha256 of every .rs under crates/ tools/) right before the
  build; the classifier, if the manifest is present, classes a frame `other` when the file's hash differs. In-container
  same-run classification always matches.
- harness-test test name: the outermost project frame whose frame_class is harness-test.

Fixture cases (fixture source tree scripts/tests/asan-leaks-src/ + report; real rustc v0 spelling; expected class):
| # | first project frame (fn @ file:line) | expected |
|---|---|---|
| 1 | `<libtransmission::tests::bug40_regress::M as libtransmission::web::tr_web__Mediator>::notify` @ src/web.rs (default method body line) | rust-project |
| 2 | same `::{closure#0}` @ src/web.rs (line inside the default method) | rust-project |
| 3 | `<&libtransmission::tests::x::T as libtransmission::Trait>::m` @ src/trait_x.rs (blanket impl) | rust-project |
| 4 | `<[libtransmission::tests::x::T] as libtransmission::Trait>::m` @ src/trait_x.rs | rust-project |
| 5 | `libtransmission::run::<fn() -> libtransmission::tests::x::Y>` @ src/run.rs | rust-project |
| 6 | `<libtransmission::Cache<fn() -> u8> as libtransmission::tests::x::T>::m` @ src/run.rs (prod line) | rust-project |
| 7 | legacy `libtransmission::log::run_tests::{{closure}}::h0123456789abcdef` @ src/log.rs (prod line) | rust-project |
| 8 | `#2 0x.. in ?? ??:0` ahead of a test-file frame | other |
| 9 | `libtransmission::benc::parse::<0, libtransmission::tests::benc_test::ContextHandler>` @ src/benc.rs | rust-project |
| 10 | `<libtransmission::cache::Cache<libtransmission::tests::cache_test::Key> as core::default::Default>::default` @ src/cache.rs | rust-project |
| 11 | `libtransmission::crypto_utils::tr_ssha1_test::{closure#0}` / `tr_ssha1_test` / `libtransmission::utils::remote::print_port_test::{shim:vtable#0}` @ prod lines | rust-project |
| 12 | inverse: `<libtransmission::torrent::tr_torrent as libtransmission::Helper>::m` @ src/tests/x_test.rs (names say prod) | harness-test |
| 13 | `libtransmission::tests::foo_test::leaky_body` / `::body::{closure#0}` / `::helper::<u8>` @ src/tests/foo_test.rs | harness-test |
| 14 | `libtransmission::widget::uns99_leak_tests::direct` @ src/widget.rs line inside `#[cfg(test)] mod uns99_leak_tests {..}` | harness-test |
| 15 | `<libtransmission::tests::foo_test::H as libtransmission::benc::Handler>::int64` @ src/tests/foo_test.rs | harness-test |
| 16 | integration test frames @ crates/daemon/tests/x.rs and tools/y/tests/z.rs | harness-test |
| 17 | copy of the real test-ip_cache.txt record (CountingAlloc @ torrent.rs:8080 in cfg(test), `__rustc::__rust_alloc` @ 8095, then `<..tr_ip_cache>::new` @ ip_cache.rs:498) with a fixture torrent.rs where 8065ff is cfg(test) | rust-project |
| 18 | shim/gtest.rs, src/tests/test_fixtures.rs, src/tests/fixtures/*, src/tests/mod.rs | harness |
| 19 | file:line inside a production fn of a file containing `"#[cfg(test)] mod x {"` in a string, `'{'`, `'}'`, `r#"}}"#`, `/* { /* } */ */` before the line | rust-project |
| 20 | boundaries: line of the `#[cfg(test)]` attr, of `mod t {`, of its closing `}` -> harness-test; line right after the `}` -> rust-project | as stated |
| 21 | `#[cfg(not(test))] fn` and `#[cfg(any(test, feature = "x"))] fn` bodies | rust-project |
| 22 | `#[cfg(all(test, target_os = "linux"))] mod m {..}` body; `#[test] fn t()` outside a cfg(test) mod; `#[cfg(test)] impl X {..}` method body | harness-test |
| 23 | `#[cfg(test)] mod t;` -> fixture file t.rs and `#[cfg(test)] #[path = "../tests/support/mod.rs"] mod support;` target | harness-test |
| 24 | statement-level `#[cfg(test)] { .. }` inside a production fn | rust-project |
| 25 | missing file / line > EOF / manifest hash mismatch / unparsable `#[cfg(test` attr before the line | other |
| 26 | file-less named frame `libtransmission::foo::bar` (module /w/target/..+0x..) ahead of a test frame | other |
| 27 | keep existing 96/4096/128 cases (harness / harness-test / rust-project) | unchanged |

### 2. FILE-ONLY: tests directories only, no line ranges
Approach: test iff file is under crates/*/src/tests/, crates/*/tests/, tools/*/tests/ (or is a cfg(test) out-of-line module
file); every frame in any other project file is rust-project, including inline `#[cfg(test)] mod *_tests` bodies.
Decides: path only; zero parsing. Failure modes: none toward the forbidden direction (only a production file living in a
tests dir, e.g. subprocess_test_program.rs -- exclude/document); over-fails inline test-mod leaks (e.g. ip_cache
uns14_unrun_leak_tests bodies, widget-style mods) -> they need allow rows. Test: same fixture minus line-range cases
(14 expects rust-project). Strongest review-proofness, weaker fidelity to "test code -> harness-test".

### 3. Option 1 AND symbol confirmation (symbol may only demote)
Approach: harness-test iff option 1 says test AND the frame's own-path heuristic (B74-A19r `in_test_module`, fixed for `->`,
`{{closure}}`) also says test or the file is in a tests dir; otherwise rust-project. Decides: file:line is necessary;
names can only move test -> production, never the reverse, so every review-2 name bug becomes fail-safe. Failure modes:
true test frames whose name lacks a test module (closures in odd spellings, `<T as FnOnce<()>>::call_once` shims) become
rust-project (over-fail); more code to review. Test: option-1 fixture + cases where names disagree (12 -> harness-test
because file is in tests dir; a cfg(test) range line with a non-test-looking name -> rust-project).

### 4. rustc's knowledge via rustdoc JSON item spans
Approach: in the container, `cargo rustdoc -p <crate> --lib -- -Zunstable-options --output-format json
--document-private-items` twice: plain (production cfg) and with `--cfg test`. Collect every item span (fn, impl, trait
incl. default methods, mod). Production iff the frame line lies in a span of the plain run; test iff only in the
`--cfg test` run; neither -> other. Decides: rustc's own cfg evaluation, generics included (no monomorphization needed).
Failure modes: items inside fn bodies/macro-generated items not documented (covered by the enclosing fn span); integration
test crates and bins need their own runs; JSON format churn on nightly; extra build minutes; cfg features must match the
asan build. Test: same fixture via a small fake JSON; cross-check ranges vs option-1 scanner on the real tree.

### 5. rustc via syn: build-time range generator
Approach: a small tool (tools/cfgtest-ranges, uses syn already in Cargo.lock, `full` feature + `proc-macro2` span-locations)
parses every crate/tool .rs and writes target/.../cfgtest-ranges.tsv (file, start, end) for items with test-only cfg or
`#[test]`; asan-leaks.py reads the TSV instead of lexing. Decides: exact Rust parse (no hand lexer). Failure modes: new
crate + feature availability offline; cfg predicate logic still hand-written; TSV must be regenerated per build (stale ->
other). Test: unit tests of the tool on fixture sources + option-1 fixture against the TSV.

### 6. rustc `-Zunpretty=hir-tree` (or `ast-tree,expanded`) production span oracle
Approach: `cargo rustc --lib -- -Zunpretty=hir-tree` on the production cfg; HIR is post-cfg-strip and pre-monomorphization,
so every production fn/closure body span is listed; a frame line inside one -> production, else test (or other if also
absent from the `--cfg test` dump). Failure modes: parsing Debug output (unstable, huge); macro spans; nightly-only.
Test: as option 4.

### 7. Option 1 deciding on the enclosing function's start line (DWARF DW_AT_decl_line)
Approach: llvm-symbolizer JSON gives `StartLine`/`StartFileName` of the (inlined) function; classify that line instead of
the frame line. Decides: the function definition site; removes statement-level cfg(test) and macro-body line oddities.
Failure modes: needs offline symbolization of every frame (runtime frames carry no StartLine); closures' StartLine is
the closure; host lacks symbolizer -> other. Test: option-1 fixture with a canned JSON symbolizer stub.

### 8. DWARF namespace chain instead of demangled name
Approach: for the frame PC, read the subprogram DIE's parent DW_TAG_namespace chain (llvm-dwarfdump --lookup=ADDR). This is
the definition path (`libtransmission::web::tr_web__Mediator` for a default method, `libtransmission::x::{impl#3}` for an
impl), never the Self type or generic args; test iff a namespace component is a cfg(test) module -- known from option-1
scanner (mod names declared under cfg(test)), not from a `_tests` name pattern. Failure modes: tool dependency, slow per
PC, DWARF of closures/inlined; still needs the module set. Test: dwarfdump stub fixtures.

### 9. Option 1 with brace matching via tree-sitter-rust or rustfmt
Approach: replace the hand lexer with a real parser available in the container (tree-sitter python binding, or `rustc
-Zparse-crate-root-only`/`rustfmt --emit` spans). Failure modes: dependency not in the image/offline; same cfg logic. Test: as 1.

### 10. Option 2 + inline test modules moved out of production files
Approach: refactor every inline `#[cfg(test)] mod *_tests {}` into src/tests/ files, then the path rule is exact and the
scanner is unnecessary; add a lint (scripts/dev check) forbidding inline cfg(test) blocks. Failure modes: large code
churn outside HK-19 scope (92 sites), touches test files (test-change table). Test: lint + option-2 fixture.

### 11. Source-pinned scanning (git blob) for re-classification of saved outputs
Approach: option 1, but read sources via `git show <sha>:path` where <sha> (and a dirty-diff hash) is written into
asan-out at build time; dirty tree -> fall back to manifest or other. Decides: like 1; removes stale-source risk on host
re-runs. Failure modes: dirty worktrees during fixer runs (common) -> many `other`. Test: run on saved outputs at their sha.

### 12. Option 2 for the gate, option 1 as advisory
Approach: the gate verdict uses option 2 (inline test-mod leaks need rows); the report additionally prints option-1's
opinion ("would be harness-test") so the allow row can cite it. Failure modes: two rule sets to explain; rows accumulate.
Test: fixture with both columns.

### 13. Line-table oracle from a production build (cargo build --lib)
Approach: dump the production lib's DWARF line table; (file,line) present -> production, else test. Failure mode, FATAL:
generic production code instantiated only by tests (benc::parse::<Handler>, tr_web__Mediator default methods) has no line
entries in the production build -> classed test. Only usable as the inverse check (present -> production, absent -> other).
Test: fixture 1/9 must be rust-project -- this option fails them unless used inverted.

### 14. (c) Symbol fallback only for file-less frames -> other (component policy)
Approach: names are consulted only to SKIP known non-allocating frames (malloc-family interceptors, ALLOC_FWD shims, std via
file prefix); a frame with no file (or `??`/`??:0`/`?`) ahead of the first project frame makes the leak `other`; a leak with
no project frame at all keeps the c-library/other logic. Failure modes: more `other` when the symbolizer is missing (host).
Test: fixture cases 8, 25, 26.

### 15. Name-based own_path, review-2 findings patched
Approach: keep B74-A19r, fix `->`, legacy `{{closure}}`, `??`, and class every trait-qualified `<X as Y>::m` frame in a
production file rust-project. Failure modes: still an open-ended grammar (`dyn`, `impl Trait`, `for<'a>`, const generics,
`{shim:..}`, `{impl#N}`, future demangler spellings); a third review is likely to find another form. Test: crafted list.

### 16. Restrict harness-test to tests-dir files AND test-module names (strict intersection, no source read)
Approach: harness-test iff file in a tests dir AND own-path has `tests` segment; inline mods -> rust-project. Equivalent in
safety to option 2 with extra name noise. Failure modes: over-fail; names add nothing. Test: option-2 fixture.

### 17. Drop the harness-test class entirely
Approach: everything not a fixture file needs an allow row. Failure modes: contradicts the ruling ("accepted but listed");
row churn per test leak. Test: trivial.

### 18. Runtime symbolization with inlining everywhere
Approach: set ASAN_SYMBOLIZER_PATH to the container llvm-symbolizer for every test process so no output needs offline
symbolization; offline path becomes a fallback -> other. Supporting change for any option above; removes `?` frames and the
`--inlining=false` residual. Test: grep saved outputs for `(module+0x..)` frames = 0.

### 19. Curated range file checked by self-test
Approach: docs/audit/asan-test-ranges.txt lists (file, start, end) of inline test modules by hand; self-test asserts each
range starts at a `#[cfg(test)]` line and ends at the matching brace and that no unlisted `#[cfg(test)]` exists. Failure
modes: maintenance; drift caught only by the self-test. Test: self-test over the real tree.

### 20. Proc-macro / attribute marker emitting test ranges
Approach: a crate attribute or `#[asan_test_region]` on test modules records `file!()`/`line!()` spans into a link section
the classifier reads from the binary. Failure modes: production code change, macro plumbing, overkill. Test: binary dump.
