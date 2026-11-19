//! Time: `std::chrono` (RULEBOOK R4.19, section 11).

use std::marker::PhantomData;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Rem, Sub, SubAssign};

/// Clamps a widened nanosecond count to the i64 range (SHIM-B13: saturate, never wrap).
pub(crate) const fn sat(ns: i128) -> i64 {
    if ns > i64::MAX as i128 {
        i64::MAX
    } else if ns < i64::MIN as i128 {
        i64::MIN
    } else {
        ns as i64
    }
}

/// A `std::time::Duration` as saturated nanoseconds.
fn sat_duration(d: std::time::Duration) -> i64 {
    sat(d.as_nanos() as i128)
}

/// A chrono duration as saturated nanoseconds.
fn sat_nanos(d: impl ChronoDuration) -> i64 {
    sat(d.as_nanos_i128())
}

/// Integer-period duration types.
pub trait ChronoDuration: Copy {
    const NANOS_PER_TICK: i128;
    fn count_i64(self) -> i64;
    fn from_count(c: i64) -> Self;
    fn as_nanos_i128(self) -> i128 {
        self.count_i64() as i128 * Self::NANOS_PER_TICK
    }
    /// A `std::time::Duration` (negative durations give zero).
    fn to_std(self) -> std::time::Duration {
        let n = self.as_nanos_i128();
        if n <= 0 {
            std::time::Duration::ZERO
        } else {
            std::time::Duration::from_nanos(u64::try_from(n).unwrap_or(u64::MAX))
        }
    }
}

macro_rules! durations {
    ($($name:ident = $nanos:expr),* $(,)?) => {$(
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
        pub struct $name(pub i64);
        impl $name {
            pub const fn count(&self) -> i64 { self.0 }
            pub const fn zero() -> Self { $name(0) }
            pub const fn max() -> Self { $name(i64::MAX) }
            pub const fn min() -> Self { $name(i64::MIN) }
        }
        impl ChronoDuration for $name {
            const NANOS_PER_TICK: i128 = $nanos;
            fn count_i64(self) -> i64 { self.count() }
            fn from_count(c: i64) -> Self { Self(c) }
        }
        // SHIM-B13: every operator saturates (debug and release agree; no panic, no wrap).
        impl Add for $name { type Output = Self; fn add(self, r: Self) -> Self { $name(self.0.saturating_add(r.0)) } }
        impl Sub for $name { type Output = Self; fn sub(self, r: Self) -> Self { $name(self.0.saturating_sub(r.0)) } }
        impl Neg for $name { type Output = Self; fn neg(self) -> Self { $name(self.0.saturating_neg()) } }
        impl Mul<i64> for $name { type Output = Self; fn mul(self, r: i64) -> Self { $name(self.0.saturating_mul(r)) } }
        impl Div<i64> for $name { type Output = Self; fn div(self, r: i64) -> Self { $name(self.0.saturating_div(r)) } }
        impl Div for $name { type Output = i64; fn div(self, r: Self) -> i64 { self.0.saturating_div(r.0) } }
        impl Rem for $name { type Output = Self; fn rem(self, r: Self) -> Self { $name(self.0.wrapping_rem(r.0)) } }
        impl AddAssign for $name { fn add_assign(&mut self, r: Self) { self.0 = self.0.saturating_add(r.0) } }
        impl SubAssign for $name { fn sub_assign(&mut self, r: Self) { self.0 = self.0.saturating_sub(r.0) } }
    )*};
}

durations! {
    nanoseconds = 1,
    microseconds = 1_000,
    milliseconds = 1_000_000,
    seconds = 1_000_000_000,
    minutes = 60_000_000_000,
    hours = 3_600_000_000_000,
}

// Lossless widening (coarser to finer) conversions and cross-type comparison.
macro_rules! widen {
    ($($coarse:ident => $($fine:ident),+;)*) => {$($(
        impl From<$coarse> for $fine {
            fn from(d: $coarse) -> $fine { $fine(d.0.saturating_mul(($coarse::NANOS_PER_TICK / $fine::NANOS_PER_TICK) as i64)) }
        }
        impl PartialEq<$fine> for $coarse {
            fn eq(&self, o: &$fine) -> bool { self.as_nanos_i128() == o.as_nanos_i128() }
        }
        impl PartialEq<$coarse> for $fine {
            fn eq(&self, o: &$coarse) -> bool { self.as_nanos_i128() == o.as_nanos_i128() }
        }
        impl PartialOrd<$fine> for $coarse {
            fn partial_cmp(&self, o: &$fine) -> Option<std::cmp::Ordering> { self.as_nanos_i128().partial_cmp(&o.as_nanos_i128()) }
        }
        impl PartialOrd<$coarse> for $fine {
            fn partial_cmp(&self, o: &$coarse) -> Option<std::cmp::Ordering> { self.as_nanos_i128().partial_cmp(&o.as_nanos_i128()) }
        }
    )+)*};
}

widen! {
    hours => minutes, seconds, milliseconds, microseconds, nanoseconds;
    minutes => seconds, milliseconds, microseconds, nanoseconds;
    seconds => milliseconds, microseconds, nanoseconds;
    milliseconds => microseconds, nanoseconds;
    microseconds => nanoseconds;
}

/// `std::chrono::duration_cast<To>(d)`: truncates toward zero.
pub fn duration_cast<To: ChronoDuration>(d: impl ChronoDuration) -> To {
    To::from_count(sat(d.as_nanos_i128() / To::NANOS_PER_TICK))
}

/// Clocks (`system_clock`, `steady_clock`); both tick in nanoseconds, as in libstdc++.
pub trait Clock: Copy {
    fn now_nanos() -> i64;
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct system_clock;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct steady_clock;

// [deviation: shim.003] steady_clock on std::time::Instant (pauses during macOS sleep where CLOCK_MONOTONIC did not); callers only take differences.
/// Origin of the steady clock: the first reading maps to `STEADY_BASE_NS`, later ones add the
/// `Instant` elapsed time. The offset keeps "now minus a long duration" non-negative, as with a
/// `CLOCK_MONOTONIC` that counts from boot. Only differences of steady readings are meaningful.
static STEADY_ORIGIN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
const STEADY_BASE_NS: i64 = 86_400 * 1_000_000_000;

fn steady_nanos() -> i64 {
    let origin = *STEADY_ORIGIN.get_or_init(std::time::Instant::now);
    STEADY_BASE_NS.saturating_add(sat_duration(origin.elapsed()))
}

fn system_nanos() -> i64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => sat_duration(d),
        Err(e) => -sat_duration(e.duration()),
    }
}

impl Clock for system_clock {
    fn now_nanos() -> i64 {
        system_nanos()
    }
}
impl Clock for steady_clock {
    fn now_nanos() -> i64 {
        steady_nanos()
    }
}

impl system_clock {
    pub fn now() -> time_point<system_clock> {
        time_point::now()
    }
    pub fn to_time_t(t: time_point<system_clock>) -> i64 {
        // SHIM-B12: truncate toward zero, as libstdc++ `duration_cast<seconds>` does.
        t.ns / 1_000_000_000
    }
    pub fn from_time_t(t: i64) -> time_point<system_clock> {
        time_point::new(seconds(t))
    }
}
impl steady_clock {
    pub fn now() -> time_point<steady_clock> {
        time_point::now()
    }
}

/// `std::chrono::time_point<Clock>` (duration in nanoseconds).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct time_point<C> {
    ns: i64,
    _c: PhantomData<C>,
}

impl<C> Default for time_point<C> {
    fn default() -> Self {
        time_point {
            ns: 0,
            _c: PhantomData,
        }
    }
}

impl<C: Clock> time_point<C> {
    pub fn now() -> Self {
        time_point {
            ns: C::now_nanos(),
            _c: PhantomData,
        }
    }
}

impl<C> time_point<C> {
    /// `time_point{duration}`.
    pub fn new(d: impl ChronoDuration) -> Self {
        time_point {
            ns: sat_nanos(d),
            _c: PhantomData,
        }
    }
    pub fn time_since_epoch(&self) -> nanoseconds {
        nanoseconds(self.ns)
    }
}

impl<C, D: ChronoDuration> Add<D> for time_point<C> {
    type Output = Self;
    fn add(self, d: D) -> Self {
        time_point {
            ns: self.ns.saturating_add(sat_nanos(d)),
            _c: PhantomData,
        }
    }
}
impl<C, D: ChronoDuration> Sub<D> for time_point<C> {
    type Output = Self;
    fn sub(self, d: D) -> Self {
        time_point {
            ns: self.ns.saturating_sub(sat_nanos(d)),
            _c: PhantomData,
        }
    }
}
impl<C> Sub<time_point<C>> for time_point<C> {
    type Output = nanoseconds;
    fn sub(self, o: time_point<C>) -> nanoseconds {
        nanoseconds(self.ns.saturating_sub(o.ns))
    }
}
impl<C, D: ChronoDuration> AddAssign<D> for time_point<C> {
    fn add_assign(&mut self, d: D) {
        self.ns = self.ns.saturating_add(sat_nanos(d));
    }
}
impl<C, D: ChronoDuration> SubAssign<D> for time_point<C> {
    fn sub_assign(&mut self, d: D) {
        self.ns = self.ns.saturating_sub(sat_nanos(d));
    }
}

/// `time(nullptr)`.
pub fn time_now() -> i64 {
    system_nanos().div_euclid(1_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_const() {
        const T: seconds = seconds(45);
        assert_eq!(T.count(), 45);
        assert_eq!(milliseconds::from(T), milliseconds(45_000));
        assert_eq!(nanoseconds::from(hours(1)).count(), 3_600_000_000_000);
        assert_eq!(seconds(1) + seconds(2), seconds(3));
        assert_eq!(-seconds(1), seconds(-1));
        assert_eq!(milliseconds(10) * 3, milliseconds(30));
        assert_eq!(seconds(10) / 3, seconds(3));
        let mut d = seconds(1);
        d += seconds(1);
        d -= seconds(0);
        assert_eq!(d, seconds(2));
    }

    #[test]
    fn cast_truncates_toward_zero() {
        assert_eq!(duration_cast::<seconds>(milliseconds(1999)), seconds(1));
        assert_eq!(duration_cast::<seconds>(milliseconds(-1999)), seconds(-1));
        assert_eq!(
            duration_cast::<milliseconds>(seconds(2)),
            milliseconds(2000)
        );
        assert_eq!(duration_cast::<minutes>(seconds(179)), minutes(2));
    }

    #[test]
    fn cross_type_compare() {
        assert!(seconds(1) < milliseconds(1001));
        assert!(milliseconds(1000) == seconds(1));
        assert!(minutes(1) > seconds(59));
    }

    #[test]
    fn to_time_t_truncates_toward_zero() {
        // SHIM-B12: libstdc++ system_clock::to_time_t uses duration_cast (truncation).
        assert_eq!(system_clock::to_time_t(time_point::new(nanoseconds(-1))), 0);
        assert_eq!(
            system_clock::to_time_t(time_point::new(nanoseconds(-1_000_000_001))),
            -1
        );
        assert_eq!(
            system_clock::to_time_t(time_point::new(nanoseconds(1_999_999_999))),
            1
        );
    }

    #[test]
    fn arithmetic_saturates() {
        // SHIM-B13: chrono arithmetic saturates instead of panicking or wrapping.
        let max_ns = time_point::<system_clock>::new(nanoseconds(i64::MAX));
        assert_eq!(
            (max_ns + seconds::max()).time_since_epoch(),
            nanoseconds(i64::MAX)
        );
        assert_eq!(
            duration_cast::<nanoseconds>(hours(i64::MAX / 2)),
            nanoseconds(i64::MAX)
        );
        assert_eq!(seconds::max() + seconds(1), seconds::max());
        assert_eq!(-seconds::min(), seconds::max());
        assert_eq!(seconds::max() * 2, seconds::max());
        assert_eq!(nanoseconds::from(seconds::max()), nanoseconds(i64::MAX));
        let mut d = seconds::min();
        d -= seconds(1);
        assert_eq!(d, seconds::min());
    }

    #[test]
    fn clocks() {
        let a = steady_clock::now();
        let b = steady_clock::now();
        assert!(b >= a);
        let later = a + milliseconds(5);
        assert_eq!(later - a, nanoseconds(5_000_000));
        assert!(later > a);
        assert_eq!(
            (later - seconds(1)).time_since_epoch().count(),
            a.time_since_epoch().count() - 995_000_000
        );
        let t = system_clock::now();
        let tt = system_clock::to_time_t(t);
        assert!((tt - time_now()).abs() <= 1);
        assert_eq!(
            system_clock::to_time_t(system_clock::from_time_t(1234)),
            1234
        );
        assert_eq!(
            time_point::<steady_clock>::default().time_since_epoch(),
            nanoseconds(0)
        );
        assert_eq!(
            milliseconds(1500).to_std(),
            std::time::Duration::from_millis(1500)
        );
        assert_eq!(seconds(-1).to_std(), std::time::Duration::ZERO);
    }
}
