//! `fast_float::from_chars` for `double` (RULEBOOK 5.5), as used by `tr_num_parse`
//! (`utils.cc:921`).
//!
//! API: `from_chars_f64(input)` takes the byte range `[begin, end)` as a slice and returns
//! a `FromCharsResult { ptr, ec, value }`: `ptr` is the OFFSET into `input` of the first
//! unparsed byte (C++: `result.ptr - begin`), `ec` the `std::errc` analogue and `value` the
//! parsed number (C++: the out-parameter `val`, which starts at `0.0` and is left untouched
//! when `ec == InvalidArgument`).
//!
//! Behaviour follows `upstream/third-party/fast_float` with default options
//! (`chars_format::general`): optional `-` (a `+` is invalid), digits with an optional `.`
//! (so `.5`, `5.` and `-.5` are accepted, `.` alone is not), an optional exponent that is
//! silently left unparsed when it is malformed (`1e` parses as `1`, `ptr` at the `e`), and
//! case-insensitive `nan`, `nan(chars)`, `inf`, `infinity` (with sign). Overflow gives
//! `ResultOutOfRange` with `value = +-inf`; a non-zero significand that underflows to zero
//! gives `ResultOutOfRange` with `value = +-0.0`. The numeric value is computed by Rust's
//! correctly rounded `str::parse::<f64>` on the matched text (fast_float is also correctly
//! rounded), so no approximation differs.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errc {
    /// `std::errc{}` (success)
    Ok,
    InvalidArgument,
    ResultOutOfRange,
}

#[derive(Clone, Copy, Debug)]
pub struct FromCharsResult {
    pub ptr: usize,
    pub ec: Errc,
    pub value: f64,
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn starts_with_ignore_case(s: &[u8], lit: &[u8]) -> bool {
    s.len() >= lit.len() && s[..lit.len()].eq_ignore_ascii_case(lit)
}

fn parse_infnan(input: &[u8]) -> FromCharsResult {
    let mut res = FromCharsResult {
        ptr: 0,
        ec: Errc::Ok,
        value: 0.0,
    };
    let mut first = 0usize;
    let mut minus = false;
    if input[first] == b'-' {
        minus = true;
        first += 1;
    }
    let rest = &input[first..];
    if rest.len() >= 3 {
        if starts_with_ignore_case(rest, b"nan") {
            first += 3;
            res.ptr = first;
            res.value = if minus { -f64::NAN } else { f64::NAN };
            if first != input.len() && input[first] == b'(' {
                let mut p = first + 1;
                while p != input.len() {
                    let c = input[p];
                    if c == b')' {
                        res.ptr = p + 1;
                        break;
                    } else if !(c.is_ascii_alphanumeric() || c == b'_') {
                        break;
                    }
                    p += 1;
                }
            }
            return res;
        }
        if starts_with_ignore_case(rest, b"inf") {
            res.ptr = if rest.len() >= 8 && starts_with_ignore_case(&rest[3..], b"inity") {
                first + 8
            } else {
                first + 3
            };
            res.value = if minus {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            };
            return res;
        }
    }
    res.ec = Errc::InvalidArgument;
    res.ptr = 0;
    res
}

/// `fast_float::from_chars(begin, end, val)` for `double`.
pub fn from_chars_f64(input: &[u8]) -> FromCharsResult {
    if input.is_empty() {
        return FromCharsResult {
            ptr: 0,
            ec: Errc::InvalidArgument,
            value: 0.0,
        };
    }
    let end = input.len();
    let mut p = 0usize;
    let negative = input[0] == b'-';
    if negative {
        p += 1;
        if p == end || !(is_digit(input[p]) || input[p] == b'.') {
            return parse_infnan(input);
        }
    }
    let start_digits = p;
    while p != end && is_digit(input[p]) {
        p += 1;
    }
    let mut digit_count = p - start_digits;
    if p != end && input[p] == b'.' {
        p += 1;
        let before = p;
        while p != end && is_digit(input[p]) {
            p += 1;
        }
        digit_count += p - before;
    }
    if digit_count == 0 {
        return parse_infnan(input);
    }
    if p != end && (input[p] == b'e' || input[p] == b'E') {
        let location_of_e = p;
        p += 1;
        if p != end && (input[p] == b'-' || input[p] == b'+') {
            p += 1;
        }
        if p == end || !is_digit(input[p]) {
            p = location_of_e; // the exponent is ignored
        } else {
            while p != end && is_digit(input[p]) {
                p += 1;
            }
        }
    }
    let text = std::str::from_utf8(&input[..p]).expect("matched text is ASCII");
    let value: f64 = text.parse().expect("matched text is a valid float literal");
    let nonzero_significand = input[start_digits..p]
        .iter()
        .take_while(|&&c| c != b'e' && c != b'E')
        .any(|&c| (b'1'..=b'9').contains(&c));
    let ec = if value.is_infinite() || (nonzero_significand && value == 0.0) {
        Errc::ResultOutOfRange
    } else {
        Errc::Ok
    };
    FromCharsResult { ptr: p, ec, value }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> (usize, Errc, f64) {
        let r = from_chars_f64(s.as_bytes());
        (r.ptr, r.ec, r.value)
    }

    #[test]
    fn plain_numbers() {
        assert_eq!(p("1"), (1, Errc::Ok, 1.0));
        assert_eq!(p("-1.5"), (4, Errc::Ok, -1.5));
        assert_eq!(p("3.14abc"), (4, Errc::Ok, 3.14));
        assert_eq!(p(".5"), (2, Errc::Ok, 0.5));
        assert_eq!(p("5."), (2, Errc::Ok, 5.0));
        assert_eq!(p("-.5"), (3, Errc::Ok, -0.5));
        assert_eq!(p("1e3"), (3, Errc::Ok, 1000.0));
        assert_eq!(p("1E+3x"), (4, Errc::Ok, 1000.0));
        assert_eq!(p("1e-2"), (4, Errc::Ok, 0.01));
        assert_eq!(p("0.1"), (3, Errc::Ok, 0.1));
        assert_eq!(
            p("123456789012345678901234567890"),
            (30, Errc::Ok, 1.2345678901234568e29)
        );
    }

    #[test]
    fn malformed_exponent_is_left_unparsed() {
        assert_eq!(p("1e"), (1, Errc::Ok, 1.0));
        assert_eq!(p("1e+"), (1, Errc::Ok, 1.0));
        assert_eq!(p("2.5ex"), (3, Errc::Ok, 2.5));
    }

    #[test]
    fn invalid() {
        for s in ["", "+1", "-", ".", "-.", "abc", " 1", "e5", "--1", "-e1"] {
            let r = from_chars_f64(s.as_bytes());
            assert_eq!(
                (r.ec, r.ptr, r.value),
                (Errc::InvalidArgument, 0, 0.0),
                "{s:?}"
            );
        }
    }

    #[test]
    fn infnan() {
        assert_eq!(p("inf"), (3, Errc::Ok, f64::INFINITY));
        assert_eq!(p("-Infinity"), (9, Errc::Ok, f64::NEG_INFINITY));
        assert_eq!(p("infin"), (3, Errc::Ok, f64::INFINITY));
        assert_eq!(p("INFINITY!"), (8, Errc::Ok, f64::INFINITY));
        let r = from_chars_f64(b"nan");
        assert!(r.value.is_nan() && r.ptr == 3 && r.ec == Errc::Ok);
        let r = from_chars_f64(b"NaN(abc_1)x");
        assert!(r.value.is_nan() && r.ptr == 10);
        let r = from_chars_f64(b"nan(ab-c)");
        assert!(r.value.is_nan() && r.ptr == 3);
        let r = from_chars_f64(b"-nan");
        assert!(r.value.is_nan() && r.value.is_sign_negative());
    }

    #[test]
    fn range() {
        let r = from_chars_f64(b"1e999");
        assert_eq!(
            (r.ec, r.ptr, r.value),
            (Errc::ResultOutOfRange, 5, f64::INFINITY)
        );
        let r = from_chars_f64(b"-1e999");
        assert_eq!((r.ec, r.value), (Errc::ResultOutOfRange, f64::NEG_INFINITY));
        let r = from_chars_f64(b"1e-999");
        assert_eq!((r.ec, r.ptr, r.value), (Errc::ResultOutOfRange, 6, 0.0));
        let r = from_chars_f64(b"0e999");
        assert_eq!((r.ec, r.value), (Errc::Ok, 0.0));
        let r = from_chars_f64(b"5e-324");
        assert_eq!((r.ec, r.value), (Errc::Ok, 5e-324));
        let r = from_chars_f64(b"-0.0");
        assert!(r.ec == Errc::Ok && r.value == 0.0 && r.value.is_sign_negative());
    }
}
