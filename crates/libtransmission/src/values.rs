use crate::*;
//@ upstream: libtransmission/values.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cmath> // for std::fabs(), std::floor()
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // for uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
use std::marker::PhantomData;
use std::os::raw::c_char;
//|
//| namespace libtransmission::Values
// [no-equivalent: namespace flattened]
//| {
//| enum class MemoryUnits : uint8_t
//| {
//|     Bytes,
//|     KBytes,
//|     MBytes,
//|     GBytes,
//|     TBytes
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct MemoryUnits(pub u8);
impl MemoryUnits {
    pub const Bytes: MemoryUnits = MemoryUnits(0);
    pub const KBytes: MemoryUnits = MemoryUnits(MemoryUnits::Bytes.0 + 1);
    pub const MBytes: MemoryUnits = MemoryUnits(MemoryUnits::KBytes.0 + 1);
    pub const GBytes: MemoryUnits = MemoryUnits(MemoryUnits::MBytes.0 + 1);
    pub const TBytes: MemoryUnits = MemoryUnits(MemoryUnits::GBytes.0 + 1);
}
// [gap: static_cast of a template enum parameter to an integer; glue trait implemented for the unit enums]
pub trait Values__UnitsEnum: Copy + 'static {
    fn as_usize(self) -> usize;
}
impl Values__UnitsEnum for MemoryUnits {
    fn as_usize(self) -> usize {
        self.0 as usize
    }
}
//|
//| using StorageUnits = MemoryUnits;
pub type StorageUnits = MemoryUnits;
//|
//| enum class SpeedUnits : uint8_t
//| {
//|     Byps,
//|     KByps,
//|     MByps,
//|     GByps,
//|     TByps
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct SpeedUnits(pub u8);
impl SpeedUnits {
    pub const Byps: SpeedUnits = SpeedUnits(0);
    pub const KByps: SpeedUnits = SpeedUnits(SpeedUnits::Byps.0 + 1);
    pub const MByps: SpeedUnits = SpeedUnits(SpeedUnits::KByps.0 + 1);
    pub const GByps: SpeedUnits = SpeedUnits(SpeedUnits::MByps.0 + 1);
    pub const TByps: SpeedUnits = SpeedUnits(SpeedUnits::GByps.0 + 1);
}
impl Values__UnitsEnum for SpeedUnits {
    fn as_usize(self) -> usize {
        self.0 as usize
    }
}
//|
//| struct Config
//| {
//|     enum class Base : uint16_t
//|     {
//|         Kilo = 1000U,
//|         Kibi = 1024U
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Config__Base(pub u16);
impl Config__Base {
    pub const Kilo: Config__Base = Config__Base(1000);
    pub const Kibi: Config__Base = Config__Base(1024);
}
//|
//|     template<typename UnitsEnum>
//|     struct Units
//|     {
//|         template<typename... Names> // NOLINTNEXTLINE(google-explicit-constructor, cppcoreguidelines-pro-type-member-init)
//|         Units(Base base, Names... names) noexcept
//|         {
impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    pub fn new<Args: Config__Units__Args>(base: Config__Base, names: Args) -> Self {
        let mut this = Self { display_names_: [[0; 32]; 5], multipliers_: [0; 5], base_: Config__Base(0), _phantom: PhantomData };
//|             set_base(base);
        this.set_base(base);
//|
//|             auto idx = size_t{ 0U };
        let mut idx: usize = 0;
//|             (set_name(idx++, names), ...);
        names.for_each(&mut |name: &[u8]| {
            this.set_name(idx, name);
            idx = idx.wrapping_add(1);
        });
//|         }
        this
    }
}
//|
//|         [[nodiscard]] constexpr auto base() const noexcept
//|         {
impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    pub fn base(&self) -> usize {
//|             return static_cast<size_t>(base_);
        return self.base_.0 as usize;
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto display_name(size_t units) const noexcept
//|         {
impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    pub fn display_name(&self, units: usize) -> &[u8] {
//|             return std::string_view{ units < std::size(display_names_) ? std::data(display_names_[units]) : "" };
        let p: *const c_char = if units < self.display_names_.len() {
            self.display_names_[units].as_ptr() as *const c_char
        } else {
            c"".as_ptr()
        };
        // SAFETY: every display_names_ entry is NUL-terminated (set_name writes a NUL within its 32 bytes, unset entries are all zero), and "" is a C literal.
        return unsafe { cstr_to_sv(p) };
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto display_name(UnitsEnum multiplier) const noexcept
//|         {
impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    pub fn display_name__2(&self, multiplier: UnitsEnum) -> &[u8] {
//|             return display_name(static_cast<size_t>(multiplier));
        return self.display_name(multiplier.as_usize());
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto multiplier(UnitsEnum multiplier) const noexcept
//|         {
impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    pub fn multiplier(&self, multiplier: UnitsEnum) -> u64 {
//|             return multipliers_[static_cast<int>(multiplier)];
        return self.multipliers_[(multiplier.as_usize() as i32) as usize];
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         constexpr void set_base(Base base) noexcept
//|         {
impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    fn set_base(&mut self, base: Config__Base) {
//|             base_ = base;
        self.base_ = base;
//|
//|             auto val = uint64_t{ 1U };
        let mut val: u64 = 1;
//|             for (auto& multiplier : multipliers_)
//|             {
        for multiplier in self.multipliers_.iter_mut() {
//|                 multiplier = val;
            *multiplier = val;
//|                 val *= static_cast<size_t>(base);
            val = val.wrapping_mul((base.0 as usize) as u64);
//|             }
        }
//|         }
    }
}
//|
//|         void set_name(size_t idx, std::string_view name)
//|         {
impl<UnitsEnum: Values__UnitsEnum> Config__Units<UnitsEnum> {
    fn set_name(&mut self, idx: usize, name: &[u8]) {
//|             *fmt::format_to_n(std::data(display_names_[idx]), std::size(display_names_[idx]) - 1, "{:s}", name).out = '\0';
        // [deviation: values.001]
        // SAFETY: display_names_[idx] has 32 bytes; at most len - 1 are written and the NUL lands at index <= 31.
        unsafe { *format_to_n(self.display_names_[idx].as_mut_ptr(), self.display_names_[idx].len().wrapping_sub(1), format_args!("{}", B(name))).out = 0; }
//|         }
    }
}
//|
//|         std::array<std::array<char, 32>, 5> display_names_ = {};
// [no-equivalent: field; see struct Config__Units below]
//|         std::array<uint64_t, 5> multipliers_;
// [no-equivalent: field; see struct Config__Units below]
//|         Base base_ = {};
// [no-equivalent: field; see struct Config__Units below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Config__Units<UnitsEnum> {
    display_names_: [[u8; 32]; 5],
    multipliers_: [u64; 5],
    base_: Config__Base,
    _phantom: PhantomData<UnitsEnum>,
}
// Glue for the variadic constructor (R4.6): one tuple parameter, accepted element types.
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
impl Config__Units__Arg for *const c_char {
    fn as_sv(&self) -> &[u8] {
        // SAFETY: the caller passes a NUL-terminated C string, as std::string_view{ char const* } requires upstream.
        unsafe { cstr_to_sv(*self) }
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
//|
//|     static Units<MemoryUnits> memory;
// [no-equivalent: declaration; definition in source section]
// [gap: static data members Config::memory, speed and storage are defined in utils.cc; they are statics Config__memory, Config__speed, Config__storage of module utils]
//|     static Units<SpeedUnits> speed;
// [no-equivalent: declaration; definition in source section]
//|     static Units<StorageUnits> storage;
// [no-equivalent: declaration; definition in source section]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Config;
//|
//| template<typename UnitsEnum, Config::Units<UnitsEnum> const& units_>
//| class Value
//| {
//| public:
// [no-equivalent: access specifier]
//|     using Units = UnitsEnum;
pub type Value__Units<UnitsEnum> = UnitsEnum;
//|
//|     constexpr Value() = default;
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn new() -> Self {
        Self { base_quantity_: 0, _phantom: PhantomData }
    }
}
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Default for Value<UnitsEnum, units_> {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     constexpr Value(uint64_t value, Units multiple)
//|         : base_quantity_{ value * units_.multiplier(multiple) }
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn new__2(value: u64, multiple: UnitsEnum) -> Self {
        let mut this = Self { base_quantity_: value.wrapping_mul(<units_ as Value__units_<UnitsEnum>>::get().multiplier(multiple)), _phantom: PhantomData };
//|     }
        this
    }
}
//|
//|     template<typename Number>
//|     Value(Number value, Units multiple)
//|         : base_quantity_{ static_cast<uint64_t>(value * units_.multiplier(multiple)) }
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn new__3<Number: Value__Number>(value: Number, multiple: UnitsEnum) -> Self {
        let mut this = Self { base_quantity_: value.mul_to_u64(<units_ as Value__units_<UnitsEnum>>::get().multiplier(multiple)), _phantom: PhantomData };
//|     }
        this
    }
}
//|
//|     [[nodiscard]] constexpr auto base_quantity() const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn base_quantity(&self) -> u64 {
//|         return base_quantity_;
        return self.base_quantity_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_zero() const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn is_zero(&self) -> bool {
//|         return base_quantity_ == 0U;
        return self.base_quantity_ == 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto count(Units tgt) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn count(&self, tgt: UnitsEnum) -> f64 {
//|         return base_quantity_ / (1.0 * units_.multiplier(tgt));
        return (self.base_quantity_ as f64) / (1.0 * (<units_ as Value__units_<UnitsEnum>>::get().multiplier(tgt) as f64));
//|     }
    }
}
//|
//|     constexpr auto& operator+=(Value const& that) noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_add_assign(&mut self, that: &Self) -> &mut Self {
//|         base_quantity_ += that.base_quantity_;
        self.base_quantity_ = self.base_quantity_.wrapping_add(that.base_quantity_);
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator+(Value const& that) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_add(&self, that: &Self) -> Self {
//|         auto ret = *this;
        let mut ret = *self;
//|         return ret += that;
        return *ret.operator_add_assign(that);
//|     }
    }
}
//|
//|     constexpr auto& operator*=(uint64_t mult) noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_mul_assign(&mut self, mult: u64) -> &mut Self {
//|         base_quantity_ *= mult;
        self.base_quantity_ = self.base_quantity_.wrapping_mul(mult);
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator*(uint64_t mult) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_mul(&self, mult: u64) -> Self {
//|         auto ret = *this;
        let mut ret = *self;
//|         return ret *= mult;
        return *ret.operator_mul_assign(mult);
//|     }
    }
}
//|
//|     constexpr auto& operator/=(uint64_t mult) noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_div_assign(&mut self, mult: u64) -> &mut Self {
//|         base_quantity_ /= mult;
        self.base_quantity_ /= mult;
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator/(uint64_t mult) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_div(&self, mult: u64) -> Self {
//|         auto ret = *this;
        let mut ret = *self;
//|         return ret /= mult;
        return *ret.operator_div_assign(mult);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator<(Value const& that) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_lt(&self, that: &Self) -> bool {
//|         return compare(that) < 0;
        return self.compare(that) < 0;
//|     }
    }
}
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> PartialOrd for Value<UnitsEnum, units_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self.operator_lt(other) {
            Some(std::cmp::Ordering::Less)
        } else if other.operator_lt(self) {
            Some(std::cmp::Ordering::Greater)
        } else {
            Some(std::cmp::Ordering::Equal)
        }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator<=(Value const& that) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_le(&self, that: &Self) -> bool {
//|         return compare(that) <= 0;
        return self.compare(that) <= 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator==(Value const& that) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_eq(&self, that: &Self) -> bool {
//|         return compare(that) == 0;
        return self.compare(that) == 0;
//|     }
    }
}
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> PartialEq for Value<UnitsEnum, units_> {
    fn eq(&self, other: &Self) -> bool {
        self.operator_eq(other)
    }
}
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Eq for Value<UnitsEnum, units_> {}
//|
//|     [[nodiscard]] constexpr auto operator!=(Value const& that) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_ne(&self, that: &Self) -> bool {
//|         return compare(that) != 0;
        return self.compare(that) != 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator>(Value const& that) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_gt(&self, that: &Self) -> bool {
//|         return compare(that) > 0;
        return self.compare(that) > 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator>=(Value const& that) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn operator_ge(&self, that: &Self) -> bool {
//|         return compare(that) >= 0;
        return self.compare(that) >= 0;
//|     }
    }
}
//|
//|     std::string_view to_string(char* buf, size_t buflen) const noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn to_string(&self, buf: *mut c_char, buflen: usize) -> &[u8] {
//|         auto idx = size_t{ 0 };
        let mut idx: usize = 0;
//|         auto val = 1.0 * base_quantity_;
        let mut val: f64 = 1.0 * (self.base_quantity_ as f64);
//|         for (;;)
//|         {
        loop {
//|             if (std::fabs(val - std::floor(val)) < 0.001 && (val < 999.5 || std::empty(units_.display_name(idx + 1))))
//|             {
            if (val - val.floor()).abs() < 0.001 && (val < 999.5 || <units_ as Value__units_<UnitsEnum>>::get().display_name(idx.wrapping_add(1)).is_empty()) {
//|                 *fmt::format_to_n(buf, buflen - 1, "{:.0Lf} {:s}", val, units_.display_name(idx)).out = '\0';
                // [deviation: values.002]
                // SAFETY: buf is writable for buflen bytes as upstream requires; at most buflen - 1 bytes are written, then the NUL.
                unsafe { *format_to_n(buf, buflen.wrapping_sub(1), format_args!("{} {}", fmt_locale_float(val, 0), B(<units_ as Value__units_<UnitsEnum>>::get().display_name(idx)))).out = 0; }
//|                 return buf;
                // SAFETY: buf now holds a NUL-terminated string.
                return unsafe { cstr_to_sv(buf) };
//|             }
            }
//|
//|             if (val < 99.995) // 0.98 to 99.99
//|             {
            if val < 99.995 {
//|                 *fmt::format_to_n(buf, buflen - 1, "{:.2Lf} {:s}", val, units_.display_name(idx)).out = '\0';
                // [deviation: values.003]
                // SAFETY: buf is writable for buflen bytes as upstream requires; at most buflen - 1 bytes are written, then the NUL.
                unsafe { *format_to_n(buf, buflen.wrapping_sub(1), format_args!("{} {}", fmt_locale_float(val, 2), B(<units_ as Value__units_<UnitsEnum>>::get().display_name(idx)))).out = 0; }
//|                 return buf;
                // SAFETY: buf now holds a NUL-terminated string.
                return unsafe { cstr_to_sv(buf) };
//|             }
            }
//|
//|             if (val < 999.95 || std::empty(units_.display_name(idx + 1))) // 100.0 to 999.9
//|             {
            if val < 999.95 || <units_ as Value__units_<UnitsEnum>>::get().display_name(idx.wrapping_add(1)).is_empty() {
//|                 *fmt::format_to_n(buf, buflen - 1, "{:.1Lf} {:s}", val, units_.display_name(idx)).out = '\0';
                // [deviation: values.004]
                // SAFETY: buf is writable for buflen bytes as upstream requires; at most buflen - 1 bytes are written, then the NUL.
                unsafe { *format_to_n(buf, buflen.wrapping_sub(1), format_args!("{} {}", fmt_locale_float(val, 1), B(<units_ as Value__units_<UnitsEnum>>::get().display_name(idx)))).out = 0; }
//|                 return buf;
                // SAFETY: buf now holds a NUL-terminated string.
                return unsafe { cstr_to_sv(buf) };
//|             }
            }
//|
//|             val /= units_.base();
            val /= (<units_ as Value__units_<UnitsEnum>>::get().base() as f64);
//|             ++idx;
            idx = idx.wrapping_add(1);
//|         }
        }
//|     }
    }
}
//|
//|     [[nodiscard]] std::string to_string() const
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn to_string__2(&self) -> Vec<u8> {
//|         auto buf = std::array<char, 64>{};
        let mut buf: [u8; 64] = [0; 64];
//|         return std::string{ to_string(std::data(buf), std::size(buf)) };
        return self.to_string(buf.as_mut_ptr() as *mut c_char, buf.len()).to_vec();
//|     }
    }
}
//|
//|     [[nodiscard]] static constexpr auto const& units() noexcept
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    pub fn units() -> &'static Config__Units<UnitsEnum> {
//|         return units_;
        return <units_ as Value__units_<UnitsEnum>>::get();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     uint64_t base_quantity_ = {};
// [no-equivalent: field; see struct Value below]
//|
//|     [[nodiscard]] constexpr int compare(Value const& that) const noexcept // <=>
//|     {
impl<UnitsEnum: Values__UnitsEnum, units_: Value__units_<UnitsEnum>> Value<UnitsEnum, units_> {
    fn compare(&self, that: &Self) -> i32 {
//|         if (base_quantity_ < that.base_quantity_)
//|         {
        if self.base_quantity_ < that.base_quantity_ {
//|             return -1;
            return -1;
//|         }
        }
//|
//|         if (base_quantity_ > that.base_quantity_)
//|         {
        if self.base_quantity_ > that.base_quantity_ {
//|             return 1;
            return 1;
//|         }
        }
//|
//|         return 0;
        return 0;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Value<UnitsEnum, units_> {
    base_quantity_: u64,
    _phantom: PhantomData<(UnitsEnum, units_)>,
}
pub trait Value__units_<UnitsEnum>: Copy + 'static {
    fn get() -> &'static Config__Units<UnitsEnum>;
}
// [gap: template arithmetic on Number (value * uint64_t, then static_cast<uint64_t>); glue trait implemented for the integer and floating types]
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
//|
//| using Memory = Value<MemoryUnits, Config::memory>;
#[derive(Clone, Copy, Debug)]
pub struct Config__memory_ref;
impl Value__units_<MemoryUnits> for Config__memory_ref {
    fn get() -> &'static Config__Units<MemoryUnits> {
        // SAFETY: the static is initialised on first access and, as upstream, is not mutated while Values are in use.
        unsafe { crate::utils::Config__memory.get() }
    }
}
pub type Memory = Value<MemoryUnits, Config__memory_ref>;
//| using Storage = Value<StorageUnits, Config::storage>;
#[derive(Clone, Copy, Debug)]
pub struct Config__storage_ref;
impl Value__units_<StorageUnits> for Config__storage_ref {
    fn get() -> &'static Config__Units<StorageUnits> {
        // SAFETY: the static is initialised on first access and, as upstream, is not mutated while Values are in use.
        unsafe { crate::utils::Config__storage.get() }
    }
}
pub type Storage = Value<StorageUnits, Config__storage_ref>;
//| using Speed = Value<SpeedUnits, Config::speed>;
#[derive(Clone, Copy, Debug)]
pub struct Config__speed_ref;
impl Value__units_<SpeedUnits> for Config__speed_ref {
    fn get() -> &'static Config__Units<SpeedUnits> {
        // SAFETY: the static is initialised on first access and, as upstream, is not mutated while Values are in use.
        unsafe { crate::utils::Config__speed.get() }
    }
}
pub type Speed = Value<SpeedUnits, Config__speed_ref>;
//|
//| } // namespace libtransmission::Values
// [no-equivalent: namespace flattened]
