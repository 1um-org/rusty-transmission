use crate::*;
//@ upstream: libtransmission/variant.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <algorithm> // std::move()
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C++ standard library]
//| #include <functional> // std::invoke
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits> // std::is_same_v
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::pair
// [no-equivalent: #include of C++ standard library]
//| #include <variant>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/tr-macros.h" // TR_CONSTEXPR20
use crate::shim::*;
use crate::tr_macros::*;
use std::os::raw::{c_char, c_void};
//|
//| /**
//|  * A variant that holds typical benc/json types: bool, int,
//|  * double, string, vectors of variants, and maps of variants.
//|  * Useful when serializing / deserializing benc/json data.
//|  *
//|  * @see tr_variant_serde
//|  */
//| struct tr_variant
//| {
//| public:
// [no-equivalent: access specifier]
//|     enum Type : uint8_t
//|     {
//|         NoneIndex,
//|         NullIndex,
//|         BoolIndex,
//|         IntIndex,
//|         DoubleIndex,
//|         StringIndex,
//|         StringViewIndex,
//|         VectorIndex,
//|         MapIndex
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_variant__Type(pub u8);
impl tr_variant {
    pub const NoneIndex: tr_variant__Type = tr_variant__Type(0);
    pub const NullIndex: tr_variant__Type = tr_variant__Type(tr_variant::NoneIndex.0 + 1);
    pub const BoolIndex: tr_variant__Type = tr_variant__Type(tr_variant::NullIndex.0 + 1);
    pub const IntIndex: tr_variant__Type = tr_variant__Type(tr_variant::BoolIndex.0 + 1);
    pub const DoubleIndex: tr_variant__Type = tr_variant__Type(tr_variant::IntIndex.0 + 1);
    pub const StringIndex: tr_variant__Type = tr_variant__Type(tr_variant::DoubleIndex.0 + 1);
    pub const StringViewIndex: tr_variant__Type = tr_variant__Type(tr_variant::StringIndex.0 + 1);
    pub const VectorIndex: tr_variant__Type = tr_variant__Type(tr_variant::StringViewIndex.0 + 1);
    pub const MapIndex: tr_variant__Type = tr_variant__Type(tr_variant::VectorIndex.0 + 1);
}
//|
//|     using Vector = std::vector<tr_variant>;
pub type tr_variant__Vector = Vec<tr_variant>;
//|
//|     class Map
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         Map() = default;
impl tr_variant__Map {
    pub fn new() -> Self {
        Self { vec_: Vec::new() }
    }
}
impl Default for tr_variant__Map {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|         explicit Map(size_t const n_reserve)
//|         {
impl tr_variant__Map {
    pub fn new__2(n_reserve: usize) -> Self {
        let mut this = Self { vec_: Vec::new() };
//|             vec_.reserve(n_reserve);
        this.vec_.reserve(n_reserve);
//|         }
        this
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto begin() noexcept
//|         {
impl tr_variant__Map {
    pub fn begin(&mut self) -> usize {
//|             return std::begin(vec_);
        return 0;
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto begin() const noexcept
//|         {
impl tr_variant__Map {
    pub fn begin__2(&self) -> usize {
//|             return std::cbegin(vec_);
        return 0;
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto cbegin() const noexcept
//|         {
impl tr_variant__Map {
    pub fn cbegin(&self) -> usize {
//|             return std::cbegin(vec_);
        return 0;
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto end() noexcept
//|         {
impl tr_variant__Map {
    pub fn end(&mut self) -> usize {
//|             return std::end(vec_);
        return self.vec_.len();
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto end() const noexcept
//|         {
impl tr_variant__Map {
    pub fn end__2(&self) -> usize {
//|             return std::cend(vec_);
        return self.vec_.len();
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto cend() const noexcept
//|         {
impl tr_variant__Map {
    pub fn cend(&self) -> usize {
//|             return std::cend(vec_);
        return self.vec_.len();
//|         }
    }
}
impl tr_variant__Map {
    // [deviation: variant.009] entries match by id, or by bytes against the string of `key` when the entry's key was
    // never interned (parsed unknown keys are owned bytes, interned only on demand)
    fn key_predicate(&self, key: tr_quark) -> impl Fn(&(tr_variant__MapKey, tr_variant)) -> bool {
        let sv: std::cell::OnceCell<&'static [u8]> = std::cell::OnceCell::new();
        return move |item| match item.0.known_quark() {
            Some(q) => q == key,
            None => item.0.bytes() == *sv.get_or_init(|| tr_quark_get_string_view(key)),
        };
    }
    // Same search by a map key (id when both are interned, else bytes); never interns.
    fn find_map_key_pos(&self, key: &tr_variant__MapKey) -> usize {
        return self.vec_.iter().position(|item| item.0.same_key(key)).unwrap_or(self.vec_.len());
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto find(tr_quark const key) noexcept
//|         {
impl tr_variant__Map {
    pub fn find(&mut self, key: tr_quark) -> usize {
//|             auto const predicate = [key](auto const& item)
//|             {
        // [deviation: variant.009] see find_key_pos
        let predicate = self.key_predicate(key);
//|                 return item.first == key;
//|             };
//|             return std::find_if(std::begin(vec_), std::end(vec_), predicate);
        return self.vec_.iter().position(predicate).unwrap_or(self.vec_.len());
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto find(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
    pub fn find__2(&self, key: tr_quark) -> usize {
//|             return Vector::const_iterator{ const_cast<Map*>(this)->find(key) };
        // [deviation: variant.005]
        // upstream const_cast<Map*>(this)->find(key) is UB-prone under Stacked Borrows; same search through &self
        return self.vec_.iter().position(self.key_predicate(key)).unwrap_or(self.vec_.len());
//|         }
    }
}
//|
//|         [[nodiscard]] auto contains(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
    pub fn contains(&self, key: tr_quark) -> bool {
//|             return find(key) != end(); // NOLINT(readability-container-contains)
        return self.find__2(key) != self.end__2();
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto size() const noexcept
//|         {
impl tr_variant__Map {
    pub fn size(&self) -> usize {
//|             return std::size(vec_);
        return self.vec_.len();
//|         }
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto empty() const noexcept
//|         {
impl tr_variant__Map {
    pub fn empty(&self) -> bool {
//|             return std::empty(vec_);
        return self.vec_.is_empty();
//|         }
    }
}
//|
//|         void reserve(size_t const new_cap)
//|         {
impl tr_variant__Map {
    pub fn reserve(&mut self, new_cap: usize) {
//|             vec_.reserve(std::max(new_cap, size_t{ 16U }));
        // C++ reserve() takes the total capacity; Vec::reserve takes the extra room past len() (VARIANT-B4).
        self.vec_.reserve(std::cmp::max(new_cap, 16).saturating_sub(self.vec_.len()));
//|         }
    }
}
//|
//|         auto erase(tr_quark const key)
//|         {
impl tr_variant__Map {
    pub fn erase(&mut self, key: tr_quark) -> u32 {
//|             if (auto iter = find(key); iter != end())
//|             {
        {
            let mut iter = self.find(key);
            if iter != self.end() {
//|                 vec_.erase(iter);
                self.vec_.remove(iter);
//|                 return 1U;
                return 1;
//|             }
            }
        }
//|
//|             return 0U;
        return 0;
//|         }
    }
}
//|
//|         bool replace_key(tr_quark const old_key, tr_quark const new_key)
//|         {
impl tr_variant__Map {
    pub fn replace_key(&mut self, old_key: tr_quark, new_key: tr_quark) -> bool {
//|             if (contains(new_key))
//|             {
        if self.contains(new_key) {
//|                 return false;
            return false;
//|             }
        }
//|
//|             auto iter = find(old_key);
        let mut iter = self.find(old_key);
//|             if (iter == end())
//|             {
        if iter == self.end() {
//|                 return false;
            return false;
//|             }
        }
//|
//|             iter->first = new_key;
        self.vec_[iter].0 = tr_variant__MapKey::from_quark(new_key);
//|             return true;
        return true;
//|         }
    }
}
//|
//|         [[nodiscard]] tr_variant& operator[](tr_quark const& key)
//|         {
impl tr_variant__Map {
    pub fn operator_index(&mut self, key: &tr_quark) -> &mut tr_variant {
//|             if (auto const iter = find(key); iter != end())
//|             {
        {
            let iter = self.find(*key);
            if iter != self.end() {
//|                 return iter->second;
                return &mut self.vec_[iter].1;
//|             }
            }
        }
//|
//|             return vec_.emplace_back(key, tr_variant{}).second;
        self.vec_.push((tr_variant__MapKey::from_quark(*key), tr_variant::new()));
        return &mut self.vec_.last_mut().unwrap().1;
//|         }
    }
}
impl tr_variant__Map {
    // [deviation: variant.009] `operator_index` for a parsed key: the key is stored as given (owned bytes when unknown), never interned
    pub fn operator_index_key(&mut self, key: tr_variant__MapKey) -> &mut tr_variant {
        let iter = self.find_map_key_pos(&key);
        if iter != self.end() {
            return &mut self.vec_[iter].1;
        }
        self.vec_.push((key, tr_variant::new()));
        return &mut self.vec_.last_mut().unwrap().1;
    }
}
//|
//|         template<typename Val>
//|         std::pair<tr_variant&, bool> try_emplace(tr_quark const key, Val&& val)
//|         {
impl tr_variant__Map {
    pub fn try_emplace<Val: tr_variant__Val>(&mut self, key: tr_quark, val: Val) -> (&mut tr_variant, bool) {
//|             if (auto iter = find(key); iter != end())
//|             {
        {
            let mut iter = self.find(key);
            if iter != self.end() {
//|                 return { iter->second, false };
                return (&mut self.vec_[iter].1, false);
//|             }
            }
        }
//|
//|             return { vec_.emplace_back(key, tr_variant{ std::forward<Val>(val) }).second, true };
        self.vec_.push((tr_variant__MapKey::from_quark(key), tr_variant::new__2(val)));
        return (&mut self.vec_.last_mut().unwrap().1, true);
//|         }
    }
}
//|
//|         template<typename Val>
//|         std::pair<tr_variant&, bool> insert_or_assign(tr_quark const key, Val&& val)
//|         {
impl tr_variant__Map {
    pub fn insert_or_assign<Val: tr_variant__Val>(&mut self, key: tr_quark, val: Val) -> (&mut tr_variant, bool) {
//|             auto res = try_emplace(key, std::forward<Val>(val));
        // [deviation: variant.001]
        let mut val = Some(val);
        let found = { let iter = self.find(key); if iter != self.end() { Some(iter) } else { None } };
        let mut res = if let Some(iter) = found { (&mut self.vec_[iter].1, false) } else { self.try_emplace(key, val.take().unwrap()) };
//|             if (!res.second)
//|             {
        if !res.1 {
//|                 res.first = std::forward<Val>(val);
            res.0.operator_assign(val.take().unwrap());
//|             }
        }
//|             return res;
        return res;
//|         }
    }
}
//|
//|         // --- custom functions
//|
//|         template<typename Type>
//|         [[nodiscard]] TR_CONSTEXPR20 auto* find_if(tr_quark const key) noexcept
//|         {
impl tr_variant__Map {
    pub fn find_if<Type: tr_variant__Alt>(&mut self, key: tr_quark) -> Option<&mut Type> {
//|             auto const iter = find(key);
        let iter = self.find(key);
//|             return iter != end() ? iter->second.get_if<Type>() : nullptr;
        return if iter != self.end() { self.vec_[iter].1.get_if::<Type>() } else { None };
//|         }
    }
}
//|
//|         template<typename Type>
//|         [[nodiscard]] TR_CONSTEXPR20 auto const* find_if(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
    pub fn find_if__2<Type: tr_variant__Alt>(&self, key: tr_quark) -> Option<&Type> {
//|             return const_cast<Map*>(this)->find_if<Type>(key);
        // [deviation: variant.005]
        // same lookup as find_if() through &self (no const_cast to &mut)
        let iter = self.find__2(key);
        return if iter != self.end__2() { self.vec_[iter].1.get_if__2::<Type>() } else { None };
//|         }
    }
}
//|
//|         template<typename Type>
//|         [[nodiscard]] std::optional<Type> value_if(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
    pub fn value_if<'s, Type: tr_variant__ValueIf<'s>>(&'s self, key: tr_quark) -> Option<Type> {
//|             if (auto it = find(key); it != end())
//|             {
        {
            let it = self.find__2(key);
            if it != self.end__2() {
//|                 return it->second.value_if<Type>();
                return self.vec_[it].1.value_if__2::<Type>();
//|             }
            }
        }
//|
//|             return std::nullopt;
        return None;
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         using Vector = std::vector<std::pair<tr_quark, tr_variant>>;
pub(crate) type tr_variant__Map__Vector = Vec<(tr_variant__MapKey, tr_variant)>;
//|         Vector vec_;
// [no-equivalent: field; see struct tr_variant__Map below]
//|     };
#[repr(C)]
#[derive(Debug)]
pub struct tr_variant__Map {
    pub(crate) vec_: tr_variant__Map__Vector,
}
// [glue: R4.10] range-for support: `for (auto const& [key, child] : map)` is `for (key, child) in map.iter()`
impl tr_variant__Map {
    // [deviation: variant.009] yields the key's quark, interned on demand (uncapped, as upstream); callers that
    // only need the bytes use `iter_keys()` and never intern
    pub fn iter(&self) -> impl Iterator<Item = (&tr_quark, &tr_variant)> {
        self.vec_.iter().map(|e| (e.0.quark(), &e.1))
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&tr_quark, &mut tr_variant)> {
        self.vec_.iter_mut().map(|e| (e.0.quark(), &mut e.1))
    }
    // Entries by map key (bytes, never interns).
    pub fn iter_keys(&self) -> impl Iterator<Item = (&tr_variant__MapKey, &tr_variant)> {
        self.vec_.iter().map(|e| (&e.0, &e.1))
    }
}
// glue (RULEBOOK 1.3 item 14)
impl tr_variant__Map {
    pub fn entry_at(&self, pos: usize) -> &(tr_variant__MapKey, tr_variant) {
        &self.vec_[pos]
    }
    pub fn entry_at_mut(&mut self, pos: usize) -> &mut (tr_variant__MapKey, tr_variant) {
        &mut self.vec_[pos]
    }
}
// [deviation: variant.009] A map key: a quark, or the owned bytes of a key parsed from untrusted input that is not (yet)
// an interned string. Parsers build it with `from_bytes` (a lookup, never an intern); `quark()` interns on demand.
#[derive(Debug)]
pub struct tr_variant__MapKey {
    name: Option<Box<[u8]>>,
    q: std::sync::OnceLock<tr_quark>,
}
impl tr_variant__MapKey {
    pub fn from_quark(q: tr_quark) -> Self {
        let cell = std::sync::OnceLock::new();
        let _ = cell.set(q);
        Self { name: None, q: cell }
    }
    // A parsed key: its quark when the string is already interned, otherwise an owned copy of the bytes.
    pub fn from_bytes(key: &[u8]) -> Self {
        return match tr_quark_lookup(key) {
            Some(q) => Self::from_quark(q),
            None => Self { name: Some(key.into()), q: std::sync::OnceLock::new() },
        };
    }
    // The quark if this key has one already; never interns.
    pub fn known_quark(&self) -> Option<tr_quark> {
        return self.q.get().copied();
    }
    // The quark of this key, interning the bytes on first use (uncapped, as upstream's tr_quark_new).
    pub fn quark(&self) -> &tr_quark {
        return self.q.get_or_init(|| tr_quark_new(self.name.as_deref().unwrap_or(b"")));
    }
    // The key's bytes; never interns.
    pub fn bytes(&self) -> &[u8] {
        return match &self.name {
            Some(n) => n,
            None => tr_quark_get_string_view(self.known_quark().unwrap_or(TR_KEY_NONE)),
        };
    }
    fn same_key(&self, that: &tr_variant__MapKey) -> bool {
        return match (self.known_quark(), that.known_quark()) {
            (Some(a), Some(b)) => a == b,
            _ => self.bytes() == that.bytes(),
        };
    }
}
impl Clone for tr_variant__MapKey {
    fn clone(&self) -> Self {
        let cell = std::sync::OnceLock::new();
        if let Some(q) = self.known_quark() {
            let _ = cell.set(q);
        }
        Self { name: self.name.clone(), q: cell }
    }
}
//|
//|     constexpr tr_variant() noexcept = default;
impl tr_variant {
    pub fn new() -> Self {
        Self { val_: V::Alt0(()) }
    }
}
impl Default for tr_variant {
    fn default() -> Self {
        Self::new()
    }
}
//|     ~tr_variant() = default;
// [no-equivalent: destructor is implicit]
//|     tr_variant(tr_variant&& that) noexcept = default;
// [no-equivalent: defaulted move constructor; Rust move]
//|     tr_variant& operator=(tr_variant&& that) noexcept = default;
// [no-equivalent: defaulted move assignment; Rust move]
//|
//|     // Copying a variant is potentially expensive, so copy assignment
//|     // and copy construct are deleted here to prevent accidental copies.
//|     // Use clone() instead.
//|     tr_variant(tr_variant const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_variant& operator=(tr_variant const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     template<typename Val>
//|     tr_variant(Val&& value) // NOLINT(bugprone-forwarding-reference-overload, google-explicit-constructor)
//|     {
impl tr_variant {
    pub fn new__2<Val: tr_variant__Val>(value: Val) -> Self {
        let mut this = Self { val_: V::Alt0(()) };
//|         *this = std::forward<Val>(value);
        this.operator_assign(value);
//|     }
        this
    }
}
//|
//|     [[nodiscard]] static auto make_map(size_t const n_reserve = 0U)
//|     {
impl tr_variant {
    pub fn make_map(n_reserve: usize) -> tr_variant {
//|         auto ret = tr_variant{};
        let mut ret = tr_variant::new();
//|         ret.val_.emplace<Map>(n_reserve);
        ret.val_ = V::Alt8(tr_variant__Map::new__2(n_reserve));
//|         return ret;
        return ret;
//|     }
    }
}
//|
//|     [[nodiscard]] static auto make_vector(size_t const n_reserve = 0U)
//|     {
impl tr_variant {
    pub fn make_vector(n_reserve: usize) -> tr_variant {
//|         auto ret = tr_variant{};
        let mut ret = tr_variant::new();
//|         ret.val_.emplace<Vector>().reserve(n_reserve);
        ret.val_ = V::Alt7(Vec::new());
        if let V::Alt7(v) = &mut ret.val_ {
            v.reserve(n_reserve);
        }
//|         return ret;
        return ret;
//|     }
    }
}
//|
//|     [[nodiscard]] static auto make_raw(void const* value, size_t n_bytes)
//|     {
impl tr_variant {
    // [deviation: variant.007]
    pub fn make_raw(value: &[u8]) -> tr_variant {
//|         return tr_variant{ std::string_view{ reinterpret_cast<char const*>(value), n_bytes } };
        return tr_variant::new__2(value);
//|     }
    }
}
//|
//|     template<typename CharSpan>
//|     [[nodiscard]] static auto make_raw(CharSpan const& value)
//|     {
impl tr_variant {
    pub fn make_raw__2<CharSpan: AsRef<[u8]>>(value: &CharSpan) -> tr_variant {
//|         static_assert(sizeof(typename CharSpan::value_type) == 1U);
// [no-equivalent: static_assert]
//|         return make_raw(std::data(value), std::size(value));
        return tr_variant::make_raw(value.as_ref());
//|     }
    }
}
//|
//|     [[nodiscard]] static tr_variant unmanaged_string(std::string_view val)
//|     {
impl tr_variant {
    /// BUG-31 (VARIANT-B2): an unmanaged string keeps a view, so it accepts only `'static` data:
    ///
    /// ```compile_fail,E0597
    /// use libtransmission::variant::tr_variant;
    /// let buf = b"abc".to_vec();
    /// let _v = tr_variant::unmanaged_string(&buf);
    /// ```
    // [deviation: variant.006]
    pub fn unmanaged_string(val: &'static [u8]) -> tr_variant {
//|         auto ret = tr_variant{};
        let mut ret = tr_variant::new();
//|         ret.val_.emplace<std::string_view>(val);
        ret.val_ = V::Alt6(val);
//|         return ret;
        return ret;
//|     }
    }
}
//|
//|     [[nodiscard]] static tr_variant unmanaged_string(tr_quark const key)
//|     {
impl tr_variant {
    pub fn unmanaged_string__2(key: tr_quark) -> tr_variant {
//|         return unmanaged_string(tr_quark_get_string_view(key));
        return tr_variant::unmanaged_string(tr_quark_get_string_view(key));
//|     }
    }
}
//|
//|     template<typename Val>
//|     tr_variant& operator=(Val value)
//|     {
// [glue: R4.6, `if constexpr` on a type] one `impl` per instantiation of `Val`; its body is the branch C++ selects for that type.
// Another module that assigns a value of its own enum class to a tr_variant adds `impl tr_variant__Val for <enum>` (`self as i64`).
pub trait tr_variant__Val: Sized {
    fn assign_to(self, this: &mut tr_variant);
}
impl tr_variant {
    pub fn operator_assign<Val: tr_variant__Val>(&mut self, value: Val) -> &mut tr_variant {
//|         if constexpr (std::is_same_v<Val, std::string_view>)
//|         {
        impl<'a> tr_variant__Val for &'a [u8] {
            fn assign_to(self, this: &mut tr_variant) {
//|             // Note: std::string_view assignment takes ownership by copying.
//|             // Use unmanaged_string() if you want the variant to hold a shallow copy.
//|             val_.emplace<std::string>(value);
                this.val_ = V::Alt5(self.to_vec());
//|         }
            }
        }
//|         else if constexpr (std::is_same_v<Val, char const*> || std::is_same_v<Val, char*>)
//|         {
        // The C `char const*` branch is two safe impls: `Option<&CStr>` (None is the C nullptr, stored as "") and `&CStr`.
        impl<'a> tr_variant__Val for Option<&'a std::ffi::CStr> {
            fn assign_to(self, this: &mut tr_variant) {
//|             val_.emplace<std::string>(value != nullptr ? value : "");
                this.val_ = V::Alt5(self.map_or(&[][..], |c| c.to_bytes()).to_vec());
//|         }
            }
        }
        // Raw-pointer forms kept for track-C callers (DEFERRED: rpcimpl.rs:1084-2666 and tests/rpc_test.rs pass `c"..".as_ptr()`); new code uses `Option<&CStr>`.
        impl tr_variant__Val for *const c_char {
            fn assign_to(self, this: &mut tr_variant) {
                // SAFETY: a non-null `self` is a NUL-terminated C string supplied by the caller, as in upstream.
                this.val_ = V::Alt5(unsafe { cstr_to_sv(self) }.to_vec());
            }
        }
        impl tr_variant__Val for *mut c_char {
            fn assign_to(self, this: &mut tr_variant) {
                (self as *const c_char).assign_to(this);
            }
        }
        impl<'a> tr_variant__Val for &'a std::ffi::CStr {
            fn assign_to(self, this: &mut tr_variant) {
                this.val_ = V::Alt5(self.to_bytes().to_vec());
            }
        }
//|         // note: std::is_integral_v<bool> is true, so this check
//|         // must come first to prevent bools from being stored as ints
//|         else if constexpr (std::is_same_v<Val, bool>)
//|         {
        impl tr_variant__Val for bool {
            fn assign_to(self, this: &mut tr_variant) {
//|             val_.emplace<bool>(value);
                this.val_ = V::Alt2(self);
//|         }
            }
        }
//|         else if constexpr (std::is_integral_v<Val> || std::is_enum_v<Val>)
//|         {
//|             val_ = static_cast<int64_t>(value);
        // [gap: enum-class values need their own impl, see above]
        impl tr_variant__Val for i8 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        impl tr_variant__Val for i16 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        impl tr_variant__Val for i32 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        impl tr_variant__Val for i64 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        impl tr_variant__Val for isize { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        impl tr_variant__Val for u8 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        impl tr_variant__Val for u16 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        impl tr_variant__Val for u32 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(self as i64); } }
        // [deviation: variant.008] u64/usize above i64::MAX saturate instead of wrapping negative (JSON-B7)
        impl tr_variant__Val for u64 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(i64::try_from(self).unwrap_or(i64::MAX)); } }
        impl tr_variant__Val for usize { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt3(i64::try_from(self).unwrap_or(i64::MAX)); } }
//|         }
//|         else
//|         {
//|             val_ = std::move(value);
        impl tr_variant__Val for () { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt0(self); } }
        impl tr_variant__Val for shim::nullptr_t { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt1(self); } }
        impl tr_variant__Val for f64 { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt4(self); } }
        impl tr_variant__Val for Vec<u8> { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt5(self); } }
        impl tr_variant__Val for tr_variant__Vector { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt7(self); } }
        impl tr_variant__Val for tr_variant__Map { fn assign_to(self, this: &mut tr_variant) { this.val_ = V::Alt8(self); } }
        // Val = tr_variant: the non-template move assignment wins over this template in C++
        impl tr_variant__Val for tr_variant { fn assign_to(self, this: &mut tr_variant) { *this = self; } }
//|         }
//|         return *this;
        value.assign_to(self);
        return self;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto index() const noexcept
//|     {
impl tr_variant {
    pub fn index(&self) -> usize {
//|         return val_.index();
        return self.val_.index();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto has_value() const noexcept
//|     {
impl tr_variant {
    pub fn has_value(&self) -> bool {
//|         return index() != NoneIndex;
        return self.index() != tr_variant::NoneIndex.0 as usize;
//|     }
    }
}
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr auto* get_if() noexcept
//|     {
impl tr_variant {
    pub fn get_if<Val: tr_variant__Alt>(&mut self) -> Option<&mut Val> {
//|         static_assert(
//|             !std::is_same_v<std::decay_t<Val>, std::string> && !std::is_same_v<std::decay_t<Val>, std::string_view>,
//|             "not supported -- use value_if<std::string_view>() instead.");
// [no-equivalent: static_assert]
//|         return std::get_if<Val>(&val_);
        return Val::std_get_if(&mut self.val_);
//|     }
    }
}
// [glue: R4.11] `std::get_if<Val>(&val_)` for each alternative type.
pub trait tr_variant__Alt: Sized {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut Self>;
    // [deviation: variant.005]
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&Self>;
}
impl tr_variant__Alt for () {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut ()> {
        return match val { V::Alt0(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&()> {
        return match val { V::Alt0(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for shim::nullptr_t {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut shim::nullptr_t> {
        return match val { V::Alt1(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&shim::nullptr_t> {
        return match val { V::Alt1(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for bool {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut bool> {
        return match val { V::Alt2(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&bool> {
        return match val { V::Alt2(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for i64 {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut i64> {
        return match val { V::Alt3(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&i64> {
        return match val { V::Alt3(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for f64 {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut f64> {
        return match val { V::Alt4(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&f64> {
        return match val { V::Alt4(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for Vec<u8> {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut Vec<u8>> {
        return match val { V::Alt5(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&Vec<u8>> {
        return match val { V::Alt5(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for &'static [u8] {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut &'static [u8]> {
        return match val { V::Alt6(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&&'static [u8]> {
        return match val { V::Alt6(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for tr_variant__Vector {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut tr_variant__Vector> {
        return match val { V::Alt7(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&tr_variant__Vector> {
        return match val { V::Alt7(x) => Some(x), _ => None };
    }
}
impl tr_variant__Alt for tr_variant__Map {
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut tr_variant__Map> {
        return match val { V::Alt8(x) => Some(x), _ => None };
    }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&tr_variant__Map> {
        return match val { V::Alt8(x) => Some(x), _ => None };
    }
}
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr auto const* get_if() const noexcept
//|     {
impl tr_variant {
    pub fn get_if__2<Val: tr_variant__Alt>(&self) -> Option<&Val> {
//|         static_assert(
//|             !std::is_same_v<std::decay_t<Val>, std::string> && !std::is_same_v<std::decay_t<Val>, std::string_view>,
//|             "not supported -- use value_if<std::string_view>() instead.");
// [no-equivalent: static_assert]
//|         return const_cast<tr_variant*>(this)->get_if<Val>();
        // [deviation: variant.005]
        // same lookup as get_if() through &self (no const_cast to &mut)
        return Val::std_get_if__2(&self.val_);
//|     }
    }
}
//|
//|     template<size_t Index>
//|     [[nodiscard]] constexpr auto* get_if() noexcept
//|     {
impl tr_variant {
    pub fn get_if__3<const Index: usize>(&mut self) -> Option<&mut <tr_variant__val_ as tr_variant__AltAt<Index>>::T>
    where
        tr_variant__val_: tr_variant__AltAt<Index>,
    {
//|         return std::get_if<Index>(&val_);
        return <tr_variant__val_ as tr_variant__AltAt<Index>>::std_get_if(&mut self.val_);
//|     }
    }
}
//|
//|     template<size_t Index>
//|     [[nodiscard]] constexpr auto const* get_if() const noexcept
//|     {
impl tr_variant {
    pub fn get_if__4<const Index: usize>(&self) -> Option<&<tr_variant__val_ as tr_variant__AltAt<Index>>::T>
    where
        tr_variant__val_: tr_variant__AltAt<Index>,
    {
//|         return const_cast<tr_variant*>(this)->get_if<Index>();
        // [deviation: variant.005]
        // same lookup as get_if<Index>() through &self (no const_cast to &mut)
        return <tr_variant__val_ as tr_variant__AltAt<Index>>::std_get_if__2(&self.val_);
//|     }
    }
}
// [glue: R4.11] `std::get_if<Index>(&val_)` for each alternative index.
pub trait tr_variant__AltAt<const Index: usize> {
    type T;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut Self::T>;
    // [deviation: variant.005]
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&Self::T>;
}
impl tr_variant__AltAt<0> for tr_variant__val_ {
    type T = ();
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut ()> { return match val { V::Alt0(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&()> {
        return match val { V::Alt0(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<1> for tr_variant__val_ {
    type T = shim::nullptr_t;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut shim::nullptr_t> { return match val { V::Alt1(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&shim::nullptr_t> {
        return match val { V::Alt1(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<2> for tr_variant__val_ {
    type T = bool;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut bool> { return match val { V::Alt2(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&bool> {
        return match val { V::Alt2(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<3> for tr_variant__val_ {
    type T = i64;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut i64> { return match val { V::Alt3(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&i64> {
        return match val { V::Alt3(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<4> for tr_variant__val_ {
    type T = f64;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut f64> { return match val { V::Alt4(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&f64> {
        return match val { V::Alt4(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<5> for tr_variant__val_ {
    type T = Vec<u8>;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut Vec<u8>> { return match val { V::Alt5(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&Vec<u8>> {
        return match val { V::Alt5(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<6> for tr_variant__val_ {
    type T = &'static [u8];
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut &'static [u8]> { return match val { V::Alt6(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&&'static [u8]> {
        return match val { V::Alt6(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<7> for tr_variant__val_ {
    type T = tr_variant__Vector;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut tr_variant__Vector> { return match val { V::Alt7(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&tr_variant__Vector> {
        return match val { V::Alt7(x) => Some(x), _ => None };
    }
}
impl tr_variant__AltAt<8> for tr_variant__val_ {
    type T = tr_variant__Map;
    fn std_get_if(val: &mut tr_variant__val_) -> Option<&mut tr_variant__Map> { return match val { V::Alt8(x) => Some(x), _ => None }; }
    fn std_get_if__2(val: &tr_variant__val_) -> Option<&tr_variant__Map> {
        return match val { V::Alt8(x) => Some(x), _ => None };
    }
}
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr std::optional<Val> value_if() noexcept
//|     {
// [glue: explicit specialisations] the generic definition below is the blanket impl for the instantiations marked with
// tr_variant__ValueIfGeneric (std::nullptr_t); the specialisations for int64_t, bool, double and std::string_view are the
// `impl`s in the source section.
// [deviation: variant.006] the lifetime 's ties a string view to the borrow of the variant (VARIANT-B1)
pub trait tr_variant__ValueIf<'s>: Sized {
    // [deviation: variant.005]
    fn value_if(this: &'s tr_variant) -> Option<Self>;
}
pub trait tr_variant__ValueIfGeneric {}
impl tr_variant__ValueIfGeneric for shim::nullptr_t {}
impl<'s, Val: tr_variant__ValueIfGeneric + tr_variant__Alt + Clone> tr_variant__ValueIf<'s> for Val {
    fn value_if(this: &'s tr_variant) -> Option<Val> {
//|         if (auto const* const val = get_if<Val>())
//|         {
        {
            // [deviation: variant.005]
            let val = this.get_if__2::<Val>();
            if let Some(val) = val {
//|             return *val;
                return Some(val.clone());
//|         }
            }
        }
//|
//|         return {};
        return None;
//|     }
    }
}
impl tr_variant {
    pub fn value_if<'s, Val: tr_variant__ValueIf<'s>>(&'s mut self) -> Option<Val> {
        // [deviation: variant.005]
        return Val::value_if(&*self);
    }
}
//|
//|     template<typename Val>
//|     [[nodiscard]] std::optional<Val> value_if() const noexcept
//|     {
impl tr_variant {
    /// BUG-31 (VARIANT-B1): a string view from `value_if` is tied to the variant's borrow and cannot outlive it:
    ///
    /// ```compile_fail,E0597
    /// use libtransmission::variant::tr_variant;
    /// let s: &[u8];
    /// {
    ///     let v = tr_variant::new__2(b"x".to_vec());
    ///     s = v.value_if__2::<&[u8]>().unwrap();
    /// }
    /// assert_eq!(s, b"x");
    /// ```
    pub fn value_if__2<'s, Val: tr_variant__ValueIf<'s>>(&'s self) -> Option<Val> {
//|         return const_cast<tr_variant*>(this)->value_if<Val>();
        // [deviation: variant.005]
        // the ValueIf specialisations only read, so they take &tr_variant and the const form calls them directly
        return Val::value_if(self);
//|     }
    }
}
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr bool holds_alternative() const noexcept
//|     {
pub trait tr_variant__HoldsAlternative {
    fn holds_alternative(val: &tr_variant__val_) -> bool;
}
impl tr_variant {
    pub fn holds_alternative<Val: tr_variant__HoldsAlternative>(&self) -> bool {
//|         if constexpr (std::is_same_v<Val, std::string_view>)
//|         {
        impl<'a> tr_variant__HoldsAlternative for &'a [u8] {
            fn holds_alternative(val: &tr_variant__val_) -> bool {
//|             return std::holds_alternative<std::string>(val_) || std::holds_alternative<std::string_view>(val_);
                return matches!(val, V::Alt5(_)) || matches!(val, V::Alt6(_));
//|         }
            }
        }
//|         else
//|         {
//|             return std::holds_alternative<Val>(val_);
        impl tr_variant__HoldsAlternative for () { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt0(_)); } }
        impl tr_variant__HoldsAlternative for shim::nullptr_t { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt1(_)); } }
        impl tr_variant__HoldsAlternative for bool { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt2(_)); } }
        impl tr_variant__HoldsAlternative for i64 { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt3(_)); } }
        impl tr_variant__HoldsAlternative for f64 { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt4(_)); } }
        impl tr_variant__HoldsAlternative for Vec<u8> { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt5(_)); } }
        impl tr_variant__HoldsAlternative for tr_variant__Vector { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt7(_)); } }
        impl tr_variant__HoldsAlternative for tr_variant__Map { fn holds_alternative(val: &tr_variant__val_) -> bool { return matches!(val, V::Alt8(_)); } }
//|         }
        return Val::holds_alternative(&self.val_);
//|     }
    }
}
//|
//|     void clear()
//|     {
impl tr_variant {
    pub fn clear(&mut self) {
//|         val_.emplace<std::monostate>();
        self.val_ = V::Alt0(());
//|     }
    }
}
//|
//|     template<typename Visitor>
//|     [[nodiscard]] constexpr decltype(auto) visit(Visitor&& visitor)
//|     {
// [glue: R4.11] `std::visit` needs the visitor's overload for each alternative: `operator_call` .. `operator_call__9` in the
// order of the variant's alternatives (monostate, nullptr_t, bool, int64_t, double, std::string, std::string_view, Vector, Map).
pub trait tr_variant__VisitorMut {
    type Output;
    fn operator_call(&mut self, value: &mut ()) -> Self::Output;
    fn operator_call__2(&mut self, value: &mut shim::nullptr_t) -> Self::Output;
    fn operator_call__3(&mut self, value: &mut bool) -> Self::Output;
    fn operator_call__4(&mut self, value: &mut i64) -> Self::Output;
    fn operator_call__5(&mut self, value: &mut f64) -> Self::Output;
    fn operator_call__6(&mut self, value: &mut Vec<u8>) -> Self::Output;
    fn operator_call__7(&mut self, value: &mut &'static [u8]) -> Self::Output;
    fn operator_call__8(&mut self, value: &mut tr_variant__Vector) -> Self::Output;
    fn operator_call__9(&mut self, value: &mut tr_variant__Map) -> Self::Output;
}
pub trait tr_variant__Visitor {
    type Output;
    fn operator_call(&mut self, value: &()) -> Self::Output;
    fn operator_call__2(&mut self, value: &shim::nullptr_t) -> Self::Output;
    fn operator_call__3(&mut self, value: &bool) -> Self::Output;
    fn operator_call__4(&mut self, value: &i64) -> Self::Output;
    fn operator_call__5(&mut self, value: &f64) -> Self::Output;
    fn operator_call__6(&mut self, value: &Vec<u8>) -> Self::Output;
    fn operator_call__7(&mut self, value: &[u8]) -> Self::Output;
    fn operator_call__8(&mut self, value: &tr_variant__Vector) -> Self::Output;
    fn operator_call__9(&mut self, value: &tr_variant__Map) -> Self::Output;
}
impl tr_variant {
    pub fn visit<Visitor: tr_variant__VisitorMut>(&mut self, mut visitor: Visitor) -> Visitor::Output {
//|         return std::visit(std::forward<Visitor>(visitor), val_);
        return match &mut self.val_ {
            V::Alt0(x) => visitor.operator_call(x),
            V::Alt1(x) => visitor.operator_call__2(x),
            V::Alt2(x) => visitor.operator_call__3(x),
            V::Alt3(x) => visitor.operator_call__4(x),
            V::Alt4(x) => visitor.operator_call__5(x),
            V::Alt5(x) => visitor.operator_call__6(x),
            V::Alt6(x) => visitor.operator_call__7(x),
            V::Alt7(x) => visitor.operator_call__8(x),
            V::Alt8(x) => visitor.operator_call__9(x),
        };
//|     }
    }
}
//|
//|     template<typename Visitor>
//|     [[nodiscard]] constexpr decltype(auto) visit(Visitor&& visitor) const
//|     {
impl tr_variant {
    pub fn visit__2<Visitor: tr_variant__Visitor>(&self, mut visitor: Visitor) -> Visitor::Output {
//|         return std::visit(std::forward<Visitor>(visitor), val_);
        return match &self.val_ {
            V::Alt0(x) => visitor.operator_call(x),
            V::Alt1(x) => visitor.operator_call__2(x),
            V::Alt2(x) => visitor.operator_call__3(x),
            V::Alt3(x) => visitor.operator_call__4(x),
            V::Alt4(x) => visitor.operator_call__5(x),
            V::Alt5(x) => visitor.operator_call__6(x),
            V::Alt6(x) => visitor.operator_call__7(x),
            V::Alt7(x) => visitor.operator_call__8(x),
            V::Alt8(x) => visitor.operator_call__9(x),
        };
//|     }
    }
}
//|
//|     // Usually updates `this` to hold a clone of `that`, with two exceptions:
//|     // 1. If both sides hold maps, recursively merge each entry and overwrite
//|     //    duplicate keys from `this`.
//|     // 2. Any unmanaged string taken from `that` is copied so `this` owns its copy.
//|     tr_variant& merge(tr_variant const& that);
// [no-equivalent: declaration; definition in source section]
//|
//|     // Returns a new copy of `this`.
//|     // Any unmanaged strings in `this` are copied so the new variant owns its copy.
//|     [[nodiscard]] tr_variant clone() const;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     std::variant<std::monostate, std::nullptr_t, bool, int64_t, double, std::string, std::string_view, Vector, Map> val_;
// [no-equivalent: field; see struct tr_variant below]
//| };
#[derive(Debug)]
pub enum tr_variant__val_ {
    Alt0(()),
    Alt1(shim::nullptr_t),
    Alt2(bool),
    Alt3(i64),
    Alt4(f64),
    Alt5(Vec<u8>),
    // [gap: stored string_view]
    // [deviation: variant.006]
    Alt6(&'static [u8]),
    Alt7(tr_variant__Vector),
    Alt8(tr_variant__Map),
}
type V = tr_variant__val_;
impl tr_variant__val_ {
    pub fn index(&self) -> usize {
        return match self {
            V::Alt0(_) => 0,
            V::Alt1(_) => 1,
            V::Alt2(_) => 2,
            V::Alt3(_) => 3,
            V::Alt4(_) => 4,
            V::Alt5(_) => 5,
            V::Alt6(_) => 6,
            V::Alt7(_) => 7,
            V::Alt8(_) => 8,
        };
    }
}
#[repr(C)]
#[derive(Debug)]
pub struct tr_variant {
    val_: tr_variant__val_,
}
//|
//| template<>
//| [[nodiscard]] std::optional<int64_t> tr_variant::value_if() noexcept;
// [no-equivalent: declaration; definition in source section]
//| template<>
//| [[nodiscard]] std::optional<bool> tr_variant::value_if() noexcept;
// [no-equivalent: declaration; definition in source section]
//| template<>
//| [[nodiscard]] std::optional<double> tr_variant::value_if() noexcept;
// [no-equivalent: declaration; definition in source section]
//| template<>
//| [[nodiscard]] std::optional<std::string_view> tr_variant::value_if() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| // --- Strings
//|
//| bool tr_variantGetStrView(tr_variant const* variant, std::string_view* setme);
// [no-equivalent: declaration; definition in source section]
//|
//| bool tr_variantGetRaw(tr_variant const* variant, std::byte const** setme_raw, size_t* setme_len);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantGetRaw(tr_variant const* variant, uint8_t const** setme_raw, size_t* setme_len);
// [no-equivalent: declaration; definition in source section]
//|
//| // --- Real Numbers
//|
//| bool tr_variantGetReal(tr_variant const* variant, double* value_setme);
// [no-equivalent: declaration; definition in source section]
//|
//| // --- Booleans
//|
//| bool tr_variantGetBool(tr_variant const* variant, bool* setme);
// [no-equivalent: declaration; definition in source section]
//|
//| // --- Ints
//|
//| bool tr_variantGetInt(tr_variant const* var, int64_t* setme);
// [no-equivalent: declaration; definition in source section]
//|
//| // --- Lists
//|
//| void tr_variantInitList(tr_variant* initme, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//| void tr_variantListReserve(tr_variant* var, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//|
//| tr_variant* tr_variantListAdd(tr_variant* var);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddBool(tr_variant* var, bool value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddInt(tr_variant* var, int64_t value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddReal(tr_variant* var, double value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddStr(tr_variant* var, std::string_view value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddStrView(tr_variant* var, std::string_view value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddRaw(tr_variant* var, void const* value, size_t n_bytes);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddList(tr_variant* var, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListAddDict(tr_variant* var, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantListChild(tr_variant* var, size_t pos);
// [no-equivalent: declaration; definition in source section]
//|
//| bool tr_variantListRemove(tr_variant* var, size_t pos);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] constexpr size_t tr_variantListSize(tr_variant const* const var)
//| {
pub fn tr_variantListSize(var: Option<&tr_variant>) -> usize {
//|     if (var != nullptr)
//|     {
    if let Some(var) = var {
//|         if (auto const* const vec = var->get_if<tr_variant::Vector>(); vec != nullptr)
//|         {
        {
            let vec = var.get_if__2::<tr_variant__Vector>();
            if let Some(vec) = vec {
//|             return std::size(*vec);
                return vec.len();
//|         }
            }
        }
//|     }
    }
//|
//|     return {};
    return 0;
//| }
}
//|
//| // --- Dictionaries
//|
//| void tr_variantInitDict(tr_variant* initme, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//| void tr_variantDictReserve(tr_variant* var, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictRemove(tr_variant* var, tr_quark key);
// [no-equivalent: declaration; definition in source section]
//|
//| tr_variant* tr_variantDictAdd(tr_variant* var, tr_quark key);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddReal(tr_variant* var, tr_quark key, double value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddInt(tr_variant* var, tr_quark key, int64_t value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddBool(tr_variant* var, tr_quark key, bool value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddStr(tr_variant* var, tr_quark key, std::string_view value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddStrView(tr_variant* var, tr_quark key, std::string_view value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddList(tr_variant* var, tr_quark key, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddDict(tr_variant* var, tr_quark key, size_t n_reserve);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictAddRaw(tr_variant* var, tr_quark key, void const* value, size_t n_bytes);
// [no-equivalent: declaration; definition in source section]
//|
//| bool tr_variantDictChild(tr_variant* var, size_t pos, tr_quark* setme_key, tr_variant** setme_value);
// [no-equivalent: declaration; definition in source section]
//| tr_variant* tr_variantDictFind(tr_variant* var, tr_quark key);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindList(tr_variant* var, tr_quark key, tr_variant** setme);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindDict(tr_variant* var, tr_quark key, tr_variant** setme_value);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindInt(tr_variant* var, tr_quark key, int64_t* setme);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindReal(tr_variant* var, tr_quark key, double* setme);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindBool(tr_variant* var, tr_quark key, bool* setme);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindStrView(tr_variant* var, tr_quark key, std::string_view* setme);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindRaw(tr_variant* var, tr_quark key, uint8_t const** setme_raw, size_t* setme_len);
// [no-equivalent: declaration; definition in source section]
//| bool tr_variantDictFindRaw(tr_variant* var, tr_quark key, std::byte const** setme_raw, size_t* setme_len);
// [no-equivalent: declaration; definition in source section]
//|
//| /* this is only quasi-supported. don't rely on it too heavily outside of libT */
//| void tr_variantMergeDicts(tr_variant* tgt, tr_variant const* src);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * Helper class for serializing and deserializing benc/json data.
//|  *
//|  * @see tr_variant
//|  */
//| class tr_variant_serde
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] static tr_variant_serde benc() noexcept
//|     {
impl tr_variant_serde {
    pub fn benc() -> tr_variant_serde {
//|         return tr_variant_serde{ Type::Benc };
        return tr_variant_serde::new(tr_variant_serde__Type::Benc);
//|     }
    }
}
//|
//|     [[nodiscard]] static tr_variant_serde json() noexcept
//|     {
impl tr_variant_serde {
    pub fn json() -> tr_variant_serde {
//|         return tr_variant_serde{ Type::Json };
        return tr_variant_serde::new(tr_variant_serde__Type::Json);
//|     }
    }
}
//|
//|     // Serialize data as compactly as possible, e.g.
//|     // omit pretty-printing JSON whitespace
//|     constexpr tr_variant_serde& compact() noexcept
//|     {
impl tr_variant_serde {
    pub fn compact(&mut self) -> &mut tr_variant_serde {
//|         compact_ = true;
        self.compact_ = true;
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     // When set, assumes that the `input` passed to parse() is valid
//|     // for the lifespan of the variant and we can use string_views of
//|     // `input` instead of cloning new strings.
//|     constexpr tr_variant_serde& inplace() noexcept
//|     {
impl tr_variant_serde {
    pub fn inplace(&mut self) -> &mut tr_variant_serde {
//|         parse_inplace_ = true;
        self.parse_inplace_ = true;
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] std::optional<tr_variant> parse(std::string_view input);
// [no-equivalent: declaration; definition in source section]
//|
//|     template<typename CharSpan>
//|     [[nodiscard]] std::optional<tr_variant> parse(CharSpan const& input)
//|     {
impl tr_variant_serde {
    pub fn parse__2<CharSpan: AsRef<[u8]> + ?Sized>(&mut self, input: &CharSpan) -> Option<tr_variant> {
//|         return parse(std::string_view{ std::data(input), std::size(input) });
        return self.parse(input.as_ref());
//|     }
    }
}
//|
//|     [[nodiscard]] std::optional<tr_variant> parse_file(std::string_view filename);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr char const* end() const noexcept
//|     {
impl tr_variant_serde {
    pub fn end(&self) -> *const c_char {
//|         return end_;
        return self.end_;
//|     }
    }
}
impl tr_variant_serde {
    /// `end() - std::data(input)`: the offset of `end()` from the start of the parsed `input` (address arithmetic only).
    pub fn end_offset(&self, input: &[u8]) -> isize {
        (self.end_ as usize as isize).wrapping_sub(input.as_ptr() as usize as isize)
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] std::string to_string(tr_variant const& var) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     bool to_file(tr_variant const& var, std::string_view filename);
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     // Tracks errors when parsing / saving
//|     tr_error error_;
// [no-equivalent: field; see struct tr_variant_serde below]
//|
//| private:
// [no-equivalent: access specifier]
//|     friend tr_variant;
// [no-equivalent: friend]
//|
//|     enum class Type : uint8_t
//|     {
//|         Benc,
//|         Json
//|     };
// [gap: members the other variant-*.cc translations reach (parse_json, parse_benc, to_*_string, the Type enum and the fields) are
// pub(crate) here, because those files are separate Rust modules; private members would be invisible to them]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub(crate) struct tr_variant_serde__Type(pub u8);
impl tr_variant_serde__Type {
    pub const Benc: tr_variant_serde__Type = tr_variant_serde__Type(0);
    pub const Json: tr_variant_serde__Type = tr_variant_serde__Type(tr_variant_serde__Type::Benc.0 + 1);
}
//|
//|     explicit tr_variant_serde(Type type)
//|         : type_{ type }
//|     {
impl tr_variant_serde {
    pub(crate) fn new(r#type: tr_variant_serde__Type) -> Self {
        let mut this = Self {
            error_: tr_error::new(),
            type_: r#type,
            compact_: false,
            parse_inplace_: false,
            end_: std::ptr::null(),
        };
//|     }
        this
    }
}
//|
//|     [[nodiscard]] std::optional<tr_variant> parse_json(std::string_view input);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] std::optional<tr_variant> parse_benc(std::string_view input);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::string to_json_string(tr_variant const& var) const;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] static std::string to_benc_string(tr_variant const& var);
// [no-equivalent: declaration; definition in source section]
//|
//|     Type type_;
// [no-equivalent: field; see struct tr_variant_serde below]
//|
//|     bool compact_ = false;
// [no-equivalent: field; see struct tr_variant_serde below]
//|
//|     bool parse_inplace_ = false;
// [no-equivalent: field; see struct tr_variant_serde below]
//|
//|     // This is set to the first unparsed character after `parse()`.
//|     char const* end_ = nullptr;
// [no-equivalent: field; see struct tr_variant_serde below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_variant_serde {
    pub error_: tr_error,
    pub(crate) type_: tr_variant_serde__Type,
    pub(crate) compact_: bool,
    pub(crate) parse_inplace_: bool,
    pub(crate) end_: *const c_char,
}
//|
//| /* @} */

//@ upstream: libtransmission/variant.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//| #include <variant>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent: preprocessor directive]
// [no-equivalent-block: out-of-scope platform]
//| #include <share.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use std::fmt::Display;
//|
//| #define LIBTRANSMISSION_VARIANT_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/api-compat.h"
use crate::api_compat::*;
//| #include "libtransmission/error.h"
// [no-equivalent: already imported]
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/quark.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
// [no-equivalent: header of this module is in the same file]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
//| template<typename T>
//| [[nodiscard]] bool value_if(tr_variant const* const var, T* const setme)
//| {
fn value_if<'s, T: tr_variant__ValueIf<'s> + Copy>(var: Option<&'s tr_variant>, setme: Option<&mut T>) -> bool {
//|     if (var != nullptr)
//|     {
    if let Some(var) = var {
//|         if (auto val = var->value_if<T>())
//|         {
        {
            let val = var.value_if__2::<T>();
            if val.is_some() {
//|             if (setme)
//|             {
                if let Some(setme) = setme {
//|                 *setme = *val;
                    *setme = val.unwrap();
//|             }
                }
//|             return true;
                return true;
//|         }
            }
        }
//|     }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| template<typename T>
//| [[nodiscard]] tr_variant* dict_set(tr_variant* const var, tr_quark const key, T&& val)
//| {
fn dict_set<T: tr_variant__Val>(mut var: Option<&mut tr_variant>, key: tr_quark, val: T) -> *mut tr_variant {
//|     TR_ASSERT(var != nullptr);
    TR_ASSERT!(var.is_some());
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
    TR_ASSERT!(var.as_ref().unwrap().holds_alternative::<tr_variant__Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
    {
        let map = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::MapIndex.0 as usize }>() } else { None };
        if let Some(map) = map {
//|         return &map->insert_or_assign(key, std::forward<T>(val)).first;
            return map.insert_or_assign(key, val).0 as *mut tr_variant;
//|     }
        }
    }
//|
//|     return {};
    return std::ptr::null_mut();
//| }
}
//|
//| template<typename T>
//| [[nodiscard]] tr_variant* vec_add(tr_variant* const var, T&& val)
//| {
fn vec_add<T: tr_variant__Val>(mut var: Option<&mut tr_variant>, val: T) -> *mut tr_variant {
//|     TR_ASSERT(var != nullptr);
    TR_ASSERT!(var.is_some());
//|     TR_ASSERT(var->holds_alternative<tr_variant::Vector>());
    TR_ASSERT!(var.as_ref().unwrap().holds_alternative::<tr_variant__Vector>());
//|
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
    {
        let vec = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::VectorIndex.0 as usize }>() } else { None };
        if let Some(vec) = vec {
//|         return &vec->emplace_back(std::forward<T>(val));
            vec.push(tr_variant::new__2(val));
            return vec.last_mut().unwrap() as *mut tr_variant;
//|     }
        }
    }
//|
//|     return {};
    return std::ptr::null_mut();
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| // Specialisations for int64_t and bool could have been inline and constexpr,
//| // but aren't because https://gcc.gnu.org/bugzilla/show_bug.cgi?id=85282
//|
//| template<>
//| [[nodiscard]] std::optional<int64_t> tr_variant::value_if() noexcept
//| {
impl tr_variant__ValueIf<'_> for i64 {
    // [deviation: variant.005]
    fn value_if(this: &tr_variant) -> Option<i64> {
//|     switch (index())
//|     {
        match tr_variant__Type(this.index() as u8) {
//|     case IntIndex:
            tr_variant::IntIndex => {
//|         return *get_if<IntIndex>();
                return Some(*this.get_if__4::<{ tr_variant::IntIndex.0 as usize }>().unwrap());
            }
//|
//|     case BoolIndex:
            tr_variant::BoolIndex => {
//|         return *get_if<BoolIndex>() ? 1 : 0;
                return Some(if *this.get_if__4::<{ tr_variant::BoolIndex.0 as usize }>().unwrap() { 1 } else { 0 });
            }
//|
//|     default:
            _ => {
//|         return {};
                return None;
            }
//|     }
        }
//| }
    }
}
//|
//| template<>
//| [[nodiscard]] std::optional<bool> tr_variant::value_if() noexcept
//| {
impl tr_variant__ValueIf<'_> for bool {
    // [deviation: variant.005]
    fn value_if(this: &tr_variant) -> Option<bool> {
//|     switch (index())
//|     {
        match tr_variant__Type(this.index() as u8) {
//|     case BoolIndex:
            tr_variant::BoolIndex => {
//|         return *get_if<BoolIndex>();
                return Some(*this.get_if__4::<{ tr_variant::BoolIndex.0 as usize }>().unwrap());
            }
//|
//|     case IntIndex:
            tr_variant::IntIndex => {
//|         if (auto const val = *get_if<IntIndex>(); val == 0 || val == 1)
//|         {
                {
                        let val = *this.get_if__4::<{ tr_variant::IntIndex.0 as usize }>().unwrap();
                    if val == 0 || val == 1 {
//|             return val != 0;
                        return Some(val != 0);
//|         }
                    }
                }
//|         break;
            }
//|
//|     case StringIndex:
//|     case StringViewIndex:
            tr_variant::StringIndex | tr_variant::StringViewIndex => {
//|         if (auto const val = value_if<std::string_view>(); val == "true"sv)
//|         {
                {
                    let val = this.value_if__2::<&[u8]>();
                    if val == Some(sv!("true")) {
//|             return true;
                        return Some(true);
//|         }
                    }
//|         else if (val == "false"sv)
//|         {
                    else if val == Some(sv!("false")) {
//|             return false;
                        return Some(false);
//|         }
                    }
                }
//|         break;
            }
//|
//|     default:
            _ => {
//|         break;
            }
//|     }
        }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| template<>
//| [[nodiscard]] std::optional<double> tr_variant::value_if() noexcept
//| {
impl tr_variant__ValueIf<'_> for f64 {
    // [deviation: variant.005]
    fn value_if(this: &tr_variant) -> Option<f64> {
//|     switch (index())
//|     {
        match tr_variant__Type(this.index() as u8) {
//|     case DoubleIndex:
            tr_variant::DoubleIndex => {
//|         return *get_if<DoubleIndex>();
                return Some(*this.get_if__4::<{ tr_variant::DoubleIndex.0 as usize }>().unwrap());
            }
//|
//|     case IntIndex:
            tr_variant::IntIndex => {
//|         return static_cast<double>(*get_if<IntIndex>());
                return Some(*this.get_if__4::<{ tr_variant::IntIndex.0 as usize }>().unwrap() as f64);
            }
//|
//|     case StringIndex:
//|     case StringViewIndex:
            tr_variant::StringIndex | tr_variant::StringViewIndex => {
//|         if (auto const sv = value_if<std::string_view>())
//|         {
                {
                    let sv = this.value_if__2::<&[u8]>();
                    if sv.is_some() {
//|             return tr_num_parse<double>(*sv);
                        return tr_num_parse__2::<f64>(sv.unwrap(), None);
//|         }
                    }
                }
//|         break;
            }
//|
//|     default:
            _ => {
//|         break;
            }
//|     }
        }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| template<>
//| [[nodiscard]] std::optional<std::string_view> tr_variant::value_if() noexcept
//| {
impl<'s> tr_variant__ValueIf<'s> for &'s [u8] {
    // [deviation: variant.005]
    fn value_if(this: &'s tr_variant) -> Option<&'s [u8]> {
//|     switch (index())
//|     {
        match tr_variant__Type(this.index() as u8) {
//|     case StringIndex:
            tr_variant::StringIndex => {
//|         return *std::get_if<std::string>(&val_);
                let s = <Vec<u8> as tr_variant__Alt>::std_get_if__2(&this.val_).unwrap();
                return Some(&s[..]);
            }
//|
//|     case StringViewIndex:
            tr_variant::StringViewIndex => {
//|         return *std::get_if<std::string_view>(&val_);
                let v = <&'static [u8] as tr_variant__Alt>::std_get_if__2(&this.val_).unwrap();
                return Some(*v);
            }
//|
//|     default:
            _ => {
//|         return {};
                return None;
            }
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| tr_variant tr_variant::clone() const
//| {
impl tr_variant {
    pub fn clone(&self) -> tr_variant {
//|     auto ret = tr_variant{};
        let mut ret = tr_variant::new();
//|     ret.merge(*this);
        ret.merge(self);
//|     return ret;
        return ret;
//| }
    }
}
//|
//| tr_variant& tr_variant::merge(tr_variant const& that)
//| {
impl tr_variant {
    pub fn merge(&mut self, that: &tr_variant) -> &mut tr_variant {
//|     that.visit(
//|         [this](auto const& value)
//|         {
        // [gap: generic lambda] the lambda is a visitor struct with one method per alternative; each method holds the
        // branch that the C++ `if constexpr` selects for that alternative's type.
        struct tr_variant__merge__lambda<'a> {
            this: &'a mut tr_variant,
        }
        impl<'a> tr_variant__Visitor for tr_variant__merge__lambda<'a> {
            type Output = ();
//|             using ValueType = std::decay_t<decltype(value)>;
// [no-equivalent: type alias of the deduced alternative type; one method per alternative below]
//|
//|             if constexpr (
//|                 std::is_same_v<ValueType, std::monostate> || std::is_same_v<ValueType, std::nullptr_t> ||
//|                 std::is_same_v<ValueType, bool> || std::is_same_v<ValueType, int64_t> || std::is_same_v<ValueType, double> ||
//|                 std::is_same_v<ValueType, std::string_view> || std::is_same_v<ValueType, std::string>)
//|             {
//|                 *this = value;
            fn operator_call(&mut self, value: &()) {
                self.this.operator_assign(*value);
            }
            fn operator_call__2(&mut self, value: &shim::nullptr_t) {
                self.this.operator_assign(*value);
            }
            fn operator_call__3(&mut self, value: &bool) {
                self.this.operator_assign(*value);
            }
            fn operator_call__4(&mut self, value: &i64) {
                self.this.operator_assign(*value);
            }
            fn operator_call__5(&mut self, value: &f64) {
                self.this.operator_assign(*value);
            }
            fn operator_call__6(&mut self, value: &Vec<u8>) {
                self.this.operator_assign(value.clone());
            }
            fn operator_call__7(&mut self, value: &[u8]) {
                self.this.operator_assign(value);
            }
//|             }
//|             else if constexpr (std::is_same_v<ValueType, Vector>)
//|             {
            fn operator_call__8(&mut self, value: &tr_variant__Vector) {
//|                 auto& dest = val_.emplace<Vector>();
                self.this.val_ = V::Alt7(Vec::new());
                let dest = match &mut self.this.val_ { V::Alt7(v) => v, _ => unreachable!() };
//|                 dest.resize(std::size(value));
                // [deviation: variant.003]
                dest.resize_with(value.len(), tr_variant::new);
//|                 for (size_t i = 0; i < std::size(value); ++i)
//|                 {
                {
                    let mut i: usize = 0;
                    while i < value.len() {
//|                     dest[i].merge(value[i]);
                        dest[i].merge(&value[i]);
//|                 }
                        i = i.wrapping_add(1);
                    }
                }
//|             }
            }
//|             else if constexpr (std::is_same_v<ValueType, Map>)
//|             {
            fn operator_call__9(&mut self, value: &tr_variant__Map) {
//|                 if (index() != MapIndex)
//|                 {
                if self.this.index() != tr_variant::MapIndex.0 as usize {
//|                     val_.emplace<Map>();
                    self.this.val_ = V::Alt8(tr_variant__Map::new());
//|                 }
                }
//|
//|                 if (auto* dest = this->template get_if<MapIndex>(); dest != nullptr)
//|                 {
                {
                    let dest = self.this.get_if__3::<{ tr_variant::MapIndex.0 as usize }>();
                    if let Some(dest) = dest {
//|                     dest->reserve(std::size(*dest) + std::size(value));
                        dest.reserve(dest.size().wrapping_add(value.size()));
//|                     for (auto const& [key, child] : value)
//|                     {
                        for (key, child) in value.iter_keys() {
//|                         (*dest)[key].merge(child);
                            dest.operator_index_key(key.clone()).merge(child);
//|                     }
                        }
//|                 }
                    }
                }
//|             }
            }
//|         });
        }
        that.visit__2(tr_variant__merge__lambda { this: &mut *self });
//|
//|     return *this;
        return self;
//| }
    }
}
//|
//| // ---
//|
//| tr_variant* tr_variantDictFind(tr_variant* const var, tr_quark key)
//| {
pub fn tr_variantDictFind(var: Option<&mut tr_variant>, key: tr_quark) -> Option<&mut tr_variant> {
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
    {
        let map = var.and_then(|v| v.get_if__3::<{ tr_variant::MapIndex.0 as usize }>());
        if let Some(map) = map {
//|         if (auto iter = map->find(key); iter != std::end(*map))
//|         {
            {
                let mut iter = map.find(key);
                if iter != map.end() {
//|             return &iter->second;
                    return Some(&mut map.vec_[iter].1);
//|         }
                }
            }
//|     }
        }
    }
//|
//|     return {};
    return None;
//| }
}
//|
//| tr_variant* tr_variantListChild(tr_variant* const var, size_t pos)
//| {
pub fn tr_variantListChild(mut var: Option<&mut tr_variant>, pos: usize) -> *mut tr_variant {
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
    {
        let vec = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::VectorIndex.0 as usize }>() } else { None };
        if let Some(vec) = vec {
//|         if (pos < std::size(*vec))
//|         {
            if pos < vec.len() {
//|             return &vec->at(pos);
                return &mut vec[pos] as *mut tr_variant;
//|         }
            }
//|     }
        }
    }
//|
//|     return {};
    return std::ptr::null_mut();
//| }
}
//|
//| bool tr_variantListRemove(tr_variant* const var, size_t pos)
//| {
pub fn tr_variantListRemove(mut var: Option<&mut tr_variant>, pos: usize) -> bool {
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr;
//|         vec != nullptr && pos < std::size(*vec))
//|     {
    {
        let vec = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::VectorIndex.0 as usize }>() } else { None };
        if vec.is_some() && pos < vec.as_ref().unwrap().len() {
//|         vec->erase(std::begin(*vec) + pos);
            vec.unwrap().remove(pos);
//|         return true;
            return true;
//|     }
        }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool tr_variantGetInt(tr_variant const* const var, int64_t* setme)
//| {
pub fn tr_variantGetInt(var: Option<&tr_variant>, setme: Option<&mut i64>) -> bool {
//|     return value_if(var, setme);
    return value_if(var, setme);
//| }
}
//|
//| bool tr_variantGetStrView(tr_variant const* const var, std::string_view* setme)
//| {
pub fn tr_variantGetStrView<'s>(var: Option<&'s tr_variant>, setme: Option<&mut &'s [u8]>) -> bool {
//|     return value_if(var, setme);
    return value_if(var, setme);
//| }
}
//|
//| bool tr_variantGetRaw(tr_variant const* v, std::byte const** setme_raw, size_t* setme_len)
//| {
pub fn tr_variantGetRaw(v: Option<&tr_variant>, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
//|     if (auto sv = std::string_view{}; tr_variantGetStrView(v, &sv))
//|     {
    {
        let mut sv: &[u8] = &[];
        if tr_variantGetStrView(v, Some(&mut sv)) {
//|         *setme_raw = reinterpret_cast<std::byte const*>(std::data(sv));
            *setme_raw = sv.as_ptr();
//|         *setme_len = std::size(sv);
            *setme_len = sv.len();
//|         return true;
            return true;
//|     }
        }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool tr_variantGetRaw(tr_variant const* v, uint8_t const** setme_raw, size_t* setme_len)
//| {
pub fn tr_variantGetRaw__2(v: Option<&tr_variant>, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
//|     if (auto sv = std::string_view{}; tr_variantGetStrView(v, &sv))
//|     {
    {
        let mut sv: &[u8] = &[];
        if tr_variantGetStrView(v, Some(&mut sv)) {
//|         *setme_raw = reinterpret_cast<uint8_t const*>(std::data(sv));
            *setme_raw = sv.as_ptr();
//|         *setme_len = std::size(sv);
            *setme_len = sv.len();
//|         return true;
            return true;
//|     }
        }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool tr_variantGetBool(tr_variant const* const var, bool* setme)
//| {
pub fn tr_variantGetBool(var: Option<&tr_variant>, setme: Option<&mut bool>) -> bool {
//|     return value_if(var, setme);
    return value_if(var, setme);
//| }
}
//|
//| bool tr_variantGetReal(tr_variant const* const var, double* setme)
//| {
pub fn tr_variantGetReal(var: Option<&tr_variant>, setme: Option<&mut f64>) -> bool {
//|     return value_if(var, setme);
    return value_if(var, setme);
//| }
}
//|
//| bool tr_variantDictFindInt(tr_variant* const var, tr_quark key, int64_t* setme)
//| {
pub fn tr_variantDictFindInt(var: Option<&mut tr_variant>, key: tr_quark, setme: Option<&mut i64>) -> bool {
//|     auto const* const child = tr_variantDictFind(var, key);
    let child = tr_variantDictFind(var, key);
//|     return tr_variantGetInt(child, setme);
    return tr_variantGetInt(child.map(|c| &*c), setme);
//| }
}
//|
//| bool tr_variantDictFindBool(tr_variant* const var, tr_quark key, bool* setme)
//| {
pub fn tr_variantDictFindBool(var: Option<&mut tr_variant>, key: tr_quark, setme: Option<&mut bool>) -> bool {
//|     auto const* const child = tr_variantDictFind(var, key);
    let child = tr_variantDictFind(var, key);
//|     return tr_variantGetBool(child, setme);
    return tr_variantGetBool(child.map(|c| &*c), setme);
//| }
}
//|
//| bool tr_variantDictFindReal(tr_variant* const var, tr_quark key, double* setme)
//| {
pub fn tr_variantDictFindReal(var: Option<&mut tr_variant>, key: tr_quark, setme: Option<&mut f64>) -> bool {
//|     auto const* const child = tr_variantDictFind(var, key);
    let child = tr_variantDictFind(var, key);
//|     return tr_variantGetReal(child, setme);
    return tr_variantGetReal(child.map(|c| &*c), setme);
//| }
}
//|
//| bool tr_variantDictFindStrView(tr_variant* const var, tr_quark key, std::string_view* setme)
//| {
pub fn tr_variantDictFindStrView<'s>(var: Option<&'s mut tr_variant>, key: tr_quark, setme: Option<&mut &'s [u8]>) -> bool {
//|     auto const* const child = tr_variantDictFind(var, key);
    let child = tr_variantDictFind(var, key);
//|     return tr_variantGetStrView(child, setme);
    return tr_variantGetStrView(child.map(|c| &*c), setme);
//| }
}
//|
//| bool tr_variantDictFindList(tr_variant* const var, tr_quark key, tr_variant** setme)
//| {
pub fn tr_variantDictFindList(var: Option<&mut tr_variant>, key: tr_quark, setme: &mut *mut tr_variant) -> bool {
//|     if (auto* const res = tr_variantDictFind(var, key); res != nullptr && res->holds_alternative<tr_variant::Vector>())
//|     {
    {
        let res = tr_variantDictFind(var, key).filter(|r| r.holds_alternative::<tr_variant__Vector>());
        if let Some(res) = res {
//|         *setme = res;
            *setme = res as *mut tr_variant;
//|         return true;
            return true;
//|     }
        }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool tr_variantDictFindDict(tr_variant* const var, tr_quark key, tr_variant** setme)
//| {
pub fn tr_variantDictFindDict(var: Option<&mut tr_variant>, key: tr_quark, setme: &mut *mut tr_variant) -> bool {
//|     if (auto* const res = tr_variantDictFind(var, key); res != nullptr && res->holds_alternative<tr_variant::Map>())
//|     {
    {
        let res = tr_variantDictFind(var, key).filter(|r| r.holds_alternative::<tr_variant__Map>());
        if let Some(res) = res {
//|         *setme = res;
            *setme = res as *mut tr_variant;
//|         return true;
            return true;
//|     }
        }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool tr_variantDictFindRaw(tr_variant* const var, tr_quark key, uint8_t const** setme_raw, size_t* setme_len)
//| {
pub fn tr_variantDictFindRaw(var: Option<&mut tr_variant>, key: tr_quark, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
//|     auto const* const child = tr_variantDictFind(var, key);
    let child = tr_variantDictFind(var, key);
//|     return tr_variantGetRaw(child, setme_raw, setme_len);
    return tr_variantGetRaw(child.map(|c| &*c), setme_raw, setme_len);
//| }
}
//|
//| bool tr_variantDictFindRaw(tr_variant* const var, tr_quark key, std::byte const** setme_raw, size_t* setme_len)
//| {
pub fn tr_variantDictFindRaw__2(var: Option<&mut tr_variant>, key: tr_quark, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
//|     auto const* const child = tr_variantDictFind(var, key);
    let child = tr_variantDictFind(var, key);
//|     return tr_variantGetRaw(child, setme_raw, setme_len);
    return tr_variantGetRaw(child.map(|c| &*c), setme_raw, setme_len);
//| }
}
//|
//| // ---
//|
//| void tr_variantInitList(tr_variant* initme, size_t n_reserve)
//| {
pub fn tr_variantInitList(initme: &mut tr_variant, n_reserve: usize) {
//|     auto vec = tr_variant::Vector{};
    let mut vec = tr_variant__Vector::new();
//|     vec.reserve(n_reserve);
    vec.reserve(n_reserve);
//|     *initme = std::move(vec);
    initme.operator_assign(vec);
//| }
}
//|
//| void tr_variantListReserve(tr_variant* const var, size_t n_reserve)
//| {
pub fn tr_variantListReserve(mut var: Option<&mut tr_variant>, n_reserve: usize) {
//|     TR_ASSERT(var != nullptr);
    TR_ASSERT!(var.is_some());
//|     TR_ASSERT(var->holds_alternative<tr_variant::Vector>());
    TR_ASSERT!(var.as_ref().unwrap().holds_alternative::<tr_variant__Vector>());
//|
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
    {
        let vec = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::VectorIndex.0 as usize }>() } else { None };
        if let Some(vec) = vec {
//|         vec->reserve(std::size(*vec) + n_reserve);
            // total capacity len + n is n slots past len() (Map::reserve)
            vec.reserve(n_reserve);
//|     }
        }
    }
//| }
}
//|
//| void tr_variantInitDict(tr_variant* initme, size_t n_reserve)
//| {
pub fn tr_variantInitDict(initme: &mut tr_variant, n_reserve: usize) {
//|     *initme = tr_variant::Map{ n_reserve };
    initme.operator_assign(tr_variant__Map::new__2(n_reserve));
//| }
}
//|
//| void tr_variantDictReserve(tr_variant* const var, size_t n_reserve)
//| {
pub fn tr_variantDictReserve(mut var: Option<&mut tr_variant>, n_reserve: usize) {
//|     TR_ASSERT(var != nullptr);
    TR_ASSERT!(var.is_some());
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
    TR_ASSERT!(var.as_ref().unwrap().holds_alternative::<tr_variant__Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
    {
        let map = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::MapIndex.0 as usize }>() } else { None };
        if let Some(map) = map {
//|         map->reserve(std::size(*map) + n_reserve);
            map.reserve(map.size().wrapping_add(n_reserve));
//|     }
        }
    }
//| }
}
//|
//| tr_variant* tr_variantListAdd(tr_variant* const var)
//| {
pub fn tr_variantListAdd(mut var: Option<&mut tr_variant>) -> *mut tr_variant {
//|     TR_ASSERT(var != nullptr);
    TR_ASSERT!(var.is_some());
//|     TR_ASSERT(var->holds_alternative<tr_variant::Vector>());
    TR_ASSERT!(var.as_ref().unwrap().holds_alternative::<tr_variant__Vector>());
//|
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
    {
        let vec = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::VectorIndex.0 as usize }>() } else { None };
        if let Some(vec) = vec {
//|         return &vec->emplace_back();
            vec.push(tr_variant::new());
            return vec.last_mut().unwrap() as *mut tr_variant;
//|     }
        }
    }
//|
//|     return nullptr;
    return std::ptr::null_mut();
//| }
}
//|
//| tr_variant* tr_variantListAddInt(tr_variant* const var, int64_t const value)
//| {
pub fn tr_variantListAddInt(var: Option<&mut tr_variant>, value: i64) -> *mut tr_variant {
//|     return vec_add(var, value);
    return vec_add(var, value);
//| }
}
//|
//| tr_variant* tr_variantListAddReal(tr_variant* const var, double const value)
//| {
pub fn tr_variantListAddReal(var: Option<&mut tr_variant>, value: f64) -> *mut tr_variant {
//|     return vec_add(var, value);
    return vec_add(var, value);
//| }
}
//|
//| tr_variant* tr_variantListAddBool(tr_variant* const var, bool const value)
//| {
pub fn tr_variantListAddBool(var: Option<&mut tr_variant>, value: bool) -> *mut tr_variant {
//|     return vec_add(var, value);
    return vec_add(var, value);
//| }
}
//|
//| tr_variant* tr_variantListAddStr(tr_variant* const var, std::string_view const value)
//| {
pub fn tr_variantListAddStr(var: Option<&mut tr_variant>, value: &[u8]) -> *mut tr_variant {
//|     return vec_add(var, std::string{ value });
    return vec_add(var, value.to_vec());
//| }
}
//|
//| tr_variant* tr_variantListAddStrView(tr_variant* const var, std::string_view value)
//| {
// [deviation: variant.006]
pub fn tr_variantListAddStrView(var: Option<&mut tr_variant>, value: &'static [u8]) -> *mut tr_variant {
//|     return vec_add(var, tr_variant::unmanaged_string(value));
    return vec_add(var, tr_variant::unmanaged_string(value));
//| }
}
//|
//| tr_variant* tr_variantListAddRaw(tr_variant* const var, void const* value, size_t n_bytes)
//| {
// [deviation: variant.007]
pub fn tr_variantListAddRaw(var: Option<&mut tr_variant>, value: &[u8]) -> *mut tr_variant {
//|     return vec_add(var, tr_variant::make_raw(value, n_bytes));
    return vec_add(var, tr_variant::make_raw(value));
//| }
}
//|
//| tr_variant* tr_variantListAddList(tr_variant* const var, size_t const n_reserve)
//| {
pub fn tr_variantListAddList(var: Option<&mut tr_variant>, n_reserve: usize) -> *mut tr_variant {
//|     return vec_add(var, tr_variant::make_vector(n_reserve));
    return vec_add(var, tr_variant::make_vector(n_reserve));
//| }
}
//|
//| tr_variant* tr_variantListAddDict(tr_variant* const var, size_t const n_reserve)
//| {
pub fn tr_variantListAddDict(var: Option<&mut tr_variant>, n_reserve: usize) -> *mut tr_variant {
//|     return vec_add(var, tr_variant::make_map(n_reserve));
    return vec_add(var, tr_variant::make_map(n_reserve));
//| }
}
//|
// [deviation: variant.009] `tr_variantDictAdd` for a parsed key (owned bytes when unknown, never interned)
pub fn tr_variantDictAddKey(mut var: Option<&mut tr_variant>, key: tr_variant__MapKey) -> *mut tr_variant {
    if let Some(map) = var.as_mut().and_then(|v| v.get_if::<tr_variant__Map>()) {
        return map.operator_index_key(key) as *mut tr_variant;
    }
    return std::ptr::null_mut();
}
//| tr_variant* tr_variantDictAdd(tr_variant* const var, tr_quark key)
//| {
pub fn tr_variantDictAdd(mut var: Option<&mut tr_variant>, key: tr_quark) -> *mut tr_variant {
//|     TR_ASSERT(var != nullptr);
    TR_ASSERT!(var.is_some());
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
    TR_ASSERT!(var.as_ref().unwrap().holds_alternative::<tr_variant__Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
    {
        let map = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::MapIndex.0 as usize }>() } else { None };
        if let Some(map) = map {
//|         return &(*map)[key];
            return map.operator_index(&key) as *mut tr_variant;
//|     }
        }
    }
//|
//|     return {};
    return std::ptr::null_mut();
//| }
}
//|
//| tr_variant* tr_variantDictAddInt(tr_variant* const var, tr_quark const key, int64_t const val)
//| {
pub fn tr_variantDictAddInt(var: Option<&mut tr_variant>, key: tr_quark, val: i64) -> *mut tr_variant {
//|     return dict_set(var, key, val);
    return dict_set(var, key, val);
//| }
}
//|
//| tr_variant* tr_variantDictAddBool(tr_variant* const var, tr_quark key, bool val)
//| {
pub fn tr_variantDictAddBool(var: Option<&mut tr_variant>, key: tr_quark, val: bool) -> *mut tr_variant {
//|     return dict_set(var, key, val);
    return dict_set(var, key, val);
//| }
}
//|
//| tr_variant* tr_variantDictAddReal(tr_variant* const var, tr_quark const key, double const val)
//| {
pub fn tr_variantDictAddReal(var: Option<&mut tr_variant>, key: tr_quark, val: f64) -> *mut tr_variant {
//|     return dict_set(var, key, val);
    return dict_set(var, key, val);
//| }
}
//|
//| tr_variant* tr_variantDictAddStr(tr_variant* const var, tr_quark const key, std::string_view const val)
//| {
pub fn tr_variantDictAddStr(var: Option<&mut tr_variant>, key: tr_quark, val: &[u8]) -> *mut tr_variant {
//|     return dict_set(var, key, val);
    return dict_set(var, key, val);
//| }
}
//|
//| tr_variant* tr_variantDictAddRaw(tr_variant* const var, tr_quark const key, void const* const value, size_t const n_bytes)
//| {
// [deviation: variant.007]
pub fn tr_variantDictAddRaw(var: Option<&mut tr_variant>, key: tr_quark, value: &[u8]) -> *mut tr_variant {
//|     return dict_set(var, key, std::string{ static_cast<char const*>(value), n_bytes });
    return dict_set(var, key, value.to_vec());
//| }
}
//|
//| tr_variant* tr_variantDictAddList(tr_variant* const var, tr_quark const key, size_t const n_reserve)
//| {
pub fn tr_variantDictAddList(var: Option<&mut tr_variant>, key: tr_quark, n_reserve: usize) -> *mut tr_variant {
//|     return dict_set(var, key, tr_variant::make_vector(n_reserve));
    return dict_set(var, key, tr_variant::make_vector(n_reserve));
//| }
}
//|
//| tr_variant* tr_variantDictAddStrView(tr_variant* const var, tr_quark const key, std::string_view const val)
//| {
// [deviation: variant.006]
pub fn tr_variantDictAddStrView(var: Option<&mut tr_variant>, key: tr_quark, val: &'static [u8]) -> *mut tr_variant {
//|     return dict_set(var, key, tr_variant::unmanaged_string(val));
    return dict_set(var, key, tr_variant::unmanaged_string(val));
//| }
}
//|
//| tr_variant* tr_variantDictAddDict(tr_variant* const var, tr_quark key, size_t n_reserve)
//| {
pub fn tr_variantDictAddDict(var: Option<&mut tr_variant>, key: tr_quark, n_reserve: usize) -> *mut tr_variant {
//|     return dict_set(var, key, tr_variant::make_map(n_reserve));
    return dict_set(var, key, tr_variant::make_map(n_reserve));
//| }
}
//|
//| bool tr_variantDictRemove(tr_variant* const var, tr_quark key)
//| {
pub fn tr_variantDictRemove(mut var: Option<&mut tr_variant>, key: tr_quark) -> bool {
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
    {
        let map = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::MapIndex.0 as usize }>() } else { None };
        if let Some(map) = map {
//|         return map->erase(key) != 0U;
            return map.erase(key) != 0;
//|     }
        }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| // ---
//|
//| bool tr_variantDictChild(tr_variant* const var, size_t pos, tr_quark* key, tr_variant** setme_value)
//| {
pub fn tr_variantDictChild(mut var: Option<&mut tr_variant>, pos: usize, key: &mut tr_quark, setme_value: &mut *mut tr_variant) -> bool {
//|     TR_ASSERT(var != nullptr);
    TR_ASSERT!(var.is_some());
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
    TR_ASSERT!(var.as_ref().unwrap().holds_alternative::<tr_variant__Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr;
//|         map != nullptr && pos < std::size(*map))
//|     {
    {
        let map = if var.is_some() { var.as_mut().unwrap().get_if__3::<{ tr_variant::MapIndex.0 as usize }>() } else { None };
        if map.is_some() && pos < map.as_ref().unwrap().size() {
            let map = map.unwrap();
//|         auto iter = std::begin(*map);
            let mut iter = map.begin();
//|         std::advance(iter, pos);
            iter = iter.wrapping_add(pos);
//|         *key = iter->first;
            *key = *map.vec_[iter].0.quark();
//|         *setme_value = &iter->second;
            *setme_value = &mut map.vec_[iter].1 as *mut tr_variant;
//|         return true;
            return true;
//|     }
        }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| void tr_variantMergeDicts(tr_variant* const tgt, tr_variant const* const src)
//| {
pub fn tr_variantMergeDicts(tgt: &mut tr_variant, src: &tr_variant) {
//|     TR_ASSERT(tgt != nullptr);
    TR_ASSERT!((tgt as *mut tr_variant as usize) != 0);
//|     TR_ASSERT(src != nullptr);
    TR_ASSERT!((src as *const tr_variant as usize) != 0);
//|     tgt->merge(*src);
    tgt.merge(src);
//| }
}
//|
//| // ---
//|
//| std::optional<tr_variant> tr_variant_serde::parse(std::string_view input)
//| {
impl tr_variant_serde {
    pub fn parse(&mut self, input: &[u8]) -> Option<tr_variant> {
//|     error_ = {};
        self.error_ = tr_error::new();
//|     return type_ == Type::Json ? parse_json(input) : parse_benc(input);
        return if self.type_ == tr_variant_serde__Type::Json { self.parse_json(input) } else { self.parse_benc(input) };
//| }
    }
}
//|
//| [[nodiscard]] std::optional<tr_variant> tr_variant_serde::parse_file(std::string_view filename)
//| {
impl tr_variant_serde {
    pub fn parse_file(&mut self, filename: &[u8]) -> Option<tr_variant> {
//|     TR_ASSERT_MSG(!parse_inplace_, "not supported in from_file()");
        TR_ASSERT_MSG!(!self.parse_inplace_, b"not supported in from_file()");
//|     parse_inplace_ = false;
        self.parse_inplace_ = false;
//|
//|     if (auto buf = std::vector<char>{}; tr_file_read(filename, buf, &error_))
//|     {
        {
            let mut buf: Vec<u8> = Vec::new();
            if tr_file_read(filename, &mut buf, Some(&mut self.error_)) {
//|         return parse(buf);
                return self.parse__2(&buf);
//|     }
            }
        }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| std::string tr_variant_serde::to_string(tr_variant const& var) const
//| {
impl tr_variant_serde {
    pub fn to_string(&self, var: &tr_variant) -> Vec<u8> {
//|     return type_ == Type::Json ? to_json_string(var) : to_benc_string(var);
        return if self.type_ == tr_variant_serde__Type::Json { self.to_json_string(var) } else { tr_variant_serde::to_benc_string(var) };
//| }
    }
}
//|
//| bool tr_variant_serde::to_file(tr_variant const& var, std::string_view filename)
//| {
impl tr_variant_serde {
    pub fn to_file(&mut self, var: &tr_variant, filename: &[u8]) -> bool {
//|     tr_file_save(filename, to_string(var), &error_);
        tr_file_save__2(filename, &self.to_string(var), Some(&mut self.error_));
//|
//|     if (error_)
//|     {
        if self.error_.operator_bool() {
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't save '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", error_.message()),
//|                 fmt::arg("error_code", error_.code())));
            // [deviation: variant.004]
            tr_logAddError!(fmt_runtime(
                __!(b"Couldn't save '{path}': {error} ({error_code})"),
                &[
                    ("path", &B(filename) as &dyn Display),
                    ("error", &B(self.error_.message()) as &dyn Display),
                    ("error_code", &self.error_.code() as &dyn Display),
                ],
            ));
//|         return false;
            return false;
//|     }
        }
//|
//|     return true;
        return true;
//| }
    }
}

/// Owned-stack tree builder shared by the benc and JSON parsers (UNS-12). Open containers live in
/// `stack` by value; a finished container moves into its parent (or into `top`), so no pointer into
/// a half-built tree is ever held. Insertion order into each parent is the order the values start,
/// as with the upstream in-place builder, because a child finishes before its next sibling starts.
#[derive(Debug, Default)]
pub(crate) struct tr_variant_builder {
    top: tr_variant,
    stack: Vec<tr_variant_builder_frame>,
    key: Option<tr_variant__MapKey>,
}
#[derive(Debug)]
struct tr_variant_builder_frame {
    node: tr_variant,
    slot: tr_variant_builder_slot,
}
#[derive(Debug)]
enum tr_variant_builder_slot {
    Top,
    List,
    Map(tr_variant__MapKey),
}
impl tr_variant_builder {
    pub(crate) fn new() -> Self {
        Self { top: tr_variant::new(), stack: Vec::new(), key: None }
    }
    /// Number of open containers.
    pub(crate) fn depth(&self) -> usize {
        self.stack.len()
    }
    /// The innermost open container.
    pub(crate) fn last_mut(&mut self) -> Option<&mut tr_variant> {
        self.stack.last_mut().map(|f| &mut f.node)
    }
    /// Remembers the key of the next value of the innermost open map.
    pub(crate) fn set_key(&mut self, key: tr_variant__MapKey) {
        self.key = Some(key);
    }
    /// Where the next value goes; `None` when the parent is a map and no key is pending.
    fn take_slot(&mut self) -> Option<tr_variant_builder_slot> {
        match self.stack.last() {
            None => Some(tr_variant_builder_slot::Top),
            Some(f) if f.node.holds_alternative::<tr_variant__Vector>() => Some(tr_variant_builder_slot::List),
            Some(f) if f.node.holds_alternative::<tr_variant__Map>() => self.key.take().map(tr_variant_builder_slot::Map),
            Some(_) => None,
        }
    }
    fn insert(&mut self, slot: tr_variant_builder_slot, value: tr_variant) {
        match slot {
            tr_variant_builder_slot::Top => self.top = value,
            tr_variant_builder_slot::List => {
                if let Some(vec) = self.stack.last_mut().and_then(|f| f.node.get_if::<tr_variant__Vector>()) {
                    vec.push(value);
                }
            }
            tr_variant_builder_slot::Map(key) => {
                if let Some(map) = self.stack.last_mut().and_then(|f| f.node.get_if::<tr_variant__Map>()) {
                    *map.operator_index_key(key) = value;
                }
            }
        }
    }
    /// Adds a finished scalar; false when there is no slot for it.
    pub(crate) fn leaf(&mut self, value: tr_variant) -> bool {
        match self.take_slot() {
            Some(slot) => {
                self.insert(slot, value);
                true
            }
            None => false,
        }
    }
    /// Opens `container` (an empty list or map) in the next slot; false when there is no slot.
    pub(crate) fn push(&mut self, container: tr_variant) -> bool {
        match self.take_slot() {
            Some(slot) => {
                self.stack.push(tr_variant_builder_frame { node: container, slot });
                true
            }
            None => false,
        }
    }
    /// Closes the innermost container and moves it into its parent; false when none is open.
    pub(crate) fn pop(&mut self) -> bool {
        match self.stack.pop() {
            Some(frame) => {
                self.insert(frame.slot, frame.node);
                true
            }
            None => false,
        }
    }
    /// The finished tree.
    pub(crate) fn finish(self) -> tr_variant {
        self.top
    }
}
