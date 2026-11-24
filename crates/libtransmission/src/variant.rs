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
//|             return std::begin(vec_);
//|         }
    pub fn begin(&mut self) -> usize {
        return self.begin__2();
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
//|             return std::cbegin(vec_);
//|         }
    pub fn cbegin(&self) -> usize {
        return self.begin__2();
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto end() noexcept
//|         {
impl tr_variant__Map {
//|             return std::end(vec_);
//|         }
    pub fn end(&mut self) -> usize {
        return self.end__2();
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
//|             return std::cend(vec_);
//|         }
    pub fn cend(&self) -> usize {
        return self.end__2();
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
//|             auto const predicate = [key](auto const& item)
//|             {
//|                 return item.first == key;
//|             };
//|             return std::find_if(std::begin(vec_), std::end(vec_), predicate);
//|         }
    pub fn find(&mut self, key: tr_quark) -> usize {
        return self.find__2(key);
    }
}
//|
//|         [[nodiscard]] TR_CONSTEXPR20 auto find(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
//|             return Vector::const_iterator{ const_cast<Map*>(this)->find(key) };
//|         }
    pub fn find__2(&self, key: tr_quark) -> usize {
        // [deviation: variant.005]
        // upstream const_cast<Map*>(this)->find(key) is UB-prone under Stacked Borrows; same search through &self
        // [deviation: variant.009] see key_predicate
        return self.position(key).unwrap_or(self.vec_.len());
    }
    /// RW-05: the one search; `find`/`find__2` are its index-or-`end()` forms.
    pub fn position(&self, key: tr_quark) -> Option<usize> {
        return self.vec_.iter().position(self.key_predicate(key));
    }
    /// The child stored under `key`.
    pub fn get(&self, key: tr_quark) -> Option<&tr_variant> {
        return self.position(key).map(|i| &self.vec_[i].1);
    }
    pub fn get_mut(&mut self, key: tr_quark) -> Option<&mut tr_variant> {
        return self.position(key).map(|i| &mut self.vec_[i].1);
    }
}
//|
//|         [[nodiscard]] auto contains(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
//|             return find(key) != end(); // NOLINT(readability-container-contains)
//|         }
    pub fn contains(&self, key: tr_quark) -> bool {
        return self.position(key).is_some();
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
//|             if (auto iter = find(key); iter != end())
//|             {
//|                 vec_.erase(iter);
//|                 return 1U;
//|             }
//|
//|             return 0U;
//|         }
    pub fn erase(&mut self, key: tr_quark) -> u32 {
        return match self.position(key) {
            Some(i) => {
                self.vec_.remove(i);
                1
            }
            None => 0,
        };
    }
}
//|
//|         bool replace_key(tr_quark const old_key, tr_quark const new_key)
//|         {
impl tr_variant__Map {
//|             if (contains(new_key))
//|             {
//|                 return false;
//|             }
//|
//|             auto iter = find(old_key);
//|             if (iter == end())
//|             {
//|                 return false;
//|             }
//|
//|             iter->first = new_key;
//|             return true;
//|         }
    pub fn replace_key(&mut self, old_key: tr_quark, new_key: tr_quark) -> bool {
        if self.contains(new_key) {
            return false;
        }
        return match self.position(old_key) {
            Some(i) => {
                self.vec_[i].0 = tr_variant__MapKey::from_quark(new_key);
                true
            }
            None => false,
        };
    }
}
//|
//|         [[nodiscard]] tr_variant& operator[](tr_quark const& key)
//|         {
impl tr_variant__Map {
//|             if (auto const iter = find(key); iter != end())
//|             {
//|                 return iter->second;
//|             }
//|
//|             return vec_.emplace_back(key, tr_variant{}).second;
//|         }
    pub fn operator_index(&mut self, key: &tr_quark) -> &mut tr_variant {
        let i = match self.position(*key) {
            Some(i) => i,
            None => {
                self.vec_.push((tr_variant__MapKey::from_quark(*key), tr_variant::new()));
                self.vec_.len() - 1
            }
        };
        return &mut self.vec_[i].1;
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
//|             if (auto iter = find(key); iter != end())
//|             {
//|                 return { iter->second, false };
//|             }
//|
//|             return { vec_.emplace_back(key, tr_variant{ std::forward<Val>(val) }).second, true };
//|         }
    pub fn try_emplace<T: tr_variant__Val>(&mut self, key: tr_quark, val: T) -> (&mut tr_variant, bool) {
        if let Some(i) = self.position(key) {
            return (&mut self.vec_[i].1, false);
        }
        self.vec_.push((tr_variant__MapKey::from_quark(key), tr_variant::new__2(val)));
        return (&mut self.vec_.last_mut().unwrap().1, true);
    }
}
//|
//|         template<typename Val>
//|         std::pair<tr_variant&, bool> insert_or_assign(tr_quark const key, Val&& val)
//|         {
impl tr_variant__Map {
//|             auto res = try_emplace(key, std::forward<Val>(val));
//|             if (!res.second)
//|             {
//|                 res.first = std::forward<Val>(val);
//|             }
//|             return res;
//|         }
    pub fn insert_or_assign<T: tr_variant__Val>(&mut self, key: tr_quark, val: T) -> (&mut tr_variant, bool) {
        // [deviation: variant.001]
        // one search: assign in place when found, else append
        return match self.position(key) {
            Some(i) => {
                let slot = &mut self.vec_[i].1;
                slot.operator_assign(val);
                (slot, false)
            }
            None => self.try_emplace(key, val),
        };
    }
}
//|
//|         // --- custom functions
//|
//|         template<typename Type>
//|         [[nodiscard]] TR_CONSTEXPR20 auto* find_if(tr_quark const key) noexcept
//|         {
impl tr_variant__Map {
//|             auto const iter = find(key);
//|             return iter != end() ? iter->second.get_if<Type>() : nullptr;
//|         }
    pub fn find_if<Type: tr_variant__Alt>(&mut self, key: tr_quark) -> Option<&mut Type> {
        return self.get_mut(key).and_then(|v| v.get_if::<Type>());
    }
}
//|
//|         template<typename Type>
//|         [[nodiscard]] TR_CONSTEXPR20 auto const* find_if(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
//|             return const_cast<Map*>(this)->find_if<Type>(key);
//|         }
    pub fn find_if__2<Type: tr_variant__Alt>(&self, key: tr_quark) -> Option<&Type> {
        // [deviation: variant.005]
        // same lookup as find_if() through &self (no const_cast to &mut)
        return self.get(key).and_then(|v| v.get_if__2::<Type>());
    }
}
//|
//|         template<typename Type>
//|         [[nodiscard]] std::optional<Type> value_if(tr_quark const key) const noexcept
//|         {
impl tr_variant__Map {
//|             if (auto it = find(key); it != end())
//|             {
//|                 return it->second.value_if<Type>();
//|             }
//|
//|             return std::nullopt;
//|         }
    pub fn value_if<'s, Type: tr_variant__ValueIf<'s>>(&'s self, key: tr_quark) -> Option<Type> {
        return self.get(key).and_then(|v| v.value_if__2::<Type>());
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
    /// `(key bytes, child)` sorted by key bytes. Keys are unique by construction, so no tie-break is needed.
    pub fn sorted_entries(&self) -> Vec<(&[u8], &tr_variant)> {
        let mut entries: Vec<(&[u8], &tr_variant)> = self.iter_keys().map(|(key, child)| (key.bytes(), child)).collect();
        entries.sort_by_key(|e| e.0);
        return entries;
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
        Self { val_: Val::Empty(()) }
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
    pub fn new__2<T: tr_variant__Val>(value: T) -> Self {
        let mut this = Self { val_: Val::Empty(()) };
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
        ret.val_ = Val::Map(tr_variant__Map::new__2(n_reserve));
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
        ret.val_ = Val::List(Vec::new());
        if let Val::List(v) = &mut ret.val_ {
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
        ret.val_ = Val::StaticStr(val);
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
// [glue: R4.6, `if constexpr` on a type] RW-05: one `From<T> for Val` per instantiation of `Val` (the branch C++ selects for
// that type). `tr_variant__Val` stays as a thin compat trait over `Into<Val>`: another module that assigns a value of its own
// enum class to a tr_variant keeps its `impl tr_variant__Val for <enum>` (`this.operator_assign(self.0 as i64)`).
pub trait tr_variant__Val: Sized {
    fn assign_to(self, this: &mut tr_variant);
}
impl<T: Into<Val>> tr_variant__Val for T {
    fn assign_to(self, this: &mut tr_variant) {
        this.val_ = self.into();
    }
}
macro_rules! val_from {
    ($($t:ty => |$v:ident| $e:expr),* $(,)?) => { $(impl From<$t> for Val { fn from($v: $t) -> Val { $e } })* };
}
val_from! {
    // std::is_integral_v<bool> is true in C++, so bool is its own branch and is never stored as an int
    bool => |v| Val::Bool(v),
    i8 => |v| Val::Int(v as i64), i16 => |v| Val::Int(v as i64), i32 => |v| Val::Int(v as i64), i64 => |v| Val::Int(v),
    isize => |v| Val::Int(v as i64), u8 => |v| Val::Int(v as i64), u16 => |v| Val::Int(v as i64), u32 => |v| Val::Int(v as i64),
    // [deviation: variant.008] u64/usize above i64::MAX saturate instead of wrapping negative (JSON-B7)
    u64 => |v| Val::Int(i64::try_from(v).unwrap_or(i64::MAX)),
    usize => |v| Val::Int(i64::try_from(v).unwrap_or(i64::MAX)),
    () => |_v| Val::Empty(()),
    shim::nullptr_t => |v| Val::Null(v),
    f64 => |v| Val::Real(v),
    Vec<u8> => |v| Val::Str(v),
    tr_variant__Vector => |v| Val::List(v),
    tr_variant__Map => |v| Val::Map(v),
    // Val = tr_variant: the non-template move assignment wins over the template in C++
    tr_variant => |v| v.val_,
}
// std::string_view assignment takes ownership by copying; use unmanaged_string() for a shallow view.
impl From<&[u8]> for Val {
    fn from(v: &[u8]) -> Val {
        Val::Str(v.to_vec())
    }
}
// The C `char const*` branch: `Option<&CStr>` (None is the C nullptr, stored as "") and `&CStr`.
impl From<Option<&std::ffi::CStr>> for Val {
    fn from(v: Option<&std::ffi::CStr>) -> Val {
        Val::Str(v.map_or(&[][..], |c| c.to_bytes()).to_vec())
    }
}
impl From<&std::ffi::CStr> for Val {
    fn from(v: &std::ffi::CStr) -> Val {
        Val::Str(v.to_bytes().to_vec())
    }
}
// Raw-pointer forms kept for track-C callers (DEFERRED: rpcimpl.rs:1084-2666 and tests/rpc_test.rs pass `c"..".as_ptr()`); new code uses `Option<&CStr>`.
impl From<*const c_char> for Val {
    // RS-18 (C115): a trait method cannot be `unsafe`, and the 6 rpcimpl.rs sites plus 35 test sites pass NUL-terminated literals or NUL-terminated stats arrays; narrow allow until they move to `&CStr` (DC candidate).
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn from(v: *const c_char) -> Val {
        // SAFETY: a non-null `v` is a NUL-terminated C string supplied by the caller, as in upstream.
        Val::Str(unsafe { cstr_to_sv(v) }.to_vec())
    }
}
impl From<*mut c_char> for Val {
    fn from(v: *mut c_char) -> Val {
        Val::from(v as *const c_char)
    }
}
impl tr_variant {
    pub fn operator_assign<T: tr_variant__Val>(&mut self, value: T) -> &mut tr_variant {
//|         if constexpr (std::is_same_v<Val, std::string_view>)
//|         {
//|             // Note: std::string_view assignment takes ownership by copying.
//|             // Use unmanaged_string() if you want the variant to hold a shallow copy.
//|             val_.emplace<std::string>(value);
//|         }
//|         else if constexpr (std::is_same_v<Val, char const*> || std::is_same_v<Val, char*>)
//|         {
//|             val_.emplace<std::string>(value != nullptr ? value : "");
//|         }
//|         // note: std::is_integral_v<bool> is true, so this check
//|         // must come first to prevent bools from being stored as ints
//|         else if constexpr (std::is_same_v<Val, bool>)
//|         {
//|             val_.emplace<bool>(value);
//|         }
//|         else if constexpr (std::is_integral_v<Val> || std::is_enum_v<Val>)
//|         {
//|             val_ = static_cast<int64_t>(value);
//|         }
//|         else
//|         {
//|             val_ = std::move(value);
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
    // RW-05: lifetime-tied accessors; the borrow of the variant bounds every view.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        return self.value_if__2::<&[u8]>();
    }
    pub fn as_int(&self) -> Option<i64> {
        return self.value_if__2::<i64>();
    }
    pub fn as_bool(&self) -> Option<bool> {
        return self.value_if__2::<bool>();
    }
    pub fn as_real(&self) -> Option<f64> {
        return self.value_if__2::<f64>();
    }
    pub fn as_list(&self) -> Option<&tr_variant__Vector> {
        return self.get_if__2::<tr_variant__Vector>();
    }
    pub fn as_list_mut(&mut self) -> Option<&mut tr_variant__Vector> {
        return self.get_if::<tr_variant__Vector>();
    }
    pub fn as_map(&self) -> Option<&tr_variant__Map> {
        return self.get_if__2::<tr_variant__Map>();
    }
    pub fn as_map_mut(&mut self) -> Option<&mut tr_variant__Map> {
        return self.get_if::<tr_variant__Map>();
    }
}
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr auto* get_if() noexcept
//|     {
impl tr_variant {
    pub fn get_if<T: tr_variant__Alt>(&mut self) -> Option<&mut T> {
//|         static_assert(
//|             !std::is_same_v<std::decay_t<Val>, std::string> && !std::is_same_v<std::decay_t<Val>, std::string_view>,
//|             "not supported -- use value_if<std::string_view>() instead.");
// [no-equivalent: static_assert]
//|         return std::get_if<Val>(&val_);
        return T::alt_mut(&mut self.val_);
//|     }
    }
}
// [glue: R4.11] `std::get_if<Val>(&val_)` for each alternative type.
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr auto const* get_if() const noexcept
//|     {
pub trait tr_variant__Alt: Sized {
    fn alt(val: &Val) -> Option<&Self>;
    fn alt_mut(val: &mut Val) -> Option<&mut Self>;
}
macro_rules! alt {
    ($($t:ty => $v:ident),* $(,)?) => { $(impl tr_variant__Alt for $t {
        fn alt(val: &Val) -> Option<&$t> { if let Val::$v(x) = val { Some(x) } else { None } }
        fn alt_mut(val: &mut Val) -> Option<&mut $t> { if let Val::$v(x) = val { Some(x) } else { None } }
    })* };
}
alt! {
    () => Empty, shim::nullptr_t => Null, bool => Bool, i64 => Int, f64 => Real, Vec<u8> => Str,
    &'static [u8] => StaticStr, tr_variant__Vector => List, tr_variant__Map => Map,
}
impl tr_variant {
    pub fn get_if__2<T: tr_variant__Alt>(&self) -> Option<&T> {
//|         static_assert(
//|             !std::is_same_v<std::decay_t<Val>, std::string> && !std::is_same_v<std::decay_t<Val>, std::string_view>,
//|             "not supported -- use value_if<std::string_view>() instead.");
// [no-equivalent: static_assert]
//|         return const_cast<tr_variant*>(this)->get_if<Val>();
        // [deviation: variant.005]
        // same lookup as get_if() through &self (no const_cast to &mut)
        return T::alt(&self.val_);
//|     }
    }
}
//|
//|     template<size_t Index>
//|     [[nodiscard]] constexpr auto* get_if() noexcept
//|     {
//|         return std::get_if<Index>(&val_);
//|     }
//|
//|     template<size_t Index>
//|     [[nodiscard]] constexpr auto const* get_if() const noexcept
//|     {
//|         return const_cast<tr_variant*>(this)->get_if<Index>();
//|     }
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr std::optional<Val> value_if() noexcept
//|     {
// [no-equivalent: get_if<Index>: the alternatives are the named variants of `Val` (RW-05); use get_if::<T>() / get_if__2::<T>()]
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
impl<'s, T: tr_variant__ValueIfGeneric + tr_variant__Alt + Clone> tr_variant__ValueIf<'s> for T {
    fn value_if(this: &'s tr_variant) -> Option<T> {
//|         if (auto const* const val = get_if<Val>())
//|         {
        {
            // [deviation: variant.005]
            let val = this.get_if__2::<T>();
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
    pub fn value_if<'s, T: tr_variant__ValueIf<'s>>(&'s mut self) -> Option<T> {
        // [deviation: variant.005]
        return T::value_if(&*self);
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
    pub fn value_if__2<'s, T: tr_variant__ValueIf<'s>>(&'s self) -> Option<T> {
//|         return const_cast<tr_variant*>(this)->value_if<Val>();
        // [deviation: variant.005]
        // the ValueIf specialisations only read, so they take &tr_variant and the const form calls them directly
        return T::value_if(self);
//|     }
    }
}
//|
//|     template<typename Val>
//|     [[nodiscard]] constexpr bool holds_alternative() const noexcept
//|     {
//|         if constexpr (std::is_same_v<Val, std::string_view>)
//|         {
//|             return std::holds_alternative<std::string>(val_) || std::holds_alternative<std::string_view>(val_);
//|         }
//|         else
//|         {
//|             return std::holds_alternative<Val>(val_);
//|         }
//|     }
//|
pub trait tr_variant__HoldsAlternative {
    fn holds_alternative(val: &Val) -> bool;
}
macro_rules! holds {
    ($($t:ty => $v:ident),* $(,)?) => { $(impl tr_variant__HoldsAlternative for $t {
        fn holds_alternative(val: &Val) -> bool { matches!(val, Val::$v(_)) }
    })* };
}
holds! {
    () => Empty, shim::nullptr_t => Null, bool => Bool, i64 => Int, f64 => Real, Vec<u8> => Str,
    tr_variant__Vector => List, tr_variant__Map => Map,
}
// std::string_view: either string storage
impl<'a> tr_variant__HoldsAlternative for &'a [u8] {
    fn holds_alternative(val: &Val) -> bool {
        return matches!(val, Val::Str(_) | Val::StaticStr(_));
    }
}
impl tr_variant {
    pub fn holds_alternative<T: tr_variant__HoldsAlternative>(&self) -> bool {
        return T::holds_alternative(&self.val_);
    }
}
//|     void clear()
//|     {
impl tr_variant {
    pub fn clear(&mut self) {
//|         val_.emplace<std::monostate>();
        self.val_ = Val::Empty(());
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
            Val::Empty(x) => visitor.operator_call(x),
            Val::Null(x) => visitor.operator_call__2(x),
            Val::Bool(x) => visitor.operator_call__3(x),
            Val::Int(x) => visitor.operator_call__4(x),
            Val::Real(x) => visitor.operator_call__5(x),
            Val::Str(x) => visitor.operator_call__6(x),
            Val::StaticStr(x) => visitor.operator_call__7(x),
            Val::List(x) => visitor.operator_call__8(x),
            Val::Map(x) => visitor.operator_call__9(x),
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
            Val::Empty(x) => visitor.operator_call(x),
            Val::Null(x) => visitor.operator_call__2(x),
            Val::Bool(x) => visitor.operator_call__3(x),
            Val::Int(x) => visitor.operator_call__4(x),
            Val::Real(x) => visitor.operator_call__5(x),
            Val::Str(x) => visitor.operator_call__6(x),
            Val::StaticStr(x) => visitor.operator_call__7(x),
            Val::List(x) => visitor.operator_call__8(x),
            Val::Map(x) => visitor.operator_call__9(x),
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
/// The value of a `tr_variant`: one named variant per alternative (RW-05; the translated `std::variant` was `Alt0..Alt8`).
#[derive(Debug)]
pub enum Val {
    Empty(()),
    Null(shim::nullptr_t),
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(Vec<u8>),
    // [gap: stored string_view]
    // [deviation: variant.006]
    StaticStr(&'static [u8]),
    List(tr_variant__Vector),
    Map(tr_variant__Map),
}
impl Val {
    pub fn index(&self) -> usize {
        return match self {
            Val::Empty(_) => 0,
            Val::Null(_) => 1,
            Val::Bool(_) => 2,
            Val::Int(_) => 3,
            Val::Real(_) => 4,
            Val::Str(_) => 5,
            Val::StaticStr(_) => 6,
            Val::List(_) => 7,
            Val::Map(_) => 8,
        };
    }
}
#[repr(C)]
#[derive(Debug)]
pub struct tr_variant {
    val_: Val,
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
//|     if (var != nullptr)
//|     {
//|         if (auto const* const vec = var->get_if<tr_variant::Vector>(); vec != nullptr)
//|         {
//|             return std::size(*vec);
//|         }
//|     }
//|
//|     return {};
//| }
pub fn tr_variantListSize(var: Option<&tr_variant>) -> usize {
    return var.and_then(tr_variant::as_list).map_or(0, |v| v.len());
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
//|     if (var != nullptr)
//|     {
//|         if (auto val = var->value_if<T>())
//|         {
//|             if (setme)
//|             {
//|                 *setme = *val;
//|             }
//|             return true;
//|         }
//|     }
//|
//|     return false;
//| }
//|
//| template<typename T>
//| [[nodiscard]] tr_variant* dict_set(tr_variant* const var, tr_quark const key, T&& val)
//| {
//|     TR_ASSERT(var != nullptr);
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
//|         return &map->insert_or_assign(key, std::forward<T>(val)).first;
//|     }
//|
//|     return {};
//| }
//|
//| template<typename T>
//| [[nodiscard]] tr_variant* vec_add(tr_variant* const var, T&& val)
//| {
//|     TR_ASSERT(var != nullptr);
//|     TR_ASSERT(var->holds_alternative<tr_variant::Vector>());
//|
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
//|         return &vec->emplace_back(std::forward<T>(val));
//|     }
//|
//|     return {};
//| }
/// The one "child of the right kind" accessor of the C-style API (RW-05): `None` when `var` is absent or not a list / dict.
fn list_mut(var: Option<&mut tr_variant>) -> Option<&mut tr_variant__Vector> {
    return var.and_then(tr_variant::as_list_mut);
}
fn dict_mut(var: Option<&mut tr_variant>) -> Option<&mut tr_variant__Map> {
    return var.and_then(tr_variant::as_map_mut);
}
/// Out-param form of an `Option` result: stores `found` through `setme` and says whether there was one.
fn store<T>(found: Option<T>, setme: Option<&mut T>) -> bool {
    return match found {
        Some(v) => {
            if let Some(setme) = setme {
                *setme = v;
            }
            true
        }
        None => false,
    };
}
fn value_if<'s, T: tr_variant__ValueIf<'s>>(var: Option<&'s tr_variant>, setme: Option<&mut T>) -> bool {
    return store(var.and_then(|v| v.value_if__2::<T>()), setme);
}
/// The raw pointer of a C-style result (null when there is none).
fn raw_ptr(child: Option<&mut tr_variant>) -> *mut tr_variant {
    return child.map_or(std::ptr::null_mut(), |c| c as *mut tr_variant);
}
fn dict_set<T: tr_variant__Val>(var: Option<&mut tr_variant>, key: tr_quark, val: T) -> *mut tr_variant {
    TR_ASSERT!(var.as_ref().is_some_and(|v| v.holds_alternative::<tr_variant__Map>()));
    return raw_ptr(dict_mut(var).map(|map| map.insert_or_assign(key, val).0));
}
fn vec_add<T: tr_variant__Val>(var: Option<&mut tr_variant>, val: T) -> *mut tr_variant {
    TR_ASSERT!(var.as_ref().is_some_and(|v| v.holds_alternative::<tr_variant__Vector>()));
    return raw_ptr(list_mut(var).map(|vec| {
        vec.push(tr_variant::new__2(val));
        vec.last_mut().unwrap()
    }));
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
//|     switch (index())
//|     {
//|     case IntIndex:
//|         return *get_if<IntIndex>();
//|
//|     case BoolIndex:
//|         return *get_if<BoolIndex>() ? 1 : 0;
//|
//|     default:
//|         return {};
//|     }
//| }
//|
//| template<>
//| [[nodiscard]] std::optional<bool> tr_variant::value_if() noexcept
//| {
//|     switch (index())
//|     {
//|     case BoolIndex:
//|         return *get_if<BoolIndex>();
//|
//|     case IntIndex:
//|         if (auto const val = *get_if<IntIndex>(); val == 0 || val == 1)
//|         {
//|             return val != 0;
//|         }
//|         break;
//|
//|     case StringIndex:
//|     case StringViewIndex:
//|         if (auto const val = value_if<std::string_view>(); val == "true"sv)
//|         {
//|             return true;
//|         }
//|         else if (val == "false"sv)
//|         {
//|             return false;
//|         }
//|         break;
//|
//|     default:
//|         break;
//|     }
//|
//|     return {};
//| }
//|
//| template<>
//| [[nodiscard]] std::optional<double> tr_variant::value_if() noexcept
//| {
//|     switch (index())
//|     {
//|     case DoubleIndex:
//|         return *get_if<DoubleIndex>();
//|
//|     case IntIndex:
//|         return static_cast<double>(*get_if<IntIndex>());
//|
//|     case StringIndex:
//|     case StringViewIndex:
//|         if (auto const sv = value_if<std::string_view>())
//|         {
//|             return tr_num_parse<double>(*sv);
//|         }
//|         break;
//|
//|     default:
//|         break;
//|     }
//|
//|     return {};
//| }
//|
//| template<>
//| [[nodiscard]] std::optional<std::string_view> tr_variant::value_if() noexcept
//| {
//|     switch (index())
//|     {
//|     case StringIndex:
//|         return *std::get_if<std::string>(&val_);
//|
//|     case StringViewIndex:
//|         return *std::get_if<std::string_view>(&val_);
//|
//|     default:
//|         return {};
//|     }
//| }
//|
//| // ---
//|
//| tr_variant tr_variant::clone() const
//| {
// [deviation: variant.005]
impl tr_variant__ValueIf<'_> for i64 {
    fn value_if(this: &tr_variant) -> Option<i64> {
        return match &this.val_ {
            Val::Int(i) => Some(*i),
            Val::Bool(b) => Some(*b as i64),
            _ => None,
        };
    }
}
impl tr_variant__ValueIf<'_> for bool {
    fn value_if(this: &tr_variant) -> Option<bool> {
        return match &this.val_ {
            Val::Bool(b) => Some(*b),
            Val::Int(i) if *i == 0 || *i == 1 => Some(*i != 0),
            Val::Str(s) if s.as_slice() == sv!("true") => Some(true),
            Val::Str(s) if s.as_slice() == sv!("false") => Some(false),
            Val::StaticStr(s) if *s == sv!("true") => Some(true),
            Val::StaticStr(s) if *s == sv!("false") => Some(false),
            _ => None,
        };
    }
}
impl tr_variant__ValueIf<'_> for f64 {
    fn value_if(this: &tr_variant) -> Option<f64> {
        return match &this.val_ {
            Val::Real(r) => Some(*r),
            Val::Int(i) => Some(*i as f64),
            Val::Str(s) => tr_num_parse__2::<f64>(s, None),
            Val::StaticStr(s) => tr_num_parse__2::<f64>(s, None),
            _ => None,
        };
    }
}
impl<'s> tr_variant__ValueIf<'s> for &'s [u8] {
    fn value_if(this: &'s tr_variant) -> Option<&'s [u8]> {
        return match &this.val_ {
            Val::Str(s) => Some(&s[..]),
            Val::StaticStr(s) => Some(*s),
            _ => None,
        };
    }
}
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
//|     that.visit(
//|         [this](auto const& value)
//|         {
//|             using ValueType = std::decay_t<decltype(value)>;
//|
//|             if constexpr (
//|                 std::is_same_v<ValueType, std::monostate> || std::is_same_v<ValueType, std::nullptr_t> ||
//|                 std::is_same_v<ValueType, bool> || std::is_same_v<ValueType, int64_t> || std::is_same_v<ValueType, double> ||
//|                 std::is_same_v<ValueType, std::string_view> || std::is_same_v<ValueType, std::string>)
//|             {
//|                 *this = value;
//|             }
//|             else if constexpr (std::is_same_v<ValueType, Vector>)
//|             {
//|                 auto& dest = val_.emplace<Vector>();
//|                 dest.resize(std::size(value));
//|                 for (size_t i = 0; i < std::size(value); ++i)
//|                 {
//|                     dest[i].merge(value[i]);
//|                 }
//|             }
//|             else if constexpr (std::is_same_v<ValueType, Map>)
//|             {
//|                 if (index() != MapIndex)
//|                 {
//|                     val_.emplace<Map>();
//|                 }
//|
//|                 if (auto* dest = this->template get_if<MapIndex>(); dest != nullptr)
//|                 {
//|                     dest->reserve(std::size(*dest) + std::size(value));
//|                     for (auto const& [key, child] : value)
//|                     {
//|                         (*dest)[key].merge(child);
//|                     }
//|                 }
//|             }
//|         });
//|
//|     return *this;
//| }
// [no-equivalent: type alias of the deduced alternative type; one method per alternative below]
    pub fn merge(&mut self, that: &tr_variant) -> &mut tr_variant {
        // RW-05: one match over `that` replaces the nine-method visitor lambda; the same result per alternative.
        match &that.val_ {
            Val::Empty(_) => self.val_ = Val::Empty(()),
            Val::Null(n) => self.val_ = Val::Null(*n),
            Val::Bool(b) => self.val_ = Val::Bool(*b),
            Val::Int(i) => self.val_ = Val::Int(*i),
            Val::Real(r) => self.val_ = Val::Real(*r),
            Val::Str(s) => self.val_ = Val::Str(s.clone()),
            // an unmanaged string is copied so `this` owns its copy
            Val::StaticStr(s) => self.val_ = Val::Str(s.to_vec()),
            Val::List(src) => {
                let mut dest: tr_variant__Vector = Vec::new();
                // [deviation: variant.003]
                dest.resize_with(src.len(), tr_variant::new);
                for (d, s) in dest.iter_mut().zip(src.iter()) {
                    d.merge(s);
                }
                self.val_ = Val::List(dest);
            }
            Val::Map(src) => {
                if !matches!(self.val_, Val::Map(_)) {
                    self.val_ = Val::Map(tr_variant__Map::new());
                }
                if let Val::Map(dest) = &mut self.val_ {
                    dest.reserve(dest.size().wrapping_add(src.size()));
                    for (key, child) in src.iter_keys() {
                        dest.operator_index_key(key.clone()).merge(child);
                    }
                }
            }
        }
        return self;
    }
}
//|
//| // ---
//|
//| tr_variant* tr_variantDictFind(tr_variant* const var, tr_quark key)
//| {
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
//|         if (auto iter = map->find(key); iter != std::end(*map))
//|         {
//|             return &iter->second;
//|         }
//|     }
//|
//|     return {};
//| }
pub fn tr_variantDictFind(var: Option<&mut tr_variant>, key: tr_quark) -> Option<&mut tr_variant> {
    return dict_mut(var).and_then(|map| map.get_mut(key));
}
//|
//| tr_variant* tr_variantListChild(tr_variant* const var, size_t pos)
//| {
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
//|         if (pos < std::size(*vec))
//|         {
//|             return &vec->at(pos);
//|         }
//|     }
//|
//|     return {};
//| }
pub fn tr_variantListChild(var: Option<&mut tr_variant>, pos: usize) -> *mut tr_variant {
    return raw_ptr(list_mut(var).and_then(|vec| vec.get_mut(pos)));
}
//|
//| bool tr_variantListRemove(tr_variant* const var, size_t pos)
//| {
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr;
//|         vec != nullptr && pos < std::size(*vec))
//|     {
//|         vec->erase(std::begin(*vec) + pos);
//|         return true;
//|     }
//|
//|     return false;
//| }
pub fn tr_variantListRemove(var: Option<&mut tr_variant>, pos: usize) -> bool {
    return match list_mut(var) {
        Some(vec) if pos < vec.len() => {
            vec.remove(pos);
            true
        }
        _ => false,
    };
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
//|     if (auto sv = std::string_view{}; tr_variantGetStrView(v, &sv))
//|     {
//|         *setme_raw = reinterpret_cast<std::byte const*>(std::data(sv));
//|         *setme_len = std::size(sv);
//|         return true;
//|     }
//|
//|     return false;
//| }
pub fn tr_variantGetRaw(v: Option<&tr_variant>, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
    return match v.and_then(|v| v.value_if__2::<&[u8]>()) {
        Some(sv) => {
            *setme_raw = sv.as_ptr();
            *setme_len = sv.len();
            true
        }
        None => false,
    };
}
//|
//| bool tr_variantGetRaw(tr_variant const* v, uint8_t const** setme_raw, size_t* setme_len)
//| {
//|     if (auto sv = std::string_view{}; tr_variantGetStrView(v, &sv))
//|     {
//|         *setme_raw = reinterpret_cast<uint8_t const*>(std::data(sv));
//|         *setme_len = std::size(sv);
//|         return true;
//|     }
//|
//|     return false;
//| }
pub fn tr_variantGetRaw__2(v: Option<&tr_variant>, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
    return tr_variantGetRaw(v, setme_raw, setme_len);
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
//|     auto const* const child = tr_variantDictFind(var, key);
//|     return tr_variantGetInt(child, setme);
//| }
pub fn tr_variantDictFindInt(var: Option<&mut tr_variant>, key: tr_quark, setme: Option<&mut i64>) -> bool {
    return store(var.and_then(|var| tr_variantDictGet(&*var, key)), setme);
}
/// RW-05: the `Option` form of every `tr_variantDictFind<Type>`: the child under `key`, read as `T` (`None` when absent or of another type).
pub fn tr_variantDictGet<'s, T: tr_variant__ValueIf<'s>>(var: &'s tr_variant, key: tr_quark) -> Option<T> {
    return var.as_map().and_then(|map| map.get(key)).and_then(|child| child.value_if__2::<T>());
}
//|
//| bool tr_variantDictFindBool(tr_variant* const var, tr_quark key, bool* setme)
//| {
//|     auto const* const child = tr_variantDictFind(var, key);
//|     return tr_variantGetBool(child, setme);
//| }
pub fn tr_variantDictFindBool(var: Option<&mut tr_variant>, key: tr_quark, setme: Option<&mut bool>) -> bool {
    return store(var.and_then(|var| tr_variantDictGet(&*var, key)), setme);
}
//|
//| bool tr_variantDictFindReal(tr_variant* const var, tr_quark key, double* setme)
//| {
//|     auto const* const child = tr_variantDictFind(var, key);
//|     return tr_variantGetReal(child, setme);
//| }
pub fn tr_variantDictFindReal(var: Option<&mut tr_variant>, key: tr_quark, setme: Option<&mut f64>) -> bool {
    return store(var.and_then(|var| tr_variantDictGet(&*var, key)), setme);
}
//|
//| bool tr_variantDictFindStrView(tr_variant* const var, tr_quark key, std::string_view* setme)
//| {
//|     auto const* const child = tr_variantDictFind(var, key);
//|     return tr_variantGetStrView(child, setme);
//| }
pub fn tr_variantDictFindStrView<'s>(var: Option<&'s mut tr_variant>, key: tr_quark, setme: Option<&mut &'s [u8]>) -> bool {
    return store(var.and_then(|var| tr_variantDictGet(&*var, key)), setme);
}
//|
//| bool tr_variantDictFindList(tr_variant* const var, tr_quark key, tr_variant** setme)
//| {
//|     if (auto* const res = tr_variantDictFind(var, key); res != nullptr && res->holds_alternative<tr_variant::Vector>())
//|     {
//|         *setme = res;
//|         return true;
//|     }
//|
//|     return false;
//| }
pub fn tr_variantDictFindList(var: Option<&mut tr_variant>, key: tr_quark, setme: &mut *mut tr_variant) -> bool {
    return find_container::<tr_variant__Vector>(var, key, setme);
}
fn find_container<T: tr_variant__HoldsAlternative>(var: Option<&mut tr_variant>, key: tr_quark, setme: &mut *mut tr_variant) -> bool {
    return match tr_variantDictFind(var, key).filter(|r| r.holds_alternative::<T>()) {
        Some(res) => {
            *setme = res as *mut tr_variant;
            true
        }
        None => false,
    };
}
//|
//| bool tr_variantDictFindDict(tr_variant* const var, tr_quark key, tr_variant** setme)
//| {
//|     if (auto* const res = tr_variantDictFind(var, key); res != nullptr && res->holds_alternative<tr_variant::Map>())
//|     {
//|         *setme = res;
//|         return true;
//|     }
//|
//|     return false;
//| }
pub fn tr_variantDictFindDict(var: Option<&mut tr_variant>, key: tr_quark, setme: &mut *mut tr_variant) -> bool {
    return find_container::<tr_variant__Map>(var, key, setme);
}
//|
//| bool tr_variantDictFindRaw(tr_variant* const var, tr_quark key, uint8_t const** setme_raw, size_t* setme_len)
//| {
//|     auto const* const child = tr_variantDictFind(var, key);
//|     return tr_variantGetRaw(child, setme_raw, setme_len);
//| }
pub fn tr_variantDictFindRaw(var: Option<&mut tr_variant>, key: tr_quark, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
    return tr_variantGetRaw(tr_variantDictFind(var, key).map(|child| &*child), setme_raw, setme_len);
}
//|
//| bool tr_variantDictFindRaw(tr_variant* const var, tr_quark key, std::byte const** setme_raw, size_t* setme_len)
//| {
//|     auto const* const child = tr_variantDictFind(var, key);
//|     return tr_variantGetRaw(child, setme_raw, setme_len);
//| }
pub fn tr_variantDictFindRaw__2(var: Option<&mut tr_variant>, key: tr_quark, setme_raw: &mut *const u8, setme_len: &mut usize) -> bool {
    return tr_variantDictFindRaw(var, key, setme_raw, setme_len);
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
//|     TR_ASSERT(var != nullptr);
//|     TR_ASSERT(var->holds_alternative<tr_variant::Vector>());
//|
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
//|         vec->reserve(std::size(*vec) + n_reserve);
//|     }
//| }
pub fn tr_variantListReserve(var: Option<&mut tr_variant>, n_reserve: usize) {
    TR_ASSERT!(var.as_ref().is_some_and(|v| v.holds_alternative::<tr_variant__Vector>()));
    if let Some(vec) = list_mut(var) {
        // total capacity len + n is n slots past len() (Map::reserve)
        vec.reserve(n_reserve);
    }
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
//|     TR_ASSERT(var != nullptr);
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
//|         map->reserve(std::size(*map) + n_reserve);
//|     }
//| }
pub fn tr_variantDictReserve(var: Option<&mut tr_variant>, n_reserve: usize) {
    TR_ASSERT!(var.as_ref().is_some_and(|v| v.holds_alternative::<tr_variant__Map>()));
    if let Some(map) = dict_mut(var) {
        map.reserve(map.size().wrapping_add(n_reserve));
    }
}
//|
//| tr_variant* tr_variantListAdd(tr_variant* const var)
//| {
//|     TR_ASSERT(var != nullptr);
//|     TR_ASSERT(var->holds_alternative<tr_variant::Vector>());
//|
//|     if (auto* const vec = var != nullptr ? var->get_if<tr_variant::VectorIndex>() : nullptr; vec != nullptr)
//|     {
//|         return &vec->emplace_back();
//|     }
//|
//|     return nullptr;
//| }
pub fn tr_variantListAdd(var: Option<&mut tr_variant>) -> *mut tr_variant {
    return vec_add(var, tr_variant::new());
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
pub fn tr_variantDictAddKey(var: Option<&mut tr_variant>, key: tr_variant__MapKey) -> *mut tr_variant {
    return raw_ptr(dict_mut(var).map(|map| map.operator_index_key(key)));
}
//| tr_variant* tr_variantDictAdd(tr_variant* const var, tr_quark key)
//| {
//|     TR_ASSERT(var != nullptr);
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
//|         return &(*map)[key];
//|     }
//|
//|     return {};
//| }
pub fn tr_variantDictAdd(var: Option<&mut tr_variant>, key: tr_quark) -> *mut tr_variant {
    TR_ASSERT!(var.as_ref().is_some_and(|v| v.holds_alternative::<tr_variant__Map>()));
    return raw_ptr(dict_mut(var).map(|map| map.operator_index(&key)));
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
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr; map != nullptr)
//|     {
//|         return map->erase(key) != 0U;
//|     }
//|
//|     return false;
//| }
pub fn tr_variantDictRemove(var: Option<&mut tr_variant>, key: tr_quark) -> bool {
    return dict_mut(var).is_some_and(|map| map.erase(key) != 0);
}
//|
//| // ---
//|
//| bool tr_variantDictChild(tr_variant* const var, size_t pos, tr_quark* key, tr_variant** setme_value)
//| {
//|     TR_ASSERT(var != nullptr);
//|     TR_ASSERT(var->holds_alternative<tr_variant::Map>());
//|
//|     if (auto* const map = var != nullptr ? var->get_if<tr_variant::MapIndex>() : nullptr;
//|         map != nullptr && pos < std::size(*map))
//|     {
//|         auto iter = std::begin(*map);
//|         std::advance(iter, pos);
//|         *key = iter->first;
//|         *setme_value = &iter->second;
//|         return true;
//|     }
//|
//|     return false;
//| }
pub fn tr_variantDictChild(var: Option<&mut tr_variant>, pos: usize, key: &mut tr_quark, setme_value: &mut *mut tr_variant) -> bool {
    TR_ASSERT!(var.as_ref().is_some_and(|v| v.holds_alternative::<tr_variant__Map>()));
    return match dict_mut(var) {
        Some(map) if pos < map.size() => {
            let entry = map.entry_at_mut(pos);
            *key = *entry.0.quark();
            *setme_value = &mut entry.1 as *mut tr_variant;
            true
        }
        _ => false,
    };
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
                    ("path", &B(filename)),
                    ("error", &B(self.error_.message())),
                    ("error_code", &self.error_.code()),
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
