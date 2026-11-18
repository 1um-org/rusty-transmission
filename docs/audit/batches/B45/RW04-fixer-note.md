# RW04 fixer note (B45, unit RW-04 variant_json, "variant R2")

Not a wholesale rewrite: variant_json.rs keeps every `//|` mirror line (line-check OK, 1 section). last-1to1 sha not applicable. shim/rapidjson.rs has no `//@ upstream:`.

## Already done by UNS-12 (B41), skipped
Owned-stack builder (`tr_variant_builder`) behind the handler, recursive `JsonWriter` visitor, unsafe 3 -> 0.

## Changes
- shim/rapidjson.rs: `WriterBase` now carries `indent: Option<(u8, u32)>` (None = compact) and holds the single `prefix`, `start`/`end` (container open/close, pretty line breaks and indent), scalar, int, double, string writers. New trait `JsonOut` (all writer calls); `writer_impl!` implements it for `Writer` and `PrettyWriter`. The duplicated `Writer`/`PrettyWriter` container code, `plain_prefix`/`pretty_prefix`, `writer_common!` are gone (~300 lines -> ~230). `Reader` gets `depth`/`max_depth`, `Reader::with_max_depth(n)` (default unbounded) and `parse_container` (applies the cap after consuming the bracket: `kParseErrorTermination` at the same stream offset as before). Writer methods are now trait methods (callers `use` the trait via `crate::shim::rapidjson::JsonOut`; only variant_json.rs and the shim tests call them).
- variant_json.rs: `JsonWriter__WriterT` and its two impls removed (bound is `rapidjson::JsonOut`); one `write_value<W: JsonOut>` entry used by compact and pretty `to_json_string`, containers recurse through it; MaxDepth cap moved into `Reader` (`with_max_depth(MaxDepth)`, `push_stack` is just `builder_.push`); dead `copy` flag removed from the handler's inherent `String`/`Key` (the `Handler` trait keeps the rapidjson `(str, copy)` shape, the impl ignores it). NaN/inf -> `null` kept (operator_call__5).

## Tests
- Added (variant_json.rs `rw04_golden_tests`): `golden_nested_containers`, `golden_escapes_and_utf8`, `golden_nan_and_inf_become_null`, `golden_max_depth_error` (byte-exact compact and pretty; 63 nested ok, 64 -> E2BIG "Max stack depth reached; unable to continue parsing", lists and objects). They pass on the base too (verified before the change).
- Added (shim): `reader_max_depth_terminates`.
- No test removed or changed.

## Evidence
`cargo test -p libtransmission --lib -- json variant`: before 89 passed (ci-logs/ut-B45-RW04-before.log); base + 4 golden 93 passed; after 94 passed (ci-logs/ut-B45-RW04-after.log). cargo check --workspace --all-targets, clippy -D warnings, fmt --check clean; line-check OK on variant_json.rs.

## Behaviour changes
none (no DEV row). DEV anchors variant_json.012/013/015/016/018 kept in place.

## Unsafe per file (before -> after)
variant_json.rs 0 -> 0; shim/rapidjson.rs 0 -> 0; tests/json_test.rs 0 -> 0; tests/variant_test.rs 0 -> 0.

## DEFERRED
none. GP/GRPC byte-identical confirmation is for the COORD gates.
