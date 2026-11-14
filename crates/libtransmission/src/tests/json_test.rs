use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: tests/libtransmission/json-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #define LIBTRANSMISSION_VARIANT_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C++ standard library]
//| #include <locale>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| class JSONTest : public ::testing::TestWithParam<char const*>
//| {
//| protected:
// [no-equivalent: access specifier]
//|     static void SetUpTestSuite()
//|     {
impl JSONTest {
    pub(crate) fn SetUpTestSuite() {
//|         tr_lib_init();
tr_lib_init();
//|     }
    }
}
//|
//|     void SetUp() override
//|     {
impl JSONTest {
    pub(crate) fn SetUp(&mut self) {
//|         ::testing::TestWithParam<char const*>::SetUp();
// [no-equivalent: gtest base SetUp is empty]
//|
//|         auto const* locale_str = GetParam();
let locale_str: *const c_char = *self.GetParam();
//|         old_locale_ = tr_locale_set_global(locale_str);
self.old_locale_ = tr_locale_set_global(locale_str);
//|         if (!old_locale_)
//|         {
if self.old_locale_.is_none() {
//|             GTEST_SKIP();
GTEST_SKIP!();
//|         }
}
//|     }
    }
}
//|
//|     void TearDown() override
//|     {
impl JSONTest {
    pub(crate) fn TearDown(&mut self) {
//|         if (old_locale_)
//|         {
if self.old_locale_.is_some() {
//|             tr_locale_set_global(*old_locale_);
tr_locale_set_global__2(self.old_locale_.as_ref().unwrap());
//|         }
}
//|
//|         ::testing::TestWithParam<char const*>::TearDown();
// [no-equivalent: gtest base TearDown is empty]
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     std::optional<std::locale> old_locale_;
// [no-equivalent: field; see struct JSONTest below]
//| };
#[repr(C)]
pub struct JSONTest {
    param: *const c_char,
    old_locale_: Option<std_locale>,
}
impl Fixture for JSONTest {
    fn __new() -> Self {
        JSONTest { param: std::ptr::null(), old_locale_: None }
    }
    fn SetUpTestSuite() {
        JSONTest::SetUpTestSuite()
    }
    fn SetUp(&mut self) {
        JSONTest::SetUp(self)
    }
    fn TearDown(&mut self) {
        JSONTest::TearDown(self)
    }
}
impl WithParam<*const c_char> for JSONTest {
    fn GetParam(&self) -> &*const c_char {
        &self.param
    }
    fn set_param(&mut self, p: *const c_char) {
        self.param = p;
    }
}
//|
//| TEST_P(JSONTest, testElements)
//| {
TEST_P!(JSONTest, testElements, |this| {
//|     static auto constexpr In = std::string_view{
//|         "{ \"string\": \"hello world\","
//|         "  \"escaped\": \"bell \\b formfeed \\f linefeed \\n carriage return \\r tab \\t\","
//|         "  \"int\": 5, "
//|         "  \"float\": 6.5, "
//|         "  \"true\": true, "
//|         "  \"false\": false, "
//|         "  \"null\": null }"
//|     };
// [gap: adjacent string literal concatenation]
const In: &[u8] = sv!(concat!(
    "{ \"string\": \"hello world\",",
    "  \"escaped\": \"bell \\b formfeed \\f linefeed \\n carriage return \\r tab \\t\",",
    "  \"int\": 5, ",
    "  \"float\": 6.5, ",
    "  \"true\": true, ",
    "  \"false\": false, ",
    "  \"null\": null }"
));
//|
//|     // Same as In, just formatted differently
//|     static auto constexpr Out = std::string_view{
//|         // clang-format off
//|         "{"
//|             "\"escaped\":\"bell \\b formfeed \\f linefeed \\n carriage return \\r tab \\t\","
//|             "\"false\":false,"
//|             "\"float\":6.5,"
//|             "\"int\":5,"
//|             "\"null\":null,"
//|             "\"string\":\"hello world\","
//|             "\"true\":true"
//|         "}"
//|         // clang-format on
//|     };
// [gap: adjacent string literal concatenation]
const Out: &[u8] = sv!(concat!(
    "{",
    "\"escaped\":\"bell \\b formfeed \\f linefeed \\n carriage return \\r tab \\t\",",
    "\"false\":false,",
    "\"float\":6.5,",
    "\"int\":5,",
    "\"null\":null,",
    "\"string\":\"hello world\",",
    "\"true\":true",
    "}"
));
//|
//|     auto serde = tr_variant_serde::json().inplace().compact();
let mut serde = tr_variant_serde::json();
serde.inplace().compact();
//|     auto var = serde.parse(In).value_or(tr_variant{});
let mut var = serde.parse(In).unwrap_or(tr_variant::new());
//|     auto const* const map = var.get_if<tr_variant::Map>();
let map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|
//|     auto sv = map->value_if<std::string_view>(tr_quark_new("string"sv));
let mut sv = map.as_ref().unwrap().value_if::<&[u8]>(tr_quark_new(sv!("string")));
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("hello world"sv, *sv);
EXPECT_EQ!(sv!("hello world"), sv.unwrap());
//|
//|     sv = map->value_if<std::string_view>(tr_quark_new("escaped"sv));
sv = map.as_ref().unwrap().value_if::<&[u8]>(tr_quark_new(sv!("escaped")));
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("bell \b formfeed \f linefeed \n carriage return \r tab \t"sv, *sv);
EXPECT_EQ!(sv!("bell \x08 formfeed \x0c linefeed \n carriage return \r tab \t"), sv.unwrap());
//|
//|     auto i = map->value_if<int64_t>(tr_quark_new("int"sv));
let mut i = map.as_ref().unwrap().value_if::<i64>(tr_quark_new(sv!("int")));
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(5, *i);
EXPECT_EQ!(5, i.unwrap());
//|
//|     auto d = map->value_if<double>(tr_quark_new("float"sv));
let d = map.as_ref().unwrap().value_if::<f64>(tr_quark_new(sv!("float")));
//|     ASSERT_TRUE(d);
ASSERT_TRUE!(d.is_some());
//|     EXPECT_EQ(65, int(*d * 10));
EXPECT_EQ!(65, (d.unwrap() * 10.0) as i32);
//|
//|     auto b = map->value_if<bool>(tr_quark_new("true"sv));
let mut b = map.as_ref().unwrap().value_if::<bool>(tr_quark_new(sv!("true")));
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_TRUE(*b);
EXPECT_TRUE!(b.unwrap());
//|
//|     b = map->value_if<bool>(tr_quark_new("false"sv));
b = map.as_ref().unwrap().value_if::<bool>(tr_quark_new(sv!("false")));
//|     ASSERT_TRUE(b);
ASSERT_TRUE!(b.is_some());
//|     EXPECT_FALSE(*b);
EXPECT_FALSE!(b.unwrap());
//|
//|     auto n = map->value_if<std::nullptr_t>(tr_quark_new("null"sv));
let n = map.as_ref().unwrap().value_if::<nullptr_t>(tr_quark_new(sv!("null")));
//|     EXPECT_TRUE(n);
EXPECT_TRUE!(n.is_some());
//|
//|     EXPECT_EQ(serde.to_string(var), Out);
EXPECT_EQ!(serde.to_string(&var), Out);
//| }
});
//|
//| TEST_P(JSONTest, testUtf8)
//| {
TEST_P!(JSONTest, testUtf8, |this| {
//|     auto in = "{ \"key\": \"Letöltések\" }"sv;
let mut r#in = sv!("{ \"key\": \"Letöltések\" }");
//|     tr_quark const key = tr_quark_new("key"sv);
let key: tr_quark = tr_quark_new(sv!("key"));
//|
//|     auto serde = tr_variant_serde::json().inplace().compact();
let mut serde = tr_variant_serde::json();
serde.inplace().compact();
//|     auto var = serde.parse(in).value_or(tr_variant{});
let mut var = serde.parse(r#in).unwrap_or(tr_variant::new());
//|     auto* map = var.get_if<tr_variant::Map>();
let mut map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|     auto sv = map->value_if<std::string_view>(key);
let mut sv = map.as_ref().unwrap().value_if::<&[u8]>(key);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("Letöltések"sv, *sv);
EXPECT_EQ!(sv!("Letöltések"), sv.unwrap());
//|     var.clear();
var.clear();
//|
//|     in = R"({ "key": "\u005C" })"sv;
r#in = sv!(r#"{ "key": "\u005C" }"#);
//|     var = serde.parse(in).value_or(tr_variant{});
var = serde.parse(r#in).unwrap_or(tr_variant::new());
//|     map = var.get_if<tr_variant::Map>();
map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|     sv = map->value_if<std::string_view>(key);
sv = map.as_ref().unwrap().value_if::<&[u8]>(key);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("\\"sv, *sv);
EXPECT_EQ!(sv!("\\"), sv.unwrap());
//|     var.clear();
var.clear();
//|
//|     /**
//|      * 1. Feed it JSON-escaped nonascii to the JSON decoder.
//|      * 2. Confirm that the result is UTF-8.
//|      * 3. Feed the same UTF-8 back into the JSON encoder.
//|      * 4. Confirm that the result is UTF-8.
//|      * 5. Dogfood that result back into the parser.
//|      * 6. Confirm that the result is UTF-8.
//|      */
//|     in = R"({ "key": "Let\u00f6lt\u00e9sek" })"sv;
r#in = sv!(r#"{ "key": "Let\u00f6lt\u00e9sek" }"#);
//|     var = serde.parse(in).value_or(tr_variant{});
var = serde.parse(r#in).unwrap_or(tr_variant::new());
//|     map = var.get_if<tr_variant::Map>();
map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|     sv = map->value_if<std::string_view>(key);
sv = map.as_ref().unwrap().value_if::<&[u8]>(key);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("Letöltések"sv, *sv);
EXPECT_EQ!(sv!("Letöltések"), sv.unwrap());
//|     auto json = serde.to_string(var);
let mut json = serde.to_string(&var);
//|     var.clear();
var.clear();
//|
//|     EXPECT_FALSE(std::empty(json));
EXPECT_FALSE!(json.is_empty());
//|     EXPECT_EQ(R"({"key":"Letöltések"})"sv, json);
EXPECT_EQ!(sv!(r#"{"key":"Letöltések"}"#), json);
//|     var = serde.parse(json).value_or(tr_variant{});
var = serde.parse(&json).unwrap_or(tr_variant::new());
//|     map = var.get_if<tr_variant::Map>();
map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|     sv = map->value_if<std::string_view>(key);
sv = map.as_ref().unwrap().value_if::<&[u8]>(key);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("Letöltések"sv, *sv);
EXPECT_EQ!(sv!("Letöltések"), sv.unwrap());
//|
//|     // Test string known to be prone to locale issues
//|     // https://github.com/transmission/transmission/issues/5967
//|     var.clear();
var.clear();
//|     var = tr_variant::make_map(1U);
var = tr_variant::make_map(1);
//|     map = var.get_if<tr_variant::Map>();
map = var.get_if::<tr_variant__Map>();
//|     map->try_emplace(key, "Дыскаграфія"sv);
map.as_mut().unwrap().try_emplace(key, sv!("Дыскаграфія"));
//|     json = serde.to_string(var);
json = serde.to_string(&var);
//|     EXPECT_EQ(R"({"key":"Дыскаграфія"})"sv, json);
EXPECT_EQ!(sv!(r#"{"key":"Дыскаграфія"}"#), json);
//|     var = serde.parse(json).value_or(tr_variant{});
var = serde.parse(&json).unwrap_or(tr_variant::new());
//|     map = var.get_if<tr_variant::Map>();
map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|     sv = map->value_if<std::string_view>(key);
sv = map.as_ref().unwrap().value_if::<&[u8]>(key);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("Дыскаграфія"sv, *sv);
EXPECT_EQ!(sv!("Дыскаграфія"), sv.unwrap());
//|
//|     // Thinking emoji 🤔
//|     var.clear();
var.clear();
//|     var = tr_variant::make_map(1U);
var = tr_variant::make_map(1);
//|     map = var.get_if<tr_variant::Map>();
map = var.get_if::<tr_variant__Map>();
//|     map->try_emplace(key, "\xf0\x9f\xa4\x94"sv);
map.as_mut().unwrap().try_emplace(key, &b"\xf0\x9f\xa4\x94"[..]);
//|     json = serde.to_string(var);
json = serde.to_string(&var);
//|     EXPECT_EQ("{\"key\":\"\xf0\x9f\xa4\x94\"}"sv, json);
EXPECT_EQ!(&b"{\"key\":\"\xf0\x9f\xa4\x94\"}"[..], json);
//|     var = serde.parse(json).value_or(tr_variant{});
var = serde.parse(&json).unwrap_or(tr_variant::new());
//|     map = var.get_if<tr_variant::Map>();
map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|     sv = map->value_if<std::string_view>(key);
sv = map.as_ref().unwrap().value_if::<&[u8]>(key);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("\xf0\x9f\xa4\x94"sv, *sv);
EXPECT_EQ!(&b"\xf0\x9f\xa4\x94"[..], sv.unwrap());
//| }
});
//|
//| TEST_P(JSONTest, test1)
//| {
TEST_P!(JSONTest, test1, |this| {
//|     static auto constexpr Input =
//|         "{\n"
//|         "    \"headers\": {\n"
//|         "        \"type\": \"request\",\n"
//|         "        \"tag\": 666\n"
//|         "    },\n"
//|         "    \"body\": {\n"
//|         "        \"name\": \"torrent-info\",\n"
//|         "        \"arguments\": {\n"
//|         "            \"ids\": [ 7, 10 ]\n"
//|         "        }\n"
//|         "    }\n"
//|         "}\n"sv;
// [gap: adjacent string literal concatenation]
const Input: &[u8] = sv!(concat!(
    "{\n",
    "    \"headers\": {\n",
    "        \"type\": \"request\",\n",
    "        \"tag\": 666\n",
    "    },\n",
    "    \"body\": {\n",
    "        \"name\": \"torrent-info\",\n",
    "        \"arguments\": {\n",
    "            \"ids\": [ 7, 10 ]\n",
    "        }\n",
    "    }\n",
    "}\n"
));
//|
//|     auto serde = tr_variant_serde::json();
let mut serde = tr_variant_serde::json();
//|     auto var = serde.inplace().parse(Input).value_or(tr_variant{});
let mut var = serde.inplace().parse(Input).unwrap_or(tr_variant::new());
//|     auto* map = var.get_if<tr_variant::Map>();
let mut map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|
//|     auto* headers = map->find_if<tr_variant::Map>(tr_quark_new("headers"sv));
let mut headers = map.as_mut().unwrap().find_if::<tr_variant__Map>(tr_quark_new(sv!("headers")));
//|     ASSERT_NE(headers, nullptr);
ASSERT_TRUE!(headers.is_some());
//|     auto sv = headers->value_if<std::string_view>(tr_quark_new("type"sv));
let mut sv = headers.as_ref().unwrap().value_if::<&[u8]>(tr_quark_new(sv!("type")));
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("request"sv, *sv);
EXPECT_EQ!(sv!("request"), sv.unwrap());
//|     auto i = headers->value_if<int64_t>(TR_KEY_tag);
let mut i = headers.as_ref().unwrap().value_if::<i64>(TR_KEY_tag);
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(666, *i);
EXPECT_EQ!(666, i.unwrap());
//|     auto* body = map->find_if<tr_variant::Map>(tr_quark_new("body"sv));
let mut body = map.as_mut().unwrap().find_if::<tr_variant__Map>(tr_quark_new(sv!("body")));
//|     ASSERT_NE(body, nullptr);
ASSERT_TRUE!(body.is_some());
//|     sv = body->value_if<std::string_view>(TR_KEY_name);
sv = body.as_ref().unwrap().value_if::<&[u8]>(TR_KEY_name);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("torrent-info"sv, *sv);
EXPECT_EQ!(sv!("torrent-info"), sv.unwrap());
//|     auto* args = body->find_if<tr_variant::Map>(tr_quark_new("arguments"sv));
let mut args = body.as_mut().unwrap().find_if::<tr_variant__Map>(tr_quark_new(sv!("arguments")));
//|     ASSERT_NE(args, nullptr);
ASSERT_TRUE!(args.is_some());
//|     auto* ids = args->find_if<tr_variant::Vector>(TR_KEY_ids);
let mut ids = args.as_mut().unwrap().find_if::<tr_variant__Vector>(TR_KEY_ids);
//|     ASSERT_NE(ids, nullptr);
ASSERT_TRUE!(ids.is_some());
//|     EXPECT_EQ(2U, std::size(*ids));
EXPECT_EQ!(2, ids.as_ref().unwrap().len());
//|     i = (*ids)[0].value_if<int64_t>();
i = ids.as_mut().unwrap()[0].value_if::<i64>();
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(7, *i);
EXPECT_EQ!(7, i.unwrap());
//|     i = (*ids)[1].value_if<int64_t>();
i = ids.as_mut().unwrap()[1].value_if::<i64>();
//|     ASSERT_TRUE(i);
ASSERT_TRUE!(i.is_some());
//|     EXPECT_EQ(10, *i);
EXPECT_EQ!(10, i.unwrap());
//| }
});
//|
//| TEST_P(JSONTest, test2)
//| {
TEST_P!(JSONTest, test2, |this| {
//|     static auto constexpr Input = " "sv;
const Input: &[u8] = sv!(" ");
//|     auto var = tr_variant_serde::json().inplace().parse(Input);
let var = tr_variant_serde::json().inplace().parse(Input);
//|     EXPECT_FALSE(var.has_value());
EXPECT_FALSE!(var.is_some());
//| }
});
//|
//| TEST_P(JSONTest, test3)
//| {
TEST_P!(JSONTest, test3, |this| {
//|     static auto constexpr Input =
//|         "{ \"error\": 2,"
//|         "  \"error_string\": \"torrent not registered with this tracker 6UHsVW'*C\","
//|         "  \"eta\": 262792,"
//|         "  \"id\": 25,"
//|         "  \"left_until_done\": 2275655680 }"sv;
// [gap: adjacent string literal concatenation]
const Input: &[u8] = sv!(concat!(
    "{ \"error\": 2,",
    "  \"error_string\": \"torrent not registered with this tracker 6UHsVW'*C\",",
    "  \"eta\": 262792,",
    "  \"id\": 25,",
    "  \"left_until_done\": 2275655680 }"
));
//|
//|     auto var = tr_variant_serde::json().inplace().parse(Input).value_or(tr_variant{});
let mut var = tr_variant_serde::json().inplace().parse(Input).unwrap_or(tr_variant::new());
//|     auto* map = var.get_if<tr_variant::Map>();
let mut map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|
//|     auto sv = map->value_if<std::string_view>(TR_KEY_error_string);
let mut sv = map.as_ref().unwrap().value_if::<&[u8]>(TR_KEY_error_string);
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("torrent not registered with this tracker 6UHsVW'*C"sv, *sv);
EXPECT_EQ!(sv!("torrent not registered with this tracker 6UHsVW'*C"), sv.unwrap());
//| }
});
//|
//| TEST_P(JSONTest, unescape)
//| {
TEST_P!(JSONTest, unescape, |this| {
//|     static auto constexpr Input = R"({ "string-1": "\/usr\/lib" })"sv;
const Input: &[u8] = sv!(r#"{ "string-1": "\/usr\/lib" }"#);
//|
//|     auto var = tr_variant_serde::json().inplace().parse(Input).value_or(tr_variant{});
let mut var = tr_variant_serde::json().inplace().parse(Input).unwrap_or(tr_variant::new());
//|     auto* map = var.get_if<tr_variant::Map>();
let mut map = var.get_if::<tr_variant__Map>();
//|     ASSERT_NE(map, nullptr);
ASSERT_TRUE!(map.is_some());
//|
//|     auto sv = map->value_if<std::string_view>(tr_quark_new("string-1"sv));
let mut sv = map.as_ref().unwrap().value_if::<&[u8]>(tr_quark_new(sv!("string-1")));
//|     ASSERT_TRUE(sv);
ASSERT_TRUE!(sv.is_some());
//|     EXPECT_EQ("/usr/lib"sv, *sv);
EXPECT_EQ!(sv!("/usr/lib"), sv.unwrap());
//| }
});
//|
//| TEST_P(JSONTest, parseJsonFuzz)
//| {
TEST_P!(JSONTest, parseJsonFuzz, |this| {
//|     auto serde = tr_variant_serde::json().inplace();
let mut serde = tr_variant_serde::json();
serde.inplace();
//|
//|     auto var = serde.parse({ nullptr, 0U });
// SAFETY: the length is 0, so slice_from_raw_parts returns an empty slice without reading the null pointer
let var = serde.parse(unsafe { shim::slice_from_raw_parts(std::ptr::null::<u8>(), 0) });
//|     EXPECT_FALSE(var);
EXPECT_FALSE!(var.is_some());
//|
//|     auto buf = std::vector<char>{};
let mut buf: Vec<u8> = Vec::new();
//|     for (size_t i = 0; i < 100000U; ++i)
//|     {
{
    let mut i: usize = 0;
    while i < 100000 {
//|         buf.resize(tr_rand_int(1024U));
buf.resize(tr_rand_int(1024u32) as usize, 0);
//|         tr_rand_buffer(std::data(buf), std::size(buf));
tr_rand_buffer(buf.as_mut_ptr() as *mut c_void, buf.len());
//|
//|         (void)serde.parse({ std::data(buf), std::size(buf) });
// SAFETY: buf.as_ptr() and buf.len() describe the live Vec buffer
let _ = serde.parse(unsafe { shim::slice_from_raw_parts(buf.as_ptr(), buf.len()) });
//|     }
i = i.wrapping_add(1);
    }
}
//| }
});
//|
//| INSTANTIATE_TEST_SUITE_P( //
//|     JSON,
//|     JSONTest,
//|     ::testing::Values( //
//|         "C",
//|         "da_DK.UTF-8",
//|         "fr_FR.UTF-8",
//|         "ru_RU.UTF-8"));
INSTANTIATE_TEST_SUITE_P!(
    JSON,
    JSONTest,
    [testElements, testUtf8, test1, test2, test3, unescape, parseJsonFuzz],
    [c"C".as_ptr(), c"da_DK.UTF-8".as_ptr(), c"fr_FR.UTF-8".as_ptr(), c"ru_RU.UTF-8".as_ptr()]
);
