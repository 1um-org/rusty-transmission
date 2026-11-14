# Check: RULEBOOK 1.1 (docs/rulebook/RULEBOOK-1.1-full.md) vs 1.2 (RULEBOOK.md + topic files)

Method: every non-blank 1.1 line was matched verbatim in RULEBOOK.md or a topic file; every 1.1 section body was matched verbatim in the topic file its core line points to; core rule statements for R4.1-R4.14, §9, §11, §12 and §13 were compared with the topic text; core-only tokens were scanned for new content.

Header
- Version/status line (1.1 l.3): ok (version bump to 1.2 stated; §13 carries the change rule)
- Audience (l.5): ok
- Baseline (l.7): fixed: restored "C++ example citations are file:line relative to upstream/ at that commit; Rust snippets are normative for shape and naming; they show the rules, not finished code."
- Contents (l.9-22): ok (index only; core lists sections 1-13)

§1 Line format, file mapping, split files (format-files.md)
- 1.1 Markers, incl. standard tag table: ok (tags verbatim)
- 1.2 Where the Rust lines go: ok
- 1.3 File mapping, module declarations, crate attributes: ok
- 1.4 Split files: ok
- 1.5 Blank lines, comments: ok

§2 Names (names.md)
- 2.1 Identifiers kept exactly: ok
- 2.2 Overloads: ok
- 2.3 Namespaces and visibility: ok
- 2.4 Keywords: ok

§3 Design rule and UPSTREAM_BUGS.md (bugs-deviations.md)
- 3.1 Rule: ok
- 3.2 UPSTREAM_BUGS.md: ok

§4 Construct mappings
- intro sentence ("Every rule has one mapping and at least one upstream example. The Rust code uses the §11 shim types where named."): fixed: restored as line under the §4 heading
- R4.1 Fundamental types (classes-ctors.md): ok
- R4.2 Classes and structs (classes-ctors.md): ok
- R4.3 Member functions (classes-ctors.md): ok
- R4.4 this/self (classes-ctors.md): ok
- R4.5 Interfaces, inheritance, virtuals, Mediators (classes-ctors.md): ok
- R4.6 Templates (classes-ctors.md): ok
- R4.7 Destructors and RAII (classes-ctors.md): ok
- R4.8 Constructors (classes-ctors.md): ok
- R4.9 Copy and move (classes-ctors.md): ok
- R4.10 auto, locals, control flow (control-types.md): ok
- R4.11 optional/pair/tuple/variant (control-types.md): ok
- R4.12 Default arguments (control-types.md): ok
- R4.13 Pointers, references, const (control-types.md): ok
- R4.14 Smart pointers (control-types.md): ok
- R4.15 Strings and containers (strings-containers.md): ok
- R4.16 Callbacks, lambdas, std::function (callbacks-statics.md): ok
- R4.17 Static and global state (callbacks-statics.md): ok
- R4.18 Integer conversions (integers-concurrency.md): ok
- R4.19 Mutexes, atomics, threads, chrono (integers-concurrency.md): ok
- R4.20 constexpr, static_assert (integers-concurrency.md): ok
- R4.21 Operators (operators-macros-enums.md): ok
- R4.22 Macros (operators-macros-enums.md): ok
- R4.23 Enums (operators-macros-enums.md): ok
- R4.24 Errors and exceptions (operators-macros-enums.md): ok
- R4.25 Variadics, printf (operators-macros-enums.md): ok
- R4.26 #include (preprocessor.md): ok
- R4.27 #ifdef and platform (preprocessor.md): ok
- R4.28 Forward declarations, extern, typedef (preprocessor.md): ok

§5 Replaced C++ libraries (libraries.md)
- 5 intro (DEVIATIONS entry, replaced-library, deviation tag): ok
- 5.1 fmt: ok
- 5.2 small: ok
- 5.3 rapidjson: ok
- 5.4 sigslot / observable: ok
- 5.5 fast_float, utfcpp, wide-integer: ok
- 5.6 googletest (see §9): ok

§6 FFI (ffi-unsafe.md)
- 6.1 Who declares extern "C": ok
- 6.2 Calling C: ok
- 6.3 libevent trampolines: ok

§7 unsafe policy (ffi-unsafe.md): ok

§8 DEVIATIONS.md (bugs-deviations.md): ok

§9 Tests (tests-gtest.md)
- 9 intro (location, D-012, different translator): ok
- 9.1 Macros: ok
- 9.2 Assertions: ok
- 9.3 Fixtures: ok
- 9.4 Parameterised tests: ok
- 9.5 Locale and environment: ok
- 9.6 Assets: ok
- 9.7 Example (-> §10.3): ok

§10 Worked example (worked-example.md): ok

§11 Shim contract (shim.md): ok (all required name groups listed)

§12 Resolved questions and open items (history.md)
- Q1-Q16: ok
- Open items for Phase 2: ok

§13 Change control
- Only orchestrator changes; gap-tag rule; mapping-additions rule: ok
- Change log (0.1 to 1.1 entries): ok (moved verbatim to history.md; core points to it)

New rules in 1.2: none found (core tokens and phrasing checked against 1.1; only reorganisation and the version line are new).

Totals: 1.1 sections/rule IDs checked: 92 (header 4, §1-§13 incl. R4.1-R4.28, 5.1-5.6, 6.x, 9.x, §12 items). Fixed: 2 (Baseline sentence; §4 intro sentence).
