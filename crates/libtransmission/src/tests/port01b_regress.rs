// PORT-01 (shim/fmt.rs row): `time_t` narrowing is a checked conversion. Not translated from upstream.
// On 64-bit `time_t` equals `i64`, so the `None` path of `time_t::try_from` is unreachable there; the tests pin the
// observable behaviour that the checked conversion must keep: an out-of-range value reported by the libc conversion
// is still `None`, and in-range values are unchanged.
use crate::shim::fmt::{
    fmt_strftime, fmt_strftime_checked, fmt_strftime_gmt, fmt_strftime_gmt_checked,
};

#[test]
fn port01b_strftime_out_of_range_is_none() {
    assert_eq!(fmt_strftime_gmt_checked("%Y", i64::MAX), None);
    assert_eq!(fmt_strftime_checked("%Y", i64::MIN), None);
    assert_eq!(
        fmt_strftime_gmt("%Y", i64::MAX),
        i64::MAX.to_string().into_bytes()
    );
}

#[test]
fn port01b_strftime_in_range_unchanged() {
    assert_eq!(fmt_strftime_gmt_checked("%Y", 0), Some(b"1970".to_vec()));
    assert_eq!(
        fmt_strftime_gmt_checked("%Y-%m-%d %H:%M:%S", 1_700_000_000),
        Some(b"2023-11-14 22:13:20".to_vec())
    );
    assert_eq!(
        fmt_strftime_gmt_checked("%Y-%m-%d", -86_400),
        Some(b"1969-12-31".to_vec())
    );
    assert_eq!(fmt_strftime("%Y", 0).len(), 4);
}
