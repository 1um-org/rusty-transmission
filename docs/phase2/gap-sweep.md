# Gap sweep (GS1): `[gap:` tags vs RULEBOOK 1.0

Scope: all 84 `[gap:` tags in `crates/libtransmission/src/*.rs` and `src/tests/*.rs` (grep excluded `target/`). No `.rs` file was edited. Rule references are to `RULEBOOK.md` 1.0.

**Totals: A-tag-only 57, A-needs-change 17, B 10** (B has 9 distinct gaps; values.rs:626 and utils.rs:1884 are the same float-bound gap).

Classes: **A-tag-only** = a 1.0 rule covers it and the code already follows it (remove the tag, or keep it where R4.6 asks for the tag on an open instantiation set). **A-needs-change** = a 1.0 rule covers it and the code must change (one-line action). **B** = no 1.0 rule; the missing rule is summarised in the table and listed at the end.

| file:line | gap text (short) | class | rule | action |
|---|---|---|---|---|
| benc.rs:35 | namespace transmission::benc is nested module | A-tag-only | §2.3 (nested named namespace) | remove tag |
| benc.rs:49 | namespace impl split over two files | A-tag-only | §2.3 (split namespace), R4.26 (re-export) | remove tag |
| benc.rs:289 | type of std::nullopt constant | A-tag-only | R4.11 (nullopt is None), R4.17 (assoc const) | remove tag |
| benc.rs:392 | stored string_view | A-tag-only | R4.15 (stored view is *const [u8]) | remove tag |
| benc.rs:395 | implicit default ctor BasicHandler | A-tag-only | §2.2, R4.8 (new + Default) | remove tag |
| benc.rs:429 | variadic members pathStartsWith/pathIs | A-tag-only | R4.6 (tuple + glue traits) | remove tag |
| benc.rs:629 | aggregate init of ParserStack<N> | A-tag-only | R4.8 (all-defaults literal), §2.2 | remove tag |
| log.rs:286 | variable template, SFINAE detection (tm_gmtoff) | A-tag-only | R4.6 (SFINAE: bound; variable template: glue trait) | remove tag |
| log.rs:408 | new expression | A-tag-only | R4.14 (Box::into_raw) | remove tag |
| log.rs:585 | delete expression | A-tag-only | R4.14 (drop Box::from_raw) | remove tag |
| log.rs:728 | new small::map for static | A-tag-only | R4.14, R4.17 (Global) | remove tag |
| log.rs:758 | _! NLS macro inlined as literal | A-needs-change | R4.22 (`_(a)` is `__!(a)`) | write `__!(c"...".as_ptr())` (utils.rs:54 `__` macro) instead of inlining; remove tag |
| values.rs:51 | static_cast of enum template param to integer | B | none (R4.23 covers concrete enums only) | see gap 2 below |
| values.rs:272 | static members Config::memory/speed/storage defined in utils.cc | A-needs-change | R4.17 (out-of-line static; tag "static member; definition in <file>") | retag the three declaration lines from "declaration; definition in source section" to "static member; definition in utils"; remove gap tag |
| values.rs:626 | template arithmetic on Number, int and float | B | R4.6 (shim::CInt is integer-only) | see gap 1 below |
| variant_json.rs:83 | named ns inside anonymous ns | A-tag-only | §2.3 (private mod, pub items) | remove tag |
| variant_json.rs:195 | unmanaged_string keeps view of parser input | A-tag-only | R4.15 (view into caller buffer is *const [u8]) | remove tag |
| variant_json.rs:236 | stored string_view cur_key_ | A-tag-only | R4.15 | remove tag |
| variant_json.rs:467 | private member defined outside its module | A-tag-only | §2.3 (pub(crate) when another file names it) | remove tag |
| variant_json.rs:562 | named ns inside anonymous ns | A-tag-only | §2.3 | remove tag |
| variant_json.rs:653 | visitor protocol of visit__2 | A-tag-only | R4.11 (tr_variant__Visitor glue; impl at line 814) | remove tag |
| variant_json.rs:662 | std::nullptr_t parameter written as () | A-needs-change | R4.11 (shim::nullptr_t) | change `_: ()` to `_: shim::nullptr_t`; remove tag |
| variant_json.rs:775 | WriterT is rapidjson Writer or PrettyWriter, no shared trait | B | none (§5.3 gives no shared writer trait) | see gap 3 below |
| variant_json.rs:838 | private member defined outside its module | A-tag-only | §2.3 | remove tag |
| crypto_utils.rs:123 | private field read by tr_sha1 in another module | A-tag-only | §2.3 (pub(crate)) | remove tag |
| crypto_utils.rs:129 | variadic static digest() with tuple and glue traits | A-tag-only | R4.6 (tuple form, tr_sha1__Arg/__Args) | remove tag |
| crypto_utils.rs:209 | private field read by tr_sha256 in another module | A-tag-only | §2.3 | remove tag |
| crypto_utils.rs:215 | variadic static digest() for sha256 | A-tag-only | R4.6 | remove tag |
| crypto_utils.rs:427 | implicit default ctor of tr_salt_shaker | A-needs-change | §2.2, R4.8 (pub fn new; Default calls new) | add `pub fn new() -> Self` holding the literal (buf_ zeroed); make Default::default call new(); remove tag |
| crypto_utils.rs:484 | implicit default ctor of tr_urbg | A-needs-change | §2.2, R4.8 | same as :427 for tr_urbg (new holds the literal, Default calls new); remove tag |
| crypto_utils.rs:503 | thread_local in function template | B | none (R4.17 has no thread_local row; TypeMap is not thread-local) | see gap 4 below |
| crypto_utils.rs:668 | stl transform | A-tag-only | R4.15 (std::transform as index loop) | remove tag (in-place loop follows the rule) |
| crypto_utils.rs:771 | stl copy_if with back_inserter | A-needs-change | R4.15 (out.extend(v[b..e].iter().filter(..).cloned())) | replace the for-loop with the R4.15 form; remove tag |
| crypto_utils.rs:817 | iterator type params InIt/OutIt | B | none (R4.15 covers container positions, not generic iterators) | see gap 5 below |
| variant.rs:601 | enum-class values need own impl | A-tag-only | R4.6 (if constexpr on type, one impl per instantiation) | keep tag: R4.6 asks for it while the set is open |
| variant.rs:987 | stored string_view (Alt6) | A-tag-only | R4.15 | remove tag |
| variant.rs:1271 | members pub(crate) for other variant files | A-tag-only | §2.3 | remove tag |
| variant.rs:1688 | generic lambda as visitor | A-tag-only | R4.11 (visitor struct implements tr_variant__Visitor) | remove tag (impl at line 1693) |
| variant_benc.rs:64 | namespace impl split over two files | A-tag-only | §2.3 | remove tag |
| variant_benc.rs:218 | named ns inside anonymous ns | A-tag-only | §2.3 | remove tag |
| variant_benc.rs:276 | operator= for Val=int64_t, ordinal assumed | A-needs-change | R4.11, §2.2 (OVERLOADS.tsv authoritative) | confirm operator_assign ordinal in OVERLOADS.tsv, fix if wrong; remove tag |
| variant_benc.rs:434 | holds_alternative<Val> member template, turbofish | A-tag-only | §2.2, R4.6 (template member) | remove tag |
| variant_benc.rs:499 | private member defined outside its module | A-tag-only | §2.3 | remove tag |
| variant_benc.rs:579 | std::nullptr_t parameter written as () | A-needs-change | R4.11 (shim::nullptr_t) | change `_: ()` to `_: shim::nullptr_t`; remove tag |
| variant_benc.rs:738 | visitor protocol of BencWriter | A-tag-only | R4.11 (impl at line 741) | remove tag |
| variant_benc.rs:761 | private static member defined outside its module | A-tag-only | §2.3 | remove tag |
| tr_strbuf.rs:538 | conversion operator named operator auto | A-tag-only | R4.21 (operator_auto) | remove tag |
| tr_strbuf.rs:625 | overload resolution of append templates | A-tag-only | R4.6 (element glue trait tr_strbuf__Arg), §2.2 | remove tag |
| utils.rs:54 | `_` is not a valid macro name | A-tag-only | R4.22 (`__!`) | remove tag |
| utils.rs:130 | object-like macro naming main (tr_main) | A-needs-change | R4.22 (alias or macro_rules expanding to name) | emit the R4.22 alias (for example `pub use main as tr_main;`-style) instead of the no-equivalent note; remove tag |
| utils.rs:150 | stl for_each (tolower) | A-tag-only | R4.15 (iter_mut().for_each) | remove tag |
| utils.rs:166 | stl for_each (toupper) | A-tag-only | R4.15 | remove tag |
| utils.rs:260 | sv->find_first_of member | B | none (R4.15 lists free std::find_first_of, not the member) | see gap 6 below |
| utils.rs:906 | stl find_if_not | A-tag-only | R4.15 (position of !f) | remove tag |
| utils.rs:993 | utf8_replace_invalid signature assumed | A-needs-change | §5.5, §11 (return type not stated) | verify shim fn returns Vec<u8>; remove tag |
| utils.rs:1249 | stl unique | A-tag-only | R4.15 (dedup) | remove tag |
| utils.rs:1738 | stl rfind | A-tag-only | R4.15 (rposition) | remove tag |
| utils.rs:1884 | floating-point bound trait for tr_num_parse | B | R4.6 (CInt is integer-only) | see gap 1 below |
| tests/test_fixtures.rs:47 | names from transitively reached headers | A-tag-only | R4.26 (use placement; glob) | remove tag |
| tests/test_fixtures.rs:224 | protected members used by derived test classes | A-tag-only | §2.3 (protected = pub(crate)) | remove tag |
| tests/test_fixtures.rs:250 | mem-initialiser refers to earlier member | A-needs-change | R4.8 (reads this.<member> after the literal) | build `let mut this = Self {placeholders}` then assign in order, instead of using locals; remove tag |
| tests/variant_test.rs:66 | class template over parameter pack of lambdas | A-tag-only | R4.6 (generic over tuple Args), R4.21 | remove tag |
| tests/variant_test.rs:123 | converting ctor/operator= ordinal assumed | A-needs-change | R4.11, §2.2 | confirm operator_assign ordinal in OVERLOADS.tsv; remove tag |
| tests/variant_test.rs:1264 | tr_variant::visit visitor interface | A-tag-only | R4.11 | remove tag |
| tests/variant_test.rs:1326 | recursive self-passing generic lambda | B | none (R4.16 has no self-passing closure rule) | see gap 8 below |
| serializer.rs:60 | variable template with partial specialisations (is_push_back_range_v) | A-needs-change | R4.6 (glue trait with associated const) | express as `const VALUE: bool` with default false and impls, not fn value(); remove tag |
| serializer.rs:84 | variable template, is_insert_range_v | A-needs-change | R4.6 | same as :60; remove tag |
| serializer.rs:104 | variable template, is_std_array_v | A-needs-change | R4.6 | same as :60; remove tag |
| serializer.rs:117 | variable template, is_optional_v | A-needs-change | R4.6 | same as :60; remove tag |
| serializer.rs:127 | duck-typed container ops (size, push_back, insert, reserve, []) | B | none (R4.6 gives only the HasCStr example) | see gap 7 below |
| serializer.rs:220 | ambiguous overload reserve_if_possible | A-tag-only | R4.6 (SFINAE: drop constraint, keep bound) | remove tag |
| serializer.rs:270 | if constexpr on type, open chain | A-tag-only | R4.6 (glue trait, one impl per instantiation) | keep tag: R4.6 asks for it while the set is open |
| serializer.rs:374 | derived Clone/Copy would add T bounds | B | none (R4.2.3 silent on bounds of generic structs) | see gap 9 below |
| serializer.rs:382 | static data member template converter_storage | A-tag-only | R4.6 (shim::TypeMap) | remove tag |
| serializer.rs:395 | if constexpr on type in serialize/deserialize | A-tag-only | R4.6 | keep tag (open set) |
| serializer.rs:490 | pointer-to-member template parameter | A-tag-only | R4.6 (marker type + glue trait) | remove tag |
| serializer.rs:528 | tr_variant::Map iterator via vec_ | A-needs-change | R4.15 (get / get_key_value), R4.10 (no private storage) | use map.get_key_value for the entry; drop map.vec_ access; remove tag |
| serializer.rs:558 | std::apply over Field tuple | A-tag-only | R4.6 (std::apply glue, up to 16) | remove tag |
| serializer.rs:849 | nullptr_t argument of converting ctor | A-tag-only | R4.11 (shim::nullptr_t) | remove tag |
| serializer.rs:1821 | if constexpr leaf opt-in | A-tag-only | R4.6 | keep tag (open set) |
| serializer.rs:1836 | unscoped enum to int64 in converting ctor | A-tag-only | R4.23 (e.0 as T), R4.8 (explicit call) | remove tag |
| tests/crypto_test.rs:62 | std::ostringstream | A-tag-only | R4.15 (Vec<u8> with bwrite!) | remove tag |
| tests/crypto_test.rs:183 | libc memcmp on digest bytes | A-tag-only | R4.15 (libc::memcmp) | remove tag |
| tests/crypto_test.rs:204 | libc memcmp on digest bytes | A-tag-only | R4.15 | remove tag |

## Class-B gaps (distinct)

1. Generic numeric template over both integer and floating types: shim::CInt is integer-only, no float counterpart (values.rs:626, utils.rs:1884).
2. Generic static_cast of an enum template parameter to an integer (values.rs:51): R4.23 covers only concrete enums.
3. Generic over two rapidjson writer types with no shared shim trait (variant_json.rs:775).
4. thread_local variable inside a generic function (crypto_utils.rs:503): R4.17 has no thread_local row and TypeMap is not thread-local.
5. Generic iterator type parameters InIt/OutIt (crypto_utils.rs:817).
6. string_view::find_first_of member call (utils.rs:260): R4.15 lists only the free std::find_first_of.
7. Duck-typed container operations on a generic parameter (serializer.rs:127).
8. Recursive self-passing generic lambda (tests/variant_test.rs:1326).
9. derive(Clone, Copy) on a generic struct adds T bounds that C++ does not require (serializer.rs:374).
