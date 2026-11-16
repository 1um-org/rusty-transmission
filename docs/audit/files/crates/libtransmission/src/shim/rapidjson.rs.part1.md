# crates/libtransmission/src/shim/rapidjson.rs lines 1-1145
lines: 1145 | unsafe: 0

## BUG?
- crates/libtransmission/src/shim/rapidjson.rs:615,659,706 — parser recurses (parse_value/parse_object/parse_array) with no depth cap of its own, and the default `Handler::StartObject`/`StartArray` (lines 467-468, 476-477) return true, so a handler that does not override them can overflow the stack on deeply nested input.
## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/shim/rapidjson.rs:527,593-598 — `type Res = Result<(), ()>` discards the error; the real error lives in side fields `self.code`/`self.offset`, so a `Result<(), ParseError { code, offset }>` would carry it directly.
- crates/libtransmission/src/shim/rapidjson.rs:517,532,538,558 — `kParseErrorNone` is used as a "no error" sentinel; `Option<ParseErrorCode>` would replace it and the `HasParseError` flag check.
- crates/libtransmission/src/shim/rapidjson.rs:442-482 — `Handler` callbacks return `bool` to signal abort (e.g. 665-667, 696-697, 726-728); a `ControlFlow` or `Result` would make the abort path typed.
- crates/libtransmission/src/shim/rapidjson.rs:100-105 — `ParseFlags(u32)` with two associated consts is a C-style bitmask; an enum or `bitflags` type would replace the raw bit tests at 555 and 584.
- crates/libtransmission/src/shim/rapidjson.rs:246-270 — endian-specific code units are assembled by hand with shifts and index loops (`for i in 0..4`); reading into `[u8; 2]`/`[u8; 4]` and calling `from_le_bytes`/`from_be_bytes` would remove the loops.
- crates/libtransmission/src/shim/rapidjson.rs:969-972 — empty `if` arm used only for side effects of `consume`; a plain `if !consume('+') { exp_minus = consume('-') }` form is clearer.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/rapidjson.rs:564-571 — `Parse` alias has no caller anywhere in the repo (only `parse` is used); dead, can be removed with the dead-code unit.
- crates/libtransmission/src/shim/rapidjson.rs:182-184 — `AutoUTFInputStream::GetType` has no caller anywhere in the repo; dead.
- crates/libtransmission/src/shim/rapidjson.rs:185-187 — `AutoUTFInputStream::HasBOM` has no caller anywhere in the repo; dead.
- crates/libtransmission/src/shim/rapidjson.rs:543-545 — TEST-ONLY: `Reader::GetErrorOffset` is called only from the in-file test at line 1954.
- crates/libtransmission/src/shim/rapidjson.rs:664-674,707-717 — `parse_object` and `parse_array` repeat the same empty-container check and end-handler pattern; a shared helper would remove the duplication.
- crates/libtransmission/src/shim/rapidjson.rs:247-270 — UTF-16LE/BE and UTF-32LE/BE arms of `take_unit` are the same shape with a different shift; one generic byte-assembly helper would replace the four arms.
- crates/libtransmission/src/shim/rapidjson.rs:484-492 — `pow10` builds its table at runtime by formatting and re-parsing `"1e{i}"` through a `OnceLock`; a 309-entry const table would drop the lazy init and the string round-trip.

## COMPLEXITY
- parse_number, crates/libtransmission/src/shim/rapidjson.rs:844-1027 — about 50 decision points (digit loops, overflow guards, fraction and exponent branches), nesting up to 4 levels (while/if/if at 866, 892-899, 907-913).
- parse_string, crates/libtransmission/src/shim/rapidjson.rs:760-842 — about 15 decision points, nesting up to 5 levels in the surrogate-pair handling (lines 788-811).
- parse_object, crates/libtransmission/src/shim/rapidjson.rs:659-704 — about 8 decision points; acceptable.

## REWRITE?
no — this is a deliberate byte-exact port of RapidJSON (error codes, offsets, number classification depend on its exact control flow); the RUSTIFY items are local signature changes, not a reason to restructure the parser.
