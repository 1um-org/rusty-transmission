//! Formatting helpers replacing the fmt library (RULEBOOK 5.1, section 11).

use super::cint::CInt;
use std::ffi::CStr;
use std::fmt::{self, Display, Write as _};

/// A byte pointer (`char*` buffers are `*mut c_char`, which is `i8` or `u8` by target).
pub trait BytePtr: Copy {
    fn to_u8(self) -> *mut u8;
    fn from_u8(p: *mut u8) -> Self;
}
impl BytePtr for *mut u8 {
    fn to_u8(self) -> *mut u8 {
        self
    }
    fn from_u8(p: *mut u8) -> Self {
        p
    }
}
impl BytePtr for *mut i8 {
    fn to_u8(self) -> *mut u8 {
        self as *mut u8
    }
    fn from_u8(p: *mut u8) -> Self {
        p as *mut i8
    }
}

/// The result of [`format_to_n`], as `fmt::format_to_n_result`.
#[derive(Clone, Copy, Debug)]
pub struct FormatToNResult<P> {
    /// One past the last byte written (`buf + min(n, size)`).
    pub out: P,
    /// The length the complete output would have (may exceed `n`).
    pub size: usize,
}

impl<P> From<FormatToNResult<P>> for usize {
    fn from(r: FormatToNResult<P>) -> usize {
        r.size
    }
}

/// `fmt::format_to_n(buf, n, ...)`: writes at most `n` bytes, never a NUL.
///
/// # Safety
/// `buf` is valid for writes of `n` bytes.
pub unsafe fn format_to_n<P: BytePtr>(
    buf: P,
    n: usize,
    args: fmt::Arguments<'_>,
) -> FormatToNResult<P> {
    let mut s = String::new();
    s.write_fmt(args).expect("formatting failed");
    let s = super::strings::bdecode(&s);
    let size = s.len();
    let k = size.min(n);
    let p = buf.to_u8();
    // SAFETY: caller guarantees `n` writable bytes; `k <= n`.
    std::ptr::copy_nonoverlapping(s.as_ptr(), p, k);
    FormatToNResult {
        out: P::from_u8(p.add(k)),
        size,
    }
}

/// fmt's text for NaN (`nan` / `-nan`, by sign bit) and infinity (`inf` / `-inf`); `None` for finite values.
fn nan_or_inf(x: f64) -> Option<String> {
    let sign = if x.is_sign_negative() { "-" } else { "" };
    if x.is_nan() {
        Some(format!("{sign}nan"))
    } else if x.is_infinite() {
        Some(format!("{sign}inf"))
    } else {
        None
    }
}

/// `{}` on a float or double, as fmt prints it: shortest round-trip digits, exponent form
/// (`1e+16`, `1.5e-05`) when the decimal exponent is below -4 or at least 16.
pub fn fmt_float(x: f64) -> String {
    if let Some(s) = nan_or_inf(x) {
        return s;
    }
    shortest_text(x.is_sign_negative(), x == 0.0, &format!("{:e}", x.abs()))
}

/// [`fmt_float`] for a `float`: the shortest digits that round-trip as an `f32` (`0.1f32` is `0.1`).
fn fmt_float32(x: f32) -> String {
    if let Some(s) = nan_or_inf(f64::from(x)) {
        return s;
    }
    shortest_text(x.is_sign_negative(), x == 0.0, &format!("{:e}", x.abs()))
}

/// The text of a finite value from Rust's `{:e}` of its magnitude (`sci`, e.g. `1.5e-7`).
fn shortest_text(neg: bool, zero: bool, sci: &str) -> String {
    let sign = if neg { "-" } else { "" };
    if zero {
        return format!("{sign}0");
    }
    let (mant, exp) = sci.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent value");
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let n = digits.len() as i32;
    if !(-4..16).contains(&exp) {
        let mut s = String::from(sign);
        s.push_str(&digits[..1]);
        if n > 1 {
            s.push('.');
            s.push_str(&digits[1..]);
        }
        let _ = write!(s, "e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs());
        s
    } else if exp >= 0 {
        if n <= exp + 1 {
            format!("{sign}{digits}{}", "0".repeat((exp + 1 - n) as usize))
        } else {
            format!(
                "{sign}{}.{}",
                &digits[..(exp + 1) as usize],
                &digits[(exp + 1) as usize..]
            )
        }
    } else {
        format!("{sign}0.{}{digits}", "0".repeat((-exp - 1) as usize))
    }
}

/// `e` / `E` form of a finite magnitude with `prec` digits after the point: `3.925000e+02`.
fn exp_text(x: f64, prec: usize, upper: bool) -> String {
    let e = format!("{:.*e}", prec, x.abs());
    let (mant, exp) = e.split_once('e').expect("exponent");
    exp_join(mant, exp.parse().expect("exponent value"), upper)
}

fn exp_join(mant: &str, exp: i32, upper: bool) -> String {
    format!(
        "{mant}{}{}{:02}",
        if upper { 'E' } else { 'e' },
        if exp < 0 { '-' } else { '+' },
        exp.abs()
    )
}

/// `g` / `G` of a finite magnitude with `prec` significant digits (0 counts as 1): the
/// `printf("%.*g")` rule without the locale, trailing zeros removed, as fmt's general format.
fn general_text(x: f64, prec: usize, upper: bool) -> String {
    let p = prec.max(1);
    let e = format!("{:.*e}", p - 1, x.abs());
    let (mant, exp) = e.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent value");
    let strip = |t: &str| -> String {
        if t.contains('.') {
            t.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            t.to_string()
        }
    };
    if exp < -4 || exp >= p as i32 {
        exp_join(&strip(mant), exp, upper)
    } else {
        strip(&format!("{:.*}", (p as i32 - 1 - exp) as usize, x.abs()))
    }
}

/// `{:#o}` / `{:#0Wo}`: alternate octal prefixes a single `0` (not Rust's `0o`); zero is `0`;
/// `width` is the total width, zero padded (0 for none).
pub fn fmt_alt_octal<T: CInt>(v: T, width: usize) -> String {
    let w = v.to_wide();
    let sign = if w < 0 { "-" } else { "" };
    let mag = w.unsigned_abs();
    let core = if mag == 0 {
        "0".to_string()
    } else {
        format!("0{mag:o}")
    };
    let len = sign.len() + core.len();
    if len >= width {
        format!("{sign}{core}")
    } else {
        format!("{sign}{}{core}", "0".repeat(width - len))
    }
}

struct Locale {
    thousands: String,
    decimal: String,
    grouping: Vec<u8>,
}

fn current_locale() -> Locale {
    // SAFETY: localeconv returns a pointer to static storage valid until the next setlocale;
    // the strings are copied immediately.
    unsafe {
        let lc = libc::localeconv();
        let raw = |p: *const libc::c_char| -> Vec<u8> {
            if p.is_null() {
                Vec::new()
            } else {
                CStr::from_ptr(p).to_bytes().to_vec()
            }
        };
        // SHIM-B7: separators keep their raw bytes (escaped with `bescape`, restored by `bdecode`).
        let get = |p: *const libc::c_char| super::strings::bescape(&raw(p));
        let decimal = get((*lc).decimal_point);
        Locale {
            thousands: get((*lc).thousands_sep),
            decimal: if decimal.is_empty() {
                ".".to_string()
            } else {
                decimal
            },
            grouping: raw((*lc).grouping),
        }
    }
}

fn group_digits(digits: &str, loc: &Locale) -> String {
    if loc.thousands.is_empty() || loc.grouping.is_empty() {
        return digits.to_string();
    }
    let mut groups = loc.grouping.iter().copied();
    let mut size = groups.next().unwrap_or(0) as usize;
    let mut last = size;
    let chars: Vec<char> = digits.chars().collect();
    let mut parts: Vec<String> = Vec::new();
    let mut end = chars.len();
    while size != 0 && size < (libc::c_char::MAX as usize) && end > size {
        parts.push(chars[end - size..end].iter().collect());
        end -= size;
        match groups.next() {
            Some(g) => {
                size = g as usize;
                if size != 0 {
                    last = size;
                } else {
                    size = last;
                }
            }
            None => size = last,
        }
    }
    parts.push(chars[..end].iter().collect());
    parts.reverse();
    parts.join(&loc.thousands)
}

/// `{:L}` on an integer: digits grouped per the process locale (`setlocale`/`localeconv`).
pub fn fmt_locale_int<T: CInt>(x: T) -> String {
    let w = x.to_wide();
    let loc = current_locale();
    let sign = if w < 0 { "-" } else { "" };
    format!(
        "{sign}{}",
        group_digits(&w.unsigned_abs().to_string(), &loc)
    )
}

/// `{:.<prec>f}` on a double, as fmt prints it: fixed notation with `.`; NaN is `nan` / `-nan` (sign bit)
/// and infinity `inf` / `-inf` (Rust's `{:.*}` prints `NaN` and loses the NaN sign).
pub fn fmt_fixed(x: f64, prec: usize) -> String {
    if let Some(s) = nan_or_inf(x) {
        return s;
    }
    format!("{:.*}", prec, x)
}

/// `{:.<prec>Lf}`: fixed notation with the locale's grouping and decimal point.
pub fn fmt_locale_float(x: f64, prec: usize) -> String {
    // fmt prints NaN as `nan` / `-nan` (sign bit) and infinity as `inf` / `-inf`, never grouped
    // and never with a decimal point; Rust's `{:.*}` prints `NaN` and loses the NaN sign.
    if let Some(s) = nan_or_inf(x) {
        return s;
    }
    let loc = current_locale();
    let s = format!("{:.*}", prec, x.abs());
    let sign = if x.is_sign_negative() { "-" } else { "" };
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (s.clone(), None),
    };
    if !int.bytes().all(|b| b.is_ascii_digit()) {
        return format!("{sign}{s}");
    }
    let mut out = format!("{sign}{}", group_digits(&int, &loc));
    if let Some(f) = frac {
        out.push_str(&loc.decimal);
        out.push_str(&f);
    }
    out
}

/// The chrono conversions that fmt writes itself and libc does not (BUG-87 (i)): `%Ez` / `%Oz`
/// give `+hh:mm` from `tm_gmtoff`. `%z` and `%Z` are left to libc (`+hhmm`; `GMT` of glibc's
/// gmtime, which is what {fmt} prints for a `std::tm`).
fn chrono_prepass(fmt: &str, tm: &libc::tm) -> String {
    let mut out = String::with_capacity(fmt.len());
    let mut it = fmt.chars().peekable();
    while let Some(c) = it.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('E' | 'O') if it.peek() == Some(&'z') => {
                it.next();
                let off = i64::from(tm.tm_gmtoff);
                let (sign, a) = if off < 0 { ('-', -off) } else { ('+', off) };
                let _ = write!(out, "{sign}{:02}:{:02}", a / 3600, a % 3600 / 60);
            }
            Some(other) => {
                out.push('%');
                out.push(other);
            }
            None => out.push('%'),
        }
    }
    out
}

fn strftime_c(fmt: &str, tm: &libc::tm) -> Vec<u8> {
    let fmt = chrono_prepass(fmt, tm);
    let cfmt = match std::ffi::CString::new(fmt) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    // SAFETY: newlocale/uselocale/freelocale are paired; buffers are sized and checked.
    unsafe {
        let loc = libc::newlocale(libc::LC_TIME_MASK, c"C".as_ptr(), std::ptr::null_mut());
        let old = if loc.is_null() {
            std::ptr::null_mut()
        } else {
            libc::uselocale(loc)
        };
        let mut size = 128usize;
        let mut out = Vec::new();
        while size <= 8192 {
            let mut buf = vec![0u8; size];
            let n = libc::strftime(
                buf.as_mut_ptr() as *mut libc::c_char,
                size,
                cfmt.as_ptr(),
                tm,
            );
            if n > 0 {
                buf.truncate(n);
                out = buf;
                break;
            }
            size *= 4;
        }
        if !loc.is_null() {
            libc::uselocale(old);
            libc::freelocale(loc);
        }
        out
    }
}

/// `{:%...}` of a `time_t` converted with `localtime` (C locale names). On a conversion
/// failure (out-of-range `time_t`, SHIM-B8 / UB-remote-100) the decimal number is returned
/// instead of a zeroed `tm`; use [`fmt_strftime_checked`] to detect the failure.
pub fn fmt_strftime(fmt: &str, t: i64) -> Vec<u8> {
    fmt_strftime_checked(fmt, t).unwrap_or_else(|| t.to_string().into_bytes())
}

/// `localtime_r` checked: `None` when the conversion fails (the libc result is NULL).
pub fn fmt_strftime_checked(fmt: &str, t: i64) -> Option<Vec<u8>> {
    strftime_checked(fmt, t, libc::localtime_r)
}

/// Same as [`fmt_strftime`] with `gmtime` (`fmt::gmtime`); same failure fallback (SHIM-B8).
pub fn fmt_strftime_gmt(fmt: &str, t: i64) -> Vec<u8> {
    fmt_strftime_gmt_checked(fmt, t).unwrap_or_else(|| t.to_string().into_bytes())
}

/// `gmtime_r` checked: `None` when the conversion fails.
pub fn fmt_strftime_gmt_checked(fmt: &str, t: i64) -> Option<Vec<u8>> {
    strftime_checked(fmt, t, libc::gmtime_r)
}

/// Converts `t` with `convert` (`localtime_r` or `gmtime_r`) and formats it; `None` on a conversion failure.
fn strftime_checked(
    fmt: &str,
    t: i64,
    convert: unsafe extern "C" fn(*const libc::time_t, *mut libc::tm) -> *mut libc::tm,
) -> Option<Vec<u8>> {
    // SAFETY: `convert` writes only into `tm` and reports failure through its return value.
    let tm = unsafe {
        let tt = t as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        if convert(&tt, &mut tm).is_null() {
            return None;
        }
        tm
    };
    Some(strftime_c(fmt, &tm))
}

struct Spec {
    fill: char,
    align: Option<char>,
    /// The `0` flag.
    zero: bool,
    width: usize,
    precision: Option<usize>,
    /// The precision did not fit a number; fmt reports `number is too big` only for kinds that
    /// accept a precision (see [`format_arg`]).
    precision_overflow: bool,
    /// The presentation type letter (`x`, `f`, ...), if any.
    ty: Option<char>,
}

/// Consumes the leading ASCII digits of `it` and returns them.
fn take_digits(it: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut digits = String::new();
    while let Some(c) = it.next_if(char::is_ascii_digit) {
        digits.push(c);
    }
    digits
}

fn parse_spec(spec: &str) -> Spec {
    let mut s = Spec {
        fill: ' ',
        align: None,
        zero: false,
        width: 0,
        precision: None,
        precision_overflow: false,
        ty: None,
    };
    let is_align = |c: char| matches!(c, '<' | '>' | '^');
    let mut it = spec.chars().peekable();
    let mut head = spec.chars();
    match (head.next(), head.next()) {
        (Some(fill), Some(align)) if is_align(align) => {
            s.fill = fill;
            s.align = Some(align);
            it.next();
            it.next();
        }
        _ => s.align = it.next_if(|&c| is_align(c)),
    }
    s.zero = it.next_if_eq(&'0').is_some();
    let w = take_digits(&mut it);
    if !w.is_empty() {
        // SHIM-B9: an overflowing width is a format error (fmt throws `format_error`).
        s.width = w
            .parse()
            .unwrap_or_else(|_| panic!("fmt_runtime: number is too big"));
    }
    if it.next_if_eq(&'.').is_some() {
        let p = take_digits(&mut it);
        if !p.is_empty() {
            // fmt reports an overflowing precision only when the argument takes a precision.
            s.precision = Some(p.parse().unwrap_or_else(|_| {
                s.precision_overflow = true;
                usize::MAX
            }));
        }
    }
    s.ty = it.next();
    s
}

// BUG-87 (b): the width of a text in display columns, as {fmt} counts it.
// third-party/fmt/include/fmt/format.h:670-690
//| FMT_CONSTEXPR inline auto display_width_of(uint32_t cp) noexcept -> size_t {
//|   return to_unsigned(
//|       1 + (cp >= 0x1100 &&
//|            (cp <= 0x115f ||  // Hangul Jamo init. consonants
//|             cp == 0x2329 ||  // LEFT-POINTING ANGLE BRACKET
//|             cp == 0x232a ||  // RIGHT-POINTING ANGLE BRACKET
//|             // CJK ... Yi except IDEOGRAPHIC HALF FILL SPACE:
//|             (cp >= 0x2e80 && cp <= 0xa4cf && cp != 0x303f) ||
//|             (cp >= 0xac00 && cp <= 0xd7a3) ||    // Hangul Syllables
//|             (cp >= 0xf900 && cp <= 0xfaff) ||    // CJK Compatibility Ideographs
//|             (cp >= 0xfe10 && cp <= 0xfe19) ||    // Vertical Forms
//|             (cp >= 0xfe30 && cp <= 0xfe6f) ||    // CJK Compatibility Forms
//|             (cp >= 0xff00 && cp <= 0xff60) ||    // Fullwidth Forms
//|             (cp >= 0xffe0 && cp <= 0xffe6) ||    // Fullwidth Forms
//|             (cp >= 0x20000 && cp <= 0x2fffd) ||  // CJK
//|             (cp >= 0x30000 && cp <= 0x3fffd) ||
//|             // Miscellaneous Symbols and Pictographs + Emoticons:
//|             (cp >= 0x1f300 && cp <= 0x1f64f) ||
//|             // Supplemental Symbols and Pictographs:
//|             (cp >= 0x1f900 && cp <= 0x1f9ff))));
//| }
fn display_width_of(cp: u32) -> usize {
    1 + usize::from(
        cp >= 0x1100
            && (cp <= 0x115f
                || cp == 0x2329
                || cp == 0x232a
                || ((0x2e80..=0xa4cf).contains(&cp) && cp != 0x303f)
                || (0xac00..=0xd7a3).contains(&cp)
                || (0xf900..=0xfaff).contains(&cp)
                || (0xfe10..=0xfe19).contains(&cp)
                || (0xfe30..=0xfe6f).contains(&cp)
                || (0xff00..=0xff60).contains(&cp)
                || (0xffe0..=0xffe6).contains(&cp)
                || (0x20000..=0x2fffd).contains(&cp)
                || (0x30000..=0x3fffd).contains(&cp)
                || (0x1f300..=0x1f64f).contains(&cp)
                || (0x1f900..=0x1f9ff).contains(&cp)),
    )
}

fn text_width(s: &str) -> usize {
    s.chars().map(|c| display_width_of(c as u32)).sum()
}

/// The longest prefix of `s` that fits in `limit` display columns (precision of a string).
// third-party/fmt/include/fmt/format.h:2179-2211
//|   size_t display_width_limit =
//|       specs.precision < 0 ? SIZE_MAX : to_unsigned(specs.precision);
//|   ...
//|     size_t cp_width = display_width_of(cp);
//|     if (cp_width + display_width <= display_width_limit) {
//|       display_width += cp_width;
//|       size += sv.size();
//|       ...
//|       return true;
//|     }
//|
//|     return false;
fn truncate_to_width(s: &str, limit: usize) -> String {
    let mut width = 0usize;
    let mut out = String::new();
    for c in s.chars() {
        let cp_width = display_width_of(c as u32);
        if cp_width + width > limit {
            break;
        }
        width += cp_width;
        out.push(c);
    }
    out
}

/// `text` padded to the spec's width (display columns) with `fill`, aligned `default_align`
/// unless the spec names one.
fn pad(text: &str, spec: &Spec, fill: char, default_align: char) -> String {
    let len = text_width(text);
    if len >= spec.width {
        return text.to_string();
    }
    let pad = spec.width - len;
    let (l, r) = match spec.align.unwrap_or(default_align) {
        '>' => (pad, 0),
        '^' => (pad / 2, pad - pad / 2),
        _ => (0, pad),
    };
    let f = |n: usize| fill.to_string().repeat(n);
    format!("{}{}{}", f(l), text, f(r))
}

/// A string, character or bool shown as text: precision cuts by display columns; left-aligned
/// unless the spec says otherwise (SHIM-B9: by the argument's kind, not by what its text looks like).
// [deviation: shim.002] SHIM-B9 (BUG-50b): default alignment by argument kind
fn apply_text(text: String, spec: &Spec) -> String {
    let text = match spec.precision {
        Some(p) => truncate_to_width(&text, p),
        None => text,
    };
    // The `0` flag on a non-number keeps the shim's older meaning: zero fill, right-aligned.
    if spec.zero {
        return pad(&text, spec, '0', '>');
    }
    pad(&text, spec, spec.fill, '<')
}

/// A number's text (`-` sign included): right-aligned; the `0` flag (without an explicit align)
/// pads with zeros after the sign, and is ignored when an align is given (BUG-87 (c), (d)).
/// A non-finite value is padded with spaces.
fn apply_number(text: &str, spec: &Spec, finite: bool) -> String {
    let (sign, body) = match text.strip_prefix('-') {
        Some(b) => ("-", b),
        None => ("", text),
    };
    let len = text_width(text);
    if spec.zero && spec.align.is_none() && finite && len < spec.width {
        return format!("{sign}{}{body}", "0".repeat(spec.width - len));
    }
    pad(text, spec, spec.fill, '>')
}

/// An integer's text by its type letter (`d` and none: decimal; `o`, `x`, `X`, `b`, `B`).
fn int_text(neg: bool, mag: u128, ty: Option<char>) -> String {
    let digits = match ty {
        Some('o') => format!("{mag:o}"),
        Some('x') => format!("{mag:x}"),
        Some('X') => format!("{mag:X}"),
        Some('b' | 'B') => format!("{mag:b}"),
        _ => mag.to_string(),
    };
    format!("{}{digits}", if neg { "-" } else { "" })
}

/// The text of a floating-point argument by its presentation type: shortest digits for none,
/// fixed (`f`/`F`, precision 6 by default), exponent (`e`/`E`) and general (`g`/`G`, and a bare
/// precision) forms. Non-finite values are `nan`, `-nan`, `inf`, `-inf` (upper case for `F E G`).
fn float_text(value: f64, shortest: &str, spec: &Spec) -> String {
    let upper = matches!(spec.ty, Some('F' | 'E' | 'G'));
    if let Some(t) = nan_or_inf(value) {
        return if upper { t.to_uppercase() } else { t };
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    match spec.ty {
        Some('f' | 'F') => format!("{sign}{:.*}", spec.precision.unwrap_or(6), value.abs()),
        Some('e' | 'E') => format!(
            "{sign}{}",
            exp_text(value, spec.precision.unwrap_or(6), upper)
        ),
        Some('g' | 'G') => format!(
            "{sign}{}",
            general_text(value, spec.precision.unwrap_or(6), upper)
        ),
        _ => match spec.precision {
            Some(p) => format!("{sign}{}", general_text(value, p, false)),
            None => shortest.to_string(),
        },
    }
}

/// The kind of an argument of [`fmt_runtime`] and what a spec needs to format it (SHIM-B9, BUG-87).
pub enum ArgKind {
    /// A string or other text: its [`FmtArg::escaped`] form.
    Text,
    /// A character: text, but a precision is an error.
    Char,
    Bool(bool),
    /// An integer: sign and magnitude.
    Int {
        neg: bool,
        mag: u128,
    },
    /// A float or double: the value (for fixed/exponent forms) and the shortest text of its own
    /// type (`0.1f32` is `0.1`).
    Float {
        value: f64,
        shortest: String,
    },
}

/// An argument of [`fmt_runtime`]: its text and its kind (SHIM-B9). [`kind`](FmtArg::kind)
/// decides the alignment: numbers right-aligned by default, everything else left-aligned, as fmt
/// aligns by argument type.
pub trait FmtArg: Display {
    /// How a spec formats this argument; text unless overridden.
    fn kind(&self) -> ArgKind {
        ArgKind::Text
    }
    /// The text with its bytes [`bescape`](super::strings::bescape)d, so that
    /// [`bdecode`](super::strings::bdecode) restores exactly this text (SHIM-B10).
    fn escaped(&self) -> String {
        super::strings::bescape(self.to_string().as_bytes())
    }
}

macro_rules! fmt_arg_int {
    ($($t:ty)*) => {$(
        impl FmtArg for $t {
            fn kind(&self) -> ArgKind {
                ArgKind::Int { neg: *self < 0, mag: u128::from(self.unsigned_abs()) }
            }
            fn escaped(&self) -> String {
                self.to_string()
            }
        }
    )*};
}
macro_rules! fmt_arg_uint {
    ($($t:ty)*) => {$(
        impl FmtArg for $t {
            fn kind(&self) -> ArgKind {
                ArgKind::Int { neg: false, mag: u128::from(*self) }
            }
            fn escaped(&self) -> String {
                self.to_string()
            }
        }
    )*};
}
fmt_arg_int!(i8 i16 i32 i64 i128);
fmt_arg_uint!(u8 u16 u32 u64 u128);

impl FmtArg for isize {
    fn kind(&self) -> ArgKind {
        ArgKind::Int {
            neg: *self < 0,
            mag: self.unsigned_abs() as u128,
        }
    }
    fn escaped(&self) -> String {
        self.to_string()
    }
}

impl FmtArg for usize {
    fn kind(&self) -> ArgKind {
        ArgKind::Int {
            neg: false,
            mag: *self as u128,
        }
    }
    fn escaped(&self) -> String {
        self.to_string()
    }
}

impl FmtArg for f64 {
    fn kind(&self) -> ArgKind {
        ArgKind::Float {
            value: *self,
            shortest: fmt_float(*self),
        }
    }
    fn escaped(&self) -> String {
        self.to_string()
    }
}

impl FmtArg for f32 {
    fn kind(&self) -> ArgKind {
        ArgKind::Float {
            value: f64::from(*self),
            shortest: fmt_float32(*self),
        }
    }
    fn escaped(&self) -> String {
        self.to_string()
    }
}

impl FmtArg for str {}
impl FmtArg for String {}
impl FmtArg for char {
    fn kind(&self) -> ArgKind {
        ArgKind::Char
    }
}
impl FmtArg for bool {
    fn kind(&self) -> ArgKind {
        ArgKind::Bool(*self)
    }
}

/// [`B`](super::strings::B) already writes escaped text.
impl FmtArg for super::strings::B<'_> {
    fn escaped(&self) -> String {
        self.to_string()
    }
}

impl<const N: usize> FmtArg for crate::tr_strbuf::tr_strbuf<u8, N> {
    fn escaped(&self) -> String {
        self.to_string()
    }
}

impl<T: FmtArg + ?Sized> FmtArg for &T {
    fn kind(&self) -> ArgKind {
        (**self).kind()
    }
    fn escaped(&self) -> String {
        (**self).escaped()
    }
}

/// An argument formatted by its spec.
fn format_arg(arg: &dyn FmtArg, spec: &Spec) -> String {
    let kind = arg.kind();
    // fmt: a precision is an error for integers, bool and char (before any overflow check).
    if spec.precision.is_some()
        && matches!(kind, ArgKind::Int { .. } | ArgKind::Bool(_) | ArgKind::Char)
    {
        panic!("fmt_runtime: invalid format specifier");
    }
    if spec.precision_overflow {
        panic!("fmt_runtime: number is too big");
    }
    match kind {
        ArgKind::Text | ArgKind::Char => apply_text(arg.escaped(), spec),
        ArgKind::Bool(b) => match spec.ty {
            // fmt: a bool takes the integer types (as 0 / 1) and `s`, not `c`.
            Some('c') => panic!("fmt_runtime: invalid format specifier"),
            Some('d' | 'o' | 'x' | 'X' | 'b' | 'B') => {
                apply_number(&int_text(false, u128::from(b), spec.ty), spec, true)
            }
            _ => apply_text(arg.escaped(), spec),
        },
        ArgKind::Int { neg, mag } => apply_number(&int_text(neg, mag, spec.ty), spec, true),
        ArgKind::Float { value, shortest } => {
            apply_number(&float_text(value, &shortest, spec), spec, value.is_finite())
        }
    }
}

/// The text of a `{...}` field up to its closing `}` (the opening `{` is already consumed).
fn read_field(it: &mut impl Iterator<Item = char>) -> String {
    let mut field = String::new();
    loop {
        match it.next() {
            Some('}') => return field,
            Some(ch) => field.push(ch),
            None => {
                // fmt: a well-formed argument id without its `}` is `missing '}'`; `{` and
                // `{0{}` are `invalid format string`.
                let id = field.split(':').next().unwrap_or("");
                let ok = !id.is_empty()
                    && (id.chars().all(|c| c.is_ascii_digit())
                        || id.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
                            && !id.starts_with(|c: char| c.is_ascii_digit()));
                if ok {
                    panic!("fmt_runtime: missing '}}' in format string")
                }
                panic!("fmt_runtime: invalid format string")
            }
        }
    }
}

/// The argument a field names: next positional (empty name), explicit index, or by name.
fn select_arg<'a, 'b>(
    name: &str,
    args: &'a [(&'b str, &'b dyn FmtArg)],
    next_pos: &mut usize,
) -> &'a (&'b str, &'b dyn FmtArg) {
    if name.is_empty() {
        let a = args
            .get(*next_pos)
            .unwrap_or_else(|| panic!("fmt_runtime: argument not found"));
        *next_pos += 1;
        a
    } else if let Ok(i) = name.parse::<usize>() {
        args.get(i)
            .unwrap_or_else(|| panic!("fmt_runtime: argument not found"))
    } else if !name.chars().all(|c| c == '_' || c.is_ascii_alphanumeric()) {
        // fmt: an argument name is an identifier; anything else is not a valid field.
        panic!("fmt_runtime: invalid format string")
    } else {
        args.iter()
            .find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("fmt_runtime: argument not found"))
    }
}

/// `fmt::format(fmt::runtime(s), fmt::arg("n", v), ...)`. Supports `{name}`, `{name:spec}`,
/// `{}` (positional, in argument order) and `{{` / `}}`; the spec understands fill, align,
/// `0`, width (display columns), precision and the type letters `d o x X b B` (integers and
/// bool), `f F e E g G` (floats). Panics with fmt's message on an error, as fmt throws
/// `format_error`.
// [deviation: shim.fmt.001] spec grammar subset: see DEVIATIONS.md
pub fn fmt_runtime(fmt: &[u8], args: &[(&str, &dyn FmtArg)]) -> Vec<u8> {
    let fmt = super::strings::bescape(fmt);
    let mut out = String::new();
    let mut next_pos = 0usize;
    let mut it = fmt.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '{' if it.peek() == Some(&'{') => {
                it.next();
                out.push('{');
            }
            '}' if it.peek() == Some(&'}') => {
                it.next();
                out.push('}');
            }
            '{' => {
                let field = read_field(&mut it);
                let (name, spec) = field.split_once(':').unwrap_or((field.as_str(), ""));
                let arg = select_arg(name, args, &mut next_pos);
                out.push_str(&format_arg(arg.1, &parse_spec(spec)));
            }
            '}' => panic!("fmt_runtime: unmatched '}}' in format string"),
            _ => out.push(c),
        }
    }
    super::strings::bdecode(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b7_locale_separator_keeps_raw_bytes() {
        // SHIM-B7: a 0xA0 thousands separator (ISO-8859-1) must not become U+FFFD.
        let loc = Locale {
            thousands: super::super::strings::bescape(&[0xA0]),
            decimal: ".".to_string(),
            grouping: vec![3],
        };
        let out = group_digits("1234", &loc);
        assert_eq!(super::super::strings::bdecode(&out), b"1\xA0234");
    }

    #[test]
    #[should_panic(expected = "number is too big")]
    fn b9_overflowing_width_panics() {
        fmt_runtime(b"{s:99999999999999999999}", &[("s", &"x")]);
    }

    #[test]
    #[should_panic(expected = "number is too big")]
    fn b9_overflowing_precision_panics() {
        fmt_runtime(b"{s:.99999999999999999999}", &[("s", &"x")]);
    }

    #[test]
    fn float_forms() {
        let cases: &[(f64, &str)] = &[
            (0.0, "0"),
            (-0.0, "-0"),
            (1.0, "1"),
            (1.5, "1.5"),
            (0.1, "0.1"),
            (100000.0, "100000"),
            (1e15, "1000000000000000"),
            (1e16, "1e+16"),
            (1e21, "1e+21"),
            (123456789012345680.0, "1.2345678901234568e+17"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (1.5e-7, "1.5e-07"),
            (-2.25, "-2.25"),
            (3.14159, "3.14159"),
            (1e100, "1e+100"),
            (f64::INFINITY, "inf"),
            (f64::NEG_INFINITY, "-inf"),
            (f64::NAN, "nan"),
        ];
        for (x, want) in cases {
            assert_eq!(fmt_float(*x), *want, "{x:e}");
        }
    }

    #[test]
    fn strftime_conversion_failure_is_detected() {
        // SHIM-B8 / UB-remote-100: an out-of-range time_t must not format a zeroed tm.
        assert_eq!(fmt_strftime_gmt_checked("%Y", i64::MAX), None);
        assert_eq!(fmt_strftime_checked("%Y", i64::MAX), None);
        assert_eq!(
            fmt_strftime_gmt("%Y", i64::MAX),
            i64::MAX.to_string().into_bytes()
        );
        assert_eq!(
            fmt_strftime("%Y", i64::MAX),
            i64::MAX.to_string().into_bytes()
        );
        assert_eq!(fmt_strftime_gmt_checked("%Y", 0), Some(b"1970".to_vec()));
    }

    #[test]
    fn alt_octal() {
        assert_eq!(fmt_alt_octal(0o755u32, 0), "0755");
        assert_eq!(fmt_alt_octal(0o755u32, 3), "0755");
        assert_eq!(fmt_alt_octal(0o755u32, 6), "000755");
        assert_eq!(fmt_alt_octal(0u32, 0), "0");
        assert_eq!(fmt_alt_octal(0o7u16, 3), "007");
        assert_eq!(fmt_alt_octal(-1i32, 0), "-01");
    }

    #[test]
    fn format_to_n_truncates_without_nul() {
        let mut buf = [0xAAu8; 8];
        // SAFETY: buf has 8 bytes.
        let r = unsafe { format_to_n(buf.as_mut_ptr(), 4, format_args!("ab{}", 12345)) };
        assert_eq!(r.size, 7);
        assert_eq!(&buf[..5], b"ab12\xAA");
        // SAFETY: both pointers derive from buf.
        assert_eq!(unsafe { r.out.offset_from(buf.as_ptr()) }, 4);
        let mut cbuf = [0i8; 8];
        // SAFETY: cbuf has 8 bytes.
        let r2 = unsafe { format_to_n(cbuf.as_mut_ptr(), 8, format_args!("xyz")) };
        // SAFETY: r2.out points inside cbuf.
        unsafe { *r2.out = 0 };
        assert_eq!(cbuf[..4], [b'x' as i8, b'y' as i8, b'z' as i8, 0]);
        assert_eq!(usize::from(r2), 3);
    }

    #[test]
    fn runtime_named() {
        let out = fmt_runtime(b"{a} and {b:>4} {{x}} {a:<3}|", &[("a", &"hi"), ("b", &7)]);
        assert_eq!(out, b"hi and    7 {x} hi |");
        assert_eq!(fmt_runtime(b"{} {}", &[("", &1), ("", &2)]), b"1 2");
        assert_eq!(fmt_runtime(b"{n:03}", &[("n", &5)]), b"005");
        assert_eq!(fmt_runtime(b"{s:.2}", &[("s", &"abcdef")]), b"ab");
    }

    #[test]
    fn b9_default_alignment_by_kind() {
        // SHIM-B9: fmt right-aligns numbers and left-aligns strings, whatever the text looks like.
        let out = fmt_runtime(
            b"[{s:5}][{n:5}][{f:5}][{t:5}]",
            &[("s", &"nan"), ("n", &7), ("f", &1.5), ("t", &"12")],
        );
        assert_eq!(out, b"[nan  ][    7][  1.5][12   ]");
    }

    #[test]
    fn b10_runtime_plane16_text_is_kept() {
        let out = fmt_runtime(
            b"{s}|{b}",
            &[
                ("s", &"\u{10FF41}"),
                ("b", &super::super::strings::B(b"\xff")),
            ],
        );
        let mut want = "\u{10FF41}|".as_bytes().to_vec();
        want.push(0xff);
        assert_eq!(out, want);
    }

    #[test]
    #[should_panic(expected = "invalid format specifier")]
    fn runtime_integer_precision_panics() {
        // fmt: a precision on an integer is rejected (BUG-87 (n)).
        let _ = fmt_runtime(b"{a:>8.3x}", &[("a", &12345)]);
    }

    #[test]
    #[should_panic(expected = "missing '}' in format string")]
    fn runtime_missing_close_brace_panics() {
        // fmt: a well-formed field without its `}` (BUG-87 (o)).
        let _ = fmt_runtime(b"{a", &[("a", &1)]);
    }

    #[test]
    fn runtime_error_texts_are_fmts() {
        // BUG-87 (p): no `: <name>` suffix, `number is too big` for width and precision.
        let msg = |f: &[u8]| {
            let e = std::panic::catch_unwind(|| fmt_runtime(f, &[("a", &"x")])).unwrap_err();
            e.downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default()
        };
        assert_eq!(msg(b"{b}"), "fmt_runtime: argument not found");
        // fmt checks the precision of an integer, bool or char before its overflow.
        let e =
            std::panic::catch_unwind(|| fmt_runtime(b"{a:.99999999999999999999}", &[("a", &1)]));
        assert!(format!("{:?}", e.unwrap_err().downcast_ref::<&str>())
            .contains("invalid format specifier"));
        assert_eq!(
            msg(b"{a:99999999999999999999}"),
            "fmt_runtime: number is too big"
        );
        assert_eq!(
            msg(b"{a:.99999999999999999999}"),
            "fmt_runtime: number is too big"
        );
    }

    #[test]
    #[should_panic(expected = "argument not found")]
    fn runtime_missing_arg_panics() {
        fmt_runtime(b"{zz}", &[("a", &1)]);
    }

    #[test]
    fn locale_c_has_no_grouping() {
        assert_eq!(fmt_locale_int(1234567u32), "1234567");
        assert_eq!(fmt_locale_int(-12i32), "-12");
        assert_eq!(fmt_locale_float(1234.5, 2), "1234.50");
        assert_eq!(fmt_locale_float(-0.5, 1), "-0.5");
        // U9c: NaN and infinity as fmt prints them
        assert_eq!(fmt_locale_float(f64::NAN, 0), "nan");
        assert_eq!(fmt_locale_float(-f64::NAN, 2), "-nan");
        assert_eq!(fmt_locale_float(f64::INFINITY, 1), "inf");
        assert_eq!(fmt_locale_float(f64::NEG_INFINITY, 0), "-inf");
        assert_eq!(fmt_fixed(f64::NAN, 15), "nan");
        assert_eq!(fmt_fixed(-f64::NAN, 15), "-nan");
        assert_eq!(fmt_fixed(f64::INFINITY, 15), "inf");
        assert_eq!(fmt_fixed(-1.5, 3), "-1.500");
        assert_eq!(fmt_fixed(-0.0, 1), "-0.0");
    }

    #[test]
    fn grouping_logic() {
        let loc = Locale {
            thousands: ",".into(),
            decimal: ".".into(),
            grouping: vec![3, 3],
        };
        assert_eq!(group_digits("1234567", &loc), "1,234,567");
        assert_eq!(group_digits("123", &loc), "123");
        assert_eq!(group_digits("1234", &loc), "1,234");
        let indian = Locale {
            thousands: ",".into(),
            decimal: ".".into(),
            grouping: vec![3, 2],
        };
        assert_eq!(group_digits("123456789", &indian), "12,34,56,789");
    }

    #[test]
    fn strftime_c_locale() {
        assert_eq!(
            fmt_strftime_gmt("%a %b %d %T %Y", 0),
            b"Thu Jan 01 00:00:00 1970"
        );
        assert_eq!(
            fmt_strftime_gmt("%a %b %d %T %Y%n", 86400 * 365),
            b"Fri Jan 01 00:00:00 1971\n"
        );
        assert!(!fmt_strftime("%Y", 0).is_empty());
    }
}

#[cfg(test)]
#[path = "fmt_libtests.rs"]
mod libtests;
