//! Hand-written support code for translated code (RULEBOOK section 11). Not translated, no
//! line format. All names are re-exported flat (`shim::UnsafeGlobal`), except `gtest` (`shim::gtest`).

pub mod cint;
pub mod conc;
pub mod fast_float;
pub mod fmt;
pub mod global;
pub mod gtest;
pub mod iter;
pub mod locale;
pub mod ptr;
pub mod random;
pub mod rapidjson;
pub mod slice;
pub mod small;
pub mod strings;
pub mod sys;
pub mod time;
pub mod utf8;
pub mod wide;

// The "Libraries" group is added later by another worker and declared here:
//   pub mod rapidjson;   // shim/rapidjson.rs
//   pub mod fast_float;  // shim/fast_float.rs  (from_chars_f64)
//   pub mod utf8;        // shim/utf8.rs        (utf8_replace_invalid)
//   pub mod wide;        // shim/wide.rs        (UintWide, powm)
// (plus the matching `pub use` lines below)

pub use cint::CInt;
pub use conc::{
    async_launch, lock_all, sleep_for, AsyncFuture, Condvar, CondvarAny, ExclusiveGuard, Future,
    Lockable, Mutex, MutexGuard, Promise, RecursiveGuard, RecursiveMutex, RecursiveRawGuard,
    SharedGuard, SharedMutex,
};
pub use fast_float::{from_chars_f64, FromCharsResult};
pub use fmt::{
    fmt_alt_octal, fmt_fixed, fmt_float, fmt_locale_float, fmt_locale_int, fmt_runtime,
    fmt_strftime, fmt_strftime_gmt, format_to_n, BytePtr, FormatToNResult,
};
pub use global::UnsafeGlobal;
pub use iter::{back_inserter, copy, copy_n, transform, BackInserter, OutputIt};
pub use locale::std_locale;
pub use ptr::{
    make_shared, make_shared_esft, AssertSend, EnableSharedFromThis, SendPtr, SharedPtr, WeakPtr,
};
pub use slice::{
    equal_range, from_chars_int, from_chars_int_into, nullptr_t, slice_from_raw_parts,
    slice_from_raw_parts_mut, FromCharsIntResult, TypeMap,
};
pub use strings::{
    bdecode, bescape, c_stderr_write, c_stdout_write, c_str, cstr_to_sv, sv_ends_with, sv_find,
    sv_find_first_not_of, sv_find_first_of, sv_find_last_not_of, sv_find_last_of, sv_ge,
    sv_starts_with, CStrTemp, HasCStr, SvNeedle, B, SV_NPOS,
};
pub use sys::{errno, set_errno};
pub use time::{
    duration_cast, hours, microseconds, milliseconds, minutes, nanoseconds, seconds, steady_clock,
    system_clock, time_now, time_point, ChronoDuration, Clock,
};
pub use utf8::utf8_replace_invalid;
// [deviation: shim.random.001]
pub use random::shuffle;
