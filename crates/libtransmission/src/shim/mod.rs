//! Hand-written support code for translated code (RULEBOOK section 11). Not translated, no
//! line format. All names are re-exported flat (`shim::BytePtr`), except `gtest` (`shim::gtest`,
//! test builds only) and the `rapidjson` and `wide` modules, which are reached by path.

// [deviation: global.002] shim::global (Global) and its 1 baseline test (lazy_once_and_mutable) removed by bc9a760f; successors are std LazyLock/Mutex/atomics (HK-20a, D-7802).
// [deviation: global.003] baseline test non_sync_payload_in_static removed by 60d5b99d (BUG-15b; doctest replacement removed by bc9a760f); successors are std LazyLock/Mutex/atomics (HK-20a, D-7802).
pub mod cint;
pub mod conc;
pub mod fast_float;
pub mod fmt;
#[cfg(test)]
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

pub use cint::CInt;
pub use conc::{
    async_launch, lock_all, sleep_for, AsyncFuture, Condvar, CondvarAny, ExclusiveGuard, Future,
    Lockable, Mutex, MutexGuard, Promise, RecursiveGuard, RecursiveMutex, RecursiveRawGuard,
    SharedGuard, SharedMutex,
};
pub use fast_float::{from_chars_f64, FromCharsResult};
pub use fmt::{
    fmt_alt_octal, fmt_fixed, fmt_float, fmt_locale_float, fmt_locale_int, fmt_runtime,
    fmt_strftime, fmt_strftime_gmt, format_to_n, FmtArg, FmtByte, FormatToNResult,
};
pub use iter::{back_inserter, copy, copy_n, transform, BackInserter, OutputIt, SliceCursor};
pub use locale::std_locale;
pub use ptr::{make_shared, make_shared_cyclic, AssertSend, SendPtr, SharedPtr, WeakPtr};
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
