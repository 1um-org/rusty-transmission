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
impl Convert for Rect {}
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

fn bug19_rejects<T: Convert + Clone + std::fmt::Debug + PartialEq>(name: &str, init: T, lo: i64, hi: i64) {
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
impl Convert for Bug15bPoint {}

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

// RW-06 golden tests: pin the behaviour of the serializer before its rewrite (settings round trips as serialized JSON
// bytes, every enum converter both ways, the custom-converter registry and the container converters). They must pass
// unchanged on the base and after the rewrite.
mod rw06_golden {
    use super::*;
    use crate::log::*;
    use crate::shim::milliseconds;
    use crate::open_files::*;
    use crate::peer_io::*;
    use crate::rpc_server::*;
    use crate::session::*;
    use crate::session_alt_speeds::*;
    use crate::transmission::*;
    use std::collections::{BTreeSet, LinkedList, VecDeque};

    fn json(v: &tr_variant) -> String {
        let mut serde = tr_variant_serde::json();
        serde.compact();
        String::from_utf8_lossy(&serde.to_string(v)).into_owned()
    }

    fn check(name: &str, actual: &str, golden: &str) {
        assert!(actual == golden, "{name}: golden mismatch, actual text follows\n<<<\n{actual}>>>\n");
    }

    fn map_of(entries: Vec<(tr_quark, tr_variant)>) -> tr_variant {
        let mut map = tr_variant__Map::new();
        for (k, v) in entries {
            map.insert_or_assign(k, v);
        }
        tr_variant::new__2(map)
    }

    fn vlist(items: Vec<tr_variant>) -> tr_variant {
        tr_variant::new__2(items)
    }

    fn s(text: &str) -> tr_variant {
        tr_variant::new__2(text.as_bytes().to_vec())
    }

    #[test]
    fn rw06_golden_session_settings_roundtrip() {
        Converters::ensure_default_converters();
        let mut out = String::new();
        let defaults = tr_session__Settings::new();
        out += &format!("defaults: {}\n", json(&tr_variant::new__2(defaults.save())));

        let stress = map_of(vec![
            (TR_KEY_encryption, s("  REQUIRED ")),
            (TR_KEY_message_level, s("Debug")),
            (TR_KEY_preallocation, s("FULL")),
            (TR_KEY_torrent_added_verify_mode, s("full")),
            (TR_KEY_preferred_transports, vlist(vec![s("tcp"), s("utp")])),
            (TR_KEY_peer_port, tr_variant::new__2(65537)),
            (TR_KEY_peer_socket_diffserv, s("af11")),
            (TR_KEY_cache_size_mib, tr_variant::new__2(-1)),
            (TR_KEY_download_dir, s("/srv/dl")),
            (TR_KEY_ratio_limit, tr_variant::new__2(2.5f64)),
            (TR_KEY_dht_enabled, tr_variant::new__2(false)),
            (TR_KEY_seed_queue_size, tr_variant::new__2(17)),
            (TR_KEY_sleep_per_seconds_during_verify, tr_variant::new__2(250)),
            (TR_KEY_umask, s("0027")),
            (TR_KEY_incomplete_dir, tr_variant::new__2(7)),
            (TR_KEY_speed_limit_down, tr_variant::new__2(1500)),
        ]);
        let mut loaded = tr_session__Settings::new();
        loaded.load(&stress);
        let saved = tr_variant::new__2(loaded.save());
        out += &format!("stress: {}\n", json(&saved));
        let mut again = tr_session__Settings::new();
        again.load(&saved);
        let saved2 = tr_variant::new__2(again.save());
        out += &format!("roundtrip_equal: {}\n", json(&saved) == json(&saved2));

        let ints = map_of(vec![
            (TR_KEY_encryption, tr_variant::new__2(1)),
            (TR_KEY_message_level, tr_variant::new__2(6)),
            (TR_KEY_preallocation, tr_variant::new__2(2)),
            (TR_KEY_torrent_added_verify_mode, tr_variant::new__2(1)),
            (TR_KEY_preferred_transports, s("tcp")),
            (TR_KEY_peer_socket_diffserv, tr_variant::new__2(0x28)),
            (TR_KEY_umask, tr_variant::new__2(18)),
        ]);
        let mut loaded = tr_session__Settings::new();
        loaded.load(&ints);
        out += &format!("ints: {}\n", json(&tr_variant::new__2(loaded.save())));

        let bad = map_of(vec![
            (TR_KEY_encryption, s("bogus")),
            (TR_KEY_message_level, tr_variant::new__2(true)),
            (TR_KEY_preallocation, tr_variant::new__2(9)),
            (TR_KEY_torrent_added_verify_mode, s("slow")),
            (TR_KEY_preferred_transports, vlist(vec![s("tcp"), s("tcp")])),
            (TR_KEY_peer_port, s("80")),
            (TR_KEY_peer_socket_diffserv, tr_variant::new__2(i64::MAX)),
            (TR_KEY_umask, tr_variant::new__2(70000)),
        ]);
        let mut loaded = tr_session__Settings::new();
        loaded.load(&bad);
        out += &format!("bad: {}\n", json(&tr_variant::new__2(loaded.save())));

        // not a map: a no-op
        let mut loaded = tr_session__Settings::new();
        loaded.load(&tr_variant::new__2(42));
        out += &format!("notmap: {}\n", json(&tr_variant::new__2(loaded.save())));
        // the default download dir depends on the environment (HOME)
        let dl = String::from_utf8_lossy(&defaults.download_dir).into_owned();
        let out = out.replace(&format!("\"{dl}\""), "\"<DLDIR>\"");
        check("session settings", &out, GOLDEN_SESSION);
    }

    #[test]
    fn rw06_golden_rpc_and_alt_speed_settings_roundtrip() {
        Converters::ensure_default_converters();
        let mut out = String::new();
        let rpc = tr_rpc_server__Settings::new();
        out += &format!("rpc defaults: {}\n", json(&tr_variant::new__2(rpc.save())));
        let src = map_of(vec![
            (TR_KEY_rpc_socket_mode, s("0755")),
            (TR_KEY_rpc_port, tr_variant::new__2(9092)),
            (TR_KEY_rpc_enabled, tr_variant::new__2(true)),
            (TR_KEY_rpc_url, s("/x/")),
            (TR_KEY_rpc_username, s("bob")),
            (TR_KEY_anti_brute_force_threshold, tr_variant::new__2(3)),
            (TR_KEY_rpc_whitelist, s("1.2.3.4")),
        ]);
        let mut loaded = tr_rpc_server__Settings::new();
        loaded.load(&src);
        out += &format!("rpc loaded: {}\n", json(&tr_variant::new__2(loaded.save())));
        let src = map_of(vec![
            (TR_KEY_rpc_socket_mode, tr_variant::new__2(65536 + 18)),
            (TR_KEY_rpc_port, tr_variant::new__2(70000)),
            (TR_KEY_anti_brute_force_threshold, tr_variant::new__2(-4)),
        ]);
        let mut loaded = tr_rpc_server__Settings::new();
        loaded.load(&src);
        out += &format!("rpc rejected: {}\n", json(&tr_variant::new__2(loaded.save())));

        let alt = tr_session_alt_speeds__Settings::new();
        out += &format!("alt defaults: {}\n", json(&tr_variant::new__2(alt.save())));
        let src = map_of(vec![
            (TR_KEY_alt_speed_enabled, tr_variant::new__2(true)),
            (TR_KEY_alt_speed_up, tr_variant::new__2(77)),
            (TR_KEY_alt_speed_down, tr_variant::new__2(-1)),
            (TR_KEY_alt_speed_time_enabled, tr_variant::new__2(true)),
            (TR_KEY_alt_speed_time_day, tr_variant::new__2(62)),
            (TR_KEY_alt_speed_time_begin, tr_variant::new__2(480)),
            (TR_KEY_alt_speed_time_end, tr_variant::new__2(1020)),
        ]);
        let mut loaded = tr_session_alt_speeds__Settings::new();
        loaded.load(&src);
        out += &format!("alt loaded: {}\n", json(&tr_variant::new__2(loaded.save())));
        check("rpc and alt speed settings", &out, GOLDEN_RPC_ALT);
    }

    // one line per input and per saved value, for the five table enums, mode_t, port, diffserv, msec and the scalars
    fn inputs() -> Vec<(String, tr_variant)> {
        let mut v: Vec<(String, tr_variant)> = Vec::new();
        for t in [
            "", "bogus", "required", "  Required ", "PREFERRED", "allowed", "off", "none", "fast", "sparse", "Full", "critical", "debug", "error",
            "info", "trace", "warn", " WARN\t", "utp", "TCP", " tcp ", "0", "1", "0755", "0027", "1000022", "cs1", "af11", "lowcost",
        ] {
            v.push((format!("str {t:?}"), s(t)));
        }
        for i in [i64::MIN, -129, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 18, 127, 128, 255, 256, 300, 65535, 65536, 65537, i64::MAX] {
            v.push((format!("int {i}"), tr_variant::new__2(i)));
        }
        v.push(("bool true".into(), tr_variant::new__2(true)));
        v.push(("real 1.5".into(), tr_variant::new__2(1.5f64)));
        v.push(("null".into(), tr_variant::new__2(shim::nullptr_t)));
        v.push(("empty".into(), tr_variant::new()));
        v.push(("list".into(), vlist(vec![tr_variant::new__2(1)])));
        v.push(("map".into(), map_of(vec![])));
        v
    }

    fn load_line<T: Convert + Clone, F: Fn(&T) -> String>(out: &mut String, name: &str, init: T, show: F) {
        for (label, v) in inputs() {
            let mut t = init.clone();
            let ok = Converters::deserialize(&v, &mut t);
            *out += &format!("{name} load {label}: {ok} {}\n", show(&t));
        }
    }

    #[test]
    fn rw06_golden_enum_and_scalar_converter_tables() {
        Converters::ensure_default_converters();
        let mut out = String::new();
        load_line(&mut out, "encryption", tr_encryption_mode(99), |t| t.0.to_string());
        load_line(&mut out, "log_level", tr_log_level(99), |t| t.0.to_string());
        load_line(&mut out, "preallocation", tr_open_files__Preallocation(99), |t| t.0.to_string());
        load_line(&mut out, "verify_mode", tr_verify_added_mode(99), |t| t.0.to_string());
        load_line(&mut out, "transports", vec![tr_preferred_transport(7)], |t| format!("{:?}", t.iter().map(|x| x.0).collect::<Vec<_>>()));
        load_line(&mut out, "diffserv", tr_diffserv_t::new__2(77), |t| String::from_utf8_lossy(&t.toString()).into_owned());
        load_line(&mut out, "mode_t", 0o77u16, |t| t.to_string());
        load_line(&mut out, "port", tr_port::from_host(4242), |t| t.host().to_string());
        load_line(&mut out, "msec", milliseconds(31), |t| t.count().to_string());
        load_line(&mut out, "usize", 31usize, |t| t.to_string());
        load_line(&mut out, "u64", 31u64, |t| t.to_string());
        load_line(&mut out, "i64", 31i64, |t| t.to_string());
        load_line(&mut out, "f64", 31.5f64, |t| t.to_string());
        load_line(&mut out, "bool", false, |t| t.to_string());
        load_line(&mut out, "string", b"keep".to_vec(), |t| String::from_utf8_lossy(t).into_owned());
        load_line(&mut out, "u8 (never registered)", 31u8, |t| t.to_string());

        let kinds = |v: &tr_variant| format!("{} idx={}", json(v), v.index());
        for i in (0..=10u8).chain([255]) {
            out += &format!("save encryption {i}: {}\n", kinds(&Converters::serialize(&tr_encryption_mode(i))));
            out += &format!("save log_level {i}: {}\n", kinds(&Converters::serialize(&tr_log_level(i))));
            out += &format!("save preallocation {i}: {}\n", kinds(&Converters::serialize(&tr_open_files__Preallocation(i))));
            out += &format!("save verify_mode {i}: {}\n", kinds(&Converters::serialize(&tr_verify_added_mode(i))));
            out += &format!("save transports [{i}]: {}\n", kinds(&Converters::serialize(&vec![tr_preferred_transport(i)])));
            out += &format!("save diffserv {i}: {}\n", kinds(&Converters::serialize(&tr_diffserv_t::new__2(i as i32 * 4))));
        }
        out += &format!("save transports []: {}\n", kinds(&Converters::serialize(&Vec::<tr_preferred_transport>::new())));
        out += &format!("save transports [1,0]: {}\n", kinds(&Converters::serialize(&vec![TR_PREFER_TCP, TR_PREFER_UTP])));
        for m in [0u16, 0o22, 0o755, 0o777, 0o1000, 65535] {
            out += &format!("save mode_t {m}: {}\n", kinds(&Converters::serialize(&m)));
        }
        for p in [0u16, 1, 51413, 65535] {
            out += &format!("save port {p}: {}\n", kinds(&Converters::serialize(&tr_port::from_host(p))));
        }
        out += &format!("save msec: {}\n", kinds(&Converters::serialize(&milliseconds(-5))));
        out += &format!("save usize: {}\n", kinds(&Converters::serialize(&usize::MAX)));
        out += &format!("save u64: {}\n", kinds(&Converters::serialize(&u64::MAX)));
        out += &format!("save u64 small: {}\n", kinds(&Converters::serialize(&12u64)));
        out += &format!("save i64: {}\n", kinds(&Converters::serialize(&i64::MIN)));
        out += &format!("save f64: {}\n", kinds(&Converters::serialize(&0.25f64)));
        out += &format!("save bool: {}\n", kinds(&Converters::serialize(&true)));
        out += &format!("save string: {}\n", kinds(&Converters::serialize(&b"hi".to_vec())));
        out += &format!("save u8 (never registered): {}\n", kinds(&Converters::serialize(&5u8)));
        check("enum and scalar tables", &out, GOLDEN_TABLES);
    }

    // a custom converter added at run time is consulted first; none registered falls back to the built-in chain
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    struct Pt(i64);
    impl Convert for Pt {}
    fn pt_load(src: &tr_variant, tgt: &mut Pt) -> bool {
        match src.value_if__2::<i64>() {
            Some(x) => {
                *tgt = Pt(x);
                true
            }
            None => false,
        }
    }
    fn pt_save(p: &Pt) -> tr_variant {
        tr_variant::new__2(p.0)
    }
    fn pt_load_neg(src: &tr_variant, tgt: &mut Pt) -> bool {
        match src.value_if__2::<i64>() {
            Some(x) => {
                *tgt = Pt(-x);
                true
            }
            None => false,
        }
    }
    fn pt_save_str(p: &Pt) -> tr_variant {
        tr_variant::new__2(format!("pt{}", p.0).into_bytes())
    }

    #[allow(dead_code)]
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Unreg(i64);
    impl Convert for Unreg {}

    #[test]
    fn rw06_golden_custom_converter_registry() {
        Converters::ensure_default_converters();
        // never registered: the error branch (an empty variant, false, target unchanged)
        let v = Converters::serialize(&Unreg(3));
        assert!(!v.has_value());
        let mut u = Unreg(9);
        assert!(!Converters::deserialize(&tr_variant::new__2(1), &mut u));
        assert_eq!(u, Unreg(9));

        // add: both
        Converters::add::<Pt>(Some(pt_load), Some(pt_save));
        assert_eq!(json(&Converters::serialize(&Pt(4))), "4");
        let mut p = Pt(0);
        assert!(Converters::deserialize(&tr_variant::new__2(5), &mut p));
        assert_eq!(p, Pt(5));
        assert!(!Converters::deserialize(&s("x"), &mut p));
        assert_eq!(p, Pt(5));
        // add again: the last registration wins
        Converters::add::<Pt>(Some(pt_load_neg), Some(pt_save_str));
        assert_eq!(json(&Converters::serialize(&Pt(4))), "\"pt4\"");
        assert!(Converters::deserialize(&tr_variant::new__2(5), &mut p));
        assert_eq!(p, Pt(-5));
        // only a serializer: the deserializer falls back to the error branch
        Converters::add::<Pt>(None, Some(pt_save));
        assert_eq!(json(&Converters::serialize(&Pt(6))), "6");
        let mut p = Pt(1);
        assert!(!Converters::deserialize(&tr_variant::new__2(5), &mut p));
        assert_eq!(p, Pt(1));
        // only a deserializer
        Converters::add::<Pt>(Some(pt_load), None);
        assert!(!Converters::serialize(&Pt(6)).has_value());
        assert!(Converters::deserialize(&tr_variant::new__2(8), &mut p));
        assert_eq!(p, Pt(8));
        // none: back to the error branch
        Converters::add::<Pt>(None, None);
        assert!(!Converters::serialize(&Pt(6)).has_value());
        assert!(!Converters::deserialize(&tr_variant::new__2(8), &mut p));
        assert_eq!(p, Pt(8));
    }

    fn arr_load(_: &tr_variant, t: &mut [bool; 7]) -> bool {
        *t = [true; 7];
        true
    }
    fn arr_save(_: &[bool; 7]) -> tr_variant {
        tr_variant::new__2(77)
    }

    // `Converters::add` on a built-in type. The registry is global (keyed by TypeId) and the tests run on parallel
    // threads, so this uses `bool`, whose slot is only ever set back to "none" (the state every other test
    // sees), and `[bool; 7]`, a built-in (const generic array) type no other test or code path converts. A
    // custom converter of a widely used type (u64, tr_port, ...) would race with the settings tests.
    #[test]
    fn rw06_golden_add_on_builtin_type() {
        // add::<bool>(None, None) leaves the built-in in charge
        Converters::add::<bool>(None, None);
        assert_eq!(json(&Converters::serialize(&true)), "true");
        let mut b = false;
        assert!(Converters::deserialize(&tr_variant::new__2(true), &mut b));
        assert!(b);
        assert!(!Converters::deserialize(&s("x"), &mut b));
        assert!(b);

        // before any registration the array is converted by the built-in
        let mut a = [false; 7];
        assert_eq!(json(&Converters::serialize(&a)), "[false,false,false,false,false,false,false]");
        // a custom converter wins over the built-in ...
        Converters::add::<[bool; 7]>(Some(arr_load), Some(arr_save));
        assert_eq!(json(&Converters::serialize(&a)), "77");
        assert!(Converters::deserialize(&tr_variant::new__2(0), &mut a));
        assert_eq!(a, [true; 7]);
        // ... and add(None, None) gives the built-in back (also restores the registry for other tests)
        Converters::add::<[bool; 7]>(None, None);
        assert_eq!(json(&Converters::serialize(&a)), "[true,true,true,true,true,true,true]");
        a = [false; 7];
        assert!(!Converters::deserialize(&tr_variant::new__2(0), &mut a));
        assert_eq!(a, [false; 7]);
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    struct Pc(i64);
    impl Convert for Pc {}
    fn pc_load(src: &tr_variant, tgt: &mut Pc) -> bool {
        match src.value_if__2::<i64>() {
            Some(x) if x != 13 => {
                *tgt = Pc(x);
                true
            }
            _ => false,
        }
    }
    fn pc_save(p: &Pc) -> tr_variant {
        tr_variant::new__2(p.0)
    }

    #[test]
    fn rw06_golden_container_converters() {
        Converters::ensure_default_converters();
        Converters::add::<Pc>(Some(pc_load), Some(pc_save));
        let ints = |xs: &[i64]| vlist(xs.iter().map(|x| tr_variant::new__2(*x)).collect());
        let mut out = String::new();

        let v: Vec<Pc> = vec![Pc(3), Pc(1), Pc(3)];
        out += &format!("vec save {}\n", json(&Converters::serialize(&v)));
        let mut t = vec![Pc(99)];
        out += &format!("vec load ok={} {:?}\n", Converters::deserialize(&ints(&[5, 6]), &mut t), t);
        out += &format!("vec load empty ok={} {:?}\n", Converters::deserialize(&ints(&[]), &mut t), t);
        let mut t = vec![Pc(99)];
        out += &format!("vec load bad elem ok={} {:?}\n", Converters::deserialize(&ints(&[5, 13, 6]), &mut t), t);
        out += &format!("vec load not list ok={} {:?}\n", Converters::deserialize(&tr_variant::new__2(1), &mut t), t);
        out += &format!("vec load string-in-list ok={} {:?}\n", Converters::deserialize(&vlist(vec![s("a")]), &mut t), t);

        let d: VecDeque<Pc> = [Pc(2), Pc(1)].into_iter().collect();
        out += &format!("deque save {}\n", json(&Converters::serialize(&d)));
        let mut t: VecDeque<Pc> = VecDeque::new();
        out += &format!("deque load ok={} {:?}\n", Converters::deserialize(&ints(&[9, 8]), &mut t), t);

        let l: LinkedList<Pc> = [Pc(4), Pc(5)].into_iter().collect();
        out += &format!("list save {}\n", json(&Converters::serialize(&l)));
        let mut t: LinkedList<Pc> = LinkedList::new();
        out += &format!("list load ok={} {:?}\n", Converters::deserialize(&ints(&[7, 6]), &mut t), t);

        let b: BTreeSet<Pc> = [Pc(9), Pc(2), Pc(2)].into_iter().collect();
        out += &format!("set save {}\n", json(&Converters::serialize(&b)));
        let mut t: BTreeSet<Pc> = BTreeSet::new();
        out += &format!("set load ok={} {:?}\n", Converters::deserialize(&ints(&[9, 2, 9, 1]), &mut t), t);
        let mut t: BTreeSet<Pc> = [Pc(50)].into_iter().collect();
        out += &format!("set load bad ok={} {:?}\n", Converters::deserialize(&ints(&[9, 13]), &mut t), t);

        let a: [Pc; 3] = [Pc(1), Pc(2), Pc(3)];
        out += &format!("array save {}\n", json(&Converters::serialize(&a)));
        let mut t: [Pc; 3] = [Pc(70); 3];
        out += &format!("array load ok={} {:?}\n", Converters::deserialize(&ints(&[4, 5, 6]), &mut t), t);
        out += &format!("array load short ok={} {:?}\n", Converters::deserialize(&ints(&[4, 5]), &mut t), t);
        out += &format!("array load long ok={} {:?}\n", Converters::deserialize(&ints(&[4, 5, 6, 7]), &mut t), t);
        out += &format!("array load bad ok={} {:?}\n", Converters::deserialize(&ints(&[4, 13, 6]), &mut t), t);
        out += &format!("array load not list ok={} {:?}\n", Converters::deserialize(&s("x"), &mut t), t);

        let some: Option<Pc> = Some(Pc(8));
        out += &format!("opt save some {}\n", json(&Converters::serialize(&some)));
        out += &format!("opt save none idx={} {}\n", Converters::serialize(&None::<Pc>).index(), json(&Converters::serialize(&None::<Pc>)));
        let mut t: Option<Pc> = Some(Pc(1));
        out += &format!("opt load null ok={} {:?}\n", Converters::deserialize(&tr_variant::new__2(shim::nullptr_t), &mut t), t);
        out += &format!("opt load val ok={} {:?}\n", Converters::deserialize(&tr_variant::new__2(21), &mut t), t);
        out += &format!("opt load bad ok={} {:?}\n", Converters::deserialize(&tr_variant::new__2(13), &mut t), t);
        out += &format!("opt load wrong type ok={} {:?}\n", Converters::deserialize(&s("z"), &mut t), t);
        let mut t: Option<Vec<u8>> = None;
        out += &format!("opt string ok={} {:?}\n", Converters::deserialize(&s("abc"), &mut t), t);
        out += &format!("opt string save {}\n", json(&Converters::serialize(&t)));

        let nested: Vec<Vec<Pc>> = vec![vec![Pc(1)], vec![], vec![Pc(2), Pc(3)]];
        out += &format!("nested save {}\n", json(&Converters::serialize(&nested)));
        let mut t: Vec<Vec<Pc>> = Vec::new();
        let src = vlist(vec![ints(&[1]), ints(&[]), ints(&[2, 3])]);
        out += &format!("nested load ok={} {:?}\n", Converters::deserialize(&src, &mut t), t);

        let strings: Vec<Vec<u8>> = vec![b"a".to_vec(), b"bc".to_vec()];
        out += &format!("strings save {}\n", json(&Converters::serialize(&strings)));
        let mut t: Vec<Vec<u8>> = Vec::new();
        let src = vlist(vec![s("x"), s("yz")]);
        out += &format!("strings load ok={} {:?}\n", Converters::deserialize(&src, &mut t), t);

        let mut t: Vec<i64> = Vec::new();
        out += &format!("i64 vec load ok={} {:?}\n", Converters::deserialize(&ints(&[3, 4]), &mut t), t);
        out += &format!("to_value ok {:?}\n", to_value::<Vec<i64>>(&ints(&[3, 4])));
        out += &format!("to_value bad {:?}\n", to_value::<Vec<i64>>(&s("no")));
        out += &format!("to_variant {}\n", json(&to_variant(&vec![1i64, 2])));
        check("container converters", &out, GOLDEN_CONTAINERS);
    }

    // Field/load/save through the Endpoint owner of this file
    #[test]
    fn rw06_golden_field_tuple_load_save() {
        Converters::ensure_default_converters();
        let mut e = Endpoint::new();
        e.address = b"10.0.0.1".to_vec();
        e.port = tr_port::from_host(8080);
        let map = save(&e, &Endpoint::Fields);
        let mut out = format!("save {}\n", json(&tr_variant::new__2(map)));
        let src = map_of(vec![(TR_KEY_address, s("1.1.1.1")), (TR_KEY_port, tr_variant::new__2(70000)), (TR_KEY_peer_port, tr_variant::new__2(1))]);
        let mut e2 = Endpoint::new();
        e2.port = tr_port::from_host(1234);
        load(&mut e2, &Endpoint::Fields, &src);
        out += &format!("load {:?} {}\n", String::from_utf8_lossy(&e2.address), e2.port.host());
        check("field tuple", &out, GOLDEN_FIELDS);
    }

    const GOLDEN_SESSION: &str = r####"defaults: {"announce_ip":"","announce_ip_enabled":false,"bind_address_ipv4":"","bind_address_ipv6":"","blocklist_enabled":false,"blocklist_url":"http://www.example.com/blocklist","cache_size_mib":4,"default_trackers":"","dht_enabled":true,"download_dir":"<DLDIR>","download_queue_enabled":true,"download_queue_size":5,"encryption":"preferred","idle_seeding_limit":30,"idle_seeding_limit_enabled":false,"incomplete_dir":"<DLDIR>","incomplete_dir_enabled":false,"lpd_enabled":true,"message_level":4,"peer_congestion_algorithm":"","peer_limit_global":200,"peer_limit_per_torrent":50,"peer_port":51413,"peer_port_random_high":65535,"peer_port_random_low":49152,"peer_port_random_on_start":false,"peer_socket_diffserv":"le","pex_enabled":true,"port_forwarding_enabled":true,"preallocation":1,"preferred_transports":["utp","tcp"],"proxy_url":null,"queue_stalled_enabled":true,"queue_stalled_minutes":30,"ratio_limit":2.0,"ratio_limit_enabled":false,"rename_partial_files":true,"reqq":2000,"scrape_paused_torrents_enabled":true,"script_torrent_added_enabled":false,"script_torrent_added_filename":"","script_torrent_done_enabled":false,"script_torrent_done_filename":"","script_torrent_done_seeding_enabled":false,"script_torrent_done_seeding_filename":"","seed_queue_enabled":false,"seed_queue_size":10,"sequential_download":false,"sleep_per_seconds_during_verify":100,"speed_limit_down":100,"speed_limit_down_enabled":false,"speed_limit_up":100,"speed_limit_up_enabled":false,"start_added_torrents":true,"tcp_enabled":true,"torrent_added_verify_mode":"fast","torrent_complete_verify_enabled":false,"trash_original_torrent_files":false,"umask":"022","upload_slots_per_torrent":8,"utp_enabled":true}
stress: {"announce_ip":"","announce_ip_enabled":false,"bind_address_ipv4":"","bind_address_ipv6":"","blocklist_enabled":false,"blocklist_url":"http://www.example.com/blocklist","cache_size_mib":4,"default_trackers":"","dht_enabled":false,"download_dir":"/srv/dl","download_queue_enabled":true,"download_queue_size":5,"encryption":"required","idle_seeding_limit":30,"idle_seeding_limit_enabled":false,"incomplete_dir":"<DLDIR>","incomplete_dir_enabled":false,"lpd_enabled":true,"message_level":5,"peer_congestion_algorithm":"","peer_limit_global":200,"peer_limit_per_torrent":50,"peer_port":51413,"peer_port_random_high":65535,"peer_port_random_low":49152,"peer_port_random_on_start":false,"peer_socket_diffserv":"af11","pex_enabled":true,"port_forwarding_enabled":true,"preallocation":2,"preferred_transports":["tcp","utp"],"proxy_url":null,"queue_stalled_enabled":true,"queue_stalled_minutes":30,"ratio_limit":2.5,"ratio_limit_enabled":false,"rename_partial_files":true,"reqq":2000,"scrape_paused_torrents_enabled":true,"script_torrent_added_enabled":false,"script_torrent_added_filename":"","script_torrent_done_enabled":false,"script_torrent_done_filename":"","script_torrent_done_seeding_enabled":false,"script_torrent_done_seeding_filename":"","seed_queue_enabled":false,"seed_queue_size":17,"sequential_download":false,"sleep_per_seconds_during_verify":250,"speed_limit_down":1500,"speed_limit_down_enabled":false,"speed_limit_up":100,"speed_limit_up_enabled":false,"start_added_torrents":true,"tcp_enabled":true,"torrent_added_verify_mode":"full","torrent_complete_verify_enabled":false,"trash_original_torrent_files":false,"umask":"027","upload_slots_per_torrent":8,"utp_enabled":true}
roundtrip_equal: true
ints: {"announce_ip":"","announce_ip_enabled":false,"bind_address_ipv4":"","bind_address_ipv6":"","blocklist_enabled":false,"blocklist_url":"http://www.example.com/blocklist","cache_size_mib":4,"default_trackers":"","dht_enabled":true,"download_dir":"<DLDIR>","download_queue_enabled":true,"download_queue_size":5,"encryption":"preferred","idle_seeding_limit":30,"idle_seeding_limit_enabled":false,"incomplete_dir":"<DLDIR>","incomplete_dir_enabled":false,"lpd_enabled":true,"message_level":6,"peer_congestion_algorithm":"","peer_limit_global":200,"peer_limit_per_torrent":50,"peer_port":51413,"peer_port_random_high":65535,"peer_port_random_low":49152,"peer_port_random_on_start":false,"peer_socket_diffserv":"af11","pex_enabled":true,"port_forwarding_enabled":true,"preallocation":2,"preferred_transports":["tcp"],"proxy_url":null,"queue_stalled_enabled":true,"queue_stalled_minutes":30,"ratio_limit":2.0,"ratio_limit_enabled":false,"rename_partial_files":true,"reqq":2000,"scrape_paused_torrents_enabled":true,"script_torrent_added_enabled":false,"script_torrent_added_filename":"","script_torrent_done_enabled":false,"script_torrent_done_filename":"","script_torrent_done_seeding_enabled":false,"script_torrent_done_seeding_filename":"","seed_queue_enabled":false,"seed_queue_size":10,"sequential_download":false,"sleep_per_seconds_during_verify":100,"speed_limit_down":100,"speed_limit_down_enabled":false,"speed_limit_up":100,"speed_limit_up_enabled":false,"start_added_torrents":true,"tcp_enabled":true,"torrent_added_verify_mode":"full","torrent_complete_verify_enabled":false,"trash_original_torrent_files":false,"umask":"022","upload_slots_per_torrent":8,"utp_enabled":false}
bad: {"announce_ip":"","announce_ip_enabled":false,"bind_address_ipv4":"","bind_address_ipv6":"","blocklist_enabled":false,"blocklist_url":"http://www.example.com/blocklist","cache_size_mib":4,"default_trackers":"","dht_enabled":true,"download_dir":"<DLDIR>","download_queue_enabled":true,"download_queue_size":5,"encryption":"preferred","idle_seeding_limit":30,"idle_seeding_limit_enabled":false,"incomplete_dir":"<DLDIR>","incomplete_dir_enabled":false,"lpd_enabled":true,"message_level":1,"peer_congestion_algorithm":"","peer_limit_global":200,"peer_limit_per_torrent":50,"peer_port":51413,"peer_port_random_high":65535,"peer_port_random_low":49152,"peer_port_random_on_start":false,"peer_socket_diffserv":"le","pex_enabled":true,"port_forwarding_enabled":true,"preallocation":1,"preferred_transports":["utp","tcp"],"proxy_url":null,"queue_stalled_enabled":true,"queue_stalled_minutes":30,"ratio_limit":2.0,"ratio_limit_enabled":false,"rename_partial_files":true,"reqq":2000,"scrape_paused_torrents_enabled":true,"script_torrent_added_enabled":false,"script_torrent_added_filename":"","script_torrent_done_enabled":false,"script_torrent_done_filename":"","script_torrent_done_seeding_enabled":false,"script_torrent_done_seeding_filename":"","seed_queue_enabled":false,"seed_queue_size":10,"sequential_download":false,"sleep_per_seconds_during_verify":100,"speed_limit_down":100,"speed_limit_down_enabled":false,"speed_limit_up":100,"speed_limit_up_enabled":false,"start_added_torrents":true,"tcp_enabled":true,"torrent_added_verify_mode":"fast","torrent_complete_verify_enabled":false,"trash_original_torrent_files":false,"umask":"022","upload_slots_per_torrent":8,"utp_enabled":true}
notmap: {"announce_ip":"","announce_ip_enabled":false,"bind_address_ipv4":"","bind_address_ipv6":"","blocklist_enabled":false,"blocklist_url":"http://www.example.com/blocklist","cache_size_mib":4,"default_trackers":"","dht_enabled":true,"download_dir":"<DLDIR>","download_queue_enabled":true,"download_queue_size":5,"encryption":"preferred","idle_seeding_limit":30,"idle_seeding_limit_enabled":false,"incomplete_dir":"<DLDIR>","incomplete_dir_enabled":false,"lpd_enabled":true,"message_level":4,"peer_congestion_algorithm":"","peer_limit_global":200,"peer_limit_per_torrent":50,"peer_port":51413,"peer_port_random_high":65535,"peer_port_random_low":49152,"peer_port_random_on_start":false,"peer_socket_diffserv":"le","pex_enabled":true,"port_forwarding_enabled":true,"preallocation":1,"preferred_transports":["utp","tcp"],"proxy_url":null,"queue_stalled_enabled":true,"queue_stalled_minutes":30,"ratio_limit":2.0,"ratio_limit_enabled":false,"rename_partial_files":true,"reqq":2000,"scrape_paused_torrents_enabled":true,"script_torrent_added_enabled":false,"script_torrent_added_filename":"","script_torrent_done_enabled":false,"script_torrent_done_filename":"","script_torrent_done_seeding_enabled":false,"script_torrent_done_seeding_filename":"","seed_queue_enabled":false,"seed_queue_size":10,"sequential_download":false,"sleep_per_seconds_during_verify":100,"speed_limit_down":100,"speed_limit_down_enabled":false,"speed_limit_up":100,"speed_limit_up_enabled":false,"start_added_torrents":true,"tcp_enabled":true,"torrent_added_verify_mode":"fast","torrent_complete_verify_enabled":false,"trash_original_torrent_files":false,"umask":"022","upload_slots_per_torrent":8,"utp_enabled":true}
"####;
    const GOLDEN_RPC_ALT: &str = r####"rpc defaults: {"anti_brute_force_enabled":false,"anti_brute_force_threshold":100,"rpc_authentication_required":false,"rpc_bind_address":"0.0.0.0","rpc_enabled":false,"rpc_host_whitelist":"","rpc_host_whitelist_enabled":true,"rpc_password":"","rpc_port":9091,"rpc_socket_mode":"0750","rpc_url":"/transmission/","rpc_username":"","rpc_whitelist":"127.0.0.1,::1","rpc_whitelist_enabled":true}
rpc loaded: {"anti_brute_force_enabled":false,"anti_brute_force_threshold":3,"rpc_authentication_required":false,"rpc_bind_address":"0.0.0.0","rpc_enabled":true,"rpc_host_whitelist":"","rpc_host_whitelist_enabled":true,"rpc_password":"","rpc_port":9092,"rpc_socket_mode":"0755","rpc_url":"/x/","rpc_username":"bob","rpc_whitelist":"1.2.3.4","rpc_whitelist_enabled":true}
rpc rejected: {"anti_brute_force_enabled":false,"anti_brute_force_threshold":100,"rpc_authentication_required":false,"rpc_bind_address":"0.0.0.0","rpc_enabled":false,"rpc_host_whitelist":"","rpc_host_whitelist_enabled":true,"rpc_password":"","rpc_port":9091,"rpc_socket_mode":"0750","rpc_url":"/transmission/","rpc_username":"","rpc_whitelist":"127.0.0.1,::1","rpc_whitelist_enabled":true}
alt defaults: {"alt_speed_down":50,"alt_speed_enabled":false,"alt_speed_time_begin":540,"alt_speed_time_day":127,"alt_speed_time_enabled":false,"alt_speed_time_end":1020,"alt_speed_up":50}
alt loaded: {"alt_speed_down":50,"alt_speed_enabled":true,"alt_speed_time_begin":480,"alt_speed_time_day":62,"alt_speed_time_enabled":true,"alt_speed_time_end":1020,"alt_speed_up":77}
"####;
    const GOLDEN_TABLES: &str = r####"encryption load str "": false 99
encryption load str "bogus": false 99
encryption load str "required": true 2
encryption load str "  Required ": true 2
encryption load str "PREFERRED": true 1
encryption load str "allowed": true 0
encryption load str "off": false 99
encryption load str "none": false 99
encryption load str "fast": false 99
encryption load str "sparse": false 99
encryption load str "Full": false 99
encryption load str "critical": false 99
encryption load str "debug": false 99
encryption load str "error": false 99
encryption load str "info": false 99
encryption load str "trace": false 99
encryption load str "warn": false 99
encryption load str " WARN\t": false 99
encryption load str "utp": false 99
encryption load str "TCP": false 99
encryption load str " tcp ": false 99
encryption load str "0": false 99
encryption load str "1": false 99
encryption load str "0755": false 99
encryption load str "0027": false 99
encryption load str "1000022": false 99
encryption load str "cs1": false 99
encryption load str "af11": false 99
encryption load str "lowcost": false 99
encryption load int -9223372036854775808: false 99
encryption load int -129: false 99
encryption load int -2: false 99
encryption load int -1: false 99
encryption load int 0: true 0
encryption load int 1: true 1
encryption load int 2: true 2
encryption load int 3: false 99
encryption load int 4: false 99
encryption load int 5: false 99
encryption load int 6: false 99
encryption load int 7: false 99
encryption load int 8: false 99
encryption load int 18: false 99
encryption load int 127: false 99
encryption load int 128: false 99
encryption load int 255: false 99
encryption load int 256: false 99
encryption load int 300: false 99
encryption load int 65535: false 99
encryption load int 65536: false 99
encryption load int 65537: false 99
encryption load int 9223372036854775807: false 99
encryption load bool true: true 1
encryption load real 1.5: false 99
encryption load null: false 99
encryption load empty: false 99
encryption load list: false 99
encryption load map: false 99
log_level load str "": false 99
log_level load str "bogus": false 99
log_level load str "required": false 99
log_level load str "  Required ": false 99
log_level load str "PREFERRED": false 99
log_level load str "allowed": false 99
log_level load str "off": true 0
log_level load str "none": false 99
log_level load str "fast": false 99
log_level load str "sparse": false 99
log_level load str "Full": false 99
log_level load str "critical": true 1
log_level load str "debug": true 5
log_level load str "error": true 2
log_level load str "info": true 4
log_level load str "trace": true 6
log_level load str "warn": true 3
log_level load str " WARN\t": true 3
log_level load str "utp": false 99
log_level load str "TCP": false 99
log_level load str " tcp ": false 99
log_level load str "0": false 99
log_level load str "1": false 99
log_level load str "0755": false 99
log_level load str "0027": false 99
log_level load str "1000022": false 99
log_level load str "cs1": false 99
log_level load str "af11": false 99
log_level load str "lowcost": false 99
log_level load int -9223372036854775808: false 99
log_level load int -129: false 99
log_level load int -2: false 99
log_level load int -1: false 99
log_level load int 0: true 0
log_level load int 1: true 1
log_level load int 2: true 2
log_level load int 3: true 3
log_level load int 4: true 4
log_level load int 5: true 5
log_level load int 6: true 6
log_level load int 7: false 99
log_level load int 8: false 99
log_level load int 18: false 99
log_level load int 127: false 99
log_level load int 128: false 99
log_level load int 255: false 99
log_level load int 256: false 99
log_level load int 300: false 99
log_level load int 65535: false 99
log_level load int 65536: false 99
log_level load int 65537: false 99
log_level load int 9223372036854775807: false 99
log_level load bool true: true 1
log_level load real 1.5: false 99
log_level load null: false 99
log_level load empty: false 99
log_level load list: false 99
log_level load map: false 99
preallocation load str "": false 99
preallocation load str "bogus": false 99
preallocation load str "required": false 99
preallocation load str "  Required ": false 99
preallocation load str "PREFERRED": false 99
preallocation load str "allowed": false 99
preallocation load str "off": true 0
preallocation load str "none": true 0
preallocation load str "fast": true 1
preallocation load str "sparse": true 1
preallocation load str "Full": true 2
preallocation load str "critical": false 99
preallocation load str "debug": false 99
preallocation load str "error": false 99
preallocation load str "info": false 99
preallocation load str "trace": false 99
preallocation load str "warn": false 99
preallocation load str " WARN\t": false 99
preallocation load str "utp": false 99
preallocation load str "TCP": false 99
preallocation load str " tcp ": false 99
preallocation load str "0": false 99
preallocation load str "1": false 99
preallocation load str "0755": false 99
preallocation load str "0027": false 99
preallocation load str "1000022": false 99
preallocation load str "cs1": false 99
preallocation load str "af11": false 99
preallocation load str "lowcost": false 99
preallocation load int -9223372036854775808: false 99
preallocation load int -129: false 99
preallocation load int -2: false 99
preallocation load int -1: false 99
preallocation load int 0: true 0
preallocation load int 1: true 1
preallocation load int 2: true 2
preallocation load int 3: false 99
preallocation load int 4: false 99
preallocation load int 5: false 99
preallocation load int 6: false 99
preallocation load int 7: false 99
preallocation load int 8: false 99
preallocation load int 18: false 99
preallocation load int 127: false 99
preallocation load int 128: false 99
preallocation load int 255: false 99
preallocation load int 256: false 99
preallocation load int 300: false 99
preallocation load int 65535: false 99
preallocation load int 65536: false 99
preallocation load int 65537: false 99
preallocation load int 9223372036854775807: false 99
preallocation load bool true: true 1
preallocation load real 1.5: false 99
preallocation load null: false 99
preallocation load empty: false 99
preallocation load list: false 99
preallocation load map: false 99
verify_mode load str "": false 99
verify_mode load str "bogus": false 99
verify_mode load str "required": false 99
verify_mode load str "  Required ": false 99
verify_mode load str "PREFERRED": false 99
verify_mode load str "allowed": false 99
verify_mode load str "off": false 99
verify_mode load str "none": false 99
verify_mode load str "fast": true 0
verify_mode load str "sparse": false 99
verify_mode load str "Full": true 1
verify_mode load str "critical": false 99
verify_mode load str "debug": false 99
verify_mode load str "error": false 99
verify_mode load str "info": false 99
verify_mode load str "trace": false 99
verify_mode load str "warn": false 99
verify_mode load str " WARN\t": false 99
verify_mode load str "utp": false 99
verify_mode load str "TCP": false 99
verify_mode load str " tcp ": false 99
verify_mode load str "0": false 99
verify_mode load str "1": false 99
verify_mode load str "0755": false 99
verify_mode load str "0027": false 99
verify_mode load str "1000022": false 99
verify_mode load str "cs1": false 99
verify_mode load str "af11": false 99
verify_mode load str "lowcost": false 99
verify_mode load int -9223372036854775808: false 99
verify_mode load int -129: false 99
verify_mode load int -2: false 99
verify_mode load int -1: false 99
verify_mode load int 0: true 0
verify_mode load int 1: true 1
verify_mode load int 2: false 99
verify_mode load int 3: false 99
verify_mode load int 4: false 99
verify_mode load int 5: false 99
verify_mode load int 6: false 99
verify_mode load int 7: false 99
verify_mode load int 8: false 99
verify_mode load int 18: false 99
verify_mode load int 127: false 99
verify_mode load int 128: false 99
verify_mode load int 255: false 99
verify_mode load int 256: false 99
verify_mode load int 300: false 99
verify_mode load int 65535: false 99
verify_mode load int 65536: false 99
verify_mode load int 65537: false 99
verify_mode load int 9223372036854775807: false 99
verify_mode load bool true: true 1
verify_mode load real 1.5: false 99
verify_mode load null: false 99
verify_mode load empty: false 99
verify_mode load list: false 99
verify_mode load map: false 99
transports load str "": false [7]
transports load str "bogus": false [7]
transports load str "required": false [7]
transports load str "  Required ": false [7]
transports load str "PREFERRED": false [7]
transports load str "allowed": false [7]
transports load str "off": false [7]
transports load str "none": false [7]
transports load str "fast": false [7]
transports load str "sparse": false [7]
transports load str "Full": false [7]
transports load str "critical": false [7]
transports load str "debug": false [7]
transports load str "error": false [7]
transports load str "info": false [7]
transports load str "trace": false [7]
transports load str "warn": false [7]
transports load str " WARN\t": false [7]
transports load str "utp": true [0]
transports load str "TCP": true [1]
transports load str " tcp ": true [1]
transports load str "0": false [7]
transports load str "1": false [7]
transports load str "0755": false [7]
transports load str "0027": false [7]
transports load str "1000022": false [7]
transports load str "cs1": false [7]
transports load str "af11": false [7]
transports load str "lowcost": false [7]
transports load int -9223372036854775808: false [7]
transports load int -129: false [7]
transports load int -2: false [7]
transports load int -1: false [7]
transports load int 0: true [0]
transports load int 1: true [1]
transports load int 2: false [7]
transports load int 3: false [7]
transports load int 4: false [7]
transports load int 5: false [7]
transports load int 6: false [7]
transports load int 7: false [7]
transports load int 8: false [7]
transports load int 18: false [7]
transports load int 127: false [7]
transports load int 128: false [7]
transports load int 255: false [7]
transports load int 256: false [7]
transports load int 300: false [7]
transports load int 65535: false [7]
transports load int 65536: false [7]
transports load int 65537: false [7]
transports load int 9223372036854775807: false [7]
transports load bool true: true [1]
transports load real 1.5: false [7]
transports load null: false [7]
transports load empty: false [7]
transports load list: true [1]
transports load map: false [7]
diffserv load str "": false 77
diffserv load str "bogus": false 77
diffserv load str "required": false 77
diffserv load str "  Required ": false 77
diffserv load str "PREFERRED": false 77
diffserv load str "allowed": false 77
diffserv load str "off": false 77
diffserv load str "none": false 77
diffserv load str "fast": false 77
diffserv load str "sparse": false 77
diffserv load str "Full": false 77
diffserv load str "critical": false 77
diffserv load str "debug": false 77
diffserv load str "error": false 77
diffserv load str "info": false 77
diffserv load str "trace": false 77
diffserv load str "warn": false 77
diffserv load str " WARN\t": false 77
diffserv load str "utp": false 77
diffserv load str "TCP": false 77
diffserv load str " tcp ": false 77
diffserv load str "0": true cs0
diffserv load str "1": true 1
diffserv load str "0755": true 755
diffserv load str "0027": true 27
diffserv load str "1000022": true 1000022
diffserv load str "cs1": true cs1
diffserv load str "af11": true af11
diffserv load str "lowcost": true lowcost
diffserv load int -9223372036854775808: false 77
diffserv load int -129: true -129
diffserv load int -2: true -2
diffserv load int -1: true -1
diffserv load int 0: true cs0
diffserv load int 1: true 1
diffserv load int 2: true lowcost
diffserv load int 3: true 3
diffserv load int 4: true le
diffserv load int 5: true 5
diffserv load int 6: true 6
diffserv load int 7: true 7
diffserv load int 8: true throughput
diffserv load int 18: true 18
diffserv load int 127: true 127
diffserv load int 128: true cs4
diffserv load int 255: true 255
diffserv load int 256: true 256
diffserv load int 300: true 300
diffserv load int 65535: true 65535
diffserv load int 65536: true 65536
diffserv load int 65537: true 65537
diffserv load int 9223372036854775807: false 77
diffserv load bool true: true 1
diffserv load real 1.5: false 77
diffserv load null: false 77
diffserv load empty: false 77
diffserv load list: false 77
diffserv load map: false 77
mode_t load str "": false 63
mode_t load str "bogus": false 63
mode_t load str "required": false 63
mode_t load str "  Required ": false 63
mode_t load str "PREFERRED": false 63
mode_t load str "allowed": false 63
mode_t load str "off": false 63
mode_t load str "none": false 63
mode_t load str "fast": false 63
mode_t load str "sparse": false 63
mode_t load str "Full": false 63
mode_t load str "critical": false 63
mode_t load str "debug": false 63
mode_t load str "error": false 63
mode_t load str "info": false 63
mode_t load str "trace": false 63
mode_t load str "warn": false 63
mode_t load str " WARN\t": false 63
mode_t load str "utp": false 63
mode_t load str "TCP": false 63
mode_t load str " tcp ": false 63
mode_t load str "0": true 0
mode_t load str "1": true 1
mode_t load str "0755": true 493
mode_t load str "0027": true 23
mode_t load str "1000022": false 63
mode_t load str "cs1": false 63
mode_t load str "af11": false 63
mode_t load str "lowcost": false 63
mode_t load int -9223372036854775808: false 63
mode_t load int -129: false 63
mode_t load int -2: false 63
mode_t load int -1: false 63
mode_t load int 0: true 0
mode_t load int 1: true 1
mode_t load int 2: true 2
mode_t load int 3: true 3
mode_t load int 4: true 4
mode_t load int 5: true 5
mode_t load int 6: true 6
mode_t load int 7: true 7
mode_t load int 8: true 8
mode_t load int 18: true 18
mode_t load int 127: true 127
mode_t load int 128: true 128
mode_t load int 255: true 255
mode_t load int 256: true 256
mode_t load int 300: true 300
mode_t load int 65535: true 65535
mode_t load int 65536: false 63
mode_t load int 65537: false 63
mode_t load int 9223372036854775807: false 63
mode_t load bool true: true 1
mode_t load real 1.5: false 63
mode_t load null: false 63
mode_t load empty: false 63
mode_t load list: false 63
mode_t load map: false 63
port load str "": false 4242
port load str "bogus": false 4242
port load str "required": false 4242
port load str "  Required ": false 4242
port load str "PREFERRED": false 4242
port load str "allowed": false 4242
port load str "off": false 4242
port load str "none": false 4242
port load str "fast": false 4242
port load str "sparse": false 4242
port load str "Full": false 4242
port load str "critical": false 4242
port load str "debug": false 4242
port load str "error": false 4242
port load str "info": false 4242
port load str "trace": false 4242
port load str "warn": false 4242
port load str " WARN\t": false 4242
port load str "utp": false 4242
port load str "TCP": false 4242
port load str " tcp ": false 4242
port load str "0": false 4242
port load str "1": false 4242
port load str "0755": false 4242
port load str "0027": false 4242
port load str "1000022": false 4242
port load str "cs1": false 4242
port load str "af11": false 4242
port load str "lowcost": false 4242
port load int -9223372036854775808: false 4242
port load int -129: false 4242
port load int -2: false 4242
port load int -1: false 4242
port load int 0: true 0
port load int 1: true 1
port load int 2: true 2
port load int 3: true 3
port load int 4: true 4
port load int 5: true 5
port load int 6: true 6
port load int 7: true 7
port load int 8: true 8
port load int 18: true 18
port load int 127: true 127
port load int 128: true 128
port load int 255: true 255
port load int 256: true 256
port load int 300: true 300
port load int 65535: true 65535
port load int 65536: false 4242
port load int 65537: false 4242
port load int 9223372036854775807: false 4242
port load bool true: true 1
port load real 1.5: false 4242
port load null: false 4242
port load empty: false 4242
port load list: false 4242
port load map: false 4242
msec load str "": false 31
msec load str "bogus": false 31
msec load str "required": false 31
msec load str "  Required ": false 31
msec load str "PREFERRED": false 31
msec load str "allowed": false 31
msec load str "off": false 31
msec load str "none": false 31
msec load str "fast": false 31
msec load str "sparse": false 31
msec load str "Full": false 31
msec load str "critical": false 31
msec load str "debug": false 31
msec load str "error": false 31
msec load str "info": false 31
msec load str "trace": false 31
msec load str "warn": false 31
msec load str " WARN\t": false 31
msec load str "utp": false 31
msec load str "TCP": false 31
msec load str " tcp ": false 31
msec load str "0": false 31
msec load str "1": false 31
msec load str "0755": false 31
msec load str "0027": false 31
msec load str "1000022": false 31
msec load str "cs1": false 31
msec load str "af11": false 31
msec load str "lowcost": false 31
msec load int -9223372036854775808: true -9223372036854775808
msec load int -129: true -129
msec load int -2: true -2
msec load int -1: true -1
msec load int 0: true 0
msec load int 1: true 1
msec load int 2: true 2
msec load int 3: true 3
msec load int 4: true 4
msec load int 5: true 5
msec load int 6: true 6
msec load int 7: true 7
msec load int 8: true 8
msec load int 18: true 18
msec load int 127: true 127
msec load int 128: true 128
msec load int 255: true 255
msec load int 256: true 256
msec load int 300: true 300
msec load int 65535: true 65535
msec load int 65536: true 65536
msec load int 65537: true 65537
msec load int 9223372036854775807: true 9223372036854775807
msec load bool true: true 1
msec load real 1.5: false 31
msec load null: false 31
msec load empty: false 31
msec load list: false 31
msec load map: false 31
usize load str "": false 31
usize load str "bogus": false 31
usize load str "required": false 31
usize load str "  Required ": false 31
usize load str "PREFERRED": false 31
usize load str "allowed": false 31
usize load str "off": false 31
usize load str "none": false 31
usize load str "fast": false 31
usize load str "sparse": false 31
usize load str "Full": false 31
usize load str "critical": false 31
usize load str "debug": false 31
usize load str "error": false 31
usize load str "info": false 31
usize load str "trace": false 31
usize load str "warn": false 31
usize load str " WARN\t": false 31
usize load str "utp": false 31
usize load str "TCP": false 31
usize load str " tcp ": false 31
usize load str "0": false 31
usize load str "1": false 31
usize load str "0755": false 31
usize load str "0027": false 31
usize load str "1000022": false 31
usize load str "cs1": false 31
usize load str "af11": false 31
usize load str "lowcost": false 31
usize load int -9223372036854775808: false 31
usize load int -129: false 31
usize load int -2: false 31
usize load int -1: false 31
usize load int 0: true 0
usize load int 1: true 1
usize load int 2: true 2
usize load int 3: true 3
usize load int 4: true 4
usize load int 5: true 5
usize load int 6: true 6
usize load int 7: true 7
usize load int 8: true 8
usize load int 18: true 18
usize load int 127: true 127
usize load int 128: true 128
usize load int 255: true 255
usize load int 256: true 256
usize load int 300: true 300
usize load int 65535: true 65535
usize load int 65536: true 65536
usize load int 65537: true 65537
usize load int 9223372036854775807: true 9223372036854775807
usize load bool true: true 1
usize load real 1.5: false 31
usize load null: false 31
usize load empty: false 31
usize load list: false 31
usize load map: false 31
u64 load str "": false 31
u64 load str "bogus": false 31
u64 load str "required": false 31
u64 load str "  Required ": false 31
u64 load str "PREFERRED": false 31
u64 load str "allowed": false 31
u64 load str "off": false 31
u64 load str "none": false 31
u64 load str "fast": false 31
u64 load str "sparse": false 31
u64 load str "Full": false 31
u64 load str "critical": false 31
u64 load str "debug": false 31
u64 load str "error": false 31
u64 load str "info": false 31
u64 load str "trace": false 31
u64 load str "warn": false 31
u64 load str " WARN\t": false 31
u64 load str "utp": false 31
u64 load str "TCP": false 31
u64 load str " tcp ": false 31
u64 load str "0": false 31
u64 load str "1": false 31
u64 load str "0755": false 31
u64 load str "0027": false 31
u64 load str "1000022": false 31
u64 load str "cs1": false 31
u64 load str "af11": false 31
u64 load str "lowcost": false 31
u64 load int -9223372036854775808: false 31
u64 load int -129: false 31
u64 load int -2: false 31
u64 load int -1: false 31
u64 load int 0: true 0
u64 load int 1: true 1
u64 load int 2: true 2
u64 load int 3: true 3
u64 load int 4: true 4
u64 load int 5: true 5
u64 load int 6: true 6
u64 load int 7: true 7
u64 load int 8: true 8
u64 load int 18: true 18
u64 load int 127: true 127
u64 load int 128: true 128
u64 load int 255: true 255
u64 load int 256: true 256
u64 load int 300: true 300
u64 load int 65535: true 65535
u64 load int 65536: true 65536
u64 load int 65537: true 65537
u64 load int 9223372036854775807: true 9223372036854775807
u64 load bool true: true 1
u64 load real 1.5: false 31
u64 load null: false 31
u64 load empty: false 31
u64 load list: false 31
u64 load map: false 31
i64 load str "": false 31
i64 load str "bogus": false 31
i64 load str "required": false 31
i64 load str "  Required ": false 31
i64 load str "PREFERRED": false 31
i64 load str "allowed": false 31
i64 load str "off": false 31
i64 load str "none": false 31
i64 load str "fast": false 31
i64 load str "sparse": false 31
i64 load str "Full": false 31
i64 load str "critical": false 31
i64 load str "debug": false 31
i64 load str "error": false 31
i64 load str "info": false 31
i64 load str "trace": false 31
i64 load str "warn": false 31
i64 load str " WARN\t": false 31
i64 load str "utp": false 31
i64 load str "TCP": false 31
i64 load str " tcp ": false 31
i64 load str "0": false 31
i64 load str "1": false 31
i64 load str "0755": false 31
i64 load str "0027": false 31
i64 load str "1000022": false 31
i64 load str "cs1": false 31
i64 load str "af11": false 31
i64 load str "lowcost": false 31
i64 load int -9223372036854775808: true -9223372036854775808
i64 load int -129: true -129
i64 load int -2: true -2
i64 load int -1: true -1
i64 load int 0: true 0
i64 load int 1: true 1
i64 load int 2: true 2
i64 load int 3: true 3
i64 load int 4: true 4
i64 load int 5: true 5
i64 load int 6: true 6
i64 load int 7: true 7
i64 load int 8: true 8
i64 load int 18: true 18
i64 load int 127: true 127
i64 load int 128: true 128
i64 load int 255: true 255
i64 load int 256: true 256
i64 load int 300: true 300
i64 load int 65535: true 65535
i64 load int 65536: true 65536
i64 load int 65537: true 65537
i64 load int 9223372036854775807: true 9223372036854775807
i64 load bool true: true 1
i64 load real 1.5: false 31
i64 load null: false 31
i64 load empty: false 31
i64 load list: false 31
i64 load map: false 31
f64 load str "": false 31.5
f64 load str "bogus": false 31.5
f64 load str "required": false 31.5
f64 load str "  Required ": false 31.5
f64 load str "PREFERRED": false 31.5
f64 load str "allowed": false 31.5
f64 load str "off": false 31.5
f64 load str "none": false 31.5
f64 load str "fast": false 31.5
f64 load str "sparse": false 31.5
f64 load str "Full": false 31.5
f64 load str "critical": false 31.5
f64 load str "debug": false 31.5
f64 load str "error": false 31.5
f64 load str "info": true inf
f64 load str "trace": false 31.5
f64 load str "warn": false 31.5
f64 load str " WARN\t": false 31.5
f64 load str "utp": false 31.5
f64 load str "TCP": false 31.5
f64 load str " tcp ": false 31.5
f64 load str "0": true 0
f64 load str "1": true 1
f64 load str "0755": true 755
f64 load str "0027": true 27
f64 load str "1000022": true 1000022
f64 load str "cs1": false 31.5
f64 load str "af11": false 31.5
f64 load str "lowcost": false 31.5
f64 load int -9223372036854775808: true -9223372036854776000
f64 load int -129: true -129
f64 load int -2: true -2
f64 load int -1: true -1
f64 load int 0: true 0
f64 load int 1: true 1
f64 load int 2: true 2
f64 load int 3: true 3
f64 load int 4: true 4
f64 load int 5: true 5
f64 load int 6: true 6
f64 load int 7: true 7
f64 load int 8: true 8
f64 load int 18: true 18
f64 load int 127: true 127
f64 load int 128: true 128
f64 load int 255: true 255
f64 load int 256: true 256
f64 load int 300: true 300
f64 load int 65535: true 65535
f64 load int 65536: true 65536
f64 load int 65537: true 65537
f64 load int 9223372036854775807: true 9223372036854776000
f64 load bool true: false 31.5
f64 load real 1.5: true 1.5
f64 load null: false 31.5
f64 load empty: false 31.5
f64 load list: false 31.5
f64 load map: false 31.5
bool load str "": false false
bool load str "bogus": false false
bool load str "required": false false
bool load str "  Required ": false false
bool load str "PREFERRED": false false
bool load str "allowed": false false
bool load str "off": false false
bool load str "none": false false
bool load str "fast": false false
bool load str "sparse": false false
bool load str "Full": false false
bool load str "critical": false false
bool load str "debug": false false
bool load str "error": false false
bool load str "info": false false
bool load str "trace": false false
bool load str "warn": false false
bool load str " WARN\t": false false
bool load str "utp": false false
bool load str "TCP": false false
bool load str " tcp ": false false
bool load str "0": false false
bool load str "1": false false
bool load str "0755": false false
bool load str "0027": false false
bool load str "1000022": false false
bool load str "cs1": false false
bool load str "af11": false false
bool load str "lowcost": false false
bool load int -9223372036854775808: false false
bool load int -129: false false
bool load int -2: false false
bool load int -1: false false
bool load int 0: true false
bool load int 1: true true
bool load int 2: false false
bool load int 3: false false
bool load int 4: false false
bool load int 5: false false
bool load int 6: false false
bool load int 7: false false
bool load int 8: false false
bool load int 18: false false
bool load int 127: false false
bool load int 128: false false
bool load int 255: false false
bool load int 256: false false
bool load int 300: false false
bool load int 65535: false false
bool load int 65536: false false
bool load int 65537: false false
bool load int 9223372036854775807: false false
bool load bool true: true true
bool load real 1.5: false false
bool load null: false false
bool load empty: false false
bool load list: false false
bool load map: false false
string load str "": true 
string load str "bogus": true bogus
string load str "required": true required
string load str "  Required ": true   Required 
string load str "PREFERRED": true PREFERRED
string load str "allowed": true allowed
string load str "off": true off
string load str "none": true none
string load str "fast": true fast
string load str "sparse": true sparse
string load str "Full": true Full
string load str "critical": true critical
string load str "debug": true debug
string load str "error": true error
string load str "info": true info
string load str "trace": true trace
string load str "warn": true warn
string load str " WARN\t": true  WARN	
string load str "utp": true utp
string load str "TCP": true TCP
string load str " tcp ": true  tcp 
string load str "0": true 0
string load str "1": true 1
string load str "0755": true 0755
string load str "0027": true 0027
string load str "1000022": true 1000022
string load str "cs1": true cs1
string load str "af11": true af11
string load str "lowcost": true lowcost
string load int -9223372036854775808: false keep
string load int -129: false keep
string load int -2: false keep
string load int -1: false keep
string load int 0: false keep
string load int 1: false keep
string load int 2: false keep
string load int 3: false keep
string load int 4: false keep
string load int 5: false keep
string load int 6: false keep
string load int 7: false keep
string load int 8: false keep
string load int 18: false keep
string load int 127: false keep
string load int 128: false keep
string load int 255: false keep
string load int 256: false keep
string load int 300: false keep
string load int 65535: false keep
string load int 65536: false keep
string load int 65537: false keep
string load int 9223372036854775807: false keep
string load bool true: false keep
string load real 1.5: false keep
string load null: false keep
string load empty: false keep
string load list: false keep
string load map: false keep
u8 (never registered) load str "": false 31
u8 (never registered) load str "bogus": false 31
u8 (never registered) load str "required": false 31
u8 (never registered) load str "  Required ": false 31
u8 (never registered) load str "PREFERRED": false 31
u8 (never registered) load str "allowed": false 31
u8 (never registered) load str "off": false 31
u8 (never registered) load str "none": false 31
u8 (never registered) load str "fast": false 31
u8 (never registered) load str "sparse": false 31
u8 (never registered) load str "Full": false 31
u8 (never registered) load str "critical": false 31
u8 (never registered) load str "debug": false 31
u8 (never registered) load str "error": false 31
u8 (never registered) load str "info": false 31
u8 (never registered) load str "trace": false 31
u8 (never registered) load str "warn": false 31
u8 (never registered) load str " WARN\t": false 31
u8 (never registered) load str "utp": false 31
u8 (never registered) load str "TCP": false 31
u8 (never registered) load str " tcp ": false 31
u8 (never registered) load str "0": false 31
u8 (never registered) load str "1": false 31
u8 (never registered) load str "0755": false 31
u8 (never registered) load str "0027": false 31
u8 (never registered) load str "1000022": false 31
u8 (never registered) load str "cs1": false 31
u8 (never registered) load str "af11": false 31
u8 (never registered) load str "lowcost": false 31
u8 (never registered) load int -9223372036854775808: false 31
u8 (never registered) load int -129: false 31
u8 (never registered) load int -2: false 31
u8 (never registered) load int -1: false 31
u8 (never registered) load int 0: false 31
u8 (never registered) load int 1: false 31
u8 (never registered) load int 2: false 31
u8 (never registered) load int 3: false 31
u8 (never registered) load int 4: false 31
u8 (never registered) load int 5: false 31
u8 (never registered) load int 6: false 31
u8 (never registered) load int 7: false 31
u8 (never registered) load int 8: false 31
u8 (never registered) load int 18: false 31
u8 (never registered) load int 127: false 31
u8 (never registered) load int 128: false 31
u8 (never registered) load int 255: false 31
u8 (never registered) load int 256: false 31
u8 (never registered) load int 300: false 31
u8 (never registered) load int 65535: false 31
u8 (never registered) load int 65536: false 31
u8 (never registered) load int 65537: false 31
u8 (never registered) load int 9223372036854775807: false 31
u8 (never registered) load bool true: false 31
u8 (never registered) load real 1.5: false 31
u8 (never registered) load null: false 31
u8 (never registered) load empty: false 31
u8 (never registered) load list: false 31
u8 (never registered) load map: false 31
save encryption 0: "allowed" idx=6
save log_level 0: 0 idx=3
save preallocation 0: 0 idx=3
save verify_mode 0: "fast" idx=5
save transports [0]: ["utp"] idx=7
save diffserv 0: "cs0" idx=5
save encryption 1: "preferred" idx=6
save log_level 1: 1 idx=3
save preallocation 1: 1 idx=3
save verify_mode 1: "full" idx=5
save transports [1]: ["tcp"] idx=7
save diffserv 1: "le" idx=5
save encryption 2: "required" idx=6
save log_level 2: 2 idx=3
save preallocation 2: 2 idx=3
save verify_mode 2: 2 idx=3
save transports [2]: [2] idx=7
save diffserv 2: "throughput" idx=5
save encryption 3: 3 idx=3
save log_level 3: 3 idx=3
save preallocation 3: 3 idx=3
save verify_mode 3: 3 idx=3
save transports [3]: [3] idx=7
save diffserv 3: "12" idx=5
save encryption 4: 4 idx=3
save log_level 4: 4 idx=3
save preallocation 4: 4 idx=3
save verify_mode 4: 4 idx=3
save transports [4]: [4] idx=7
save diffserv 4: "lowdelay" idx=5
save encryption 5: 5 idx=3
save log_level 5: 5 idx=3
save preallocation 5: 5 idx=3
save verify_mode 5: 5 idx=3
save transports [5]: [5] idx=7
save diffserv 5: "20" idx=5
save encryption 6: 6 idx=3
save log_level 6: 6 idx=3
save preallocation 6: 6 idx=3
save verify_mode 6: 6 idx=3
save transports [6]: [6] idx=7
save diffserv 6: "24" idx=5
save encryption 7: 7 idx=3
save log_level 7: 7 idx=3
save preallocation 7: 7 idx=3
save verify_mode 7: 7 idx=3
save transports [7]: [7] idx=7
save diffserv 7: "28" idx=5
save encryption 8: 8 idx=3
save log_level 8: 8 idx=3
save preallocation 8: 8 idx=3
save verify_mode 8: 8 idx=3
save transports [8]: [8] idx=7
save diffserv 8: "cs1" idx=5
save encryption 9: 9 idx=3
save log_level 9: 9 idx=3
save preallocation 9: 9 idx=3
save verify_mode 9: 9 idx=3
save transports [9]: [9] idx=7
save diffserv 9: "36" idx=5
save encryption 10: 10 idx=3
save log_level 10: 10 idx=3
save preallocation 10: 10 idx=3
save verify_mode 10: 10 idx=3
save transports [10]: [10] idx=7
save diffserv 10: "af11" idx=5
save encryption 255: 255 idx=3
save log_level 255: 255 idx=3
save preallocation 255: 255 idx=3
save verify_mode 255: 255 idx=3
save transports [255]: [255] idx=7
save diffserv 255: "1020" idx=5
save transports []: [] idx=7
save transports [1,0]: ["tcp","utp"] idx=7
save mode_t 0: "000" idx=5
save mode_t 18: "022" idx=5
save mode_t 493: "0755" idx=5
save mode_t 511: "0777" idx=5
save mode_t 512: "01000" idx=5
save mode_t 65535: "0177777" idx=5
save port 0: 0 idx=3
save port 1: 1 idx=3
save port 51413: 51413 idx=3
save port 65535: 65535 idx=3
save msec: -5 idx=3
save usize: 9223372036854775807 idx=3
save u64: 9223372036854775807 idx=3
save u64 small: 12 idx=3
save i64: -9223372036854775808 idx=3
save f64: 0.25 idx=4
save bool: true idx=2
save string: "hi" idx=5
save u8 (never registered):  idx=0
"####;
    const GOLDEN_CONTAINERS: &str = r####"vec save [3,1,3]
vec load ok=true [Pc(5), Pc(6)]
vec load empty ok=true []
vec load bad elem ok=false [Pc(99)]
vec load not list ok=false [Pc(99)]
vec load string-in-list ok=false [Pc(99)]
deque save [2,1]
deque load ok=true [Pc(9), Pc(8)]
list save [4,5]
list load ok=true [Pc(7), Pc(6)]
set save [2,9]
set load ok=true {Pc(1), Pc(2), Pc(9)}
set load bad ok=false {Pc(50)}
array save [1,2,3]
array load ok=true [Pc(4), Pc(5), Pc(6)]
array load short ok=false [Pc(4), Pc(5), Pc(6)]
array load long ok=false [Pc(4), Pc(5), Pc(6)]
array load bad ok=false [Pc(4), Pc(5), Pc(6)]
array load not list ok=false [Pc(4), Pc(5), Pc(6)]
opt save some 8
opt save none idx=1 null
opt load null ok=true None
opt load val ok=true Some(Pc(21))
opt load bad ok=false Some(Pc(21))
opt load wrong type ok=false Some(Pc(21))
opt string ok=true Some([97, 98, 99])
opt string save "abc"
nested save [[1],[],[2,3]]
nested load ok=true [[Pc(1)], [], [Pc(2), Pc(3)]]
strings save ["a","bc"]
strings load ok=true [[120], [121, 122]]
i64 vec load ok=true [3, 4]
to_value ok Some([3, 4])
to_value bad None
to_variant [1,2]
"####;
    const GOLDEN_FIELDS: &str = r####"save {"address":"10.0.0.1","port":8080}
load "1.1.1.1" 1234
"####;
}
