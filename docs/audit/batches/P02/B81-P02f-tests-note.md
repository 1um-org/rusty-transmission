# B81 PORT-02f rapidjson: library tests (worker 81-6, branch B81-P02ft)

What changed: tests only, no production line. Eight new files `crates/libtransmission/src/tests/p02f_rapidjson_<cpp file>.rs` (one per C++ test file that has applicable cases) and eight `pub mod` lines in `tests/mod.rs` (rustfmt sorted them into the alphabetical block; no existing line changed). Expected values come from the C++ test sources (each assertion carries its `cpp:N` line; the double and number-error tables of readertest are extracted mechanically from the C++ rows). The shim is tested as it is; no migrated test fails.

Translation rules used (also in each file header):
- The shim reads through `AutoUTFInputStream`, whose cursor is one unit ahead (variant_json.003). The C++ tests use `StringStream`; an error offset `off` from the C++ is compared as `min(off + 1, len)`. The `streamPos` (`s.Tell()`) checks use the same mapping: `is.Tell() == min(streamPos + 1, len)`, asserted in every error case that has one (TEST_NUMBER_ERROR, TEST_STRING_ERROR incl. the 3.2/3.6 loops, TEST_ARRAY_ERROR, TEST_ERROR).
- Handlers with `Default() { ADD_FAILURE(); }` become an event recorder; the test asserts the exact event list.
- `Reader::Parse(s, writer)` uses a test-side forwarding handler (`ToWriter`); `Writer` is not a `Handler`.
- RAPIDJSON_ASSERT throwing `AssertException` is the shim's `debug_assert!`: those cases are `#[cfg(debug_assertions)]` and expect a panic.
- Only `ParseFlags::Default` and `StopWhenDone` exist; `kParseFullPrecisionFlag` round trips run with Default; the shim reader always validates strings, so `kParseValidateEncodingFlag` cases run with Default.
- `internal::dtoa/itoa` are private or absent: dtoa cases go through `Writer::Double` (+ `SetMaxDecimalPlaces`), itoa cases compare `Writer::Uint/Int/Uint64/Int64` with the C++ naive reference.
- jsonchecker and encodings files are read at test time from `upstream/third-party/rapidjson/bin/{jsonchecker,encodings}` relative to the workspace root (`CARGO_MANIFEST_DIR/../../upstream/...`); they need the mounted `upstream/` (a missing file fails the test).
- Not applicable at all (API not ported, not listed per case): documenttest, valuetest, pointertest, schematest, regextest, uritest, encodingstest, allocatorstest, clzlltest, cursorstreamwrappertest, filestreamtest, fwdtest, istreamwrapper/ostreamwrappertest, namespacetest, platformtest, simdtest (DOM, Value, schema, pointer, other encodings, other streams).

## Mapping table (C++ test -> Rust test, or reason)

| C++ test | Rust test | Note |
|---|---|---|
| readertest.cpp:52 Reader.ParseTrue | `p02f_rapidjson_readertest::Reader_ParseTrue` | full |
| readertest.cpp:60 Reader.ParseFalse | `p02f_rapidjson_readertest::Reader_ParseFalse` | full |
| readertest.cpp:113 Reader.ParseNumber_Integer | `p02f_rapidjson_readertest::Reader_ParseNumber_Integer` | full |
| readertest.cpp:588 Reader.ParseNumber_NormalPrecisionDouble | `p02f_rapidjson_readertest::Reader_ParseNumber_NormalPrecisionDouble` | all rows of TestParseDouble<false> (77 literal rows + 1e308 + random exponents + Issue #340); the `if (fullPrecision)` rows are full-precision only |
| readertest.cpp:592 Reader.ParseNumber_FullPrecisionDouble | not migrated | kParseFullPrecisionFlag not ported (StrtodFullPrecision) |
| readertest.cpp:596 Reader.ParseNumber_NormalPrecisionError | `p02f_rapidjson_readertest::Reader_ParseNumber_NormalPrecisionError` | 1000000 random doubles; C++ asserts a successful parse and step_ == 1 (and prints the ULP stats), the Rust checks both the success and the single Double event |
| readertest.cpp:748 Reader.ParseNumberError_NormalPrecisionDouble | `p02f_rapidjson_readertest::Reader_ParseNumberError_NormalPrecisionDouble` | all default rows; the `if (fullPrecision)` rows (cpp:701-737) are full-precision only; streamPos checked (is.Tell()) |
| readertest.cpp:752 Reader.ParseNumberError_FullPrecisionDouble | not migrated | kParseFullPrecisionFlag not ported |
| readertest.cpp:783 Reader.ParseString | `p02f_rapidjson_readertest::Reader_ParseString` | UTF8 rows without insitu; UTF16/UTF32 rows and the insitu half left out |
| readertest.cpp:868 Reader.ParseString_Transcoding | not migrated | UTF8 to UTF16 transcoding reader not ported |
| readertest.cpp:879 Reader.ParseString_TranscodingWithValidation | not migrated | UTF8 to UTF16 transcoding reader not ported |
| readertest.cpp:890 Reader.ParseString_NonDestructive | `p02f_rapidjson_readertest::Reader_ParseString_NonDestructive` | full |
| readertest.cpp:908 Reader.ParseString_Error | `p02f_rapidjson_readertest::Reader_ParseString_Error` | UTF8 rows, UTF-16/32 malformed rows through AutoUTF detection; ASCII rows left out; streamPos checked; run with default flags (shim always validates) |
| readertest.cpp:1064 Reader.ParseEmptyArray | `p02f_rapidjson_readertest::Reader_ParseEmptyArray` | insitu stream replaced by memory stream |
| readertest.cpp:1074 Reader.ParseArray | `p02f_rapidjson_readertest::Reader_ParseArray` | insitu stream replaced by memory stream |
| readertest.cpp:1084 Reader.ParseArray_Error | `p02f_rapidjson_readertest::Reader_ParseArray_Error` | full |
| readertest.cpp:1155 Reader.ParseObject | `p02f_rapidjson_readertest::Reader_ParseObject` | "Normal" half; insitu half left out |
| readertest.cpp:1189 Reader.Parse_EmptyObject | `p02f_rapidjson_readertest::Reader_Parse_EmptyObject` | full |
| readertest.cpp:1222 Reader.Parse_MultipleRoot | `p02f_rapidjson_readertest::Reader_Parse_MultipleRoot` | full |
| readertest.cpp:1226 Reader.ParseIterative_MultipleRoot | not migrated | kParseIterativeFlag not ported |
| readertest.cpp:1245 Reader.ParseInsitu_MultipleRoot | not migrated | kParseInsituFlag not ported |
| readertest.cpp:1249 Reader.ParseInsituIterative_MultipleRoot | not migrated | kParseInsituFlag / kParseIterativeFlag not ported |
| readertest.cpp:1267 Reader.ParseDocument_Error | `p02f_rapidjson_readertest::Reader_ParseDocument_Error` | full |
| readertest.cpp:1280 Reader.ParseValue_Error | `p02f_rapidjson_readertest::Reader_ParseValue_Error` | full |
| readertest.cpp:1289 Reader.ParseObject_Error | `p02f_rapidjson_readertest::Reader_ParseObject_Error` | full |
| readertest.cpp:1324 Reader.SkipWhitespace | not migrated | SkipWhitespace is private to the shim (no public API); whitespace skipping is exercised by every parse test |
| readertest.cpp:1373 Reader.CustomStringStream | not migrated | custom stream class not ported (the shim reads only AutoUTFInputStream over MemoryStream) |
| readertest.cpp:1444 Reader.Parse_IStreamWrapper_StringStream | not migrated | IStreamWrapper (std::istream) not ported |
| readertest.cpp:1471 Reader.IterativeParsing_ErrorHandling | not migrated | kParseIterativeFlag not ported |
| readertest.cpp:1569 Reader.IterativeParsing_General | not migrated | kParseIterativeFlag not ported |
| readertest.cpp:1606 Reader.IterativeParsing_Count | not migrated | kParseIterativeFlag not ported |
| readertest.cpp:1641 Reader.IterativePullParsing_General | not migrated | iterative pull parser not ported |
| readertest.cpp:1703 Reader.IterativeParsing_ShortCircuit | not migrated | kParseIterativeFlag not ported |
| readertest.cpp:1754 Reader.BaseReaderHandler_Default | `p02f_rapidjson_readertest::Reader_BaseReaderHandler_Default` | full |
| readertest.cpp:1788 Reader.ParseTerminationByHandler | `p02f_rapidjson_readertest::Reader_ParseTerminationByHandler` | full |
| readertest.cpp:1808 Reader.ParseComments | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1826 Reader.ParseEmptyInlineComment | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1836 Reader.ParseEmptyOnelineComment | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1846 Reader.ParseMultipleCommentsInARow | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1859 Reader.InlineCommentsAreDisabledByDefault | `p02f_rapidjson_readertest::Reader_InlineCommentsAreDisabledByDefault` | full |
| readertest.cpp:1882 Reader.OnelineCommentsAreDisabledByDefault | `p02f_rapidjson_readertest::Reader_OnelineCommentsAreDisabledByDefault` | full |
| readertest.cpp:1891 Reader.EofAfterOneLineComment | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1901 Reader.IncompleteMultilineComment | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1911 Reader.IncompleteMultilineComment2 | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1921 Reader.UnrecognizedComment | not migrated | kParseCommentsFlag not ported |
| readertest.cpp:1961 Reader.NumbersAsStrings | not migrated | kParseNumbersAsStringsFlag (RawNumber) not ported |
| readertest.cpp:2073 Reader.NumbersAsStringsWChar_t | not migrated | kParseNumbersAsStringsFlag and wchar_t reader not ported |
| readertest.cpp:2195 Reader.TrailingCommas | not migrated | kParseTrailingCommasFlag not ported |
| readertest.cpp:2199 Reader.TrailingCommasIterative | not migrated | kParseTrailingCommasFlag / kParseIterativeFlag not ported |
| readertest.cpp:2228 Reader.MultipleTrailingCommaErrors | not migrated | kParseTrailingCommasFlag not ported |
| readertest.cpp:2232 Reader.MultipleTrailingCommaErrorsIterative | not migrated | kParseTrailingCommasFlag / kParseIterativeFlag not ported |
| readertest.cpp:2260 Reader.EmptyExceptForCommaErrors | not migrated | kParseTrailingCommasFlag not ported |
| readertest.cpp:2264 Reader.EmptyExceptForCommaErrorsIterative | not migrated | kParseTrailingCommasFlag / kParseIterativeFlag not ported |
| readertest.cpp:2290 Reader.TrailingCommaHandlerTermination | not migrated | kParseTrailingCommasFlag not ported |
| readertest.cpp:2294 Reader.TrailingCommaHandlerTerminationIterative | not migrated | kParseTrailingCommasFlag / kParseIterativeFlag not ported |
| readertest.cpp:2298 Reader.ParseNanAndInfinity | not migrated | kParseNanAndInfFlag not ported |
| readertest.cpp:2368 Reader.EscapedApostrophe | `p02f_rapidjson_readertest::Reader_EscapedApostrophe` | default-flags half only; kParseEscapedApostropheFlag half left out |
| writertest.cpp:30 Writer.Compact | `p02f_rapidjson_writertest::Writer_Compact` | full |
| writertest.cpp:54 Writer.Root | `p02f_rapidjson_writertest::Writer_Root` | round trip: default parse flags instead of kParseFullPrecisionFlag |
| writertest.cpp:64 Writer.Int | `p02f_rapidjson_writertest::Writer_Int` | same |
| writertest.cpp:70 Writer.UInt | `p02f_rapidjson_writertest::Writer_UInt` | same |
| writertest.cpp:78 Writer.Int64 | `p02f_rapidjson_writertest::Writer_Int64` | same |
| writertest.cpp:83 Writer.Uint64 | `p02f_rapidjson_writertest::Writer_Uint64` | same |
| writertest.cpp:88 Writer.String | `p02f_rapidjson_writertest::Writer_String` | std::string block left out |
| writertest.cpp:103 Writer.Issue_889 | `p02f_rapidjson_writertest::Writer_Issue_889` | full |
| writertest.cpp:116 Writer.ScanWriteUnescapedString | `p02f_rapidjson_writertest::Writer_ScanWriteUnescapedString` | alignment loop becomes 32 repeats |
| writertest.cpp:129 Writer.Double | `p02f_rapidjson_writertest::Writer_Double` | default parse flags |
| writertest.cpp:160 Writer.Transcode | `p02f_rapidjson_writertest::Writer_Transcode` | partial: first call TestTranscode<UTF8<> >(json) (cpp:164) only; the ASCII/UTF16/UTF32 calls (cpp:167-173) and the AutoUTFOutputStream loop (cpp:175-196) need output encodings the shim lacks |
| writertest.cpp:221 Writer.OStreamWrapper | `p02f_rapidjson_writertest::Writer_OStreamWrapper` | full; OStreamWrapper is a test struct on the shim's `OutputStream` trait, Vec<u8> stands in for std::stringstream |
| writertest.cpp:236 Writer.AssertRootMayBeAnyValue | `p02f_rapidjson_writertest::Writer_AssertRootMayBeAnyValue` | full |
| writertest.cpp:255 Writer.AssertIncorrectObjectLevel | `p02f_rapidjson_writertest::Writer_AssertIncorrectObjectLevel` | debug_assert as AssertException (cfg debug_assertions) |
| writertest.cpp:263 Writer.AssertIncorrectArrayLevel | `p02f_rapidjson_writertest::Writer_AssertIncorrectArrayLevel` | same |
| writertest.cpp:271 Writer.AssertIncorrectEndObject | `p02f_rapidjson_writertest::Writer_AssertIncorrectEndObject` | same |
| writertest.cpp:278 Writer.AssertIncorrectEndArray | `p02f_rapidjson_writertest::Writer_AssertIncorrectEndArray` | same |
| writertest.cpp:285 Writer.AssertObjectKeyNotString | `p02f_rapidjson_writertest::Writer_AssertObjectKeyNotString` | same |
| writertest.cpp:306 Writer.AssertMultipleRoot | `p02f_rapidjson_writertest::Writer_AssertMultipleRoot` | same; Reset replaced by fresh writers |
| writertest.cpp:328 Writer.RootObjectIsComplete | `p02f_rapidjson_writertest::Writer_RootObjectIsComplete` | full |
| writertest.cpp:342 Writer.RootArrayIsComplete | `p02f_rapidjson_writertest::Writer_RootArrayIsComplete` | full |
| writertest.cpp:356 Writer.RootValueIsComplete | `p02f_rapidjson_writertest::Writer_RootValueIsComplete` | full |
| writertest.cpp:377 Writer.InvalidEncoding | not migrated | other encodings / encoding validation on output not ported |
| writertest.cpp:406 Writer.ValidateEncoding | not migrated | kWriteValidateEncodingFlag not ported |
| writertest.cpp:433 Writer.InvalidEventSequence | `p02f_rapidjson_writertest::Writer_InvalidEventSequence` | debug_assert as AssertException |
| writertest.cpp:484 Writer.NaN | `p02f_rapidjson_writertest::Writer_NaN` | default-flags part only |
| writertest.cpp:503 Writer.NaNToNull | not migrated | kWriteNanAndInfNullFlag not ported |
| writertest.cpp:515 Writer.Inf | `p02f_rapidjson_writertest::Writer_Inf` | default-flags part only |
| writertest.cpp:539 Writer.InfToNull | not migrated | kWriteNanAndInfNullFlag not ported |
| writertest.cpp:557 Writer.RawValue | not migrated | Writer::RawValue not ported |
| writertest.cpp:571 Write.RawValue_Issue1152 | not migrated | Writer::RawValue not ported |
| writertest.cpp:617 Writer.MoveCtor | not migrated | C++ move constructor (no Rust counterpart) |
| prettywritertest.cpp:60 PrettyWriter.Basic | `p02f_rapidjson_prettywritertest::PrettyWriter_Basic` | full |
| prettywritertest.cpp:69 PrettyWriter.FormatOptions | not migrated | SetFormatOptions(kFormatSingleLineArray) not ported |
| prettywritertest.cpp:79 PrettyWriter.SetIndent | `p02f_rapidjson_prettywritertest::PrettyWriter_SetIndent` | full |
| prettywritertest.cpp:106 PrettyWriter.String | `p02f_rapidjson_prettywritertest::PrettyWriter_String` | full |
| prettywritertest.cpp:116 PrettyWriter.String_STDSTRING | not migrated | std::string overload (C++ only) |
| prettywritertest.cpp:151 PrettyWriter.OStreamWrapper | `p02f_rapidjson_prettywritertest::PrettyWriter_OStreamWrapper` | full; same test struct as in writertest |
| prettywritertest.cpp:167 PrettyWriter.FileWriteStream | not migrated | FileWriteStream not ported |
| prettywritertest.cpp:192 PrettyWriter.RawValue | not migrated | PrettyWriter::RawValue not ported |
| prettywritertest.cpp:211 PrettyWriter.InvalidEventSequence | `p02f_rapidjson_prettywritertest::PrettyWriter_InvalidEventSequence` | debug_assert as AssertException |
| prettywritertest.cpp:262 PrettyWriter.NaN | `p02f_rapidjson_prettywritertest::PrettyWriter_NaN` | default-flags part only |
| prettywritertest.cpp:281 PrettyWriter.Inf | `p02f_rapidjson_prettywritertest::PrettyWriter_Inf` | default-flags part only |
| prettywritertest.cpp:305 PrettyWriter.Issue_889 | `p02f_rapidjson_prettywritertest::PrettyWriter_Issue_889` | full |
| prettywritertest.cpp:329 PrettyWriter.MoveCtor | not migrated | C++ move constructor (no Rust counterpart) |
| prettywritertest.cpp:342 PrettyWriter.Issue_1336 | `p02f_rapidjson_prettywritertest::PrettyWriter_Issue_1336` | full |
| dtoatest.cpp:25 dtoa.normal | `p02f_rapidjson_dtoatest::dtoa_normal` | full |
| dtoatest.cpp:54 dtoa.maxDecimalPlaces | `p02f_rapidjson_dtoatest::dtoa_maxDecimalPlaces` | full |
| itoatest.cpp:142 itoa.u32toa | `p02f_rapidjson_itoatest::itoa_u32toa` | through Writer::Uint (u32toa not ported) |
| itoatest.cpp:146 itoa.i32toa | `p02f_rapidjson_itoatest::itoa_i32toa` | through Writer::Int |
| itoatest.cpp:150 itoa.u64toa | `p02f_rapidjson_itoatest::itoa_u64toa` | through Writer::Uint64 |
| itoatest.cpp:154 itoa.i64toa | `p02f_rapidjson_itoatest::itoa_i64toa` | through Writer::Int64 |
| strtodtest.cpp:28 Strtod.CheckApproximationCase | not migrated | internal BigInteger and strtod approximation (full-precision path) not ported |
| encodedstreamtest.cpp:254 EncodedStreamTest.EncodedInputStream | not migrated | EncodedInputStream not ported |
| encodedstreamtest.cpp:267 EncodedStreamTest.AutoUTFInputStream | `p02f_rapidjson_encodedstreamtest::EncodedStreamTest_AutoUTFInputStream` | MemoryStream half; units decoded in the test; user-defined-type ctor and FileReadStream left out |
| encodedstreamtest.cpp:289 EncodedStreamTest.EncodedOutputStream | not migrated | EncodedOutputStream not ported |
| encodedstreamtest.cpp:302 EncodedStreamTest.AutoUTFOutputStream | not migrated | AutoUTFOutputStream not ported |
| jsoncheckertest.cpp:69 JsonChecker.Reader | `p02f_rapidjson_jsoncheckertest::JsonChecker_Reader` | stack-based parse only; iterative and pull-parse loops left out |
| stringbuffertest.cpp:26 StringBuffer.InitialSize | `p02f_rapidjson_stringbuffertest::StringBuffer_InitialSize` | exercises only `Vec::new` (len and contents of an empty Vec<u8>) |
| stringbuffertest.cpp:33 StringBuffer.Put | `p02f_rapidjson_stringbuffertest::StringBuffer_Put` | on Vec<u8> |
| stringbuffertest.cpp:42 StringBuffer.PutN_Issue672 | not migrated | GenericStringBuffer with MemoryPoolAllocator / PutN not ported |
| stringbuffertest.cpp:51 StringBuffer.Clear | not migrated | GenericStringBuffer::Clear not ported |
| stringbuffertest.cpp:63 StringBuffer.Push | not migrated | GenericStringBuffer::Push not ported |
| stringbuffertest.cpp:75 StringBuffer.Pop | not migrated | GenericStringBuffer::Pop not ported |
| stringbuffertest.cpp:89 StringBuffer.GetLength_Issue744 | not migrated | GenericStringBuffer::GetLength not ported |
| stringbuffertest.cpp:104 StringBuffer.Traits | not migrated | StreamTraits / PutN specialisation not ported |
| stringbuffertest.cpp:141 StringBuffer.MoveConstructor | not migrated | C++ move constructor |
| stringbuffertest.cpp:169 StringBuffer.MoveAssignment | not migrated | C++ move assignment |
| bigintegertest.cpp:28 BigInteger.Constructor | not migrated | internal BigInteger not ported (only used by the full-precision strtod) |
| bigintegertest.cpp:44 BigInteger.AddUint64 | not migrated | internal BigInteger not ported |
| bigintegertest.cpp:63 BigInteger.MultiplyUint64 | not migrated | internal BigInteger not ported |
| bigintegertest.cpp:85 BigInteger.MultiplyUint32 | not migrated | internal BigInteger not ported |
| bigintegertest.cpp:107 BigInteger.LeftShift | not migrated | internal BigInteger not ported |
| bigintegertest.cpp:130 BigInteger.Compare | not migrated | internal BigInteger not ported |
| strfunctest.cpp:21 StrFunc.CountStringCodePoint | not migrated | internal::CountStringCodePoint not ported (used by Document/Value only) |

Counts: 132 gtest cases in the 11 named C++ files; 67 migrated (one Rust `#[test]` each), 65 not applicable with a reason. Partial cases keep the applicable assertions; what was left out is in the Note column and in the test's comment.

## Tests before/after (container, `cargo test -p libtransmission --lib`)
- Before (base 18ad6163): 1318 tests in the lib; `shim::rapidjson` 18 passed (the file has 18 `#[test]`, the brief said 17; unchanged), `tests::json_test` 29, `tests::variant_test` 46.
- After: 1382 tests (+64, all `tests::p02f_rapidjson_*`), same 18 / 29 / 46 passed, 0 failed, 0 ignored. Logs: ci-logs/B81-P02ft-test-counts.log (per-filter counts: 64 / 18 / 29 / 46), ci-logs/B81-P02ft-test-p02f.log (one run of the four filters, 156 passed, 0 failed: one test matches two filters).
- Changed lines of existing tests: none (only `tests/mod.rs` gained the `pub mod` lines).
- `cargo clippy -p libtransmission --all-targets -- -D warnings` rc 0; `cargo fmt --all -- --check` rc 0; devcheck rc 0 (ci-logs/B81-P02ft-*.log).
- Unsafe (test files, D-685): 0 `unsafe` in the new files; production 0 change; count before/after of the repo unchanged.
- Review FIX round 1 (81-R6): +3 tests (Writer_Transcode partial, Writer_OStreamWrapper, PrettyWriter_OStreamWrapper), so 1385 tests in the lib and 67 `tests::p02f_rapidjson_*`; shim::rapidjson 18, json_test 29, variant_test 46, all passed. streamPos (`is.Tell()`) now asserted in every case that has it; citations fixed in jsoncheckertest and Reader_EscapedApostrophe (cpp:2378/2379). Logs: ci-logs/B81-P02ft-r1-*.log (clippy, fmt, devcheck rc 0). Changed existing test lines: the `check_error` helper gained the Tell check and `parse_with`/`Outcome` gained `pos`; `NUMBER_ERROR_ROWS` rows gained a streamPos column; the 3.2/3.6 loop calls pass the C++ streamPos; no assertion removed.
