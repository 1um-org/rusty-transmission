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
    let mut ctor = tr_ctorNew(this.session());
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_ctorSetMetainfoFromFile(ctor, filename.c_str(), &error));
    let set = tr_ctorSetMetainfoFromFile(&mut ctor, c_str(filename.sv()).as_ptr(), Some(&mut error));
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
    let mut ctor = tr_ctorNew(this.session());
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
    let set = tr_ctorSetMetainfoFromFile(&mut ctor, c_str(src_filename.sv()).as_ptr(), Some(&mut error));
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

// RW-07 (B45): info-hash golden. Parses every .torrent under the test assets (and the repro files), plus a table of
// synthetic bencoded inputs, and compares info-hashes (v1, v2), name, file count, total size, piece count, other
// fields and the ok/error message against a table generated on the pre-rewrite parser (base bd7484fe).
mod rw07_golden {
    use super::*;

    fn fnv(data: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in data {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    pub(super) fn describe(bytes: &[u8]) -> String {
        let mut tm = tr_torrent_metainfo::new();
        let mut error = tr_error::new();
        let ok = tm.parse_benc(bytes, Some(&mut error));
        if !ok {
            return format!("ERR code={} msg={}", error.code(), String::from_utf8_lossy(error.message()));
        }
        let mut files: Vec<u8> = Vec::new();
        for i in 0..tm.file_count() {
            files.extend_from_slice(tm.file_subpath(i));
            files.extend_from_slice(format!(":{};", tm.file_size(i)).as_bytes());
        }
        let announce: Vec<String> = tm.base.announce_list__2().iter().map(|t| format!("{}@{}", String::from_utf8_lossy(t.announce.sv()), t.tier)).collect();
        let webseeds: Vec<String> = (0..tm.base.webseed_count()).map(|i| String::from_utf8_lossy(tm.base.webseed(i)).into_owned()).collect();
        format!(
            "OK v1={} v2={} name={} files={} files_fnv={:016x} size={} pieces={} piece_size={} priv={} v1meta={} v2meta={} comment={:?} creator={:?} source={:?} date={} dict_off={} dict_size={} announce={:?} webseeds={:?}",
            String::from_utf8_lossy(tm.base.info_hash_string().operator_string_view()),
            String::from_utf8_lossy(tm.base.info_hash2_string().operator_string_view()),
            String::from_utf8_lossy(tm.base.name()),
            tm.file_count(),
            fnv(&files),
            tm.total_size(),
            tm.piece_count(),
            tm.piece_size(),
            tm.is_private(),
            tm.has_v1_metadata(),
            tm.has_v2_metadata(),
            String::from_utf8_lossy(tm.comment()),
            String::from_utf8_lossy(tm.creator()),
            String::from_utf8_lossy(tm.source()),
            tm.date_created(),
            tm.info_dict_offset(),
            tm.info_dict_size(),
            announce,
            webseeds
        )
    }

    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().map_or(false, |x| x == "torrent") {
                out.push(p);
            }
        }
    }

    fn synthetic() -> Vec<(String, Vec<u8>)> {
        let p20 = "a".repeat(20);
        let p40 = "a".repeat(40);
        let one = |extra_info: &str, extra_top: &str| format!("d{}4:infod6:lengthi10e4:name3:foo12:piece lengthi32768e6:pieces20:{}{}ee", extra_top, p20, extra_info);
        let mut v: Vec<(String, String)> = vec![
            ("minimal".into(), one("", "")),
            ("private".into(), one("7:privatei1e", "")),
            ("private0".into(), one("7:privatei0e", "")),
            ("meta-version-2".into(), one("12:meta versioni2e", "")),
            ("source-info".into(), one("6:source3:src", "")),
            ("publisher-info".into(), one("9:publisher3:pub15:publisher.utf-83:p8u", "")),
            ("name-utf8".into(), format!("d4:infod6:lengthi10e4:name3:foo10:name.utf-83:bar12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("announce".into(), one("", "8:announce19:http://t.example/an")),
            ("announce-list".into(), one("", "13:announce-listll19:http://a.example/an19:http://b.example/anel19:http://c.example/anee")),
            ("announce+list".into(), one("", "8:announce19:http://t.example/an13:announce-listll19:http://a.example/anee")),
            ("url-list-str".into(), one("", "8:url-list18:http://w.example/f")),
            ("url-list-list".into(), one("", "8:url-listl18:http://w.example/f18:http://x.example/fe")),
            ("httpseeds".into(), one("", "9:httpseedsl18:http://h.example/se")),
            ("comment".into(), one("", "7:comment2:hi13:comment.utf-83:hi8")),
            ("created-by".into(), one("", "10:created by3:me!16:created by.utf-84:me!8")),
            ("creation-date".into(), one("", "13:creation datei1234567e")),
            ("creation-date-info".into(), one("13:creation datei77e", "")),
            ("encoding".into(), one("", "8:encoding7: UTF-8 ")),
            ("unknown-int".into(), one("3:zzzi5e", "3:yyyi6e")),
            ("unknown-str".into(), one("3:zzz1:a", "3:yyy1:b")),
            ("ignored-int".into(), one("7:entropyi5e6:uniquei6e", "8:durationi5e5:widthi4e6:heighti9e")),
            ("ignored-str".into(), one("4:sha11:x6:md5sum1:y", "5:title1:t3:uid1:u6:locale2:en")),
            ("nodes".into(), one("", "5:nodesll9:127.0.0.1i6881eee")),
            ("piece-layers".into(), one("", "12:piece layersd3:abc3:xyze")),
            ("magnet-info".into(), format!("d11:magnet-infod12:display-name3:dsp9:info_hash20:{}ee", p20)),
            ("magnet-info-short-hash".into(), "d11:magnet-infod9:info_hash3:abcee".into()),
            ("magnet-info+name".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi32768e6:pieces20:{}e11:magnet-infod12:display-name3:dspee", p20)),
            ("multi-file".into(), format!("d4:infod5:filesld6:lengthi5e4:pathl1:a1:beed6:lengthi7e4:pathl1:ceee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("multi-file-path-utf8".into(), format!("d4:infod5:filesld6:lengthi5e10:path.utf-8l1:x1:yeee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("multi-file-extras".into(), format!("d4:infod5:filesld4:attr1:p5:crc321:c4:ed2k1:e8:filehash1:h3:md51:m3:sha11:s5:mtimei5e6:lengthi5e4:pathl1:aeee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("multi-file-three".into(), format!("d4:infod5:filesld6:lengthi100e4:pathl1:aeed6:lengthi200e4:pathl1:beed6:lengthi300e4:pathl1:ceee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("multi-file-two-pieces".into(), format!("d4:infod5:filesld6:lengthi20000e4:pathl1:aeed6:lengthi20000e4:pathl1:beee4:name3:dir12:piece lengthi32768e6:pieces40:{}ee", p40)),
            ("multi-file-dupe-path".into(), format!("d4:infod5:filesld6:lengthi5e4:pathl1:aeed6:lengthi5e4:pathl1:aeee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("multi-file-empty-path".into(), format!("d4:infod5:filesld6:lengthi5e4:pathleee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("multi-file-neg-length".into(), format!("d4:infod5:filesld6:lengthi-5e4:pathl1:aeee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("multi-file-overflow".into(), format!("d4:infod5:filesld6:lengthi9223372036854775807e4:pathl1:aeed6:lengthi9223372036854775807e4:pathl1:beed6:lengthi9223372036854775807e4:pathl1:ceee4:name3:dir12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("file-tree".into(), format!("d4:infod9:file treed1:ad0:d6:lengthi10e11:pieces root3:xyzeee4:name3:foo12:piece lengthi32768e6:pieces20:{}6:lengthi10eee", p20)),
            ("file-tree-attr".into(), format!("d4:infod9:file treed1:ad0:d4:attr1:p6:lengthi10eeee4:name3:foo12:piece lengthi32768e6:pieces20:{}6:lengthi10eee", p20)),
            ("neg-length".into(), format!("d4:infod6:lengthi-1e4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("zero-length".into(), format!("d4:infod6:lengthi0e4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("piece-length-1".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi1e6:pieces20:{}ee", p20)),
            ("piece-length-16383".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi16383e6:pieces20:{}ee", p20)),
            ("piece-length-16384".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi16384e6:pieces20:{}ee", p20)),
            ("piece-length-u32max".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi4294967295e6:pieces20:{}ee", p20)),
            ("piece-length-u32max+1".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi4294967296e6:pieces20:{}ee", p20)),
            ("piece-length-neg".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi-5e6:pieces20:{}ee", p20)),
            ("piece-length-top".into(), format!("d12:piece lengthi32768e4:infod6:lengthi10e4:name3:foo6:pieces20:{}ee", p20)),
            ("pieces-19".into(), "d4:infod6:lengthi10e4:name3:foo12:piece lengthi32768e6:pieces19:aaaaaaaaaaaaaaaaaaaee".into()),
            ("pieces-dup".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi32768e6:pieces20:{}6:pieces20:{}ee", p20, p20)),
            ("pieces-mismatch".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi32768e6:pieces40:{}ee", p40)),
            ("pieces-missing".into(), "d4:infod6:lengthi10e4:name3:foo12:piece lengthi32768eee".into()),
            ("no-piece-length".into(), format!("d4:infod6:lengthi10e4:name3:foo6:pieces20:{}ee", p20)),
            ("no-files".into(), format!("d4:infod4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("no-name".into(), format!("d4:infod6:lengthi10e12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("empty-name".into(), format!("d4:infod6:lengthi10e4:name0:12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("name-slash".into(), format!("d4:infod6:lengthi10e4:name8:../a/b/c12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("no-info".into(), "d8:announce3:fooe".into()),
            ("info-int".into(), "d4:infoi1ee".into()),
            ("info-empty".into(), "d4:infodee".into()),
            ("info-twice".into(), format!("d4:infod6:lengthi10e4:name3:foo12:piece lengthi32768e6:pieces20:{}e4:infod6:lengthi11e4:name3:bar12:piece lengthi32768e6:pieces20:{}ee", p20, p20)),
            ("blocks-too-many".into(), format!("d4:infod6:lengthi140737488355328e4:name3:foo12:piece lengthi4294967295e6:pieces20:{}ee", p20)),
            ("size-large-ok".into(), format!("d4:infod6:lengthi1073741824e4:name3:foo12:piece lengthi1073741824e6:pieces20:{}ee", p20)),
            ("top-int".into(), "i5e".into()),
            ("top-list".into(), "le".into()),
            ("top-string".into(), "3:abc".into()),
            ("empty-dict".into(), "de".into()),
            ("empty-input".into(), "".into()),
            ("truncated".into(), "d4:infod6:lengthi10e".into()),
            ("bad-int".into(), "d4:infod6:lengthi1xe".into()),
            ("trailing".into(), one("", "") + "trailing"),
            ("deep".into(), format!("d1:a{}{}e", "l".repeat(40), "e".repeat(40))),
            ("lengths-both".into(), format!("d4:infod5:filesld6:lengthi5e4:pathl1:aeee6:lengthi9e4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("files-after-length".into(), format!("d4:infod6:lengthi9e5:filesld6:lengthi5e4:pathl1:aeee4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("files-twice".into(), format!("d4:infod5:filesld6:lengthi5e4:pathl1:aeee5:filesld6:lengthi6e4:pathl1:beee4:name3:foo12:piece lengthi32768e6:pieces20:{}ee", p20)),
            ("announce-list-tiers".into(), one("", "13:announce-listll1:a1:bel1:cel1:dee")),
            ("announce-list-deep".into(), one("", "13:announce-listlll1:aeee")),
            ("url-list-deep".into(), one("", "8:url-listll1:aee")),
            ("httpseeds-str".into(), one("", "9:httpseeds1:a")),
            ("comment-not-utf8".into(), one("", "7:comment3:\u{e9}x")),
        ];
        v.push(("bad-files-int".into(), "d4:infod5:filesi5eee".into()));
        v.into_iter().map(|(k, s)| (format!("syn:{k}"), s.into_bytes())).collect()
    }

    pub(super) fn corpus() -> Vec<(String, Vec<u8>)> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let roots = [
            ("assets", std::path::PathBuf::from(LIBTRANSMISSION_TEST_ASSETS_DIR)),
            ("repro", root.join("tools/difftest/repro")),
            ("realtorrent", root.join("tools/realtorrent")),
        ];
        let mut out: Vec<(String, Vec<u8>)> = Vec::new();
        for (tag, dir) in &roots {
            let mut paths = Vec::new();
            walk(dir, &mut paths);
            for p in paths {
                let rel = p.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
                out.push((format!("file:{tag}/{rel}"), std::fs::read(&p).unwrap()));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out.extend(synthetic());
        out
    }
}

TEST_F!(TorrentMetainfoTest, rw07_preset_error_kept, |_this| {
    // an error that is already set wins over the ones raised by the handler callbacks and by finish (as before RW07)
    for input in [&b"d4:infod6:lengthi-1eee"[..], &b"d4:infod4:name1:aee"[..], &b"d4:infod6:lengthi5e12:piece lengthi0e4:name1:a6:pieces0:ee"[..]] {
        let mut tm = tr_torrent_metainfo::new();
        let mut error = tr_error::new();
        error.set(libc::ENOENT, b"preset".to_vec());
        EXPECT_FALSE!(tm.parse_benc(input, Some(&mut error)));
        EXPECT_EQ!(libc::ENOENT, error.code());
        EXPECT_EQ!(&b"preset"[..], error.message());
        // without a preset error the same input reports its own error
        let mut tm = tr_torrent_metainfo::new();
        let mut fresh = tr_error::new();
        EXPECT_FALSE!(tm.parse_benc(input, Some(&mut fresh)));
        EXPECT_EQ!(libc::EINVAL, fresh.code());
    }
});

TEST_F!(TorrentMetainfoTest, rw07_infohash_golden, |_this| {
    let corpus = rw07_golden::corpus();
    if std::env::var("RW07_GEN").is_ok() {
        for (k, bytes) in &corpus {
            println!("RW07GOLD\t{}\t{}", k, rw07_golden::describe(bytes));
        }
        return;
    }
    let golden: std::collections::BTreeMap<&str, &str> = RW07_GOLDEN.iter().copied().collect();
    EXPECT_EQ!(golden.len(), RW07_GOLDEN.len());
    EXPECT_EQ!(corpus.len(), RW07_GOLDEN.len());
    // the corpus must contain real torrents as well as the synthetic table
    EXPECT_TRUE!(corpus.iter().filter(|(k, _)| k.starts_with("file:")).count() >= 20);
    for (k, bytes) in &corpus {
        let want = golden.get(k.as_str());
        EXPECT_TRUE!(want.is_some());
        if let Some(want) = want {
            let got = rw07_golden::describe(bytes);
            if got != **want {
                eprintln!("RW07 MISMATCH {}\n  want {}\n  got  {}", k, want, got);
            }
            EXPECT_TRUE!(got == **want);
        }
    }
});

const RW07_GOLDEN: &[(&str, &str)] = &[
    ("file:assets/Android-x86 8.1 r6 iso.torrent", "OK v1=70341e8e1fe8778af23f6318ca75a22f8b1f1c05 v2=8de6978a6e5482e0a8f07b54f84d1b56eadd2ddd771c5c2e4f1271bce2203441 name=android x86 8.1 r6 ISO files=1 files_fnv=204afde05d6938b7 size=689963008 pieces=1316 piece_size=524288 priv=false v1meta=true v2meta=true comment=\"Torrent created by TheOpenSource\" creator=\"LibreTorrent 3.0.1\" source=\"\" date=1624483040 dict_off=336 dict_size=26583 announce=[\"http://linuxtracker.org:2710/00000000000000000000000000000000/announce@0\", \"udp://tracker.opentrackr.org:1337/announce@1\"] webseeds=[]"),
    ("file:assets/alice_in_wonderland_librivox_archive.torrent", "OK v1=55e5f8c36e7cb3208b164f31d3e0b28b0e687d04 v2=c69243f10cfc6711aecfe2f33d436b2d534ab88ce5781a088330046bb4d7c7ba name=alice_in_wonderland_librivox files=106 files_fnv=ce546b9e5eef7a1f size=458775682 pieces=876 piece_size=524288 priv=false v1meta=true v2meta=false comment=\"This content hosted at the Internet Archive at https://archive.org/details/alice_in_wonderland_librivox\\nFiles may have changed, which prevents torrents from downloading correctly or completely; please check for an updated torrent at https://archive.org/download/alice_in_wonderland_librivox/alice_in_wonderland_librivox_archive.torrent\\nNote: retrieval usually requires a client that supports webseeding (GetRight style).\\nNote: many Internet Archive torrents contain a 'pad file' directory. This directory and the files within it may be erased once retrieval completes.\\nNote: the file alice_in_wonderland_librivox_meta.xml contains metadata about this torrent's contents.\" creator=\"ia_make_torrent\" source=\"\" date=1646257264 dict_off=898 dict_size=36959 announce=[\"http://bt1.archive.org:6969/announce@0\", \"http://bt2.archive.org:6969/announce@1\"] webseeds=[\"https://archive.org/download/\", \"http://ia600707.us.archive.org/8/items/\"]"),
    ("file:assets/archlinux-2025.05.01-x86_64.iso.torrent", "OK v1=2e34989b1c60df821b2d046c884d8f4d1858b97a v2=fab9358813f79f729229eb98defbea6b3e16ea29c9fb482dfc5c541e134ffcb0 name=archlinux-2025.05.01-x86_64.iso files=1 files_fnv=2018c7ab159df3e5 size=1243643904 pieces=2373 piece_size=524288 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=47559 announce=[] webseeds=[]"),
    ("file:assets/bad-pieces-key.torrent", "ERR code=22 msg=missing v1 metadata"),
    ("file:assets/bad-utf8-path.torrent", "OK v1=6c519c6ad9f461fd3755dff7f6392bf65118815b v2=7f80b79d244a53669f7b0edf50b6893db6dc9d69d08ea4d177e99d4d1c65a2b6 name=bad-utf8-path files=2 files_fnv=4b8c43f556ed8580 size=24 pieces=1 piece_size=16384 priv=false v1meta=true v2meta=false comment=\"\" creator=\"Transmission/4.1.0 (cb18ca04e2)\" source=\"\" date=1770235224 dict_off=99 dict_size=163 announce=[] webseeds=[]"),
    ("file:assets/debian-11.2.0-amd64-DVD-1.iso.torrent", "OK v1=c9a337562cb0360fd6f5ab40fd2b1b81d5325dbd v2=659e011637ce863f7b56d9e8cb8397171cc69832e47ee867cd924c996c46dd50 name=debian-11.2.0-amd64-DVD-1.iso files=1 files_fnv=5bec5e4cb6990543 size=3897638912 pieces=3718 piece_size=1048576 priv=false v1meta=true v2meta=false comment=\"\\\"Debian CD from cdimage.debian.org\\\"\" creator=\"\" source=\"\" date=1639833788 dict_off=445 dict_size=74458 announce=[\"http://bttracker.debian.org:6969/announce@0\"] webseeds=[\"https://cdimage.debian.org/cdimage/release/11.2.0//srv/cdbuilder.debian.org/dst/deb-cd/weekly-builds/amd64/iso-dvd/debian-11.2.0-amd64-DVD-1.iso\", \"https://cdimage.debian.org/cdimage/archive/11.2.0//srv/cdbuilder.debian.org/dst/deb-cd/weekly-builds/amd64/iso-dvd/debian-11.2.0-amd64-DVD-1.iso\"]"),
    ("file:assets/dup-files.torrent", "ERR code=22 msg=duplicate path [file1.txt]"),
    ("file:assets/dup-pieces-key.torrent", "ERR code=22 msg=invalid duplicate 'pieces'"),
    ("file:assets/empty-pieces-key.torrent", "ERR code=22 msg=missing v1 metadata"),
    ("file:assets/gimp-2.10.32-1-arm64.dmg.torrent", "OK v1=c047b87598f0f4c2bae51dadf4c9fa0269d2cb19 v2= name=gimp-2.10.32-1-arm64.dmg files=0 files_fnv=cbf29ce484222325 size=0 pieces=0 piece_size=0 priv=false v1meta=false v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=0 dict_size=0 announce=[\"udp://tracker.opentrackr.org:1337/announce@0\", \"udp://tracker.coppersurfer.tk:6969/announce@1\", \"udp://tracker.leechers-paradise.org:6969/announce@2\", \"udp://tracker.openbittorrent.com:80/announce@3\", \"https://ashrise.com:443/phoenix/announce@4\"] webseeds=[\"https://ftp.acc.umu.se/pub/gimp/gimp/v2.10/macos/\", \"https://ftp.cc.uoc.gr/mirrors/gimp/pub/gimp/v2.10/macos/\", \"https://ftp.fau.de/gimp/gimp/v2.10/macos/\", \"https://ftp.gwdg.de/pub/grafik/gimp-org/gimp/v2.10/macos/\", \"https://ftp.icm.edu.pl/pub/graphics/gimp/gimp/v2.10/macos/\", \"https://ftp.kr.freebsd.org/pub/gimp/pub/gimp/v2.10/macos/\", \"https://ftp.lysator.liu.se/pub/gimp/gimp/v2.10/macos/\", \"https://ftp.snt.utwente.nl/pub/software/gimp/gimp/v2.10/macos/\", \"https://gimp.astra.in.ua/pub/gimp/v2.10/macos/\", \"https://gimp.ip-connect.info/gimp/v2.10/macos/\", \"https://gimp.ip-connect.vn.ua/gimp/v2.10/macos/\", \"https://mirror.dogado.de/gimp/gimp/v2.10/macos/\", \"https://mirror.edgeuno.net/gimp/pub/gimp/v2.10/macos/\", \"https://mirror.fcix.net/gimp/gimp/v2.10/macos/\", \"https://mirror.freedif.org/gimp/pub/gimp/v2.10/macos/\", \"https://mirror.kumi.systems/gimp/pub/gimp/v2.10/macos/\", \"https://mirror.metanet.ch/gimp/gimp/v2.10/macos/\", \"https://mirror.nju.edu.cn/gimp/gimp/v2.10/macos/\", \"https://mirror.surf/gimp/pub/gimp/v2.10/macos/\", \"https://mirror.umd.edu/gimp/gimp/v2.10/macos/\", \"https://mirror2.sandyriver.net/pub/software/gimp/pub/gimp/v2.10/macos/\", \"https://mirrors.dotsrc.org/gimp/pub/gimp/v2.10/macos/\", \"https://mirrors.gethosted.online/gimp/pub/gimp/v2.10/macos/\", \"https://mirrors.ocf.berkeley.edu/gimp/pub/gimp/v2.10/macos/\", \"https://mirrors.ukfast.co.uk/sites/gimp.org/pub/gimp/v2.10/macos/\", \"https://mirrors.xmission.com/gimp/gimp/v2.10/macos/\", \"https://paducahix.mm.fcix.net/gimp/gimp/v2.10/macos/\", \"https://www-ftp.lip6.fr/pub/gimp/gimp/v2.10/macos/\", \"https://www.gimp.ca/mirror/pub/gimp/v2.10/macos/\", \"https://www.mirrorservice.org/sites/ftp.gimp.org/pub/gimp/v2.10/macos/\", \"https://www.nic.funet.fi/pub/mirrors/ftp.gimp.org/pub/gimp/v2.10/macos/\", \"https://download.gimp.org/gimp/v2.10/macos/\"]"),
    ("file:assets/invalid-pieces-length.torrent", "ERR code=22 msg=invalid 'pieces' size: 119"),
    ("file:assets/missing-pieces-key.torrent", "ERR code=22 msg=missing v1 metadata"),
    ("file:assets/perfect-pieces.torrent", "OK v1=efa7eb3dec5661698f353fde079418543a63e872 v2=8a5a092626014d51064b79cd2b8f75ccda9eb5897ff1d65fb7a585f94b832264 name=ThisIsMyTorrent files=3 files_fnv=aa77bd0d8efb6079 size=25165824 pieces=6 piece_size=4194304 priv=true v1meta=true v2meta=false comment=\"sample torrent\" creator=\"uTorrent/2040\" source=\"Example Tracker\" date=1317056433 dict_off=225 dict_size=343 announce=[\"https://example.com/announce@0\"] webseeds=[]"),
    ("file:assets/too-few-pieces.torrent", "ERR code=22 msg='pieces' and torrent size mismatch: 7, 6"),
    ("file:assets/too-many-pieces.torrent", "ERR code=22 msg='pieces' and torrent size mismatch: 5, 6"),
    ("file:assets/ubuntu-18.04.6-desktop-amd64.iso.torrent", "OK v1=bc26c6bc83d0ca1a7bf9875df1ffc3fed81ff555 v2=91aee107d27c67755532bec281472c95cc33299a9489808ca853a31274097b93 name=ubuntu-18.04.6-desktop-amd64.iso files=1 files_fnv=94b1f9e9d4829957 size=2514124800 pieces=9591 piece_size=262144 priv=false v1meta=true v2meta=false comment=\"Ubuntu CD releases.ubuntu.com\" creator=\"mktorrent 1.1\" source=\"\" date=1631828802 dict_off=256 dict_size=191921 announce=[\"https://torrent.ubuntu.com/announce@0\", \"https://ipv6.torrent.ubuntu.com/announce@1\"] webseeds=[]"),
    ("file:assets/ubuntu-20.04.4-desktop-amd64.iso.torrent", "OK v1=f09c8d0884590088f4004e010a928f8b6178c2fd v2=9c754c29b5cfa48dc00599d1ec16d6be734d39aa833b771ee0ffcdc3de65276f name=ubuntu-20.04.4-desktop-amd64.iso files=1 files_fnv=994f9eb077714ab6 size=3379068928 pieces=12891 piece_size=262144 priv=false v1meta=true v2meta=false comment=\"Ubuntu CD releases.ubuntu.com\" creator=\"mktorrent 1.1\" source=\"\" date=1645734650 dict_off=256 dict_size=257921 announce=[\"https://torrent.ubuntu.com/announce@0\", \"https://ipv6.torrent.ubuntu.com/announce@1\"] webseeds=[]"),
    ("file:assets/webseed-getright-list.torrent", "OK v1=146e9ee0534797d39c457fa1f72621f867a4676e v2=e009953aa82f9c4f79735f392ebd64d5f7970dd907e1fb6749a52a5acde39a75 name=hello files=1 files_fnv=dd2b7f55382f3978 size=14 pieces=1 piece_size=262144 priv=false v1meta=true v2meta=false comment=\"\" creator=\"buildtorrent/0.8\" source=\"\" date=1646282405 dict_off=111 dict_size=107 announce=[\"http://www.example.com/announce@0\"] webseeds=[\"http://www.webseed-one.com/\", \"http://webseed-two.com/\"]"),
    ("file:assets/webseed-getright-string.torrent", "OK v1=146e9ee0534797d39c457fa1f72621f867a4676e v2=e009953aa82f9c4f79735f392ebd64d5f7970dd907e1fb6749a52a5acde39a75 name=hello files=1 files_fnv=dd2b7f55382f3978 size=14 pieces=1 piece_size=262144 priv=false v1meta=true v2meta=false comment=\"\" creator=\"buildtorrent/0.8\" source=\"\" date=1646282405 dict_off=111 dict_size=107 announce=[\"http://www.example.com/announce@0\"] webseeds=[\"http://www.webseed-one.com/\"]"),
    ("file:realtorrent/sintel.torrent", "OK v1=08ada5a7a6183aae1e09d831df6748d566095a10 v2=70f96a5dc000a78764b0b8771b0f487d97497236a914f4c199ac014d4ff500b2 name=Sintel files=11 files_fnv=ffb73d169b8a5e0c size=129302391 pieces=987 piece_size=131072 priv=false v1meta=true v2meta=false comment=\"WebTorrent <https://webtorrent.io>\" creator=\"WebTorrent <https://webtorrent.io>\" source=\"\" date=1490916637 dict_off=503 dict_size=20242 announce=[\"udp://tracker.leechers-paradise.org:6969@0\", \"udp://tracker.coppersurfer.tk:6969@1\", \"udp://tracker.opentrackr.org:1337@2\", \"udp://explodie.org:6969@3\", \"udp://tracker.empire-js.us:1337@4\"] webseeds=[\"https://webtorrent.io/torrents/\"]"),
    ("file:repro/metainfo-piece-length-1-debug-assert.torrent", "ERR code=22 msg=invalid 'piece length': 1"),
    ("syn:minimal", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=78 announce=[] webseeds=[]"),
    ("syn:private", "OK v1=377d12408c79ce096657280de2f610ac47db81df v2=2d15f01b60fe14b4423b41128b513cfd59926f58829a68a3e66d649f4daededb name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=true v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=90 announce=[] webseeds=[]"),
    ("syn:private0", "OK v1=89fc0e11e35537bcc2f43dd095841a8037b2dba2 v2=8a4d319ce8aa44c52444fbff4ae967a271f0ae4077afe490add74876df6fe3a2 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=90 announce=[] webseeds=[]"),
    ("syn:meta-version-2", "OK v1=e412aaeb07a23033a1ec4002eafb316aba6b370f v2=e6dc1f9e7af415f360868d7cf9df6610d7ef7b4db01621c0aa58fe3bfda2128c name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=true comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=96 announce=[] webseeds=[]"),
    ("syn:source-info", "OK v1=07f9954ef0e65e18062e9bbeb47263075cc1cb72 v2=e1926224219e33125fe92634fdca9b10280f72940e168bcced2fdd1817700822 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"src\" date=0 dict_off=7 dict_size=91 announce=[] webseeds=[]"),
    ("syn:publisher-info", "OK v1=a551a3a77ab667edc6357ef12fc184f414d4b945 v2=c0308fdbfde3d0ad7ac01acdafac72fa848a388f78a04e226b636af63d83f72a name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"p8u\" date=0 dict_off=7 dict_size=117 announce=[] webseeds=[]"),
    ("syn:name-utf8", "OK v1=71c7887494674f226cb3c9f6360a90c5f46c41ef v2=90f9bb21de9b4f83dba9f78bfe039413febb1885d59e0dcb2214a60c2153998d name=bar files=1 files_fnv=465269bbedca5f36 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=96 announce=[] webseeds=[]"),
    ("syn:announce", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=39 dict_size=78 announce=[\"http://t.example/an@0\"] webseeds=[]"),
    ("syn:announce-list", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=95 dict_size=78 announce=[\"http://a.example/an@0\", \"http://b.example/an@0\", \"http://c.example/an@1\"] webseeds=[]"),
    ("syn:announce+list", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=81 dict_size=78 announce=[\"http://t.example/an@0\", \"http://a.example/an@0\"] webseeds=[]"),
    ("syn:url-list-str", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=38 dict_size=78 announce=[] webseeds=[\"http://w.example/f\"]"),
    ("syn:url-list-list", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=61 dict_size=78 announce=[] webseeds=[\"http://w.example/f\", \"http://x.example/f\"]"),
    ("syn:httpseeds", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=41 dict_size=78 announce=[] webseeds=[\"http://h.example/s\"]"),
    ("syn:comment", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"hi8\" creator=\"\" source=\"\" date=0 dict_off=41 dict_size=78 announce=[] webseeds=[]"),
    ("syn:created-by", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"me!8\" source=\"\" date=0 dict_off=50 dict_size=78 announce=[] webseeds=[]"),
    ("syn:creation-date", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=1234567 dict_off=32 dict_size=78 announce=[] webseeds=[]"),
    ("syn:creation-date-info", "OK v1=3e706a2157bb47adfcbacf53ad39ad227070355c v2=aaeb831c3a93ca82afa072b36e01c1c298fa3778e1d2465c6c26f8a9e0188d7d name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=77 dict_off=7 dict_size=98 announce=[] webseeds=[]"),
    ("syn:encoding", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=26 dict_size=78 announce=[] webseeds=[]"),
    ("syn:unknown-int", "OK v1=3507d67ab2236d3c313e8e5cee674da5bf4f7da1 v2=7b743624b9c86de51fd105894233a439a3c4530d4f86e6ab4b7e463274cddf30 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=15 dict_size=86 announce=[] webseeds=[]"),
    ("syn:unknown-str", "OK v1=4b10c33b23f7e4b850215a7ca7ee29bea4850f4f v2=872ad6acc62e5f915744c21fc0758c7e23842f687b54f18d29fd68d78448b4a2 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=15 dict_size=86 announce=[] webseeds=[]"),
    ("syn:ignored-int", "OK v1=84aaab6e43b9a7acc5ee467e3a63958a8833a01e v2=932b4c0537e2de60c7827e6b14100bb1f5ccab2fb93cd7bc024b345f8cbc53f0 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=41 dict_size=101 announce=[] webseeds=[]"),
    ("syn:ignored-str", "OK v1=24757ca5ab7bbc0ad894e90538a458e03db98835 v2=0d18ef53d0980b446af7a11d2fe8a1523f2210df62fc624b01d0712b3ef9cf47 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=37 dict_size=98 announce=[] webseeds=[]"),
    ("syn:nodes", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=35 dict_size=78 announce=[] webseeds=[]"),
    ("syn:piece-layers", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=34 dict_size=78 announce=[] webseeds=[]"),
    ("syn:magnet-info", "OK v1=6161616161616161616161616161616161616161 v2= name=dsp files=0 files_fnv=cbf29ce484222325 size=0 pieces=0 piece_size=0 priv=false v1meta=false v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=0 dict_size=0 announce=[] webseeds=[]"),
    ("syn:magnet-info-short-hash", "ERR code=0 msg="),
    ("syn:magnet-info+name", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=78 announce=[] webseeds=[]"),
    ("syn:multi-file", "OK v1=653241159ffcf4a1b6b36d025fd3343e67061fbf v2=5394e30a54755e8a389e9b80e5d21eb20fdfc7a5f7b346f011335008bec84ef0 name=dir files=2 files_fnv=e072b1d53352645a size=12 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=126 announce=[] webseeds=[]"),
    ("syn:multi-file-path-utf8", "OK v1=a57a8cfdbb7c4353de7edadfc745bc5cb6a86ef2 v2=98b61824a8a60b7fc7ce993a21dc92f9aeb9f8554bb057bcbb4bb17a46931c26 name=dir files=1 files_fnv=f5620893a03a261f size=5 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=109 announce=[] webseeds=[]"),
    ("syn:multi-file-extras", "OK v1=c00c126cf2483724d3c15e160fc3efb9f2b36eb3 v2=2a57b835fb641723b377e1a0765dc1442cd6691f3df6cf97632cfa85ebb26f55 name=dir files=1 files_fnv=2dffc2d0a076f46e size=5 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=167 announce=[] webseeds=[]"),
    ("syn:multi-file-three", "OK v1=c52b340b64de9259fe39249129ebd742b4cff97b v2=2bd8f5ba95d83c8e74682046261637c8dc702d8029dccf6ddd608b602e95e76a name=dir files=3 files_fnv=131ae3bdd30db452 size=600 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=153 announce=[] webseeds=[]"),
    ("syn:multi-file-two-pieces", "OK v1=7706e89cf6a65fbc869c1bac68bb796723fa8efc v2=f23f92facab0cfc265c17e3dfb5ab6fbfd89d6489bc8e70b6b27e06a6fa381ba name=dir files=2 files_fnv=c4bdd6bea7605a66 size=40000 pieces=2 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=151 announce=[] webseeds=[]"),
    ("syn:multi-file-dupe-path", "ERR code=22 msg=duplicate path [a]"),
    ("syn:multi-file-empty-path", "ERR code=22 msg=invalid path []"),
    ("syn:multi-file-neg-length", "ERR code=22 msg=invalid 'length': -5"),
    ("syn:multi-file-overflow", "ERR code=22 msg=total size overflows: 9223372036854775807"),
    ("syn:file-tree", "OK v1=d4a36e7a50be89c2a6d1c9861fd004ef2175d646 v2=e3aae2ba368033265d6ed0ddda130fdec2f7b45793eaa2722ddd330088e57e0e name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=131 announce=[] webseeds=[]"),
    ("syn:file-tree-attr", "OK v1=d9d8aa1620a5595e35efbc231425f36cf41b657b v2=24fe05344559a12c090385f98c483ca80f871370628c275c761b9c7c45168393 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=121 announce=[] webseeds=[]"),
    ("syn:neg-length", "ERR code=22 msg=invalid 'length': -1"),
    ("syn:zero-length", "ERR code=22 msg=no files found"),
    ("syn:piece-length-1", "ERR code=22 msg=invalid 'piece length': 1"),
    ("syn:piece-length-16383", "ERR code=22 msg=invalid 'piece length': 16383"),
    ("syn:piece-length-16384", "OK v1=e2f1e2ef7757bc60bcc2ec37b83b6257ec16cb72 v2=7ef81bc8ed07c008c03d064432d473066429688b06d768317f4ed0bb0b28a893 name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=16384 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=78 announce=[] webseeds=[]"),
    ("syn:piece-length-u32max", "OK v1=5a3b9f66b595dbfaa375fdd314c7783fa45b71ca v2=d5671582d0c7048a34b8f85230c22db97a321ecdf3ab867a8800669ab5e3967e name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=4294967295 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=83 announce=[] webseeds=[]"),
    ("syn:piece-length-u32max+1", "ERR code=22 msg=invalid 'piece length': 4294967296"),
    ("syn:piece-length-neg", "ERR code=22 msg=invalid 'piece length': -5"),
    ("syn:piece-length-top", "OK v1=395f5903542aae1149d48fa27b7649b8fe55d197 v2=2e0880f20eb922b4a6b0a8a935528eefa425f1dd46793feb734f078bc779ce8b name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=29 dict_size=56 announce=[] webseeds=[]"),
    ("syn:pieces-19", "ERR code=22 msg=invalid 'pieces' size: 19"),
    ("syn:pieces-dup", "ERR code=22 msg=invalid duplicate 'pieces'"),
    ("syn:pieces-mismatch", "ERR code=22 msg='pieces' and torrent size mismatch: 1, 2"),
    ("syn:pieces-missing", "ERR code=22 msg=missing v1 metadata"),
    ("syn:no-piece-length", "ERR code=22 msg=invalid 'piece length': 0"),
    ("syn:no-files", "ERR code=22 msg=no files found"),
    ("syn:no-name", "ERR code=22 msg=no files found"),
    ("syn:empty-name", "ERR code=22 msg=no files found"),
    ("syn:name-slash", "OK v1=c46ef68d2af0db05744ed327e11e44758b37264f v2=40fa483fa3c7db547cef92bfb7d747c62a449be4de3ed2dfe9fa39f6dbeb89b5 name=../a/b/c files=1 files_fnv=bb334ec40a422571 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=83 announce=[] webseeds=[]"),
    ("syn:no-info", "ERR code=0 msg="),
    ("syn:info-int", "ERR code=0 msg="),
    ("syn:info-empty", "ERR code=22 msg=missing v1 metadata"),
    ("syn:info-twice", "ERR code=22 msg=invalid duplicate 'pieces'"),
    ("syn:blocks-too-many", "ERR code=22 msg=torrent too large: 140737488355328 bytes"),
    ("syn:size-large-ok", "OK v1=502c1712bc63a92918865ff7efc20ea82267f18c v2=95f47cf8857d6f7fa9833797183b514f534d705427d25c642e7bfe8b356b2c6c name=foo files=1 files_fnv=0ac7812e4421121d size=1073741824 pieces=1 piece_size=1073741824 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=91 announce=[] webseeds=[]"),
    ("syn:top-int", "OK v1= v2= name= files=0 files_fnv=cbf29ce484222325 size=0 pieces=0 piece_size=0 priv=false v1meta=false v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=0 dict_size=0 announce=[] webseeds=[]"),
    ("syn:top-list", "OK v1= v2= name= files=0 files_fnv=cbf29ce484222325 size=0 pieces=0 piece_size=0 priv=false v1meta=false v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=0 dict_size=0 announce=[] webseeds=[]"),
    ("syn:top-string", "OK v1= v2= name= files=0 files_fnv=cbf29ce484222325 size=0 pieces=0 piece_size=0 priv=false v1meta=false v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=0 dict_size=0 announce=[] webseeds=[]"),
    ("syn:empty-dict", "ERR code=0 msg="),
    ("syn:empty-input", "ERR code=84 msg=no bencoded data to parse"),
    ("syn:truncated", "ERR code=84 msg=premature end-of-data reached"),
    ("syn:bad-int", "ERR code=84 msg=Malformed benc? Unable to parse integer"),
    ("syn:trailing", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=78 announce=[] webseeds=[]"),
    ("syn:deep", "ERR code=7 msg=Max stack depth reached; unable to continue parsing"),
    ("syn:lengths-both", "OK v1=3629d59c088c13916644bf680912182087ca7c2a v2=6b5176063594045e08f72d9ae26149d93714c7007332570c8af3a735d28f68d1 name=foo files=1 files_fnv=6af9272db962ee3b size=5 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=110 announce=[] webseeds=[]"),
    ("syn:files-after-length", "OK v1=1a38a99bfde3eb4fc7426e9e8e4b615e5e29cd7a v2=a86c2e42efff2b66e43175b0e4aa9a3eb25930972c879be977b954588ca9cb16 name=foo files=1 files_fnv=6af9272db962ee3b size=5 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=110 announce=[] webseeds=[]"),
    ("syn:files-twice", "OK v1=04f5b19a8d8d11a519b693f03216bf4f573cb285 v2=34b06a4852dc7e8cbeb1d986cd11e604adf36e80aeceb219de35444e7a39ca58 name=foo files=1 files_fnv=6af9272db962ee3b size=5 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=7 dict_size=132 announce=[] webseeds=[]"),
    ("syn:announce-list-tiers", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=43 dict_size=78 announce=[] webseeds=[]"),
    ("syn:announce-list-deep", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=32 dict_size=78 announce=[] webseeds=[]"),
    ("syn:url-list-deep", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=24 dict_size=78 announce=[] webseeds=[]"),
    ("syn:httpseeds-str", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"\" creator=\"\" source=\"\" date=0 dict_off=21 dict_size=78 announce=[] webseeds=[]"),
    ("syn:comment-not-utf8", "OK v1=8dc94e0956b7ad1d6f4ef4bb471323f905275e03 v2=1aa948ee91268314917de2d8ebea3d773cd489b4a0e1305d1b651378061455be name=foo files=1 files_fnv=a751d179a2bdd8a7 size=10 pieces=1 piece_size=32768 priv=false v1meta=true v2meta=false comment=\"éx\" creator=\"\" source=\"\" date=0 dict_off=21 dict_size=78 announce=[] webseeds=[]"),
    ("syn:bad-files-int", "ERR code=22 msg=missing v1 metadata"),
];
