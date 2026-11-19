use crate::*;
//@ upstream: tests/libtransmission/variant-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C++ standard library]
use libc;
use std::os::raw::{c_char, c_void};
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeMap;
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #define LIBTRANSMISSION_VARIANT_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/benc.h>
use crate::benc::*;
use crate::benc::benc;
//| #include <libtransmission/crypto-utils.h> // tr_rand_buffer(), tr_rand_int()
use crate::crypto_utils::*;
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using VariantTest = ::libtransmission::test::TransmissionTest;
pub type VariantTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
//|
//| template<class... Ts>
//| struct Overloaded : Ts...
//| {
//|     using Ts::operator()...;
// [no-equivalent: using-declaration; operator_call methods are emitted at the end of the class]
//| };
// [gap: class template deriving from a parameter pack of lambdas; modelled as a struct over a tuple of closures,
// with one operator_call per overload actually used (Vector const&, then the generic auto&& fallback taking a unit placeholder)]
pub struct Overloaded<Ts> {
    pub ts: Ts,
}
impl<F0: FnMut(&tr_variant__Vector) -> i64, F1> Overloaded<(F0, F1)> {
    pub fn operator_call(&mut self, values: &tr_variant__Vector) -> i64 {
        (self.ts.0)(values)
    }
}
impl<F0, F1: FnMut(()) -> i64> Overloaded<(F0, F1)> {
    pub fn operator_call__2<T>(&mut self, _: T) -> i64 {
        (self.ts.1)(())
    }
}
// [glue: R4.11] tr_variant__Visitor (variant.rs): the Vector alternative selects the first closure, every other one the generic fallback.
impl<F0: FnMut(&tr_variant__Vector) -> i64, F1: FnMut(()) -> i64> tr_variant__Visitor for Overloaded<(F0, F1)> {
    type Output = i64;
    fn operator_call(&mut self, value: &()) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
    fn operator_call__2(&mut self, value: &shim::nullptr_t) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
    fn operator_call__3(&mut self, value: &bool) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
    fn operator_call__4(&mut self, value: &i64) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
    fn operator_call__5(&mut self, value: &f64) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
    fn operator_call__6(&mut self, value: &Vec<u8>) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
    fn operator_call__7(&mut self, value: &[u8]) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
    fn operator_call__8(&mut self, value: &tr_variant__Vector) -> i64 { Overloaded::<(F0, F1)>::operator_call(self, value) }
    fn operator_call__9(&mut self, value: &tr_variant__Map) -> i64 { Overloaded::<(F0, F1)>::operator_call__2(self, ()) }
}
//|
//| template<class... Ts>
//| Overloaded(Ts...) -> Overloaded<Ts...>;
// [no-equivalent: deduction guide]
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//| #define STACK_SMASH_DEPTH (1 * 1000 * 1000)
macro_rules! STACK_SMASH_DEPTH {
    () => {
        (1 * 1000 * 1000)
    };
}
//| #else
// [no-equivalent-block: out-of-scope platform]
//| #define STACK_SMASH_DEPTH (100 * 1000)
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| TEST_F(VariantTest, getType)
//| {
TEST_F!(VariantTest, getType, |this| {
//|     auto v = tr_variant{};
let mut v = tr_variant::new();
//|
//|     v = 30;
// [gap: tr_variant converting constructor / operator= are templates over Val; assumed generic new__2 / operator_assign]
v.operator_assign(30);
//|     auto i = v.value_if<int64_t>();
let i = v.value_if::<i64>();
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(30, *i);
EXPECT_EQ!(30, i.unwrap());
//|     auto d = v.value_if<double>();
let d = v.value_if::<f64>();
//|     ASSERT_TRUE(d);
ASSERT_TRUE!(d.is_some());
//|     EXPECT_EQ(30, static_cast<int>(*d));
EXPECT_EQ!(30, d.unwrap() as i32);
//|     EXPECT_FALSE(v.holds_alternative<bool>());
EXPECT_FALSE!(v.holds_alternative::<bool>());
//|     EXPECT_FALSE(v.holds_alternative<std::string_view>());
EXPECT_FALSE!(v.holds_alternative::<&[u8]>());
//|
//|     auto strkey = "foo"sv;
let mut strkey: &[u8] = sv!("foo");
//|     v = tr_variant{ strkey };
v = tr_variant::new__2(strkey);
//|     EXPECT_FALSE(v.holds_alternative<bool>());
EXPECT_FALSE!(v.holds_alternative::<bool>());
//|     auto sv = v.value_if<std::string_view>();
let mut sv = v.value_if::<&[u8]>();
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ(strkey, *sv);
EXPECT_EQ!(strkey, sv.unwrap());
//|     EXPECT_NE(std::data(strkey), std::data(*sv));
EXPECT_NE!(strkey.as_ptr(), sv.unwrap().as_ptr());
//|     EXPECT_EQ(std::size(strkey), std::size(*sv));
EXPECT_EQ!(strkey.len(), sv.unwrap().len());
//|
//|     strkey = "anything"sv;
strkey = sv!("anything");
//|     v = tr_variant::unmanaged_string(strkey);
v = tr_variant::unmanaged_string(strkey);
//|     sv = v.value_if<std::string_view>();
sv = v.value_if::<&[u8]>();
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ(strkey, *sv);
EXPECT_EQ!(strkey, sv.unwrap());
//|     EXPECT_EQ(std::data(strkey), std::data(*sv)); // literally the same memory
EXPECT_EQ!(strkey.as_ptr(), sv.unwrap().as_ptr());
//|     EXPECT_EQ(std::size(strkey), std::size(*sv));
EXPECT_EQ!(strkey.len(), sv.unwrap().len());
//|
//|     strkey = "true"sv;
strkey = sv!("true");
//|     v = tr_variant{ strkey };
v = tr_variant::new__2(strkey);
//|     auto b = v.value_if<bool>();
let mut b = v.value_if::<bool>();
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_TRUE(*b);
EXPECT_TRUE!(b.unwrap());
//|     sv = v.value_if<std::string_view>();
sv = v.value_if::<&[u8]>();
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ(strkey, *sv);
EXPECT_EQ!(strkey, sv.unwrap());
//|
//|     strkey = "false"sv;
strkey = sv!("false");
//|     v = tr_variant{ strkey };
v = tr_variant::new__2(strkey);
//|     b = v.value_if<bool>();
b = v.value_if::<bool>();
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_FALSE(*b);
EXPECT_FALSE!(b.unwrap());
//|     sv = v.value_if<std::string_view>();
sv = v.value_if::<&[u8]>();
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ(strkey, *sv);
EXPECT_EQ!(strkey, sv.unwrap());
//| }
});
//|
//| TEST_F(VariantTest, mergeStringsTakesOwnership)
//| {
TEST_F!(VariantTest, mergeStringsTakesOwnership, |this| {
//|     auto const is_equal_string = [](std::string_view const a, std::string_view const b)
//|     {
let is_equal_string = |a: &[u8], b: &[u8]| -> bool {
//|         return a == b;
return a == b;
//|     };
};
//|
//|     auto const is_same_address = [](std::string_view const a, std::string_view const b)
//|     {
let is_same_address = |a: &[u8], b: &[u8]| -> bool {
//|         return std::data(a) == std::data(b);
return a.as_ptr() == b.as_ptr();
//|     };
};
//|
//|     // set up `src` to hold an unmanaged string
//|     auto constexpr Original = "this is the string"sv;
const Original: &[u8] = sv!("this is the string");
//|     auto const src = tr_variant::unmanaged_string(Original);
let src = tr_variant::unmanaged_string(Original);
//|     auto src_sv = src.value_if<std::string_view>().value_or(""sv);
let src_sv = src.value_if__2::<&[u8]>().unwrap_or(sv!(""));
//|
//|     // set up `tgt` to hold another unmanaged string
//|     auto constexpr WillBeReplaced = "some other string"sv;
const WillBeReplaced: &[u8] = sv!("some other string");
//|     static_assert(Original != WillBeReplaced);
// [no-equivalent: static_assert] restored as a runtime assert (RS-09)
assert_ne!(Original, WillBeReplaced);
//|     auto tgt = tr_variant::unmanaged_string(WillBeReplaced);
let mut tgt = tr_variant::unmanaged_string(WillBeReplaced);
//|     auto tgt_sv = tgt.value_if<std::string_view>().value_or(""sv);
let tgt_sv = tgt.value_if::<&[u8]>().unwrap_or(sv!(""));
//|
//|     // test that `src` and `tgt` hold unmanaged strings
//|     EXPECT_TRUE(is_equal_string(Original, src_sv));
EXPECT_TRUE!(is_equal_string(Original, src_sv));
//|     EXPECT_TRUE(is_equal_string(WillBeReplaced, tgt_sv));
EXPECT_TRUE!(is_equal_string(WillBeReplaced, tgt_sv));
//|     EXPECT_TRUE(is_same_address(Original, src_sv));
EXPECT_TRUE!(is_same_address(Original, src_sv));
//|     EXPECT_TRUE(is_same_address(WillBeReplaced, tgt_sv));
EXPECT_TRUE!(is_same_address(WillBeReplaced, tgt_sv));
//|
//|     tgt.merge(src);
tgt.merge(&src);
//|
//|     // test that `tgt` now holds its own copy of `Original`.
//|     auto const actual = tgt.value_if<std::string_view>().value_or(""sv);
let actual = tgt.value_if::<&[u8]>().unwrap_or(sv!(""));
//|     EXPECT_TRUE(is_equal_string(Original, actual));
EXPECT_TRUE!(is_equal_string(Original, actual));
//|     EXPECT_FALSE(is_same_address(Original, actual));
EXPECT_FALSE!(is_same_address(Original, actual));
//| }
});
//|
//| TEST_F(VariantTest, parseInt)
//| {
TEST_F!(VariantTest, parseInt, |this| {
//|     static auto constexpr Benc = "i64e"sv;
const Benc: &[u8] = sv!("i64e");
//|     static auto constexpr ExpectVal = int64_t{ 64 };
const ExpectVal: i64 = 64;
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     auto const value = transmission::benc::impl::ParseInt(&benc);
let value = benc::r#impl::ParseInt(&mut benc);
//|     ASSERT_TRUE(value);
ASSERT_TRUE!(value.is_some());
//|     EXPECT_EQ(ExpectVal, *value);
EXPECT_EQ!(ExpectVal, value.unwrap());
//|     EXPECT_EQ(std::data(Benc) + std::size(Benc), std::data(benc));
let uv = Benc[Benc.len()..].as_ptr();
EXPECT_EQ!(uv, benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parseIntWithMissingEnd)
//| {
TEST_F!(VariantTest, parseIntWithMissingEnd, |this| {
//|     static auto constexpr Benc = "i64"sv;
const Benc: &[u8] = sv!("i64");
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     EXPECT_FALSE(transmission::benc::impl::ParseInt(&benc));
EXPECT_FALSE!(benc::r#impl::ParseInt(&mut benc).is_some());
//|     EXPECT_EQ(std::data(Benc), std::data(benc));
EXPECT_EQ!(Benc.as_ptr(), benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parseIntEmptyBuffer)
//| {
TEST_F!(VariantTest, parseIntEmptyBuffer, |this| {
//|     static auto constexpr Benc = ""sv;
const Benc: &[u8] = sv!("");
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     EXPECT_FALSE(transmission::benc::impl::ParseInt(&benc));
EXPECT_FALSE!(benc::r#impl::ParseInt(&mut benc).is_some());
//|     EXPECT_EQ(std::data(Benc), std::data(benc));
EXPECT_EQ!(Benc.as_ptr(), benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parseIntWithBadDigits)
//| {
TEST_F!(VariantTest, parseIntWithBadDigits, |this| {
//|     static auto constexpr Benc = "i6z4e"sv;
const Benc: &[u8] = sv!("i6z4e");
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     EXPECT_FALSE(transmission::benc::impl::ParseInt(&benc));
EXPECT_FALSE!(benc::r#impl::ParseInt(&mut benc).is_some());
//|     EXPECT_EQ(std::data(Benc), std::data(benc));
EXPECT_EQ!(Benc.as_ptr(), benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parseNegativeInt)
//| {
TEST_F!(VariantTest, parseNegativeInt, |this| {
//|     static auto constexpr Benc = "i-3e"sv;
const Benc: &[u8] = sv!("i-3e");
//|     static auto constexpr Expected = int64_t{ -3 };
const Expected: i64 = -3;
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     auto const value = transmission::benc::impl::ParseInt(&benc);
let value = benc::r#impl::ParseInt(&mut benc);
//|     ASSERT_TRUE(value);
ASSERT_TRUE!(value.is_some());
//|     EXPECT_EQ(Expected, *value);
EXPECT_EQ!(Expected, value.unwrap());
//|     EXPECT_EQ(std::data(Benc) + std::size(Benc), std::data(benc));
let uv = Benc[Benc.len()..].as_ptr();
EXPECT_EQ!(uv, benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parseNegativeWithLeadingZero)
//| {
TEST_F!(VariantTest, parseNegativeWithLeadingZero, |this| {
//|     static auto constexpr Benc = "i-03e"sv;
const Benc: &[u8] = sv!("i-03e");
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     EXPECT_FALSE(transmission::benc::impl::ParseInt(&benc));
EXPECT_FALSE!(benc::r#impl::ParseInt(&mut benc).is_some());
//|     EXPECT_EQ(std::data(Benc), std::data(benc));
EXPECT_EQ!(Benc.as_ptr(), benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parseIntZero)
//| {
TEST_F!(VariantTest, parseIntZero, |this| {
//|     static auto constexpr Benc = "i0e"sv;
const Benc: &[u8] = sv!("i0e");
//|     static auto constexpr Expected = int64_t{ 0 };
const Expected: i64 = 0;
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     auto const value = transmission::benc::impl::ParseInt(&benc);
let value = benc::r#impl::ParseInt(&mut benc);
//|     ASSERT_TRUE(value);
ASSERT_TRUE!(value.is_some());
//|     EXPECT_EQ(Expected, *value);
EXPECT_EQ!(Expected, value.unwrap());
//|     EXPECT_EQ(std::data(Benc) + std::size(Benc), std::data(benc));
let uv = Benc[Benc.len()..].as_ptr();
EXPECT_EQ!(uv, benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parseIntWithLeadingZero)
//| {
TEST_F!(VariantTest, parseIntWithLeadingZero, |this| {
//|     static auto constexpr Benc = "i04e"sv;
const Benc: &[u8] = sv!("i04e");
//|
//|     auto benc = Benc;
let mut benc: &[u8] = Benc;
//|     EXPECT_FALSE(transmission::benc::impl::ParseInt(&benc));
EXPECT_FALSE!(benc::r#impl::ParseInt(&mut benc).is_some());
//|     EXPECT_EQ(std::data(Benc), std::data(benc));
EXPECT_EQ!(Benc.as_ptr(), benc.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, str)
//| {
TEST_F!(VariantTest, str, |this| {
//|     using namespace transmission::benc::impl;
use benc::r#impl::*;
//|
//|     // string len is designed to overflow
//|     auto benc = "99999999999999999999:boat"sv;
let mut benc: &[u8] = sv!("99999999999999999999:boat");
//|     auto inout = benc;
let mut inout: &[u8] = benc;
//|     auto value = ParseString(&inout);
let mut value = ParseString(&mut inout);
//|     EXPECT_FALSE(value);
EXPECT_FALSE!(value.is_some());
//|     EXPECT_EQ(benc, inout);
EXPECT_EQ!(benc, inout);
//|
//|     // good string
//|     inout = benc = "4:boat";
benc = &b"4:boat"[..];
inout = benc;
//|     value = ParseString(&inout);
value = ParseString(&mut inout);
//|     ASSERT_TRUE(value);
ASSERT_TRUE!(value.is_some());
//|     EXPECT_EQ("boat"sv, *value);
EXPECT_EQ!(sv!("boat"), value.unwrap());
//|     EXPECT_EQ(std::data(benc) + std::size(benc), std::data(inout));
let uv = benc[benc.len()..].as_ptr();
EXPECT_EQ!(uv, inout.as_ptr());
//|
//|     // string goes past end of buffer
//|     inout = benc = "4:boa"sv;
benc = sv!("4:boa");
inout = benc;
//|     value = ParseString(&inout);
value = ParseString(&mut inout);
//|     EXPECT_FALSE(value);
EXPECT_FALSE!(value.is_some());
//|     EXPECT_EQ(benc, inout);
EXPECT_EQ!(benc, inout);
//|
//|     // empty string
//|     inout = benc = "0:"sv;
benc = sv!("0:");
inout = benc;
//|     value = ParseString(&inout);
value = ParseString(&mut inout);
//|     ASSERT_TRUE(value);
ASSERT_TRUE!(value.is_some());
//|     EXPECT_EQ(""sv, *value);
EXPECT_EQ!(sv!(""), value.unwrap());
//|     EXPECT_EQ(std::data(benc) + std::size(benc), std::data(inout));
let uv = benc[benc.len()..].as_ptr();
EXPECT_EQ!(uv, inout.as_ptr());
//|
//|     // short string
//|     inout = benc = "3:boat";
benc = &b"3:boat"[..];
inout = benc;
//|     value = ParseString(&inout);
value = ParseString(&mut inout);
//|     ASSERT_TRUE(value);
ASSERT_TRUE!(value.is_some());
//|     EXPECT_EQ("boa"sv, *value);
EXPECT_EQ!(sv!("boa"), value.unwrap());
//|     EXPECT_EQ(std::data(benc) + benc.find('t'), std::data(inout));
let uv = benc[sv_find(benc, &b't')..].as_ptr();
EXPECT_EQ!(uv, inout.as_ptr());
//| }
});
//|
//| TEST_F(VariantTest, parse)
//| {
TEST_F!(VariantTest, parse, |this| {
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     serde.inplace();
serde.inplace();
//|
//|     auto benc = "i64e"sv;
let mut benc: &[u8] = sv!("i64e");
//|     auto var = serde.parse(benc).value_or(tr_variant{});
let mut var = serde.parse(benc).unwrap_or(tr_variant::new());
//|     auto i = var.value_if<int64_t>();
let mut i = var.value_if::<i64>();
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(64, *i);
EXPECT_EQ!(64, i.unwrap());
//|     EXPECT_EQ(std::data(benc) + std::size(benc), serde.end());
let uv = benc[benc.len()..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//|     var.clear();
var.clear();
//|
//|     benc = "li64ei32ei16ee"sv;
benc = sv!("li64ei32ei16ee");
//|     var = serde.parse(benc).value_or(tr_variant{});
var = serde.parse(benc).unwrap_or(tr_variant::new());
//|     auto* l = var.get_if<tr_variant::Vector>();
let mut l = var.get_if::<tr_variant__Vector>();
//|     ASSERT_NE(l, nullptr);
ASSERT_TRUE!(l.is_some());
//|     EXPECT_EQ(std::data(benc) + std::size(benc), serde.end());
let uv = benc[benc.len()..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//|     ASSERT_EQ(3, std::size(*l));
ASSERT_EQ!(3, l.as_ref().unwrap().len());
//|     i = (*l)[0].value_if<int64_t>();
i = l.as_mut().unwrap()[0].value_if::<i64>();
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(64, *i);
EXPECT_EQ!(64, i.unwrap());
//|     i = (*l)[1].value_if<int64_t>();
i = l.as_mut().unwrap()[1].value_if::<i64>();
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(32, *i);
EXPECT_EQ!(32, i.unwrap());
//|     i = (*l)[2].value_if<int64_t>();
i = l.as_mut().unwrap()[2].value_if::<i64>();
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(16, *i);
EXPECT_EQ!(16, i.unwrap());
//|     EXPECT_EQ(benc, serde.to_string(var));
EXPECT_EQ!(benc, serde.to_string(&var));
//|     var.clear();
var.clear();
//|
//|     benc = "lllee"sv;
benc = sv!("lllee");
//|     var = serde.parse(benc).value_or(tr_variant{});
var = serde.parse(benc).unwrap_or(tr_variant::new());
//|     EXPECT_FALSE(var.has_value());
EXPECT_FALSE!(var.has_value());
//|     EXPECT_EQ(std::data(benc) + std::size(benc), serde.end());
let uv = benc[benc.len()..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//|     var.clear();
var.clear();
//|
//|     benc = "le"sv;
benc = sv!("le");
//|     var = serde.parse(benc).value_or(tr_variant{});
var = serde.parse(benc).unwrap_or(tr_variant::new());
//|     EXPECT_TRUE(var.holds_alternative<tr_variant::Vector>());
EXPECT_TRUE!(var.holds_alternative::<tr_variant__Vector>());
//|     EXPECT_EQ(std::data(benc) + std::size(benc), serde.end());
let uv = benc[benc.len()..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//|     EXPECT_EQ(benc, serde.to_string(var));
EXPECT_EQ!(benc, serde.to_string(&var));
//|     var.clear();
var.clear();
//|
//|     benc = "d20:"sv;
benc = sv!("d20:");
//|     var = serde.parse(benc).value_or(tr_variant{});
var = serde.parse(benc).unwrap_or(tr_variant::new());
//|     EXPECT_FALSE(var.has_value());
EXPECT_FALSE!(var.has_value());
//|     EXPECT_EQ(std::data(benc) + 1U, serde.end());
let uv = benc[1..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//| }
});
//|
//| TEST_F(VariantTest, bencParseAndReencode)
//| {
TEST_F!(VariantTest, bencParseAndReencode, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 9>{ {
//|         { "llleee"sv, true },
//|         { "d3:cow3:moo4:spam4:eggse"sv, true },
//|         { "d4:spaml1:a1:bee"sv, true },
//|         { "d5:greenli1ei2ei3ee4:spamd1:ai123e3:keyi214eee"sv, true },
//|         { "d9:publisher3:bob17:publisher-webpage15:www.example.com18:publisher.location4:homee"sv, true },
//|         { "d8:completei1e8:intervali1800e12:min intervali1800e5:peers0:e"sv, true },
//|         { "d1:ai0e1:be"sv, false }, // odd number of children
//|         { ""sv, false },
//|         { " "sv, false },
//|     } };
const Tests: [(&[u8], bool); 9] = [
    (sv!("llleee"), true),
    (sv!("d3:cow3:moo4:spam4:eggse"), true),
    (sv!("d4:spaml1:a1:bee"), true),
    (sv!("d5:greenli1ei2ei3ee4:spamd1:ai123e3:keyi214eee"), true),
    (sv!("d9:publisher3:bob17:publisher-webpage15:www.example.com18:publisher.location4:homee"), true),
    (sv!("d8:completei1e8:intervali1800e12:min intervali1800e5:peers0:e"), true),
    (sv!("d1:ai0e1:be"), false),
    (sv!(""), false),
    (sv!(" "), false),
];
//|
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     serde.inplace();
serde.inplace();
//|
//|     for (auto const& [benc, is_good] : Tests)
//|     {
for (benc, is_good) in Tests.iter() {
//|         auto var = serde.parse(benc);
let mut var = serde.parse(*benc);
//|         EXPECT_EQ(is_good, var.has_value());
EXPECT_EQ!(*is_good, var.is_some());
//|         if (var)
//|         {
if var.is_some() {
//|             EXPECT_EQ(benc.data() + benc.size(), serde.end());
let uv = benc[benc.len()..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//|             EXPECT_EQ(benc, serde.to_string(*var));
EXPECT_EQ!(*benc, serde.to_string(var.as_ref().unwrap()));
//|         }
}
//|     }
}
//| }
});
//|
//| TEST_F(VariantTest, bencSortWhenSerializing)
//| {
TEST_F!(VariantTest, bencSortWhenSerializing, |this| {
//|     static auto constexpr In = "lld1:bi32e1:ai64eeee"sv;
const In: &[u8] = sv!("lld1:bi32e1:ai64eeee");
//|     static auto constexpr ExpectedOut = "lld1:ai64e1:bi32eeee"sv;
const ExpectedOut: &[u8] = sv!("lld1:ai64e1:bi32eeee");
//|
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     auto var = serde.inplace().parse(In);
let mut var = serde.inplace().parse(In);
//|     EXPECT_TRUE(var.has_value());
EXPECT_TRUE!(var.is_some());
//|     EXPECT_EQ(std::data(In) + std::size(In), serde.end());
let uv = In[In.len()..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//|     EXPECT_EQ(ExpectedOut, serde.to_string(*var));
EXPECT_EQ!(ExpectedOut, serde.to_string(var.as_ref().unwrap()));
//| }
});
//|
//| TEST_F(VariantTest, bencMalformedTooManyEndings)
//| {
TEST_F!(VariantTest, bencMalformedTooManyEndings, |this| {
//|     static auto constexpr In = "leee"sv;
const In: &[u8] = sv!("leee");
//|     static auto constexpr ExpectedOut = "le"sv;
const ExpectedOut: &[u8] = sv!("le");
//|
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     auto var = serde.inplace().parse(In);
let mut var = serde.inplace().parse(In);
//|     EXPECT_TRUE(var.has_value());
EXPECT_TRUE!(var.is_some());
//|     EXPECT_EQ(std::data(In) + std::size(ExpectedOut), serde.end());
let uv = In[ExpectedOut.len()..].as_ptr();
EXPECT_EQ!(uv as *const c_char, serde.end());
//|     EXPECT_EQ(ExpectedOut, serde.to_string(*var));
EXPECT_EQ!(ExpectedOut, serde.to_string(var.as_ref().unwrap()));
//| }
});
//|
//| TEST_F(VariantTest, bencMalformedNoEnding)
//| {
TEST_F!(VariantTest, bencMalformedNoEnding, |this| {
//|     static auto constexpr In = "l1:a1:b1:c"sv;
const In: &[u8] = sv!("l1:a1:b1:c");
//|
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     auto const var = serde.inplace().parse(In);
let var = serde.inplace().parse(In);
//|     EXPECT_FALSE(var.has_value());
EXPECT_FALSE!(var.is_some());
//| }
});
//|
//| TEST_F(VariantTest, bencMalformedIncompleteString)
//| {
TEST_F!(VariantTest, bencMalformedIncompleteString, |this| {
//|     static auto constexpr In = "1:"sv;
const In: &[u8] = sv!("1:");
//|
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     auto const var = serde.inplace().parse(In);
let var = serde.inplace().parse(In);
//|     EXPECT_FALSE(var.has_value());
EXPECT_FALSE!(var.is_some());
//| }
});
//|
//| TEST_F(VariantTest, bencToJson)
//| {
TEST_F!(VariantTest, bencToJson, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, std::string_view>, 5>{
//|         { { "i6e"sv, "6"sv },
//|           { "d5:helloi1e5:worldi2ee"sv, R"({"hello":1,"world":2})"sv },
//|           { "d5:helloi1e5:worldi2e3:fooli1ei2ei3eee"sv, R"({"foo":[1,2,3],"hello":1,"world":2})"sv },
//|           { "d5:helloi1e5:worldi2e3:fooli1ei2ei3ed1:ai0eeee"sv, R"({"foo":[1,2,3,{"a":0}],"hello":1,"world":2})"sv },
//|           { "d4:argsd6:statusle7:status2lee6:result7:successe"sv,
//|             R"({"args":{"status":[],"status2":[]},"result":"success"})"sv } }
//|     };
const Tests: [(&[u8], &[u8]); 5] = [
    (sv!("i6e"), sv!("6")),
    (sv!("d5:helloi1e5:worldi2ee"), sv!(r#"{"hello":1,"world":2}"#)),
    (sv!("d5:helloi1e5:worldi2e3:fooli1ei2ei3eee"), sv!(r#"{"foo":[1,2,3],"hello":1,"world":2}"#)),
    (sv!("d5:helloi1e5:worldi2e3:fooli1ei2ei3ed1:ai0eeee"), sv!(r#"{"foo":[1,2,3,{"a":0}],"hello":1,"world":2}"#)),
    (sv!("d4:argsd6:statusle7:status2lee6:result7:successe"), sv!(r#"{"args":{"status":[],"status2":[]},"result":"success"}"#)),
];
//|
//|     auto benc_serde = tr_variant_serde::benc();
let mut benc_serde = tr_variant_serde::benc();
//|     auto json_serde = tr_variant_serde::json();
let mut json_serde = tr_variant_serde::json();
//|     benc_serde.inplace();
benc_serde.inplace();
//|     json_serde.compact();
json_serde.compact();
//|
//|     for (auto const& [benc, expected] : Tests)
//|     {
for (benc, expected) in Tests.iter() {
//|         auto top = benc_serde.parse(benc).value_or(tr_variant{});
let mut top = benc_serde.parse(*benc).unwrap_or(tr_variant::new());
//|         EXPECT_EQ(expected, json_serde.to_string(top));
EXPECT_EQ!(*expected, json_serde.to_string(&top));
//|     }
}
//| }
});
//|
//| TEST_F(VariantTest, mergeMapsCreatesCombinedMap)
//| {
TEST_F!(VariantTest, mergeMapsCreatesCombinedMap, |this| {
//|     auto serde = tr_variant_serde::json();
let mut serde = tr_variant_serde::json();
//|     serde.compact();
serde.compact();
//|     serde.inplace();
serde.inplace();
//|
//|     auto src = serde.parse(R"({"src_key":123})"sv).value_or(tr_variant{});
let src = serde.parse(sv!(r#"{"src_key":123}"#)).unwrap_or(tr_variant::new());
//|     auto tgt = serde.parse(R"({"tgt_key":456})"sv).value_or(tr_variant{});
let mut tgt = serde.parse(sv!(r#"{"tgt_key":456}"#)).unwrap_or(tr_variant::new());
//|     tgt.merge(src);
tgt.merge(&src);
//|     EXPECT_EQ(R"({"src_key":123,"tgt_key":456})"sv, serde.to_string(tgt));
EXPECT_EQ!(sv!(r#"{"src_key":123,"tgt_key":456}"#), serde.to_string(&tgt));
//| }
});
//|
//| TEST_F(VariantTest, mergeMapsOverwritesSrcMapEntries)
//| {
TEST_F!(VariantTest, mergeMapsOverwritesSrcMapEntries, |this| {
//|     auto serde = tr_variant_serde::json();
let mut serde = tr_variant_serde::json();
//|     serde.compact();
serde.compact();
//|     serde.inplace();
serde.inplace();
//|
//|     auto src = serde.parse(R"({"src_key": 123, "dup_key":789})"sv).value_or(tr_variant{});
let src = serde.parse(sv!(r#"{"src_key": 123, "dup_key":789}"#)).unwrap_or(tr_variant::new());
//|     auto tgt = serde.parse(R"({"tgt_key": 456, "dup_key":456})"sv).value_or(tr_variant{});
let mut tgt = serde.parse(sv!(r#"{"tgt_key": 456, "dup_key":456}"#)).unwrap_or(tr_variant::new());
//|     tgt.merge(src);
tgt.merge(&src);
//|     EXPECT_EQ(R"({"dup_key":789,"src_key":123,"tgt_key":456})"sv, serde.to_string(tgt));
EXPECT_EQ!(sv!(r#"{"dup_key":789,"src_key":123,"tgt_key":456}"#), serde.to_string(&tgt));
//| }
});
//|
//| TEST_F(VariantTest, variantConstructor)
//| {
TEST_F!(VariantTest, variantConstructor, |this| {
//|     auto const var_none = tr_variant{};
let var_none = tr_variant::new();
//|     auto const var_null = tr_variant{ nullptr };
let var_null = tr_variant::new__2(shim::nullptr_t);
//|     auto const var_true = tr_variant{ true };
let var_true = tr_variant::new__2(true);
//|     auto const var_false = tr_variant{ false };
let var_false = tr_variant::new__2(false);
//|     auto const var_int = tr_variant{ 123 };
let var_int = tr_variant::new__2(123);
//|     auto const var_real = tr_variant{ 4.5 };
let var_real = tr_variant::new__2(4.5);
//|     auto const var_sv = tr_variant{ "foo"sv };
let var_sv = tr_variant::new__2(sv!("foo"));
//|     auto const var_s = tr_variant{ "foo"s };
let var_s = tr_variant::new__2(b"foo".to_vec());
//|     auto const var_char_ptr = tr_variant{ "foo" };
let var_char_ptr = tr_variant::new__2(Some(c"foo"));
//|     auto const var_char_nullptr = tr_variant{ static_cast<char const*>(nullptr) };
let var_char_nullptr = tr_variant::new__2(None::<&std::ffi::CStr>);
//|
//|     EXPECT_EQ(var_none.index(), tr_variant::NoneIndex);
EXPECT_EQ!(var_none.index(), tr_variant::NoneIndex.0 as usize);
//|     EXPECT_EQ(var_null.index(), tr_variant::NullIndex);
EXPECT_EQ!(var_null.index(), tr_variant::NullIndex.0 as usize);
//|     EXPECT_EQ(var_true.index(), tr_variant::BoolIndex);
EXPECT_EQ!(var_true.index(), tr_variant::BoolIndex.0 as usize);
//|     EXPECT_EQ(var_false.index(), tr_variant::BoolIndex);
EXPECT_EQ!(var_false.index(), tr_variant::BoolIndex.0 as usize);
//|     EXPECT_EQ(var_int.index(), tr_variant::IntIndex);
EXPECT_EQ!(var_int.index(), tr_variant::IntIndex.0 as usize);
//|     EXPECT_EQ(var_real.index(), tr_variant::DoubleIndex);
EXPECT_EQ!(var_real.index(), tr_variant::DoubleIndex.0 as usize);
//|     EXPECT_EQ(var_sv.index(), tr_variant::StringIndex);
EXPECT_EQ!(var_sv.index(), tr_variant::StringIndex.0 as usize);
//|     EXPECT_EQ(var_s.index(), tr_variant::StringIndex);
EXPECT_EQ!(var_s.index(), tr_variant::StringIndex.0 as usize);
//|     EXPECT_EQ(var_char_ptr.index(), tr_variant::StringIndex);
EXPECT_EQ!(var_char_ptr.index(), tr_variant::StringIndex.0 as usize);
//|     EXPECT_EQ(var_char_nullptr.index(), tr_variant::StringIndex);
EXPECT_EQ!(var_char_nullptr.index(), tr_variant::StringIndex.0 as usize);
//| }
});
//|
//| TEST_F(VariantTest, variantAssingmentOperator)
//| {
TEST_F!(VariantTest, variantAssingmentOperator, |this| {
//|     auto var = tr_variant{};
let mut var = tr_variant::new();
//|
//|     var = nullptr;
var.operator_assign(shim::nullptr_t);
//|     EXPECT_EQ(var.index(), tr_variant::NullIndex);
EXPECT_EQ!(var.index(), tr_variant::NullIndex.0 as usize);
//|
//|     var = true;
var.operator_assign(true);
//|     EXPECT_EQ(var.index(), tr_variant::BoolIndex);
EXPECT_EQ!(var.index(), tr_variant::BoolIndex.0 as usize);
//|
//|     var = false;
var.operator_assign(false);
//|     EXPECT_EQ(var.index(), tr_variant::BoolIndex);
EXPECT_EQ!(var.index(), tr_variant::BoolIndex.0 as usize);
//|
//|     var = 123;
var.operator_assign(123);
//|     EXPECT_EQ(var.index(), tr_variant::IntIndex);
EXPECT_EQ!(var.index(), tr_variant::IntIndex.0 as usize);
//|
//|     var = 4.5;
var.operator_assign(4.5);
//|     EXPECT_EQ(var.index(), tr_variant::DoubleIndex);
EXPECT_EQ!(var.index(), tr_variant::DoubleIndex.0 as usize);
//|
//|     var = "foo"sv;
var.operator_assign(sv!("foo"));
//|     EXPECT_EQ(var.index(), tr_variant::StringIndex);
EXPECT_EQ!(var.index(), tr_variant::StringIndex.0 as usize);
//|
//|     var = "foo"s;
var.operator_assign(b"foo".to_vec());
//|     EXPECT_EQ(var.index(), tr_variant::StringIndex);
EXPECT_EQ!(var.index(), tr_variant::StringIndex.0 as usize);
//|
//|     var = "foo";
var.operator_assign(Some(c"foo"));
//|     EXPECT_EQ(var.index(), tr_variant::StringIndex);
EXPECT_EQ!(var.index(), tr_variant::StringIndex.0 as usize);
//|
//|     var = static_cast<char const*>(nullptr);
var.operator_assign(None::<&std::ffi::CStr>);
//|     EXPECT_EQ(var.index(), tr_variant::StringIndex);
EXPECT_EQ!(var.index(), tr_variant::StringIndex.0 as usize);
//| }
});
//|
//| TEST_F(VariantTest, mergeOverwritesDifferingTypes)
//| {
TEST_F!(VariantTest, mergeOverwritesDifferingTypes, |this| {
//|     auto const variants = std::array<std::pair<tr_variant, std::string_view>, 7U>{ {
//|         { tr_variant{ true }, "true" },
//|         { tr_variant{ int64_t{ 123 } }, "123" },
//|         { tr_variant{ 4.5 }, "4.5" },
//|         { tr_variant{ "foo"sv }, R"("foo")"sv },
//|         { tr_variant{ nullptr }, "null"sv },
//|         { tr_variant::make_map(0U), "{}"sv },
//|         { tr_variant::make_vector(), "[]"sv },
//|     } };
let variants: [(tr_variant, &[u8]); 7] = [
    (tr_variant::new__2(true), &b"true"[..]),
    (tr_variant::new__2(123i64), &b"123"[..]),
    (tr_variant::new__2(4.5), &b"4.5"[..]),
    (tr_variant::new__2(sv!("foo")), sv!(r#""foo""#)),
    (tr_variant::new__2(shim::nullptr_t), sv!("null")),
    (tr_variant::make_map(0), sv!("{}")),
    (tr_variant::make_vector(0), sv!("[]")),
];
//|
//|     auto serde = tr_variant_serde::json();
let mut serde = tr_variant_serde::json();
//|     serde.compact();
serde.compact();
//|     serde.inplace();
serde.inplace();
//|
//|     for (auto const& [src, src_expected] : variants)
//|     {
for (src, src_expected) in variants.iter() {
//|         for (auto const& [tgt, tgt_expected] : variants)
//|         {
for (tgt, tgt_expected) in variants.iter() {
//|             if (&src != &tgt)
//|             {
if !std::ptr::eq(src, tgt) {
//|                 // set up `var` to be a copy of `src`
//|                 auto var = src.clone();
let mut var = src.clone();
//|                 EXPECT_EQ(src_expected, serde.to_string(var));
EXPECT_EQ!(*src_expected, serde.to_string(&var));
//|
//|                 var.merge(tgt);
var.merge(tgt);
//|
//|                 // test that `var` is now a copy of `tgt`
//|                 EXPECT_EQ(tgt_expected, serde.to_string(var));
EXPECT_EQ!(*tgt_expected, serde.to_string(&var));
//|             }
}
//|         }
}
//|     }
}
//| }
});
//|
//| TEST_F(VariantTest, stackSmashBenc)
//| {
TEST_F!(VariantTest, stackSmashBenc, |this| {
//|     // set up a nested list of list of lists.
//|     static int constexpr Depth = STACK_SMASH_DEPTH;
const Depth: i32 = STACK_SMASH_DEPTH!();
//|     std::string const in = std::string(Depth, 'l') + std::string(Depth, 'e');
let r#in: Vec<u8> = [vec![b'l'; Depth as usize], vec![b'e'; Depth as usize]].concat();
//|
//|     // test that parsing fails without crashing
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     auto var = serde.inplace().parse(in);
let mut var = serde.inplace().parse__2(&r#in);
//|     EXPECT_FALSE(var.has_value());
EXPECT_FALSE!(var.is_some());
//|     EXPECT_TRUE(serde.error_);
EXPECT_TRUE!(serde.error_.operator_bool());
//|     EXPECT_EQ(E2BIG, serde.error_.code());
EXPECT_EQ!(libc::E2BIG, serde.error_.code());
//| }
});
//|
//| TEST_F(VariantTest, stackSmashJson)
//| {
TEST_F!(VariantTest, stackSmashJson, |this| {
//|     auto serde = tr_variant_serde::json();
let mut serde = tr_variant_serde::json();
//|     serde.inplace();
serde.inplace();
//|
//|     // set up a nested array of arrays of arrays.
//|     static auto constexpr Depth = STACK_SMASH_DEPTH;
const Depth: i32 = STACK_SMASH_DEPTH!();
//|     auto const in = std::string(Depth, '[') + std::string(Depth, ']');
let r#in: Vec<u8> = [vec![b'['; Depth as usize], vec![b']'; Depth as usize]].concat();
//|
//|     // test that parsing fails without crashing
//|     auto var = serde.inplace().parse(in);
let mut var = serde.inplace().parse__2(&r#in);
//|     EXPECT_FALSE(var.has_value());
EXPECT_FALSE!(var.is_some());
//|     EXPECT_TRUE(serde.error_);
EXPECT_TRUE!(serde.error_.operator_bool());
//|     EXPECT_EQ(E2BIG, serde.error_.code());
EXPECT_EQ!(libc::E2BIG, serde.error_.code());
//| }
});
//|
//| TEST_F(VariantTest, valueIfCanReadBoolsAndIntsInterchangeably)
//| {
TEST_F!(VariantTest, valueIfCanReadBoolsAndIntsInterchangeably, |this| {
//|     auto const key1 = tr_quark_new("key1"sv);
let key1 = tr_quark_new(sv!("key1"));
//|     auto const key2 = tr_quark_new("key2"sv);
let key2 = tr_quark_new(sv!("key2"));
//|     auto const key3 = tr_quark_new("key3"sv);
let key3 = tr_quark_new(sv!("key3"));
//|     auto const key4 = tr_quark_new("key4"sv);
let key4 = tr_quark_new(sv!("key4"));
//|
//|     auto top = tr_variant::make_map(4U);
let mut top = tr_variant::make_map(4);
//|     auto* map = top.get_if<tr_variant::Map>();
let mut map = top.get_if::<tr_variant__Map>();
//|     map->try_emplace(key1, false);
map.as_mut().unwrap().try_emplace(key1, false);
//|     map->try_emplace(key2, 0);
map.as_mut().unwrap().try_emplace(key2, 0);
//|     map->try_emplace(key3, true);
map.as_mut().unwrap().try_emplace(key3, true);
//|     map->try_emplace(key4, 1);
map.as_mut().unwrap().try_emplace(key4, 1);
//|
//|     // confirm we can read both bools and ints as bools
//|     auto b = map->value_if<bool>(key1);
let mut b = map.as_ref().unwrap().value_if::<bool>(key1);
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_FALSE(*b);
EXPECT_FALSE!(b.unwrap());
//|     b = map->value_if<bool>(key2);
b = map.as_ref().unwrap().value_if::<bool>(key2);
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_FALSE(*b);
EXPECT_FALSE!(b.unwrap());
//|     b = map->value_if<bool>(key3);
b = map.as_ref().unwrap().value_if::<bool>(key3);
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_TRUE(*b);
EXPECT_TRUE!(b.unwrap());
//|     b = map->value_if<bool>(key4);
b = map.as_ref().unwrap().value_if::<bool>(key4);
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_TRUE(*b);
EXPECT_TRUE!(b.unwrap());
//|
//|     // confirm we can read both bools and ints as ints
//|     auto i = map->value_if<int64_t>(key1);
let mut i = map.as_ref().unwrap().value_if::<i64>(key1);
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(0, *i);
EXPECT_EQ!(0, i.unwrap());
//|     i = map->value_if<int64_t>(key2);
i = map.as_ref().unwrap().value_if::<i64>(key2);
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(0, *i);
EXPECT_EQ!(0, i.unwrap());
//|     i = map->value_if<int64_t>(key3);
i = map.as_ref().unwrap().value_if::<i64>(key3);
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_NE(0, *i);
EXPECT_NE!(0, i.unwrap());
//|     i = map->value_if<int64_t>(key4);
i = map.as_ref().unwrap().value_if::<i64>(key4);
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_NE(0, *i);
EXPECT_NE!(0, i.unwrap());
//| }
});
//|
//| TEST_F(VariantTest, dictFindType)
//| {
TEST_F!(VariantTest, dictFindType, |this| {
//|     static auto constexpr ExpectedStr = "this-is-a-string"sv;
const ExpectedStr: &[u8] = sv!("this-is-a-string");
//|     static auto constexpr ExpectedBool = true;
const ExpectedBool: bool = true;
//|     static auto constexpr ExpectedInt = 1234;
const ExpectedInt: i32 = 1234;
//|     static auto constexpr ExpectedReal = 0.3;
const ExpectedReal: f64 = 0.3;
//|
//|     auto const key_bool = tr_quark_new("this-is-a-bool"sv);
let key_bool = tr_quark_new(sv!("this-is-a-bool"));
//|     auto const key_real = tr_quark_new("this-is-a-real"sv);
let key_real = tr_quark_new(sv!("this-is-a-real"));
//|     auto const key_int = tr_quark_new("this-is-an-int"sv);
let key_int = tr_quark_new(sv!("this-is-an-int"));
//|     auto const key_str = tr_quark_new("this-is-a-string"sv);
let key_str = tr_quark_new(sv!("this-is-a-string"));
//|     auto const key_unknown = tr_quark_new("this-is-a-missing-entry"sv);
let key_unknown = tr_quark_new(sv!("this-is-a-missing-entry"));
//|
//|     // populate a dict
//|     auto top = tr_variant::make_map(4U);
let mut top = tr_variant::make_map(4);
//|     auto* map = top.get_if<tr_variant::Map>();
let mut map = top.get_if::<tr_variant__Map>();
//|     map->try_emplace(key_bool, ExpectedBool);
map.as_mut().unwrap().try_emplace(key_bool, ExpectedBool);
//|     map->try_emplace(key_int, ExpectedInt);
map.as_mut().unwrap().try_emplace(key_int, ExpectedInt);
//|     map->try_emplace(key_real, ExpectedReal);
map.as_mut().unwrap().try_emplace(key_real, ExpectedReal);
//|     map->try_emplace(key_str, ExpectedStr);
map.as_mut().unwrap().try_emplace(key_str, ExpectedStr);
//|
//|     // look up the keys as strings
//|     EXPECT_FALSE(map->value_if<std::string_view>(key_bool));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<&[u8]>(key_bool).is_some());
//|     EXPECT_FALSE(map->value_if<std::string_view>(key_real));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<&[u8]>(key_real).is_some());
//|     EXPECT_FALSE(map->value_if<std::string_view>(key_int));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<&[u8]>(key_int).is_some());
//|     auto sv = map->value_if<std::string_view>(key_str);
let mut sv = map.as_ref().unwrap().value_if::<&[u8]>(key_str);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ(ExpectedStr, *sv);
EXPECT_EQ!(ExpectedStr, sv.unwrap());
//|     EXPECT_FALSE(map->value_if<std::string_view>(key_unknown));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<&[u8]>(key_unknown).is_some());
//|
//|     // look up the keys as bools
//|     EXPECT_FALSE(map->value_if<bool>(key_int));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<bool>(key_int).is_some());
//|     EXPECT_FALSE(map->value_if<bool>(key_real));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<bool>(key_real).is_some());
//|     EXPECT_FALSE(map->value_if<bool>(key_str));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<bool>(key_str).is_some());
//|     auto b = map->value_if<bool>(key_bool);
let mut b = map.as_ref().unwrap().value_if::<bool>(key_bool);
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_EQ(ExpectedBool, b);
EXPECT_EQ!(Some(ExpectedBool), b);
//|     EXPECT_FALSE(map->value_if<bool>(key_unknown));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<bool>(key_unknown).is_some());
//|
//|     // look up the keys as doubles
//|     EXPECT_FALSE(map->value_if<double>(key_bool));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<f64>(key_bool).is_some());
//|     auto d = map->value_if<double>(key_int);
let mut d = map.as_ref().unwrap().value_if::<f64>(key_int);
//|     ASSERT_TRUE(d);
ASSERT_TRUE!(d.is_some());
//|     EXPECT_EQ(static_cast<double>(ExpectedInt), *d);
EXPECT_EQ!(ExpectedInt as f64, d.unwrap());
//|     EXPECT_FALSE(map->value_if<double>(key_str));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<f64>(key_str).is_some());
//|     d = map->value_if<double>(key_real);
d = map.as_ref().unwrap().value_if::<f64>(key_real);
//|     ASSERT_TRUE(d);
ASSERT_TRUE!(d.is_some());
//|     EXPECT_EQ(ExpectedReal, *d);
EXPECT_EQ!(ExpectedReal, d.unwrap());
//|
//|     // look up the keys as ints
//|     auto i = map->value_if<int64_t>(key_bool);
let mut i = map.as_ref().unwrap().value_if::<i64>(key_bool);
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(ExpectedBool ? 1 : 0, *i);
EXPECT_EQ!((if ExpectedBool { 1 } else { 0 }) as i64, i.unwrap());
//|     EXPECT_FALSE(map->value_if<int64_t>(key_real));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<i64>(key_real).is_some());
//|     EXPECT_FALSE(map->value_if<int64_t>(key_str));
EXPECT_FALSE!(map.as_ref().unwrap().value_if::<i64>(key_str).is_some());
//|     i = map->value_if<int64_t>(key_int);
i = map.as_ref().unwrap().value_if::<i64>(key_int);
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(ExpectedInt, *i);
EXPECT_EQ!(ExpectedInt as i64, i.unwrap());
//| }
});
//|
//| TEST_F(VariantTest, mapContains)
//| {
TEST_F!(VariantTest, mapContains, |this| {
//|     auto serde = tr_variant_serde::json();
let mut serde = tr_variant_serde::json();
//|     serde.inplace();
serde.inplace();
//|     serde.compact();
serde.compact();
//|
//|     // set up a map with some sample entries
//|     static auto constexpr Input = R"({
//|         "id": 42,
//|         "is_finished": true,
//|         "labels": ["a", "b"],
//|         "units": { "speed_units": ["KB/s", "MB/s", "GB/s", "TB/s"] },
//|         "upload_ratio": 4.2,
//|         "version": "5.0"
//|     })"sv;
const Input: &[u8] = sv!(r#"{
        "id": 42,
        "is_finished": true,
        "labels": ["a", "b"],
        "units": { "speed_units": ["KB/s", "MB/s", "GB/s", "TB/s"] },
        "upload_ratio": 4.2,
        "version": "5.0"
    }"#);
//|     auto top = serde.parse(Input).value_or(tr_variant{});
let mut top = serde.parse(Input).unwrap_or(tr_variant::new());
//|     auto* const map = top.get_if<tr_variant::Map>();
let mut map = top.get_if::<tr_variant__Map>();
//|     ASSERT_NE(nullptr, map);
ASSERT_TRUE!(map.is_some());
//|
//|     // test that contains() returns true for entries that exist
//|     EXPECT_TRUE(map->contains(TR_KEY_id));
EXPECT_TRUE!(map.as_ref().unwrap().contains(TR_KEY_id as tr_quark));
//|     EXPECT_TRUE(map->contains(TR_KEY_is_finished));
EXPECT_TRUE!(map.as_ref().unwrap().contains(TR_KEY_is_finished as tr_quark));
//|     EXPECT_TRUE(map->contains(TR_KEY_labels));
EXPECT_TRUE!(map.as_ref().unwrap().contains(TR_KEY_labels as tr_quark));
//|     EXPECT_TRUE(map->contains(TR_KEY_units));
EXPECT_TRUE!(map.as_ref().unwrap().contains(TR_KEY_units as tr_quark));
//|     EXPECT_TRUE(map->contains(TR_KEY_upload_ratio));
EXPECT_TRUE!(map.as_ref().unwrap().contains(TR_KEY_upload_ratio as tr_quark));
//|     EXPECT_TRUE(map->contains(TR_KEY_version));
EXPECT_TRUE!(map.as_ref().unwrap().contains(TR_KEY_version as tr_quark));
//|
//|     // test that contains() returns false for entries that never existed
//|     EXPECT_FALSE(map->contains(TR_KEY_umask));
EXPECT_FALSE!(map.as_ref().unwrap().contains(TR_KEY_umask as tr_quark));
//|
//|     // test that contains() returns false for entries that were removed
//|     auto const key = TR_KEY_labels;
let key = TR_KEY_labels;
//|     EXPECT_TRUE(map->contains(key));
EXPECT_TRUE!(map.as_ref().unwrap().contains(key as tr_quark));
//|     EXPECT_EQ(1U, map->erase(key));
EXPECT_EQ!(1, map.as_mut().unwrap().erase(key as tr_quark));
//|     EXPECT_FALSE(map->contains(key));
EXPECT_FALSE!(map.as_ref().unwrap().contains(key as tr_quark));
//| }
});
//|
//| TEST_F(VariantTest, visitConstVariant)
//| {
TEST_F!(VariantTest, visitConstVariant, |this| {
//|     auto var = tr_variant::make_vector(1U);
let mut var = tr_variant::make_vector(1);
//|     auto* vec = var.get_if<tr_variant::Vector>();
let mut vec = var.get_if::<tr_variant__Vector>();
//|     ASSERT_NE(vec, nullptr);
ASSERT_TRUE!(vec.is_some());
//|     vec->emplace_back(int64_t{ 99 });
vec.as_mut().unwrap().push(tr_variant::new__2(99i64));
//|
//|     auto const result = std::as_const(var).visit(
//|         Overloaded{ [](tr_variant::Vector const& values) -> int64_t
//|                     {
// [gap: tr_variant::visit visitor interface; the visitor is an object with operator_call per alternative]
let result = var.visit__2(Overloaded { ts: (|values: &tr_variant__Vector| -> i64 {
//|                         EXPECT_EQ(1U, std::size(values));
EXPECT_EQ!(1, values.len());
//|                         return values[0].value_if<int64_t>().value_or(-1);
return values[0].value_if__2::<i64>().unwrap_or(-1);
//|                     },
},
//|                     [](auto&&) -> int64_t
//|                     {
|_: ()| -> i64 {
//|                         ADD_FAILURE() << "unexpected alternative";
ADD_FAILURE!(; "unexpected alternative");
//|                         return -1;
return -1;
//|                     } });
}) });
//|
//|     EXPECT_EQ(99, result);
EXPECT_EQ!(99, result);
//| }
});
//|
//| TEST_F(VariantTest, visitsNodesDepthFirst)
//| {
TEST_F!(VariantTest, visitsNodesDepthFirst, |this| {
//|     auto serde = tr_variant_serde::json();
let mut serde = tr_variant_serde::json();
//|     serde.compact();
serde.compact();
//|     serde.inplace();
serde.inplace();
//|
//|     // set up a test variant to be visited
//|     static auto constexpr Input = R"({
//|         "files": [
//|             { "name": "file1", "size": 5, "pieces": [1, 2] },
//|             { "name": "file2", "size": 7, "pieces": [] }
//|         ],
//|         "meta": { "active": true }
//|     })"sv;
const Input: &[u8] = sv!(r#"{
        "files": [
            { "name": "file1", "size": 5, "pieces": [1, 2] },
            { "name": "file2", "size": 7, "pieces": [] }
        ],
        "meta": { "active": true }
    }"#);
//|     auto const var = serde.parse(Input).value_or(tr_variant{});
let var = serde.parse(Input).unwrap_or(tr_variant::new());
//|
//|     // set up some containers that we'll populate during `var.visit()`
//|     auto visited_counts = std::map<size_t, size_t>{};
let mut visited_counts: BTreeMap<usize, usize> = BTreeMap::new();
//|     auto flattened = tr_variant::Vector{};
let mut flattened: tr_variant__Vector = Vec::new();
//|     flattened.reserve(64U);
flattened.reserve(64);
//|
//|     // set up the visitor
//|     auto flatten = [&](tr_variant const& node, auto const& self) -> void
//|     {
// [gap: recursive generic lambda (self-passing); modelled as a struct with operator_call, and the inner generic lambda
// as a visitor struct with one operator_call per variant alternative (operator_call = Alt0 .. operator_call__9 = Alt8)]
struct Flatten<'a> {
    visited_counts: &'a mut BTreeMap<usize, usize>,
    flattened: &'a mut tr_variant__Vector,
}
impl<'a> Flatten<'a> {
    pub fn operator_call(&mut self, node: &tr_variant) {
//|         ++visited_counts[node.index()];
{ let n = self.visited_counts.entry(node.index()).or_default(); *n = n.wrapping_add(1); }
//|
//|         node.visit(
//|             [&](auto const& val)
//|             {
node.visit__2({
struct FlattenVisit<'a, 'b> {
    flatten: &'a mut Flatten<'b>,
}
//|                 using ValueType = std::decay_t<decltype(val)>;
// [no-equivalent: per-instantiation type alias; see the per-alternative methods below]
//|
//|                 if constexpr (
//|                     std::is_same_v<ValueType, bool> || //
//|                     std::is_same_v<ValueType, double> || //
//|                     std::is_same_v<ValueType, int64_t> || //
//|                     std::is_same_v<ValueType, std::monostate> || //
//|                     std::is_same_v<ValueType, std::nullptr_t> || //
//|                     std::is_same_v<ValueType, std::string_view> || //
//|                     std::is_same_v<ValueType, std::string>)
//|                 {
//|                     flattened.emplace_back(val);
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call(&mut self, val: &()) { self.flatten.flattened.push(tr_variant::new__2(*val)); } }
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__2(&mut self, val: &shim::nullptr_t) { self.flatten.flattened.push(tr_variant::new__2(*val)); } }
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__3(&mut self, val: &bool) { self.flatten.flattened.push(tr_variant::new__2(*val)); } }
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__4(&mut self, val: &i64) { self.flatten.flattened.push(tr_variant::new__2(*val)); } }
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__5(&mut self, val: &f64) { self.flatten.flattened.push(tr_variant::new__2(*val)); } }
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__6(&mut self, val: &Vec<u8>) { self.flatten.flattened.push(tr_variant::new__2(val.clone())); } }
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__7(&mut self, val: &&[u8]) { self.flatten.flattened.push(tr_variant::new__2(*val)); } }
//|                 }
//|                 else if constexpr (std::is_same_v<ValueType, tr_variant::Vector>)
//|                 {
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__8(&mut self, val: &tr_variant__Vector) {
//|                     for (auto const& child : val)
//|                     {
for child in val.iter() {
//|                         self(child, self);
self.flatten.operator_call(child);
//|                     }
}
//|                 }
} }
//|                 else if constexpr (std::is_same_v<ValueType, tr_variant::Map>)
//|                 {
impl<'a, 'b> FlattenVisit<'a, 'b> { pub fn operator_call__9(&mut self, val: &tr_variant__Map) {
//|                     for (auto const& [key, child] : val)
//|                     {
for (key, child) in val.iter() {
//|                         flattened.emplace_back(tr_variant::unmanaged_string(key));
self.flatten.flattened.push(tr_variant::unmanaged_string__2(*key));
//|                         self(child, self);
self.flatten.operator_call(child);
//|                     }
}
//|                 }
} }
//|             });
impl<'a, 'b> tr_variant__Visitor for FlattenVisit<'a, 'b> {
    type Output = ();
    fn operator_call(&mut self, value: &()) { FlattenVisit::operator_call(self, value) }
    fn operator_call__2(&mut self, value: &shim::nullptr_t) { FlattenVisit::operator_call__2(self, value) }
    fn operator_call__3(&mut self, value: &bool) { FlattenVisit::operator_call__3(self, value) }
    fn operator_call__4(&mut self, value: &i64) { FlattenVisit::operator_call__4(self, value) }
    fn operator_call__5(&mut self, value: &f64) { FlattenVisit::operator_call__5(self, value) }
    fn operator_call__6(&mut self, value: &Vec<u8>) { FlattenVisit::operator_call__6(self, value) }
    fn operator_call__7(&mut self, value: &[u8]) { FlattenVisit::operator_call__7(self, &value) }
    fn operator_call__8(&mut self, value: &tr_variant__Vector) { FlattenVisit::operator_call__8(self, value) }
    fn operator_call__9(&mut self, value: &tr_variant__Map) { FlattenVisit::operator_call__9(self, value) }
}
FlattenVisit { flatten: self } });
//|     };
} }
let mut flatten = Flatten { visited_counts: &mut visited_counts, flattened: &mut flattened };
//|
//|     flatten(var, flatten);
flatten.operator_call(&var);
//|
//|     // test that the nodes were visited depth-first
//|     auto const actual = serde.to_string({ std::move(flattened) });
let actual = serde.to_string(&tr_variant::new__2(flattened));
//|     auto constexpr Expected =
//|         R"(["files","name","file1","size",5,"pieces",1,2,"name","file2","size",7,"pieces","meta","active",true])"sv;
const Expected: &[u8] = sv!(r#"["files","name","file1","size",5,"pieces",1,2,"name","file2","size",7,"pieces","meta","active",true]"#);
//|     EXPECT_EQ(Expected, actual);
EXPECT_EQ!(Expected, actual);
//|
//|     // test that we visited the expected number of nodes.
//|     //
//|     // FIXME(ckerr): `serde.inplace()` doesn't work on JSON right now.
//|     // RapidJSON always copies strings unless given mutable JSON input.
//|     // That's why StringViewIndex is missing two counts here.
//|     auto const expected_visited_count = std::map<size_t, size_t>{
//|         { tr_variant::BoolIndex, 1U }, //
//|         { tr_variant::IntIndex, 4U }, //
//|         { tr_variant::MapIndex, 4U }, //
//|         { tr_variant::StringIndex, 2U }, //
//|         { tr_variant::VectorIndex, 3U }, //
//|     };
let expected_visited_count: BTreeMap<usize, usize> = BTreeMap::from([
    (tr_variant::BoolIndex.0 as usize, 1),
    (tr_variant::IntIndex.0 as usize, 4),
    (tr_variant::MapIndex.0 as usize, 4),
    (tr_variant::StringIndex.0 as usize, 2),
    (tr_variant::VectorIndex.0 as usize, 3),
]);
//|     EXPECT_EQ(expected_visited_count, visited_counts);
EXPECT_EQ!(expected_visited_count, visited_counts);
//| }
});
//|
//| TEST_F(VariantTest, variantFromBufFuzz)
//| {
TEST_F!(VariantTest, variantFromBufFuzz, |this| {
//|     auto benc_serde = tr_variant_serde::json();
let mut benc_serde = tr_variant_serde::json();
//|     auto json_serde = tr_variant_serde::json();
let mut json_serde = tr_variant_serde::json();
//|     auto buf = std::vector<char>{};
let mut buf: Vec<u8> = Vec::new();
//|
//|     for (size_t i = 0; i < 100000; ++i)
//|     {
{ let mut i: usize = 0; while i < 100000 {
//|         buf.resize(tr_rand_int(4096U));
buf.resize(tr_rand_int::<u32>(4096) as usize, Default::default());
//|         tr_rand_buffer(std::data(buf), std::size(buf));
tr_rand_buffer_slice(&mut buf);
//|
//|         (void)benc_serde.inplace().parse(buf);
let _ = benc_serde.inplace().parse__2(&buf);
//|         (void)json_serde.inplace().parse(buf);
let _ = json_serde.inplace().parse__2(&buf);
//|     }
i = i.wrapping_add(1); } }
//| }
});
//|
//| TEST_F(VariantTest, serdeEnd)
//| {
TEST_F!(VariantTest, serdeEnd, |this| {
//|     static auto constexpr TestsJson = std::array{
//|         std::tuple{ R"({ "json1": 1 }{ "json2": 2 })"sv, '{', 14U },
//|         std::tuple{ R"({ "json1": 1 })"sv, '\0', 14U },
//|     };
// [deviation: variant_test.001]
const TestsJson: [(&[u8], u8, u32); 2] = [
    (sv!(concat!(r#"{ "json1": 1 }{ "json2": 2 }"#, "\0")), b'{', 14),
    (sv!(concat!(r#"{ "json1": 1 }"#, "\0")), b'\0', 14),
];
//|     static auto constexpr TestsBenc = std::array{
//|         std::tuple{ "d5:benc1i1eed5:benc2i2ee"sv, 'd', 12U },
//|         std::tuple{ "d5:benc1i1ee"sv, '\0', 12U },
//|     };
// [deviation: variant_test.002]
const TestsBenc: [(&[u8], u8, u32); 2] = [
    (sv!(concat!("d5:benc1i1eed5:benc2i2ee", "\0")), b'd', 12),
    (sv!(concat!("d5:benc1i1ee", "\0")), b'\0', 12),
];
//|
//|     for (auto [in, c, pos] : TestsJson)
//|     {
for (r#in, c, pos) in TestsJson.iter().copied() {
let full_in = r#in;
// [deviation: variant_test.003]
let r#in = &r#in[..r#in.len() - 1];
//|         auto json_serde = tr_variant_serde::json().inplace();
let mut json_serde = tr_variant_serde::json().inplace().clone();
//|         auto json_var = json_serde.parse(in).value_or(tr_variant{});
let mut json_var = json_serde.parse(r#in).unwrap_or(tr_variant::new());
//|         EXPECT_TRUE(json_var.holds_alternative<tr_variant::Map>()) << json_serde.error_;
EXPECT_TRUE!(json_var.holds_alternative::<tr_variant__Map>(); json_serde.error_);
//|         EXPECT_EQ(*json_serde.end(), c);
// [deviation: variant_test.009]
let uv = full_in[json_serde.end_offset(r#in) as usize];
EXPECT_EQ!(uv as u8, c);
//|         EXPECT_EQ(json_serde.end() - std::data(in), pos);
let uv = json_serde.end_offset(r#in);
EXPECT_EQ!(uv, pos as isize);
//|     }
}
//|
//|     for (auto [in, c, pos] : TestsBenc)
//|     {
for (r#in, c, pos) in TestsBenc.iter().copied() {
let full_in = r#in;
// [deviation: variant_test.004]
let r#in = &r#in[..r#in.len() - 1];
//|         auto benc_serde = tr_variant_serde::benc().inplace();
let mut benc_serde = tr_variant_serde::benc().inplace().clone();
//|         auto benc_var = benc_serde.parse(in).value_or(tr_variant{});
let mut benc_var = benc_serde.parse(r#in).unwrap_or(tr_variant::new());
//|         EXPECT_TRUE(benc_var.holds_alternative<tr_variant::Map>()) << benc_serde.error_;
EXPECT_TRUE!(benc_var.holds_alternative::<tr_variant__Map>(); benc_serde.error_);
//|         EXPECT_EQ(*benc_serde.end(), c);
// [deviation: variant_test.009]
let uv = full_in[benc_serde.end_offset(r#in) as usize];
EXPECT_EQ!(uv as u8, c);
//|         EXPECT_EQ(benc_serde.end() - std::data(in), pos);
let uv = benc_serde.end_offset(r#in);
EXPECT_EQ!(uv, pos as isize);
//|     }
}
//| }
});

// BUG-31 (VARIANT-B2, VARIANT-B3, VARIANT-B4) regression tests (GR). Not from upstream.

// An in-place benc parse must not keep views into `input`: the strings stay readable after the input is freed
// (Miri reported a use-after-free here before the fix).
#[test]
fn bug31_benc_inplace_strings_outlive_input() {
    let text: &[u8] = b"d4:name3:abc4:pathl3:def2:ghee";
    let input = text.to_vec();
    let var = tr_variant_serde::benc().inplace().parse(&input).expect("valid benc");
    drop(input);
    let map = var.get_if__2::<tr_variant__Map>().expect("map");
    assert_eq!(map.value_if::<&[u8]>(TR_KEY_name), Some(&b"abc"[..]));
    let path = map.vec_[map.find__2(TR_KEY_path)].1.get_if__2::<tr_variant__Vector>().expect("list");
    assert_eq!(path[0].value_if__2::<&[u8]>(), Some(&b"def"[..]));
    assert_eq!(path[1].value_if__2::<&[u8]>(), Some(&b"gh"[..]));
    assert_eq!(tr_variant_serde::benc().to_string(&var), text.to_vec());
}

fn bug31_map_with(n: usize) -> tr_variant__Map {
    let mut map = tr_variant__Map::new();
    for key in 1..=n {
        map.try_emplace(key, key as i64);
    }
    map.vec_.shrink_to_fit();
    map
}

// C++ `reserve(n)` asks for a total capacity of n, not n more slots.
#[test]
fn bug31_map_reserve_is_total_capacity() {
    let mut map = bug31_map_with(64);
    map.reserve(100);
    let cap = map.vec_.capacity();
    assert!((100..164).contains(&cap), "capacity {cap}: reserve(100) on 64 entries must ask for 100 in total");
}

#[test]
fn bug31_list_and_dict_reserve_are_total_capacity() {
    let mut list = tr_variant::make_vector(0);
    for i in 0..64 {
        list.get_if::<tr_variant__Vector>().unwrap().push(tr_variant::new__2(i as i64));
    }
    list.get_if::<tr_variant__Vector>().unwrap().shrink_to_fit();
    tr_variantListReserve(Some(&mut list), 64);
    let cap = list.get_if__2::<tr_variant__Vector>().unwrap().capacity();
    assert!((128..192).contains(&cap), "list capacity {cap}: size 64 + reserve 64 asks for 128 in total");

    let mut dict = tr_variant::new__2(bug31_map_with(64));
    tr_variantDictReserve(Some(&mut dict), 64);
    let cap = dict.get_if__2::<tr_variant__Map>().unwrap().vec_.capacity();
    assert!((128..192).contains(&cap), "dict capacity {cap}: size 64 + reserve 64 asks for 128 in total");
}

#[test]
fn bug31_merge_does_not_overallocate() {
    let mut dest = tr_variant::new__2(bug31_map_with(64));
    let src = tr_variant::new__2(bug31_map_with(64));
    dest.merge(&src);
    let map = dest.get_if__2::<tr_variant__Map>().unwrap();
    assert_eq!(map.size(), 64);
    let cap = map.vec_.capacity();
    assert!((128..192).contains(&cap), "capacity {cap}: merging 64 keys into 64 asks for 128 in total");
}

// make_raw / tr_variantListAddRaw / tr_variantDictAddRaw take a byte slice (VARIANT-B3), empty slices included.
#[test]
fn bug31_add_raw_takes_slices() {
    let mut dict = tr_variant::make_map(0);
    tr_variantDictAddRaw(Some(&mut dict), TR_KEY_name, &[]);
    tr_variantDictAddRaw(Some(&mut dict), TR_KEY_path, b"\x00\x01raw");
    let mut list = tr_variant::make_vector(0);
    tr_variantListAddRaw(Some(&mut list), b"ab\x00c");
    tr_variantListAddRaw(Some(&mut list), &[]);
    let raw = tr_variant::make_raw(b"\xffz");
    let map = dict.get_if__2::<tr_variant__Map>().unwrap();
    assert_eq!(map.value_if::<&[u8]>(TR_KEY_name), Some(&b""[..]));
    assert_eq!(map.value_if::<&[u8]>(TR_KEY_path), Some(&b"\x00\x01raw"[..]));
    let vec = list.get_if__2::<tr_variant__Vector>().unwrap();
    assert_eq!(vec[0].value_if__2::<&[u8]>(), Some(&b"ab\x00c"[..]));
    assert_eq!(vec[1].value_if__2::<&[u8]>(), Some(&b""[..]));
    assert_eq!(raw.value_if__2::<&[u8]>(), Some(&b"\xffz"[..]));
}

// BUG-32 regression tests (BENC-B5, JSON-B7, UB-variant_benc-001, X-DEBUG-ASSERTS).

fn bug32_benc_error(input: &[u8]) -> (bool, i32, Vec<u8>) {
    let mut stack = benc::ParserStack::<8>::new();
    let mut handler = benc::BasicHandler::<'_, 8>::new();
    let mut error = tr_error::new();
    let ok = benc::parse_with_error(input, &mut stack, &mut handler, &mut error).is_ok();
    (ok, error.code(), error.message().to_vec())
}

// BENC-B5: empty and truncated input set a tr_error.
#[test]
fn bug32_benc_empty_and_truncated_input_set_error() {
    let (ok, code, msg) = bug32_benc_error(b"");
    assert!(!ok);
    assert_eq!(code, libc::EILSEQ);
    assert_eq!(msg, b"no bencoded data to parse".to_vec());
    let (ok, code, msg) = bug32_benc_error(b"d3:foo");
    assert!(!ok);
    assert_eq!(code, libc::EILSEQ);
    assert_eq!(msg, b"premature end-of-data reached".to_vec());
}

// JSON-B7: integers above i64::MAX become positive doubles, not negative integers.
#[test]
fn bug32_json_u64_above_i64_max_is_positive_double() {
    let var = tr_variant_serde::json().parse(b"[18446744073709551615, 9223372036854775808, 5]").expect("json");
    let list = var.get_if__2::<tr_variant__Vector>().expect("list");
    assert_eq!(list[0].value_if__2::<f64>(), Some(18446744073709551615u64 as f64));
    assert_eq!(list[1].value_if__2::<f64>(), Some(9223372036854775808u64 as f64));
    assert_eq!(list[2].value_if__2::<i64>(), Some(5));
}

// JSON-B7: storing a u64/usize above i64::MAX saturates instead of wrapping negative.
#[test]
fn bug32_val_u64_saturates() {
    assert_eq!(tr_variant::new__2(u64::MAX).value_if__2::<i64>(), Some(i64::MAX));
    assert_eq!(tr_variant::new__2(usize::MAX).value_if__2::<i64>(), Some(i64::MAX));
}

// UB-variant_benc-001: huge and non-finite doubles serialise without a panic.
#[test]
fn bug32_benc_write_huge_and_nonfinite_doubles() {
    let body_of = |v: f64| -> String {
        let out = String::from_utf8(tr_variant_serde::benc().to_string(&tr_variant::new__2(v))).unwrap();
        let (len, body) = out.split_once(':').expect("len:body");
        assert_eq!(len.parse::<usize>().unwrap(), body.len(), "{out}");
        body.to_string()
    };
    assert!(body_of(1e300).len() > 64 && body_of(1e300).starts_with("1000"));
    assert!(body_of(-1e308).starts_with("-1"));
    assert_eq!(body_of(f64::NAN), "nan");
    assert_eq!(body_of(f64::INFINITY), "inf");
    assert_eq!(body_of(f64::NEG_INFINITY), "-inf");
}

// X-DEBUG-ASSERTS: duplicate and empty JSON keys are accepted (no debug assert).
#[test]
fn bug32_json_duplicate_and_empty_keys_do_not_assert() {
    let var = tr_variant_serde::json().parse(br#"{"a":1,"a":2,"":3,"b":4}"#).expect("json");
    let map = var.get_if__2::<tr_variant__Map>().expect("map");
    // no key is dropped (BUG-34 rework): duplicates share one entry (last value wins), the empty key is kept
    assert_eq!(map.size(), 3);
    assert_eq!(map.value_if::<i64>(TR_KEY_NONE), Some(3));
    assert_eq!(map.iter_keys().find(|(k, _)| k.bytes() == b"a").and_then(|(_, v)| v.value_if__2::<i64>()), Some(2));
}

// ---- RW-05 golden tests: pin the behaviour of the variant API layer (they pass unchanged before and after the rewrite) ----

fn rw05_leaves() -> Vec<tr_variant> {
    vec![
        tr_variant::new(),
        tr_variant::new__2(nullptr_t),
        tr_variant::new__2(true),
        tr_variant::new__2(false),
        tr_variant::new__2(1i64),
        tr_variant::new__2(0i64),
        tr_variant::new__2(-7i64),
        tr_variant::new__2(2.5f64),
        tr_variant::new__2(b"true".to_vec()),
        tr_variant::new__2(b"false".to_vec()),
        tr_variant::new__2(b"3.5".to_vec()),
        tr_variant::new__2(&b"owned"[..]),
        tr_variant::unmanaged_string(b"static"),
        tr_variant::make_vector(2),
        tr_variant::make_map(2),
    ]
}

#[test]
fn rw05_golden_accessors_per_type() {
    // (index, holds Vec<u8>, holds &[u8], int, bool, real, str)
    type Row = (usize, bool, bool, Option<i64>, Option<bool>, Option<f64>, Option<Vec<u8>>);
    let expected: Vec<Row> = vec![
        (0, false, false, None, None, None, None),
        (1, false, false, None, None, None, None),
        (2, false, false, Some(1), Some(true), None, None),
        (2, false, false, Some(0), Some(false), None, None),
        (3, false, false, Some(1), Some(true), Some(1.0), None),
        (3, false, false, Some(0), Some(false), Some(0.0), None),
        (3, false, false, Some(-7), None, Some(-7.0), None),
        (4, false, false, None, None, Some(2.5), None),
        (5, true, true, None, Some(true), None, Some(b"true".to_vec())),
        (5, true, true, None, Some(false), None, Some(b"false".to_vec())),
        (5, true, true, None, None, Some(3.5), Some(b"3.5".to_vec())),
        (5, true, true, None, None, None, Some(b"owned".to_vec())),
        (6, false, true, None, None, None, Some(b"static".to_vec())),
        (7, false, false, None, None, None, None),
        (8, false, false, None, None, None, None),
    ];
    let leaves = rw05_leaves();
    assert_eq!(leaves.len(), expected.len());
    for (i, (v, e)) in leaves.iter().zip(expected.iter()).enumerate() {
        let got: Row = (
            v.index(),
            v.holds_alternative::<Vec<u8>>(),
            v.holds_alternative::<&[u8]>(),
            v.value_if__2::<i64>(),
            v.value_if__2::<bool>(),
            v.value_if__2::<f64>(),
            v.value_if__2::<&[u8]>().map(|s| s.to_vec()),
        );
        assert_eq!(&got, e, "leaf #{i}");
        assert_eq!(v.has_value(), i != 0, "leaf #{i}");
        assert_eq!(v.get_if__2::<()>().is_some(), i == 0, "leaf #{i}");
        assert_eq!(v.get_if__2::<nullptr_t>().is_some(), i == 1, "leaf #{i}");
        assert_eq!(v.get_if__2::<bool>().copied(), if i == 2 { Some(true) } else if i == 3 { Some(false) } else { None });
        assert_eq!(v.get_if__2::<i64>().is_some(), (4..=6).contains(&i), "leaf #{i}");
        assert_eq!(v.get_if__2::<f64>().copied(), if i == 7 { Some(2.5) } else { None });
        assert_eq!(v.get_if__2::<Vec<u8>>().is_some(), (8..=11).contains(&i), "leaf #{i}");
        assert_eq!(v.get_if__2::<&'static [u8]>().is_some(), i == 12, "leaf #{i}");
        assert_eq!(v.get_if__2::<tr_variant__Vector>().is_some(), i == 13, "leaf #{i}");
        assert_eq!(v.get_if__2::<tr_variant__Map>().is_some(), i == 14, "leaf #{i}");
        assert_eq!(v.holds_alternative::<tr_variant__Vector>(), i == 13);
        assert_eq!(v.holds_alternative::<tr_variant__Map>(), i == 14);
        assert_eq!(v.value_if__2::<nullptr_t>().is_some(), i == 1, "leaf #{i}");
    }
    // mutable accessors
    let mut v = tr_variant::new__2(5i64);
    *v.get_if::<i64>().unwrap() = 9;
    assert_eq!(v.value_if::<i64>(), Some(9));
    assert!(v.get_if::<bool>().is_none());
    v.clear();
    assert_eq!(v.index(), 0);
    // integer conversions saturate/stay as before
    assert_eq!(tr_variant::new__2(7u8).value_if__2::<i64>(), Some(7));
    assert_eq!(tr_variant::new__2(-3i32).value_if__2::<i64>(), Some(-3));
    assert_eq!(tr_variant::new__2(u32::MAX).value_if__2::<i64>(), Some(u32::MAX as i64));
    assert_eq!(tr_variant::new__2(Some(c"cs")).value_if__2::<&[u8]>(), Some(&b"cs"[..]));
    assert_eq!(tr_variant::new__2(None::<&std::ffi::CStr>).value_if__2::<&[u8]>(), Some(&b""[..]));
    assert_eq!(tr_variant::new__2(c"cs2").value_if__2::<&[u8]>(), Some(&b"cs2"[..]));
}

fn rw05_tree() -> tr_variant {
    let mut root = tr_variant::make_map(8);
    {
        let map = root.get_if::<tr_variant__Map>().unwrap();
        map.insert_or_assign(TR_KEY_name, &b"alpha"[..]);
        map.insert_or_assign(TR_KEY_length, 42i64);
        map.insert_or_assign(TR_KEY_comment, tr_variant::unmanaged_string(b"static comment"));
        map.insert_or_assign(TR_KEY_encoding, 2.5f64);
        map.insert_or_assign(TR_KEY_source, true);
        let (files, _) = map.try_emplace(TR_KEY_files, tr_variant::make_vector(3));
        let list = files.get_if::<tr_variant__Vector>().unwrap();
        list.push(tr_variant::new__2(1i64));
        list.push(tr_variant::new__2(&b"two"[..]));
        let mut inner = tr_variant::make_map(1);
        inner.get_if::<tr_variant__Map>().unwrap().insert_or_assign(TR_KEY_announce, -3i64);
        list.push(inner);
        list.push(tr_variant::new__2(nullptr_t));
    }
    root
}

#[test]
fn rw05_golden_map_find_visit_merge() {
    let mut root = rw05_tree();
    {
        let map = root.get_if__2::<tr_variant__Map>().unwrap();
        assert_eq!(map.size(), 6);
        assert!(!map.empty());
        assert!(map.contains(TR_KEY_name) && !map.contains(TR_KEY_info));
        assert_eq!(map.find__2(TR_KEY_name), 0);
        assert_eq!(map.find__2(TR_KEY_files), 5);
        assert_eq!(map.find__2(TR_KEY_info), map.end__2());
        assert_eq!(map.begin__2(), 0);
        assert_eq!(map.cbegin(), 0);
        assert_eq!(map.cend(), 6);
        assert_eq!(map.value_if::<i64>(TR_KEY_length), Some(42));
        assert_eq!(map.value_if::<&[u8]>(TR_KEY_name), Some(&b"alpha"[..]));
        assert_eq!(map.value_if::<&[u8]>(TR_KEY_comment), Some(&b"static comment"[..]));
        assert_eq!(map.value_if::<bool>(TR_KEY_source), Some(true));
        assert_eq!(map.value_if::<f64>(TR_KEY_encoding), Some(2.5));
        assert_eq!(map.value_if::<i64>(TR_KEY_info), None);
        assert!(map.find_if__2::<i64>(TR_KEY_length).is_some());
        assert!(map.find_if__2::<i64>(TR_KEY_name).is_none());
        assert!(map.find_if__2::<tr_variant__Vector>(TR_KEY_files).is_some());
        let keys: Vec<Vec<u8>> = map.iter_keys().map(|(k, _)| k.bytes().to_vec()).collect();
        assert_eq!(keys, vec![b"name".to_vec(), b"length".to_vec(), b"comment".to_vec(), b"encoding".to_vec(), b"source".to_vec(), b"files".to_vec()]);
    }
    {
        let map = root.get_if::<tr_variant__Map>().unwrap();
        let it = map.find(TR_KEY_length);
        assert_eq!(it, 1);
        assert_ne!(it, map.end());
        assert_eq!(map.begin(), 0);
        assert!(map.find_if::<i64>(TR_KEY_length).is_some());
        assert!(map.replace_key(TR_KEY_length, TR_KEY_info));
        assert!(!map.replace_key(TR_KEY_length, TR_KEY_info));
        assert!(!map.replace_key(TR_KEY_name, TR_KEY_info));
        assert_eq!(map.erase(TR_KEY_info), 1);
        assert_eq!(map.erase(TR_KEY_info), 0);
        let (v, inserted) = map.insert_or_assign(TR_KEY_name, 5i64);
        assert!(!inserted);
        assert_eq!(v.value_if::<i64>(), Some(5));
        let (v, inserted) = map.try_emplace(TR_KEY_name, 6i64);
        assert!(!inserted);
        assert_eq!(v.value_if::<i64>(), Some(5));
        let (_, inserted) = map.try_emplace(TR_KEY_length, 6i64);
        assert!(inserted);
        assert_eq!(map.operator_index(&TR_KEY_length).value_if::<i64>(), Some(6));
        assert_eq!(map.operator_index(&TR_KEY_info).index(), 0);
    }
    // visit__2 dispatches on the alternative; counts per index over a tree walk
    struct Count<'a>(&'a mut [usize; 9]);
    impl tr_variant__Visitor for Count<'_> {
        type Output = ();
        fn operator_call(&mut self, _: &()) { self.0[0] += 1; }
        fn operator_call__2(&mut self, _: &nullptr_t) { self.0[1] += 1; }
        fn operator_call__3(&mut self, _: &bool) { self.0[2] += 1; }
        fn operator_call__4(&mut self, _: &i64) { self.0[3] += 1; }
        fn operator_call__5(&mut self, _: &f64) { self.0[4] += 1; }
        fn operator_call__6(&mut self, _: &Vec<u8>) { self.0[5] += 1; }
        fn operator_call__7(&mut self, _: &[u8]) { self.0[6] += 1; }
        fn operator_call__8(&mut self, _: &tr_variant__Vector) { self.0[7] += 1; }
        fn operator_call__9(&mut self, _: &tr_variant__Map) { self.0[8] += 1; }
    }
    fn walk(v: &tr_variant, counts: &mut [usize; 9]) {
        v.visit__2(Count(counts));
        if let Some(m) = v.get_if__2::<tr_variant__Map>() {
            m.iter_keys().for_each(|(_, c)| walk(c, counts));
        }
        if let Some(l) = v.get_if__2::<tr_variant__Vector>() {
            l.iter().for_each(|c| walk(c, counts));
        }
    }
    let tree = rw05_tree();
    let mut counts = [0usize; 9];
    walk(&tree, &mut counts);
    assert_eq!(counts, [0, 1, 1, 3, 1, 2, 1, 1, 2]);
    // mutable visit
    struct Bump;
    impl tr_variant__VisitorMut for Bump {
        type Output = bool;
        fn operator_call(&mut self, _: &mut ()) -> bool { false }
        fn operator_call__2(&mut self, _: &mut nullptr_t) -> bool { false }
        fn operator_call__3(&mut self, v: &mut bool) -> bool { *v = !*v; true }
        fn operator_call__4(&mut self, v: &mut i64) -> bool { *v += 1; true }
        fn operator_call__5(&mut self, v: &mut f64) -> bool { *v += 1.0; true }
        fn operator_call__6(&mut self, v: &mut Vec<u8>) -> bool { v.push(b'!'); true }
        fn operator_call__7(&mut self, _: &mut &'static [u8]) -> bool { false }
        fn operator_call__8(&mut self, v: &mut tr_variant__Vector) -> bool { v.clear(); true }
        fn operator_call__9(&mut self, _: &mut tr_variant__Map) -> bool { false }
    }
    let mut t = tr_variant::new__2(1i64);
    assert!(t.visit(Bump));
    assert_eq!(t.value_if__2::<i64>(), Some(2));
    let mut t = tr_variant::new__2(&b"s"[..]);
    assert!(t.visit(Bump));
    assert_eq!(t.value_if__2::<&[u8]>(), Some(&b"s!"[..]));
    assert!(!tr_variant::unmanaged_string(b"x").visit(Bump));
    // merge: scalars replace, vectors replace, maps merge key by key
    let mut dst = rw05_tree();
    let mut src = tr_variant::make_map(0);
    {
        let m = src.get_if::<tr_variant__Map>().unwrap();
        m.insert_or_assign(TR_KEY_length, 100i64);
        m.insert_or_assign(TR_KEY_info, &b"new"[..]);
        m.insert_or_assign(TR_KEY_files, tr_variant::make_vector(0));
    }
    dst.merge(&src);
    let m = dst.get_if__2::<tr_variant__Map>().unwrap();
    assert_eq!(m.size(), 7);
    assert_eq!(m.value_if::<i64>(TR_KEY_length), Some(100));
    assert_eq!(m.value_if::<&[u8]>(TR_KEY_info), Some(&b"new"[..]));
    assert_eq!(m.value_if::<&[u8]>(TR_KEY_name), Some(&b"alpha"[..]));
    assert_eq!(m.find_if__2::<tr_variant__Vector>(TR_KEY_files).unwrap().len(), 0);
    // clone is a deep merge into an empty variant
    let c = tr_variant_serde::benc().to_string(&rw05_tree().clone());
    assert_eq!(c, tr_variant_serde::benc().to_string(&rw05_tree()));
    let mut x = tr_variant::new__2(1i64);
    x.merge(&tr_variant::new__2(&b"str"[..]));
    assert_eq!(x.value_if__2::<&[u8]>(), Some(&b"str"[..]));
}

#[test]
fn rw05_golden_serialized_bytes() {
    let tree = rw05_tree();
    let benc = tr_variant_serde::benc().to_string(&tree);
    // record the exact bytes (sorted keys, as the serializer writes them)
    let json = tr_variant_serde::json().to_string(&tree);
    let benc_s = String::from_utf8(benc).unwrap();
    let json_s = String::from_utf8(json).unwrap();
    assert_eq!(benc_s, RW05_BENC);
    assert_eq!(json_s, RW05_JSON);
    let compact = String::from_utf8(tr_variant_serde::json().compact().to_string(&tree)).unwrap();
    assert_eq!(compact, RW05_JSON_COMPACT);
    // round trip
    let back = tr_variant_serde::benc().parse(benc_s.as_bytes()).unwrap();
    assert_eq!(tr_variant_serde::benc().to_string(&back), benc_s.as_bytes());
    let back = tr_variant_serde::json().parse(json_s.as_bytes()).unwrap();
    assert_eq!(tr_variant_serde::json().to_string(&back), json_s.as_bytes());
}
const RW05_BENC: &str = "d7:comment14:static comment8:encoding8:2.5000005:filesli1e3:twod8:announcei-3ee0:e6:lengthi42e4:name5:alpha6:sourcei1ee";
const RW05_JSON: &str = "{\n    \"comment\": \"static comment\",\n    \"encoding\": 2.5,\n    \"files\": [\n        1,\n        \"two\",\n        {\n            \"announce\": -3\n        },\n        null\n    ],\n    \"length\": 42,\n    \"name\": \"alpha\",\n    \"source\": true\n}";
const RW05_JSON_COMPACT: &str = "{\"comment\":\"static comment\",\"encoding\":2.5,\"files\":[1,\"two\",{\"announce\":-3},null],\"length\":42,\"name\":\"alpha\",\"source\":true}";

#[test]
fn rw05_golden_c_style_api() {
    let mut root = tr_variant::new();
    tr_variantInitDict(&mut root, 4);
    assert!(root.holds_alternative::<tr_variant__Map>());
    // the returned pointers are only compared with null
    assert!(!tr_variantDictAddInt(Some(&mut root), TR_KEY_length, 7).is_null());
    assert!(!tr_variantDictAddBool(Some(&mut root), TR_KEY_source, true).is_null());
    assert!(!tr_variantDictAddReal(Some(&mut root), TR_KEY_encoding, 1.5).is_null());
    assert!(!tr_variantDictAddStr(Some(&mut root), TR_KEY_name, b"nm").is_null());
    assert!(!tr_variantDictAddStrView(Some(&mut root), TR_KEY_comment, b"cm").is_null());
    assert!(!tr_variantDictAddRaw(Some(&mut root), TR_KEY_info, b"raw").is_null());
    assert!(!tr_variantDictAddList(Some(&mut root), TR_KEY_files, 2).is_null());
    assert!(!tr_variantDictAddDict(Some(&mut root), TR_KEY_announce, 1).is_null());
    let (mut i, mut b, mut r) = (0i64, false, 0.0f64);
    assert!(tr_variantDictFindInt(Some(&mut root), TR_KEY_length, Some(&mut i)) && i == 7);
    assert!(!tr_variantDictFindInt(Some(&mut root), TR_KEY_name, Some(&mut i)) && i == 7);
    assert!(tr_variantDictFindInt(Some(&mut root), TR_KEY_source, None));
    assert!(tr_variantGetBool(tr_variantDictFind(Some(&mut root), TR_KEY_source).map(|c| &*c), Some(&mut b)) && b);
    assert!(tr_variantGetReal(tr_variantDictFind(Some(&mut root), TR_KEY_encoding).map(|c| &*c), Some(&mut r)) && r == 1.5);
    assert!(tr_variantGetInt(tr_variantDictFind(Some(&mut root), TR_KEY_length).map(|c| &*c), Some(&mut i)) && i == 7);
    assert!(tr_variantDictFind(Some(&mut root), TR_KEY_info).is_some());
    assert!(tr_variantDictFind(None, TR_KEY_info).is_none());
    let find_sv = |root: &mut tr_variant, key: tr_quark| -> Option<Vec<u8>> {
        let mut sv: &[u8] = b"";
        tr_variantDictFindStrView(Some(root), key, Some(&mut sv)).then(|| sv.to_vec())
    };
    assert_eq!(find_sv(&mut root, TR_KEY_name), Some(b"nm".to_vec()));
    assert_eq!(find_sv(&mut root, TR_KEY_comment), Some(b"cm".to_vec()));
    assert_eq!(find_sv(&mut root, TR_KEY_length), None);
    let (mut p, mut n): (*const u8, usize) = (std::ptr::null(), 0);
    assert!(tr_variantDictFindRaw(Some(&mut root), TR_KEY_info, &mut p, &mut n) && n == 3);
    assert!(!tr_variantDictFindRaw(Some(&mut root), TR_KEY_length, &mut p, &mut n));
    let mut child: *mut tr_variant = std::ptr::null_mut();
    assert!(tr_variantDictFindList(Some(&mut root), TR_KEY_files, &mut child) && !child.is_null());
    assert!(!tr_variantDictFindList(Some(&mut root), TR_KEY_announce, &mut child));
    assert!(tr_variantDictFindDict(Some(&mut root), TR_KEY_announce, &mut child));
    assert!(!tr_variantDictFindDict(Some(&mut root), TR_KEY_files, &mut child));
    // lists
    let mut list = tr_variant::new();
    tr_variantInitList(&mut list, 4);
    assert_eq!(tr_variantListSize(Some(&list)), 0);
    assert_eq!(tr_variantListSize(None), 0);
    assert_eq!(tr_variantListSize(Some(&root)), 0);
    assert!(!tr_variantListAdd(Some(&mut list)).is_null());
    tr_variantListAddInt(Some(&mut list), 1);
    tr_variantListAddReal(Some(&mut list), 2.0);
    tr_variantListAddBool(Some(&mut list), true);
    tr_variantListAddStr(Some(&mut list), b"s");
    tr_variantListAddRaw(Some(&mut list), b"r");
    tr_variantListAddList(Some(&mut list), 0);
    tr_variantListAddDict(Some(&mut list), 0);
    assert_eq!(tr_variantListSize(Some(&list)), 8);
    assert!(tr_variantListChild(Some(&mut list), 7) != std::ptr::null_mut());
    assert!(tr_variantListChild(Some(&mut list), 8).is_null());
    assert!(tr_variantListChild(None, 0).is_null());
    assert!(tr_variantListRemove(Some(&mut list), 0));
    assert!(!tr_variantListRemove(Some(&mut list), 7));
    assert!(!tr_variantListRemove(Some(&mut root), 0));
    assert_eq!(tr_variantListSize(Some(&list)), 7);
    tr_variantListReserve(Some(&mut list), 10);
    tr_variantDictReserve(Some(&mut root), 10);
    // dict child / remove
    let (mut key, mut val): (tr_quark, *mut tr_variant) = (0, std::ptr::null_mut());
    assert!(tr_variantDictChild(Some(&mut root), 0, &mut key, &mut val) && key == TR_KEY_length && !val.is_null());
    assert!(!tr_variantDictChild(Some(&mut root), 99, &mut key, &mut val));
    assert!(tr_variantDictRemove(Some(&mut root), TR_KEY_length));
    assert!(!tr_variantDictRemove(Some(&mut root), TR_KEY_length));
    assert!(!tr_variantDictRemove(Some(&mut list), TR_KEY_length));
    assert!(!tr_variantDictRemove(None, TR_KEY_length));
    // merge dicts
    let mut tgt = tr_variant::new();
    tr_variantInitDict(&mut tgt, 0);
    tr_variantDictAddInt(Some(&mut tgt), TR_KEY_length, 1);
    tr_variantMergeDicts(&mut tgt, &root);
    assert_eq!(tgt.get_if__2::<tr_variant__Map>().unwrap().size(), 8);
    assert_eq!(tr_variantListSize(Some(&list)), 7);
    // key-from-bytes add keeps unknown keys by bytes
    let k = tr_variant__MapKey::from_bytes(b"rw05-unknown-key-xyz");
    assert!(!tr_variantDictAddKey(Some(&mut tgt), k).is_null());
    assert_eq!(tgt.get_if__2::<tr_variant__Map>().unwrap().size(), 9);
}
