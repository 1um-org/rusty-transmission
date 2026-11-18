use crate::*;
use std::ffi::c_void;
//@ upstream: tests/libtransmission/magnet-metainfo-test.cc
//| // This file Copyright (C) 2010-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t, std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/crypto-utils.h> // tr_rand_buffer()
use crate::crypto_utils::*;
//| #include <libtransmission/magnet-metainfo.h>
use crate::magnet_metainfo::*;
//| #include <libtransmission/tr-macros.h>
use crate::tr_macros::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using MagnetMetainfoTest = ::libtransmission::test::TransmissionTest;
pub type MagnetMetainfoTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(MagnetMetainfoTest, magnetParse)
//| {
TEST_F!(MagnetMetainfoTest, magnetParse, |this| {
//|     auto constexpr ExpectedHash = tr_sha1_digest_t{ std::byte{ 210 }, std::byte{ 53 },  std::byte{ 64 },  std::byte{ 16 },
//|                                                     std::byte{ 163 }, std::byte{ 202 }, std::byte{ 74 },  std::byte{ 222 },
//|                                                     std::byte{ 91 },  std::byte{ 116 }, std::byte{ 39 },  std::byte{ 187 },
//|                                                     std::byte{ 9 },   std::byte{ 58 },  std::byte{ 98 },  std::byte{ 163 },
//|                                                     std::byte{ 137 }, std::byte{ 159 }, std::byte{ 243 }, std::byte{ 129 } };
const ExpectedHash: tr_sha1_digest_t = [210, 53, 64, 16, 163, 202, 74, 222, 91, 116, 39, 187, 9, 58, 98, 163, 137, 159, 243, 129];
//|
//|     auto constexpr UriHex =
//|         "magnet:?xt=urn:btih:"
//|         "d2354010a3ca4ade5b7427bb093a62a3899ff381"
//|         "&dn=Display%20Name"
//|         "&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce"
//|         "&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce"
//|         "&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile"sv;
const UriHex: &[u8] = sv!("magnet:?xt=urn:btih:d2354010a3ca4ade5b7427bb093a62a3899ff381&dn=Display%20Name&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile");
//|
//|     auto constexpr UriHexWithEmptyValue =
//|         "magnet:?xt=urn:btih:"
//|         "d2354010a3ca4ade5b7427bb093a62a3899ff381"
//|         "&empty"
//|         "&dn=Display%20Name"
//|         "&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce"
//|         "&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce"
//|         "&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile"sv;
const UriHexWithEmptyValue: &[u8] = sv!("magnet:?xt=urn:btih:d2354010a3ca4ade5b7427bb093a62a3899ff381&empty&dn=Display%20Name&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile");
//|
//|     auto constexpr UriHexWithJunkValues =
//|         "magnet:?xt=urn:btih:"
//|         "d2354010a3ca4ade5b7427bb093a62a3899ff381"
//|         "&empty"
//|         "&empty_again"
//|         "&dn=Display%20Name"
//|         "&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce"
//|         "&empty_again"
//|         "&="
//|         "&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile"
//|         "&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce"sv;
const UriHexWithJunkValues: &[u8] = sv!("magnet:?xt=urn:btih:d2354010a3ca4ade5b7427bb093a62a3899ff381&empty&empty_again&dn=Display%20Name&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce&empty_again&=&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce");
//|
//|     auto constexpr UriBase32 =
//|         "magnet:?xt=urn:btih:"
//|         "2I2UAEFDZJFN4W3UE65QSOTCUOEZ744B"
//|         "&dn=Display%20Name"
//|         "&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce"
//|         "&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile"
//|         "&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce"sv;
const UriBase32: &[u8] = sv!("magnet:?xt=urn:btih:2I2UAEFDZJFN4W3UE65QSOTCUOEZ744B&dn=Display%20Name&tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce&ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile&tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce");
//|
//|     for (auto const& uri : { UriHex, UriHexWithEmptyValue, UriHexWithJunkValues, UriBase32 })
//|     {
for uri in [UriHex, UriHexWithEmptyValue, UriHexWithJunkValues, UriBase32].iter() {
//|         auto mm = tr_magnet_metainfo{};
let mut mm = tr_magnet_metainfo::new();
//|
//|         EXPECT_TRUE(mm.parseMagnet(uri));
EXPECT_TRUE!(mm.parseMagnet(uri, None));
//|         EXPECT_EQ(2U, std::size(mm.announce_list()));
EXPECT_EQ!(2, mm.announce_list().size());
//|         auto it = std::begin(mm.announce_list());
let mut it = mm.announce_list().begin();
//|         EXPECT_EQ(0U, it->tier);
EXPECT_EQ!(0, mm.announce_list().at(it).tier);
//|         EXPECT_EQ("http://tracker.openbittorrent.com/announce"sv, it->announce.sv());
EXPECT_EQ!(sv!("http://tracker.openbittorrent.com/announce"), mm.announce_list().at(it).announce.sv());
//|         EXPECT_EQ("http://tracker.openbittorrent.com/scrape"sv, it->scrape.sv());
EXPECT_EQ!(sv!("http://tracker.openbittorrent.com/scrape"), mm.announce_list().at(it).scrape.sv());
//|         ++it;
it = it.wrapping_add(1);
//|         EXPECT_EQ(1U, it->tier);
EXPECT_EQ!(1, mm.announce_list().at(it).tier);
//|         EXPECT_EQ("http://tracker.opentracker.org/announce", it->announce.sv());
EXPECT_EQ!(b"http://tracker.opentracker.org/announce", mm.announce_list().at(it).announce.sv());
//|         EXPECT_EQ("http://tracker.opentracker.org/scrape", it->scrape.sv());
EXPECT_EQ!(b"http://tracker.opentracker.org/scrape", mm.announce_list().at(it).scrape.sv());
//|         EXPECT_EQ(1U, mm.webseed_count());
EXPECT_EQ!(1, mm.webseed_count());
//|         EXPECT_EQ("http://server.webseed.org/path/to/file"sv, mm.webseed(0));
EXPECT_EQ!(sv!("http://server.webseed.org/path/to/file"), mm.webseed(0));
//|         EXPECT_EQ("Display Name"sv, mm.name());
EXPECT_EQ!(sv!("Display Name"), mm.name());
//|         EXPECT_EQ(ExpectedHash, mm.info_hash());
EXPECT_EQ!(ExpectedHash, *mm.info_hash());
//|     }
}
//|
//|     for (auto const& uri : { "2I2UAEFDZJFN4W3UE65QSOTCUOEZ744B"sv, "d2354010a3ca4ade5b7427bb093a62a3899ff381"sv })
//|     {
for uri in [sv!("2I2UAEFDZJFN4W3UE65QSOTCUOEZ744B"), sv!("d2354010a3ca4ade5b7427bb093a62a3899ff381")].iter() {
//|         auto mm = tr_magnet_metainfo{};
let mut mm = tr_magnet_metainfo::new();
//|
//|         EXPECT_TRUE(mm.parseMagnet(uri));
EXPECT_TRUE!(mm.parseMagnet(uri, None));
//|         EXPECT_EQ(0U, std::size(mm.announce_list()));
EXPECT_EQ!(0, mm.announce_list().size());
//|         EXPECT_EQ(0U, mm.webseed_count());
EXPECT_EQ!(0, mm.webseed_count());
//|         EXPECT_EQ(ExpectedHash, mm.info_hash());
EXPECT_EQ!(ExpectedHash, *mm.info_hash());
//|     }
}
//| }
});
//|
//| TEST_F(MagnetMetainfoTest, parseMagnetFuzzRegressions)
//| {
TEST_F!(MagnetMetainfoTest, parseMagnetFuzzRegressions, |this| {
//|     static auto constexpr Tests = std::array<std::string_view, 1>{
//|         "UICOl7RLjChs/QZZwNH4sSQwuH890UMHuoxoWBmMkr0=",
//|     };
const Tests: [&[u8]; 1] = [sv!("UICOl7RLjChs/QZZwNH4sSQwuH890UMHuoxoWBmMkr0=")];
//|
//|     for (auto const& test : Tests)
//|     {
for test in Tests.iter() {
//|         auto mm = tr_magnet_metainfo{};
let mut mm = tr_magnet_metainfo::new();
//|         mm.parseMagnet(tr_base64_decode(test));
mm.parseMagnet(&tr_base64_decode(test), None);
//|     }
}
//| }
});
//|
//| TEST_F(MagnetMetainfoTest, parseMagnetFuzz)
//| {
TEST_F!(MagnetMetainfoTest, parseMagnetFuzz, |this| {
//|     auto buf = std::array<char, 1024>{};
let mut buf: [u8; 1024] = [0; 1024];
//|
//|     for (size_t i = 0; i < 100000; ++i)
//|     {
{
    let mut i: usize = 0;
    while i < 100000 {
//|         auto const len = static_cast<size_t>(tr_rand_int(1024U));
let len: usize = tr_rand_int(1024u32) as usize;
//|         tr_rand_buffer(std::data(buf), len);
tr_rand_buffer_slice(&mut buf[..len]);
//|         auto mm = tr_magnet_metainfo{};
let mut mm = tr_magnet_metainfo::new();
//|         EXPECT_FALSE(mm.parseMagnet({ std::data(buf), len }));
let uv: &[u8] = &buf[..len];
EXPECT_FALSE!(mm.parseMagnet(uv, None));
//|     }
i = i.wrapping_add(1);
}
}
//| }
});

// Rust-only regression test for BUG-27 (audit A07-B8): a hybrid magnet's btmh (v2) hash was stored in info_hash2_
// but info_hash2_str_ stayed empty, so info_hash2_string() returned "" for every magnet.
#[test]
fn hybrid_magnet_sets_info_hash2_string() {
    let uri = b"magnet:?xt=urn:btih:d2354010a3ca4ade5b7427bb093a62a3899ff381&xt=urn:btmh:1220\
0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let mut mm = tr_magnet_metainfo::new();
    assert!(mm.parseMagnet(uri, None));
    assert_eq!(
        mm.info_hash2_string().sv(),
        b"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    );
}

// UNS-11 golden test (Rust-only): a base32 btih decodes to the same digest as its hex form, and the magnet string
// written back percent-encodes the name, tracker and webseed (pins base32_to_sha1 and the tr_urlPercentEncode calls).
#[test]
fn uns11_base32_btih_matches_hex_and_magnet_round_trips() {
    // 20 bytes 0x00..0x13 in base32 and hex
    let hex = b"000102030405060708090a0b0c0d0e0f10111213";
    let b32 = b"AAAQEAYEAUDAOCAJBIFQYDIOB4IBCEQT";
    let mut a = tr_magnet_metainfo::new();
    assert!(a.parseMagnet(&[&b"magnet:?xt=urn:btih:"[..], &b32[..]].concat(), None));
    let mut b = tr_magnet_metainfo::new();
    assert!(b.parseMagnet(&[&b"magnet:?xt=urn:btih:"[..], &hex[..]].concat(), None));
    assert_eq!(a.info_hash(), b.info_hash());
    assert_eq!(a.info_hash_string().sv(), &hex[..]);
    let link = b"magnet:?xt=urn:btih:000102030405060708090a0b0c0d0e0f10111213&dn=a%20b%26c&tr=http%3A%2F%2Ft.example%2Fannounce&ws=http%3A%2F%2Fw.example%2Ff";
    let mut c = tr_magnet_metainfo::new();
    assert!(c.parseMagnet(link, None));
    assert_eq!(c.name().as_slice(), b"a b&c");
    assert_eq!(c.webseed_count(), 1);
    assert_eq!(c.magnet().as_slice(), &link[..]);
    let mut d = tr_magnet_metainfo::new();
    assert!(d.parseMagnet(&c.magnet(), None));
    assert_eq!(d.info_hash(), c.info_hash());
}
