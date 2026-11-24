use crate::*;
//@ upstream: libtransmission/interned-string.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
use std::ffi::c_char;
//|
//| #include "libtransmission/quark.h"
use crate::quark::*;
//|
//| /**
//|  * Helper functions wrapped around tr_quark
//|  */
//| class tr_interned_string
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_interned_string() = default;
impl tr_interned_string {
    pub fn new() -> Self {
        Self { quark_: TR_KEY_NONE, sz_: c"".to_bytes_with_nul() }
    }
}
impl Default for tr_interned_string {
    fn default() -> Self { Self::new() }
}
//|
//|     explicit tr_interned_string(tr_quark quark)
//|         : quark_{ quark }
//|         , sv_{ tr_quark_get_string_view(quark_) }
//|     {
impl tr_interned_string {
    pub fn new__2(quark: tr_quark) -> Self {
        let mut this = Self { quark_: quark, sz_: c"".to_bytes_with_nul() };
        this.sz_ = tr_quark_get_bytes_with_nul(this.quark_);
//|     }
        this
    }
}
//|
//|     explicit tr_interned_string(std::string_view sv)
//|         : tr_interned_string{ tr_quark_new(sv) }
//|     {
impl tr_interned_string {
    pub fn new__3(sv: &[u8]) -> Self {
        let mut this = Self::new__2(tr_quark_new(sv));
//|     }
        this
    }
}
//|
//|     explicit tr_interned_string(char const* c_str)
//|         : tr_interned_string{ std::string_view{ c_str != nullptr ? c_str : "" } }
//|     {
impl tr_interned_string {
    // `None` is the C nullptr, read as "".
    pub fn new__4(c_str: Option<&std::ffi::CStr>) -> Self {
        let mut this = Self::new__3(c_str.map_or(&[][..], |c| c.to_bytes()));
//|     }
        this
    }
}
//|
//|     tr_interned_string& operator=(tr_quark quark)
//|     {
impl tr_interned_string {
    pub fn operator_assign(&mut self, quark: tr_quark) -> &mut tr_interned_string {
//|         quark_ = quark;
        self.quark_ = quark;
//|         sv_ = tr_quark_get_string_view(quark_);
        self.sz_ = tr_quark_get_bytes_with_nul(self.quark_);
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     tr_interned_string& operator=(std::string_view sv)
//|     {
impl tr_interned_string {
    pub fn operator_assign__2(&mut self, sv: &[u8]) -> &mut tr_interned_string {
//|         return *this = tr_quark_new(sv);
        return self.operator_assign(tr_quark_new(sv));
//|     }
    }
}
//|
//|     tr_interned_string& operator=(char const* c_str)
//|     {
impl tr_interned_string {
    pub fn operator_assign__3(&mut self, c_str: Option<&std::ffi::CStr>) -> &mut tr_interned_string {
//|         return *this = std::string_view{ c_str != nullptr ? c_str : "" };
        return self.operator_assign__2(c_str.map_or(&[][..], |c| c.to_bytes()));
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto quark() const noexcept
//|     {
impl tr_interned_string {
    pub fn quark(&self) -> tr_quark {
//|         return quark_;
        return self.quark_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto sv() const noexcept
//|     {
impl tr_interned_string {
    // UNS-07: the same bytes as `sv()` with the `'static` lifetime of the quark table they live in (callers that keep the slice past the borrow of the string, e.g. buildSearchPathArray)
    pub fn sv_static(&self) -> &'static [u8] {
        return self.sz_.split_last().map_or(self.sz_, |(_, s)| s);
    }
}
impl tr_interned_string {
    pub fn sv(&self) -> &[u8] {
//|         return sv_;
        // sz_ is the NUL-inclusive slice (len + 1 bytes); sv() drops the terminator
        return self.sz_.split_last().map_or(self.sz_, |(_, s)| s);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr char const* c_str() const noexcept
//|     {
impl tr_interned_string {
    pub fn c_str(&self) -> *const c_char {
//|         return std::data(sv()); // tr_quark strs are always zero-terminated
        return self.sz_.as_ptr() as *const c_char;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto data() const noexcept
//|     {
impl tr_interned_string {
    pub fn data(&self) -> *const c_char {
//|         return std::data(sv());
        return self.sz_.as_ptr() as *const c_char;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto empty() const noexcept
//|     {
impl tr_interned_string {
    pub fn empty(&self) -> bool {
//|         return quark_ == TR_KEY_NONE;
        return self.quark_ == TR_KEY_NONE;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto size() const noexcept
//|     {
impl tr_interned_string {
    pub fn size(&self) -> usize {
//|         return std::size(sv());
        return self.sv().len();
//|     }
    }
}
//|
//|     constexpr void clear()
//|     {
impl tr_interned_string {
    pub fn clear(&mut self) {
//|         *this = tr_interned_string{};
        *self = tr_interned_string::new();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto begin() const noexcept
//|     {
impl tr_interned_string {
    pub fn begin(&self) -> usize {
//|         return std::begin(sv());
        return 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto end() const noexcept
//|     {
impl tr_interned_string {
    pub fn end(&self) -> usize {
//|         return std::end(sv());
        return self.sv().len();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto rbegin() const noexcept
//|     {
impl tr_interned_string {
    pub fn rbegin(&self) -> std::iter::Rev<std::slice::Iter<'_, u8>> {
//|         return std::rbegin(sv());
        return self.sv().iter().rev();
//|     }
    }
}
//|     [[nodiscard]] constexpr auto rend() const noexcept
//|     {
impl tr_interned_string {
    pub fn rend(&self) -> usize {
        // [gap: std::rend reverse iterator over string_view; translated as the begin position]
//|         return std::rend(sv());
        return 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto compare(tr_interned_string const& that) const noexcept // <=>
//|     {
impl tr_interned_string {
    pub fn compare(&self, that: &tr_interned_string) -> i32 {
//|         if (this->quark() < that.quark())
//|         {
        if self.quark() < that.quark() {
//|             return -1;
            return -1;
//|         }
        }
//|
//|         if (this->quark() > that.quark())
//|         {
        if self.quark() > that.quark() {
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
//|
//|     [[nodiscard]] constexpr bool operator<(tr_interned_string const& that) const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_lt(&self, that: &tr_interned_string) -> bool {
//|         return this->compare(that) < 0;
        return self.compare(that) < 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool operator>(tr_interned_string const& that) const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_gt(&self, that: &tr_interned_string) -> bool {
//|         return this->compare(that) > 0;
        return self.compare(that) > 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool operator==(tr_interned_string const& that) const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_eq(&self, that: &tr_interned_string) -> bool {
//|         return this->compare(that) == 0;
        return self.compare(that) == 0;
//|     }
    }
}
//|     [[nodiscard]] constexpr bool operator!=(tr_interned_string const& that) const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_ne(&self, that: &tr_interned_string) -> bool {
//|         return this->compare(that) != 0;
        return self.compare(that) != 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator==(std::string_view that) const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_eq__2(&self, that: &[u8]) -> bool {
//|         return sv() == that;
        return self.sv() == that;
//|     }
    }
}
//|     [[nodiscard]] constexpr auto operator!=(std::string_view that) const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_ne__2(&self, that: &[u8]) -> bool {
//|         return sv() != that;
        return self.sv() != that;
//|     }
    }
}
//|     [[nodiscard]] constexpr bool operator==(char const* that) const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_eq__3(&self, that: Option<&std::ffi::CStr>) -> bool {
//|         return *this == std::string_view{ that != nullptr ? that : "" };
        return self.operator_eq__2(that.map_or(&[][..], |c| c.to_bytes()));
//|     }
    }
}
//|     [[nodiscard]] constexpr bool operator!=(char const* that) const noexcept
//|     {
impl tr_interned_string {
    // Raw-pointer form: it has no caller now (UNS-07 moved the last one to `operator_ne__4`); a DC-03 candidate (unused public API is removed only in DC-03, PD-3)
    /// # Safety
    /// `that` must be null or point to a NUL-terminated C string.
    // SAFETY: the contract is the `# Safety` section above
    pub unsafe fn operator_ne__3(&self, that: *const c_char) -> bool {
//|         return *this != std::string_view{ that != nullptr ? that : "" };
        // SAFETY: a non-null `that` is a NUL-terminated C string supplied by the caller, as in upstream.
        return self.operator_ne__4(if that.is_null() { None } else { Some(unsafe { std::ffi::CStr::from_ptr(that) }) });
//|     }
    }
}
impl tr_interned_string {
    pub fn operator_ne__4(&self, that: Option<&std::ffi::CStr>) -> bool {
        return self.operator_ne__2(that.map_or(&[][..], |c| c.to_bytes()));
    }
}
//|
//|     // NOLINTNEXTLINE(google-explicit-constructor)
//|     [[nodiscard]] constexpr operator std::string_view() const noexcept
//|     {
impl tr_interned_string {
    pub fn operator_string_view(&self) -> &[u8] {
//|         return sv();
        return self.sv();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_quark quark_ = TR_KEY_NONE;
// [no-equivalent: field; see struct tr_interned_string below]
//|     std::string_view sv_;
// [no-equivalent: field; see struct tr_interned_string below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_interned_string {
    quark_: tr_quark,
    // the string with its trailing NUL (len + 1 bytes): c_str() reads the NUL inside this slice's provenance
    sz_: &'static [u8],
}
impl PartialEq for tr_interned_string {
    fn eq(&self, that: &Self) -> bool {
        self.operator_eq(that)
    }
}
impl Eq for tr_interned_string {}
impl PartialOrd for tr_interned_string {
    fn partial_cmp(&self, that: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(that))
    }
}
impl Ord for tr_interned_string {
    fn cmp(&self, that: &Self) -> std::cmp::Ordering {
        self.compare(that).cmp(&0)
    }
}
//|
//| template<>
//| struct fmt::formatter<tr_interned_string> : formatter<std::string_view>
//| {
impl std::fmt::Display for tr_interned_string {
//|     template<typename FormatContext>
//|     constexpr auto format(tr_interned_string const& is, FormatContext& ctx) const
//|     {
    fn fmt(&self, ctx: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//|         return formatter<std::string_view>::format(is.sv(), ctx);
        return std::fmt::Display::fmt(&B(self.sv()), ctx);
//|     }
    }
//| };
}
// SHIM-B10/SHIM-B9: the Display above writes escaped text (through B), so bformat! and
// fmt_runtime pass it through unchanged.
impl crate::shim::strings::BEscaped for tr_interned_string {}
impl crate::shim::FmtArg for tr_interned_string {
    fn escaped(&self) -> String {
        self.to_string()
    }
}
