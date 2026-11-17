use crate::*;
//@ rewritten-from: libtransmission/values.h
// Rewrite RW-02 (docs/audit/PLAN-units-rewrites.md): `Value<U, Un>` is `{ base: u64, PhantomData }` with `std::ops`
// and a derived `Ord`, `to_string` takes its precision from one table, one macro defines the unit types and the
// table references. The `//|` line mapping of the C++ header is dropped.
use crate::shim::*;
use std::marker::PhantomData;

// The text of a NUL-terminated buffer, without the NUL.
fn nul_terminated(buf: &[u8]) -> &[u8] {
    &buf[..buf.iter().position(|&b| b == 0).unwrap_or(buf.len())]
}

// ---- unit types
// The units are tuple structs over their table index (`MemoryUnits(unit)` is used by tools/difftest), one macro for all.

/// A unit type: its index into the five-entry unit table.
pub trait Values__UnitsEnum: Copy + 'static {
    fn as_usize(self) -> usize;
}

macro_rules! units_type {
    ($name:ident [$($v:ident),*]) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
        pub struct $name(pub u8);
        #[allow(non_upper_case_globals)]
        impl $name {
            units_type!(@consts 0u8; $($v)*);
        }
        impl Values__UnitsEnum for $name {
            fn as_usize(self) -> usize {
                self.0 as usize
            }
        }
    };
    (@consts $n:expr; $v:ident $($rest:ident)*) => {
        pub const $v: Self = Self($n);
        units_type!(@consts $n + 1; $($rest)*);
    };
    (@consts $n:expr;) => {};
}
units_type!(MemoryUnits [Bytes, KBytes, MBytes, GBytes, TBytes]);
units_type!(SpeedUnits [Byps, KByps, MByps, GByps, TByps]);
/// Storage values share the memory unit type (their table is base 1000, see `Config__storage`).
pub type StorageUnits = MemoryUnits;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Config__Base(pub u16);
impl Config__Base {
    pub const Kilo: Config__Base = Config__Base(1000);
    pub const Kibi: Config__Base = Config__Base(1024);
}

// ---- unit table

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Config__Units<UnitsEnum> {
    display_names_: [[u8; 32]; 5],
    multipliers_: [u64; 5],
    base_: Config__Base,
    _phantom: PhantomData<UnitsEnum>,
}

impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    pub fn new<Args: Config__Units__Args>(base: Config__Base, names: Args) -> Self {
        let mut this = Self { display_names_: [[0; 32]; 5], multipliers_: [0; 5], base_: base, _phantom: PhantomData };
        let mut val: u64 = 1;
        for multiplier in this.multipliers_.iter_mut() {
            *multiplier = val;
            val = val.wrapping_mul(base.0 as u64);
        }
        let mut idx: usize = 0;
        names.for_each(&mut |name: &[u8]| {
            this.set_name(idx, name);
            idx = idx.wrapping_add(1);
        });
        this
    }
    pub fn base(&self) -> usize {
        self.base_.0 as usize
    }
    pub fn display_name(&self, units: usize) -> &[u8] {
        // every entry is NUL-terminated (set_name writes a NUL within its 32 bytes, unset entries are all zero)
        self.display_names_.get(units).map_or(b"", |n| nul_terminated(n))
    }
    pub fn display_name__2(&self, multiplier: UnitsEnum) -> &[u8] {
        self.display_name(multiplier.as_usize())
    }
    pub fn multiplier(&self, multiplier: UnitsEnum) -> u64 {
        self.multipliers_[multiplier.as_usize()]
    }
    fn set_name(&mut self, idx: usize, name: &[u8]) {
        // [deviation: values.001]
        let name_len: usize = self.display_names_[idx].len();
        let (out, _) = crate::clients::format_into(&mut self.display_names_[idx], name_len.wrapping_sub(1), format_args!("{}", B(name)));
        self.display_names_[idx][out] = 0;
    }
}

// Glue for the variadic constructor: one tuple parameter, accepted element types.
pub trait Config__Units__Arg {
    fn as_sv(&self) -> &[u8];
}
impl<'a> Config__Units__Arg for &'a [u8] {
    fn as_sv(&self) -> &[u8] {
        *self
    }
}
impl<'a, const N: usize> Config__Units__Arg for &'a [u8; N] {
    fn as_sv(&self) -> &[u8] {
        &self[..]
    }
}
impl Config__Units__Arg for Vec<u8> {
    fn as_sv(&self) -> &[u8] {
        &self[..]
    }
}
pub trait Config__Units__Args {
    fn for_each(self, f: &mut dyn FnMut(&[u8]));
}
macro_rules! Config__Units__impl_args {
    ($($A:ident $a:ident),*) => {
        impl<$($A: Config__Units__Arg),*> Config__Units__Args for ($($A,)*) {
            fn for_each(self, f: &mut dyn FnMut(&[u8])) {
                let ($($a,)*) = self;
                $( f($a.as_sv()); )*
            }
        }
    };
}
Config__Units__impl_args!();
Config__Units__impl_args!(A0 a0);
Config__Units__impl_args!(A0 a0, A1 a1);
Config__Units__impl_args!(A0 a0, A1 a1, A2 a2);
Config__Units__impl_args!(A0 a0, A1 a1, A2 a2, A3 a3);
Config__Units__impl_args!(A0 a0, A1 a1, A2 a2, A3 a3, A4 a4);
Config__Units__impl_args!(A0 a0, A1 a1, A2 a2, A3 a3, A4 a4, A5 a5);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Config;

// ---- Value

pub type Value__Units<UnitsEnum> = UnitsEnum;

/// `units_` selects the unit table of the value (`Config__memory_ref`, ...), as the C++ template parameter does.
pub trait Value__units_<U>: Copy + 'static {
    fn get() -> &'static Config__Units<U>;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Value<U, Un> {
    base: u64,
    _units: PhantomData<(U, Un)>,
}
impl<U, Un> Default for Value<U, Un> {
    fn default() -> Self {
        Self { base: 0, _units: PhantomData }
    }
}

// Glue for `Value(Number, Units)`: integers wrap-multiply, floats multiply then truncate to u64.
pub trait Value__Number: Copy {
    fn mul_to_u64(self, m: u64) -> u64;
}
macro_rules! Value__Number__impl_int {
    ($($t:ty),*) => {$(
        impl Value__Number for $t {
            fn mul_to_u64(self, m: u64) -> u64 {
                (self as u64).wrapping_mul(m)
            }
        }
    )*};
}
Value__Number__impl_int!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);
impl Value__Number for f32 {
    fn mul_to_u64(self, m: u64) -> u64 {
        (self * (m as f32)) as u64
    }
}
impl Value__Number for f64 {
    fn mul_to_u64(self, m: u64) -> u64 {
        (self * (m as f64)) as u64
    }
}

// The precision table of to_string: a value below `limit` (in the current unit) is printed with `decimals` digits.
// The integral case (no fraction, below 999.5) is checked first. A row marked `last_unit_too` also applies when no
// larger unit exists.
const PRECISION: [(f64, usize, bool); 2] = [
    (99.995, 2, false), // 0.98 to 99.99 [deviation: values.003]
    (999.95, 1, true),  // 100.0 to 999.9 [deviation: values.004]
];

impl<U: Values__UnitsEnum, Un: Value__units_<U>> Value<U, Un> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn new__2(value: u64, multiple: U) -> Self {
        Self { base: value.wrapping_mul(Un::get().multiplier(multiple)), _units: PhantomData }
    }
    pub fn new__3<Number: Value__Number>(value: Number, multiple: U) -> Self {
        Self { base: value.mul_to_u64(Un::get().multiplier(multiple)), _units: PhantomData }
    }
    pub fn base_quantity(&self) -> u64 {
        self.base
    }
    pub fn is_zero(&self) -> bool {
        self.base == 0
    }
    pub fn count(&self, tgt: U) -> f64 {
        (self.base as f64) / (1.0 * (Un::get().multiplier(tgt) as f64))
    }
    pub fn units() -> &'static Config__Units<U> {
        Un::get()
    }

    /// The text of the value: the number with the precision of `PRECISION`, a space, the unit name.
    fn format(&self) -> String {
        let table = Un::get();
        let mut idx: usize = 0;
        let mut val: f64 = 1.0 * (self.base as f64);
        let has_next = |idx: usize| !table.display_name(idx.wrapping_add(1)).is_empty();
        let decimals = loop {
            if (val - val.floor()).abs() < 0.001 && (val < 999.5 || !has_next(idx)) {
                break 0; // [deviation: values.002]
            }
            if let Some(&(_, d, _)) = PRECISION.iter().find(|&&(limit, _, last_unit_too)| val < limit || (last_unit_too && !has_next(idx))) {
                break d;
            }
            val /= table.base() as f64;
            idx = idx.wrapping_add(1);
        };
        format!("{} {}", fmt_locale_float(val, decimals), B(table.display_name(idx)))
    }

    /// to_string into `buf` truncated to `buf.len() - 1` bytes plus a NUL; returns the text.
    pub fn to_string<'b>(&self, buf: &'b mut [u8]) -> &'b [u8] {
        let text = self.format();
        let n = text.len().min(buf.len().saturating_sub(1));
        if buf.is_empty() {
            return b"";
        }
        buf[..n].copy_from_slice(&text.as_bytes()[..n]);
        buf[n] = 0;
        nul_terminated(buf)
    }
    pub fn to_string__2(&self) -> Vec<u8> {
        self.format().into_bytes()
    }
    /// `to_string()` as a `String` (the inherent `to_string(buf)` above hides `ToString::to_string`).
    pub fn to_text(&self) -> String {
        self.format()
    }
}

impl<U: Values__UnitsEnum, Un: Value__units_<U>> std::fmt::Display for Value<U, Un> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.format())
    }
}

impl<U: Copy, Un: Copy> std::ops::Add for Value<U, Un> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self { base: self.base.wrapping_add(rhs.base), _units: PhantomData }
    }
}
impl<U: Copy, Un: Copy> std::ops::AddAssign for Value<U, Un> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}
impl<U: Copy, Un: Copy> std::ops::Mul<u64> for Value<U, Un> {
    type Output = Self;
    fn mul(self, rhs: u64) -> Self {
        Self { base: self.base.wrapping_mul(rhs), _units: PhantomData }
    }
}
impl<U: Copy, Un: Copy> std::ops::MulAssign<u64> for Value<U, Un> {
    fn mul_assign(&mut self, rhs: u64) {
        *self = *self * rhs;
    }
}
impl<U: Copy, Un: Copy> std::ops::Div<u64> for Value<U, Un> {
    type Output = Self;
    fn div(self, rhs: u64) -> Self {
        Self { base: self.base / rhs, _units: PhantomData }
    }
}
impl<U: Copy, Un: Copy> std::ops::DivAssign<u64> for Value<U, Un> {
    fn div_assign(&mut self, rhs: u64) {
        *self = *self / rhs;
    }
}

// ---- names kept for the callers written against the C++ operator names (peer_mgr.rs, torrent.rs): thin wrappers over `std::ops`
impl<U: Copy, Un: Copy> Value<U, Un> {
    pub fn operator_add(&self, that: &Self) -> Self {
        *self + *that
    }
    pub fn operator_add_assign(&mut self, that: &Self) -> &mut Self {
        *self += *that;
        self
    }
    pub fn operator_mul(&self, mult: u64) -> Self {
        *self * mult
    }
    pub fn operator_mul_assign(&mut self, mult: u64) -> &mut Self {
        *self *= mult;
        self
    }
    pub fn operator_div(&self, mult: u64) -> Self {
        *self / mult
    }
    pub fn operator_div_assign(&mut self, mult: u64) -> &mut Self {
        *self /= mult;
        self
    }
}

// ---- public names, kept as thin aliases
macro_rules! unit_table_ref {
    ($ref_:ident, $U:ty, $table:path) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        pub struct $ref_;
        impl Value__units_<$U> for $ref_ {
            fn get() -> &'static Config__Units<$U> {
                &$table
            }
        }
    };
}
unit_table_ref!(Config__memory_ref, MemoryUnits, crate::utils::Config__memory);
unit_table_ref!(Config__storage_ref, StorageUnits, crate::utils::Config__storage);
unit_table_ref!(Config__speed_ref, SpeedUnits, crate::utils::Config__speed);
pub type Memory = Value<MemoryUnits, Config__memory_ref>;
pub type Storage = Value<StorageUnits, Config__storage_ref>;
pub type Speed = Value<SpeedUnits, Config__speed_ref>;
