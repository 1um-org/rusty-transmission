use crate::*;
use std::ffi::c_void;
//@ upstream: tests/libtransmission/web-utils-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h>
//| #define setenv(key, value, unused) SetEnvironmentVariableA(key, value)
//| #define unsetenv(key) SetEnvironmentVariableA(key, nullptr)
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/web-utils.h>
use crate::web_utils::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using WebUtilsTest = ::libtransmission::test::TransmissionTest;
pub type WebUtilsTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(WebUtilsTest, urlParse)
//| {
TEST_F!(WebUtilsTest, urlParse, |this| {
//|     auto url = "http://1"sv;
let mut url = sv!("http://1");
//|     auto parsed = tr_urlParse(url);
let mut parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("1"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("1"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("1"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("1"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ(""sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(""sv, parsed->query);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().query });
//|     EXPECT_EQ(""sv, parsed->fragment);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().fragment });
//|     EXPECT_EQ(80, parsed->port);
EXPECT_EQ!(80, parsed.as_ref().unwrap().port);
//|
//|     url = "http://www.some-tracker.org/some/path"sv;
url = sv!("http://www.some-tracker.org/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("www.some-tracker.org"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("www.some-tracker.org"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("some-tracker"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("some-tracker"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("/some/path"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/some/path"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(""sv, parsed->query);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().query });
//|     EXPECT_EQ(""sv, parsed->fragment);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().fragment });
//|     EXPECT_EQ(80, parsed->port);
EXPECT_EQ!(80, parsed.as_ref().unwrap().port);
//|
//|     url = "http://www.some-tracker.org:8080/some/path"sv;
url = sv!("http://www.some-tracker.org:8080/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("www.some-tracker.org"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("www.some-tracker.org"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("some-tracker"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("some-tracker"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("/some/path"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/some/path"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(""sv, parsed->query);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().query });
//|     EXPECT_EQ(""sv, parsed->fragment);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().fragment });
//|     EXPECT_EQ(8080, parsed->port);
EXPECT_EQ!(8080, parsed.as_ref().unwrap().port);
//|
//|     url = "http://www.some-tracker.org:8080/some/path?key=val&foo=bar#fragment"sv;
url = sv!("http://www.some-tracker.org:8080/some/path?key=val&foo=bar#fragment");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("www.some-tracker.org"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("www.some-tracker.org"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("some-tracker"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("some-tracker"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("/some/path"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/some/path"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ("key=val&foo=bar"sv, parsed->query);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("key=val&foo=bar"), unsafe { &*parsed.as_ref().unwrap().query });
//|     EXPECT_EQ("fragment"sv, parsed->fragment);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("fragment"), unsafe { &*parsed.as_ref().unwrap().fragment });
//|     EXPECT_EQ(8080, parsed->port);
EXPECT_EQ!(8080, parsed.as_ref().unwrap().port);
//|
//|     url = "http://www.some-tracker.org:invalid/some/path"sv;
url = sv!("http://www.some-tracker.org:invalid/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_FALSE(parsed);
EXPECT_FALSE!(parsed.is_some());
//|
//|     url = "http://www.some-tracker.org:/some/path"sv;
url = sv!("http://www.some-tracker.org:/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_FALSE(parsed);
EXPECT_FALSE!(parsed.is_some());
//|
//|     url = "http://www.some-tracker.org:0/some/path"sv;
url = sv!("http://www.some-tracker.org:0/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_FALSE(parsed);
EXPECT_FALSE!(parsed.is_some());
//|
//|     url = "http://www.some-tracker.org:-1/some/path"sv;
url = sv!("http://www.some-tracker.org:-1/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_FALSE(parsed);
EXPECT_FALSE!(parsed.is_some());
//|
//|     url = "http://www.some-tracker.org:65536/some/path"sv;
url = sv!("http://www.some-tracker.org:65536/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_FALSE(parsed);
EXPECT_FALSE!(parsed.is_some());
//|
//|     url =
//|         "magnet:"
//|         "?xt=urn:btih:14ffe5dd23188fd5cb53a1d47f1289db70abf31e"
//|         "&dn=ubuntu_12_04_1_desktop_32_bit"
//|         "&tr=http%3A%2F%2Ftracker.publicbt.com%2Fannounce"
//|         "&tr=udp%3A%2F%2Ftracker.publicbt.com%3A80"
//|         "&ws=http%3A%2F%2Ftransmissionbt.com"sv;
url = sv!(concat!("magnet:", "?xt=urn:btih:14ffe5dd23188fd5cb53a1d47f1289db70abf31e", "&dn=ubuntu_12_04_1_desktop_32_bit", "&tr=http%3A%2F%2Ftracker.publicbt.com%2Fannounce", "&tr=udp%3A%2F%2Ftracker.publicbt.com%3A80", "&ws=http%3A%2F%2Ftransmissionbt.com"));
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("magnet"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("magnet"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ(""sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ(""sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ(""sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(
//|         "xt=urn:btih:14ffe5dd23188fd5cb53a1d47f1289db70abf31e"
//|         "&dn=ubuntu_12_04_1_desktop_32_bit"
//|         "&tr=http%3A%2F%2Ftracker.publicbt.com%2Fannounce"
//|         "&tr=udp%3A%2F%2Ftracker.publicbt.com%3A80"
//|         "&ws=http%3A%2F%2Ftransmissionbt.com"sv,
//|         parsed->query);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(concat!("xt=urn:btih:14ffe5dd23188fd5cb53a1d47f1289db70abf31e", "&dn=ubuntu_12_04_1_desktop_32_bit", "&tr=http%3A%2F%2Ftracker.publicbt.com%2Fannounce", "&tr=udp%3A%2F%2Ftracker.publicbt.com%3A80", "&ws=http%3A%2F%2Ftransmissionbt.com")), unsafe { &*parsed.as_ref().unwrap().query });
//|
//|     // test a host whose public suffix contains >1 dot
//|     url = "https://www.example.co.uk:8080/some/path"sv;
url = sv!("https://www.example.co.uk:8080/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("https"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("https"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("example"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("example"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("www.example.co.uk"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("www.example.co.uk"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("/some/path"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/some/path"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(8080, parsed->port);
EXPECT_EQ!(8080, parsed.as_ref().unwrap().port);
//|
//|     // test a host that lacks a subdomain
//|     url = "http://some-tracker.co.uk/some/other/path"sv;
url = sv!("http://some-tracker.co.uk/some/other/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("some-tracker"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("some-tracker"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("some-tracker.co.uk"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("some-tracker.co.uk"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("/some/other/path"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/some/other/path"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(80, parsed->port);
EXPECT_EQ!(80, parsed.as_ref().unwrap().port);
//|
//|     // test a host with an IPv4 address
//|     url = "https://127.0.0.1:8080/some/path"sv;
url = sv!("https://127.0.0.1:8080/some/path");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_TRUE(parsed);
EXPECT_TRUE!(parsed.is_some());
//|     EXPECT_EQ("https"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("https"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("127.0.0.1"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("127.0.0.1"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("127.0.0.1"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("127.0.0.1"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("/some/path"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/some/path"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(8080, parsed->port);
EXPECT_EQ!(8080, parsed.as_ref().unwrap().port);
//|
//|     // test a host with a bracketed IPv6 address and explicit port
//|     url = "http://[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]:8080/announce"sv;
url = sv!("http://[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]:8080/announce");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("/announce"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/announce"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(8080, parsed->port);
EXPECT_EQ!(8080, parsed.as_ref().unwrap().port);
//|
//|     // test a host with a bracketed IPv6 address and implicit port
//|     url = "http://[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]/announce"sv;
url = sv!("http://[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]/announce");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("[2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d]"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("/announce"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/announce"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(80, parsed->port);
EXPECT_EQ!(80, parsed.as_ref().unwrap().port);
//|
//|     // test a host with an unbracketed IPv6 address and implicit port
//|     url = "http://2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d/announce"sv;
url = sv!("http://2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d/announce");
//|     parsed = tr_urlParse(url);
parsed = tr_urlParse(url);
//|     EXPECT_EQ("http"sv, parsed->scheme);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("http"), unsafe { &*parsed.as_ref().unwrap().scheme });
//|     EXPECT_EQ("2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d"sv, parsed->sitename);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d"), unsafe { &*parsed.as_ref().unwrap().sitename });
//|     EXPECT_EQ("2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d"sv, parsed->host);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d"), unsafe { &*parsed.as_ref().unwrap().host });
//|     EXPECT_EQ("/announce"sv, parsed->path);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("/announce"), unsafe { &*parsed.as_ref().unwrap().path });
//|     EXPECT_EQ(80, parsed->port);
EXPECT_EQ!(80, parsed.as_ref().unwrap().port);
//| }
});
//|
//| TEST_F(WebUtilsTest, urlParseFuzz)
//| {
TEST_F!(WebUtilsTest, urlParseFuzz, |this| {
//|     auto buf = std::vector<char>{};
let mut buf: Vec<u8> = Vec::new();
//|
//|     for (size_t i = 0; i < 100000U; ++i)
//|     {
{
    let mut i: usize = 0;
    while i < 100000 {
//|         buf.resize(tr_rand_int(1024U));
buf.resize(tr_rand_int(1024u32) as usize, Default::default());
//|         tr_rand_buffer(std::data(buf), std::size(buf));
tr_rand_buffer(buf.as_mut_ptr() as *mut c_void, buf.len());
//|         (void)tr_urlParse({ std::data(buf), std::size(buf) });
// SAFETY: the slice covers exactly the bytes of buf, which is not resized while it is used
let _ = tr_urlParse(unsafe { shim::slice_from_raw_parts(buf.as_ptr(), buf.len()) });
//|     }
i = i.wrapping_add(1);
}
}
//| }
});
//|
//| TEST_F(WebUtilsTest, urlQueryEntries)
//| {
TEST_F!(WebUtilsTest, urlQueryEntries, |this| {
//|     auto parsed = tr_url_parsed_t{};
let mut parsed = tr_url_parsed_t::new();
//|     parsed.query = "a=1&b=two&c=si&d_has_no_val&e=&f&g=gee"sv;
parsed.query = sv!("a=1&b=two&c=si&d_has_no_val&e=&f&g=gee") as *const [u8];
//|
//|     auto const keyvals = parsed.query_entries();
let keyvals = parsed.query_entries();
//|     auto const end = std::cend(keyvals);
let end: usize = keyvals.len();
//|
//|     auto it = std::cbegin(keyvals);
let mut it: usize = 0;
//|     EXPECT_NE(end, it);
EXPECT_NE!(end, it);
//|     EXPECT_EQ("a"sv, it->first);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("a"), unsafe { &*keyvals[it].0 });
//|     EXPECT_EQ("1"sv, it->second);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("1"), unsafe { &*keyvals[it].1 });
//|
//|     ++it;
it = it.wrapping_add(1);
//|     EXPECT_NE(end, it);
EXPECT_NE!(end, it);
//|     EXPECT_EQ("b"sv, it->first);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("b"), unsafe { &*keyvals[it].0 });
//|     EXPECT_EQ("two"sv, it->second);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("two"), unsafe { &*keyvals[it].1 });
//|
//|     ++it;
it = it.wrapping_add(1);
//|     EXPECT_NE(end, it);
EXPECT_NE!(end, it);
//|     EXPECT_EQ("c"sv, it->first);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("c"), unsafe { &*keyvals[it].0 });
//|     EXPECT_EQ("si"sv, it->second);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("si"), unsafe { &*keyvals[it].1 });
//|
//|     ++it;
it = it.wrapping_add(1);
//|     EXPECT_NE(end, it);
EXPECT_NE!(end, it);
//|     EXPECT_EQ("d_has_no_val"sv, it->first);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("d_has_no_val"), unsafe { &*keyvals[it].0 });
//|     EXPECT_EQ(""sv, it->second);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*keyvals[it].1 });
//|
//|     ++it;
it = it.wrapping_add(1);
//|     EXPECT_NE(end, it);
EXPECT_NE!(end, it);
//|     EXPECT_EQ("e"sv, it->first);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("e"), unsafe { &*keyvals[it].0 });
//|     EXPECT_EQ(""sv, it->second);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*keyvals[it].1 });
//|
//|     ++it;
it = it.wrapping_add(1);
//|     EXPECT_NE(end, it);
EXPECT_NE!(end, it);
//|     EXPECT_EQ("f"sv, it->first);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("f"), unsafe { &*keyvals[it].0 });
//|     EXPECT_EQ(""sv, it->second);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!(""), unsafe { &*keyvals[it].1 });
//|
//|     ++it;
it = it.wrapping_add(1);
//|     EXPECT_NE(end, it);
EXPECT_NE!(end, it);
//|     EXPECT_EQ("g"sv, it->first);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("g"), unsafe { &*keyvals[it].0 });
//|     EXPECT_EQ("gee"sv, it->second);
// SAFETY: the view points into a string literal, which is 'static
EXPECT_EQ!(sv!("gee"), unsafe { &*keyvals[it].1 });
//|
//|     ++it;
it = it.wrapping_add(1);
//|     EXPECT_EQ(end, it);
EXPECT_EQ!(end, it);
//| }
});
//|
//| TEST_F(WebUtilsTest, urlIsValid)
//| {
TEST_F!(WebUtilsTest, urlIsValid, |this| {
//|     EXPECT_FALSE(tr_urlIsValid("hello world"sv));
EXPECT_FALSE!(tr_urlIsValid(sv!("hello world")));
//|     EXPECT_FALSE(tr_urlIsValid("http://www.💩.com/announce/"sv));
EXPECT_FALSE!(tr_urlIsValid(sv!("http://www.💩.com/announce/")));
//|     EXPECT_TRUE(tr_urlIsValid("http://www.example.com/announce/"sv));
EXPECT_TRUE!(tr_urlIsValid(sv!("http://www.example.com/announce/")));
//|     EXPECT_FALSE(tr_urlIsValid(""sv));
EXPECT_FALSE!(tr_urlIsValid(sv!("")));
//|     EXPECT_FALSE(tr_urlIsValid("com"sv));
EXPECT_FALSE!(tr_urlIsValid(sv!("com")));
//|     EXPECT_FALSE(tr_urlIsValid("www.example.com"sv));
EXPECT_FALSE!(tr_urlIsValid(sv!("www.example.com")));
//|     EXPECT_FALSE(tr_urlIsValid("://www.example.com"sv));
EXPECT_FALSE!(tr_urlIsValid(sv!("://www.example.com")));
//|     EXPECT_FALSE(tr_urlIsValid("zzz://www.example.com"sv)); // syntactically valid, but unsupported scheme
EXPECT_FALSE!(tr_urlIsValid(sv!("zzz://www.example.com")));
//|     EXPECT_TRUE(tr_urlIsValid("https://www.example.com"sv));
EXPECT_TRUE!(tr_urlIsValid(sv!("https://www.example.com")));
//|
//|     EXPECT_TRUE(tr_urlIsValid("sftp://www.example.com"sv));
EXPECT_TRUE!(tr_urlIsValid(sv!("sftp://www.example.com")));
//|     EXPECT_FALSE(tr_urlIsValidTracker("sftp://www.example.com"sv)); // unsupported tracker scheme
EXPECT_FALSE!(tr_urlIsValidTracker(sv!("sftp://www.example.com")));
//| }
});
//|
//| TEST_F(WebUtilsTest, urlPercentDecode)
//| {
TEST_F!(WebUtilsTest, urlPercentDecode, |this| {
//|     auto constexpr Tests = std::array<std::pair<std::string_view, std::string_view>, 13>{ {
//|         { "%-2"sv, "%-2"sv },
//|         { "%6 1"sv, "%6 1"sv },
//|         { "%6"sv, "%6"sv },
//|         { "%6%a"sv, "%6%a"sv },
//|         { "%61 "sv, "a "sv },
//|         { "%61"sv, "a"sv },
//|         { "%61a"sv, "aa"sv },
//|         { "%61b"sv, "ab"sv },
//|         { "%6a"sv, "j"sv },
//|         { "%FF"sv, "\xff"sv },
//|         { "%FF%00%ff"sv, "\xff\x00\xff"sv },
//|         { "%FG"sv, "%FG"sv },
//|         { "http%3A%2F%2Fwww.example.com%2F~user%2F%3Ftest%3D1%26test1%3D2"sv,
//|           "http://www.example.com/~user/?test=1&test1=2"sv },
//|     } };
const Tests: [(&[u8], &[u8]); 13] = [
    (sv!("%-2"), sv!("%-2")),
    (sv!("%6 1"), sv!("%6 1")),
    (sv!("%6"), sv!("%6")),
    (sv!("%6%a"), sv!("%6%a")),
    (sv!("%61 "), sv!("a ")),
    (sv!("%61"), sv!("a")),
    (sv!("%61a"), sv!("aa")),
    (sv!("%61b"), sv!("ab")),
    (sv!("%6a"), sv!("j")),
    (sv!("%FF"), b"\xff"),
    (sv!("%FF%00%ff"), b"\xff\x00\xff"),
    (sv!("%FG"), sv!("%FG")),
    (sv!("http%3A%2F%2Fwww.example.com%2F~user%2F%3Ftest%3D1%26test1%3D2"), sv!("http://www.example.com/~user/?test=1&test1=2")),
];
//|
//|     for (auto const& [encoded, decoded] : Tests)
//|     {
for (encoded, decoded) in Tests.iter() {
//|         EXPECT_EQ(decoded, tr_urlPercentDecode(encoded));
EXPECT_EQ!(*decoded, tr_urlPercentDecode(encoded));
//|     }
}
//| }
});
