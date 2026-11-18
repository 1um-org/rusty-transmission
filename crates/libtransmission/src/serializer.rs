use crate::*;
//@ upstream: libtransmission/serializer.h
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
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <typeinfo>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/core.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//|
//| namespace libtransmission::serializer
//| {
// [no-equivalent: namespace flattened]
//|
//| // These type traits are used for serialize() and deserialize() to sniff
//| // out containers that support `push_back()`, `insert()`, `reserve()`, etc.
//| // Example uses: (de)serializing std::vector<T>, QStringList, small::set<T>
//| namespace detail
//| {
pub mod detail {
use super::*;
pub use super::detail__2::*;
//|
//| // NOLINTBEGIN(readability-identifier-naming)
//| // use std-style naming for these traits
//|
//| template<typename T>
//| using remove_cvref_t = std::remove_cv_t<std::remove_reference_t<T>>;
pub type remove_cvref_t<T> = T;
//|
//| // Type trait: is C a container with push_back (but not a string)?
//| template<typename C, typename = void>
//| inline constexpr bool is_push_back_range_v = false;
// [gap: variable template with partial specializations; written as a trait whose default is the primary template and one impl per instantiation used]
pub trait is_push_back_range_v {
    fn value() -> bool { false }
}
//|
//| template<typename C>
//| inline constexpr bool is_push_back_range_v<
//|     C,
//|     std::void_t<
//|         typename C::value_type,
//|         decltype(std::begin(std::declval<C const&>())),
//|         decltype(std::end(std::declval<C const&>())),
//|         decltype(std::declval<C&>().push_back(
//|             std::declval<typename C::value_type const&>()))>> = !std::is_same_v<C, std::basic_string<typename C::value_type>>;
impl<C: 'static> is_push_back_range_v for Vec<C> {
    fn value() -> bool { std::any::TypeId::of::<Vec<C>>() != std::any::TypeId::of::<Vec<u8>>() }
}
impl<C> is_push_back_range_v for std::collections::VecDeque<C> {
    fn value() -> bool { true }
}
impl<C> is_push_back_range_v for std::collections::LinkedList<C> {
    fn value() -> bool { true }
}
//|
//| // Type trait: is C a container with insert (like std::set)?
//| template<typename C, typename = void>
//| inline constexpr bool is_insert_range_v = false;
// [gap: variable template with partial specializations; written as a trait whose default is the primary template and one impl per instantiation used]
pub trait is_insert_range_v {
    fn value() -> bool { false }
}
//|
//| template<typename C>
//| inline constexpr bool is_insert_range_v<
//|     C,
//|     std::void_t<
//|         typename C::value_type,
//|         decltype(std::begin(std::declval<C const&>())),
//|         decltype(std::end(std::declval<C const&>())),
//|         decltype(std::declval<C&>().insert(std::declval<typename C::value_type const&>()))>> = true;
impl<C> is_insert_range_v for std::collections::BTreeSet<C> {
    fn value() -> bool { true }
}
//|
//| // Type trait: is C a std::array?
//| template<typename C>
//| inline constexpr bool is_std_array_v = false;
// [gap: variable template with partial specializations; written as a trait whose default is the primary template and one impl per instantiation used]
pub trait is_std_array_v {
    fn value() -> bool { false }
}
//|
//| template<typename T, std::size_t N>
//| inline constexpr bool is_std_array_v<std::array<T, N>> = true;
impl<T, const N: usize> is_std_array_v for [T; N] {
    fn value() -> bool { true }
}
//|
//| template<typename C>
//| inline constexpr bool is_optional_v = false;
// [gap: variable template with partial specializations; written as a trait whose default is the primary template and one impl per instantiation used]
pub trait is_optional_v {
    fn value() -> bool { false }
}
//|
//| template<typename T>
//| inline constexpr bool is_optional_v<std::optional<T>> = true;
impl<T> is_optional_v for Option<T> {
    fn value() -> bool { true }
}
// [gap: C++ expresses the range operations (std::size, range-for, push_back, insert, reserve, operator[]) by duck typing; these glue traits carry them for the container types used (Vec, VecDeque, BTreeSet, arrays)]
pub trait Range {
    type value_type: Default + Converters__Dispatch;
    fn size(&self) -> usize;
    fn elems(&self) -> Box<dyn Iterator<Item = &Self::value_type> + '_>;
}
pub trait PushBackRange: Range + Default {
    fn push_back(&mut self, value: Self::value_type);
}
pub trait InsertRange: Range + Default {
    fn insert(&mut self, value: Self::value_type);
}
pub trait ArrayRange: Range + Default {
    fn operator_index(&mut self, i: usize) -> &mut Self::value_type;
}
pub trait Reservable {
    fn reserve(&mut self, n: usize);
}
impl<T: Default + Converters__Dispatch> Range for Vec<T> {
    type value_type = T;
    fn size(&self) -> usize { self.len() }
    fn elems(&self) -> Box<dyn Iterator<Item = &T> + '_> { Box::new(self.iter()) }
}
impl<T: Default + Converters__Dispatch> PushBackRange for Vec<T> {
    fn push_back(&mut self, value: T) { self.push(value); }
}
impl<T> Reservable for Vec<T> {
    fn reserve(&mut self, n: usize) { Vec::reserve(self, n); }
}
impl<T: Default + Converters__Dispatch> Range for std::collections::VecDeque<T> {
    type value_type = T;
    fn size(&self) -> usize { self.len() }
    fn elems(&self) -> Box<dyn Iterator<Item = &T> + '_> { Box::new(self.iter()) }
}
impl<T: Default + Converters__Dispatch> PushBackRange for std::collections::VecDeque<T> {
    fn push_back(&mut self, value: T) { std::collections::VecDeque::push_back(self, value); }
}
impl<T> Reservable for std::collections::VecDeque<T> {
    fn reserve(&mut self, n: usize) { std::collections::VecDeque::reserve(self, n); }
}
impl<T: Default + Converters__Dispatch> Range for std::collections::LinkedList<T> {
    type value_type = T;
    fn size(&self) -> usize { self.len() }
    fn elems(&self) -> Box<dyn Iterator<Item = &T> + '_> { Box::new(self.iter()) }
}
impl<T: Default + Converters__Dispatch> PushBackRange for std::collections::LinkedList<T> {
    fn push_back(&mut self, value: T) { std::collections::LinkedList::push_back(self, value); }
}
// std::list has no reserve (C++ reserve_if_possible is a no-op for it); LinkedList has none either
impl<T> Reservable for std::collections::LinkedList<T> {
    fn reserve(&mut self, _n: usize) {}
}
impl<T: Default + Converters__Dispatch + Ord> Range for std::collections::BTreeSet<T> {
    type value_type = T;
    fn size(&self) -> usize { self.len() }
    fn elems(&self) -> Box<dyn Iterator<Item = &T> + '_> { Box::new(self.iter()) }
}
impl<T: Default + Converters__Dispatch + Ord> InsertRange for std::collections::BTreeSet<T> {
    fn insert(&mut self, value: T) { std::collections::BTreeSet::insert(self, value); }
}
impl<T: Default + Converters__Dispatch, const N: usize> Range for [T; N] {
    type value_type = T;
    fn size(&self) -> usize { N }
    fn elems(&self) -> Box<dyn Iterator<Item = &T> + '_> { Box::new(self.iter()) }
}
impl<T: Default + Converters__Dispatch, const N: usize> ArrayRange for [T; N] where [T; N]: Default {
    fn operator_index(&mut self, i: usize) -> &mut T { &mut self[i] }
}
//|
//| template<typename C>
//| tr_variant from_push_back_range(C const& src);
// [no-equivalent: forward declaration]
//|
//| template<typename C>
//| bool to_push_back_range(tr_variant const& src, C* ptgt);
// [no-equivalent: forward declaration]
//|
//| template<typename C>
//| tr_variant from_insert_range(C const& src);
// [no-equivalent: forward declaration]
//|
//| template<typename C>
//| bool to_insert_range(tr_variant const& src, C* ptgt);
// [no-equivalent: forward declaration]
//|
//| template<typename C>
//| tr_variant from_array(C const& src);
// [no-equivalent: forward declaration]
//|
//| template<typename C>
//| bool to_array(tr_variant const& src, C* ptgt);
// [no-equivalent: forward declaration]
//|
//| template<typename T>
//| tr_variant from_optional(std::optional<T> const& src);
// [no-equivalent: forward declaration]
//|
//| template<typename T>
//| bool to_optional(tr_variant const& src, std::optional<T>* ptgt);
// [no-equivalent: forward declaration]
//|
//| // Call reserve() if available, otherwise no-op
//| template<typename C>
//| auto reserve_if_possible(C& c, std::size_t n) -> decltype(c.reserve(n), void())
//| {
// [gap: ambiguous overload reserve_if_possible; the SFINAE choice depends on C, and every container type used has reserve(), so overload 1 is chosen]
pub fn reserve_if_possible<C: Reservable>(c: &mut C, n: usize) {
//|     c.reserve(n);
c.reserve(n);
//| }
}
//| template<typename C>
//| void reserve_if_possible(C& /*c*/, ...) // NOLINT(cert-dcl50-cpp)
//| {
pub fn reserve_if_possible__2<C>(c: &mut C, _: usize) {
//| }
}
//|
//| // NOLINTEND(readability-identifier-naming)
//| } // namespace detail
}
//|
//| /**
//|  * Registry for `tr_variant` <-> `T` converters.
//|  * Used by the `serializable` helpers to load/save fields in a class.
//|  */
//| class Converters
//| {
//| public:
// [no-equivalent: access specifier]
//|     template<typename T>
//|     using Deserialize = bool (*)(tr_variant const& src, T* ptgt);
pub type Converters__Deserialize<T> = Option<fn(&tr_variant, &mut T) -> bool>;
//|
//|     template<typename T>
//|     using Serialize = tr_variant (*)(T const& src);
pub type Converters__Serialize<T> = Option<fn(&T) -> tr_variant>;
//|
//|     template<typename T>
//|     static tr_variant serialize(T const& src)
//|     {
impl Converters {
    pub fn serialize<T: Converters__Dispatch>(src: &T) -> tr_variant {
//|         if (converter_storage<T>.serialize != nullptr)
//|         {
if Converters__converter_storage::<T>().serialize.is_some() {
//|             return converter_storage<T>.serialize(src);
return (Converters__converter_storage::<T>().serialize.unwrap())(src);
//|         }
}
//|
//|         if constexpr (detail::is_push_back_range_v<T>)
//|         {
//|             return detail::from_push_back_range(src);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
// [gap: if constexpr on type; the chain of branches is the trait Converters__Dispatch (defined after struct Converters), the instantiation set is open]
return T::serialize_chain(src);
//|         }
//|         else if constexpr (detail::is_insert_range_v<T>)
//|         {
//|             return detail::from_insert_range(src);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
//|         }
//|         else if constexpr (detail::is_std_array_v<T>)
//|         {
//|             return detail::from_array(src);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
//|         }
//|         else if constexpr (detail::is_optional_v<T>)
//|         {
//|             return detail::from_optional(src);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
//|         }
//|         else
//|         {
//|             fmt::print(stderr, "ERROR: No serializer registered for type '{}'\n", typeid(T).name());
// [no-equivalent: if constexpr branch; the error branch is the default method of Converters__Dispatch]
//|             return {};
// [no-equivalent: if constexpr branch; the error branch is the default method of Converters__Dispatch]
//|         }
//|     }
}
}
//|
//|     template<typename T>
//|     static bool deserialize(tr_variant const& src, T* const ptgt)
//|     {
impl Converters {
    pub fn deserialize<T: Converters__Dispatch>(src: &tr_variant, ptgt: &mut T) -> bool {
//|         if (converter_storage<T>.deserialize != nullptr)
//|         {
if Converters__converter_storage::<T>().deserialize.is_some() {
//|             return converter_storage<T>.deserialize(src, ptgt);
return (Converters__converter_storage::<T>().deserialize.unwrap())(src, ptgt);
//|         }
}
//|
//|         if constexpr (detail::is_push_back_range_v<T>)
//|         {
//|             return detail::to_push_back_range(src, ptgt);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
return T::deserialize_chain(src, ptgt);
//|         }
//|         else if constexpr (detail::is_insert_range_v<T>)
//|         {
//|             return detail::to_insert_range(src, ptgt);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
//|         }
//|         else if constexpr (detail::is_std_array_v<T>)
//|         {
//|             return detail::to_array(src, ptgt);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
//|         }
//|         else if constexpr (detail::is_optional_v<T>)
//|         {
//|             return detail::to_optional(src, ptgt);
// [no-equivalent: if constexpr branch; implemented by the Converters__Dispatch impl for the matching container type]
//|         }
//|         else
//|         {
//|             fmt::print(stderr, "ERROR: No deserializer registered for type '{}'\n", typeid(T).name());
// [no-equivalent: if constexpr branch; the error branch is the default method of Converters__Dispatch]
//|             return false;
// [no-equivalent: if constexpr branch; the error branch is the default method of Converters__Dispatch]
//|         }
//|     }
}
}
//|
//|     // register a new tr_variant<->T converter.
//|     template<typename T>
//|     static void add(Deserialize<T> deserialize, Serialize<T> serialize)
//|     {
impl Converters {
    pub fn add<T: 'static>(deserialize: Converters__Deserialize<T>, serialize: Converters__Serialize<T>) {
//|         converter_storage<T> = { deserialize, serialize };
Converters__converter_storage_with::<T, _>(|s| *s = Converters__ConverterStorage { deserialize, serialize });
//|     }
}
}
//|
//|     static void ensure_default_converters();
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     template<typename T>
//|     struct ConverterStorage
//|     {
//|         Deserialize<T> deserialize = nullptr;
// [no-equivalent: field; see struct Converters__ConverterStorage below]
//|         Serialize<T> serialize = nullptr;
// [no-equivalent: field; see struct Converters__ConverterStorage below]
//|     };
#[repr(C)]
struct Converters__ConverterStorage<T> {
    deserialize: Converters__Deserialize<T>,
    serialize: Converters__Serialize<T>,
}
// [gap: a derived Clone/Copy would require T: Clone/Copy; the fields are function pointers, so both are written by hand]
impl<T> Clone for Converters__ConverterStorage<T> {
    fn clone(&self) -> Self { *self }
}
impl<T> Copy for Converters__ConverterStorage<T> {}
//|
//|     template<typename T>
//|     static inline ConverterStorage<T> converter_storage;
// [gap: static data member template; Rust statics cannot be generic, so a shim::TypeMap (one lazily created value per type, R4.6) holds every instantiation of converter_storage<T>]
// [deviation: serializer.014] the storage is read and written under the map's lock (SER-B9): a read copies the two
// function pointers out, so a converter runs with the lock released; `Converters::add` writes through the lock.
static Converters__converter_storage_map: TypeMap<Box<dyn std::any::Any + Send>> = TypeMap::new();
fn Converters__converter_storage_with<T: 'static, R>(f: impl FnOnce(&mut Converters__ConverterStorage<T>) -> R) -> R {
    Converters__converter_storage_map.with::<T, R>(
        || Box::new(Converters__ConverterStorage::<T> { deserialize: None, serialize: None }),
        |slot| f(slot.downcast_mut::<Converters__ConverterStorage<T>>().unwrap()),
    )
}
fn Converters__converter_storage<T: 'static>() -> Converters__ConverterStorage<T> {
    return Converters__converter_storage_with::<T, _>(|s| *s);
}
//| };
pub struct Converters;
// [gap: if constexpr on type in serialize()/deserialize(); the branch chain is this trait, with one impl per container family and the error branch as the default methods; leaf types opt in with an empty impl (the open instantiation set)]
pub trait Converters__Dispatch: Sized + 'static {
    fn serialize_chain(src: &Self) -> tr_variant {
        // [deviation: serializer.002]
        beprint!("ERROR: No serializer registered for type '{}'\n", std::any::type_name::<Self>());
        return tr_variant::new();
    }
    fn deserialize_chain(src: &tr_variant, ptgt: &mut Self) -> bool {
        // [deviation: serializer.003]
        beprint!("ERROR: No deserializer registered for type '{}'\n", std::any::type_name::<Self>());
        return false;
    }
}
impl<T: Converters__Dispatch + Default> Converters__Dispatch for Vec<T> {
    // is_push_back_range_v is false for std::basic_string (Vec<u8> here): that type falls to the error branch
    fn serialize_chain(src: &Self) -> tr_variant {
        if <Vec<T> as detail::is_push_back_range_v>::value() { return detail::from_push_back_range(src); }
        // [deviation: serializer.002]
        beprint!("ERROR: No serializer registered for type '{}'\n", std::any::type_name::<Self>());
        return tr_variant::new();
    }
    fn deserialize_chain(src: &tr_variant, ptgt: &mut Self) -> bool {
        if <Vec<T> as detail::is_push_back_range_v>::value() { return detail::to_push_back_range(src, ptgt); }
        // [deviation: serializer.003]
        beprint!("ERROR: No deserializer registered for type '{}'\n", std::any::type_name::<Self>());
        return false;
    }
}
impl<T: Converters__Dispatch + Default> Converters__Dispatch for std::collections::VecDeque<T> {
    fn serialize_chain(src: &Self) -> tr_variant { return detail::from_push_back_range(src); }
    fn deserialize_chain(src: &tr_variant, ptgt: &mut Self) -> bool { return detail::to_push_back_range(src, ptgt); }
}
impl<T: Converters__Dispatch + Default> Converters__Dispatch for std::collections::LinkedList<T> {
    fn serialize_chain(src: &Self) -> tr_variant { return detail::from_push_back_range(src); }
    fn deserialize_chain(src: &tr_variant, ptgt: &mut Self) -> bool { return detail::to_push_back_range(src, ptgt); }
}
impl<T: Converters__Dispatch + Default + Ord> Converters__Dispatch for std::collections::BTreeSet<T> {
    fn serialize_chain(src: &Self) -> tr_variant { return detail::from_insert_range(src); }
    fn deserialize_chain(src: &tr_variant, ptgt: &mut Self) -> bool { return detail::to_insert_range(src, ptgt); }
}
impl<T: Converters__Dispatch + Default, const N: usize> Converters__Dispatch for [T; N] where [T; N]: Default {
    fn serialize_chain(src: &Self) -> tr_variant { return detail::from_array(src); }
    fn deserialize_chain(src: &tr_variant, ptgt: &mut Self) -> bool { return detail::to_array(src, ptgt); }
}
impl<T: Converters__Dispatch + Default> Converters__Dispatch for Option<T> {
    fn serialize_chain(src: &Self) -> tr_variant { return detail::from_optional(src); }
    fn deserialize_chain(src: &tr_variant, ptgt: &mut Self) -> bool { return detail::to_optional(src, ptgt); }
}
//|
//| template<typename T>
//| [[nodiscard]] std::optional<T> to_value(tr_variant const& var)
//| {
pub fn to_value<T: Default + Converters__Dispatch>(var: &tr_variant) -> Option<T> {
//|     if (auto ret = T{}; Converters::deserialize<T>(var, &ret))
//|     {
{
    let mut ret: T = Default::default();
    if Converters::deserialize::<T>(var, &mut ret) {
//|         return ret;
return Some(ret);
//|     }
}
}
//|
//|     return {};
return None;
//| }
}
//|
//| template<typename T>
//| [[nodiscard]] tr_variant to_variant(T const& val)
//| {
pub fn to_variant<T: Converters__Dispatch>(val: &T) -> tr_variant {
//|     return Converters::serialize<T>(val);
return Converters::serialize::<T>(val);
//| }
}
//|
//| // ---
//|
//| /**
//|  * Helpers for converting structured types to/from a `tr_variant`.
//|  *
//|  * Types opt in by declaring a `fields` tuple, typically:
//|  * `static constexpr auto fields = std::tuple{ Field<&T::member>{key}, ... }`.
//|  */
//|
//| /**
//|  * Describes a single serializable field in a struct.
//|  *
//|  * @tparam MemberPtr Pointer-to-member, e.g. `&MyStruct::my_field`
//|  * @tparam Key       Key type used for lookup in the variant map (default: tr_quark)
//|  *
//|  * Example:
//|  *   Field<&Settings::port>{ TR_KEY_peer_port }
//|  */
//| template<auto MemberPtr, typename Key = tr_quark>
//| struct Field;
// [no-equivalent: forward declaration]
// [gap: pointer-to-member template parameter (T Owner::* MemberPtr); a marker type implementing Field__MemberPtr stands for &Owner::member]
pub trait Field__MemberPtr {
    type Owner: 'static;
    type T: Converters__Dispatch;
    fn member(owner: &Self::Owner) -> &Self::T;
    fn member_mut(owner: &mut Self::Owner) -> &mut Self::T;
}
//|
//| template<typename Owner, typename T, T Owner::* MemberPtr, typename Key>
//| struct Field<MemberPtr, Key>
//| {
//|     Key const key;
// [no-equivalent: field; see struct Field below]
//|
//|     explicit constexpr Field(Key key_in) noexcept
//|         : key{ std::move(key_in) }
//|     {
impl<MemberPtr: Field__MemberPtr, Key> Field<MemberPtr, Key> {
    pub fn new(key_in: Key) -> Self {
        let mut this = Self { key: key_in, _phantom: std::marker::PhantomData };
//|     }
        this
    }
}
//|
//|     template<typename Derived>
//|     void load(Derived* derived, tr_variant::Map const& map) const
//|     {
impl<MemberPtr: Field__MemberPtr, Key: Clone + Into<tr_quark>> Field<MemberPtr, Key> {
    pub fn load(&self, owner: &mut MemberPtr::Owner, map: &tr_variant__Map) {
//|         static_assert(std::is_base_of_v<Owner, Derived>);
// [no-equivalent: static_assert]
//|         if (auto const iter = map.find(key); iter != std::end(map))
//|         {
{
    let iter = map.find__2(self.key.clone().into());
    if iter != map.end__2() {
//|             (void)Converters::deserialize(iter->second, &(static_cast<Owner*>(derived)->*MemberPtr));
// [gap: tr_variant::Map iterator; Map::find() is taken to return a position into the private vec_ (R4.15), so iter->second is vec_[iter].1]
// [deviation: serializer.020] the owner is typed (`&mut MemberPtr::Owner`), so the dropped static_assert(is_base_of) is a compile-time type check and the pointer cast is gone (BUG-33, SER-B8)
let _ = Converters::deserialize(&map.vec_[iter].1, MemberPtr::member_mut(owner));
//|         }
}
}
//|     }
    }
}
//|
//|     template<typename Derived>
//|     void save(Derived const* derived, tr_variant::Map& map) const
//|     {
impl<MemberPtr: Field__MemberPtr, Key: Clone + Into<tr_quark>> Field<MemberPtr, Key> {
    pub fn save(&self, owner: &MemberPtr::Owner, map: &mut tr_variant__Map) {
//|         static_assert(std::is_base_of_v<Owner, Derived>);
// [no-equivalent: static_assert]
//|         map.try_emplace(key, Converters::serialize(static_cast<Owner const*>(derived)->*MemberPtr));
map.try_emplace(self.key.clone().into(), Converters::serialize(MemberPtr::member(owner)));
//|     }
    }
}
//| };
/// A field can only be loaded into, or saved from, the owner type its marker names (BUG-33, SER-B8). A different
/// type is rejected at compile time:
///
/// ```compile_fail
/// use libtransmission::quark::tr_quark;
/// use libtransmission::serializer::{Field, Field__MemberPtr};
/// use libtransmission::variant::tr_variant__Map;
/// struct A { x: i64 }
/// struct AX;
/// impl Field__MemberPtr for AX {
///     type Owner = A;
///     type T = i64;
///     fn member(o: &A) -> &i64 { &o.x }
///     fn member_mut(o: &mut A) -> &mut i64 { &mut o.x }
/// }
/// fn f(map: &tr_variant__Map) {
///     let mut wrong: u8 = 0;
///     let field: Field<AX> = Field::new(7 as tr_quark);
///     field.load(&mut wrong, map);
/// }
/// ```
///
/// The same call with the right owner compiles:
///
/// ```
/// use libtransmission::quark::tr_quark;
/// use libtransmission::serializer::{Field, Field__MemberPtr};
/// use libtransmission::variant::tr_variant__Map;
/// struct A { x: i64 }
/// struct AX;
/// impl Field__MemberPtr for AX {
///     type Owner = A;
///     type T = i64;
///     fn member(o: &A) -> &i64 { &o.x }
///     fn member_mut(o: &mut A) -> &mut i64 { &mut o.x }
/// }
/// fn f(map: &tr_variant__Map) {
///     let mut right = A { x: 0 };
///     let field: Field<AX> = Field::new(7 as tr_quark);
///     field.load(&mut right, map);
/// }
/// ```
#[repr(C)]
#[derive(Clone)]
pub struct Field<MemberPtr, Key = tr_quark> {
    pub key: Key,
    pub _phantom: std::marker::PhantomData<MemberPtr>,
}
// [gap: std::apply over a tuple of Field<>; the tuple is described by this trait, implemented for tuples of up to 16 fields]
pub trait Field__Item<T> {
    fn load(&self, tgt: &mut T, map: &tr_variant__Map);
    fn save(&self, src: &T, map: &mut tr_variant__Map);
}
impl<MemberPtr: Field__MemberPtr, Key: Clone + Into<tr_quark>> Field__Item<MemberPtr::Owner> for Field<MemberPtr, Key> {
    fn load(&self, tgt: &mut MemberPtr::Owner, map: &tr_variant__Map) { Field::<MemberPtr, Key>::load(self, tgt, map) }
    fn save(&self, src: &MemberPtr::Owner, map: &mut tr_variant__Map) { Field::<MemberPtr, Key>::save(self, src, map) }
}
pub trait FieldsTuple<T> {
    const SIZE: usize;
    fn apply_load(&self, tgt: &mut T, map: &tr_variant__Map);
    fn apply_save(&self, src: &T, map: &mut tr_variant__Map);
}
macro_rules! FieldsTuple__impl {
    ($($F:ident $i:tt),*) => {
        impl<T, $($F: Field__Item<T>),*> FieldsTuple<T> for ($($F,)*) {
            const SIZE: usize = <[&str]>::len(&[$(stringify!($F)),*]);
            fn apply_load(&self, tgt: &mut T, map: &tr_variant__Map) { $( self.$i.load(tgt, map); )* }
            fn apply_save(&self, src: &T, map: &mut tr_variant__Map) { $( self.$i.save(src, map); )* }
        }
    };
}
FieldsTuple__impl!();
FieldsTuple__impl!(F0 0);
FieldsTuple__impl!(F0 0, F1 1);
FieldsTuple__impl!(F0 0, F1 1, F2 2);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15);
// [deviation: serializer.012]
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56, F57 57);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56, F57 57, F58 58);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56, F57 57, F58 58, F59 59);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56, F57 57, F58 58, F59 59, F60 60);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56, F57 57, F58 58, F59 59, F60 60, F61 61);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56, F57 57, F58 58, F59 59, F60 60, F61 61, F62 62);
FieldsTuple__impl!(F0 0, F1 1, F2 2, F3 3, F4 4, F5 5, F6 6, F7 7, F8 8, F9 9, F10 10, F11 11, F12 12, F13 13, F14 14, F15 15, F16 16, F17 17, F18 18, F19 19, F20 20, F21 21, F22 22, F23 23, F24 24, F25 25, F26 26, F27 27, F28 28, F29 29, F30 30, F31 31, F32 32, F33 33, F34 34, F35 35, F36 36, F37 37, F38 38, F39 39, F40 40, F41 41, F42 42, F43 43, F44 44, F45 45, F46 46, F47 47, F48 48, F49 49, F50 50, F51 51, F52 52, F53 53, F54 54, F55 55, F56 56, F57 57, F58 58, F59 59, F60 60, F61 61, F62 62, F63 63);
//|
//| /**
//|  * Load fields from a variant map into a target object.
//|  * Missing keys are silently ignored (fields retain their existing values).
//|  * If `src` is not a map, this is a no-op.
//|  *
//|  * @param tgt    The object to populate
//|  * @param fields A tuple of Field<> descriptors
//|  * @param src    The source variant (expected to be a Map)
//|  */
//| template<typename T, typename Fields>
//| void load(T& tgt, Fields const& fields, tr_variant const& src)
//| {
pub fn load<T, Fields: FieldsTuple<T>>(tgt: &mut T, fields: &Fields, src: &tr_variant) {
//|     if (auto const* map = src.get_if<tr_variant::Map>())
//|     {
{ let map = src.get_if__2::<tr_variant__Map>(); if map.is_some() {
//|         std::apply([&tgt, map](auto const&... field) { (field.load(&tgt, *map), ...); }, fields);
fields.apply_load(tgt, map.unwrap());
//|     }
} }
//| }
}
//|
//| /**
//|  * Save an object's fields to a variant map.
//|  *
//|  * @param src    The object to serialize
//|  * @param fields A tuple of Field<> descriptors
//|  * @return       A tr_variant::Map containing the serialized fields
//|  */
//| template<typename T, typename Fields>
//| [[nodiscard]] tr_variant::Map save(T const& src, Fields const& fields)
//| {
pub fn save<T, Fields: FieldsTuple<T>>(src: &T, fields: &Fields) -> tr_variant__Map {
//|     auto map = tr_variant::Map{ std::tuple_size_v<detail::remove_cvref_t<Fields>> };
let mut map = tr_variant__Map::new__2(<detail::remove_cvref_t<Fields> as FieldsTuple<T>>::SIZE);
//|     std::apply([&src, &map](auto const&... field) { (field.save(&src, map), ...); }, fields);
fields.apply_save(src, &mut map);
//|     return map;
return map;
//| }
}
//|
//| // ---
//|
//| // N.B. This second `detail` block contains the implementations of
//| // to_push_back_range, from_push_back_range, etc., which were forward-
//| // declared above. They must be defined after `Converters` because
//| // they call Converters::serialize/deserialize for each element.
//| namespace detail
//| {
pub mod detail__2 {
use super::*;
use super::detail::*;
//|
//| template<typename C>
//| tr_variant from_push_back_range(C const& src)
//| {
pub fn from_push_back_range<C: Range>(src: &C) -> tr_variant {
//|     auto ret = tr_variant::Vector{};
let mut ret: tr_variant__Vector = Vec::new();
//|     ret.reserve(std::size(src));
ret.reserve(src.size());
//|     for (auto const& elem : src)
//|     {
for elem in src.elems() {
//|         ret.emplace_back(Converters::serialize(elem));
ret.push(Converters::serialize(elem));
//|     }
}
//|     return ret;
return tr_variant::new__2(ret);
//| }
}
//|
//| template<typename C>
//| bool to_push_back_range(tr_variant const& src, C* const ptgt)
//| {
pub fn to_push_back_range<C: PushBackRange + Reservable>(src: &tr_variant, ptgt: &mut C) -> bool {
//|     auto const* const vec = src.get_if<tr_variant::Vector>();
let vec = src.get_if__2::<tr_variant__Vector>();
//|     if (vec == nullptr)
//|     {
if vec.is_none() {
//|         return false;
return false;
//|     }
}
//|
//|     auto tmp = C{};
let mut tmp: C = Default::default();
//|     reserve_if_possible(tmp, std::size(*vec));
reserve_if_possible(&mut tmp, vec.unwrap().len());
//|
//|     for (auto const& elem : *vec)
//|     {
for elem in vec.unwrap().iter() {
//|         typename C::value_type value{};
let mut value: <C as Range>::value_type = Default::default();
//|         if (!Converters::deserialize(elem, &value))
//|         {
if !Converters::deserialize(elem, &mut value) {
//|             return false;
return false;
//|         }
}
//|         tmp.push_back(std::move(value));
tmp.push_back(value);
//|     }
}
//|
//|     *ptgt = std::move(tmp);
*ptgt = tmp;
//|     return true;
return true;
//| }
}
//|
//| template<typename C>
//| tr_variant from_insert_range(C const& src)
//| {
pub fn from_insert_range<C: Range>(src: &C) -> tr_variant {
//|     auto ret = tr_variant::Vector{};
let mut ret: tr_variant__Vector = Vec::new();
//|     ret.reserve(std::size(src));
ret.reserve(src.size());
//|     for (auto const& elem : src)
//|     {
for elem in src.elems() {
//|         ret.emplace_back(Converters::serialize(elem));
ret.push(Converters::serialize(elem));
//|     }
}
//|     return ret;
return tr_variant::new__2(ret);
//| }
}
//|
//| template<typename C>
//| bool to_insert_range(tr_variant const& src, C* const ptgt)
//| {
pub fn to_insert_range<C: InsertRange>(src: &tr_variant, ptgt: &mut C) -> bool {
//|     auto const* const vec = src.get_if<tr_variant::Vector>();
let vec = src.get_if__2::<tr_variant__Vector>();
//|     if (vec == nullptr)
//|     {
if vec.is_none() {
//|         return false;
return false;
//|     }
}
//|
//|     auto tmp = C{};
let mut tmp: C = Default::default();
//|
//|     for (auto const& elem : *vec)
//|     {
for elem in vec.unwrap().iter() {
//|         typename C::value_type value{};
let mut value: <C as Range>::value_type = Default::default();
//|         if (!Converters::deserialize(elem, &value))
//|         {
if !Converters::deserialize(elem, &mut value) {
//|             return false;
return false;
//|         }
}
//|         tmp.insert(std::move(value));
tmp.insert(value);
//|     }
}
//|
//|     *ptgt = std::move(tmp);
*ptgt = tmp;
//|     return true;
return true;
//| }
}
//|
//| template<typename C>
//| tr_variant from_array(C const& src)
//| {
pub fn from_array<C: Range>(src: &C) -> tr_variant {
//|     auto ret = tr_variant::Vector{};
let mut ret: tr_variant__Vector = Vec::new();
//|     ret.reserve(std::size(src));
ret.reserve(src.size());
//|     for (auto const& elem : src)
//|     {
for elem in src.elems() {
//|         ret.emplace_back(Converters::serialize(elem));
ret.push(Converters::serialize(elem));
//|     }
}
//|     return ret;
return tr_variant::new__2(ret);
//| }
}
//|
//| template<typename C>
//| bool to_array(tr_variant const& src, C* const ptgt)
//| {
pub fn to_array<C: ArrayRange>(src: &tr_variant, ptgt: &mut C) -> bool {
//|     auto const* const vec = src.get_if<tr_variant::Vector>();
let vec = src.get_if__2::<tr_variant__Vector>();
//|     if (vec == nullptr)
//|     {
if vec.is_none() {
//|         return false;
return false;
//|     }
}
//|
//|     if (std::size(*vec) != std::size(*ptgt))
//|     {
if vec.unwrap().len() != ptgt.size() {
//|         return false; // Array size mismatch
return false; // Array size mismatch
//|     }
}
//|
//|     auto tmp = C{};
let mut tmp: C = Default::default();
//|     for (std::size_t i = 0; i < std::size(*vec); ++i)
//|     {
{ let mut i: usize = 0; while i < vec.unwrap().len() {
//|         if (!Converters::deserialize((*vec)[i], &tmp[i]))
//|         {
if !Converters::deserialize(&vec.unwrap()[i], tmp.operator_index(i)) {
//|             return false;
return false;
//|         }
}
//|     }
i = i.wrapping_add(1); } }
//|
//|     *ptgt = std::move(tmp);
*ptgt = tmp;
//|     return true;
return true;
//| }
}
//|
//| template<typename T>
//| tr_variant from_optional(std::optional<T> const& src)
//| {
pub fn from_optional<T: Converters__Dispatch>(src: &Option<T>) -> tr_variant {
//|     static_assert(!is_optional_v<T>);
// [no-equivalent: static_assert]
//|     return src ? Converters::serialize(*src) : nullptr;
// [gap: nullptr_t argument of the tr_variant converting constructor (Alt1 of tr_variant__val_)]
return if src.is_some() { Converters::serialize(src.as_ref().unwrap()) } else { tr_variant::new__2(shim::nullptr_t) };
//| }
}
//|
//| template<typename T>
//| bool to_optional(tr_variant const& src, std::optional<T>* ptgt)
//| {
pub fn to_optional<T: Default + Converters__Dispatch>(src: &tr_variant, ptgt: &mut Option<T>) -> bool {
//|     static_assert(!is_optional_v<T>);
// [no-equivalent: static_assert]
//|     if (src.index() == tr_variant::NullIndex)
//|     {
if src.index() == (tr_variant::NullIndex.0 as usize) {
//|         ptgt->reset();
*ptgt = None;
//|         return true;
return true;
//|     }
}
//|
//|     if (auto val = to_value<T>(src))
//|     {
{ let mut val = to_value::<T>(src); if val.is_some() {
//|         *ptgt = std::move(val);
*ptgt = val;
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| } // namespace detail
}
//| } // namespace libtransmission::serializer
// [no-equivalent: namespace flattened]

//@ upstream: libtransmission/serializer.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // int64_t, uint32_t, uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <limits>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <small/set.hpp>
// [no-equivalent: replaced library small]
use crate::shim::small::*;
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/log.h" // for tr_log_level
use crate::log::*;
//| #include "libtransmission/net.h" // for tr_port
use crate::net::*;
//| #include "libtransmission/open-files.h" // for tr_open_files::Preallocation
use crate::open_files::*;
//| #include "libtransmission/peer-io.h" // tr_preferred_transport
use crate::peer_io::*;
//| #include "libtransmission/serializer.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/utils.h" // for tr_strv_strip(), tr_strlower()
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::serializer
//| {
// [no-equivalent: namespace flattened]
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| template<typename T, size_t N>
//| using Lookup = std::array<std::pair<std::string_view, T>, N>;
type Lookup<T, const N: usize> = [(&'static [u8], T); N];
//|
//| // ---
//|
//| bool to_bool(tr_variant const& src, bool* tgt)
//| {
fn to_bool(src: &tr_variant, tgt: &mut bool) -> bool {
//|     if (auto val = src.value_if<bool>())
//|     {
{ let mut val = src.value_if__2::<bool>(); if val.is_some() {
//|         *tgt = *val;
*tgt = val.unwrap();
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_bool(bool const& val)
//| {
fn from_bool(val: &bool) -> tr_variant {
//|     return val;
return tr_variant::new__2(*val);
//| }
}
//|
//| // ---
//|
//| bool to_double(tr_variant const& src, double* tgt)
//| {
fn to_double(src: &tr_variant, tgt: &mut f64) -> bool {
//|     if (auto val = src.value_if<double>())
//|     {
{ let mut val = src.value_if__2::<f64>(); if val.is_some() {
//|         *tgt = *val;
*tgt = val.unwrap();
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_double(double const& val)
//| {
fn from_double(val: &f64) -> tr_variant {
//|     return val;
return tr_variant::new__2(*val);
//| }
}
//|
//| // ---
//|
//| bool to_int64(tr_variant const& src, int64_t* tgt)
//| {
fn to_int64(src: &tr_variant, tgt: &mut i64) -> bool {
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         *tgt = *val;
*tgt = val.unwrap();
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_int64(int64_t const& val)
//| {
fn from_int64(val: &i64) -> tr_variant {
//|     return val;
return tr_variant::new__2(*val);
//| }
}
//|
//| // ---
//|
//| auto constexpr EncryptionKeys = Lookup<tr_encryption_mode, 3U>{ {
//|     { "required", TR_ENCRYPTION_REQUIRED },
//|     { "preferred", TR_ENCRYPTION_PREFERRED },
//|     { "allowed", TR_CLEAR_PREFERRED },
//| } };
const EncryptionKeys: Lookup<tr_encryption_mode, 3> = [
    (sv!("required"), TR_ENCRYPTION_REQUIRED),
    (sv!("preferred"), TR_ENCRYPTION_PREFERRED),
    (sv!("allowed"), TR_CLEAR_PREFERRED),
];
//|
//| bool to_encryption_mode(tr_variant const& src, tr_encryption_mode* tgt)
//| {
fn to_encryption_mode(src: &tr_variant, tgt: &mut tr_encryption_mode) -> bool {
//|     static constexpr auto& Keys = EncryptionKeys;
let Keys = &EncryptionKeys;
//|
//|     if (auto const val = src.value_if<std::string_view>())
//|     {
{ let val = src.value_if__2::<&[u8]>(); if val.is_some() {
//|         auto const needle = tr_strlower(tr_strv_strip(*val));
let needle = tr_strlower(tr_strv_strip(val.unwrap()));
//|
//|         for (auto const& [key, encryption] : Keys)
//|         {
for (key, encryption) in Keys.iter() {
//|             if (key == needle)
//|             {
if *key == &needle[..] {
//|                 *tgt = encryption;
*tgt = *encryption;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         for (auto const& [key, encryption] : Keys)
//|         {
for (key, encryption) in Keys.iter() {
//|             if (encryption == *val)
//|             {
if (encryption.0 as i64) == val.unwrap() {
//|                 *tgt = encryption;
*tgt = *encryption;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_encryption_mode(tr_encryption_mode const& val)
//| {
fn from_encryption_mode(val: &tr_encryption_mode) -> tr_variant {
//|     static constexpr auto& Keys = EncryptionKeys;
let Keys = &EncryptionKeys;
//|
//|     for (auto const& [key, encryption] : Keys)
//|     {
for (key, encryption) in Keys.iter() {
//|         if (encryption == val)
//|         {
if *encryption == *val {
//|             return tr_variant::unmanaged_string(key);
return tr_variant::unmanaged_string(*key);
//|         }
}
//|     }
}
//|
//|     return static_cast<int64_t>(val);
return tr_variant::new__2(val.0 as i64);
//| }
}
//|
//| // ---
//|
//| auto constexpr LogKeys = Lookup<tr_log_level, 7U>{ {
//|     { "critical", TR_LOG_CRITICAL },
//|     { "debug", TR_LOG_DEBUG },
//|     { "error", TR_LOG_ERROR },
//|     { "info", TR_LOG_INFO },
//|     { "off", TR_LOG_OFF },
//|     { "trace", TR_LOG_TRACE },
//|     { "warn", TR_LOG_WARN },
//| } };
const LogKeys: Lookup<tr_log_level, 7> = [
    (sv!("critical"), TR_LOG_CRITICAL),
    (sv!("debug"), TR_LOG_DEBUG),
    (sv!("error"), TR_LOG_ERROR),
    (sv!("info"), TR_LOG_INFO),
    (sv!("off"), TR_LOG_OFF),
    (sv!("trace"), TR_LOG_TRACE),
    (sv!("warn"), TR_LOG_WARN),
];
//|
//| bool to_log_level(tr_variant const& src, tr_log_level* tgt)
//| {
fn to_log_level(src: &tr_variant, tgt: &mut tr_log_level) -> bool {
//|     static constexpr auto& Keys = LogKeys;
let Keys = &LogKeys;
//|
//|     if (auto const val = src.value_if<std::string_view>())
//|     {
{ let val = src.value_if__2::<&[u8]>(); if val.is_some() {
//|         auto const needle = tr_strlower(tr_strv_strip(*val));
let needle = tr_strlower(tr_strv_strip(val.unwrap()));
//|
//|         for (auto const& [name, log_level] : Keys)
//|         {
for (name, log_level) in Keys.iter() {
//|             if (needle == name)
//|             {
if &needle[..] == *name {
//|                 *tgt = log_level;
*tgt = *log_level;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         for (auto const& [name, log_level] : Keys)
//|         {
for (name, log_level) in Keys.iter() {
//|             if (log_level == *val)
//|             {
if (log_level.0 as i64) == val.unwrap() {
//|                 *tgt = log_level;
*tgt = *log_level;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_log_level(tr_log_level const& val)
//| {
fn from_log_level(val: &tr_log_level) -> tr_variant {
//|     return static_cast<int64_t>(val);
return tr_variant::new__2(val.0 as i64);
//| }
}
//|
//| // ---
//|
//| bool to_mode_t(tr_variant const& src, tr_mode_t* tgt)
//| {
fn to_mode_t(src: &tr_variant, tgt: &mut tr_mode_t) -> bool {
//|     if (auto const val = src.value_if<std::string_view>())
//|     {
{ let val = src.value_if__2::<&[u8]>(); if val.is_some() {
//|         if (auto const mode = tr_num_parse<uint32_t>(*val, nullptr, 8); mode)
//|         {
{ let mode = tr_num_parse::<u32>(val.unwrap(), None, 8); if mode.is_some() {
//|             *tgt = static_cast<tr_mode_t>(*mode);
// [deviation: serializer.013] BUG-19 (SER-B10): an out-of-range integer is rejected (the old value is kept); upstream narrows it with a cast
if let Ok(m) = tr_mode_t::try_from(mode.unwrap()) { *tgt = m; } else { return false; }
//|             return true;
return true;
//|         }
} }
//|     }
} }
//|
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         *tgt = static_cast<tr_mode_t>(*val);
// [deviation: serializer.013] BUG-19 (SER-B10): an out-of-range integer is rejected (the old value is kept); upstream narrows it with a cast
if let Ok(m) = tr_mode_t::try_from(val.unwrap()) { *tgt = m; } else { return false; }
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_mode_t(tr_mode_t const& val)
//| {
fn from_mode_t(val: &tr_mode_t) -> tr_variant {
//|     return fmt::format("{:#03o}", val);
// [deviation: serializer.004]
return tr_variant::new__2(fmt_alt_octal(*val, 3).into_bytes());
//| }
}
//|
//| // ---
//|
//| bool to_msec(tr_variant const& src, std::chrono::milliseconds* tgt)
//| {
fn to_msec(src: &tr_variant, tgt: &mut milliseconds) -> bool {
//|     if (auto val = src.value_if<int64_t>())
//|     {
{ let mut val = src.value_if__2::<i64>(); if val.is_some() {
//|         *tgt = std::chrono::milliseconds(*val);
*tgt = milliseconds(val.unwrap());
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_msec(std::chrono::milliseconds const& src)
//| {
fn from_msec(src: &milliseconds) -> tr_variant {
//|     return src.count();
return tr_variant::new__2(src.count());
//| }
}
//|
//| // ---
//|
//| bool to_port(tr_variant const& src, tr_port* tgt)
//| {
fn to_port(src: &tr_variant, tgt: &mut tr_port) -> bool {
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         *tgt = tr_port::from_host(*val);
// [deviation: serializer.013] BUG-19 (SER-B10): an out-of-range integer is rejected (the old value is kept); upstream narrows it with a cast
if let Ok(port) = u16::try_from(val.unwrap()) { *tgt = tr_port::from_host(port); } else { return false; }
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_port(tr_port const& val)
//| {
fn from_port(val: &tr_port) -> tr_variant {
//|     return int64_t{ val.host() };
return tr_variant::new__2(val.host() as i64);
//| }
}
//|
//| // ---
//|
//| auto constexpr PreallocationKeys = Lookup<tr_open_files::Preallocation, 5U>{ {
//|     { "off", tr_open_files::Preallocation::None },
//|     { "none", tr_open_files::Preallocation::None },
//|     { "fast", tr_open_files::Preallocation::Sparse },
//|     { "sparse", tr_open_files::Preallocation::Sparse },
//|     { "full", tr_open_files::Preallocation::Full },
//| } };
const PreallocationKeys: Lookup<tr_open_files__Preallocation, 5> = [
    (sv!("off"), tr_open_files__Preallocation::None),
    (sv!("none"), tr_open_files__Preallocation::None),
    (sv!("fast"), tr_open_files__Preallocation::Sparse),
    (sv!("sparse"), tr_open_files__Preallocation::Sparse),
    (sv!("full"), tr_open_files__Preallocation::Full),
];
//|
//| bool to_preallocation_mode(tr_variant const& src, tr_open_files::Preallocation* tgt)
//| {
fn to_preallocation_mode(src: &tr_variant, tgt: &mut tr_open_files__Preallocation) -> bool {
//|     static constexpr auto& Keys = PreallocationKeys;
let Keys = &PreallocationKeys;
//|
//|     if (auto const val = src.value_if<std::string_view>())
//|     {
{ let val = src.value_if__2::<&[u8]>(); if val.is_some() {
//|         auto const needle = tr_strlower(tr_strv_strip(*val));
let needle = tr_strlower(tr_strv_strip(val.unwrap()));
//|
//|         for (auto const& [name, value] : Keys)
//|         {
for (name, value) in Keys.iter() {
//|             if (name == needle)
//|             {
if *name == &needle[..] {
//|                 *tgt = value;
*tgt = *value;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         for (auto const& [name, value] : Keys)
//|         {
for (name, value) in Keys.iter() {
//|             if (value == static_cast<tr_open_files::Preallocation>(*val))
//|             {
// SAFETY: the integer is taken as a valid discriminant, as upstream assumes (R4.23).
// [deviation: serializer.013] BUG-19 (SER-B10): an out-of-range integer is rejected (the old value is kept); upstream narrows it with a cast
// (u8::MAX is not a preallocation value, so an out-of-range integer matches no key)
if *value == tr_open_files__Preallocation(u8::try_from(val.unwrap()).unwrap_or(u8::MAX)) {
//|                 *tgt = value;
*tgt = *value;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_preallocation_mode(tr_open_files::Preallocation const& val)
//| {
fn from_preallocation_mode(val: &tr_open_files__Preallocation) -> tr_variant {
//|     return static_cast<int64_t>(val);
return tr_variant::new__2(val.0 as i64);
//| }
}
//|
//| // ---
//|
//| auto constexpr PreferredTransportKeys = Lookup<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT>{ {
//|     { "utp", TR_PREFER_UTP },
//|     { "tcp", TR_PREFER_TCP },
//| } };
const PreferredTransportKeys: Lookup<tr_preferred_transport, { TR_NUM_PREFERRED_TRANSPORT.0 as usize }> = [
    (sv!("utp"), TR_PREFER_UTP),
    (sv!("tcp"), TR_PREFER_TCP),
];
//|
//| bool to_preferred_transport(
//|     tr_variant const& src,
//|     small::max_size_vector<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT>* tgt)
//| {
// [deviation: serializer.005]
fn to_preferred_transport(src: &tr_variant, tgt: &mut Vec<tr_preferred_transport>) -> bool {
//|     static auto constexpr LoadSingle = [](tr_variant const& var)
//|     {
let LoadSingle = |var: &tr_variant| -> tr_preferred_transport {
//|         static constexpr auto& Keys = PreferredTransportKeys;
let Keys = &PreferredTransportKeys;
//|
//|         if (auto const val = var.value_if<std::string_view>())
//|         {
{ let val = var.value_if__2::<&[u8]>(); if val.is_some() {
//|             auto const needle = tr_strlower(tr_strv_strip(*val));
let needle = tr_strlower(tr_strv_strip(val.unwrap()));
//|
//|             for (auto const& [name, value] : Keys)
//|             {
for (name, value) in Keys.iter() {
//|                 if (name == needle)
//|                 {
if *name == &needle[..] {
//|                     return value;
return *value;
//|                 }
}
//|             }
}
//|         }
} }
//|
//|         if (auto const val = var.value_if<int64_t>())
//|         {
{ let val = var.value_if__2::<i64>(); if val.is_some() {
//|             if (auto const i = *val; i >= 0 && i < TR_NUM_PREFERRED_TRANSPORT)
//|             {
{ let i = val.unwrap(); if i >= 0 && i < (TR_NUM_PREFERRED_TRANSPORT.0 as i64) {
//|                 return static_cast<tr_preferred_transport>(i);
return tr_preferred_transport(i as u8);
//|             }
} }
//|         }
} }
//|
//|         return TR_NUM_PREFERRED_TRANSPORT;
return TR_NUM_PREFERRED_TRANSPORT;
//|     };
};
//|
//|     if (auto* const l = src.get_if<tr_variant::Vector>(); l != nullptr)
//|     {
{ let l = src.get_if__2::<tr_variant__Vector>(); if l.is_some() {
//|         auto tmp = small::max_size_unordered_set<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT>{};
// [deviation: serializer.006]
let mut tmp: UnorderedSet<tr_preferred_transport> = UnorderedSet::new();
//|         tmp.reserve(tmp.max_size());
// [deviation: serializer.007]
tmp.reserve(TR_NUM_PREFERRED_TRANSPORT.0 as usize);
//|
//|         for (size_t i = 0, n = std::min(std::size(*l), tmp.max_size()); i < n; ++i)
//|         {
// [deviation: serializer.008]
{ let mut i: usize = 0; let n: usize = std::cmp::min(l.unwrap().len(), TR_NUM_PREFERRED_TRANSPORT.0 as usize); while i < n {
//|             auto const value = LoadSingle((*l)[i]);
let value = LoadSingle(&l.unwrap()[i]);
//|             if (value >= TR_NUM_PREFERRED_TRANSPORT || !tmp.insert(value).second)
//|             {
if value >= TR_NUM_PREFERRED_TRANSPORT || !tmp.insert(value) {
//|                 return false;
return false;
//|             }
}
//|         }
i = i.wrapping_add(1); } }
//|
//|         // N.B. As of small 0.2.2, small::max_size_unordered_set preserves insertion order,
//|         // so we can directly copy the elements
//|         tgt->assign(std::begin(tmp), std::end(tmp));
// [deviation: serializer.009]
*tgt = tmp.iter().copied().collect();
//|         return true;
return true;
//|     }
} }
//|
//|     auto const preferred = LoadSingle(src);
let preferred = LoadSingle(src);
//|     if (preferred >= TR_NUM_PREFERRED_TRANSPORT)
//|     {
if preferred >= TR_NUM_PREFERRED_TRANSPORT {
//|         return false;
return false;
//|     }
}
//|
//|     tgt->assign(1U, preferred);
// [deviation: serializer.010]
*tgt = vec![preferred; 1];
//|     return true;
return true;
//| }
}
//|
//| tr_variant from_preferred_transport(small::max_size_vector<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT> const& val)
//| {
// [deviation: serializer.011]
fn from_preferred_transport(val: &Vec<tr_preferred_transport>) -> tr_variant {
//|     static auto constexpr SaveSingle = [](tr_preferred_transport const ele) -> tr_variant
//|     {
let SaveSingle = |ele: tr_preferred_transport| -> tr_variant {
//|         for (auto const& [key, value] : PreferredTransportKeys)
//|         {
for (key, value) in PreferredTransportKeys.iter() {
//|             if (value == ele)
//|             {
if *value == ele {
//|                 return key;
return tr_variant::new__2(*key);
//|             }
}
//|         }
}
//|
//|         return ele;
return tr_variant::new__2(ele);
//|     };
};
//|
//|     auto ret = tr_variant::Vector{};
let mut ret: tr_variant__Vector = Vec::new();
//|     ret.reserve(std::size(val));
ret.reserve(val.len());
//|     for (auto const ele : val)
//|     {
for ele in val.iter().copied() {
//|         ret.emplace_back(SaveSingle(ele));
ret.push(SaveSingle(ele));
//|     }
}
//|
//|     return ret;
return tr_variant::new__2(ret);
//| }
}
//|
//| // ---
//|
//| bool to_size_t(tr_variant const& src, size_t* tgt)
//| {
fn to_size_t(src: &tr_variant, tgt: &mut usize) -> bool {
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         *tgt = static_cast<size_t>(*val);
// [deviation: serializer.013] BUG-19 (SER-B10): an out-of-range integer is rejected (the old value is kept); upstream narrows it with a cast
if let Ok(v) = usize::try_from(val.unwrap()) { *tgt = v; } else { return false; }
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_size_t(size_t const& val)
//| {
fn from_size_t(val: &usize) -> tr_variant {
//|     return uint64_t{ val };
return tr_variant::new__2(*val as u64);
//| }
}
//|
//| // ---
//|
//| bool to_uint64(tr_variant const& src, uint64_t* tgt)
//| {
fn to_uint64(src: &tr_variant, tgt: &mut u64) -> bool {
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         *tgt = static_cast<uint64_t>(*val);
// [deviation: serializer.013] BUG-19 (SER-B10): an out-of-range integer is rejected (the old value is kept); upstream narrows it with a cast
if let Ok(v) = u64::try_from(val.unwrap()) { *tgt = v; } else { return false; }
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_uint64(uint64_t const& val)
//| {
fn from_uint64(val: &u64) -> tr_variant {
//|     return val;
return tr_variant::new__2(*val);
//| }
}
//|
//| // ---
//|
//| bool to_string(tr_variant const& src, std::string* tgt)
//| {
fn to_string(src: &tr_variant, tgt: &mut Vec<u8>) -> bool {
//|     if (auto const val = src.value_if<std::string_view>())
//|     {
{ let val = src.value_if__2::<&[u8]>(); if val.is_some() {
//|         *tgt = std::string{ *val };
*tgt = val.unwrap().to_vec();
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_string(std::string const& val)
//| {
fn from_string(val: &Vec<u8>) -> tr_variant {
//|     return val;
return tr_variant::new__2(val.clone());
//| }
}
//|
//| // ---
//|
//| bool to_diffserv_t(tr_variant const& src, tr_diffserv_t* tgt)
//| {
fn to_diffserv_t(src: &tr_variant, tgt: &mut tr_diffserv_t) -> bool {
//|     if (auto const val = src.value_if<std::string_view>())
//|     {
{ let val = src.value_if__2::<&[u8]>(); if val.is_some() {
//|         if (auto const tos = tr_diffserv_t::from_string(*val); tos)
//|         {
{ let tos = tr_diffserv_t::from_string(val.unwrap()); if tos.is_some() {
//|             *tgt = *tos;
*tgt = tos.unwrap();
//|             return true;
return true;
//|         }
} }
//|
//|         return false;
return false;
//|     }
} }
//|
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         *tgt = tr_diffserv_t{ static_cast<int>(*val) };
// [deviation: serializer.013] BUG-19 (SER-B10): an out-of-range integer is rejected (the old value is kept); upstream narrows it with a cast
if let Ok(v) = i32::try_from(val.unwrap()) { *tgt = tr_diffserv_t::new__2(v); } else { return false; }
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_diffserv_t(tr_diffserv_t const& val)
//| {
fn from_diffserv_t(val: &tr_diffserv_t) -> tr_variant {
//|     return val.toString();
return tr_variant::new__2(val.toString());
//| }
}
//|
//| // ---
//|
//| auto constexpr VerifyModeKeys = Lookup<tr_verify_added_mode, 2U>{ {
//|     { "fast", TR_VERIFY_ADDED_FAST },
//|     { "full", TR_VERIFY_ADDED_FULL },
//| } };
const VerifyModeKeys: Lookup<tr_verify_added_mode, 2> = [
    (sv!("fast"), TR_VERIFY_ADDED_FAST),
    (sv!("full"), TR_VERIFY_ADDED_FULL),
];
//|
//| bool to_verify_added_mode(tr_variant const& src, tr_verify_added_mode* tgt)
//| {
fn to_verify_added_mode(src: &tr_variant, tgt: &mut tr_verify_added_mode) -> bool {
//|     static constexpr auto& Keys = VerifyModeKeys;
let Keys = &VerifyModeKeys;
//|
//|     if (auto const val = src.value_if<std::string_view>())
//|     {
{ let val = src.value_if__2::<&[u8]>(); if val.is_some() {
//|         auto const needle = tr_strlower(tr_strv_strip(*val));
let needle = tr_strlower(tr_strv_strip(val.unwrap()));
//|
//|         for (auto const& [name, value] : Keys)
//|         {
for (name, value) in Keys.iter() {
//|             if (name == needle)
//|             {
if *name == &needle[..] {
//|                 *tgt = value;
*tgt = *value;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     if (auto const val = src.value_if<int64_t>())
//|     {
{ let val = src.value_if__2::<i64>(); if val.is_some() {
//|         for (auto const& [name, value] : Keys)
//|         {
for (name, value) in Keys.iter() {
//|             if (value == *val)
//|             {
if (value.0 as i64) == val.unwrap() {
//|                 *tgt = value;
*tgt = *value;
//|                 return true;
return true;
//|             }
}
//|         }
}
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_variant from_verify_added_mode(tr_verify_added_mode const& val)
//| {
fn from_verify_added_mode(val: &tr_verify_added_mode) -> tr_variant {
//|     for (auto const& [key, value] : VerifyModeKeys)
//|     {
for (key, value) in VerifyModeKeys.iter() {
//|         if (value == val)
//|         {
if *value == *val {
//|             return key;
return tr_variant::new__2(*key);
//|         }
}
//|     }
}
//|
//|     return static_cast<int64_t>(val);
return tr_variant::new__2(val.0 as i64);
//| }
}
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void Converters::ensure_default_converters()
//| {
impl Converters {
    pub fn ensure_default_converters() {
//|     static auto once = std::once_flag{};
static once: std::sync::Once = std::sync::Once::new();
//|     std::call_once(
//|         once,
//|         []
//|         {
once.call_once(|| {
//|             Converters::add(to_bool, from_bool);
Converters::add::<bool>(Some(to_bool), Some(from_bool));
//|             Converters::add(to_diffserv_t, from_diffserv_t);
Converters::add::<tr_diffserv_t>(Some(to_diffserv_t), Some(from_diffserv_t));
//|             Converters::add(to_double, from_double);
Converters::add::<f64>(Some(to_double), Some(from_double));
//|             Converters::add(to_encryption_mode, from_encryption_mode);
Converters::add::<tr_encryption_mode>(Some(to_encryption_mode), Some(from_encryption_mode));
//|             Converters::add(to_int64, from_int64);
Converters::add::<i64>(Some(to_int64), Some(from_int64));
//|             Converters::add(to_log_level, from_log_level);
Converters::add::<tr_log_level>(Some(to_log_level), Some(from_log_level));
//|             Converters::add(to_mode_t, from_mode_t);
Converters::add::<tr_mode_t>(Some(to_mode_t), Some(from_mode_t));
//|             Converters::add(to_msec, from_msec);
Converters::add::<milliseconds>(Some(to_msec), Some(from_msec));
//|             Converters::add(to_port, from_port);
Converters::add::<tr_port>(Some(to_port), Some(from_port));
//|             Converters::add(to_preallocation_mode, from_preallocation_mode);
Converters::add::<tr_open_files__Preallocation>(Some(to_preallocation_mode), Some(from_preallocation_mode));
//|             Converters::add(to_preferred_transport, from_preferred_transport);
Converters::add::<Vec<tr_preferred_transport>>(Some(to_preferred_transport), Some(from_preferred_transport));
//|             Converters::add(to_size_t, from_size_t);
Converters::add::<usize>(Some(to_size_t), Some(from_size_t));
//|             Converters::add(to_string, from_string);
Converters::add::<Vec<u8>>(Some(to_string), Some(from_string));
//|             Converters::add(to_uint64, from_uint64);
Converters::add::<u64>(Some(to_uint64), Some(from_uint64));
//|             Converters::add(to_verify_added_mode, from_verify_added_mode);
Converters::add::<tr_verify_added_mode>(Some(to_verify_added_mode), Some(from_verify_added_mode));
//|         });
});
//| }
    }
}
// [gap: if constexpr on type; the leaf types registered above opt in to Converters__Dispatch with an empty impl (their converters come from converter_storage)]
impl Converters__Dispatch for bool {}
impl Converters__Dispatch for f64 {}
impl Converters__Dispatch for i64 {}
impl Converters__Dispatch for u64 {}
impl Converters__Dispatch for usize {}
impl Converters__Dispatch for u16 {}
impl Converters__Dispatch for u8 {}
impl Converters__Dispatch for milliseconds {}
impl Converters__Dispatch for tr_port {}
impl Converters__Dispatch for tr_diffserv_t {}
impl Converters__Dispatch for tr_open_files__Preallocation {}
impl Converters__Dispatch for tr_encryption_mode {}
impl Converters__Dispatch for tr_verify_added_mode {}
impl Converters__Dispatch for tr_preferred_transport {}
// [deviation: serializer.012]
impl Converters__Dispatch for tr_log_level {}
// [gap: implicit conversion of an unscoped enum to int64_t in tr_variant's converting constructor (variant.rs note on tr_variant__Val)]
impl tr_variant__Val for tr_preferred_transport {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//|
//| } // namespace libtransmission::serializer
// [no-equivalent: namespace flattened]
