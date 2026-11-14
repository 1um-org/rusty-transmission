//! `utf8::unchecked::replace_invalid` (utfcpp, `utils.cc:334`), RULEBOOK 5.5.
//!
//! API: `utf8_replace_invalid(sv, replacement) -> Vec<u8>` (`replacement` is the code point
//! appended for each invalid sequence; `0xFFFD` is the C++ default, `REPLACEMENT_MARKER`).
//! The algorithm is a line-by-line port of `replace_invalid` and `internal::validate_next`:
//! each ill-formed sequence (invalid lead byte, truncated, overlong, surrogate or > U+10FFFF
//! code point) yields one replacement, then the following continuation bytes are skipped;
//! a lead byte whose sequence is cut off by the end of input yields one replacement and ends
//! the scan. Valid sequences are copied verbatim.

pub const REPLACEMENT_MARKER: u32 = 0xFFFD;

#[derive(Clone, Copy, PartialEq, Eq)]
enum UtfError {
    Ok,
    NotEnoughRoom,
    InvalidLead,
    IncompleteSequence,
    OverlongSequence,
    InvalidCodePoint,
}

fn is_trail(b: u8) -> bool {
    (b >> 6) == 0x2
}

fn sequence_length(lead: u8) -> usize {
    if lead < 0x80 {
        1
    } else if (lead >> 5) == 0x6 {
        2
    } else if (lead >> 4) == 0xe {
        3
    } else if (lead >> 3) == 0x1e {
        4
    } else {
        0
    }
}

fn is_overlong_sequence(cp: u32, length: usize) -> bool {
    if cp < 0x80 {
        length != 1
    } else if cp < 0x800 {
        length != 2
    } else if cp < 0x10000 {
        length != 3
    } else {
        false
    }
}

/// `validate_next`: on `Ok` returns the index one past the sequence.
fn validate_next(s: &[u8], start: usize) -> (UtfError, usize) {
    let end = s.len();
    if start == end {
        return (UtfError::NotEnoughRoom, start);
    }
    let length = sequence_length(s[start]);
    if length == 0 {
        return (UtfError::InvalidLead, start);
    }
    let mut it = start;
    let mut cp = s[it] as u32;
    // get_sequence_x: advance over the trail bytes
    for n in 1..length {
        it += 1;
        if it == end {
            return (UtfError::NotEnoughRoom, start);
        }
        if !is_trail(s[it]) {
            return (UtfError::IncompleteSequence, start);
        }
        let b = s[it] as u32;
        cp = match (length, n) {
            (2, 1) => ((cp << 6) & 0x7ff) + (b & 0x3f),
            (3, 1) => ((cp << 12) & 0xffff) + ((b << 6) & 0xfff),
            (3, 2) => cp + (b & 0x3f),
            (4, 1) => ((cp << 18) & 0x1fffff) + ((b << 12) & 0x3ffff),
            (4, 2) => cp + ((b << 6) & 0xfff),
            (4, 3) => cp + (b & 0x3f),
            _ => unreachable!(),
        };
    }
    let surrogate = (0xd800..=0xdfff).contains(&cp);
    if cp > 0x10ffff || surrogate {
        return (UtfError::InvalidCodePoint, start);
    }
    if is_overlong_sequence(cp, length) {
        return (UtfError::OverlongSequence, start);
    }
    (UtfError::Ok, it + 1)
}

fn append(out: &mut Vec<u8>, cp: u32) {
    if cp < 0x80 {
        out.push(cp as u8);
    } else if cp < 0x800 {
        out.push(((cp >> 6) | 0xc0) as u8);
        out.push(((cp & 0x3f) | 0x80) as u8);
    } else if cp < 0x10000 {
        out.push(((cp >> 12) | 0xe0) as u8);
        out.push((((cp >> 6) & 0x3f) | 0x80) as u8);
        out.push(((cp & 0x3f) | 0x80) as u8);
    } else {
        out.push(((cp >> 18) | 0xf0) as u8);
        out.push((((cp >> 12) & 0x3f) | 0x80) as u8);
        out.push((((cp >> 6) & 0x3f) | 0x80) as u8);
        out.push(((cp & 0x3f) | 0x80) as u8);
    }
}

/// `utf8::unchecked::replace_invalid(first, last, back_inserter(out), replacement)`.
pub fn utf8_replace_invalid(sv: &[u8], replacement: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(sv.len());
    let end = sv.len();
    let mut start = 0usize;
    while start != end {
        let sequence_start = start;
        let (err, next) = validate_next(sv, start);
        match err {
            UtfError::Ok => {
                start = next;
                out.extend_from_slice(&sv[sequence_start..start]);
            }
            UtfError::NotEnoughRoom => {
                append(&mut out, replacement);
                start = end;
            }
            UtfError::InvalidLead => {
                append(&mut out, replacement);
                start += 1;
            }
            UtfError::IncompleteSequence
            | UtfError::OverlongSequence
            | UtfError::InvalidCodePoint => {
                append(&mut out, replacement);
                start += 1;
                // just one replacement mark for the sequence
                while start != end && is_trail(sv[start]) {
                    start += 1;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(b: &[u8]) -> Vec<u8> {
        utf8_replace_invalid(b, REPLACEMENT_MARKER)
    }

    #[test]
    fn valid_is_unchanged() {
        let s = "plain \u{e9} \u{20ac} \u{1F600} end";
        assert_eq!(r(s.as_bytes()), s.as_bytes());
        assert_eq!(r(b""), b"");
    }

    #[test]
    fn invalid_sequences() {
        let fffd = "\u{fffd}".as_bytes();
        let cat = |parts: &[&[u8]]| parts.concat();
        // invalid lead byte: one replacement per byte
        assert_eq!(r(b"a\xffb"), cat(&[b"a", fffd, b"b"]));
        assert_eq!(r(b"\x80\x80"), cat(&[fffd, fffd]));
        assert_eq!(r(b"\xf8\xf9"), cat(&[fffd, fffd]));
        // truncated in the middle: one replacement, trail bytes skipped
        assert_eq!(r(b"a\xe2\x28z"), cat(&[b"a", fffd, b"(z"]));
        assert_eq!(r(b"\xc3("), cat(&[fffd, b"("]));
        // cut off by the end of input
        assert_eq!(r(b"ab\xe2\x82"), cat(&[b"ab", fffd]));
        assert_eq!(r(b"ab\xf0"), cat(&[b"ab", fffd]));
        // overlong
        assert_eq!(r(b"\xc0\x80x"), cat(&[fffd, b"x"]));
        assert_eq!(r(b"\xe0\x80\x80"), fffd);
        // surrogates and out of range: single mark for whole sequence
        assert_eq!(r(b"\xed\xa0\x80"), fffd);
        assert_eq!(r(b"\xf4\x90\x80\x80"), fffd);
        // custom replacement
        assert_eq!(utf8_replace_invalid(b"a\xffb", '?' as u32), b"a?b");
        assert_eq!(utf8_replace_invalid(b"\xff", 0x20ac), "\u{20ac}".as_bytes());
    }

    #[test]
    fn matches_std_lossy_on_wellformed_prefix_cases() {
        // On inputs where each invalid byte is isolated, std's lossy conversion agrees.
        for b in [&b"x\xffy\xfez"[..], b"\xff", b"abc"] {
            assert_eq!(r(b), String::from_utf8_lossy(b).as_bytes());
        }
    }
}
