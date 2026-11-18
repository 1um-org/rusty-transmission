use crate::*;
//@ upstream: tests/libtransmission/torrent-metainfo-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
use libc;
use std::ffi::c_void;
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C/C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C/C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/log.h>
use crate::log::*;
//| #include <libtransmission/torrent-metainfo.h>
use crate::torrent_metainfo::*;
//| #include <libtransmission/torrent.h>
use crate::torrent::*;
use crate::torrent_ctor::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: #include of gtest; see crate::shim::gtest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
use crate::shim::strings::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| using TorrentMetainfoTest = SessionTest;
pub type TorrentMetainfoTest = SessionTest;
//|
//| TEST_F(TorrentMetainfoTest, magnetLink)
//| {
TEST_F!(TorrentMetainfoTest, magnetLink, |_this| {
//|     // background info @ http://wiki.theory.org/BitTorrent_Magnet-URI_Webseeding
//|     auto constexpr MagnetLink =
//|         "magnet:?"
//|         "xt=urn:btih:14ffe5dd23188fd5cb53a1d47f1289db70abf31e"
//|         "&dn=ubuntu_12_04_1_desktop_32_bit"
//|         "&tr=http%3A%2F%2Ftracker.publicbt.com%2Fannounce"
//|         "&tr=udp%3A%2F%2Ftracker.publicbt.com%3A80"
//|         "&ws=http%3A%2F%2Ftransmissionbt.com"sv;
    const MagnetLink: &[u8] = sv!("magnet:?xt=urn:btih:14ffe5dd23188fd5cb53a1d47f1289db70abf31e&dn=ubuntu_12_04_1_desktop_32_bit&tr=http%3A%2F%2Ftracker.publicbt.com%2Fannounce&tr=udp%3A%2F%2Ftracker.publicbt.com%3A80&ws=http%3A%2F%2Ftransmissionbt.com");
//|
//|     auto metainfo = tr_torrent_metainfo{};
    let mut metainfo = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(metainfo.parseMagnet(MagnetLink));
    EXPECT_TRUE!(metainfo.base.parseMagnet(MagnetLink, None));
//|     EXPECT_EQ(0U, metainfo.file_count()); // because it's a magnet link
    EXPECT_EQ!(0, metainfo.file_count());
//|     EXPECT_EQ(2U, std::size(metainfo.announce_list()));
    EXPECT_EQ!(2, metainfo.base.announce_list().size());
//|     EXPECT_EQ(MagnetLink, metainfo.magnet());
    EXPECT_EQ!(MagnetLink, metainfo.base.magnet());
//| }
});
//|
//| #define BEFORE_PATH \
//|     "d10:created by25:Transmission/2.82 (14160)13:creation datei1402280218e8:encoding5:UTF-84:infod5:filesld6:lengthi2e4:pathl"
macro_rules! BEFORE_PATH {
    () => {
        "d10:created by25:Transmission/2.82 (14160)13:creation datei1402280218e8:encoding5:UTF-84:infod5:filesld6:lengthi2e4:pathl"
    };
}
//| #define AFTER_PATH \
//|     "eed6:lengthi2e4:pathl5:b.txteee4:name3:foo12:piece lengthi32768e6:pieces20:aaaaaaaaaaaaaaaaaaaa7:privatei0eee"
macro_rules! AFTER_PATH {
    () => {
        "eed6:lengthi2e4:pathl5:b.txteee4:name3:foo12:piece lengthi32768e6:pieces20:aaaaaaaaaaaaaaaaaaaa7:privatei0eee"
    };
}
//|
//| // FIXME: split these into parameterized tests?
//| TEST_F(TorrentMetainfoTest, bucket)
//| {
TEST_F!(TorrentMetainfoTest, bucket, |_this| {
//|     struct LocalTest
//|     {
    struct LocalTest {
//|         std::string_view benc;
        benc: &'static [u8],
//|         bool expected_parse_result;
        expected_parse_result: bool,
//|     };
    }
//|
//|     static auto constexpr Tests = std::array<LocalTest, 12U>{ {
//|         { BEFORE_PATH "5:a.txt" AFTER_PATH, true },
//|         // allow empty components, but not =all= empty components, see bug #5517
//|         { BEFORE_PATH "0:5:a.txt" AFTER_PATH, true },
//|         { BEFORE_PATH "0:0:" AFTER_PATH, false },
//|         // allow path separators in a filename (replaced with '_')
//|         { BEFORE_PATH "7:a/a.txt" AFTER_PATH, true },
//|         // allow "." components (skipped)
//|         { BEFORE_PATH "1:.5:a.txt" AFTER_PATH, true },
//|         { BEFORE_PATH "5:a.txt1:." AFTER_PATH, true },
//|         // allow ".." components (replaced with "__")
//|         { BEFORE_PATH "2:..5:a.txt" AFTER_PATH, true },
//|         { BEFORE_PATH "5:a.txt2:.." AFTER_PATH, true },
//|         // fail when coming across an invalid character
//|         { "dhe", false },
//|         { "d10:longer than 10 characterse", false },
//|         // fail when string is too short
//|         { "d10:short", false },
//|         // fail on empty string
//|         { "", false },
//|     } };
    const Tests: [LocalTest; 12] = [
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "5:a.txt", AFTER_PATH!())), expected_parse_result: true },
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "0:5:a.txt", AFTER_PATH!())), expected_parse_result: true },
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "0:0:", AFTER_PATH!())), expected_parse_result: false },
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "7:a/a.txt", AFTER_PATH!())), expected_parse_result: true },
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "1:.5:a.txt", AFTER_PATH!())), expected_parse_result: true },
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "5:a.txt1:.", AFTER_PATH!())), expected_parse_result: true },
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "2:..5:a.txt", AFTER_PATH!())), expected_parse_result: true },
        LocalTest { benc: sv!(concat!(BEFORE_PATH!(), "5:a.txt2:..", AFTER_PATH!())), expected_parse_result: true },
        LocalTest { benc: sv!("dhe"), expected_parse_result: false },
        LocalTest { benc: sv!("d10:longer than 10 characterse"), expected_parse_result: false },
        LocalTest { benc: sv!("d10:short"), expected_parse_result: false },
        LocalTest { benc: sv!(""), expected_parse_result: false },
    ];
//|
//|     tr_logSetLevel(TR_LOG_OFF);
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level is process-global
    let old_level = tr_logGetLevel();
    tr_logSetLevel(TR_LOG_OFF);
//|
//|     for (auto const& [benc, expected_parse_result] : Tests)
//|     {
    for &LocalTest { benc, expected_parse_result } in Tests.iter() {
//|         auto metainfo = tr_torrent_metainfo{};
        let mut metainfo = tr_torrent_metainfo::new();
//|         EXPECT_EQ(expected_parse_result, metainfo.parse_benc(benc));
        EXPECT_EQ!(expected_parse_result, metainfo.parse_benc(benc, None));
//|     }
    }
    tr_logSetLevel(old_level);
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, parseBencFuzzRegressions)
//| {
TEST_F!(TorrentMetainfoTest, parseBencFuzzRegressions, |_this| {
//|     static auto constexpr Tests = std::array<std::string_view, 1>{
//|         "ZC/veNSVW0Ss+KGfMqH4DQqtYXzgmVi5oBi0XlxviLytlwwjf7MLanOcnS73eSB/iye83hVyvSWg27tPl5oqWdNEZ0euMbo7E8FH/xgTvUEOnBVgvPno50CyI7c5F2QTw16avUB7dvGzx5xIjzJ2qkD2BsNtOoiZI3skC6XwSifsDfJUN8NxHFiwvWxmZRLq2eQlE2wGxAW5aLj6U1MHDzPZ83+2o81pRyMr11bHmWFcNorTGLeOpHBd9veduHpNOKNwOatoXeb57jZCy1Zmu9y/wCuUx6DP3I5FGQ/t3AYh7w028Z/zgIlvWat6QjqSPp7j1nEbl6SNZNl1doGmusl9hvRsbaCq9b1XHpTDtQSJ8Owj07fph0p0ZVu5kJpQBfOGsHLh6ALVrTepptIvcnNW9+nauE+NJa2z+9Yla7780sCdBsGYZZA6HUr0J9GXES7+uRPPBwAl2YB1qWhCsOCClixTiAlwrsBl1bJ/a4FV04aU5jXDEYrpJMzdSAEoypDWMsn3Fc5umLqJ1jtqPqykKY0HjPrCkVAMmvmacauBzIj5Eg/uw0xtZp+wXdLQv8qyuXgsJs7dExZbgTgfPY4niTBpftM6YFQrCx/IxiMshYp7tMolykoed/8gZMm6yyWizzml4BlvnvY3+J2eVKRvS7QToRKxN5eFP9l/pflrK+8cHbwVnjQ1pE3hTQACmNIQHRTY2QoOGwG+HTwo48akfbJnjJ3F0iN6miy7lvv5u0p1rpbM2On5FJ3G98OYnzGIxf8BomHvVp/3eX6QJZUMZKsUTpgbRqg0AJH9FjiERQ9v6B25Va+Q0yV8z5DmiA5AgyIwkIzlSBAl0PYsNaw+rH06a93yBhAfK6EPSArYLjMI6o/1kF4UxNyfE+F79xbdCAKRAX3iJ7DH1GncFoIQ1fZd/uZaF9tXjViQ7P/sHuKdZvfLpvJq88JV5Pcdsfdlle86QAF4weB+k/k8f/xgvxRNbbcAfjLvEHhDBzfEvHkgFrW19WvLHyAqjjUovpecIu3KeCqwyOr1dHViUVelxqc5BklyGQ+Asd6GnWPSzO5Hamj4rYrapgogEup5PKm1j2CgL2HH2tySWwjgtOWbooGhsdBnCeQOsapCxwc6ALtudG4Q9RBu6A6pLUfFE3rm1RuvNGoJNHiEQ4BAFiqLpYJd4lR7V2fI6EIKug0dB3SpHpUeNCQbG67IM+kVe0I+vP3cECGOGXo="sv,
//|     };
    const Tests: [&[u8]; 1] = [sv!("ZC/veNSVW0Ss+KGfMqH4DQqtYXzgmVi5oBi0XlxviLytlwwjf7MLanOcnS73eSB/iye83hVyvSWg27tPl5oqWdNEZ0euMbo7E8FH/xgTvUEOnBVgvPno50CyI7c5F2QTw16avUB7dvGzx5xIjzJ2qkD2BsNtOoiZI3skC6XwSifsDfJUN8NxHFiwvWxmZRLq2eQlE2wGxAW5aLj6U1MHDzPZ83+2o81pRyMr11bHmWFcNorTGLeOpHBd9veduHpNOKNwOatoXeb57jZCy1Zmu9y/wCuUx6DP3I5FGQ/t3AYh7w028Z/zgIlvWat6QjqSPp7j1nEbl6SNZNl1doGmusl9hvRsbaCq9b1XHpTDtQSJ8Owj07fph0p0ZVu5kJpQBfOGsHLh6ALVrTepptIvcnNW9+nauE+NJa2z+9Yla7780sCdBsGYZZA6HUr0J9GXES7+uRPPBwAl2YB1qWhCsOCClixTiAlwrsBl1bJ/a4FV04aU5jXDEYrpJMzdSAEoypDWMsn3Fc5umLqJ1jtqPqykKY0HjPrCkVAMmvmacauBzIj5Eg/uw0xtZp+wXdLQv8qyuXgsJs7dExZbgTgfPY4niTBpftM6YFQrCx/IxiMshYp7tMolykoed/8gZMm6yyWizzml4BlvnvY3+J2eVKRvS7QToRKxN5eFP9l/pflrK+8cHbwVnjQ1pE3hTQACmNIQHRTY2QoOGwG+HTwo48akfbJnjJ3F0iN6miy7lvv5u0p1rpbM2On5FJ3G98OYnzGIxf8BomHvVp/3eX6QJZUMZKsUTpgbRqg0AJH9FjiERQ9v6B25Va+Q0yV8z5DmiA5AgyIwkIzlSBAl0PYsNaw+rH06a93yBhAfK6EPSArYLjMI6o/1kF4UxNyfE+F79xbdCAKRAX3iJ7DH1GncFoIQ1fZd/uZaF9tXjViQ7P/sHuKdZvfLpvJq88JV5Pcdsfdlle86QAF4weB+k/k8f/xgvxRNbbcAfjLvEHhDBzfEvHkgFrW19WvLHyAqjjUovpecIu3KeCqwyOr1dHViUVelxqc5BklyGQ+Asd6GnWPSzO5Hamj4rYrapgogEup5PKm1j2CgL2HH2tySWwjgtOWbooGhsdBnCeQOsapCxwc6ALtudG4Q9RBu6A6pLUfFE3rm1RuvNGoJNHiEQ4BAFiqLpYJd4lR7V2fI6EIKug0dB3SpHpUeNCQbG67IM+kVe0I+vP3cECGOGXo=")];
//|
//|     for (auto const& test : Tests)
//|     {
    for test in Tests {
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         tm.parse_benc(tr_base64_decode(test));
        tm.parse_benc(&tr_base64_decode(test), None);
//|     }
    }
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, parseBencFuzz)
//| {
TEST_F!(TorrentMetainfoTest, parseBencFuzz, |_this| {
//|     auto buf = std::vector<char>{};
    let mut buf: Vec<u8> = Vec::new();
//|
//|     for (size_t i = 0; i < 100000U; ++i)
//|     {
    for _ in 0..100000usize {
//|         buf.resize(tr_rand_int(1024U));
        buf.resize(tr_rand_int(1024u32) as usize, 0);
//|         tr_rand_buffer(std::data(buf), std::size(buf));
        tr_rand_buffer(buf.as_mut_ptr() as *mut c_void, buf.len());
//|         // std::cerr << '[' << tr_base64_encode({ std::data(buf), std::size(buf) }) << ']' << std::endl;
//|
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         tm.parse_benc({ std::data(buf), std::size(buf) });
        tm.parse_benc(&buf, None);
//|     }
    }
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, AndroidTorrent)
//| {
TEST_F!(TorrentMetainfoTest, AndroidTorrent, |this| {
//|     auto const filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, "/Android-x86 8.1 r6 iso.torrent"sv };
    let filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/Android-x86 8.1 r6 iso.torrent")));
//|
//|     auto* ctor = tr_ctorNew(session_);
    let ctor: *mut tr_ctor = tr_ctorNew(this.session_);
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_ctorSetMetainfoFromFile(ctor, filename.c_str(), &error));
    // SAFETY: ctor is live until tr_ctorFree() below.
    let set = tr_ctorSetMetainfoFromFile(unsafe { &mut *ctor }, c_str(filename.sv()).as_ptr(), Some(&mut error));
    EXPECT_TRUE!(set);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     auto const* const metainfo = tr_ctorGetMetainfo(ctor);
    // SAFETY: ctor is live until tr_ctorFree() below.
    let metainfo: *const tr_torrent_metainfo = tr_ctorGetMetainfo(unsafe { &*ctor });
//|     EXPECT_NE(nullptr, metainfo);
    EXPECT_NE!(std::ptr::null(), metainfo);
//|     EXPECT_EQ(336, metainfo->info_dict_offset());
    // SAFETY: metainfo points into ctor, which is live until tr_ctorFree() below.
    let info_dict_offset = unsafe { (*metainfo).info_dict_offset() };
    EXPECT_EQ!(336, info_dict_offset);
//|     EXPECT_EQ(26583, metainfo->info_dict_size());
    // SAFETY: metainfo points into ctor, which is live until tr_ctorFree() below.
    let info_dict_size = unsafe { (*metainfo).info_dict_size() };
    EXPECT_EQ!(26583, info_dict_size);
//|     tr_ctorFree(ctor);
    tr_ctorFree(ctor);
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, ctorSaveContents)
//| {
TEST_F!(TorrentMetainfoTest, ctorSaveContents, |this| {
//|     auto const sandbox = libtransmission::test::Sandbox::createSandbox(::testing::TempDir(), "transmission-test-XXXXXX");
    let sandbox = Sandbox::createSandbox(&shim::gtest::TempDir(), &b"transmission-test-XXXXXX".to_vec());
//|     auto const src_filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, "/Android-x86 8.1 r6 iso.torrent"sv };
    let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/Android-x86 8.1 r6 iso.torrent")));
//|     auto const tgt_filename = tr_pathbuf{ sandbox, "save-contents-test.torrent" };
    let tgt_filename = tr_pathbuf::new__2((&sandbox, sv!("save-contents-test.torrent")));
//|
//|     // try saving without passing any metainfo.
//|     auto* ctor = tr_ctorNew(session_);
    let ctor: *mut tr_ctor = tr_ctorNew(this.session_);
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_FALSE(ctor->save(tgt_filename, &error));
    // SAFETY: ctor is live until tr_ctorFree() below.
    let saved = unsafe { (*ctor).save(tgt_filename.sv(), Some(&mut error)) };
    EXPECT_FALSE!(saved);
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_EQ(EINVAL, error.code());
    EXPECT_EQ!(libc::EINVAL, error.code());
//|     error = {};
    error = tr_error::new();
//|
//|     // now try saving _with_ metainfo
//|     EXPECT_TRUE(tr_ctorSetMetainfoFromFile(ctor, src_filename.c_str(), &error));
    // SAFETY: ctor is live until tr_ctorFree() below.
    let set = tr_ctorSetMetainfoFromFile(unsafe { &mut *ctor }, c_str(src_filename.sv()).as_ptr(), Some(&mut error));
    EXPECT_TRUE!(set);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_TRUE(ctor->save(tgt_filename, &error));
    // SAFETY: ctor is live until tr_ctorFree() below.
    let saved = unsafe { (*ctor).save(tgt_filename.sv(), Some(&mut error)) };
    EXPECT_TRUE!(saved);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     // the saved contents should match the source file's contents
//|     auto src_contents = std::vector<char>{};
    let mut src_contents: Vec<u8> = Vec::new();
//|     EXPECT_TRUE(tr_file_read(src_filename.sv(), src_contents, &error));
    EXPECT_TRUE!(tr_file_read(src_filename.sv(), &mut src_contents, Some(&mut error)));
//|     auto tgt_contents = std::vector<char>{};
    let mut tgt_contents: Vec<u8> = Vec::new();
//|     EXPECT_TRUE(tr_file_read(tgt_filename.sv(), tgt_contents, &error));
    EXPECT_TRUE!(tr_file_read(tgt_filename.sv(), &mut tgt_contents, Some(&mut error)));
//|     EXPECT_EQ(src_contents, tgt_contents);
    EXPECT_EQ!(src_contents, tgt_contents);
//|
//|     // cleanup
//|     EXPECT_TRUE(tr_sys_path_remove(tgt_filename, &error));
    EXPECT_TRUE!(tr_sys_path_remove__2(&tgt_filename, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     tr_ctorFree(ctor);
    tr_ctorFree(ctor);
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, magnetInfoHash)
//| {
TEST_F!(TorrentMetainfoTest, magnetInfoHash, |_this| {
//|     // compatibility with magnet torrents created by Transmission <= 3.0
//|     auto const src_filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, "/gimp-2.10.32-1-arm64.dmg.torrent"sv };
    let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/gimp-2.10.32-1-arm64.dmg.torrent")));
//|     auto tm = tr_torrent_metainfo{};
    let mut tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(tm.parse_torrent_file(src_filename));
    EXPECT_TRUE!(tm.parse_torrent_file(src_filename.sv(), None, None));
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, HoffmanStyleWebseeds)
//| {
TEST_F!(TorrentMetainfoTest, HoffmanStyleWebseeds, |_this| {
//|     auto const src_filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, "/debian-11.2.0-amd64-DVD-1.iso.torrent"sv };
    let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/debian-11.2.0-amd64-DVD-1.iso.torrent")));
//|     auto tm = tr_torrent_metainfo{};
    let mut tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(tm.parse_torrent_file(src_filename));
    EXPECT_TRUE!(tm.parse_torrent_file(src_filename.sv(), None, None));
//|     EXPECT_EQ(size_t{ 2 }, tm.webseed_count());
    EXPECT_EQ!(2usize, tm.base.webseed_count());
//|     EXPECT_EQ(
//|         "https://cdimage.debian.org/cdimage/release/11.2.0//srv/cdbuilder.debian.org/dst/deb-cd/weekly-builds/amd64/iso-dvd/debian-11.2.0-amd64-DVD-1.iso"sv,
//|         tm.webseed(0));
    EXPECT_EQ!(sv!("https://cdimage.debian.org/cdimage/release/11.2.0//srv/cdbuilder.debian.org/dst/deb-cd/weekly-builds/amd64/iso-dvd/debian-11.2.0-amd64-DVD-1.iso"), tm.base.webseed(0));
//|     EXPECT_EQ(
//|         "https://cdimage.debian.org/cdimage/archive/11.2.0//srv/cdbuilder.debian.org/dst/deb-cd/weekly-builds/amd64/iso-dvd/debian-11.2.0-amd64-DVD-1.iso"sv,
//|         tm.webseed(1));
    EXPECT_EQ!(sv!("https://cdimage.debian.org/cdimage/archive/11.2.0//srv/cdbuilder.debian.org/dst/deb-cd/weekly-builds/amd64/iso-dvd/debian-11.2.0-amd64-DVD-1.iso"), tm.base.webseed(1));
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, GetRightStyleWebseedList)
//| {
TEST_F!(TorrentMetainfoTest, GetRightStyleWebseedList, |_this| {
//|     auto const src_filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, "/webseed-getright-list.torrent"sv };
    let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-list.torrent")));
//|     auto tm = tr_torrent_metainfo{};
    let mut tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(tm.parse_torrent_file(src_filename));
    EXPECT_TRUE!(tm.parse_torrent_file(src_filename.sv(), None, None));
//|     EXPECT_EQ(size_t{ 2 }, tm.webseed_count());
    EXPECT_EQ!(2usize, tm.base.webseed_count());
//|     EXPECT_EQ("http://www.webseed-one.com/"sv, tm.webseed(0));
    EXPECT_EQ!(sv!("http://www.webseed-one.com/"), tm.base.webseed(0));
//|     EXPECT_EQ("http://webseed-two.com/"sv, tm.webseed(1));
    EXPECT_EQ!(sv!("http://webseed-two.com/"), tm.base.webseed(1));
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, GetRightStyleWebseedString)
//| {
TEST_F!(TorrentMetainfoTest, GetRightStyleWebseedString, |_this| {
//|     auto const src_filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, "/webseed-getright-string.torrent"sv };
    let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-string.torrent")));
//|     auto tm = tr_torrent_metainfo{};
    let mut tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(tm.parse_torrent_file(src_filename));
    EXPECT_TRUE!(tm.parse_torrent_file(src_filename.sv(), None, None));
//|     EXPECT_EQ(size_t{ 1 }, tm.webseed_count());
    EXPECT_EQ!(1usize, tm.base.webseed_count());
//|     EXPECT_EQ("http://www.webseed-one.com/"sv, tm.webseed(0));
    EXPECT_EQ!(sv!("http://www.webseed-one.com/"), tm.base.webseed(0));
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, piecesKeyTest)
//| {
TEST_F!(TorrentMetainfoTest, piecesKeyTest, |_this| {
//|     static auto constexpr BadTorrents = std::array<std::pair<std::string_view, std::string_view>, 7U>{ {
//|         { "missing-pieces-key.torrent"sv, "missing v1 metadata"sv },
//|         { "bad-pieces-key.torrent"sv, "missing v1 metadata"sv },
//|         { "empty-pieces-key.torrent"sv, "missing v1 metadata"sv },
//|         { "too-few-pieces.torrent"sv, "'pieces' and torrent size mismatch: 7, 6"sv },
//|         { "too-many-pieces.torrent"sv, "'pieces' and torrent size mismatch: 5, 6"sv },
//|         { "dup-pieces-key.torrent"sv, "invalid duplicate 'pieces'"sv },
//|         { "invalid-pieces-length.torrent"sv,
//|           "invalid 'pieces' size: 119"sv }, // Test for https://github.com/transmission/transmission/issues/3591
//|     } };
    const BadTorrents: [(&[u8], &[u8]); 7] = [
        (sv!("missing-pieces-key.torrent"), sv!("missing v1 metadata")),
        (sv!("bad-pieces-key.torrent"), sv!("missing v1 metadata")),
        (sv!("empty-pieces-key.torrent"), sv!("missing v1 metadata")),
        (sv!("too-few-pieces.torrent"), sv!("'pieces' and torrent size mismatch: 7, 6")),
        (sv!("too-many-pieces.torrent"), sv!("'pieces' and torrent size mismatch: 5, 6")),
        (sv!("dup-pieces-key.torrent"), sv!("invalid duplicate 'pieces'")),
        (sv!("invalid-pieces-length.torrent"), sv!("invalid 'pieces' size: 119")),
    ];
//|
//|     {
    {
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         static auto constexpr Path = LIBTRANSMISSION_TEST_ASSETS_DIR "/perfect-pieces.torrent"sv;
        // [deviation: torrent_metainfo_test.001] static constexpr concatenation with the runtime &str asset dir (9.6): built at run time
        let Path = format!("{}/perfect-pieces.torrent", LIBTRANSMISSION_TEST_ASSETS_DIR).into_bytes();
//|         EXPECT_TRUE(tm.parse_torrent_file(Path));
        EXPECT_TRUE!(tm.parse_torrent_file(&Path, None, None));
//|     }
    }
//|
//|     for (auto const& [name, errmsg] : BadTorrents)
//|     {
    for &(name, errmsg) in BadTorrents.iter() {
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', name };
        let path = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), &b'/', name));
//|         EXPECT_FALSE(tm.parse_torrent_file(path, nullptr, &error));
        EXPECT_FALSE!(tm.parse_torrent_file(path.sv(), None, Some(&mut error)));
//|         EXPECT_EQ(error.code(), EINVAL);
        EXPECT_EQ!(error.code(), libc::EINVAL);
//|         EXPECT_EQ(error.message(), errmsg);
        EXPECT_EQ!(error.message(), errmsg);
//|     }
    }
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, pathKeyTest)
//| {
TEST_F!(TorrentMetainfoTest, pathKeyTest, |_this| {
//|     static auto constexpr BadTorrents = std::array{ "dup-files.torrent"sv };
    const BadTorrents: [&[u8]; 1] = [sv!("dup-files.torrent")];
//|
//|     for (auto const& name : BadTorrents)
//|     {
    for name in BadTorrents {
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', name };
        let path = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), &b'/', name));
//|         EXPECT_FALSE(tm.parse_torrent_file(path));
        EXPECT_FALSE!(tm.parse_torrent_file(path.sv(), None, None));
//|     }
    }
//| }
});
//|
//| TEST_F(TorrentMetainfoTest, utf8Test)
//| {
TEST_F!(TorrentMetainfoTest, utf8Test, |_this| {
//| // MacOS implementation uses non-deterministic conversion for illegal UTF-8
// [no-equivalent-block: out-of-scope platform]
//| #if (defined(__APPLE__) && defined(__clang__))
//|     GTEST_SKIP();
// [no-equivalent: preprocessor directive]
//| #endif
//|     auto const src_filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR "/bad-utf8-path.torrent"sv };
    // [deviation: torrent_metainfo_test.001] one-part tr_pathbuf with a concatenated asset dir (9.6): a plain byte string
    let src_filename = format!("{}/bad-utf8-path.torrent", LIBTRANSMISSION_TEST_ASSETS_DIR).into_bytes();
//|     auto tm = tr_torrent_metainfo{};
    let mut tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(tm.parse_torrent_file(src_filename));
    EXPECT_TRUE!(tm.parse_torrent_file(&src_filename, None, None));
//|
//|     // good name: bad-utf8-path/πfile.😀😀😀
//|     EXPECT_EQ("bad-utf8-path/\u03C0file.\U0001F600\U0001F600\U0001F600", tm.file_subpath(0));
    EXPECT_EQ!(sv!("bad-utf8-path/\u{03C0}file.\u{1F600}\u{1F600}\u{1F600}"), tm.file_subpath(0));
//|     // bad name, gets masked to: bad-utf8-path/file�.foo
//|     EXPECT_EQ("bad-utf8-path/file\uFFFD.foo", tm.file_subpath(1));
    EXPECT_EQ!(sv!("bad-utf8-path/file\u{FFFD}.foo"), tm.file_subpath(1));
//| }
});
//|
// [p6-fix: UB-torrent_metainfo-002] Phase 6 regression test (not translated from upstream): a 'piece length' outside
// 1..=u32::MAX is rejected. Before the fix it was truncated to u32 (2^32 + 16384 parsed as 16384, -1 as 4 GiB).
TEST_F!(TorrentMetainfoTest, p6PieceLengthOutOfRangeIsRejected, |_this| {
    const PREFIX: &str = concat!(BEFORE_PATH!(), "5:a.txt", "eed6:lengthi2e4:pathl5:b.txteee4:name3:foo12:piece lengthi");
    const SUFFIX: &str = "e6:pieces20:aaaaaaaaaaaaaaaaaaaa7:privatei0eee";

    // control: a valid piece length in the same layout parses
    let valid = format!("{PREFIX}16384{SUFFIX}");
    let mut tm = tr_torrent_metainfo::new();
    EXPECT_TRUE!(tm.parse_benc(valid.as_bytes(), None));

    for (value, errmsg) in [
        ("0", "invalid 'piece length': 0"),
        ("-1", "invalid 'piece length': -1"),
        ("4294967296", "invalid 'piece length': 4294967296"), // 2^32
        ("4294983680", "invalid 'piece length': 4294983680"), // 2^32 + 16384
    ] {
        let bad = format!("{PREFIX}{value}{SUFFIX}");
        let mut error = tr_error::new();
        let mut tm = tr_torrent_metainfo::new();
        EXPECT_FALSE!(tm.parse_benc(bad.as_bytes(), Some(&mut error)));
        EXPECT_EQ!(error.code(), libc::EINVAL);
        EXPECT_EQ!(error.message(), sv!(errmsg));
    }

    // u32::MAX is the largest accepted piece length
    let max = format!("{PREFIX}4294967295{SUFFIX}");
    let mut tm = tr_torrent_metainfo::new();
    EXPECT_TRUE!(tm.parse_benc(max.as_bytes(), None));
});

//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// [p6-fix: BUG-26] regression tests for parser rejections (A07-B1, A07-B3, UB-torrent_metainfo-001/003)
TEST_F!(TorrentMetainfoTest, parseRejectsNegativeFileLength, |_this| {
    // files[1].length = -1 must be rejected, not cast to a huge u64
    let benc = format!("d4:infod5:filesld6:lengthi1000e4:pathl1:aeed6:lengthi-1e4:pathl1:beee4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", "a".repeat(20));
    let mut metainfo = tr_torrent_metainfo::new();
    EXPECT_FALSE!(metainfo.parse_benc(benc.as_bytes(), None));
});

TEST_F!(TorrentMetainfoTest, parseRejectsFileSizeOverflow, |_this| {
    // i64::MAX + i64::MAX + 3 wraps to 1 in u64, which would match one piece
    let benc = format!("d4:infod5:filesld6:lengthi{0}e4:pathl1:aeed6:lengthi{0}e4:pathl1:beed6:lengthi3e4:pathl1:ceee4:name3:foo12:piece lengthi32768e6:pieces20:{1}ee", i64::MAX, "a".repeat(20));
    let mut metainfo = tr_torrent_metainfo::new();
    EXPECT_FALSE!(metainfo.parse_benc(benc.as_bytes(), None));
});

TEST_F!(TorrentMetainfoTest, parseRejectsPieceLengthBelowBlockSize, |_this| {
    // piece length 16383 < 16 KiB must be a parse error, not a debug assert
    let benc = format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi16383e6:pieces20:{}ee", "a".repeat(20));
    let mut metainfo = tr_torrent_metainfo::new();
    EXPECT_FALSE!(metainfo.parse_benc(benc.as_bytes(), None));
});

TEST_F!(TorrentMetainfoTest, parseRejectsMoreBlocksThanU32, |_this| {
    // 2^46 + 1 bytes is 2^32 + 1 blocks, which does not fit u32; piece count 32769 matches the pieces string
    let total: u64 = (1u64 << 46) + 1;
    let benc = format!("d4:infod6:lengthi{}e4:name3:foo12:piece lengthi2147483648e6:pieces{}:{}ee", total, 32769 * 20, "a".repeat(32769 * 20));
    let mut metainfo = tr_torrent_metainfo::new();
    EXPECT_FALSE!(metainfo.parse_benc(benc.as_bytes(), None));
});

TEST_F!(TorrentMetainfoTest, parseAcceptsFileMd5sumKey, |_this| {
    // files[].md5sum is an ignored key; list entries must match the "" slot (None key)
    let benc = format!("d4:infod5:filesld6:lengthi10e6:md5sum32:{}4:pathl5:a.txteee4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", "a".repeat(32), "a".repeat(20));
    let mut metainfo = tr_torrent_metainfo::new();
    EXPECT_TRUE!(metainfo.parse_benc(benc.as_bytes(), None));
});

TEST_F!(TorrentMetainfoTest, migrateFileReturnsFalseWhenRenameFails, |_this| {
    // UB-torrent_metainfo-001: upstream returned true when the rename failed. The old name uses only the first 16 chars of the
    // hash string; a 300-char hash string makes the new name exceed NAME_MAX, so the new file does not exist and the rename fails.
    let dir = std::env::temp_dir().join(format!("tr-migrate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let hash = "0123456789abcdef".repeat(19);
    let old = format!("{}/foo.0123456789abcdef.torrent", dir.to_str().unwrap());
    std::fs::write(&old, b"x").unwrap();
    EXPECT_FALSE!(tr_torrent_metainfo::migrate_file(dir.to_str().unwrap().as_bytes(), b"foo", hash.as_bytes(), b".torrent"));
    let _ = std::fs::remove_dir_all(&dir);
});
