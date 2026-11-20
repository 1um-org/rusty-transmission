# worker 81-5 handover (B81-P02fc, rapidjson C lines)

Branch B81-P02fc, worktree target/wt/B81-P02fc. Toolchain (kept, delete at the very end): `target/sched/b81/B81-P02fc/` with
- `orig.rs` = `port` version of shim/rapidjson.rs; ALL line numbers in specs are in orig.rs numbering.
- `gen.py` (Spec helper: S section, C upto, NE upto why, R a-b, pair(c,a,b)= C up to c then Rust a-b, B blank, T/G comments), `spec_a.py` (rapidjson.h, error.h, en.h), `spec_b.py` (memorystream.h, encodings.h, encodedstream.h), `spec_c.py` (internal/pow10.h, internal/strtod.h), `mk.sh` (runs every spec_*.py in sorted name order, appends `RU 1-9999` = emit all still-unused Rust lines, runs build.py -> out.rs), `fin.sh` (mk + install into worktree + `cargo fmt -p libtransmission` + line-check), `dk.sh <cmd>` (docker run with build dir A; take heavyB4/B5 lock first).
- build.py generates every `//|` line from upstream, so C order/coverage is right by construction; it errors on a Rust line used twice.
- To add a header: write `spec_d.py` etc. (they sort after spec_c; section order in file = spec order), run `./fin.sh`. Rust not yet claimed by a spec stays plain after the sections (RU). Do not forget to re-run fmt: it re-indents `//|` lines.

## Done (line-check rc 0, 8 sections, committed)
rapidjson.h (SizeType), error/error.h (ParseErrorCode), error/en.h (GetParseError_En), memorystream.h, encodings.h (UTFType, utf8_encode, utf8_get_range), encodedstream.h (AutoUTFInputStream), internal/pow10.h, internal/strtod.h (FastPath, StrtodNormalPrecision).
Moved whole items (byte-identical, sorted-proof equal): MemoryStream struct after its impl; AutoUTFInputStream struct after its impl; utf8_encode before utf8_get_range... (C order: Encode 102 then GetRange 204); UTFType; ParseFlags now comes later (leftover).

## Left (Rust orig.rs line numbers)
- reader.h: ParseFlags 97-104 (C enum ParseFlag 146), Handler trait 410-452 (BaseReaderHandler 197-218), Reader struct 504-514, Default 516-520, ParseError/Res 522-529, impl Reader 531-1023 (C GenericReader 538-2233: Parse 558, ParseObject 739, ParseArray 807, ParseNull/True/False 855-892, Consume 894, ParseString 958, ParseStringToStream 990, ParseNumber 1467, ParseValue 1751; iterative parser, SIMD, NumberStream variants 1407-1466 = NE), is_digit 1024, Number 1028-1067 (C ParseNumber locals).
- ieee754.h (DP_* consts 1177-1182 plus DiyFp-related), diyfp.h (CACHED_POWERS_F/E 1073-1169, DiyFp 1171-1259, get_cached_power 1260), dtoa.h (grisu_round, count_decimal_digit32, POW10_U64, DigitGen/digit_gen, grisu2, write_exponent, trim_zeros, prettify*, dtoa 1277-1575). Check whether itoa.h is used (Rust writes ints how? see WriterBase 1612).
- stream.h / stringbuffer.h (OutputStream trait 1582, impl for Vec<u8> 1587), writer.h (Level 1595, WriterBase 1604-1757, JsonOut 1761, Writer 1841), prettywriter.h (PrettyWriter 1855-1872). Writer/PrettyWriter share WriterBase: a method of WriterBase may need C lines of both headers: use `// writer.h:N` reference notes there, as A78P did.
- Tests 1878-end stay at the end (plain Rust).

## Gotchas
- rustfmt joins a `//|` comment placed between a match arm without trailing comma (`_ => {}`) and the closing `}` into a trailing comment: put such C lines BEFORE the arm.
- An impl block cannot be split: methods that port another header's code (decode, take_unit in AutoUTFInputStream) stay in the encodedstream.h section; encodings.h marks the C lines `[ported: ...]`.
- Proofs not yet saved for the final state: codediff (ci-logs/B81-P02fc-codediff.log has current partial), sorted proof script is inline python (non-comment lines sorted equal old vs new). Tests: 24 shim (rapidjson filter), json_test 29, variant_test 46 (lib filters), clippy 0, devcheck 0 at this commit.
- Still to write: docs/audit/batches/P02/B81-P02f-clines-note.md (counts from build.py stats: per header [mapped, no-equivalent]); unsafe split before/after (no unsafe in the file expected: grep).
