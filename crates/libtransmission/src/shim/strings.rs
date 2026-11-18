//! Strings as bytes (RULEBOOK R4.15, section 11).

use std::ffi::CStr;
use std::fmt;
use std::os::raw::c_char;

/// `"lit"sv`: a `&'static [u8]`.
#[macro_export]
macro_rules! sv {
    ($s:expr) => {
        $s.as_bytes()
    };
}

const ESC_BASE: u32 = 0x10FF00;

/// Display for byte strings (D-031): valid UTF-8 verbatim, except that every byte of an
/// invalid sequence, and of a genuine U+10FF00..U+10FFFF character, is written as the
/// private-use character U+10FF00+byte. [`bdecode`] (used by `bformat!` etc.) restores the
/// bytes. Width, fill, alignment and precision are honoured as for `str`.
pub struct B<'a>(pub &'a [u8]);

/// The lossless escaped text for `bytes` (what `B`'s Display writes).
// [deviation: shim.001] SHIM-B10 (BUG-50b): plane-16 argument text is escaped (see __besc)
pub fn bescape(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let esc = |out: &mut String, bs: &[u8]| {
        for &b in bs {
            out.push(char::from_u32(ESC_BASE + b as u32).expect("valid scalar"));
        }
    };
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars() {
            if (c as u32) >= ESC_BASE {
                let mut buf = [0u8; 4];
                esc(&mut out, c.encode_utf8(&mut buf).as_bytes());
            } else {
                out.push(c);
            }
        }
        esc(&mut out, chunk.invalid());
    }
    out
}

/// Decodes text containing U+10FF00+byte escapes back to the original bytes.
pub fn bdecode(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for c in s.chars() {
        let u = c as u32;
        if u >= ESC_BASE {
            out.push((u - ESC_BASE) as u8);
        } else {
            let mut buf = [0u8; 4];
            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        }
    }
    out
}

impl fmt::Display for B<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&bescape(self.0))
    }
}

impl fmt::Debug for B<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*String::from_utf8_lossy(self.0), f)
    }
}

/// Marker for types whose `Display` already writes [`bescape`]d text (through [`B`]):
/// `bformat!` and friends pass them through instead of escaping them twice (SHIM-B10).
pub trait BEscaped {}

impl BEscaped for B<'_> {}
impl<T: BEscaped + ?Sized> BEscaped for &T {}
impl<const N: usize> BEscaped for crate::tr_strbuf::tr_strbuf<u8, N> {}

/// The argument adapters of `bformat!` (SHIM-B10): every explicit argument is wrapped, so that
/// the only U+10FF00..=U+10FFFF characters [`bdecode`] sees are escapes made by [`bescape`].
/// A [`BEscaped`] argument passes through unchanged, a number is passed by value (its text is
/// ASCII; this keeps `{:w$}` / `{:.*}` width and precision arguments `usize`), and any other
/// argument has its output escaped. Selected by autoref specialisation: `(&Wrap(&x)).__besc()`.
#[doc(hidden)]
pub mod __besc {
    use super::{bescape, BEscaped, ESC_BASE};
    use std::fmt;

    pub struct Wrap<'a, T: ?Sized>(pub &'a T);
    pub struct Pass<'a, T: ?Sized>(&'a T);
    pub struct Esc<'a, T: ?Sized>(&'a T);

    pub trait ViaPass {
        type Out;
        fn __besc(&self) -> Self::Out;
    }
    impl<'a, T: BEscaped + ?Sized> ViaPass for Wrap<'a, T> {
        type Out = Pass<'a, T>;
        fn __besc(&self) -> Pass<'a, T> {
            Pass(self.0)
        }
    }
    /// Primitive numbers: their formatted text never needs escaping.
    pub trait Num: Copy {}
    macro_rules! num {
        ($($t:ty)*) => {$( impl Num for $t {} )*};
    }
    num!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64);

    pub trait ViaNum {
        type Out;
        fn __besc(&self) -> Self::Out;
    }
    impl<T: Num> ViaNum for Wrap<'_, T> {
        type Out = T;
        fn __besc(&self) -> T {
            *self.0
        }
    }
    pub trait ViaEsc {
        type Out;
        fn __besc(&self) -> Self::Out;
    }
    impl<'a, T: ?Sized> ViaEsc for &Wrap<'a, T> {
        type Out = Esc<'a, T>;
        fn __besc(&self) -> Esc<'a, T> {
            Esc(self.0)
        }
    }

    /// Writes `plain` escaped. Without escapes needed (every char below U+10FF00) the value is
    /// formatted as is, so the output is unchanged; otherwise width and precision count the
    /// characters of `plain`, as for a string.
    fn write_escaped(
        f: &mut fmt::Formatter<'_>,
        plain: &str,
        direct: impl FnOnce(&mut fmt::Formatter<'_>) -> fmt::Result,
    ) -> fmt::Result {
        if !plain.chars().any(|c| c as u32 >= ESC_BASE) {
            return direct(f);
        }
        let text: String = match f.precision() {
            Some(p) => plain.chars().take(p).collect(),
            None => plain.to_string(),
        };
        let len = text.chars().count();
        let pad = f.width().unwrap_or(0).saturating_sub(len);
        let (l, r) = match f.align() {
            Some(fmt::Alignment::Right) => (pad, 0),
            Some(fmt::Alignment::Center) => (pad / 2, pad - pad / 2),
            _ => (0, pad),
        };
        let fill = f.fill().to_string();
        f.write_str(&fill.repeat(l))?;
        f.write_str(&bescape(text.as_bytes()))?;
        f.write_str(&fill.repeat(r))
    }

    impl<T: fmt::Display + ?Sized> fmt::Display for Esc<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write_escaped(f, &self.0.to_string(), |f| fmt::Display::fmt(self.0, f))
        }
    }
    impl<T: fmt::Debug + ?Sized> fmt::Debug for Esc<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write_escaped(f, &format!("{:?}", self.0), |f| fmt::Debug::fmt(self.0, f))
        }
    }

    macro_rules! forward {
        ($ty:ident: $($tr:ident)*) => {$(
            impl<T: fmt::$tr + ?Sized> fmt::$tr for $ty<'_, T> {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    fmt::$tr::fmt(self.0, f)
                }
            }
        )*};
    }
    // Number forms write ASCII only: nothing to escape.
    forward!(Esc: LowerHex UpperHex Octal Binary LowerExp UpperExp Pointer);
    forward!(Pass: Display Debug LowerHex UpperHex Octal Binary LowerExp UpperExp Pointer);
}

/// Wraps each explicit argument of a `format!` argument list in the `__besc` adapter and calls
/// `$mac!` (`format`) with the result. Internal to `bformat!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __bformat_args {
    ([$($acc:tt)*]) => { ::std::format!($($acc)*) };
    ([$($acc:tt)*] $name:ident = $e:expr $(, $($rest:tt)*)?) => {
        $crate::__bformat_args!([$($acc)* , $name = (&$crate::shim::strings::__besc::Wrap(&$e)).__besc()] $($($rest)*)?)
    };
    ([$($acc:tt)*] $e:expr $(, $($rest:tt)*)?) => {
        $crate::__bformat_args!([$($acc)* , (&$crate::shim::strings::__besc::Wrap(&$e)).__besc()] $($($rest)*)?)
    };
}

/// `fmt::format(...)` -> byte-exact `Vec<u8>`. Each explicit argument's output is escaped
/// (unless it is [`BEscaped`]), so the result is the exact bytes of every argument (SHIM-B10).
#[macro_export]
macro_rules! bformat {
    ($fmt:expr $(,)?) => { $crate::shim::strings::bdecode(&::std::format!($fmt)) };
    ($fmt:expr, $($args:tt)+) => {{
        #[allow(unused_imports)]
        use $crate::shim::strings::__besc::{ViaEsc as _, ViaNum as _, ViaPass as _};
        $crate::shim::strings::bdecode(&$crate::__bformat_args!([$fmt] $($args)+))
    }};
}

/// `fmt::format_to(back_inserter(buf), ...)`: appends to a `Vec<u8>`.
#[macro_export]
macro_rules! bwrite {
    ($v:expr, $($t:tt)*) => {
        $v.extend_from_slice(&$crate::bformat!($($t)*))
    };
}

/// `fmt::print(...)`: byte-exact to stdout.
#[macro_export]
macro_rules! bprint {
    ($($t:tt)*) => {{
        $crate::shim::strings::c_stdout_write(&$crate::bformat!($($t)*));
    }};
}

/// `fmt::print(stderr, ...)`: byte-exact to stderr.
#[macro_export]
macro_rules! beprint {
    ($($t:tt)*) => {{
        $crate::shim::strings::c_stderr_write(&$crate::bformat!($($t)*));
    }};
}

/// `std::string_view{c_str}`. A null pointer gives the empty view (upstream: undefined).
///
/// # Safety
/// `p` is null or points to a NUL-terminated string that outlives every use of the result.
pub unsafe fn cstr_to_sv(p: *const c_char) -> &'static [u8] {
    if p.is_null() {
        return b"";
    }
    // SAFETY: caller guarantees NUL termination and lifetime.
    CStr::from_ptr(p).to_bytes()
}

/// A NUL-terminated copy of a byte string (`s.c_str()`); must outlive the pointer use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CStrTemp(Vec<u8>);

impl CStrTemp {
    pub fn as_ptr(&self) -> *const c_char {
        self.0.as_ptr() as *const c_char
    }
    /// The bytes without the trailing NUL.
    pub fn to_bytes(&self) -> &[u8] {
        &self.0[..self.0.len() - 1]
    }
}

pub fn c_str(s: &[u8]) -> CStrTemp {
    let mut v = Vec::with_capacity(s.len() + 1);
    v.extend_from_slice(s);
    v.push(0);
    CStrTemp(v)
}

/// `x.c_str()` as a method on byte strings and vectors.
pub trait HasCStr {
    fn c_str(&self) -> CStrTemp;
}

impl HasCStr for [u8] {
    fn c_str(&self) -> CStrTemp {
        c_str(self)
    }
}

impl HasCStr for Vec<u8> {
    fn c_str(&self) -> CStrTemp {
        c_str(self)
    }
}

/// What `sv.find(x)` accepts: a byte or a byte string.
pub trait SvNeedle {
    fn find_in(&self, hay: &[u8]) -> Option<usize>;
    fn is_prefix_of(&self, hay: &[u8]) -> bool;
    fn is_suffix_of(&self, hay: &[u8]) -> bool;
}

impl SvNeedle for u8 {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        hay.iter().position(|b| b == self)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.first() == Some(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.last() == Some(self)
    }
}

impl SvNeedle for [u8] {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        if self.is_empty() {
            return Some(0);
        }
        hay.windows(self.len()).position(|w| w == self)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.starts_with(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.ends_with(self)
    }
}

impl<const N: usize> SvNeedle for [u8; N] {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        self[..].find_in(hay)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.starts_with(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.ends_with(self)
    }
}

impl SvNeedle for Vec<u8> {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        self[..].find_in(hay)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.starts_with(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.ends_with(self)
    }
}

impl<T: SvNeedle + ?Sized> SvNeedle for &T {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        (**self).find_in(hay)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        (**self).is_prefix_of(hay)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        (**self).is_suffix_of(hay)
    }
}

/// `sv.find(x)`: the position, or `usize::MAX` (`npos`).
pub fn sv_find<N: SvNeedle + ?Sized>(sv: &[u8], needle: &N) -> usize {
    needle.find_in(sv).unwrap_or(usize::MAX)
}

pub fn sv_starts_with<N: SvNeedle + ?Sized>(sv: &[u8], needle: &N) -> bool {
    needle.is_prefix_of(sv)
}

pub fn sv_ends_with<N: SvNeedle + ?Sized>(sv: &[u8], needle: &N) -> bool {
    needle.is_suffix_of(sv)
}

/// `std::string_view::npos`.
pub const SV_NPOS: usize = usize::MAX;

/// `sv.find_first_of(chars)`: index of the first byte of `sv` that is in `chars`, or `npos`.
pub fn sv_find_first_of(sv: &[u8], chars: &[u8]) -> usize {
    sv.iter().position(|b| chars.contains(b)).unwrap_or(SV_NPOS)
}

/// `sv.find_first_not_of(chars)`: index of the first byte of `sv` that is not in `chars`, or `npos`.
pub fn sv_find_first_not_of(sv: &[u8], chars: &[u8]) -> usize {
    sv.iter()
        .position(|b| !chars.contains(b))
        .unwrap_or(SV_NPOS)
}

/// `sv.find_last_of(chars)`: index of the last byte of `sv` that is in `chars`, or `npos`.
pub fn sv_find_last_of(sv: &[u8], chars: &[u8]) -> usize {
    sv.iter()
        .rposition(|b| chars.contains(b))
        .unwrap_or(SV_NPOS)
}

/// `sv.find_last_not_of(chars)`: index of the last byte of `sv` that is not in `chars`, or `npos`.
pub fn sv_find_last_not_of(sv: &[u8], chars: &[u8]) -> usize {
    sv.iter()
        .rposition(|b| !chars.contains(b))
        .unwrap_or(SV_NPOS)
}

extern "C" {
    #[cfg_attr(target_os = "macos", link_name = "__stdoutp")]
    static stdout: *mut libc::FILE;
    #[cfg_attr(target_os = "macos", link_name = "__stderrp")]
    static stderr: *mut libc::FILE;
}

static OUTPUT_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The C `stdout` stream (`FILE*`); `fflush(stdout)` and `fputc(.., stdout)` in the CLIs use it.
pub fn c_stdout_stream() -> *mut libc::FILE {
    // SAFETY: reading the C `stdout` global is sound; the stream is never closed here.
    unsafe { stdout }
}

/// `fflush(stdout)`; a failure is ignored here and surfaces through `output_exit_code`.
pub fn c_stdout_flush() {
    let _ = c_stdout_write_impl(true, b"");
}

/// The C `stderr` stream (`FILE*`), for code that holds a `FILE*` log stream and compares it with stderr.
pub fn c_stderr_stream() -> *mut libc::FILE {
    // SAFETY: reading the C `stderr` global is sound; the stream is never closed here.
    unsafe { stderr }
}

fn failed_write_error() -> std::io::Error {
    OUTPUT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
    let e = std::io::Error::last_os_error();
    if e.raw_os_error() == Some(0) {
        std::io::Error::other("write failed")
    } else {
        e
    }
}

/// Writes `bytes` to stderr through `std::io` (unbuffered, like C `stderr`, so it keeps its place
/// among the C-stdio `stderr` writers: D-045). A failed write or flush is an `io::Error` (SHIM-B11).
fn std_stderr_write(bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut e = std::io::stderr().lock();
    let r = e.write_all(bytes).and_then(|()| e.flush());
    if r.is_err() {
        OUTPUT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    r
}

/// Writes `bytes` through the C stdio `stdout` stream (D-045): `libc::fwrite`, so that output
/// interleaves with `printf`/`fputc`/`fflush` of the callers that still use C stdio (`show`).
/// With `flush`, also `fflush`. A short write, a failed flush or a set `ferror` is an `io::Error`.
fn c_stdout_write_impl(flush: bool, bytes: &[u8]) -> std::io::Result<()> {
    let stream = c_stdout_stream();
    // SAFETY: `bytes` is valid for `bytes.len()` reads; `stream` is the process's valid `FILE*`.
    let ok = unsafe {
        (bytes.is_empty()
            || libc::fwrite(bytes.as_ptr().cast(), 1, bytes.len(), stream) == bytes.len())
            && (!flush || libc::fflush(stream) == 0)
            && libc::ferror(stream) == 0
    };
    if ok {
        return Ok(());
    }
    Err(failed_write_error())
}

fn c_stdio_write(err: bool, flush: bool, bytes: &[u8]) -> std::io::Result<()> {
    if err {
        std_stderr_write(bytes)
    } else {
        c_stdout_write_impl(flush, bytes)
    }
}

/// Records a failed write to an output stream for [`output_exit_code`] (D-1612), for writers
/// that do not go through this module (e.g. `fwrite` to a log `FILE*`).
pub fn note_output_failure() {
    OUTPUT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// `fmt::print` to C `stdout` (D-045). Failures are remembered for [`output_exit_code`].
pub fn c_stdout_write(bytes: &[u8]) {
    let _ = c_stdio_write(false, false, bytes);
}

/// `fmt::print(stderr, ...)` to C `stderr` (D-045).
pub fn c_stderr_write(bytes: &[u8]) {
    let _ = c_stdio_write(true, false, bytes);
}

/// `fmt::print` to C `stdout`, flushed, reporting failures (SHIM-B11).
pub fn try_c_stdout_write(bytes: &[u8]) -> std::io::Result<()> {
    c_stdio_write(false, true, bytes)
}

/// `fmt::print(stderr, ...)` to C `stderr`, reporting failures (SHIM-B11).
pub fn try_c_stderr_write(bytes: &[u8]) -> std::io::Result<()> {
    c_stdio_write(true, true, bytes)
}

/// Exit status for a CLI: flushes stdout and, when any write to stdout/stderr failed (also
/// through the infallible writers/`bprint!`), turns a success code into `EXIT_FAILURE`, as the
/// uncaught `system_error` of upstream's `fmt::print` does (SHIM-B11).
pub fn output_exit_code(code: i32) -> i32 {
    let flushed = c_stdio_write(false, true, b"").is_ok();
    if code == 0 && (!flushed || OUTPUT_FAILED.load(std::sync::atomic::Ordering::Relaxed)) {
        libc::EXIT_FAILURE
    } else {
        code
    }
}

#[cfg(test)]
mod write_tests {
    use super::*;

    const CHILD: &str = "C10_B11_CHILD";

    #[test]
    fn b11_child() {
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        c_stderr_write(b"hello");
        let code = output_exit_code(0);
        std::process::exit(if code != 0 && try_c_stderr_write(b"x").is_err() {
            3
        } else {
            4
        });
    }

    #[test]
    fn full_device_write_is_an_error() {
        // SHIM-B11: stderr on /dev/full must surface ENOSPC and a non-zero exit code.
        let Ok(full) = std::fs::File::create("/dev/full") else {
            return; // no /dev/full on this host
        };
        let st = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "shim::strings::write_tests::b11_child",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .stderr(full)
            .status()
            .unwrap();
        assert_eq!(st.code(), Some(3));
    }

    #[test]
    fn writes_to_a_regular_file_succeed() {
        let dir = std::env::temp_dir().join(format!("c10-b50b-{}", std::process::id()));
        let f = std::fs::File::create(&dir).unwrap();
        let st = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "shim::strings::write_tests::b11_child",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .stderr(f)
            .status()
            .unwrap();
        let _ = std::fs::remove_file(&dir);
        // The child ends with exit 4 when every write succeeded.
        assert_eq!(st.code(), Some(4));
    }
}

/// `a >= b` for `std::string_view` (lexicographic by unsigned byte, `char_traits<char>::compare`) as a
/// `const fn`, since `PartialOrd` on slices is not usable in const contexts.
pub const fn sv_ge(a: &[u8], b: &[u8]) -> bool {
    let n = if a.len() < b.len() { a.len() } else { b.len() };
    let mut i = 0;
    while i < n {
        if a[i] != b[i] {
            return a[i] > b[i];
        }
        i += 1;
    }
    a.len() >= b.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sv_ge_matches_slice_ord() {
        let v: [&[u8]; 6] = [b"", b"a", b"ab", b"b", b"\xff", b"a\x00"];
        for a in v {
            for b in v {
                assert_eq!(sv_ge(a, b), a >= b, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn sv_macro_is_static_bytes() {
        let s: &'static [u8] = sv!("abc");
        assert_eq!(s, b"abc");
    }

    #[test]
    fn b_display_lossy_and_padding() {
        assert_eq!(format!("{}", B(b"abc")), "abc");
        assert_eq!(format!("{}", B(b"a\xffb")), "a\u{10FFFF}b");
        assert_eq!(format!("[{:<5}]", B(b"ab")), "[ab   ]");
        assert_eq!(format!("[{:>5}]", B(b"ab")), "[   ab]");
        let v: Vec<u8> = b"xyz".to_vec();
        assert_eq!(B(&v).to_string(), "xyz");
        assert_eq!(B(b"a\nb").to_string(), "a\nb");
    }

    #[test]
    fn c_strings() {
        let t = c_str(b"hello");
        // SAFETY: NUL-terminated copy owned by `t`.
        let back = unsafe { cstr_to_sv(t.as_ptr()) };
        assert_eq!(back, b"hello");
        assert_eq!(t.to_bytes(), b"hello");
        assert_eq!(b"hi".to_vec().c_str().to_bytes(), b"hi");
        assert_eq!(b"hi"[..].c_str().to_bytes(), b"hi");
        // SAFETY: null is allowed.
        assert_eq!(unsafe { cstr_to_sv(std::ptr::null()) }, b"");
    }

    #[test]
    fn find_starts_ends() {
        let s = b"hello world";
        assert_eq!(sv_find(s, b"world"), 6);
        assert_eq!(sv_find(s, b"xyz"), usize::MAX);
        assert_eq!(sv_find(s, &b' '), 5);
        assert_eq!(sv_find(s, &b"".to_vec()), 0);
        assert_eq!(sv_find(s, &b"hello world!"[..]), usize::MAX);
        assert!(sv_starts_with(s, b"hello"));
        assert!(!sv_starts_with(s, b"world"));
        assert!(sv_ends_with(s, b"world"));
        assert!(sv_ends_with(s, &b'd'));
        assert!(sv_starts_with(s, &b'h'));
        assert!(!sv_ends_with(b"", &b'd'));
    }

    #[test]
    fn sv_find_of_and_not_of() {
        let s = b"//a/b//";
        assert_eq!(sv_find_first_of(s, b"/"), 0);
        assert_eq!(sv_find_first_not_of(s, b"/"), 2);
        assert_eq!(sv_find_last_of(s, b"/"), 6);
        assert_eq!(sv_find_last_not_of(s, b"/"), 4);
        assert_eq!(sv_find_first_of(b"abc", b"xyz"), SV_NPOS);
        assert_eq!(sv_find_last_not_of(b"///", b"/"), SV_NPOS);
        assert_eq!(sv_find_first_not_of(b"", b"/"), SV_NPOS);
        assert_eq!(sv_find_last_of(b"a/b", b"/"), 1);
    }
}

#[cfg(test)]
mod bformat_tests {
    use super::*;

    #[test]
    fn roundtrip_random() {
        let mut x: u64 = 0x1234_5678_9abc_def1;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for _ in 0..2000 {
            let n = (next() % 40) as usize;
            let v: Vec<u8> = (0..n).map(|_| next() as u8).collect();
            assert_eq!(bformat!("{}", B(&v)), v);
            let mut out = b"ab".to_vec();
            bwrite!(out, "{}", B(&v));
            assert_eq!(&out[2..], &v[..]);
        }
    }

    #[test]
    fn invalid_and_private_use() {
        let mut v = b"a\xff\xc3".to_vec();
        v.extend("\u{10FF41}\u{e9}".as_bytes());
        v.extend([0xf4, 0x8f]);
        assert_eq!(bformat!("{}", B(&v)), v);
        assert_eq!(
            bformat!("<{}>", B("\u{10FF41}".as_bytes())),
            "<\u{10FF41}>".as_bytes()
        );
    }

    #[test]
    fn b10_plane16_text_is_kept() {
        // SHIM-B10: text outside B(...) that holds U+10FF00..=U+10FFFF must keep its bytes.
        assert_eq!(bformat!("{}", "\u{10FF41}"), "\u{10FF41}".as_bytes());
        let s = String::from("x\u{10FFFF}y");
        assert_eq!(bformat!("<{v}>", v = s), "<x\u{10FFFF}y>".as_bytes());
        assert_eq!(
            bformat!("[{:>4}]", "\u{10FF00}"),
            "[   \u{10FF00}]".as_bytes()
        );
        // Injective: different arguments give different bytes.
        assert_ne!(bformat!("{}", "\u{10FF41}"), bformat!("{}", "A"));
        assert_ne!(
            bformat!("{}{}", B(b"\xff"), "\u{10FFFF}"),
            bformat!("{}{}", "\u{10FFFF}", B(b"\xff"))
        );
        // B and the other escaped Display types keep their raw bytes.
        assert_eq!(bformat!("{}|{}", B(b"\xff"), "\u{e9}"), b"\xff|\xc3\xa9");
        let mut out = Vec::new();
        bwrite!(out, "{}", "\u{10FF41}");
        assert_eq!(out, "\u{10FF41}".as_bytes());
    }

    #[test]
    fn b10_plain_arguments_unchanged() {
        // Output for ordinary arguments is what format! writes.
        assert_eq!(bformat!("{:>5}|{:<3}|", "ab", 7), b"   ab|7  |");
        assert_eq!(
            bformat!("{:05.1}|{:x}|{:?}", 2.25, 255, "q"),
            b"002.2|ff|\"q\""
        );
        assert_eq!(bformat!("{0}{0}{n}", 1, n = "z",), b"11z");
        assert_eq!(bformat!("plain"), b"plain");
    }

    #[test]
    fn spec_and_mixed() {
        assert_eq!(
            bformat!("[{:>5}]", B("h\u{e9}".as_bytes())),
            "[   h\u{e9}]".as_bytes()
        );
        assert_eq!(bformat!("[{:*^6}]", B(b"ab")), b"[**ab**]");
        assert_eq!(bformat!("[{:.2}]", B(b"abcd")), b"[ab]");
        assert_eq!(
            bformat!("{}={:03}:{}", B(b"k\xff"), 7, B(b"v")),
            b"k\xff=007:v"
        );
    }
}
