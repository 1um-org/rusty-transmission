# B81 PORT-02f: original C lines for the rapidjson shim (part C lines)

Unit PORT-02f, branch B81-P02fc, file `crates/libtransmission/src/shim/rapidjson.rs` (D-695, D-697: the original C line above each ported Rust line as `//|`). Production tokens unchanged. Comments, blank lines and whole-item moves only.

## What changed
`rapidjson.rs` now has 16 `//@ upstream:` sections, one per rapidjson header the Rust ports from. Every line of each header is either a `//|` line directly above its Rust counterpart or a `//|` block followed by `// [no-equivalent: <reason>]`. Rust with no C counterpart carries `// [gap: Rust-only] <reason>`, or `// [gap: <item> ports <C lines>]` where the Rust ports C lines that stand elsewhere (WriterBase::new, write_indent, the pretty branches of prefix and end, struct DigitGen, push, integral, trim_zeros, struct Number, impl Number, parse_inner, ParseError). C lines whose Rust sits in another section or item are no-equivalent with `Rust in <item> (<section>)` in the reason (no `[ported: ...]` notes remain). line-check accepts the file: 16 sections, rc 0.

Section order = file order. Counts are C lines, recounted by the rule "a C line is mapped only if its next non-blank, non-note line is Rust code or a `[gap: ...]` tag of that Rust"; every other C line is no-equivalent (including those whose Rust is in another item, named in the tag).

| header | mapped | no-equivalent |
|---|---|---|
| rapidjson.h | 1 | 740 |
| error/error.h | 27 | 258 |
| error/en.h | 29 | 147 |
| memorystream.h | 15 | 56 |
| encodings.h | 45 | 671 |
| encodedstream.h | 67 | 232 |
| internal/pow10.h | 27 | 28 |
| internal/strtod.h | 19 | 274 |
| reader.h | 674 | 1572 |
| internal/ieee754.h | 0 | 78 |
| internal/diyfp.h | 163 | 98 |
| internal/dtoa.h | 176 | 73 |
| stream.h | 5 | 218 |
| stringbuffer.h | 4 | 117 |
| writer.h | 314 | 407 |
| prettywriter.h | 27 | 250 |

Notes per header:
- reader.h: mapped at function level; the Rust parser is a restructured recursive parser, the iterative parser, SIMD and NumberStream variants are no-equivalent.
- ieee754.h: class Double is not ported as such; the Rust uses plain float code (`== 0.0`, `is_sign_negative`) and the DP_* constants in the diyfp.h section. All 78 lines are no-equivalent.
- writer.h and prettywriter.h share `WriterBase`, `JsonOut` and `writer_impl!`: the Handler methods of PrettyWriter (prettywriter.h 89-205), PrettyPrefix and WriteIndent (206-259) are no-equivalent tags that name the Rust (`writer_impl!`, `WriterBase::prefix`, `end`, `write_indent`); the pretty branches in `WriterBase::prefix` and `end` and `write_indent` carry `[gap: ...]` tags naming the prettywriter.h lines they port.
- error.h: `ParseResult` (error.h 91-141) is the Rust `ParseError` (code and offset), placed before `impl Reader` in the reader.h section with a gap tag naming error.h 106-141.
- reader.h: C 566-590 (body of Parse) is no-equivalent with `Rust in Reader::parse_inner`; `parse_inner` carries the gap tag; the kParseCommentsFlag lines of SkipWhitespaceAndComments are no-equivalent (skip_ws skips whitespace only).
- **itoa.h is not ported**: `WriterBase::write_int` uses `to_string`. No section for it; the C lines WriteInt, WriteUint, WriteInt64, WriteUint64 are mapped above `write_int`, with a plain note.

## Moved items (whole items, byte-identical, forced by the C order)
Proof below (sorted non-comment lines equal). The list is the script output in `ci-logs/B81-P02fc-codediff-sorted.log` (longest in-order run of item signatures, port vs head). Groups:
- reader.h: `ParseFlags`; `Reader` struct after its impl (C members come last); getters `HasParseError`, `GetParseErrorCode`, `GetErrorOffset`; `consume`, `parse_value`, `parse_literal`.
- memorystream.h, encodedstream.h: `MemoryStream` and `AutoUTFInputStream` structs after their impls.
- encodings.h: `utf8_encode` before `utf8_get_range`; `UTFType` consts.
- pow10.h, strtod.h: `POW10`, `pow10`, `fast_path`, `strtod_normal_precision`.
- diyfp.h: `DiyFp` impl before the consts and the struct; `CACHED_POWERS_F`, `CACHED_POWERS_E`, `DP_*` and `DIY_SIGNIFICAND_SIZE` after the struct.
- dtoa.h: `digit_gen` moved above `struct DigitGen` (the C prologue comes before the two loops). `trim_zeros` (ports dtoa.h 172-175 and 191-194) stays before `prettify` where it was.
- Review round 1 (finding 6): `impl Default for Reader`, `ParseError` and `type Res` are back at their port position (immediately before `impl Reader`), byte-identical, no longer in the move list.
- writer.h: `Writer` struct and its impl, `K_DEFAULT_MAX_DECIMAL_PLACES`, `JsonOut` and `writer_impl!` moved before `Level` and `WriterBase` (C has the public API first); `Level` after them; inside `writer_impl!` the methods `IsComplete`, `GetMaxDecimalPlaces`, `SetMaxDecimalPlaces` first and `Key` after `StartObject`; inside `impl WriterBase`: `scalar`, `write_int`, `write_double`, `write_string`, `start`, `end`, `prefix`, `end_value` in C order, with `new`, `put_all`, `write_indent` kept first; `struct WriterBase` after its impl (C members come last). The invocation `writer_impl!(Writer)` follows the macro definition.

## Proofs (logs under ci-logs/)
1. `B81-P02fc-codediff.log`: `git diff -U0 port -- <file>`, non-comment lines only (blank lines and whitespace-only changes included, no token changes).
2. `B81-P02fc-codediff-sorted.log`: added vs removed non-comment lines sorted and trimmed: equal (True); whole file non-comment lines sorted, port 2149 = head 2149, EQUAL; followed by the moved-item list.
3. `B81-P02fc-linecheck.log`: rc 0, 16 sections, 6812 lines.
4. `B81-P02fc-unsafe.log`: `unsafe` outside comments and strings in the file, before (port) and after (head): production 0 / 0, test 0 / 0 (scripts/count-unsafe.sh itself skips shim/).
5. `B81-P02fc-checks.log`: `cargo clippy -p libtransmission --all-targets -- -D warnings` rc 0, `cargo fmt --all -- --check` rc 0, devcheck rc 0 (container, build dir A).

## Tests before and after
No test added, removed or changed (the comment-and-move change leaves the test module as it was; test mapping of the library tests is the job of the other PORT-02f parts). Counts on port code (detached worktree at 18ad6163, removed afterwards) versus head, `cargo test -p libtransmission --lib <filter> -- --test-threads=4`:

| filter | before | after |
|---|---|---|
| rapidjson (shim tests) | 24 passed, 0 failed | 24 passed, 0 failed |
| tests::json_test | 29 passed, 0 failed | 29 passed, 0 failed |
| tests::variant_test | 46 passed, 0 failed | 46 passed, 0 failed |

Logs: `ci-logs/B81-P02fc-test-before.log`, `ci-logs/B81-P02fc-test-after.log`.

## Changed existing test lines
None.
