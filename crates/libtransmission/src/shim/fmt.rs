//! Formatting helpers replacing the fmt library (RULEBOOK 5.1, section 11).

use super::cint::CInt;
use std::ffi::CStr;
use std::fmt::{self, Display, Write as _};

/// A byte element of a `char` buffer (`c_char` is `i8` or `u8` by target).
pub trait FmtByte: Copy {
    fn from_u8(b: u8) -> Self;
}
impl FmtByte for u8 {
    fn from_u8(b: u8) -> Self {
        b
    }
}
impl FmtByte for i8 {
    fn from_u8(b: u8) -> Self {
        b as i8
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

/// `fmt::format_to_n(buf, n, ...)`: writes at most `n` bytes (`n` is clamped to `buf.len()`), never a NUL; `size` is the
/// length of the complete output, as in {fmt}. `out` is `buf + min(n, size)`, computed without a dereference (it keeps
/// {fmt}'s `result.out == buffer + k` form; the shim never reads or writes through it).
// [deviation: shim.fmt.003] format_to_n over a safe &mut [E]: see DEVIATIONS.md
pub fn format_to_n<E: FmtByte>(
    buf: &mut [E],
    n: usize,
    args: fmt::Arguments<'_>,
) -> FormatToNResult<*mut E> {
    let mut s = String::new();
    s.write_fmt(args).expect("formatting failed");
    let s = super::strings::bdecode(&s);
    let size = s.len();
    let k = size.min(n).min(buf.len());
    for (dst, &b) in buf[..k].iter_mut().zip(&s[..k]) {
        *dst = E::from_u8(b);
    }
    FormatToNResult {
        out: buf.as_mut_ptr().wrapping_add(k),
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
        let tt = libc::time_t::try_from(t).ok()?;
        let mut tm: libc::tm = std::mem::zeroed();
        if convert(&tt, &mut tm).is_null() {
            return None;
        }
        tm
    };
    Some(strftime_c(fmt, &tm))
}

/// A format error: the analogue of the C++ throw of `fmt::format_error` (report_error); the
/// message is a literal, so the panic payload is a `&'static str`.
// [deviation: shim.fmt.002] a format error panics with fmt's message, not an exception
macro_rules! fail {
    ($msg:literal) => {
        std::panic::panic_any(concat!("fmt_runtime: ", $msg))
    };
}

/// `fmt::detail::align`.
#[derive(Clone, Copy, PartialEq)]
enum Align {
    None,
    Left,
    Right,
    Center,
    Numeric,
}

/// `fmt::sign`.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    None,
    Minus,
    Plus,
    Space,
}

/// `fmt::presentation_type` (the letters the shim can render).
#[derive(Clone, Copy, PartialEq)]
enum Pres {
    None,
    Dec,
    Hex,
    Oct,
    Bin,
    Exp,
    Fixed,
    General,
    HexFloat,
    Chr,
    Str,
    Pointer,
    Debug,
}

/// A width or precision that names an argument (`{:{}}`, `{:{n}}`).
#[derive(Clone)]
enum DynRef {
    None,
    Index(usize),
    Name(String),
}

/// `fmt::detail::dynamic_format_specs`.
struct Spec {
    fill: char,
    align: Align,
    sign: Sign,
    alt: bool,
    upper: bool,
    width: usize,
    precision: Option<usize>,
    ty: Pres,
    width_ref: DynRef,
    precision_ref: DynRef,
}

impl Spec {
    fn new() -> Spec {
        Spec {
            fill: ' ',
            align: Align::None,
            sign: Sign::None,
            alt: false,
            upper: false,
            width: 0,
            precision: None,
            ty: Pres::None,
            width_ref: DynRef::None,
            precision_ref: DynRef::None,
        }
    }
}

/// The kind of an argument as `fmt::detail::type` sees it.
#[derive(Clone, Copy, PartialEq)]
enum Ty {
    Signed,
    Unsigned,
    Bool,
    Char,
    Float,
    Text,
}

impl Ty {
    fn of(kind: &ArgKind) -> Ty {
        match kind {
            ArgKind::Text => Ty::Text,
            ArgKind::Char(_) => Ty::Char,
            ArgKind::Bool(_) => Ty::Bool,
            ArgKind::Int { signed: true, .. } => Ty::Signed,
            ArgKind::Int { signed: false, .. } => Ty::Unsigned,
            ArgKind::Float { .. } => Ty::Float,
        }
    }
    fn is_integral(self) -> bool {
        matches!(self, Ty::Signed | Ty::Unsigned | Ty::Bool | Ty::Char)
    }
    fn is_arithmetic(self) -> bool {
        self.is_integral() || self == Ty::Float
    }
}

/// `fmt::parse_context`: the automatic / manual argument indexing state (`next_arg_id_`).
struct ParseCtx {
    next_arg_id: i32,
}

impl ParseCtx {
    // third-party/fmt/include/fmt/base.h:886-896
    //|   FMT_CONSTEXPR auto next_arg_id() -> int {
    //|     if (next_arg_id_ < 0) {
    //|       report_error("cannot switch from manual to automatic argument indexing");
    //|       return 0;
    //|     }
    //|     int id = next_arg_id_++;
    fn next_arg_id(&mut self) -> usize {
        if self.next_arg_id < 0 {
            fail!("cannot switch from manual to automatic argument indexing");
        }
        let id = self.next_arg_id;
        self.next_arg_id += 1;
        id as usize
    }
    // third-party/fmt/include/fmt/base.h:900-910
    //|   FMT_CONSTEXPR void check_arg_id(int id) {
    //|     if (next_arg_id_ > 0) {
    //|       report_error("cannot switch from automatic to manual argument indexing");
    //|       return;
    //|     }
    //|     next_arg_id_ = -1;
    //|     do_check_arg_id(id);
    //|   }
    //|   FMT_CONSTEXPR void check_arg_id(basic_string_view<Char>) {
    //|     next_arg_id_ = -1;
    //|   }
    fn check_arg_index(&mut self) {
        if self.next_arg_id > 0 {
            fail!("cannot switch from automatic to manual argument indexing");
        }
        self.next_arg_id = -1;
    }
    fn check_arg_name(&mut self) {
        self.next_arg_id = -1;
    }
}

/// An argument id read by [`parse_arg_id`].
enum ArgId {
    Index(usize),
    Name(String),
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

// third-party/fmt/include/fmt/base.h:1325-1342 (INT_MAX is `i32::MAX`; `unsigned` is `u32`)
//|   unsigned value = 0, prev = 0;
//|   auto p = begin;
//|   do {
//|     prev = value;
//|     value = value * 10 + unsigned(*p - '0');
//|     ++p;
//|   } while (p != end && '0' <= *p && *p <= '9');
//|   auto num_digits = p - begin;
//|   begin = p;
//|   int digits10 = static_cast<int>(sizeof(int) * CHAR_BIT * 3 / 10);
//|   if (num_digits <= digits10) return static_cast<int>(value);
//|   // Check for overflow.
//|   unsigned max = INT_MAX;
//|   return num_digits == digits10 + 1 &&
//|                  prev * 10ull + unsigned(p[-1] - '0') <= max
//|              ? static_cast<int>(value)
//|              : error_value;
/// The digits at `*begin` as a number, or `None` when it exceeds `i32::MAX` (fmt's `error_value`).
fn parse_nonnegative_int(f: &[char], begin: &mut usize, end: usize) -> Option<usize> {
    let mut value: u32 = 0;
    let mut prev: u32;
    let mut p = *begin;
    loop {
        prev = value;
        value = value
            .wrapping_mul(10)
            .wrapping_add(f[p] as u32 - '0' as u32);
        p += 1;
        if !(p != end && is_digit(f[p])) {
            break;
        }
    }
    let num_digits = p - *begin;
    *begin = p;
    let digits10 = std::mem::size_of::<i32>() * 8 * 3 / 10;
    if num_digits <= digits10 {
        return Some(value as usize);
    }
    // Check for overflow.
    let max = i32::MAX as u64;
    if num_digits == digits10 + 1
        && u64::from(prev) * 10 + (f[p - 1] as u32 - '0' as u32) as u64 <= max
    {
        Some(value as usize)
    } else {
        None
    }
}

fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

// third-party/fmt/include/fmt/base.h:1357-1383
//| FMT_CONSTEXPR auto parse_arg_id(const Char* begin, const Char* end,
//|                                 Handler&& handler) -> const Char* {
//|   Char c = *begin;
//|   if (c >= '0' && c <= '9') {
//|     int index = 0;
//|     if (c != '0')
//|       index = parse_nonnegative_int(begin, end, INT_MAX);
//|     else
//|       ++begin;
//|     if (begin == end || (*begin != '}' && *begin != ':'))
//|       report_error("invalid format string");
//|     else
//|       handler.on_index(index);
//|     return begin;
//|   }
//|   if (FMT_OPTIMIZE_SIZE > 1 || !is_name_start(c)) {
//|     report_error("invalid format string");
//|     return begin;
//|   }
//|   auto it = begin;
//|   do {
//|     ++it;
//|   } while (it != end && (is_name_start(*it) || ('0' <= *it && *it <= '9')));
//|   handler.on_name({begin, to_unsigned(it - begin)});
//|   return it;
//| }
fn parse_arg_id(f: &[char], mut begin: usize, end: usize) -> (usize, ArgId) {
    let c = f[begin];
    if is_digit(c) {
        let mut index = 0;
        if c != '0' {
            index = parse_nonnegative_int(f, &mut begin, end).unwrap_or(i32::MAX as usize);
        } else {
            begin += 1;
        }
        if begin == end || (f[begin] != '}' && f[begin] != ':') {
            fail!("invalid format string");
        }
        return (begin, ArgId::Index(index));
    }
    if !is_name_start(c) {
        fail!("invalid format string");
    }
    let mut it = begin;
    loop {
        it += 1;
        if !(it != end && (is_name_start(f[it]) || is_digit(f[it]))) {
            break;
        }
    }
    (it, ArgId::Name(f[begin..it].iter().collect()))
}

// third-party/fmt/include/fmt/base.h:1408-1439, with the `dynamic_spec_handler` of 1395-1406
//| // Parses integer | "{" [arg_id] "}".
//| ...
//|   if ('0' <= *begin && *begin <= '9') {
//|     int val = parse_nonnegative_int(begin, end, -1);
//|     if (val == -1) report_error("number is too big");
//|     value = val;
//|   } else {
//|     if (*begin == '{') {
//|       ++begin;
//|       if (begin != end) {
//|         Char c = *begin;
//|         if (c == '}' || c == ':') {
//|           int id = ctx.next_arg_id();
//|           ref = id;
//|           kind = arg_id_kind::index;
//|           ctx.check_dynamic_spec(id);
//|         } else {
//|           begin = parse_arg_id(begin, end,
//|                                dynamic_spec_handler<Char>{ctx, ref, kind});
//|         }
//|       }
//|       if (begin != end && *begin == '}') return {++begin, kind};
//|     }
//|     report_error("invalid format string");
//|   }
/// Parses an integer or `{[arg_id]}`; returns the position after it.
fn parse_dynamic_spec(
    f: &[char],
    mut begin: usize,
    end: usize,
    value: &mut usize,
    dyn_ref: &mut DynRef,
    ctx: &mut ParseCtx,
) -> usize {
    if is_digit(f[begin]) {
        match parse_nonnegative_int(f, &mut begin, end) {
            Some(v) => *value = v,
            None => fail!("number is too big"),
        }
        return begin;
    }
    if f[begin] == '{' {
        begin += 1;
        if begin != end {
            let c = f[begin];
            if c == '}' || c == ':' {
                *dyn_ref = DynRef::Index(ctx.next_arg_id());
            } else {
                let (b, id) = parse_arg_id(f, begin, end);
                begin = b;
                match id {
                    ArgId::Index(i) => {
                        ctx.check_arg_index();
                        *dyn_ref = DynRef::Index(i);
                    }
                    ArgId::Name(n) => {
                        ctx.check_arg_name();
                        *dyn_ref = DynRef::Name(n);
                    }
                }
            }
        }
        if begin != end && f[begin] == '}' {
            return begin + 1;
        }
    }
    fail!("invalid format string")
}

fn parse_align(c: char) -> Align {
    match c {
        '<' => Align::Left,
        '>' => Align::Right,
        '^' => Align::Center,
        _ => Align::None,
    }
}

/// `to_ascii`: a non-ASCII character is `'\0'`.
fn to_ascii(c: char) -> char {
    if c.is_ascii() {
        c
    } else {
        '\0'
    }
}

/// The `parse_format_specs` state machine's order (`enum class state`).
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum State {
    Start,
    Align,
    Sign,
    Hash,
    Zero,
    Width,
    Precision,
    Locale,
}

fn enter_state(current: &mut State, s: State, valid: bool) {
    if *current >= s || !valid {
        fail!("invalid format specifier");
    }
    *current = s;
}

// third-party/fmt/include/fmt/base.h:1469-1605 (the type sets are the `Ty` of the argument)
//| FMT_CONSTEXPR auto parse_format_specs(const Char* begin, const Char* end,
//|                                       dynamic_format_specs<Char>& specs,
//|                                       parse_context<Char>& ctx, type arg_type)
//|     -> const Char* {
//|   auto c = '\0';
//|   if (end - begin > 1) {
//|     auto next = to_ascii(begin[1]);
//|     c = parse_align(next) == align::none ? to_ascii(*begin) : '\0';
//|   } else {
//|     if (begin == end) return begin;
//|     c = to_ascii(*begin);
//|   }
//|   ...
//|   for (;;) {
//|     switch (c) {
//|     ...
//|     }
//|     if (begin == end) return begin;
//|     c = to_ascii(*begin);
//|   }
// ("..." above stands for the switch cases, written out in the Rust `match` below)
fn parse_format_specs(
    f: &[char],
    mut begin: usize,
    end: usize,
    specs: &mut Spec,
    ctx: &mut ParseCtx,
    arg_type: Ty,
) -> usize {
    let mut c;
    if end - begin > 1 {
        let next = to_ascii(f[begin + 1]);
        c = if parse_align(next) == Align::None {
            to_ascii(f[begin])
        } else {
            '\0'
        };
    } else {
        if begin == end {
            return begin;
        }
        c = to_ascii(f[begin]);
    }
    let mut state = State::Start;
    let integral = arg_type.is_integral();
    let presentation = |pres: Pres, ok: bool, specs: &mut Spec, begin: usize| -> usize {
        if !ok {
            fail!("invalid format specifier");
        }
        specs.ty = pres;
        begin + 1
    };
    loop {
        match c {
            '<' | '>' | '^' => {
                enter_state(&mut state, State::Align, true);
                specs.align = parse_align(c);
                begin += 1;
            }
            '+' | ' ' | '-' => {
                if c != '-' {
                    specs.sign = if c == ' ' { Sign::Space } else { Sign::Plus };
                }
                enter_state(
                    &mut state,
                    State::Sign,
                    matches!(arg_type, Ty::Signed | Ty::Float),
                );
                begin += 1;
            }
            '#' => {
                enter_state(&mut state, State::Hash, arg_type.is_arithmetic());
                specs.alt = true;
                begin += 1;
            }
            '0' => {
                enter_state(&mut state, State::Zero, true);
                if !arg_type.is_arithmetic() {
                    fail!("format specifier requires numeric argument");
                }
                if specs.align == Align::None {
                    // Ignore 0 if align is specified for compatibility with std::format.
                    specs.align = Align::Numeric;
                    specs.fill = '0';
                }
                begin += 1;
            }
            '1'..='9' | '{' => {
                enter_state(&mut state, State::Width, true);
                let mut w = specs.width;
                let mut r = DynRef::None;
                begin = parse_dynamic_spec(f, begin, end, &mut w, &mut r, ctx);
                specs.width = w;
                specs.width_ref = r;
            }
            '.' => {
                enter_state(
                    &mut state,
                    State::Precision,
                    matches!(arg_type, Ty::Float | Ty::Text),
                );
                // parse_precision
                begin += 1;
                if begin == end {
                    fail!("invalid precision");
                }
                let mut p = 0usize;
                let mut r = DynRef::None;
                begin = parse_dynamic_spec(f, begin, end, &mut p, &mut r, ctx);
                specs.precision = match r {
                    DynRef::None => Some(p),
                    _ => None,
                };
                specs.precision_ref = r;
            }
            'L' => {
                enter_state(&mut state, State::Locale, arg_type.is_arithmetic());
                begin += 1;
            }
            'd' => return presentation(Pres::Dec, integral, specs, begin),
            'X' | 'x' => {
                specs.upper = c == 'X';
                return presentation(Pres::Hex, integral, specs, begin);
            }
            'o' => return presentation(Pres::Oct, integral, specs, begin),
            'B' | 'b' => {
                specs.upper = c == 'B';
                return presentation(Pres::Bin, integral, specs, begin);
            }
            'E' | 'e' => {
                specs.upper = c == 'E';
                return presentation(Pres::Exp, arg_type == Ty::Float, specs, begin);
            }
            'F' | 'f' => {
                specs.upper = c == 'F';
                return presentation(Pres::Fixed, arg_type == Ty::Float, specs, begin);
            }
            'G' | 'g' => {
                specs.upper = c == 'G';
                return presentation(Pres::General, arg_type == Ty::Float, specs, begin);
            }
            'A' | 'a' => {
                specs.upper = c == 'A';
                return presentation(Pres::HexFloat, arg_type == Ty::Float, specs, begin);
            }
            'c' => {
                if arg_type == Ty::Bool {
                    fail!("invalid format specifier");
                }
                return presentation(Pres::Chr, integral, specs, begin);
            }
            's' => {
                return presentation(
                    Pres::Str,
                    matches!(arg_type, Ty::Bool | Ty::Text),
                    specs,
                    begin,
                );
            }
            // `p` takes a pointer or a `const char*`; the shim has neither kind.
            'p' => return presentation(Pres::Pointer, false, specs, begin),
            '?' => {
                return presentation(
                    Pres::Debug,
                    matches!(arg_type, Ty::Char | Ty::Text),
                    specs,
                    begin,
                );
            }
            '}' => return begin,
            _ => {
                if f[begin] == '}' {
                    return begin;
                }
                // Parse fill and alignment.
                let fill_end = begin + 1;
                if end <= fill_end {
                    fail!("invalid format specifier");
                }
                if f[begin] == '{' {
                    fail!("invalid fill character '{'");
                }
                let alignment = parse_align(to_ascii(f[fill_end]));
                enter_state(&mut state, State::Align, alignment != Align::None);
                specs.fill = f[begin];
                specs.align = alignment;
                begin = fill_end + 1;
            }
        }
        if begin == end {
            return begin;
        }
        c = to_ascii(f[begin]);
    }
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
// third-party/fmt/include/fmt/format.h:2179-2221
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

/// `text` padded to the spec's width (display columns) with `fill`; `default_right` is the
/// default alignment of the kind (numbers right, text left); `numeric` aligns right.
// third-party/fmt/include/fmt/format.h:1695-1697 (the shift table)
//|   auto* shifts =
//|       default_align == align::left ? "\x1f\x1f\x00\x01" : "\x00\x1f\x00\x01";
//|   size_t left_padding = padding >> shifts[static_cast<int>(specs.align())];
fn pad(text: &str, spec: &Spec, fill: char, default_right: bool) -> String {
    let len = text_width(text);
    if len >= spec.width {
        return text.to_string();
    }
    let pad = spec.width - len;
    let right_aligned = match spec.align {
        Align::Right | Align::Numeric => true,
        Align::None => default_right,
        Align::Left | Align::Center => false,
    };
    let (l, r) = if spec.align == Align::Center {
        (pad / 2, pad - pad / 2)
    } else if right_aligned {
        (pad, 0)
    } else {
        (0, pad)
    };
    let f = |n: usize| fill.to_string().repeat(n);
    format!("{}{}{}", f(l), text, f(r))
}

/// A string or bool shown as text: precision cuts by display columns; left-aligned unless the
/// spec says otherwise (SHIM-B9: by the argument's kind, not by what its text looks like).
// [deviation: shim.002] SHIM-B9 (BUG-50b): default alignment by argument kind
fn apply_text(text: String, spec: &Spec) -> String {
    let text = match spec.precision {
        Some(p) => truncate_to_width(&text, p),
        None => text,
    };
    pad(&text, spec, spec.fill, false)
}

/// A number: `prefix` (sign, `0x`) and `digits`, right-aligned; the `0` flag (align numeric)
/// pads with zeros between them (BUG-87 (c), (d)). A non-finite value is padded with spaces
/// where the fill is `0`.
fn apply_number(prefix: &str, digits: &str, spec: &Spec, finite: bool) -> String {
    let len = text_width(prefix) + text_width(digits);
    if spec.align == Align::Numeric && finite && len < spec.width {
        return format!("{prefix}{}{digits}", "0".repeat(spec.width - len));
    }
    let fill = if !finite && spec.fill == '0' {
        ' '
    } else {
        spec.fill
    };
    pad(&format!("{prefix}{digits}"), spec, fill, true)
}

/// `write_char` of `text`, padded by the spec.
fn apply_char(text: &str, spec: &Spec) -> String {
    pad(text, spec, spec.fill, false)
}

/// An integer by its presentation type: sign and prefix, then the digits.
// third-party/fmt/include/fmt/format.h:2078-2100 (alt prefixes)
//|   case presentation_type::hex:
//|     begin = do_format_base2e(4, buffer, abs_value, buffer_size, specs.upper());
//|     if (specs.alt())
//|       prefix_append(prefix, unsigned(specs.upper() ? 'X' : 'x') << 8 | '0');
//|   case presentation_type::oct: {
//|     ...
//|     if (specs.alt() && specs.precision <= num_digits && abs_value != 0)
//|       prefix_append(prefix, '0');
fn int_parts(neg: bool, mag: u128, spec: &Spec) -> (String, String) {
    let mut prefix = String::new();
    if neg {
        prefix.push('-');
    } else {
        match spec.sign {
            Sign::Plus => prefix.push('+'),
            Sign::Space => prefix.push(' '),
            _ => {}
        }
    }
    let digits = match spec.ty {
        Pres::Oct => {
            if spec.alt && mag != 0 {
                prefix.push('0');
            }
            format!("{mag:o}")
        }
        Pres::Hex => {
            if spec.alt {
                prefix.push_str(if spec.upper { "0X" } else { "0x" });
            }
            if spec.upper {
                format!("{mag:X}")
            } else {
                format!("{mag:x}")
            }
        }
        Pres::Bin => {
            if spec.alt {
                prefix.push_str(if spec.upper { "0B" } else { "0b" });
            }
            format!("{mag:b}")
        }
        _ => mag.to_string(),
    };
    (prefix, digits)
}

/// The text of a floating-point argument by its presentation type: shortest digits for none,
/// fixed (`f`/`F`, precision 6 by default), exponent (`e`/`E`) and general (`g`/`G`, and a bare
/// precision) forms. Non-finite values are `nan`, `inf` (upper case for `F E G`). Returns the
/// sign text and the body.
fn float_parts(value: f64, shortest: &str, spec: &Spec) -> (String, String) {
    let sign = if value.is_sign_negative() {
        "-"
    } else {
        match spec.sign {
            Sign::Plus => "+",
            Sign::Space => " ",
            _ => "",
        }
    };
    let upper = spec.upper;
    let body = if value.is_nan() || value.is_infinite() {
        let t = if value.is_nan() { "nan" } else { "inf" };
        if upper {
            t.to_uppercase()
        } else {
            t.to_string()
        }
    } else {
        match spec.ty {
            Pres::Fixed => format!("{:.*}", spec.precision.unwrap_or(6), value.abs()),
            Pres::Exp => exp_text(value, spec.precision.unwrap_or(6), upper),
            Pres::General => general_text(value, spec.precision.unwrap_or(6), upper),
            _ => match spec.precision {
                Some(p) => general_text(value, p, false),
                None => shortest.strip_prefix('-').unwrap_or(shortest).to_string(),
            },
        }
    };
    (sign.to_string(), body)
}

/// The kind of an argument of [`fmt_runtime`] and what a spec needs to format it (SHIM-B9, BUG-87).
pub enum ArgKind {
    /// A string or other text: its [`FmtArg::escaped`] form.
    Text,
    /// A character: text, or its code as an integer.
    Char(char),
    Bool(bool),
    /// An integer: sign and magnitude.
    Int {
        signed: bool,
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
                ArgKind::Int { signed: true, neg: *self < 0, mag: u128::from(self.unsigned_abs()) }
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
                ArgKind::Int { signed: false, neg: false, mag: u128::from(*self) }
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
            signed: true,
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
            signed: false,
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
        ArgKind::Char(*self)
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

impl<const N: usize> FmtArg for crate::tr_strbuf::tr_strbuf<N> {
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

/// The `{fmt}` text of a byte (`static_cast<Char>(abs_value)` of the `c` type on an integer).
fn byte_text(b: u8) -> String {
    super::strings::bescape(&[b])
}

fn unsupported() -> ! {
    fail!("unsupported format specifier (not implemented by the shim)")
}

/// An argument formatted by its spec (width and precision already resolved).
fn format_arg(arg: &dyn FmtArg, spec: &Spec) -> String {
    let kind = arg.kind();
    // `?`, hexfloat and `#` on a float are valid in fmt; the shim does not render them.
    let is_float = matches!(kind, ArgKind::Float { .. });
    // fmt: check_char_specs runs before anything is written, so `{a:#?}` on a char is an error, not `?` output
    if let ArgKind::Char(_) = kind {
        if matches!(spec.ty, Pres::None | Pres::Chr | Pres::Debug)
            && (spec.align == Align::Numeric || spec.sign != Sign::None || spec.alt)
        {
            fail!("invalid format specifier for char");
        }
    }
    if spec.ty == Pres::Debug || spec.ty == Pres::HexFloat || (is_float && spec.alt) {
        unsupported();
    }
    match kind {
        ArgKind::Text => apply_text(arg.escaped(), spec),
        ArgKind::Char(c) => {
            // fmt: check_char_specs (its error is raised above)
            if matches!(spec.ty, Pres::None | Pres::Chr) {
                apply_char(&arg.escaped(), spec)
            } else {
                // formatted as `unsigned char`
                let (p, d) = int_parts(false, u128::from(c as u32), spec);
                apply_number(&p, &d, spec, true)
            }
        }
        ArgKind::Bool(b) => match spec.ty {
            Pres::None | Pres::Str => apply_text(arg.escaped(), spec),
            _ => {
                let (p, d) = int_parts(false, u128::from(b), spec);
                apply_number(&p, &d, spec, true)
            }
        },
        ArgKind::Int { neg, mag, .. } => {
            if spec.ty == Pres::Chr {
                // static_cast<Char>(abs_value): one byte
                return apply_char(&byte_text(mag as u8), spec);
            }
            let (p, d) = int_parts(neg, mag, spec);
            apply_number(&p, &d, spec, true)
        }
        ArgKind::Float { value, shortest } => {
            let (p, d) = float_parts(value, &shortest, spec);
            apply_number(&p, &d, spec, value.is_finite())
        }
    }
}

fn find_arg<'a, 'b>(
    args: &'a [(&'b str, &'b dyn FmtArg)],
    id: &ArgId,
) -> Option<&'a (&'b str, &'b dyn FmtArg)> {
    match id {
        ArgId::Index(i) => args.get(*i),
        ArgId::Name(n) => args.iter().find(|(name, _)| name == n),
    }
}

// third-party/fmt/include/fmt/format.h:3711-3722
//| FMT_CONSTEXPR void handle_dynamic_spec(
//|     arg_id_kind kind, int& value,
//|     const arg_ref<typename Context::char_type>& ref, Context& ctx) {
//|   if (kind == arg_id_kind::none) return;
//|   auto arg =
//|       kind == arg_id_kind::index ? ctx.arg(ref.index) : ctx.arg(ref.name);
//|   if (!arg) report_error("argument not found");
//|   unsigned long long result = arg.visit(dynamic_spec_getter());
//|   if (result > to_unsigned(max_value<int>()))
//|     report_error("width/precision is out of range");
fn handle_dynamic_spec(r: &DynRef, args: &[(&str, &dyn FmtArg)]) -> Option<usize> {
    let id = match r {
        DynRef::None => return None,
        DynRef::Index(i) => ArgId::Index(*i),
        DynRef::Name(n) => ArgId::Name(n.clone()),
    };
    let Some(arg) = find_arg(args, &id) else {
        fail!("argument not found")
    };
    match arg.1.kind() {
        ArgKind::Int { neg, mag, .. } => {
            if neg || mag > i32::MAX as u128 {
                fail!("width/precision is out of range");
            }
            Some(mag as usize)
        }
        _ => fail!("width/precision is not integer"),
    }
}

/// `on_format_specs`: parses the spec of the argument `arg_id` and formats it; returns the
/// position where the spec ended.
fn on_format_specs(
    f: &[char],
    arg_id: &ArgId,
    begin: usize,
    ctx: &mut ParseCtx,
    args: &[(&str, &dyn FmtArg)],
    out: &mut String,
) -> usize {
    let Some(arg) = find_arg(args, arg_id) else {
        fail!("argument not found")
    };
    let mut specs = Spec::new();
    let end = parse_format_specs(f, begin, f.len(), &mut specs, ctx, Ty::of(&arg.1.kind()));
    if let Some(w) = handle_dynamic_spec(&specs.width_ref, args) {
        specs.width = w;
    }
    if let Some(p) = handle_dynamic_spec(&specs.precision_ref, args) {
        specs.precision = Some(p);
    }
    out.push_str(&format_arg(arg.1, &specs));
    end
}

// third-party/fmt/include/fmt/base.h:1608-1652
//|   ++begin;
//|   if (begin == end) {
//|     handler.on_error("invalid format string");
//|     return end;
//|   }
//|   int arg_id = 0;
//|   switch (*begin) {
//|   case '}':
//|     handler.on_replacement_field(handler.on_arg_id(), begin);
//|     return begin + 1;
//|   case '{': handler.on_text(begin, begin + 1); return begin + 1;
//|   case ':': arg_id = handler.on_arg_id(); break;
//|   default:  {
//|     ...
//|     begin = parse_arg_id(begin, end, adapter);
//|     arg_id = adapter.arg_id;
//|     Char c = begin != end ? *begin : Char();
//|     if (c == '}') {
//|       handler.on_replacement_field(arg_id, begin);
//|       return begin + 1;
//|     }
//|     if (c != ':') {
//|       handler.on_error("missing '}' in format string");
//|       return end;
//|     }
//|     break;
//|   }
//|   }
//|   begin = handler.on_format_specs(arg_id, begin + 1, end);
//|   if (begin == end || *begin != '}')
//|     return handler.on_error("unknown format specifier"), end;
//|   return begin + 1;
fn parse_replacement_field(
    f: &[char],
    mut begin: usize,
    ctx: &mut ParseCtx,
    args: &[(&str, &dyn FmtArg)],
    out: &mut String,
) -> usize {
    let end = f.len();
    begin += 1;
    if begin == end {
        fail!("invalid format string");
    }
    let arg_id;
    match f[begin] {
        '}' => {
            let id = ArgId::Index(ctx.next_arg_id());
            let Some(arg) = find_arg(args, &id) else {
                fail!("argument not found")
            };
            out.push_str(&format_arg(arg.1, &Spec::new()));
            return begin + 1;
        }
        '{' => {
            out.push('{');
            return begin + 1;
        }
        ':' => arg_id = ArgId::Index(ctx.next_arg_id()),
        _ => {
            let (b, id) = parse_arg_id(f, begin, end);
            begin = b;
            // `on_arg_id(id)` / `on_arg_id(name)`: a name is looked up at once, an index later
            match &id {
                ArgId::Index(_) => ctx.check_arg_index(),
                ArgId::Name(_) => {
                    ctx.check_arg_name();
                    if find_arg(args, &id).is_none() {
                        fail!("argument not found");
                    }
                }
            }
            let c = if begin != end { f[begin] } else { '\0' };
            if c == '}' {
                let Some(arg) = find_arg(args, &id) else {
                    fail!("argument not found")
                };
                out.push_str(&format_arg(arg.1, &Spec::new()));
                return begin + 1;
            }
            if c != ':' {
                fail!("missing '}' in format string");
            }
            arg_id = id;
        }
    }
    begin = on_format_specs(f, &arg_id, begin + 1, ctx, args, out);
    if begin == end || f[begin] != '}' {
        fail!("unknown format specifier");
    }
    begin + 1
}

/// `fmt::format(fmt::runtime(s), fmt::arg("n", v), ...)`: a port of fmt's `parse_format_string` /
/// `parse_replacement_field` / `parse_format_specs`. Supports `{name}`, `{name:spec}`, `{}`,
/// `{N}` (automatic and manual indexing as fmt, not mixed), `{{` / `}}`, nested `{}` / `{N}` /
/// `{name}` widths and precisions, and the full spec grammar: fill, align, sign (`+`, space),
/// `#` (integers), `0`, width (display columns), precision, `L` (C locale), and the types
/// `d o x X b B c s` (integers, bool, char), `f F e E g G` (floats); a spec fmt rejects panics
/// with fmt's message, as fmt throws `format_error`. Not rendered (panic `unsupported format
/// specifier`): `?`, `a A`, `#` on a float.
// [deviation: shim.fmt.001] spec grammar parsed as fmt, a few forms not rendered: see DEVIATIONS.md
pub fn fmt_runtime(fmt: &[u8], args: &[(&str, &dyn FmtArg)]) -> Vec<u8> {
    let f: Vec<char> = super::strings::bescape(fmt).chars().collect();
    let end = f.len();
    let mut out = String::new();
    let mut ctx = ParseCtx { next_arg_id: 0 };
    let mut p = 0usize;
    // third-party/fmt/include/fmt/base.h:1651-1668 (parse_format_string)
    //|   while (p != end) {
    //|     auto c = *p++;
    //|     if (c == '{') {
    //|       handler.on_text(begin, p - 1);
    //|       begin = p = parse_replacement_field(p - 1, end, handler);
    //|     } else if (c == '}') {
    //|       if (p == end || *p != '}')
    //|         return handler.on_error("unmatched '}' in format string");
    while p != end {
        let c = f[p];
        p += 1;
        if c == '{' {
            p = parse_replacement_field(&f, p - 1, &mut ctx, args, &mut out);
        } else if c == '}' {
            if p == end || f[p] != '}' {
                fail!("unmatched '}' in format string");
            }
            out.push('}');
            p += 1;
        } else {
            out.push(c);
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
    #[allow(clippy::approx_constant)] // RS-18: 3.14159 is a formatting-test input, not a use of pi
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
        let r = format_to_n(&mut buf[..], 4, format_args!("ab{}", 12345));
        assert_eq!(r.size, 7);
        assert_eq!(&buf[..5], b"ab12\xAA");
        // SAFETY: both pointers derive from buf.
        assert_eq!(unsafe { r.out.offset_from(buf.as_ptr()) }, 4);
        let mut cbuf = [0i8; 8];
        let r2 = format_to_n(&mut cbuf[..], 8, format_args!("xyz"));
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

    /// The text `fmt_runtime` gives for `f` with the three arg sets of b67_sh_fmt_runtime_specs
    /// (0: a=12345i64 s="héllo" n=-3.5; 1: a="text" s="x" n=7u8; 2: a='c' s=true n=0.1f32), or
    /// `PANIC <message>`.
    fn rt(f: &str, set: usize) -> String {
        let r = std::panic::catch_unwind(|| match set {
            0 => fmt_runtime(
                f.as_bytes(),
                &[("a", &12345i64), ("s", &"h\u{e9}llo"), ("n", &-3.5f64)],
            ),
            1 => fmt_runtime(
                f.as_bytes(),
                &[("a", &"text"), ("s", &String::from("x")), ("n", &7u8)],
            ),
            _ => fmt_runtime(f.as_bytes(), &[("a", &'c'), ("s", &true), ("n", &0.1f32)]),
        });
        match r {
            Ok(v) => String::from_utf8(v).unwrap(),
            Err(e) => format!(
                "PANIC {}",
                e.downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default()
            ),
        }
    }

    /// BUG-87 (q): the argument id of a field is parsed as fmt's `parse_arg_id` /
    /// `parse_replacement_field`. Expected texts printed by real {fmt} 12.1.0
    /// (docs/audit/batches/B92/bug87_fmt_cases.cpp).
    #[test]
    fn runtime_field_id_errors_are_fmts() {
        let ifs = "PANIC fmt_runtime: invalid format string";
        let missing = "PANIC fmt_runtime: missing '}' in format string";
        let nf = "PANIC fmt_runtime: argument not found";
        let unk = "PANIC fmt_runtime: unknown format specifier";
        for set in 0..3 {
            for (f, want) in [
                ("{0a}", ifs),
                ("{01}", ifs),
                ("{0", ifs),
                ("{zz", nf),
                ("{a:", unk),
                ("{a:>5", unk),
                ("{:", unk),
                ("{a b}", missing),
                ("{a-b}", missing),
                ("{a{}", missing),
                ("{a:{0a}}", ifs),
                ("{a:{ }}", ifs),
            ] {
                assert_eq!(rt(f, set), want, "{f} set {set}");
            }
        }
        // index and automatic numbering are not mixed
        let auto = "PANIC fmt_runtime: cannot switch from automatic to manual argument indexing";
        let manual = "PANIC fmt_runtime: cannot switch from manual to automatic argument indexing";
        assert_eq!(rt("{}{0}", 0), auto);
        assert_eq!(rt("{a}{}", 0), manual);
        assert_eq!(rt("{:{1}}", 0), auto);
        assert_eq!(rt("{0}{1}", 0), "12345h\u{e9}llo");
    }

    /// BUG-87 (r): specs fmt rejects, now rejected with fmt's message (printed by real {fmt}).
    #[test]
    fn runtime_rejects_what_fmt_rejects() {
        let spec = "PANIC fmt_runtime: invalid format specifier";
        let num = "PANIC fmt_runtime: format specifier requires numeric argument";
        let chr = "PANIC fmt_runtime: invalid format specifier for char";
        let ifs = "PANIC fmt_runtime: invalid format string";
        let unk = "PANIC fmt_runtime: unknown format specifier";
        for (f, set, want) in [
            ("{a:00}", 0, spec),
            ("{a:00}", 1, num),
            ("{a:00}", 2, spec),
            ("{a:5.}", 0, spec),
            ("{a:5.}", 1, ifs),
            ("{a:5.}", 2, spec),
            ("{a:08}", 1, num),
            ("{a:08}", 2, chr),
            ("{a:0}", 2, chr),
            ("{:08}", 2, chr),
            ("{a:x5}", 0, unk),
            ("{a:x5}", 1, spec),
            ("{a:x}", 1, spec),
            ("{a:s}", 0, spec),
            ("{a:c}", 1, spec),
            ("{s:L}", 0, spec),
            ("{a:+}", 1, spec),
            ("{a:+}", 2, spec),
            ("{n:+}", 1, spec),
            ("{s:+}", 2, spec),
            ("{a:#}", 1, spec),
            ("{a:#}", 2, chr),
            ("{a:#?}", 2, chr),
            ("{a:0?}", 2, chr),
            ("{a:+?}", 2, spec),
            (
                "{a:.00000000003}",
                1,
                "PANIC fmt_runtime: number is too big",
            ),
            (
                "{n:.00000000003}",
                0,
                "PANIC fmt_runtime: number is too big",
            ),
            ("{a:z}", 0, spec),
            ("{a:.x}", 0, spec),
            ("{a:.x}", 1, ifs),
        ] {
            assert_eq!(rt(f, set), want, "{f} set {set}");
        }
    }

    /// BUG-87 (s): what fmt accepts besides the above: the character as an integer (`x` on a char
    /// prints its code), `c` on an integer, sign, `#`, zero fill after sign and prefix, and
    /// widths and precisions taken from arguments (printed by real {fmt}).
    #[test]
    fn runtime_accepts_what_fmt_accepts() {
        for (f, set, want) in [
            ("{a:x}", 0, "3039"),
            ("{a:x}", 2, "63"),
            ("{a:c}", 0, "9"),
            ("{a:c}", 2, "c"),
            ("{a:+}", 0, "+12345"),
            ("{a: }", 0, " 12345"),
            ("{n:+}", 2, "+0.1"),
            ("{a:+08}", 0, "+0012345"),
            ("{n:+08}", 0, "-00003.5"),
            ("{n:+.2f}", 2, "+0.10"),
            ("{a:#x}", 0, "0x3039"),
            ("{a:#X}", 0, "0X3039"),
            ("{a:#o}", 0, "030071"),
            ("{a:#b}", 0, "0b11000000111001"),
            ("{a:#08x}", 0, "0x003039"),
            ("{a:#08x}", 2, "0x000063"),
            ("{a:L}", 0, "12345"),
            ("{a:s}", 1, "text"),
            ("{s:s}", 2, "true"),
            ("{a:{n}}", 1, "text   "),
            ("{0:{2}}", 1, "text   "),
            ("{a:.{n}}", 1, "text"),
            ("{a:}", 0, "12345"),
        ] {
            assert_eq!(rt(f, set), want, "{f} set {set}");
        }
        assert_eq!(rt("{n:{a}}", 0).trim_start(), "-3.5");
        assert_eq!(rt("{n:{a}}", 0).len(), 12345);
        let not_int = "PANIC fmt_runtime: width/precision is not integer";
        assert_eq!(rt("{a:{n}}", 0), not_int);
        assert_eq!(rt("{:{}}", 0), not_int);
    }

    /// BUG-87 (i): `%Ez`/`%Oz` on the `std::tm` path of `fmt::gmtime` are `+00:00` ({fmt}
    /// chrono.h write_utc_offset; expectation printed by real {fmt} for
    /// `fmt::format("{:%Ez}", fmt::gmtime(t))`); `%%Ez` stays `%Ez`; `%z` is `+0000`, `%Z` `GMT`.
    #[test]
    fn strftime_gmt_ez_oz() {
        for t in [0i64, 290_088_000, 1_700_000_000] {
            assert_eq!(fmt_strftime_gmt("%Ez", t), b"+00:00");
            assert_eq!(fmt_strftime_gmt("%Oz", t), b"+00:00");
            assert_eq!(fmt_strftime_gmt("%%Ez", t), b"%Ez");
            assert_eq!(fmt_strftime_gmt("%%Oz", t), b"%Oz");
            assert_eq!(fmt_strftime_gmt("%Ez%Oz", t), b"+00:00+00:00");
            assert_eq!(fmt_strftime_gmt("%z", t), b"+0000");
            assert_eq!(fmt_strftime_gmt("%Z", t), b"GMT");
        }
        assert_eq!(
            fmt_strftime_gmt("%FT%T%Ez", 290_088_000),
            b"1979-03-12T12:00:00+00:00"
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
