// PORT-02g (D-695, D-697): the `replace_invalid` cases of utfcpp's own tests, run on `shim::utf8` as it is.
// Expected values are read from the utfcpp test sources (file:line in each case), not from our output and not from
// the oracle. `validate_next`, `sequence_length`, `is_overlong_sequence` and `decode_sequence` are private to
// `shim::utf8`; the library tests reach them only through `replace_invalid`, as these cases do.
use crate::shim::utf8::{utf8_replace_invalid, REPLACEMENT_MARKER};

// utfcpp/tests/test_checked_api.h:190 and test_unchecked_api.h:188: `char invalid_sequence[] = "a\x80\xe0\xa0\xc0\xaf\xed\xa0\x80z"`
// (sizeof includes the terminating NUL).
const INVALID_SEQUENCE: &[u8] = b"a\x80\xe0\xa0\xc0\xaf\xed\xa0\x80z";

// negative.cpp:10, the 1-based lines of test_data/utf8_invalid.txt that are not valid UTF-8.
const INVALID_LINES: [usize; 68] = [
    75, 76, 83, 84, 85, 93, 102, 103, 105, 106, 107, 108, 109, 110, 114, 115, 116, 117, 124, 125,
    130, 135, 140, 145, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 169, 175, 176, 177, 207,
    208, 209, 210, 211, 220, 221, 222, 223, 224, 232, 233, 234, 235, 236, 247, 248, 249, 250, 251,
    252, 253, 257, 258, 259, 260, 261, 262, 263, 264,
];

/// `utf8::is_valid` on a byte string (core.h:456-472): strict UTF-8, which is what `std::str::from_utf8` checks.
fn is_valid(b: &[u8]) -> bool {
    std::str::from_utf8(b).is_ok()
}

// test_checked_api.h:188-198 `CheckedAPITests.test_replace_invalid`.
#[test]
fn checked_api_test_replace_invalid() {
    let mut input = INVALID_SEQUENCE.to_vec();
    input.push(0); // sizeof(invalid_sequence) (test_checked_api.h:192)
    let result = utf8_replace_invalid(&input, '?' as u32);
    assert!(is_valid(&result)); // :194 EXPECT_TRUE(bvalid)
    let fixed: &[u8] = b"a????z\0"; // :195 `"a????z"`, sizeof includes the NUL
    assert_eq!(fixed.len(), result.len()); // :196
    assert_eq!(result, fixed); // :197
}

// test_unchecked_api.h:186-196 `UnCheckedAPITests.test_replace_invalid` (same input and expectation, unchecked:: path).
#[test]
fn unchecked_api_test_replace_invalid() {
    let mut input = INVALID_SEQUENCE.to_vec();
    input.push(0); // test_unchecked_api.h:190 sizeof
    let result = utf8_replace_invalid(&input, '?' as u32);
    assert!(is_valid(&result)); // :192
    let fixed: &[u8] = b"a????z\0"; // :193
    assert_eq!(fixed.len(), result.len()); // :194
    assert_eq!(result, fixed); // :195
}

// test_cpp11.cpp:103-111, test_cpp17.cpp:59-67, test_cpp20.cpp:59-67: the std::string / string_view / u8string
// overloads, no NUL in the input.
#[test]
fn cpp11_17_20_api_test_replace_invalid() {
    let result = utf8_replace_invalid(INVALID_SEQUENCE, '?' as u32);
    assert!(is_valid(&result)); // test_cpp11.cpp:108
    assert_eq!(result, b"a????z"); // test_cpp11.cpp:109-110 (`"a????z"`)
}

// The default replacement of the two-argument overloads, unchecked.h:85 `utf8::internal::mask16(0xfffd)`:
// each invalid run of the same input becomes U+FFFD (EF BF BD).
#[test]
fn default_replacement_marker_is_fffd() {
    assert_eq!(REPLACEMENT_MARKER, 0xfffd); // unchecked.h:85
    let result = utf8_replace_invalid(INVALID_SEQUENCE, REPLACEMENT_MARKER);
    let fffd = "\u{fffd}";
    assert_eq!(result, format!("a{fffd}{fffd}{fffd}{fffd}z").as_bytes());
}

// negative.cpp:17-58 over test_data/utf8_invalid.txt (a copy, byte for byte, in tests/fixtures/utfcpp_utf8_invalid.txt).
// The C program reads the file line by line (:32-36), counts lines from 1 (:37), takes `expected_valid` from
// INVALID_LINES (:38), and requires: a line that is_valid iff expected_valid (:40-44, :54-57), and the result of
// replace_invalid of an invalid line is valid (:47-52). Our shim has no is_valid: a line is valid exactly when
// `replace_invalid` returns it unchanged (a changed output means a sequence was replaced), and the output of every
// line is checked with the strict validator.
#[test]
fn negative_test_data_lines() {
    let data: &[u8] = include_bytes!("fixtures/utfcpp_utf8_invalid.txt");
    // C loop: split on '\n'; the last piece (after the final '\n') is read as one more, empty line (:32, :37).
    let mut pieces: Vec<&[u8]> = data.split(|&b| b == b'\n').collect();
    assert_eq!(pieces.len(), 268); // 267 lines, wc -l of the file, plus the empty piece after the last '\n'
    let mut line_count = 0usize;
    let mut invalid_seen = 0usize;
    for line in pieces.drain(..) {
        line_count += 1; // :37
        let expected_valid = !INVALID_LINES.contains(&line_count); // :38
        let fixed = utf8_replace_invalid(line, REPLACEMENT_MARKER); // :48
        assert!(
            is_valid(&fixed),
            "replace_invalid result invalid at line {line_count}"
        ); // :49-52
        let unchanged = fixed == line;
        assert_eq!(unchanged, expected_valid, "line {line_count}"); // :40-44, :54-57
        if !expected_valid {
            invalid_seen += 1;
        }
    }
    assert_eq!(invalid_seen, INVALID_LINES.len());
}

// internal::append (core.h:454, ported as `append` in shim/utf8.rs) is private; it is reached through the replacement
// argument of `replace_invalid`: a single invalid byte (0xff) is replaced by the UTF-8 encoding of `cp`.
fn encode_via_replacement(cp: u32) -> Vec<u8> {
    utf8_replace_invalid(b"\xff", cp)
}

// test_checked_api.h:12-48 CheckedAPITests.test_append, test_unchecked_api.h:11-41 UnCheckedAPITests.test_append,
// test_cpp11.cpp:9-38 CPP11APITests.test_append (UTF-8 cases; the append16 / append32 cases are UTF-16 and not ported).
#[test]
fn append_api_tests_utf8_cases() {
    assert_eq!(encode_via_replacement(0x0448), [0xd1, 0x88]); // test_checked_api.h:15-21, unchecked :14-20, cpp11 :12-14
    assert_eq!(encode_via_replacement(0x65e5), [0xe6, 0x97, 0xa5]); // checked :23-28, unchecked :22-27, cpp11 :17-20
    assert_eq!(encode_via_replacement(0x3044), [0xe3, 0x81, 0x84]); // checked :30-35, unchecked :29-34, cpp11 :23-26
    assert_eq!(encode_via_replacement(0x10346), [0xf0, 0x90, 0x8d, 0x86]); // checked :37-42, unchecked :36-41, cpp11 :29-33
    assert_eq!(encode_via_replacement('a' as u32), *b"a"); // test_checked_api.h:44-47 (`append('a', c)`)
}

// The "unchanged <=> valid" idiom of `negative_test_data_lines`: `replace_invalid` returns the input unchanged exactly
// when it is valid. Index of the first changed byte = the first invalid position (`find_invalid`).
fn first_invalid(b: &[u8]) -> Option<usize> {
    let fixed = utf8_replace_invalid(b, '?' as u32);
    if fixed == b {
        None
    } else {
        fixed.iter().zip(b.iter()).position(|(x, y)| x != y)
    }
}

// test_checked_api.h:200-206 test_find_invalid, test_cpp11.cpp:86-91, test_cpp17.cpp:42-47, test_cpp20.cpp:42-47:
// "\xe6\x97\xa5\xd1\x88\xfa": first invalid at offset 5 (`EXPECT_EQ (invalid, utf_invalid + 5)` / `EXPECT_EQ (invalid, 5)`).
#[test]
fn find_invalid_api_tests() {
    let utf_invalid: &[u8] = b"\xe6\x97\xa5\xd1\x88\xfa";
    assert_eq!(first_invalid(utf_invalid), Some(5));
    // the first 5 bytes are kept, then one replacement for the invalid lead 0xfa
    assert_eq!(
        utf8_replace_invalid(utf_invalid, '?' as u32),
        b"\xe6\x97\xa5\xd1\x88?"
    );
}

// test_checked_api.h:208-221 test_is_valid, test_cpp11.cpp:93-101, test_cpp17.cpp:49-57, test_cpp20.cpp:49-57.
#[test]
fn is_valid_api_tests() {
    let utf_invalid: &[u8] = b"\xe6\x97\xa5\xd1\x88\xfa";
    assert_ne!(utf8_replace_invalid(utf_invalid, '?' as u32), utf_invalid); // EXPECT_FALSE (bvalid)
                                                                            // (the C++ name is misleading: the string holds a 4-byte sequence, valid)
    let utf8_with_surrogates: &[u8] = b"\xe6\x97\xa5\xd1\x88\xf0\x9d\x84\x9e";
    assert_eq!(
        utf8_replace_invalid(utf8_with_surrogates, '?' as u32),
        utf8_with_surrogates
    ); // EXPECT_TRUE (bvalid)
    assert_eq!(first_invalid(utf8_with_surrogates), None);
}
