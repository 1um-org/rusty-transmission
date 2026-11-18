# RW06 fixer note (serializer rewrite, cell B48)

Base: 4d316a8c (RW05 on 7e1271f2). Branch B48. `serializer.rs` is rewritten wholesale (1965 -> 570 lines): `//@ upstream:` replaced by `//@ rewritten-from: libtransmission/serializer.h` and `.cc`, all `//|` lines dropped. last-1to1 sha = 7e1271f2 (`git show 7e1271f2:crates/libtransmission/src/serializer.rs`). Records to write by the paperwork step: LEDGER note `1:1 mapping dropped (RW-06), last-1to1:7e1271f2`, `line_checked` = `n/a (rewritten)`; one DECISIONS line.

## Done in earlier units (kept, not redone)
BUG-33 (typed `Field`, SER-B8), BUG-15b (locked converter storage, SER-B9), BUG-19 (range checks, SER-B10). Their behaviour is pinned by the existing `Bug19IntegerConvertersRejectOutOfRange`, `bug15b_converters_8_threads` and the two `Field` doctests (compile_fail and ok), all unchanged.

## What changed (crates/libtransmission/src/serializer.rs)
- `trait Convert { load(&tr_variant) -> Option<Self>; save(&self) -> tr_variant }` replaces `Converters__Dispatch` (`serialize_chain`/`deserialize_chain`). The defaults are the old error branch (same `ERROR: No serializer/deserializer registered for type ...` texts, `[deviation: serializer.002/003]`). `Converters::serialize/deserialize` consult the registry first, then `T::save`/`T::load`; `Converters::add` and the `TypeMap` storage under a lock (serializer.014) are unchanged.
- Scalars: `convert_plain!` (bool, f64, i64) and one `load_int<T: TryFrom<i64>>` for usize, u64, u16 (mode_t), port, diffserv: the seven identical `to_*`/`from_*` bodies are gone; BUG-19 range checks identical.
- Enums: one `table_lookup(&[(&[u8], E)], v)` (string: lower-cased, stripped name; integer: the enum's code) and `table_name` for encryption, log level, preallocation, verify mode and preferred transport. The six open-coded scans and four reverse lookups are gone.
- Containers: `load_list`/`save_list` shared by Vec, VecDeque, LinkedList, BTreeSet and arrays (`from_push_back_range`/`from_insert_range`/`from_array` and the `Range`/`PushBackRange`/`InsertRange`/`ArrayRange`/`Reservable` glue traits and `is_*_v` are gone, `Box<dyn Iterator>` too). `Vec<u8>` (a string) and `Vec<tr_preferred_transport>` are chosen by `TypeId` inside the `Vec<T>` impl.
- `FieldsTuple`: one recursive macro `fields_tuple!` (0..=64 fields) in place of 65 invocations (serializer.012).
- `Option<T>`, `to_value`, `to_variant`, `Field`, `Field__MemberPtr`, `Field__Item`, `FieldsTuple`, `load`, `save`, `Converters`, `Converters__Deserialize/Serialize` keep their names and signatures (`Field__MemberPtr::T: Convert` instead of `Converters__Dispatch`).
- `impl From<tr_preferred_transport> for Val` replaces the hand-written `tr_variant__Val` impl (RW05 compat trait); settings_test.rs still assigns a transport to a variant.

## Files
- `crates/libtransmission/src/serializer.rs`: the rewrite.
- `crates/libtransmission/src/tests/serializer_tests.rs`: `Converters__Dispatch` -> `Convert` in 5 places (impl and a bound; same assertions); module `rw06_golden` appended (6 tests, see below). No other file touched (no ripples).

## Tests
Added (written first, pass on base 4d316a8c and after, same names): `rw06_golden_session_settings_roundtrip` (tr_session::Settings default save, stress load with names/ints/out-of-range, round trip, not-a-map, as compact JSON bytes), `rw06_golden_rpc_and_alt_speed_settings_roundtrip`, `rw06_golden_enum_and_scalar_converter_tables` (every converter: ~50 inputs each incl. unknown strings, case/space variants, out-of-range ints, bool/real/null/list/map; save of 0..=10 and 255, with variant index), `rw06_golden_custom_converter_registry` (unregistered, add, re-add wins, only-serialize, only-deserialize, add None/None), `rw06_golden_container_converters` (Vec/VecDeque/LinkedList/BTreeSet/array/Option/nested/strings, failures leave the target unchanged), `rw06_golden_field_tuple_load_save`.
Before (`ci-logs/ut-B48-RW06-before.log`, filters serializer_tests settings_test variant_test json_test benc_test rw06_golden): 135 passed, 0 failed. After (`ci-logs/ut-B48-RW06-after.log`): 135 passed, 0 failed, identical names. Also after: `--doc serializer` 2 passed (Field compile_fail + ok); `--lib` filters rpc_test api_compat resume stats alt_speeds session: 89 passed, 2 ignored (pre-existing). `cargo check --workspace --all-targets`, `clippy -D warnings`, `fmt --check`: clean. line-check on tests/serializer_tests.rs OK (serializer.rs is rewritten, no `//@ upstream:`). devcheck: 1770 DEV rows, findings 0.

## Behaviour changes needing DEV rows
None needed for supported use. One edge: the built-in converters no longer need `Converters::ensure_default_converters()`; before it ran, a built-in type (and `Vec<u8>` strings) hit the "No serializer registered" error branch, now they convert. `ensure_default_converters` is kept as an empty compat function (utils.rs:1869 calls it at startup). `u8` still has no converter (error branch, pinned by the golden table test). Suggested row if wanted: serializer.021 (p6-fix style, no value changes). Error texts, serialized bytes (including `Str` vs `StaticStr` of encryption names), settings JSON: identical (golden).

## DEV anchors
All anchors serializer.002-014 and 020 are kept in the new file (moved lines; devcheck c-anchor/e-locator clean). serializer.001 stays withdrawn. DEV row line numbers (`serializer.rs | <line>`) point to the old file and need updating by the paperwork step.

## unsafe (grep -c unsafe)
serializer.rs 0 -> 0, tests/serializer_tests.rs 0 -> 0.

## DEFERRED (old API kept as compat so held files compile byte-unchanged)
- `Converters::ensure_default_converters()` (empty): utils.rs:1869 (free file, left).
- `impl From<tr_preferred_transport> for Val` (was `tr_variant__Val` impl): tests/settings_test.rs:780, 813 (free test, left as is).
- Held files use only `Field`, `Field__MemberPtr` (impls), `load`/`save`, `Converters::serialize/deserialize`, `to_variant`: session.rs, session_alt_speeds.rs, rpc_server.rs, stats.rs, api_compat.rs, resume.rs compile byte-unchanged. No wrapper was needed beyond the two above.
- Removed with no caller anywhere: `serializer::detail`/`detail__2`, `Range*`/`Reservable`, `is_*_v`, `reserve_if_possible(__2)`, `from_*`/`to_*` helpers (private or crate-internal only).

## Review follow-up
Added rw06_golden_add_on_builtin_type (add::<bool>(None,None) keeps the built-in; a custom converter on the built-in [bool; 7] wins and add(None,None) restores it; global registry, so only types no other test converts) and a comment on the TypeId choice in Vec<T> (no specialization). serializer_tests 24 (was 23), settings_test 31; clippy -D warnings, fmt clean. Log: ci-logs/ut-B48-RW06b-after.log (line-check n/a: rewritten file).
