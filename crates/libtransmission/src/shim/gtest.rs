//! googletest replacement (RULEBOOK section 9 and 11).
//!
//! All macros are `#[macro_export]`: usable unqualified in-crate (textual scope through
//! `#[macro_use] mod shim`, or the `use crate::*;` prelude) and as `libtransmission::NAME!`.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub use paste as __paste;

pub const LIBTRANSMISSION_TEST_ASSETS_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../upstream/tests/libtransmission/assets"
);
pub const UTILS_TEST_ASSETS_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../upstream/tests/utils/assets"
);

/// `::testing::UnitTest::GetInstance()->current_test_info()` result.
#[derive(Debug)]
pub struct TestInfo {
    suite: CString,
    name: CString,
}

impl TestInfo {
    /// `char const*` as a borrowed C string (`.to_bytes()` gives the `string_view`).
    pub fn test_suite_name(&self) -> &CStr {
        &self.suite
    }
    pub fn name(&self) -> &CStr {
        &self.name
    }
    pub fn suite_str(&self) -> &str {
        self.suite.to_str().unwrap_or("")
    }
    pub fn name_str(&self) -> &str {
        self.name.to_str().unwrap_or("")
    }
}

struct State {
    failures: Vec<String>,
    traces: Vec<String>,
    fatal: bool,
    info: &'static TestInfo,
}

thread_local! {
    // A stack: run_test may nest (a test of the runner itself).
    static STATE: RefCell<Vec<State>> = const { RefCell::new(Vec::new()) };
}

/// Failures reported on a helper thread (one with no test state, spawned by a test body) while
/// a test is running. `finish` takes them as failures of the test that ends next, so a helper
/// that joins before its test ends is reported by that test (RULEBOOK 1.4 item 29).
/// BUG-69: one lock for tests that change process-global log state (level, message queue). A test that
/// does so holds the guard for its whole body (the lock is poison-tolerant).
pub fn global_state_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

static HELPER_FAILURES: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Helper failures keyed by the owning test id (`Suite.name`), from `spawn`ed helpers.
static OWNED_FAILURES: Mutex<Option<HashMap<String, Vec<String>>>> = Mutex::new(None);
thread_local! {
    // The test a `spawn`ed helper thread belongs to.
    static HELPER_OWNER: RefCell<Option<String>> = const { RefCell::new(None) };
}
/// Tests between `begin` and `finish`, over all threads.
static ACTIVE_TESTS: AtomicUsize = AtomicUsize::new(0);

fn helper_failures() -> std::sync::MutexGuard<'static, Vec<String>> {
    HELPER_FAILURES.lock().unwrap_or_else(|e| e.into_inner())
}

fn owned_failures() -> std::sync::MutexGuard<'static, Option<HashMap<String, Vec<String>>>> {
    OWNED_FAILURES.lock().unwrap_or_else(|e| e.into_inner())
}

fn test_id(info: &TestInfo) -> String {
    format!("{}.{}", info.suite_str(), info.name_str())
}

/// The running test's info (leaked per test run, a few bytes).
pub fn current_test_info() -> &'static TestInfo {
    STATE
        .with(|s| s.borrow().last().map(|st| st.info))
        .expect("current_test_info() outside a running test")
}

/// `::testing::TempDir()`: `$TEST_TMPDIR` or `/tmp/`, with a trailing slash (bytes, R4.15).
pub fn TempDir() -> Vec<u8> {
    let mut d = std::env::var("TEST_TMPDIR")
        .unwrap_or_else(|_| "/tmp/".to_string())
        .into_bytes();
    if d.last() != Some(&b'/') {
        d.push(b'/');
    }
    d
}

pub fn HasFatalFailure() -> bool {
    STATE.with(|s| s.borrow().last().is_some_and(|st| st.fatal))
}

pub fn HasFailure() -> bool {
    STATE.with(|s| s.borrow().last().is_some_and(|st| !st.failures.is_empty()))
}

/// Records a failure (used by the macros). Outside a managed test it panics at once.
pub fn __report(file: &str, line: u32, fatal: bool, summary: String, extra: String) {
    let outcome = STATE.with(|s| {
        let mut b = s.borrow_mut();
        let mut msg = format!("{file}:{line}: Failure\n{summary}\n");
        if !extra.is_empty() {
            msg.push_str(&extra);
            msg.push('\n');
        }
        match b.last_mut() {
            Some(st) => {
                if !st.traces.is_empty() {
                    msg.push_str("Google Test trace:\n");
                    for t in &st.traces {
                        msg.push_str(t);
                        msg.push('\n');
                    }
                }
                st.failures.push(msg);
                if fatal {
                    st.fatal = true;
                }
                None
            }
            // A helper thread (unnamed; libtest names its test threads) during a test: keep it
            // for the test that ends next.
            None if ACTIVE_TESTS.load(Ordering::SeqCst) > 0
                && std::thread::current().name().is_none() =>
            {
                match HELPER_OWNER.with(|o| o.borrow().clone()) {
                    Some(id) => owned_failures()
                        .get_or_insert_with(HashMap::new)
                        .entry(id)
                        .or_default()
                        .push(msg),
                    None => helper_failures().push(msg),
                }
                None
            }
            None => Some(msg),
        }
    });
    if let Some(msg) = outcome {
        panic!("{msg}(no running test: failure outside run_test)");
    }
}

pub fn __skip(file: &str, line: u32, extra: String) {
    eprintln!("{file}:{line}: Skipped\n{extra}");
}

/// `SCOPED_TRACE`: the message is added to every failure while the guard lives.
pub struct ScopedTrace {
    active: bool,
}

impl ScopedTrace {
    pub fn new(file: &str, line: u32, msg: String) -> Self {
        let active = STATE.with(|s| match s.borrow_mut().last_mut() {
            Some(st) => {
                st.traces.push(format!("{file}:{line}: {msg}"));
                true
            }
            None => false,
        });
        ScopedTrace { active }
    }
}

impl Drop for ScopedTrace {
    fn drop(&mut self) {
        if self.active {
            STATE.with(|s| {
                if let Some(st) = s.borrow_mut().last_mut() {
                    st.traces.pop();
                }
            });
        }
    }
}

// ----- value display by autoref specialisation (call sites use `(&&&Wrap(x)).__show()`) -----

pub struct Wrap<'a, T: ?Sized>(pub &'a T);

fn bytes_repr(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => format!("{s:?}"),
        Err(_) => format!("{b:?}"),
    }
}

/// Messages: Display, then bytes, then Debug, then a placeholder.
pub mod __show {
    use super::{bytes_repr, Wrap};
    use std::fmt::{Debug, Display};

    pub trait ViaDisplay {
        fn __show(&self) -> String;
    }
    impl<T: Display + ?Sized> ViaDisplay for &&Wrap<'_, T> {
        fn __show(&self) -> String {
            self.0.to_string()
        }
    }
    pub trait ViaBytes {
        fn __show(&self) -> String;
    }
    impl<T: AsRef<[u8]> + ?Sized> ViaBytes for &&&Wrap<'_, T> {
        fn __show(&self) -> String {
            String::from_utf8_lossy(self.0.as_ref()).into_owned()
        }
    }
    pub trait ViaDebug {
        fn __show(&self) -> String;
    }
    impl<T: Debug + ?Sized> ViaDebug for &Wrap<'_, T> {
        fn __show(&self) -> String {
            format!("{:?}", self.0)
        }
    }
    pub trait ViaNothing {
        fn __show(&self) -> String;
    }
    impl<T: ?Sized> ViaNothing for Wrap<'_, T> {
        fn __show(&self) -> String {
            "<unprintable>".to_string()
        }
    }

    /// Values: bytes (quoted text), then Debug, then a placeholder.
    pub mod value {
        use super::super::{bytes_repr, Wrap};
        use std::fmt::Debug;

        pub trait ViaBytes {
            fn __vshow(&self) -> String;
        }
        impl<T: AsRef<[u8]> + ?Sized> ViaBytes for &Wrap<'_, T> {
            fn __vshow(&self) -> String {
                bytes_repr(self.0.as_ref())
            }
        }
        pub trait ViaDebug {
            fn __vshow(&self) -> String;
        }
        impl<T: Debug + ?Sized> ViaDebug for &&Wrap<'_, T> {
            fn __vshow(&self) -> String {
                format!("{:?}", self.0)
            }
        }
        pub trait ViaNothing {
            fn __vshow(&self) -> String;
        }
        impl<T: ?Sized> ViaNothing for Wrap<'_, T> {
            fn __vshow(&self) -> String {
                "<unprintable>".to_string()
            }
        }
    }
}

/// Display of a streamed message value (`<< x`).
#[macro_export]
macro_rules! __gt_msg {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::shim::gtest::__show::{ViaBytes, ViaDebug, ViaDisplay, ViaNothing};
        let v = &$x;
        (&&&$crate::shim::gtest::Wrap(v)).__show()
    }};
}

/// Display of a compared value.
#[macro_export]
macro_rules! __gt_val {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::shim::gtest::__show::value::{ViaBytes, ViaDebug, ViaNothing};
        (&&$crate::shim::gtest::Wrap($x)).__vshow()
    }};
}

#[macro_export]
macro_rules! __gt_extra {
    ($($m:expr),*) => {{
        let mut s = String::new();
        $( s.push_str(&$crate::__gt_msg!($m)); )*
        s
    }};
}

// ----- assertions -----

#[macro_export]
macro_rules! __gt_bool {
    ($fatal:expr, $name:literal, $want:expr, $c:expr, [$($m:expr),*], $ret:block) => {{
        let cond: bool = $c;
        if cond != $want {
            $crate::shim::gtest::__report(
                file!(), line!(), $fatal,
                format!("Value of: {}\n  Actual: {}\nExpected: {}", stringify!($c), cond, $want),
                $crate::__gt_extra!($($m),*),
            );
            $ret
        }
    }};
}

#[macro_export]
macro_rules! __gt_cmp {
    ($fatal:expr, $name:literal, $op:tt, $a:expr, $b:expr, [$($m:expr),*], $ret:block) => {{
        match (&$a, &$b) {
            (l, r) => {
                if !(*l $op *r) {
                    $crate::shim::gtest::__report(
                        file!(), line!(), $fatal,
                        format!(
                            "Expected: ({}) {} ({}), actual: {} vs {}",
                            stringify!($a), stringify!($op), stringify!($b),
                            $crate::__gt_val!(l), $crate::__gt_val!(r),
                        ),
                        $crate::__gt_extra!($($m),*),
                    );
                    $ret
                }
            }
        }
    }};
}

#[macro_export]
macro_rules! EXPECT_TRUE { ($c:expr $(; $($m:expr),+ $(,)?)?) => { $crate::__gt_bool!(false, "EXPECT_TRUE", true, $c, [$($($m),+)?], {}) }; }
#[macro_export]
macro_rules! ASSERT_TRUE { ($c:expr $(; $($m:expr),+ $(,)?)?) => { $crate::__gt_bool!(true, "ASSERT_TRUE", true, $c, [$($($m),+)?], { return; }) }; }
#[macro_export]
macro_rules! EXPECT_FALSE { ($c:expr $(; $($m:expr),+ $(,)?)?) => { $crate::__gt_bool!(false, "EXPECT_FALSE", false, $c, [$($($m),+)?], {}) }; }
#[macro_export]
macro_rules! ASSERT_FALSE { ($c:expr $(; $($m:expr),+ $(,)?)?) => { $crate::__gt_bool!(true, "ASSERT_FALSE", false, $c, [$($($m),+)?], { return; }) }; }

#[macro_export]
macro_rules! EXPECT_EQ {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(false, "EXPECT", ==, $a, $b, [$($($m),+)?], {})
    };
}
#[macro_export]
macro_rules! ASSERT_EQ {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(true, "ASSERT", ==, $a, $b, [$($($m),+)?], { return; })
    };
}
#[macro_export]
macro_rules! EXPECT_NE {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(false, "EXPECT", !=, $a, $b, [$($($m),+)?], {})
    };
}
#[macro_export]
macro_rules! ASSERT_NE {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(true, "ASSERT", !=, $a, $b, [$($($m),+)?], { return; })
    };
}
#[macro_export]
macro_rules! EXPECT_LT {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(false, "EXPECT", <, $a, $b, [$($($m),+)?], {})
    };
}
#[macro_export]
macro_rules! ASSERT_LT {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(true, "ASSERT", <, $a, $b, [$($($m),+)?], { return; })
    };
}
#[macro_export]
macro_rules! EXPECT_LE {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(false, "EXPECT", <=, $a, $b, [$($($m),+)?], {})
    };
}
#[macro_export]
macro_rules! ASSERT_LE {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(true, "ASSERT", <=, $a, $b, [$($($m),+)?], { return; })
    };
}
#[macro_export]
macro_rules! EXPECT_GT {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(false, "EXPECT", >, $a, $b, [$($($m),+)?], {})
    };
}
#[macro_export]
macro_rules! ASSERT_GT {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(true, "ASSERT", >, $a, $b, [$($($m),+)?], { return; })
    };
}
#[macro_export]
macro_rules! EXPECT_GE {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(false, "EXPECT", >=, $a, $b, [$($($m),+)?], {})
    };
}
#[macro_export]
macro_rules! ASSERT_GE {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {
        $crate::__gt_cmp!(true, "ASSERT", >=, $a, $b, [$($($m),+)?], { return; })
    };
}

/// Null-safe C string pointer (`EXPECT_STREQ`).
pub trait CharPtr: Copy {
    fn as_bytes_opt(self) -> Option<Vec<u8>>;
}
impl CharPtr for &CStr {
    fn as_bytes_opt(self) -> Option<Vec<u8>> {
        Some(self.to_bytes().to_vec())
    }
}
impl CharPtr for Option<&CStr> {
    fn as_bytes_opt(self) -> Option<Vec<u8>> {
        self.map(|c| c.to_bytes().to_vec())
    }
}

pub fn __streq<A: CharPtr, B: CharPtr>(a: A, b: B) -> Result<(), String> {
    let (x, y) = (a.as_bytes_opt(), b.as_bytes_opt());
    if x == y {
        Ok(())
    } else {
        let show = |o: &Option<Vec<u8>>| match o {
            Some(v) => bytes_repr(v),
            None => "NULL".to_string(),
        };
        Err(format!(
            "Expected equality of these C strings: {} vs {}",
            show(&x),
            show(&y)
        ))
    }
}

#[macro_export]
macro_rules! __gt_streq {
    ($fatal:expr, $a:expr, $b:expr, [$($m:expr),*], $ret:block) => {{
        if let Err(msg) = $crate::shim::gtest::__streq($a, $b) {
            $crate::shim::gtest::__report(file!(), line!(), $fatal, msg, $crate::__gt_extra!($($m),*));
            $ret
        }
    }};
}
#[macro_export]
macro_rules! EXPECT_STREQ { ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => { $crate::__gt_streq!(false, $a, $b, [$($($m),+)?], {}) }; }
#[macro_export]
macro_rules! ASSERT_STREQ { ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => { $crate::__gt_streq!(true, $a, $b, [$($($m),+)?], { return; }) }; }

/// A float as an unsigned integer that orders like the float (gtest's sign-and-magnitude to biased form).
trait Biased: Copy {
    type Bits: Copy;
    fn is_nan_(self) -> bool;
    fn biased(self) -> Self::Bits;
    fn ulps_apart(a: Self::Bits, b: Self::Bits) -> u64;
}

macro_rules! impl_biased {
    ($f:ty, $u:ty, $sign:expr) => {
        impl Biased for $f {
            type Bits = $u;
            fn is_nan_(self) -> bool {
                self.is_nan()
            }
            fn biased(self) -> $u {
                let b = self.to_bits();
                if b & $sign != 0 {
                    (!b).wrapping_add(1)
                } else {
                    $sign | b
                }
            }
            fn ulps_apart(a: $u, b: $u) -> u64 {
                a.abs_diff(b) as u64
            }
        }
    };
}
impl_biased!(f64, u64, 1u64 << 63);
impl_biased!(f32, u32, 1u32 << 31);

/// gtest `AlmostEquals`: within 4 ULPs, NaN never equal.
fn almost_eq<F: Biased>(a: F, b: F) -> bool {
    if a.is_nan_() || b.is_nan_() {
        return false;
    }
    F::ulps_apart(a.biased(), b.biased()) <= 4
}
pub fn double_almost_eq(a: f64, b: f64) -> bool {
    almost_eq(a, b)
}
pub fn float_almost_eq(a: f32, b: f32) -> bool {
    almost_eq(a, b)
}

#[macro_export]
macro_rules! EXPECT_DOUBLE_EQ {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {{
        let (l, r): (f64, f64) = ($a, $b);
        if !$crate::shim::gtest::double_almost_eq(l, r) {
            $crate::shim::gtest::__report(file!(), line!(), false,
                format!("Expected equality of these values (4 ULPs): {} = {:?}, {} = {:?}", stringify!($a), l, stringify!($b), r),
                $crate::__gt_extra!($($($m),+)?));
        }
    }};
}
#[macro_export]
macro_rules! ASSERT_DOUBLE_EQ {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {{
        let (l, r): (f64, f64) = ($a, $b);
        if !$crate::shim::gtest::double_almost_eq(l, r) {
            $crate::shim::gtest::__report(file!(), line!(), true,
                format!("Expected equality of these values (4 ULPs): {} = {:?}, {} = {:?}", stringify!($a), l, stringify!($b), r),
                $crate::__gt_extra!($($($m),+)?));
            return;
        }
    }};
}
#[macro_export]
macro_rules! EXPECT_FLOAT_EQ {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => {{
        let (l, r): (f32, f32) = ($a, $b);
        if !$crate::shim::gtest::float_almost_eq(l, r) {
            $crate::shim::gtest::__report(file!(), line!(), false,
                format!("Expected equality of these values (4 ULPs): {} = {:?}, {} = {:?}", stringify!($a), l, stringify!($b), r),
                $crate::__gt_extra!($($($m),+)?));
        }
    }};
}
#[macro_export]
macro_rules! EXPECT_NEAR {
    ($a:expr, $b:expr, $abs:expr $(; $($m:expr),+ $(,)?)?) => {{
        let (l, r, d): (f64, f64, f64) = ($a, $b, $abs);
        if !((l - r).abs() <= d) {
            $crate::shim::gtest::__report(file!(), line!(), false,
                format!("The difference between {} and {} is {:?}, which exceeds {} ({:?})", stringify!($a), stringify!($b), (l - r).abs(), stringify!($abs), d),
                $crate::__gt_extra!($($($m),+)?));
        }
    }};
}
#[macro_export]
macro_rules! ASSERT_NEAR {
    ($a:expr, $b:expr, $abs:expr $(; $($m:expr),+ $(,)?)?) => {{
        let (l, r, d): (f64, f64, f64) = ($a, $b, $abs);
        if !((l - r).abs() <= d) {
            $crate::shim::gtest::__report(file!(), line!(), true,
                format!("The difference between {} and {} is {:?}, which exceeds {} ({:?})", stringify!($a), stringify!($b), (l - r).abs(), stringify!($abs), d),
                $crate::__gt_extra!($($($m),+)?));
            return;
        }
    }};
}

/// `ADD_FAILURE() << msg`.
#[macro_export]
macro_rules! ADD_FAILURE {
    ($(; $($m:expr),+ $(,)?)?) => {
        $crate::shim::gtest::__report(file!(), line!(), false, "Failed".to_string(), $crate::__gt_extra!($($($m),+)?))
    };
}
/// `FAIL() << msg`: fatal.
#[macro_export]
macro_rules! FAIL {
    ($(; $($m:expr),+ $(,)?)?) => {{
        $crate::shim::gtest::__report(file!(), line!(), true, "Failed".to_string(), $crate::__gt_extra!($($($m),+)?));
        return;
    }};
}
/// `GTEST_SKIP() << msg`: prints a notice and returns from the body; the test passes.
#[macro_export]
macro_rules! GTEST_SKIP {
    ($(; $($m:expr),+ $(,)?)?) => {{
        $crate::shim::gtest::__skip(file!(), line!(), $crate::__gt_extra!($($($m),+)?));
        return;
    }};
}
/// `let _trace = SCOPED_TRACE!(msg);`
#[macro_export]
macro_rules! SCOPED_TRACE {
    ($m:expr) => {
        $crate::shim::gtest::ScopedTrace::new(file!(), line!(), $crate::__gt_msg!($m))
    };
}

// ----- fixtures and runner -----

pub trait Fixture: Sized {
    fn __new() -> Self;
    fn SetUpTestSuite() {}
    fn SetUp(&mut self) {}
    fn TearDown(&mut self) {}
}

pub trait WithParam<T> {
    fn GetParam(&self) -> &T;
    fn set_param(&mut self, p: T);
}

type Payload = Box<dyn Any + Send>;

fn catch<R>(f: impl FnOnce() -> R) -> Result<R, Payload> {
    catch_unwind(AssertUnwindSafe(f))
}

fn payload_msg(p: &Payload) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "<non-string panic payload>".to_string()
    }
}

fn begin(suite: &str, name: &str) {
    let info: &'static TestInfo = Box::leak(Box::new(TestInfo {
        suite: CString::new(suite).unwrap_or_default(),
        name: CString::new(name).unwrap_or_default(),
    }));
    ACTIVE_TESTS.fetch_add(1, Ordering::SeqCst);
    STATE.with(|s| {
        s.borrow_mut().push(State {
            failures: Vec::new(),
            traces: Vec::new(),
            fatal: false,
            info,
        })
    });
}

/// Ends the test: panics once with every collected failure (and panic message).
fn finish(mut panics: Vec<Payload>) {
    let mut st = STATE.with(|s| s.borrow_mut().pop()).expect("test state");
    st.failures.append(&mut helper_failures());
    if let Some(map) = owned_failures().as_mut() {
        if let Some(mut own) = map.remove(&test_id(st.info)) {
            st.failures.append(&mut own);
        }
    }
    ACTIVE_TESTS.fetch_sub(1, Ordering::SeqCst);
    if st.failures.is_empty() {
        match panics.len() {
            0 => {}
            1 => resume_unwind(panics.pop().unwrap()),
            _ => panic!(
                "{}",
                panics
                    .iter()
                    .map(|p| format!("panic: {}", payload_msg(p)))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        }
        return;
    }
    let mut msg = st.failures.join("\n");
    for p in &panics {
        msg.push_str(&format!("\npanic in test: {}", payload_msg(p)));
    }
    msg.push_str(&format!(
        "\n[  FAILED  ] {}.{} ({} failure(s))",
        st.info.suite_str(),
        st.info.name_str(),
        st.failures.len()
    ));
    panic!("{msg}");
}

/// `TEST(Suite, name)`.
pub fn run_test(suite: &str, name: &str, body: impl FnOnce()) {
    begin(suite, name);
    let mut panics = Vec::new();
    if let Err(p) = catch(body) {
        panics.push(p);
    }
    finish(panics);
}

fn suite_once<F: 'static>() -> Arc<OnceLock<Result<(), String>>> {
    static REG: OnceLock<Mutex<HashMap<TypeId, Arc<OnceLock<Result<(), String>>>>>> =
        OnceLock::new();
    let mut m = REG
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    m.entry(TypeId::of::<F>())
        .or_insert_with(|| Arc::new(OnceLock::new()))
        .clone()
}

fn run_fixture<F: Fixture + 'static>(
    suite: &str,
    name: &str,
    init: impl FnOnce(&mut F),
    body: impl FnOnce(&mut F),
) {
    begin(suite, name);
    let mut panics = Vec::new();
    let once = suite_once::<F>();
    // SHIM-B15: the outcome is stored (no poisoned Once), so every test of the fixture re-reports it.
    match once.get_or_init(|| catch(F::SetUpTestSuite).map_err(|p| payload_msg(&p))) {
        Err(msg) => panics.push(Box::new(msg.clone()) as Payload),
        Ok(()) => match catch(|| {
            let mut f = F::__new();
            init(&mut f);
            f
        }) {
            Err(p) => panics.push(p),
            Ok(mut fx) => {
                let setup = catch(|| fx.SetUp());
                let setup_ok = setup.is_ok();
                if let Err(p) = setup {
                    panics.push(p);
                }
                if setup_ok && !HasFatalFailure() {
                    if let Err(p) = catch(|| body(&mut fx)) {
                        panics.push(p);
                    }
                }
                if let Err(p) = catch(|| fx.TearDown()) {
                    panics.push(p);
                }
                if let Err(p) = catch(|| drop(fx)) {
                    panics.push(p);
                }
            }
        },
    }
    finish(panics);
}

/// `TEST_F(Fixture, name)`.
pub fn run_test_f<F: Fixture + 'static>(suite: &str, name: &str, body: impl FnOnce(&mut F)) {
    run_fixture::<F>(suite, name, |_| {}, body);
}

/// A `TEST_P` instance: the parameter is set before `SetUp`.
pub fn run_test_p<F: Fixture + WithParam<T> + 'static, T>(
    suite: &str,
    name: &str,
    param: T,
    body: impl FnOnce(&mut F),
) {
    run_fixture::<F>(suite, name, |f| f.set_param(param), body);
}

#[macro_export]
macro_rules! TEST {
    ($(#[$meta:meta])* $suite:ident, $name:ident, $body:block) => {
        $crate::shim::gtest::__paste::paste! {
            $(#[$meta])*
            #[test]
            fn [<$suite _ $name>]() {
                $crate::shim::gtest::run_test(stringify!($suite), stringify!($name), || $body)
            }
        }
    };
}

#[macro_export]
macro_rules! TEST_F {
    ($(#[$meta:meta])* $fixture:ident, $name:ident, |$this:ident| $body:block) => {
        $crate::shim::gtest::__paste::paste! {
            $(#[$meta])*
            #[test]
            fn [<$fixture _ $name>]() {
                $crate::shim::gtest::run_test_f::<$fixture>(stringify!($fixture), stringify!($name), |$this: &mut $fixture| $body)
            }
        }
    };
}

/// Leading outer attributes are accepted (D-038) but not emitted: the body fn is not a test
/// itself, and the INSTANTIATE_TEST_SUITE_P-generated `#[test]` fns carry no attributes.
#[macro_export]
macro_rules! TEST_P {
    ($(#[$meta:meta])* $suite:ident, $name:ident, |$this:ident| $body:block) => {
        $crate::shim::gtest::__paste::paste! {
            fn [<$suite __ $name _body>]($this: &mut $suite) $body

            // The instantiation wraps each generated `#[test] fn` in this macro, so the leading
            // attributes of the TEST_P (`#[ignore]` on a DISABLED_ test, D-038) reach it.
            #[allow(unused_macros)]
            macro_rules! [<$suite __ $name _gate>] {
                ($__t:item) => {
                    $(#[$meta])*
                    $__t
                };
            }
        }
    };
}

/// `INSTANTIATE_TEST_SUITE_P!(Prefix, Suite, [name1, name2, ...], [value0, value1, ...]);`
/// One `#[test] fn Prefix_Suite_name_index()` per (name, value); at most 128 values.
#[macro_export]
macro_rules! INSTANTIATE_TEST_SUITE_P {
    ($prefix:ident, $suite:ident, [$($name:ident),* $(,)?], [$($value:expr),* $(,)?]) => {
        $crate::__gt_inst!(@go $prefix, $suite, [$($name),*],
            [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31
             32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63
             64 65 66 67 68 69 70 71 72 73 74 75 76 77 78 79 80 81 82 83 84 85 86 87 88 89 90 91 92 93 94 95
             96 97 98 99 100 101 102 103 104 105 106 107 108 109 110 111 112 113 114 115 116 117 118 119 120
             121 122 123 124 125 126 127],
            [$($value),*]);
    };
}

#[macro_export]
macro_rules! __gt_inst {
    (@go $prefix:ident, $suite:ident, $names:tt, $idx:tt, []) => {};
    (@go $prefix:ident, $suite:ident, [$($name:ident),*], [$i:tt $($irest:tt)*], [$v:expr $(, $vrest:expr)*]) => {
        $( $crate::__gt_inst!(@one $prefix, $suite, $name, $i, $v); )*
        $crate::__gt_inst!(@go $prefix, $suite, [$($name),*], [$($irest)*], [$($vrest),*]);
    };
    (@one $prefix:ident, $suite:ident, $name:ident, $i:tt, $v:expr) => {
        $crate::shim::gtest::__paste::paste! {
            [<$suite __ $name _gate>]! {
                #[test]
                fn [<$prefix _ $suite _ $name _ $i>]() {
                    $crate::shim::gtest::run_test_p::<$suite, _>(
                        concat!(stringify!($prefix), "/", stringify!($suite)),
                        concat!(stringify!($name), "/", stringify!($i)),
                        $v,
                        |this: &mut $suite| [<$suite __ $name _body>](this),
                    )
                }
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    fn failure_text(f: impl FnOnce() + std::panic::UnwindSafe) -> String {
        match catch_unwind(f) {
            Ok(()) => String::new(),
            Err(p) => payload_msg(&p),
        }
    }

    #[test]
    fn expect_is_soft() {
        static RAN_AFTER: AtomicBool = AtomicBool::new(false);
        let msg = failure_text(|| {
            run_test("S", "soft", || {
                EXPECT_EQ!(1, 2);
                EXPECT_TRUE!(false; "extra ", 5);
                RAN_AFTER.store(true, Ordering::SeqCst);
            })
        });
        assert!(RAN_AFTER.load(Ordering::SeqCst));
        assert!(msg.contains("(1) == (2)"), "{msg}");
        assert!(msg.contains("extra 5"), "{msg}");
        assert!(msg.contains("2 failure(s)"), "{msg}");
    }

    #[test]
    fn assert_returns() {
        static AFTER: AtomicBool = AtomicBool::new(false);
        let msg = failure_text(|| {
            run_test("S", "fatal", || {
                ASSERT_EQ!(1, 2);
                AFTER.store(true, Ordering::SeqCst);
            })
        });
        assert!(!AFTER.load(Ordering::SeqCst));
        assert!(msg.contains("1 failure(s)"), "{msg}");
    }

    #[test]
    fn passing_run_does_not_panic() {
        run_test("S", "ok", || {
            EXPECT_EQ!(3, 3);
            EXPECT_NE!(3, 4);
            EXPECT_LT!(1, 2);
            EXPECT_LE!(2, 2);
            EXPECT_GT!(3, 2);
            EXPECT_GE!(3, 3);
            EXPECT_FALSE!(false);
            EXPECT_EQ!(b"ab".to_vec(), b"ab"[..]);
            EXPECT_EQ!(crate::sv!("x"), b"x".to_vec());
            EXPECT_DOUBLE_EQ!(0.1 + 0.2, 0.3);
            EXPECT_FLOAT_EQ!(1.0f32, 1.0f32);
            EXPECT_NEAR!(1.0, 1.05, 0.1);
            EXPECT_STREQ!(c"abc", c"abc");
            EXPECT_STREQ!(None::<&CStr>, None::<&CStr>);
        });
    }

    #[test]
    fn numeric_and_string_matchers_fail() {
        let msg = failure_text(|| {
            run_test("S", "num", || {
                EXPECT_DOUBLE_EQ!(1.0, 1.1);
                EXPECT_NEAR!(1.0, 2.0, 0.5);
                EXPECT_STREQ!(c"a", c"b");
                EXPECT_STREQ!(c"a", None::<&CStr>);
            })
        });
        assert!(msg.contains("4 failure(s)"), "{msg}");
        assert!(msg.contains("NULL"), "{msg}");
        assert!(double_almost_eq(1.0, 1.0 + f64::EPSILON * 3.0));
        assert!(!double_almost_eq(f64::NAN, f64::NAN));
        assert!(double_almost_eq(0.0, -0.0));
    }

    #[test]
    fn value_and_message_display() {
        let msg = failure_text(|| {
            run_test("S", "show", || {
                struct Opaque;
                #[derive(Debug, PartialEq)]
                struct D(i32);
                EXPECT_EQ!(D(1), D(2));
                EXPECT_EQ!(b"abc".to_vec(), b"abd".to_vec());
                EXPECT_TRUE!(false; String::from("s"), b"by".to_vec(), D(7), Opaque, 1.5);
            })
        });
        assert!(msg.contains("D(1) vs D(2)"), "{msg}");
        assert!(msg.contains("\"abc\" vs \"abd\""), "{msg}");
        assert!(msg.contains("sbyD(7)<unprintable>1.5"), "{msg}");
    }

    #[test]
    fn scoped_trace_and_add_failure() {
        let msg = failure_text(|| {
            run_test("S", "trace", || {
                {
                    let _t = SCOPED_TRACE!("inner");
                    ADD_FAILURE!(; "boom");
                }
                ADD_FAILURE!();
            })
        });
        let first = msg.split("\n\n").next().unwrap_or("");
        assert!(
            first.contains("Google Test trace") && first.contains("inner") && msg.contains("boom"),
            "{msg}"
        );
        // the second failure was recorded after the trace ended
        assert_eq!(msg.matches("inner").count(), 1, "{msg}");
    }

    #[test]
    fn skip_returns_and_passes() {
        static AFTER: AtomicBool = AtomicBool::new(false);
        run_test("S", "skip", || {
            GTEST_SKIP!(; "not here");
            #[allow(unreachable_code)]
            AFTER.store(true, Ordering::SeqCst);
        });
        assert!(!AFTER.load(Ordering::SeqCst));
    }

    #[test]
    fn panic_in_body_propagates_original() {
        let msg = failure_text(|| run_test("S", "panic", || panic!("kaboom")));
        assert_eq!(msg, "kaboom");
        let msg = failure_text(|| {
            run_test("S", "panic2", || {
                EXPECT_TRUE!(false);
                panic!("kaboom");
            })
        });
        assert!(
            msg.contains("kaboom") && msg.contains("1 failure(s)"),
            "{msg}"
        );
    }

    #[test]
    fn current_info_and_tempdir() {
        run_test("Suite", "name", || {
            let i = current_test_info();
            assert_eq!(i.suite_str(), "Suite");
            assert_eq!(i.name().to_bytes(), b"name");
        });
        let t = TempDir();
        assert!(t.starts_with(b"/") && t.ends_with(b"/"));
        assert!(LIBTRANSMISSION_TEST_ASSETS_DIR.ends_with("tests/libtransmission/assets"));
        assert!(UTILS_TEST_ASSETS_DIR.ends_with("tests/utils/assets"));
    }

    struct ParamFixture {
        v: u32,
    }
    impl Fixture for ParamFixture {
        fn __new() -> Self {
            ParamFixture { v: 0 }
        }
    }
    impl WithParam<u32> for ParamFixture {
        fn GetParam(&self) -> &u32 {
            &self.v
        }
        fn set_param(&mut self, p: u32) {
            self.v = p;
        }
    }
    TEST_P!(ParamFixture, doubles, |this| {
        assert_eq!(*this.GetParam() * 2, *this.GetParam() + *this.GetParam());
    });
    // A DISABLED_ TEST_P: its instances carry #[ignore], so the panic never runs (listed as ignored).
    TEST_P!(
        #[ignore]
        ParamFixture,
        DISABLED_never_runs,
        |this| {
            panic!("a DISABLED_ TEST_P instance ran: {}", this.GetParam());
        }
    );
    INSTANTIATE_TEST_SUITE_P!(
        Shim,
        ParamFixture,
        [doubles, DISABLED_never_runs],
        [1u32, 5]
    );

    #[test]
    fn helper_thread_failure_fails_the_test() {
        let msg = failure_text(|| {
            run_test("Helper", "fails", || {
                // BUG-69: `spawn` (owned) so a concurrent test cannot take this failure.
                spawn(|| EXPECT_EQ!(1, 2)).join().unwrap();
            })
        });
        assert!(msg.contains("FAILED") && msg.contains("Failure"), "{msg}");
    }

    // BUG-69: owned helper failures stay with their test while many tests run concurrently.
    #[test]
    fn helper_failures_do_not_cross_concurrent_tests() {
        let mut hs = Vec::new();
        for t in 0..8 {
            hs.push(
                std::thread::Builder::new()
                    .name(format!("bug69-{t}"))
                    .spawn(move || {
                        for i in 0..40 {
                            if t % 2 == 0 {
                                let msg = failure_text(|| {
                                    run_test("Bug69", &format!("f{t}_{i}"), || {
                                        spawn(|| EXPECT_EQ!(1, 2)).join().unwrap();
                                    })
                                });
                                assert!(msg.contains("1 failure(s)"), "{msg}");
                            } else {
                                run_test("Bug69", &format!("p{t}_{i}"), || {
                                    spawn(|| EXPECT_EQ!(2, 2)).join().unwrap();
                                });
                            }
                        }
                    })
                    .unwrap(),
            );
        }
        for h in hs {
            h.join().unwrap();
        }
    }

    #[test]
    fn helper_thread_pass_is_silent() {
        run_test("Helper", "passes", || {
            std::thread::spawn(|| EXPECT_EQ!(2, 2)).join().unwrap();
        });
    }

    #[test]
    fn failure_outside_test_panics() {
        let msg = failure_text(|| ADD_FAILURE!(; "loose"));
        assert!(
            msg.contains("loose") && msg.contains("outside run_test"),
            "{msg}"
        );
    }

    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static SUITE_SETUPS: AtomicUsize = AtomicUsize::new(0);

    struct Fx {
        fatal_in_setup: bool,
    }
    impl Fixture for Fx {
        fn __new() -> Self {
            LOG.lock().unwrap().push("new".into());
            Fx {
                fatal_in_setup: false,
            }
        }
        fn SetUpTestSuite() {
            SUITE_SETUPS.fetch_add(1, Ordering::SeqCst);
        }
        fn SetUp(&mut self) {
            LOG.lock().unwrap().push("setup".into());
            if self.fatal_in_setup {
                ASSERT_TRUE!(false);
            }
        }
        fn TearDown(&mut self) {
            LOG.lock().unwrap().push("teardown".into());
        }
    }
    impl Drop for Fx {
        fn drop(&mut self) {
            LOG.lock().unwrap().push("drop".into());
        }
    }

    #[test]
    fn fixture_lifecycle_once_per_type_and_teardown_after_panic() {
        // single test owns LOG ordering: run sequentially inside one test
        LOG.lock().unwrap().clear();
        run_test_f::<Fx>("Fx", "a", |_this| LOG.lock().unwrap().push("body".into()));
        assert_eq!(
            *LOG.lock().unwrap(),
            ["new", "setup", "body", "teardown", "drop"]
        );
        LOG.lock().unwrap().clear();
        let msg = failure_text(|| run_test_f::<Fx>("Fx", "b", |_this| panic!("body panic")));
        assert_eq!(msg, "body panic");
        assert_eq!(*LOG.lock().unwrap(), ["new", "setup", "teardown", "drop"]);
        LOG.lock().unwrap().clear();
        let msg = failure_text(|| {
            run_fixture::<Fx>(
                "Fx",
                "c",
                |f| f.fatal_in_setup = true,
                |_this| LOG.lock().unwrap().push("body".into()),
            )
        });
        assert!(msg.contains("1 failure(s)"), "{msg}");
        assert_eq!(*LOG.lock().unwrap(), ["new", "setup", "teardown", "drop"]);
        assert_eq!(SUITE_SETUPS.load(Ordering::SeqCst), 1);
    }
}

/// A helper thread for a test body. Its failures are reported as failures of the test that
/// spawned it (BUG-50c, SHIM-B14).
pub fn spawn<F: FnOnce() + Send + 'static>(f: F) -> std::thread::JoinHandle<()> {
    let owner = STATE.with(|s| s.borrow().last().map(|st| test_id(st.info)));
    std::thread::spawn(move || {
        HELPER_OWNER.with(|o| *o.borrow_mut() = owner);
        f();
    })
}

#[cfg(test)]
mod helper_attribution_tests {
    use super::*;

    // SHIM-B14: a helper failure of test "owner" must not be reported by a test that ends
    // while the helper is still pending ("bystander").
    #[test]
    fn helper_failure_is_reported_by_its_own_test_only() {
        let bystander_ok = std::cell::Cell::new(false);
        let owner = catch_unwind(AssertUnwindSafe(|| {
            run_test("GtestSelf", "owner", || {
                let h = spawn(|| {
                    __report(
                        file!(),
                        line!(),
                        false,
                        "helper failure".to_string(),
                        String::new(),
                    );
                });
                h.join().unwrap();
                let inner = catch_unwind(AssertUnwindSafe(|| {
                    run_test("GtestSelf", "bystander", || {})
                }));
                bystander_ok.set(inner.is_ok());
            });
        }));
        assert!(
            bystander_ok.get(),
            "bystander test was blamed for owner's helper failure"
        );
        assert!(owner.is_err(), "owner must report its own helper failure");
    }
}
