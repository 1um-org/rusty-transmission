# crates/libtransmission/src/shim/rapidjson.rs lines 1146-2344
lines: 1199 | unsafe: 0

## BUG?
- crates/libtransmission/src/shim/rapidjson.rs:1306 — `(mp.f >> (-one.e)) as u32` silently truncates if `mp.e > -32`; the invariant comes from cached-power selection and is not asserted.
- crates/libtransmission/src/shim/rapidjson.rs:1681,1683 — `Double` on NaN/inf emits the separator (prefix runs first) and then writes nothing, so `[1,,2]` is produced (pinned by test at 2295-2306); only the caller guard at variant_json.rs:708 keeps this from reaching output.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/shim/rapidjson.rs:1431 — `prettify` heap-allocates `vec![0u8; 64]` on every double; a stack `[0u8; 64]` suffices.
- crates/libtransmission/src/shim/rapidjson.rs:1599,1608-1610 — integers go through `i128::to_string()` and doubles through a temporary `Vec::with_capacity(25)` before `put_all`; both could write straight to the output stream without intermediate allocations.
- crates/libtransmission/src/shim/rapidjson.rs:1525,1526,1527,1530,1534 — `OutputStream` uses C++-style `Put`/`Flush`; `std::io::Write` or `std::fmt::Write` would be the idiomatic sink trait.
- crates/libtransmission/src/shim/rapidjson.rs:1650-1705,1724-1754 — public writer methods are PascalCase (`StartObject`, `Key`, `Int64`, ...); the module-wide `#![allow(nonstandard_style)]` at line 33 hides this; snake_case would be idiomatic but renaming ripples into the trait impls in variant_json.rs:797-815.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/rapidjson.rs:1694,1697,1700,1703 — `SetMaxDecimalPlaces`, `GetMaxDecimalPlaces`, `IsComplete`, and `Flush` (generated for both writers by the macro) have no caller anywhere in the repo, not even tests; dead code, not removed here.
- crates/libtransmission/src/shim/rapidjson.rs:1775 — `SetIndent` has no caller anywhere in the repo, not even tests; dead code, not removed here.
- crates/libtransmission/src/shim/rapidjson.rs:1660,1665,1675 — `Int`, `Uint`, `Uint64` on both `Writer` and `PrettyWriter` (via the macro) are TEST-ONLY: their only callers are `nonfinite_emits_separator_only` (2300) and `integer_writes` (2314-2317); production writes ints through `Int64` only.
- crates/libtransmission/src/shim/rapidjson.rs:1721-1723 — `Writer::plain_prefix` is a one-line passthrough to `base.prefix`; the macro could call `base.prefix` directly.
- crates/libtransmission/src/shim/rapidjson.rs:1568-1590,1789-1821 — `prefix` and `pretty_prefix` duplicate the same level/value-count bookkeeping with different separators.
- crates/libtransmission/src/shim/rapidjson.rs:1733-1755,1832-1874 — `EndObject`/`EndArray` are duplicated between `Writer` and `PrettyWriter`, differing only in the newline/indent emission.
- crates/libtransmission/src/shim/rapidjson.rs:1647-1708 — the macro regenerates ten methods per writer, and the same method list is restated as the `JsonWriter__WriterT` impls at variant_json.rs:797-815; one shared trait would remove both copies.
- crates/libtransmission/src/shim/rapidjson.rs:1569 — `let _ = is_string;` is a no-op; `is_string` is already used by the `debug_assert!` on the next lines.
- crates/libtransmission/src/shim/rapidjson.rs:1847,1872 — `end_value(true)` return value is discarded and always true; the `true` return on the pretty `EndObject`/`EndArray` is the only effect.

## COMPLEXITY
- crates/libtransmission/src/shim/rapidjson.rs:1300 `digit_gen` — ~14 branches, depth 3 (9-arm kappa match 1313-1350, then the loop/if at 1351-1391).
- crates/libtransmission/src/shim/rapidjson.rs:1427 `prettify` — ~17 branches, depth 3 (if/else-if chain 1434-1495 with nested scan loops at 1444-1453 and 1466-1475).
- crates/libtransmission/src/shim/rapidjson.rs:1614 `write_string` — ~12 branches (9-arm match 1618-1628, if/else and nested `\u` if at 1629-1637).
- crates/libtransmission/src/shim/rapidjson.rs:1789 `pretty_prefix` — ~9 branches, depth 3 (1795-1816).

## REWRITE?
no — grisu2, prettify, and the writers are a bit-exact mirror of rapidjson and the output must match byte-for-byte (tests 2269-2292 and 2080-2232); only the RUSTIFY and DRY cleanups above are worth doing.
