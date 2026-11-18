use crate::*;
//@ upstream: tests/libtransmission/serializer-tests.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <climits>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <list>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/serializer.h>
use crate::serializer::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using SerializerTest = ::libtransmission::test::TransmissionTest;
pub type SerializerTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using libtransmission::serializer::Converters;
// [no-equivalent: using-declaration; name imported by use crate::serializer::*]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| struct Rect
//| {
//|     int x = 0;
// [no-equivalent: field; see struct Rect below]
//|     int y = 0;
// [no-equivalent: field; see struct Rect below]
//|     int width = 0;
// [no-equivalent: field; see struct Rect below]
//|     int height = 0;
// [no-equivalent: field; see struct Rect below]
//|
//|     [[nodiscard]] bool operator==(Rect const& that) const noexcept
//|     {
impl Rect {
    pub fn operator_eq(&self, that: &Rect) -> bool {
//|         return x == that.x && y == that.y && width == that.width && height == that.height;
        return self.x == that.x && self.y == that.y && self.width == that.width && self.height == that.height;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}
impl Rect {
    pub fn new() -> Self {
        let mut this = Self { x: 0, y: 0, width: 0, height: 0 };
        this
    }
}
impl Default for Rect {
    fn default() -> Self {
        Self::new()
    }
}
impl PartialEq for Rect {
    fn eq(&self, other: &Rect) -> bool {
        self.operator_eq(other)
    }
}
impl Converters__Dispatch for Rect {}
//|
//| void registerRectConverter()
//| {
fn registerRectConverter() {
//|     static auto const ToRect = [](tr_variant const& src, Rect* tgt)
//|     {
    fn ToRect(src: &tr_variant, tgt: &mut Rect) -> bool {
//|         auto const* const v = src.get_if<tr_variant::Vector>();
        let v = src.get_if__2::<tr_variant__Vector>();
//|         if (v == nullptr || std::size(*v) != 4U)
//|         {
        if v.is_none() || v.unwrap().len() != 4usize {
//|             return false;
            return false;
//|         }
        }
//|
//|         auto const x = (*v)[0].value_if<int64_t>();
        let x = v.unwrap()[0].value_if__2::<i64>();
//|         auto const y = (*v)[1].value_if<int64_t>();
        let y = v.unwrap()[1].value_if__2::<i64>();
//|         auto const w = (*v)[2].value_if<int64_t>();
        let w = v.unwrap()[2].value_if__2::<i64>();
//|         auto const h = (*v)[3].value_if<int64_t>();
        let h = v.unwrap()[3].value_if__2::<i64>();
//|
//|         if (!x || !y || !w || !h)
//|         {
        if x.is_none() || y.is_none() || w.is_none() || h.is_none() {
//|             return false;
            return false;
//|         }
        }
//|
//|         *tgt = Rect{ static_cast<int>(*x), static_cast<int>(*y), static_cast<int>(*w), static_cast<int>(*h) };
        *tgt = Rect { x: x.unwrap() as i32, y: y.unwrap() as i32, width: w.unwrap() as i32, height: h.unwrap() as i32 };
//|         return true;
        return true;
//|     };
    }
//|
//|     static auto const FromRect = [](Rect const& r) -> tr_variant
//|     {
    fn FromRect(r: &Rect) -> tr_variant {
//|         auto v = tr_variant::Vector{};
        let mut v = tr_variant__Vector::new();
//|         v.reserve(4U);
        v.reserve(4usize);
//|         v.emplace_back(int64_t{ r.x });
        v.push(tr_variant::new__2(r.x as i64));
//|         v.emplace_back(int64_t{ r.y });
        v.push(tr_variant::new__2(r.y as i64));
//|         v.emplace_back(int64_t{ r.width });
        v.push(tr_variant::new__2(r.width as i64));
//|         v.emplace_back(int64_t{ r.height });
        v.push(tr_variant::new__2(r.height as i64));
//|         return v;
        return tr_variant::new__2(v);
//|     };
    }
//|
//|     static std::once_flag once;
    static once: std::sync::Once = std::sync::Once::new();
//|     std::call_once(once, [] { Converters::add<Rect>(ToRect, FromRect); });
    once.call_once(|| {
        Converters::add::<Rect>(Some(ToRect), Some(FromRect));
    });
//| }
}
//|
//| TEST_F(SerializerTest, usesBuiltins)
//| {
TEST_F!(SerializerTest, usesBuiltins, |this| {
//|     {
    {
//|         auto const var = Converters::serialize(true);
        let var = Converters::serialize(&true);
//|         EXPECT_TRUE(var.holds_alternative<bool>());
        EXPECT_TRUE!(var.holds_alternative::<bool>());
//|
//|         auto out = false;
        let mut out = false;
//|         EXPECT_TRUE(Converters::deserialize(var, &out));
        EXPECT_TRUE!(Converters::deserialize(&var, &mut out));
//|         EXPECT_EQ(out, true);
        EXPECT_EQ!(out, true);
//|     }
    }
//|
//|     {
    {
//|         auto const var = Converters::serialize(3.5);
        let var = Converters::serialize(&3.5f64);
//|         EXPECT_TRUE(var.holds_alternative<double>());
        EXPECT_TRUE!(var.holds_alternative::<f64>());
//|
//|         auto out = 0.0;
        let mut out: f64 = 0.0;
//|         EXPECT_TRUE(Converters::deserialize(var, &out));
        EXPECT_TRUE!(Converters::deserialize(&var, &mut out));
//|         EXPECT_DOUBLE_EQ(out, 3.5);
        EXPECT_DOUBLE_EQ!(out, 3.5);
//|     }
    }
//|
//|     {
    {
//|         auto const s = "hello"s;
        let s: Vec<u8> = b"hello".to_vec();
//|         auto const var = Converters::serialize(s);
        let var = Converters::serialize(&s);
//|         EXPECT_TRUE(var.holds_alternative<std::string_view>());
        EXPECT_TRUE!(var.holds_alternative::<&[u8]>());
//|         EXPECT_EQ(var.value_if<std::string_view>().value_or(""sv), "hello"sv);
        EXPECT_EQ!(var.value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("hello"));
//|
//|         auto out = std::string{};
        let mut out: Vec<u8> = Vec::new();
//|         EXPECT_TRUE(Converters::deserialize(var, &out));
        EXPECT_TRUE!(Converters::deserialize(&var, &mut out));
//|         EXPECT_EQ(out, s);
        EXPECT_EQ!(out, s);
//|     }
    }
//|
//|     {
    {
//|         auto const s = std::optional<std::string>{ "opt"s };
        let s: Option<Vec<u8>> = Some(b"opt".to_vec());
//|         auto const var = Converters::serialize(s);
        let var = Converters::serialize(&s);
//|         EXPECT_TRUE(var.holds_alternative<std::string_view>());
        EXPECT_TRUE!(var.holds_alternative::<&[u8]>());
//|         EXPECT_EQ(var.value_if<std::string_view>().value_or(""sv), "opt"sv);
        EXPECT_EQ!(var.value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("opt"));
//|
//|         auto out = std::optional<std::string>{};
        let mut out: Option<Vec<u8>> = None;
//|         EXPECT_TRUE(Converters::deserialize(var, &out));
        EXPECT_TRUE!(Converters::deserialize(&var, &mut out));
//|         ASSERT_TRUE(out.has_value());
        ASSERT_TRUE!(out.is_some());
//|         EXPECT_EQ(*out, *s);
        EXPECT_EQ!(out.as_ref().unwrap(), s.as_ref().unwrap());
//|     }
    }
//|
//|     {
    {
//|         auto const s = std::optional<std::string>{};
        let s: Option<Vec<u8>> = None;
//|         auto const var = Converters::serialize(s);
        let var = Converters::serialize(&s);
//|         EXPECT_TRUE(var.holds_alternative<std::nullptr_t>());
        EXPECT_TRUE!(var.holds_alternative::<shim::nullptr_t>());
//|
//|         auto out = std::optional<std::string>{ "will reset"s };
        let mut out: Option<Vec<u8>> = Some(b"will reset".to_vec());
//|         EXPECT_TRUE(Converters::deserialize(var, &out));
        EXPECT_TRUE!(Converters::deserialize(&var, &mut out));
//|         EXPECT_FALSE(out.has_value());
        EXPECT_FALSE!(out.is_some());
//|     }
    }
//|
//|     {
    {
//|         auto const expected = uint64_t{ 12345678901234ULL };
        let expected: u64 = 12345678901234;
//|         auto const var = Converters::serialize(expected);
        let var = Converters::serialize(&expected);
//|         EXPECT_TRUE(var.holds_alternative<int64_t>());
        EXPECT_TRUE!(var.holds_alternative::<i64>());
//|
//|         auto out = uint64_t{};
        let mut out: u64 = 0;
//|         EXPECT_TRUE(Converters::deserialize(var, &out));
        EXPECT_TRUE!(Converters::deserialize(&var, &mut out));
//|         EXPECT_EQ(out, expected);
        EXPECT_EQ!(out, expected);
//|     }
    }
//| }
});
//|
//| TEST_F(SerializerTest, usesCustomTypes)
//| {
TEST_F!(SerializerTest, usesCustomTypes, |this| {
//|     registerRectConverter();
    registerRectConverter();
//|
//|     static constexpr Rect Expected{ 10, 20, 640, 480 };
    const Expected: Rect = Rect { x: 10, y: 20, width: 640, height: 480 };
//|     auto const var = Converters::serialize(Expected);
    let var = Converters::serialize(&Expected);
//|
//|     auto actual = Rect{};
    let mut actual = Rect::new();
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, Expected);
    EXPECT_EQ!(actual, Expected);
//| }
});
//|
//| TEST_F(SerializerTest, usesLists)
//| {
TEST_F!(SerializerTest, usesLists, |this| {
//|     auto const expected = std::list<std::string>{ "apple", "ball", "cat" };
    let expected = std::collections::LinkedList::from([b"apple".to_vec(), b"ball".to_vec(), b"cat".to_vec()]);
//|     auto const var = Converters::serialize(expected);
    let var = Converters::serialize(&expected);
//|
//|     auto const* const l = var.get_if<tr_variant::Vector>();
    let l = var.get_if__2::<tr_variant__Vector>();
//|     ASSERT_NE(l, nullptr);
    ASSERT_TRUE!(l.is_some());
//|     ASSERT_EQ(std::size(*l), 3U);
    ASSERT_EQ!(l.unwrap().len(), 3usize);
//|     EXPECT_EQ((*l)[0].value_if<std::string_view>().value_or(""sv), "apple"sv);
    EXPECT_EQ!(l.unwrap()[0].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("apple"));
//|     EXPECT_EQ((*l)[1].value_if<std::string_view>().value_or(""sv), "ball"sv);
    EXPECT_EQ!(l.unwrap()[1].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("ball"));
//|     EXPECT_EQ((*l)[2].value_if<std::string_view>().value_or(""sv), "cat"sv);
    EXPECT_EQ!(l.unwrap()[2].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("cat"));
//|
//|     auto actual = decltype(expected){};
    let mut actual = std::collections::LinkedList::<Vec<u8>>::new();
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, expected);
    EXPECT_EQ!(actual, expected);
//| }
});
//|
//| TEST_F(SerializerTest, usesVectors)
//| {
TEST_F!(SerializerTest, usesVectors, |this| {
//|     auto const expected = std::vector<std::string>{ "apple", "ball", "cat" };
    let expected: Vec<Vec<u8>> = vec![b"apple".to_vec(), b"ball".to_vec(), b"cat".to_vec()];
//|     auto const var = Converters::serialize(expected);
    let var = Converters::serialize(&expected);
//|
//|     auto const* const l = var.get_if<tr_variant::Vector>();
    let l = var.get_if__2::<tr_variant__Vector>();
//|     ASSERT_NE(l, nullptr);
    ASSERT_TRUE!(l.is_some());
//|     ASSERT_EQ(std::size(*l), 3U);
    ASSERT_EQ!(l.unwrap().len(), 3usize);
//|     EXPECT_EQ((*l)[0].value_if<std::string_view>().value_or(""sv), "apple"sv);
    EXPECT_EQ!(l.unwrap()[0].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("apple"));
//|     EXPECT_EQ((*l)[1].value_if<std::string_view>().value_or(""sv), "ball"sv);
    EXPECT_EQ!(l.unwrap()[1].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("ball"));
//|     EXPECT_EQ((*l)[2].value_if<std::string_view>().value_or(""sv), "cat"sv);
    EXPECT_EQ!(l.unwrap()[2].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("cat"));
//|
//|     auto actual = decltype(expected){};
    let mut actual: Vec<Vec<u8>> = Vec::new();
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, expected);
    EXPECT_EQ!(actual, expected);
//| }
});
//|
//| TEST_F(SerializerTest, usesVectorsOfCustom)
//| {
TEST_F!(SerializerTest, usesVectorsOfCustom, |this| {
//|     registerRectConverter();
    registerRectConverter();
//|
//|     auto const expected = std::vector<Rect>{ { 1, 2, 3, 4 }, { 10, 20, 640, 480 } };
    let expected: Vec<Rect> = vec![Rect { x: 1, y: 2, width: 3, height: 4 }, Rect { x: 10, y: 20, width: 640, height: 480 }];
//|     auto const var = Converters::serialize(expected);
    let var = Converters::serialize(&expected);
//|
//|     auto actual = decltype(expected){};
    let mut actual: Vec<Rect> = Vec::new();
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, expected);
    EXPECT_EQ!(actual, expected);
//| }
});
//|
//| TEST_F(SerializerTest, usesNestedVectors)
//| {
TEST_F!(SerializerTest, usesNestedVectors, |this| {
//|     auto const expected = std::vector<std::vector<std::string>>{ { "a", "b" }, { "c" } };
    let expected: Vec<Vec<Vec<u8>>> = vec![vec![b"a".to_vec(), b"b".to_vec()], vec![b"c".to_vec()]];
//|     auto const var = Converters::serialize(expected);
    let var = Converters::serialize(&expected);
//|
//|     auto const* const outer = var.get_if<tr_variant::Vector>();
    let outer = var.get_if__2::<tr_variant__Vector>();
//|     ASSERT_NE(outer, nullptr);
    ASSERT_TRUE!(outer.is_some());
//|     ASSERT_EQ(std::size(*outer), 2U);
    ASSERT_EQ!(outer.unwrap().len(), 2usize);
//|
//|     auto const* const inner0 = (*outer)[0].get_if<tr_variant::Vector>();
    let inner0 = outer.unwrap()[0].get_if__2::<tr_variant__Vector>();
//|     ASSERT_NE(inner0, nullptr);
    ASSERT_TRUE!(inner0.is_some());
//|     ASSERT_EQ(std::size(*inner0), 2U);
    ASSERT_EQ!(inner0.unwrap().len(), 2usize);
//|     EXPECT_EQ((*inner0)[0].value_if<std::string_view>().value_or(""sv), "a"sv);
    EXPECT_EQ!(inner0.unwrap()[0].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("a"));
//|     EXPECT_EQ((*inner0)[1].value_if<std::string_view>().value_or(""sv), "b"sv);
    EXPECT_EQ!(inner0.unwrap()[1].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("b"));
//|
//|     auto const* const inner1 = (*outer)[1].get_if<tr_variant::Vector>();
    let inner1 = outer.unwrap()[1].get_if__2::<tr_variant__Vector>();
//|     ASSERT_NE(inner1, nullptr);
    ASSERT_TRUE!(inner1.is_some());
//|     ASSERT_EQ(std::size(*inner1), 1U);
    ASSERT_EQ!(inner1.unwrap().len(), 1usize);
//|     EXPECT_EQ((*inner1)[0].value_if<std::string_view>().value_or(""sv), "c"sv);
    EXPECT_EQ!(inner1.unwrap()[0].value_if__2::<&[u8]>().unwrap_or(&b""[..]), sv!("c"));
//|
//|     auto actual = decltype(expected){};
    let mut actual: Vec<Vec<Vec<u8>>> = Vec::new();
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, expected);
    EXPECT_EQ!(actual, expected);
//| }
});
//|
//| TEST_F(SerializerTest, vectorRejectsWrongType)
//| {
TEST_F!(SerializerTest, vectorRejectsWrongType, |this| {
//|     auto const var = tr_variant{ true };
    let var = tr_variant::new__2(true);
//|     auto out = std::vector<std::string>{ "keep" };
    let mut out: Vec<Vec<u8>> = vec![b"keep".to_vec()];
//|     EXPECT_FALSE(Converters::deserialize(var, &out));
    EXPECT_FALSE!(Converters::deserialize(&var, &mut out));
//|     EXPECT_EQ(out, (std::vector<std::string>{ "keep" }));
    EXPECT_EQ!(out, vec![b"keep".to_vec()]);
//| }
});
//|
//| TEST_F(SerializerTest, vectorIsNondestructiveOnPartialFailure)
//| {
TEST_F!(SerializerTest, vectorIsNondestructiveOnPartialFailure, |this| {
//|     auto list = tr_variant::Vector{};
    let mut list = tr_variant__Vector::new();
//|     list.reserve(3U);
    list.reserve(3usize);
//|     list.emplace_back("ok"sv);
    list.push(tr_variant::new__2(sv!("ok")));
//|     list.emplace_back(nullptr);
    list.push(tr_variant::new__2(shim::nullptr_t));
//|     list.emplace_back("ok"sv);
    list.push(tr_variant::new__2(sv!("ok")));
//|
//|     auto const var = tr_variant{ std::move(list) };
    let var = tr_variant::new__2(list);
//|     auto out = std::vector<std::string>{ "keep" };
    let mut out: Vec<Vec<u8>> = vec![b"keep".to_vec()];
//|     EXPECT_FALSE(Converters::deserialize(var, &out));
    EXPECT_FALSE!(Converters::deserialize(&var, &mut out));
//|     EXPECT_EQ(out, (std::vector<std::string>{ "keep" }));
    EXPECT_EQ!(out, vec![b"keep".to_vec()]);
//| }
});
//|
//| TEST_F(SerializerTest, usesOptional)
//| {
TEST_F!(SerializerTest, usesOptional, |this| {
//|     auto const expected = std::optional{ "apple"s };
    let expected: Option<Vec<u8>> = Some(b"apple".to_vec());
//|     auto const var = Converters::serialize(expected);
    let var = Converters::serialize(&expected);
//|
//|     auto const sv = var.value_if<std::string_view>();
    let sv = var.value_if__2::<&[u8]>();
//|     ASSERT_EQ(sv, "apple"sv);
    ASSERT_EQ!(sv, Some(sv!("apple")));
//|
//|     auto actual = decltype(expected){};
    let mut actual: Option<Vec<u8>> = None;
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, expected);
    EXPECT_EQ!(actual, expected);
//| }
});
//|
//| TEST_F(SerializerTest, usesNullOptional)
//| {
TEST_F!(SerializerTest, usesNullOptional, |this| {
//|     auto const expected = std::optional<std::string>{};
    let expected: Option<Vec<u8>> = None;
//|     auto const var = Converters::serialize(expected);
    let var = Converters::serialize(&expected);
//|
//|     auto const sv = var.value_if<std::string_view>();
    let sv = var.value_if__2::<&[u8]>();
//|     ASSERT_FALSE(sv);
    ASSERT_FALSE!(sv.is_some());
//|
//|     auto actual = decltype(expected){ "discard"s };
    let mut actual: Option<Vec<u8>> = Some(b"discard".to_vec());
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, expected);
    EXPECT_EQ!(actual, expected);
//| }
});
//|
//| TEST_F(SerializerTest, usesOptionalOfCustom)
//| {
TEST_F!(SerializerTest, usesOptionalOfCustom, |this| {
//|     registerRectConverter();
    registerRectConverter();
//|
//|     constexpr auto Expected = std::optional{ Rect{ 1, 2, 3, 4 } };
    let Expected: Option<Rect> = Some(Rect { x: 1, y: 2, width: 3, height: 4 });
//|     auto const var = Converters::serialize(Expected);
    let var = Converters::serialize(&Expected);
//|
//|     auto actual = decltype(Expected){};
    let mut actual: Option<Rect> = None;
//|     EXPECT_TRUE(Converters::deserialize(var, &actual));
    EXPECT_TRUE!(Converters::deserialize(&var, &mut actual));
//|     EXPECT_EQ(actual, Expected);
    EXPECT_EQ!(actual, Expected);
//| }
});
//|
//| TEST_F(SerializerTest, optionalRejectsWrongType)
//| {
TEST_F!(SerializerTest, optionalRejectsWrongType, |this| {
//|     auto const var = tr_variant{ true };
    let var = tr_variant::new__2(true);
//|     auto out = std::optional{ "keep"s };
    let mut out: Option<Vec<u8>> = Some(b"keep".to_vec());
//|     EXPECT_FALSE(Converters::deserialize(var, &out));
    EXPECT_FALSE!(Converters::deserialize(&var, &mut out));
//|     EXPECT_EQ(out, "keep"s);
    EXPECT_EQ!(out, Some(b"keep".to_vec()));
//| }
});
//|
//| // ---
//|
//| using libtransmission::serializer::Field;
// [no-equivalent: using-declaration; name imported by use crate::serializer::*]
//| using libtransmission::serializer::load;
// [no-equivalent: using-declaration; name imported by use crate::serializer::*]
//| using libtransmission::serializer::save;
// [no-equivalent: using-declaration; name imported by use crate::serializer::*]
//|
//| struct Endpoint
//| {
//|     std::string address;
// [no-equivalent: field; see struct Endpoint below]
//|     tr_port port;
// [no-equivalent: field; see struct Endpoint below]
//|
//|     static constexpr auto Fields = std::tuple{
//|         Field<&Endpoint::address>{ TR_KEY_address },
//|         Field<&Endpoint::port>{ TR_KEY_port },
//|     };
// [gap: constexpr Field(Key) is not const in Rust; the Fields tuple is written as struct literals]
impl Endpoint {
    pub const Fields: (Field<Endpoint__address>, Field<Endpoint__port>) = (
        Field { key: TR_KEY_address, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_port, _phantom: std::marker::PhantomData },
    );
}
//|
//|     [[nodiscard]] bool operator==(Endpoint const& that) const noexcept
//|     {
impl Endpoint {
    pub fn operator_eq(&self, that: &Endpoint) -> bool {
//|         return address == that.address && port == that.port;
        return self.address == that.address && self.port == that.port;
//|     }
    }
}
//|
//|     // C++17 requires explicit operator!=; C++20 would auto-generate from operator==
//|     [[nodiscard]] bool operator!=(Endpoint const& that) const noexcept
//|     {
impl Endpoint {
    pub fn operator_ne(&self, that: &Endpoint) -> bool {
//|         return !(*this == that);
        return !self.operator_eq(that);
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Debug)]
struct Endpoint {
    pub address: Vec<u8>,
    pub port: tr_port,
}
impl Endpoint {
    pub fn new() -> Self {
        let mut this = Self { address: Vec::new(), port: tr_port::new() };
        this
    }
}
impl Default for Endpoint {
    fn default() -> Self {
        Self::new()
    }
}
impl PartialEq for Endpoint {
    fn eq(&self, other: &Endpoint) -> bool {
        self.operator_eq(other)
    }
}
// [gap: pointer-to-member template argument &Endpoint::address; a marker type stands for it (serializer.rs Field__MemberPtr)]
struct Endpoint__address;
impl Field__MemberPtr for Endpoint__address {
    type Owner = Endpoint;
    type T = Vec<u8>;
    fn member(owner: &Endpoint) -> &Vec<u8> {
        &owner.address
    }
    fn member_mut(owner: &mut Endpoint) -> &mut Vec<u8> {
        &mut owner.address
    }
}
// [gap: pointer-to-member template argument &Endpoint::port; a marker type stands for it (serializer.rs Field__MemberPtr)]
struct Endpoint__port;
impl Field__MemberPtr for Endpoint__port {
    type Owner = Endpoint;
    type T = tr_port;
    fn member(owner: &Endpoint) -> &tr_port {
        &owner.port
    }
    fn member_mut(owner: &mut Endpoint) -> &mut tr_port {
        &mut owner.port
    }
}
//|
//| TEST_F(SerializerTest, fieldSaveLoad)
//| {
TEST_F!(SerializerTest, fieldSaveLoad, |this| {
//|     auto const expected = Endpoint{ "localhost", tr_port::from_host(51413) };
    let expected = Endpoint { address: b"localhost".to_vec(), port: tr_port::from_host(51413) };
//|
//|     // Save to variant
//|     auto constexpr Expected = R"({"address":"localhost","port":51413})"sv;
    let Expected: &[u8] = sv!("{\"address\":\"localhost\",\"port\":51413}");
//|     auto const var = tr_variant{ save(expected, Endpoint::Fields) };
    let var = tr_variant::new__2(save(&expected, &Endpoint::Fields));
//|     EXPECT_EQ(Expected, tr_variant_serde::json().compact().to_string(var));
    EXPECT_EQ!(Expected, tr_variant_serde::json().compact().to_string(&var));
//|
//|     // Load back into a new instance
//|     auto actual = Endpoint{};
    let mut actual = Endpoint::new();
//|     EXPECT_NE(actual, expected);
    EXPECT_NE!(actual, expected);
//|     load(actual, Endpoint::Fields, var);
    load(&mut actual, &Endpoint::Fields, &var);
//|     EXPECT_EQ(actual, expected);
    EXPECT_EQ!(actual, expected);
//| }
});
//|
//| TEST_F(SerializerTest, fieldLoadIgnoresMissingKeys)
//| {
TEST_F!(SerializerTest, fieldLoadIgnoresMissingKeys, |this| {
//|     auto endpoint = Endpoint{ "default", tr_port::from_host(9999) };
    let mut endpoint = Endpoint { address: b"default".to_vec(), port: tr_port::from_host(9999) };
//|     auto const original = endpoint;
    let original = endpoint.clone();
//|
//|     load(endpoint, Endpoint::Fields, tr_variant::make_map());
    load(&mut endpoint, &Endpoint::Fields, &tr_variant::make_map(0));
//|
//|     // Should remain unchanged
//|     EXPECT_EQ(original, endpoint);
    EXPECT_EQ!(original, endpoint);
//| }
});
//|
//| TEST_F(SerializerTest, fieldLoadIgnoresNonMap)
//| {
TEST_F!(SerializerTest, fieldLoadIgnoresNonMap, |this| {
//|     auto endpoint = Endpoint{ "default", tr_port::from_host(9999) };
    let mut endpoint = Endpoint { address: b"default".to_vec(), port: tr_port::from_host(9999) };
//|     auto const original = endpoint;
    let original = endpoint.clone();
//|
//|     load(endpoint, Endpoint::Fields, tr_variant{ 42 });
    load(&mut endpoint, &Endpoint::Fields, &tr_variant::new__2(42));
//|
//|     // Should remain unchanged
//|     EXPECT_EQ(original, endpoint);
    EXPECT_EQ!(original, endpoint);
//| }
});
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]

// BUG-19 (SER-B10) GR: integer converters of settings and RPC `session-set` must reject out-of-range input and keep the old value
// (before the fix `-1` became usize::MAX/u64::MAX, port 65537 became 1, mode 65536+18 became 18).
const BUG19_CANDIDATES: [i64; 8] = [-1, 256, 65536, 65537, (1i64 << 32) + 7, -(1i64 << 33), i64::MAX, i64::MIN];

fn bug19_rejects<T: Converters__Dispatch + Clone + std::fmt::Debug + PartialEq>(name: &str, init: T, lo: i64, hi: i64) {
    for v in BUG19_CANDIDATES {
        if v >= lo && v <= hi {
            continue;
        }
        let var = tr_variant::new__2(v);
        let mut out = init.clone();
        assert!(!Converters::deserialize(&var, &mut out), "{name}: {v} must be rejected");
        assert_eq!(out, init, "{name}: {v} must leave the target unchanged");
    }
}

TEST_F!(SerializerTest, Bug19IntegerConvertersRejectOutOfRange, |this| {
    bug19_rejects::<usize>("usize", 7usize, 0, i64::MAX);
    bug19_rejects::<u64>("u64", 7u64, 0, i64::MAX);
    bug19_rejects::<u16>("tr_mode_t", 0o22u16, 0, 65535);
    bug19_rejects::<crate::open_files::tr_open_files__Preallocation>("preallocation", crate::open_files::tr_open_files__Preallocation::Sparse, 0, 255);
    // the port converter: compare through the host value
    for v in BUG19_CANDIDATES {
        if (0..=65535).contains(&v) {
            continue;
        }
        let var = tr_variant::new__2(v);
        let mut out = tr_port::from_host(9999);
        assert!(!Converters::deserialize(&var, &mut out), "port: {v} must be rejected");
        assert_eq!(out.host(), 9999, "port: {v} must leave the target unchanged");
    }
    let mut port = tr_port::from_host(9999);
    assert!(Converters::deserialize(&tr_variant::new__2(65535), &mut port));
    assert_eq!(port.host(), 65535);
    // an octal text mode above 16 bits
    let var = tr_variant::new__2(sv!("1000022"));
    let mut mode = 0o22u16;
    assert!(!Converters::deserialize(&var, &mut mode));
    assert_eq!(mode, 0o22);
    // diffserv is an i32
    for v in [(1i64 << 32) + 7, -(1i64 << 33), i64::MAX, i64::MIN] {
        let mut out = tr_diffserv_t::new__2(4);
        assert!(!Converters::deserialize(&tr_variant::new__2(v), &mut out), "diffserv: {v} must be rejected");
        assert_eq!(out.toString(), tr_diffserv_t::new__2(4).toString(), "diffserv: {v} must leave the target unchanged");
    }
});

// BUG-15b (SER-B9) GR/GM: the converter storage is shared by every thread. 8 threads serialize and deserialize (a
// registered type and a builtin) while one more thread keeps registering the converter of that type (`Converters::add`).
// Before the fix every lookup handed out an aliasing `&'static mut` to the storage outside any lock (a data race).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bug15bPoint {
    x: i64,
}
impl Converters__Dispatch for Bug15bPoint {}

fn bug15b_to_point(src: &tr_variant, tgt: &mut Bug15bPoint) -> bool {
    match src.value_if__2::<i64>() {
        Some(x) => {
            *tgt = Bug15bPoint { x };
            true
        }
        None => false,
    }
}

fn bug15b_from_point(p: &Bug15bPoint) -> tr_variant {
    tr_variant::new__2(p.x)
}

#[test]
fn bug15b_converters_8_threads() {
    Converters::ensure_default_converters();
    Converters::add::<Bug15bPoint>(Some(bug15b_to_point), Some(bug15b_from_point));
    const ROUNDS: i64 = 8;
    std::thread::scope(|s| {
        s.spawn(|| {
            for _ in 0..ROUNDS {
                Converters::add::<Bug15bPoint>(Some(bug15b_to_point), Some(bug15b_from_point));
            }
        });
        for t in 0..8i64 {
            s.spawn(move || {
                for i in 0..ROUNDS {
                    let p = Bug15bPoint { x: t * 100 + i };
                    let var = Converters::serialize(&p);
                    let mut out = Bug15bPoint::default();
                    assert!(Converters::deserialize(&var, &mut out));
                    assert_eq!(out, p);
                    let mut n = 0i64;
                    assert!(Converters::deserialize(&Converters::serialize(&(t + i)), &mut n));
                    assert_eq!(n, t + i);
                }
            });
        }
    });
}
