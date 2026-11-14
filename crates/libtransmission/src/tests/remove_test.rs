use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: tests/libtransmission/remove-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeSet;
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/torrent-files.h>
use crate::torrent_files::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
use crate::shim::*;
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using SubpathAndSize = std::pair<std::string_view, uint64_t>;
pub type SubpathAndSize = (&'static [u8], u64);
//|
//| class RemoveTest : public libtransmission::test::SandboxedTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     static constexpr std::string_view Content = "Hello, World!"sv;
impl RemoveTest {
    pub(crate) const Content: &'static [u8] = sv!("Hello, World!");
}
//|     static constexpr std::string_view JunkBasename = ".DS_Store"sv;
impl RemoveTest {
    pub(crate) const JunkBasename: &'static [u8] = sv!(".DS_Store");
}
//|     static constexpr std::string_view NonJunkBasename = "passwords.txt"sv;
impl RemoveTest {
    pub(crate) const NonJunkBasename: &'static [u8] = sv!("passwords.txt");
}
//|
//|     static void sysPathRemove(char const* filename)
//|     {
impl RemoveTest {
    pub(crate) fn sysPathRemove(filename: *const c_char) {
//|         tr_sys_path_remove(filename, nullptr);
        tr_sys_path_remove(filename, None);
//|     }
    }
}
//|
//|     static auto aliceFiles()
//|     {
impl RemoveTest {
    pub(crate) fn aliceFiles() -> tr_torrent_files {
//|         static constexpr std::array<SubpathAndSize, 106> AliceFiles = { {
//|             { "alice_in_wonderland_librivox/AliceInWonderland_librivox.m4b", 87525736ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland.jpg", 81464ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland.pdf", 185367ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_abbyy.gz", 24582ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_chocr.html.gz", 22527ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_djvu.txt", 2039ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_djvu.xml", 28144ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_hocr.html", 56942ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_hocr_pageindex.json.gz", 40ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_hocr_searchtext.txt.gz", 943ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_jp2.zip", 1499986ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_page_numbers.json", 136ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_scandata.xml", 538ULL },
//|             { "alice_in_wonderland_librivox/Alice_in_Wonderland_thumb.jpg", 26987ULL },
//|             { "alice_in_wonderland_librivox/__ia_thumb.jpg", 16557ULL },
//|             { "alice_in_wonderland_librivox/alice_in_wonderland_librivox.json", 13740ULL },
//|             { "alice_in_wonderland_librivox/alice_in_wonderland_librivox.storj-store.trigger", 0ULL },
//|             { "alice_in_wonderland_librivox/alice_in_wonderland_librivox_128kb.m3u", 984ULL },
//|             { "alice_in_wonderland_librivox/alice_in_wonderland_librivox_64kb.m3u", 1044ULL },
//|             { "alice_in_wonderland_librivox/alice_in_wonderland_librivox_meta.sqlite", 20480ULL },
//|             { "alice_in_wonderland_librivox/alice_in_wonderland_librivox_meta.xml", 2805ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_01.mp3", 10249859ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_01.ogg", 7509828ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_01.png", 10779ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_01_64kb.mp3", 5124992ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_01_esshigh.json.gz", 1977ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_01_esslow.json.gz", 29258ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_01_spectrogram.png", 234022ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_02.mp3", 11772312ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_02.ogg", 5148365ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_02.png", 10962ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_02_64kb.mp3", 5886455ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_02_esshigh.json.gz", 1980ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_02_esslow.json.gz", 30287ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_02_spectrogram.png", 326161ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_03.mp3", 17024560ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_03.ogg", 12046177ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_03.png", 8725ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_03_64kb.mp3", 8512448ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_03_esshigh.json.gz", 1966ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_03_esslow.json.gz", 34110ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_03_spectrogram.png", 218264ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_04.mp3", 19087768ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_04.ogg", 9880920ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_04.png", 6055ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_04_64kb.mp3", 9544016ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_04_esshigh.json.gz", 1967ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_04_esslow.json.gz", 36154ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_04_spectrogram.png", 282145ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_05.mp3", 12946949ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_05.ogg", 7470734ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_05.png", 12061ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_05_64kb.mp3", 6473687ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_05_esshigh.json.gz", 1963ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_05_esslow.json.gz", 31048ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_05_spectrogram.png", 304150ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_06.mp3", 12413304ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_06.ogg", 7154040ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_06.png", 11383ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_06_64kb.mp3", 6206820ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_06_esshigh.json.gz", 1942ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_06_esslow.json.gz", 30295ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_06_spectrogram.png", 288601ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_07.mp3", 16742808ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_07.ogg", 10513847ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_07.png", 8180ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_07_64kb.mp3", 8371136ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_07_esshigh.json.gz", 1963ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_07_esslow.json.gz", 33992ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_07_spectrogram.png", 233725ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_08.mp3", 12784781ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_08.ogg", 9306961ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_08.png", 11470ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_08_64kb.mp3", 6392576ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_08_esshigh.json.gz", 1973ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_08_esslow.json.gz", 31964ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_08_spectrogram.png", 233626ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_09.mp3", 14528920ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_09.ogg", 8062952ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_09.png", 9439ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_09_64kb.mp3", 7264466ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_09_esshigh.json.gz", 1946ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_09_esslow.json.gz", 32295ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_09_spectrogram.png", 282898ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_10.mp3", 21894203ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_10.ogg", 15226220ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_10.png", 8796ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_10_64kb.mp3", 10947200ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_10_esshigh.json.gz", 1970ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_10_esslow.json.gz", 37062ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_10_spectrogram.png", 221277ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_11.mp3", 9919894ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_11.ogg", 7676067ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_11.png", 7140ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_11_64kb.mp3", 4959296ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_11_esshigh.json.gz", 1959ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_11_esslow.json.gz", 28694ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_11_spectrogram.png", 229471ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_12.mp3", 12359368ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_12.ogg", 8065179ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_12.png", 11074ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_12_64kb.mp3", 6179840ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_12_esshigh.json.gz", 1981ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_12_esslow.json.gz", 30975ULL },
//|             { "alice_in_wonderland_librivox/wonderland_ch_12_spectrogram.png", 235568ULL },
//|             { "alice_in_wonderland_librivox/history/files/alice_in_wonderland_librivox.storj-store.trigger.~1~", 0ULL },
//|         } };
        const AliceFiles: [SubpathAndSize; 106] = [
            (b"alice_in_wonderland_librivox/AliceInWonderland_librivox.m4b", 87525736),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland.jpg", 81464),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland.pdf", 185367),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_abbyy.gz", 24582),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_chocr.html.gz", 22527),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_djvu.txt", 2039),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_djvu.xml", 28144),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_hocr.html", 56942),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_hocr_pageindex.json.gz", 40),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_hocr_searchtext.txt.gz", 943),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_jp2.zip", 1499986),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_page_numbers.json", 136),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_scandata.xml", 538),
            (b"alice_in_wonderland_librivox/Alice_in_Wonderland_thumb.jpg", 26987),
            (b"alice_in_wonderland_librivox/__ia_thumb.jpg", 16557),
            (b"alice_in_wonderland_librivox/alice_in_wonderland_librivox.json", 13740),
            (b"alice_in_wonderland_librivox/alice_in_wonderland_librivox.storj-store.trigger", 0),
            (b"alice_in_wonderland_librivox/alice_in_wonderland_librivox_128kb.m3u", 984),
            (b"alice_in_wonderland_librivox/alice_in_wonderland_librivox_64kb.m3u", 1044),
            (b"alice_in_wonderland_librivox/alice_in_wonderland_librivox_meta.sqlite", 20480),
            (b"alice_in_wonderland_librivox/alice_in_wonderland_librivox_meta.xml", 2805),
            (b"alice_in_wonderland_librivox/wonderland_ch_01.mp3", 10249859),
            (b"alice_in_wonderland_librivox/wonderland_ch_01.ogg", 7509828),
            (b"alice_in_wonderland_librivox/wonderland_ch_01.png", 10779),
            (b"alice_in_wonderland_librivox/wonderland_ch_01_64kb.mp3", 5124992),
            (b"alice_in_wonderland_librivox/wonderland_ch_01_esshigh.json.gz", 1977),
            (b"alice_in_wonderland_librivox/wonderland_ch_01_esslow.json.gz", 29258),
            (b"alice_in_wonderland_librivox/wonderland_ch_01_spectrogram.png", 234022),
            (b"alice_in_wonderland_librivox/wonderland_ch_02.mp3", 11772312),
            (b"alice_in_wonderland_librivox/wonderland_ch_02.ogg", 5148365),
            (b"alice_in_wonderland_librivox/wonderland_ch_02.png", 10962),
            (b"alice_in_wonderland_librivox/wonderland_ch_02_64kb.mp3", 5886455),
            (b"alice_in_wonderland_librivox/wonderland_ch_02_esshigh.json.gz", 1980),
            (b"alice_in_wonderland_librivox/wonderland_ch_02_esslow.json.gz", 30287),
            (b"alice_in_wonderland_librivox/wonderland_ch_02_spectrogram.png", 326161),
            (b"alice_in_wonderland_librivox/wonderland_ch_03.mp3", 17024560),
            (b"alice_in_wonderland_librivox/wonderland_ch_03.ogg", 12046177),
            (b"alice_in_wonderland_librivox/wonderland_ch_03.png", 8725),
            (b"alice_in_wonderland_librivox/wonderland_ch_03_64kb.mp3", 8512448),
            (b"alice_in_wonderland_librivox/wonderland_ch_03_esshigh.json.gz", 1966),
            (b"alice_in_wonderland_librivox/wonderland_ch_03_esslow.json.gz", 34110),
            (b"alice_in_wonderland_librivox/wonderland_ch_03_spectrogram.png", 218264),
            (b"alice_in_wonderland_librivox/wonderland_ch_04.mp3", 19087768),
            (b"alice_in_wonderland_librivox/wonderland_ch_04.ogg", 9880920),
            (b"alice_in_wonderland_librivox/wonderland_ch_04.png", 6055),
            (b"alice_in_wonderland_librivox/wonderland_ch_04_64kb.mp3", 9544016),
            (b"alice_in_wonderland_librivox/wonderland_ch_04_esshigh.json.gz", 1967),
            (b"alice_in_wonderland_librivox/wonderland_ch_04_esslow.json.gz", 36154),
            (b"alice_in_wonderland_librivox/wonderland_ch_04_spectrogram.png", 282145),
            (b"alice_in_wonderland_librivox/wonderland_ch_05.mp3", 12946949),
            (b"alice_in_wonderland_librivox/wonderland_ch_05.ogg", 7470734),
            (b"alice_in_wonderland_librivox/wonderland_ch_05.png", 12061),
            (b"alice_in_wonderland_librivox/wonderland_ch_05_64kb.mp3", 6473687),
            (b"alice_in_wonderland_librivox/wonderland_ch_05_esshigh.json.gz", 1963),
            (b"alice_in_wonderland_librivox/wonderland_ch_05_esslow.json.gz", 31048),
            (b"alice_in_wonderland_librivox/wonderland_ch_05_spectrogram.png", 304150),
            (b"alice_in_wonderland_librivox/wonderland_ch_06.mp3", 12413304),
            (b"alice_in_wonderland_librivox/wonderland_ch_06.ogg", 7154040),
            (b"alice_in_wonderland_librivox/wonderland_ch_06.png", 11383),
            (b"alice_in_wonderland_librivox/wonderland_ch_06_64kb.mp3", 6206820),
            (b"alice_in_wonderland_librivox/wonderland_ch_06_esshigh.json.gz", 1942),
            (b"alice_in_wonderland_librivox/wonderland_ch_06_esslow.json.gz", 30295),
            (b"alice_in_wonderland_librivox/wonderland_ch_06_spectrogram.png", 288601),
            (b"alice_in_wonderland_librivox/wonderland_ch_07.mp3", 16742808),
            (b"alice_in_wonderland_librivox/wonderland_ch_07.ogg", 10513847),
            (b"alice_in_wonderland_librivox/wonderland_ch_07.png", 8180),
            (b"alice_in_wonderland_librivox/wonderland_ch_07_64kb.mp3", 8371136),
            (b"alice_in_wonderland_librivox/wonderland_ch_07_esshigh.json.gz", 1963),
            (b"alice_in_wonderland_librivox/wonderland_ch_07_esslow.json.gz", 33992),
            (b"alice_in_wonderland_librivox/wonderland_ch_07_spectrogram.png", 233725),
            (b"alice_in_wonderland_librivox/wonderland_ch_08.mp3", 12784781),
            (b"alice_in_wonderland_librivox/wonderland_ch_08.ogg", 9306961),
            (b"alice_in_wonderland_librivox/wonderland_ch_08.png", 11470),
            (b"alice_in_wonderland_librivox/wonderland_ch_08_64kb.mp3", 6392576),
            (b"alice_in_wonderland_librivox/wonderland_ch_08_esshigh.json.gz", 1973),
            (b"alice_in_wonderland_librivox/wonderland_ch_08_esslow.json.gz", 31964),
            (b"alice_in_wonderland_librivox/wonderland_ch_08_spectrogram.png", 233626),
            (b"alice_in_wonderland_librivox/wonderland_ch_09.mp3", 14528920),
            (b"alice_in_wonderland_librivox/wonderland_ch_09.ogg", 8062952),
            (b"alice_in_wonderland_librivox/wonderland_ch_09.png", 9439),
            (b"alice_in_wonderland_librivox/wonderland_ch_09_64kb.mp3", 7264466),
            (b"alice_in_wonderland_librivox/wonderland_ch_09_esshigh.json.gz", 1946),
            (b"alice_in_wonderland_librivox/wonderland_ch_09_esslow.json.gz", 32295),
            (b"alice_in_wonderland_librivox/wonderland_ch_09_spectrogram.png", 282898),
            (b"alice_in_wonderland_librivox/wonderland_ch_10.mp3", 21894203),
            (b"alice_in_wonderland_librivox/wonderland_ch_10.ogg", 15226220),
            (b"alice_in_wonderland_librivox/wonderland_ch_10.png", 8796),
            (b"alice_in_wonderland_librivox/wonderland_ch_10_64kb.mp3", 10947200),
            (b"alice_in_wonderland_librivox/wonderland_ch_10_esshigh.json.gz", 1970),
            (b"alice_in_wonderland_librivox/wonderland_ch_10_esslow.json.gz", 37062),
            (b"alice_in_wonderland_librivox/wonderland_ch_10_spectrogram.png", 221277),
            (b"alice_in_wonderland_librivox/wonderland_ch_11.mp3", 9919894),
            (b"alice_in_wonderland_librivox/wonderland_ch_11.ogg", 7676067),
            (b"alice_in_wonderland_librivox/wonderland_ch_11.png", 7140),
            (b"alice_in_wonderland_librivox/wonderland_ch_11_64kb.mp3", 4959296),
            (b"alice_in_wonderland_librivox/wonderland_ch_11_esshigh.json.gz", 1959),
            (b"alice_in_wonderland_librivox/wonderland_ch_11_esslow.json.gz", 28694),
            (b"alice_in_wonderland_librivox/wonderland_ch_11_spectrogram.png", 229471),
            (b"alice_in_wonderland_librivox/wonderland_ch_12.mp3", 12359368),
            (b"alice_in_wonderland_librivox/wonderland_ch_12.ogg", 8065179),
            (b"alice_in_wonderland_librivox/wonderland_ch_12.png", 11074),
            (b"alice_in_wonderland_librivox/wonderland_ch_12_64kb.mp3", 6179840),
            (b"alice_in_wonderland_librivox/wonderland_ch_12_esshigh.json.gz", 1981),
            (b"alice_in_wonderland_librivox/wonderland_ch_12_esslow.json.gz", 30975),
            (b"alice_in_wonderland_librivox/wonderland_ch_12_spectrogram.png", 235568),
            (b"alice_in_wonderland_librivox/history/files/alice_in_wonderland_librivox.storj-store.trigger.~1~", 0),
        ];
//|
//|         auto files = tr_torrent_files{};
        let mut files = tr_torrent_files::new();
//|
//|         for (auto const& file : AliceFiles)
//|         {
        for file in AliceFiles.iter() {
//|             auto const& [filename, size] = file;
            let (filename, size) = *file;
//|             files.add(filename, size);
            files.add(filename, size);
//|         }
        }
//|
//|         return files;
        return files;
//|     }
    }
}
//|
//|     static auto ubuntuFiles()
//|     {
impl RemoveTest {
    pub(crate) fn ubuntuFiles() -> tr_torrent_files {
//|         static auto constexpr Files = std::array<SubpathAndSize, 1>{ { { "ubuntu-20.04.4-desktop-amd64.iso"sv,
//|                                                                          3379068928ULL } } };
        const Files: [SubpathAndSize; 1] = [(sv!("ubuntu-20.04.4-desktop-amd64.iso"), 3379068928)];
//|
//|         auto files = tr_torrent_files{};
        let mut files = tr_torrent_files::new();
//|
//|         for (auto const& file : Files)
//|         {
        for file in Files.iter() {
//|             auto const& [filename, size] = file;
            let (filename, size) = *file;
//|             files.add(filename, size);
            files.add(filename, size);
//|         }
        }
//|
//|         return files;
        return files;
//|     }
    }
}
//|
//|     static auto createFiles(tr_torrent_files const& files, char const* parent)
//|     {
impl RemoveTest {
    pub(crate) fn createFiles(files: &tr_torrent_files, parent: *const c_char) -> BTreeSet<Vec<u8>> {
//|         auto paths = std::set<std::string>{};
        let mut paths = BTreeSet::new();
//|
//|         for (tr_file_index_t i = 0, n = files.file_count(); i < n; ++i)
//|         {
        {
            let mut i: tr_file_index_t = 0;
            let n: tr_file_index_t = files.file_count();
            while i < n {
//|             auto walk = tr_pathbuf{ parent, '/', files.path(i) };
            // [deviation: remove_test.001]
            let mut walk = tr_pathbuf::new__2((&(parent as *const u8), &b'/', files.path(i)));
//|             createFileWithContents(walk, std::data(Content), std::size(Content));
            SandboxedTest::createFileWithContents(walk.operator_string_view(), RemoveTest::Content.as_ptr() as *const c_void, RemoveTest::Content.len());
//|             paths.emplace(walk);
            paths.insert(walk.sv().to_vec());
//|
//|             while (!tr_sys_path_is_same(parent, walk))
//|             {
            // C++ picks the char const* overload here: the T const& template is removed by its decltype(&T::c_str) SFINAE for T = char const*, and tr_strbuf converts through operator auto (tr-strbuf.h).
            while !tr_sys_path_is_same(parent, walk.operator_auto() as *const c_char, None) {
//|                 walk.popdir();
                walk.popdir();
//|                 paths.emplace(walk);
                paths.insert(walk.sv().to_vec());
//|             }
            }
//|         }
            i = i.wrapping_add(1);
        }
        }
//|
//|         return paths;
        return paths;
//|     }
    }
}
//|
//|     static auto getSubtreeContents(std::string_view parent_dir)
//|     {
impl RemoveTest {
    pub(crate) fn getSubtreeContents(parent_dir: &[u8]) -> BTreeSet<Vec<u8>> {
//|         auto filenames = std::set<std::string>{};
        let mut filenames = BTreeSet::new();
//|
//|         auto file_func = [&filenames](char const* filename)
//|         {
        let mut file_func = |filename: *const c_char| {
//|             filenames.emplace(filename);
            // SAFETY: filename is a NUL-terminated C string passed by depthFirstWalk(), as upstream.
            filenames.insert(unsafe { cstr_to_sv(filename) }.to_vec());
//|         };
        };
//|
//|         libtransmission::test::depthFirstWalk(tr_pathbuf{ parent_dir }, file_func);
        depthFirstWalk(tr_pathbuf::new__2((parent_dir,)).operator_auto() as *const c_char, &mut file_func);
//|
//|         return filenames;
        return filenames;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Debug)]
pub struct RemoveTest {
    pub base: SandboxedTest,
}
impl Fixture for RemoveTest {
    fn __new() -> Self { RemoveTest { base: SandboxedTest::__new() } }
    fn SetUpTestSuite() { SandboxedTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(RemoveTest, RemovesSingleFile)
//| {
TEST_F!(RemoveTest, RemovesSingleFile, |this| {
//|     auto const parent = sandboxDir();
    let parent = this.base.sandboxDir();
//|     auto expected_tree = std::set<std::string>{ parent };
    let mut expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     auto const files = ubuntuFiles();
    let files = RemoveTest::ubuntuFiles();
//|     expected_tree = createFiles(files, parent.c_str());
    expected_tree = RemoveTest::createFiles(&files, c_str(&parent).as_ptr());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     files.remove(parent, "tmpdir_prefix"sv, sysPathRemove);
    files.remove(&parent, sv!("tmpdir_prefix"), &mut RemoveTest::sysPathRemove, None);
//|     expected_tree = { parent };
    expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//| }
});
//|
//| TEST_F(RemoveTest, RemovesSubtree)
//| {
TEST_F!(RemoveTest, RemovesSubtree, |this| {
//|     auto const parent = sandboxDir();
    let parent = this.base.sandboxDir();
//|     auto expected_tree = std::set<std::string>{ parent };
    let mut expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     auto const files = aliceFiles();
    let files = RemoveTest::aliceFiles();
//|     expected_tree = createFiles(files, parent.c_str());
    expected_tree = RemoveTest::createFiles(&files, c_str(&parent).as_ptr());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     files.remove(parent, "tmpdir_prefix"sv, sysPathRemove);
    files.remove(&parent, sv!("tmpdir_prefix"), &mut RemoveTest::sysPathRemove, None);
//|     expected_tree = { parent };
    expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//| }
});
//|
//| TEST_F(RemoveTest, RemovesLeftoverJunk)
//| {
TEST_F!(RemoveTest, RemovesLeftoverJunk, |this| {
//|     auto const parent = sandboxDir();
    let parent = this.base.sandboxDir();
//|     auto expected_tree = std::set<std::string>{ parent };
    let mut expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     auto const files = aliceFiles();
    let files = RemoveTest::aliceFiles();
//|     expected_tree = createFiles(files, parent.c_str());
    expected_tree = RemoveTest::createFiles(&files, c_str(&parent).as_ptr());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     // add a junk file *inside of* the torrent's top directory.
//|     auto const junk_file = tr_pathbuf{ parent, "/alice_in_wonderland_librivox/"sv, JunkBasename };
    let junk_file = tr_pathbuf::new__2((&parent, sv!("/alice_in_wonderland_librivox/"), RemoveTest::JunkBasename));
//|     createFileWithContents(junk_file, std::data(Content), std::size(Content));
    SandboxedTest::createFileWithContents(junk_file.operator_string_view(), RemoveTest::Content.as_ptr() as *const c_void, RemoveTest::Content.len());
//|     expected_tree.emplace(junk_file);
    expected_tree.insert(junk_file.sv().to_vec());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     files.remove(parent, "tmpdir_prefix"sv, sysPathRemove);
    files.remove(&parent, sv!("tmpdir_prefix"), &mut RemoveTest::sysPathRemove, None);
//|     expected_tree = { parent };
    expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//| }
});
//|
//| TEST_F(RemoveTest, LeavesSiblingsAlone)
//| {
TEST_F!(RemoveTest, LeavesSiblingsAlone, |this| {
//|     auto const parent = sandboxDir();
    let parent = this.base.sandboxDir();
//|     auto expected_tree = std::set<std::string>{ parent };
    let mut expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     auto const files = aliceFiles();
    let files = RemoveTest::aliceFiles();
//|     expected_tree = createFiles(files, parent.c_str());
    expected_tree = RemoveTest::createFiles(&files, c_str(&parent).as_ptr());
//|     EXPECT_GT(std::size(expected_tree), 100U);
    EXPECT_GT!(expected_tree.len(), 100);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     // add a junk file *as a sibling of* the torrent's top directory.
//|     auto const junk_file = tr_pathbuf{ parent, '/', JunkBasename };
    let junk_file = tr_pathbuf::new__2((&parent, &b'/', RemoveTest::JunkBasename));
//|     createFileWithContents(junk_file, std::data(Content), std::size(Content));
    SandboxedTest::createFileWithContents(junk_file.operator_string_view(), RemoveTest::Content.as_ptr() as *const c_void, RemoveTest::Content.len());
//|     expected_tree.emplace(junk_file);
    expected_tree.insert(junk_file.sv().to_vec());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     // add a non-junk file *as a sibling of* the torrent's top directory.
//|     auto const non_junk_file = tr_pathbuf{ parent, '/', NonJunkBasename };
    let non_junk_file = tr_pathbuf::new__2((&parent, &b'/', RemoveTest::NonJunkBasename));
//|     createFileWithContents(non_junk_file, std::data(Content), std::size(Content));
    SandboxedTest::createFileWithContents(non_junk_file.operator_string_view(), RemoveTest::Content.as_ptr() as *const c_void, RemoveTest::Content.len());
//|     expected_tree.emplace(non_junk_file);
    expected_tree.insert(non_junk_file.sv().to_vec());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     files.remove(parent, "tmpdir_prefix"sv, sysPathRemove);
    files.remove(&parent, sv!("tmpdir_prefix"), &mut RemoveTest::sysPathRemove, None);
//|     expected_tree = { parent, junk_file.c_str(), non_junk_file.c_str() };
    expected_tree = BTreeSet::from([parent.clone(), junk_file.sv().to_vec(), non_junk_file.sv().to_vec()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//| }
});
//|
//| TEST_F(RemoveTest, LeavesNonJunkAlone)
//| {
TEST_F!(RemoveTest, LeavesNonJunkAlone, |this| {
//|     auto const parent = sandboxDir();
    let parent = this.base.sandboxDir();
//|     auto expected_tree = std::set<std::string>{ parent };
    let mut expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     auto const files = aliceFiles();
    let files = RemoveTest::aliceFiles();
//|     expected_tree = createFiles(files, parent.c_str());
    expected_tree = RemoveTest::createFiles(&files, c_str(&parent).as_ptr());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     // add a non-junk file.
//|     auto const nonjunk_file = tr_pathbuf{ parent, "/alice_in_wonderland_librivox/"sv, NonJunkBasename };
    let nonjunk_file = tr_pathbuf::new__2((&parent, sv!("/alice_in_wonderland_librivox/"), RemoveTest::NonJunkBasename));
//|     createFileWithContents(nonjunk_file, std::data(Content), std::size(Content));
    SandboxedTest::createFileWithContents(nonjunk_file.operator_string_view(), RemoveTest::Content.as_ptr() as *const c_void, RemoveTest::Content.len());
//|     expected_tree.emplace(nonjunk_file);
    expected_tree.insert(nonjunk_file.sv().to_vec());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     files.remove(parent, "tmpdir_prefix"sv, sysPathRemove);
    files.remove(&parent, sv!("tmpdir_prefix"), &mut RemoveTest::sysPathRemove, None);
//|     expected_tree = { parent, std::string{ tr_sys_path_dirname(nonjunk_file) }, nonjunk_file.c_str() };
    expected_tree = BTreeSet::from([parent.clone(), tr_sys_path_dirname(nonjunk_file.operator_string_view()).to_vec(), nonjunk_file.sv().to_vec()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//| }
});
//|
//| TEST_F(RemoveTest, PreservesDirectoryHierarchyIfPossible)
//| {
TEST_F!(RemoveTest, PreservesDirectoryHierarchyIfPossible, |this| {
//|     auto const parent = sandboxDir();
    let parent = this.base.sandboxDir();
//|     auto expected_tree = std::set<std::string>{ parent };
    let mut expected_tree = BTreeSet::from([parent.clone()]);
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     // add a recycle bin
//|     auto const recycle_bin = tr_pathbuf{ parent, "/Trash"sv };
    let recycle_bin = tr_pathbuf::new__2((&parent, sv!("/Trash")));
//|     tr_sys_dir_create(recycle_bin, TR_SYS_DIR_CREATE_PARENTS, 0777);
    tr_sys_dir_create__2(&recycle_bin, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, None);
//|     expected_tree.emplace(recycle_bin);
    expected_tree.insert(recycle_bin.sv().to_vec());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     auto const files = aliceFiles();
    let files = RemoveTest::aliceFiles();
//|     expected_tree = createFiles(files, parent.c_str());
    expected_tree = RemoveTest::createFiles(&files, c_str(&parent).as_ptr());
//|     expected_tree.emplace(recycle_bin);
    expected_tree.insert(recycle_bin.sv().to_vec());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//|
//|     auto const recycle_func = [&recycle_bin](char const* filename)
//|     {
    let mut recycle_func = |filename: *const c_char| {
//|         tr_sys_path_rename(filename, tr_pathbuf{ recycle_bin, '/', tr_sys_path_basename(filename) });
        // C++ picks the char const* overload here: the T const& template is removed by its decltype(&T::c_str) SFINAE for T = char const*, and tr_strbuf converts through operator auto (tr-strbuf.h).
        // SAFETY: filename is a NUL-terminated C string passed by depthFirstWalk(), as upstream.
        tr_sys_path_rename(filename, tr_pathbuf::new__2((&recycle_bin, &b'/', tr_sys_path_basename(unsafe { cstr_to_sv(filename) }, None))).operator_auto() as *const c_char, None);
//|     };
    };
//|     files.remove(parent, "tmpdir_prefix"sv, recycle_func);
    files.remove(&parent, sv!("tmpdir_prefix"), &mut recycle_func, None);
//|
//|     // after remove, the subtree should be:
//|     expected_tree = { parent, recycle_bin.c_str() };
    expected_tree = BTreeSet::from([parent.clone(), recycle_bin.sv().to_vec()]);
//|     for (tr_file_index_t i = 0, n = files.file_count(); i < n; ++i)
//|     {
        {
            let mut i: tr_file_index_t = 0;
            let n: tr_file_index_t = files.file_count();
            while i < n {
//|         expected_tree.emplace(tr_pathbuf{ recycle_bin, '/', files.path(i) });
        expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, &b'/', files.path(i))).sv().to_vec());
//|     }
        i = i.wrapping_add(1);
        }
        }
//|     expected_tree.emplace(tr_pathbuf{ recycle_bin, "/alice_in_wonderland_librivox"sv });
    expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, sv!("/alice_in_wonderland_librivox"))).sv().to_vec());
//|     expected_tree.emplace(tr_pathbuf{ recycle_bin, "/alice_in_wonderland_librivox/history"sv });
    expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, sv!("/alice_in_wonderland_librivox/history"))).sv().to_vec());
//|     expected_tree.emplace(tr_pathbuf{ recycle_bin, "/alice_in_wonderland_librivox/history/files"sv });
    expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, sv!("/alice_in_wonderland_librivox/history/files"))).sv().to_vec());
//|     EXPECT_EQ(expected_tree, getSubtreeContents(parent));
    EXPECT_EQ!(expected_tree, RemoveTest::getSubtreeContents(&parent));
//| }
});
