use crate::*;
use std::ffi::{c_char};
//@ upstream: tests/libtransmission/clients-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/crypto-utils.h> // tr_rand_obj()
use crate::crypto_utils::*;
//| #include <libtransmission/clients.h>
use crate::clients::*;
//| #include <libtransmission/tr-macros.h>
use crate::tr_macros::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST(Client, clientForId)
//| {
TEST!(Client, clientForId, {
//|     struct LocalTest
//|     {
//|         std::string_view peer_id;
// [no-equivalent: field; see struct LocalTest below]
//|         std::string_view expected_client;
// [no-equivalent: field; see struct LocalTest below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LocalTest {
    pub peer_id: &'static [u8],
    pub expected_client: &'static [u8],
}
//|
//|     auto constexpr Tests = std::array<LocalTest, 47>{
//|         { { "-ADB560-"sv, "Advanced Download Manager 11.5.6"sv },
//|           { "-AZ8421-"sv, "Azureus / Vuze 8.4.2.1"sv },
//|           { "-BC0241-"sv, "BitComet 2.41"sv }, // two major, two minor
//|           { "-BI2300-"sv, "BiglyBT 2.3.0.0"sv },
//|           { "-BL246326"sv, "BitLord 2.4.6-326"sv }, // Style used after BitLord 0.59
//|           { "-BN0001-"sv, "Baidu Netdisk"sv }, // Baidu Netdisk Client v5.5.4
//|           { "-BT791B-"sv, "BitTorrent 7.9.1 (Beta)"sv },
//|           { "-BT791\0-"sv, "BitTorrent 7.9.1"sv },
//|           { "-BW1293-"sv, "BitTorrent Web 1.2.9"sv }, // BitTorrent Web 1.2.9.4938 (9924)
//|           { "-FC1013-"sv, "FileCroc 1.0.1.3"sv },
//|           { "-FC1013-"sv, "FileCroc 1.0.1.3"sv },
//|           { "-FD51@\xFF-"sv, "Free Download Manager 5.1.x"sv }, // Negative test case
//|           { "-FD51R\xFF-"sv, "Free Download Manager 5.1.27"sv },
//|           { "-FD51W\xFF-"sv, "Free Download Manager 5.1.32"sv },
//|           { "-FD51\x5D\xC7-"sv, "Free Download Manager 5.1.x"sv }, // Free Download Manager 5.1.38.7312 (79f26aa)
//|           { "-FL51FF-"sv, "Folx 5.x"sv }, // Folx v5.2.1.13690
//|           { "-FW6830-"sv, "FrostWire 6.8.3"sv },
//|           { "-IIO\x10\x2D\x04-"sv, "-IIO%10-%04-"sv },
//|           { "-I\05O\x08\x03\x01-"sv, "-I%05O%08%03%01-"sv },
//|           { "-KT33D1-"sv, "KTorrent 3.3 Dev 1"sv },
//|           { "-Lr10X0-"sv, "LibreTorrent 1.0.33"sv },
//|           { "-MR1100-"sv, "Miro 1.1.0.0"sv },
//|           { "-PI0091-"sv, "PicoTorrent 0.09.1"sv },
//|           { "-PI0120-"sv, "PicoTorrent 0.12.0"sv },
//|           { "-TB2137-"sv, "Torch Browser"sv }, // Torch Browser 55.0.0.12137
//|           { "-TR0006-"sv, "Transmission 0.6"sv },
//|           { "-TR0072-"sv, "Transmission 0.72"sv },
//|           { "-TR111Z-"sv, "Transmission 1.11 (Dev)"sv },
//|           { "-TR400B-"sv, "Transmission 4.0.0 (Beta)"sv },
//|           { "-TR4000-"sv, "Transmission 4.0.0"sv },
//|           { "-TR4Az0-"sv, "Transmission 4.10.61"sv },
//|           { "-UT341\0-"sv, "\xc2\xb5Torrent 3.4.1"sv },
//|           { "-UT7a5\0-"sv, "\xc2\xb5Torrent 7.10.5"sv },
//|           { "-UW110Q-"sv, "\xc2\xb5Torrent Web 1.1.0"sv },
//|           { "-UW1110Q"sv, "\xc2\xb5Torrent Web 1.1.10"sv }, // wider version
//|           { "-WS1000-"sv, "HTTP Seed"sv },
//|           { "-WW0007-"sv, "WebTorrent 0.0.0.7"sv },
//|           { "-XF9990-"sv, "Xfplay 9.9.9"sv }, // Older Xfplay versions have three digit version number
//|           { "-XF9992-"sv, "Xfplay 9.9.92"sv }, // Xfplay 9.9.92 to 9.9.94 uses "-XF9992-"
//|           { "A2-1-18-8-"sv, "aria2 1.18.8"sv },
//|           { "A2-1-2-0-"sv, "aria2 1.2.0"sv },
//|           { "FD6k4SYy9BOU4U4rk3-J"sv, "Free Download Manager 6"sv }, // Free Download Manager 6.17.0.4792 (9a17ce2)
//|           { "S58B-----"sv, "Shad0w 5.8.11"sv },
//|           { "Q1-23-4-"sv, "Queen Bee 1.23.4"sv },
//|           { "TIX0193-"sv, "Tixati 1.93"sv },
//|           { "\x65\x78\x62\x63\x00\x38\x4C\x4F\x52\x44\x32\x00\x04\x8E\xCE\xD5\x7B\xD7\x10\x28"sv, "BitLord 0.56"sv },
//|           { "\x65\x78\x62\x63\x00\x38\x7A\x44\x63\x10\x2D\x6E\x9A\xD6\x72\x3B\x33\x9F\x35\xA9"sv, "BitComet 0.56"sv } }
//|     };
const Tests: [LocalTest; 47] = [
    LocalTest { peer_id: sv!("-ADB560-"), expected_client: sv!("Advanced Download Manager 11.5.6") },
    LocalTest { peer_id: sv!("-AZ8421-"), expected_client: sv!("Azureus / Vuze 8.4.2.1") },
    LocalTest { peer_id: sv!("-BC0241-"), expected_client: sv!("BitComet 2.41") },
    LocalTest { peer_id: sv!("-BI2300-"), expected_client: sv!("BiglyBT 2.3.0.0") },
    LocalTest { peer_id: sv!("-BL246326"), expected_client: sv!("BitLord 2.4.6-326") },
    LocalTest { peer_id: sv!("-BN0001-"), expected_client: sv!("Baidu Netdisk") },
    LocalTest { peer_id: sv!("-BT791B-"), expected_client: sv!("BitTorrent 7.9.1 (Beta)") },
    LocalTest { peer_id: sv!("-BT791\0-"), expected_client: sv!("BitTorrent 7.9.1") },
    LocalTest { peer_id: sv!("-BW1293-"), expected_client: sv!("BitTorrent Web 1.2.9") },
    LocalTest { peer_id: sv!("-FC1013-"), expected_client: sv!("FileCroc 1.0.1.3") },
    LocalTest { peer_id: sv!("-FC1013-"), expected_client: sv!("FileCroc 1.0.1.3") },
    LocalTest { peer_id: b"-FD51@\xFF-", expected_client: sv!("Free Download Manager 5.1.x") },
    LocalTest { peer_id: b"-FD51R\xFF-", expected_client: sv!("Free Download Manager 5.1.27") },
    LocalTest { peer_id: b"-FD51W\xFF-", expected_client: sv!("Free Download Manager 5.1.32") },
    LocalTest { peer_id: b"-FD51\x5D\xC7-", expected_client: sv!("Free Download Manager 5.1.x") },
    LocalTest { peer_id: sv!("-FL51FF-"), expected_client: sv!("Folx 5.x") },
    LocalTest { peer_id: sv!("-FW6830-"), expected_client: sv!("FrostWire 6.8.3") },
    LocalTest { peer_id: sv!("-IIO\x10\x2D\x04-"), expected_client: sv!("-IIO%10-%04-") },
    LocalTest { peer_id: sv!("-I\x05O\x08\x03\x01-"), expected_client: sv!("-I%05O%08%03%01-") },
    LocalTest { peer_id: sv!("-KT33D1-"), expected_client: sv!("KTorrent 3.3 Dev 1") },
    LocalTest { peer_id: sv!("-Lr10X0-"), expected_client: sv!("LibreTorrent 1.0.33") },
    LocalTest { peer_id: sv!("-MR1100-"), expected_client: sv!("Miro 1.1.0.0") },
    LocalTest { peer_id: sv!("-PI0091-"), expected_client: sv!("PicoTorrent 0.09.1") },
    LocalTest { peer_id: sv!("-PI0120-"), expected_client: sv!("PicoTorrent 0.12.0") },
    LocalTest { peer_id: sv!("-TB2137-"), expected_client: sv!("Torch Browser") },
    LocalTest { peer_id: sv!("-TR0006-"), expected_client: sv!("Transmission 0.6") },
    LocalTest { peer_id: sv!("-TR0072-"), expected_client: sv!("Transmission 0.72") },
    LocalTest { peer_id: sv!("-TR111Z-"), expected_client: sv!("Transmission 1.11 (Dev)") },
    LocalTest { peer_id: sv!("-TR400B-"), expected_client: sv!("Transmission 4.0.0 (Beta)") },
    LocalTest { peer_id: sv!("-TR4000-"), expected_client: sv!("Transmission 4.0.0") },
    LocalTest { peer_id: sv!("-TR4Az0-"), expected_client: sv!("Transmission 4.10.61") },
    LocalTest { peer_id: sv!("-UT341\0-"), expected_client: b"\xc2\xb5Torrent 3.4.1" },
    LocalTest { peer_id: sv!("-UT7a5\0-"), expected_client: b"\xc2\xb5Torrent 7.10.5" },
    LocalTest { peer_id: sv!("-UW110Q-"), expected_client: b"\xc2\xb5Torrent Web 1.1.0" },
    LocalTest { peer_id: sv!("-UW1110Q"), expected_client: b"\xc2\xb5Torrent Web 1.1.10" },
    LocalTest { peer_id: sv!("-WS1000-"), expected_client: sv!("HTTP Seed") },
    LocalTest { peer_id: sv!("-WW0007-"), expected_client: sv!("WebTorrent 0.0.0.7") },
    LocalTest { peer_id: sv!("-XF9990-"), expected_client: sv!("Xfplay 9.9.9") },
    LocalTest { peer_id: sv!("-XF9992-"), expected_client: sv!("Xfplay 9.9.92") },
    LocalTest { peer_id: sv!("A2-1-18-8-"), expected_client: sv!("aria2 1.18.8") },
    LocalTest { peer_id: sv!("A2-1-2-0-"), expected_client: sv!("aria2 1.2.0") },
    LocalTest { peer_id: sv!("FD6k4SYy9BOU4U4rk3-J"), expected_client: sv!("Free Download Manager 6") },
    LocalTest { peer_id: sv!("S58B-----"), expected_client: sv!("Shad0w 5.8.11") },
    LocalTest { peer_id: sv!("Q1-23-4-"), expected_client: sv!("Queen Bee 1.23.4") },
    LocalTest { peer_id: sv!("TIX0193-"), expected_client: sv!("Tixati 1.93") },
    LocalTest { peer_id: b"\x65\x78\x62\x63\x00\x38\x4C\x4F\x52\x44\x32\x00\x04\x8E\xCE\xD5\x7B\xD7\x10\x28", expected_client: sv!("BitLord 0.56") },
    LocalTest { peer_id: b"\x65\x78\x62\x63\x00\x38\x7A\x44\x63\x10\x2D\x6E\x9A\xD6\x72\x3B\x33\x9F\x35\xA9", expected_client: sv!("BitComet 0.56") },
];
//|
//|     for (auto const& test : Tests)
//|     {
for test in Tests.iter() {
//|         auto peer_id = tr_rand_obj<tr_peer_id_t>();
let mut peer_id = tr_rand_obj::<tr_peer_id_t>();
//|         std::copy(std::begin(test.peer_id), std::end(test.peer_id), std::begin(peer_id));
peer_id[..test.peer_id.len()].copy_from_slice(test.peer_id);
//|
//|         auto buf = std::array<char, 128>{};
let mut buf = [0u8; 128];
//|         tr_clientForId(buf.data(), buf.size(), peer_id);
tr_clientForId(buf.as_mut_ptr() as *mut c_char, buf.len(), peer_id);
//|         EXPECT_EQ(test.expected_client, std::string_view{ buf.data() });
// SAFETY: tr_clientForId writes a NUL-terminated string into buf, as upstream
let uv = unsafe { shim::cstr_to_sv(buf.as_ptr() as *const c_char) };
EXPECT_EQ!(test.expected_client, uv);
//|     }
}
//| }
});
//|
//| TEST(Client, clientForIdFuzzRegressions)
//| {
TEST!(Client, clientForIdFuzzRegressions, {
//|     auto constexpr Tests = std::array<std::string_view, 5>{
//|         "LVJTp3u+Aptl01HjzTHXVC5b9g4="sv, "LWJrHb2OpoNsJdODHA7iyXjnHxc="sv, "LU1PjpTjmvUth+f15YTOOggXl3k="sv,
//|         "LUxU1gO7xhfBD4bmyZkB+neZIx0="sv, "LVJTp3u+Aptl01HjzTHXVC5b9g4="sv,
//|     };
const Tests: [&[u8]; 5] = [
    sv!("LVJTp3u+Aptl01HjzTHXVC5b9g4="),
    sv!("LWJrHb2OpoNsJdODHA7iyXjnHxc="),
    sv!("LU1PjpTjmvUth+f15YTOOggXl3k="),
    sv!("LUxU1gO7xhfBD4bmyZkB+neZIx0="),
    sv!("LVJTp3u+Aptl01HjzTHXVC5b9g4="),
];
//|
//|     for (auto const& test : Tests)
//|     {
for test in Tests.iter() {
//|         auto const input = tr_base64_decode(test);
let input = tr_base64_decode(*test);
//|         auto peer_id = tr_peer_id_t{};
let mut peer_id: tr_peer_id_t = [0u8; 20];
//|         std::copy(std::begin(input), std::end(input), std::begin(peer_id));
peer_id[..input.len()].copy_from_slice(&input);
//|         auto buf = std::array<char, 128>{};
let mut buf = [0u8; 128];
//|         tr_clientForId(buf.data(), buf.size(), peer_id);
tr_clientForId(buf.as_mut_ptr() as *mut c_char, buf.len(), peer_id);
//|     }
}
//| }
});
//|
//| TEST(Client, clientForIdFuzz)
//| {
TEST!(Client, clientForIdFuzz, {
//|     for (size_t i = 0; i < 10000; ++i)
//|     {
{
    let mut i: usize = 0;
    while i < 10000 {
//|         auto peer_id = tr_rand_obj<tr_peer_id_t>();
let mut peer_id = tr_rand_obj::<tr_peer_id_t>();
//|         auto buf = std::array<char, 128>{};
let mut buf = [0u8; 128];
//|         tr_clientForId(buf.data(), buf.size(), peer_id);
tr_clientForId(buf.as_mut_ptr() as *mut c_char, buf.len(), peer_id);
//|     }
i = i.wrapping_add(1);
    }
}
//| }
});

// ---- Rust-only section: Phase 4 regression tests, not translated from upstream (U9c, fixes U9a A2).
// tr_clientForId searches the table with libstdc++'s std::equal_range; the table is not partitioned
// for keys under the prefix pairs -WT/-WT-, M/Mbrst, Q/QVOD, so two partition_point calls differ.
// Expected names come from the C++ 4.1.4 reference (scripts/difftest-lib.sh, mode clients).
TEST!(Client, phase4_clientForId_equal_range_prefix_pairs, {
    let name = |id: &[u8; 20]| -> Vec<u8> {
        let mut buf = [0u8; 128];
        tr_clientForId(buf.as_mut_ptr() as *mut c_char, buf.len(), *id);
        let end = buf.iter().position(|&c| c == 0).unwrap();
        buf[..end].to_vec()
    };
    EXPECT_EQ!(b"BitLet 1.3.8.6".to_vec(), name(b"-WT1386-NCS)hSBS`rp8"));
    EXPECT_EQ!(b"BitTorrent".to_vec(), name(b"Mi'Yv7pBxlL&\\,[;GD^p"));
    // C++ finds no entry for this id and prints the raw id; the two-partition_point version found "Queen Bee"
    EXPECT_EQ!(b"QWEvn_P]".to_vec(), name(b"QWEvn_P]`'|!Euz$lVlW"));
});

// ---- Rust-only section: Phase 6 U3 test, not translated from upstream.
// With a buffer of any length the output is NUL-terminated inside the buffer and is the prefix of the
// full name that fits, and nothing past buflen is written (the slice-based buffer panics instead).
TEST!(Client, phase6_clientForId_truncates_inside_buffer, {
    // one id per write path: Transmission (0.xx and x.y.z), uTorrent, two-major-two-minor (BC, TIX), BitComet/BitLord,
    // Shad0w (decodeShad0wClient), BitSpirit, no-match %XX fallback (out[32] scratch), XanTorrent-style
    // xtorrent_formatter (-XC), BitTorrent DNA (three {} numbers)
    let ids: [&[u8; 20]; 11] = [
        b"-TR2940-k8hj0wgej6ch",
        b"-TR0072-abcdefghijkl",
        b"-UT3430-abcdefghijkl",
        b"-BC0102-abcdefghijkl",
        b"TIX0193-abcdefghijkl",
        b"exbc\x01\x02LORD\0\0\0\0\0\0\0\0\0\0",
        b"S58B-----abcdefghijk",
        b"\x00\x03BS0123456789abcdef",
        b"-I\x05O\x08\x03\x01-abcdefghijkl",
        b"-XC0123-abcdefghijkl",
        b"DNA01234567890123456",
    ];
    for id in ids {
        let mut full = [0u8; 64];
        tr_clientForId(full.as_mut_ptr() as *mut c_char, full.len(), *id);
        let full_len = full.iter().position(|&c| c == 0).unwrap();
        // decodeShad0wClient ends with upstream's `buf[-1] = '\0'`, which drops the last byte written: its
        // untrimmed text is one byte longer (the trailing '.'), and a truncated name loses one more byte
        let (untrimmed_len, trim) = if id == b"S58B-----abcdefghijk" { (full_len + 1, 1) } else { (full_len, 0) };
        for buflen in 1..=full_len + 2 {
            let mut buf = [0xAAu8; 64];
            tr_clientForId(buf.as_mut_ptr() as *mut c_char, buflen, *id);
            let end = buf[..buflen].iter().position(|&c| c == 0).unwrap();
            EXPECT_EQ!(std::cmp::min(untrimmed_len, buflen - 1).saturating_sub(trim), end);
            EXPECT_EQ!(full[..end].to_vec(), buf[..end].to_vec());
            EXPECT_TRUE!(buf[buflen..].iter().all(|&c| c == 0xAA));
        }
    }
});

// BUG-45 regression tests (A12-B10, A12-B11)
TEST!(Client, bug45_longest_prefix_wins, {
    // "-WT-" must match the longer "-WT-" entry (no version), not "-WT" (four digits)
    let mut peer_id = tr_rand_obj::<tr_peer_id_t>();
    peer_id[..8].copy_from_slice(b"-WT-1234");
    let mut buf = [0u8; 128];
    tr_clientForId(buf.as_mut_ptr() as *mut c_char, buf.len(), peer_id);
    // SAFETY: buf is a live, NUL-terminated C buffer that tr_clientForId has just written.
    let uv = unsafe { shim::cstr_to_sv(buf.as_ptr() as *const c_char) };
    EXPECT_EQ!(sv!("BitLet"), uv);
});
TEST!(Client, bug45_blizzard_is_unsigned, {
    // byte 0x80 must read as 128 on every target: "Blizzard Downloader 129 5", not -127
    let mut peer_id = tr_rand_obj::<tr_peer_id_t>();
    peer_id[..5].copy_from_slice(b"BLZ\x80\x05");
    let mut buf = [0u8; 128];
    tr_clientForId(buf.as_mut_ptr() as *mut c_char, buf.len(), peer_id);
    // SAFETY: buf is a live, NUL-terminated C buffer that tr_clientForId has just written.
    let uv = unsafe { shim::cstr_to_sv(buf.as_ptr() as *const c_char) };
    EXPECT_TRUE!(uv.starts_with(b"Blizzard Downloader 129"));
});

// BUG-49 (A12-B1): the slice form can never write past the slice, whatever size the caller has
#[test]
fn client_for_id_buf_stays_inside_the_slice() {
    use crate::clients::tr_clientForId_buf;
    let mut peer_id = [0u8; 20];
    peer_id[..8].copy_from_slice(b"-TR4000-");
    let mut buf = [0xAAu8; 16];
    let (head, guard) = buf.split_at_mut(6);
    tr_clientForId_buf(head, peer_id);
    assert!(guard.iter().all(|&b| b == 0xAA), "wrote past the slice");
    let end = head.iter().position(|&c| c == 0).unwrap();
    assert_eq!(&head[..end], b"Trans");
    let mut full = [0u8; 80];
    tr_clientForId_buf(&mut full, peer_id);
    let end = full.iter().position(|&c| c == 0).unwrap();
    assert_eq!(&full[..end], b"Transmission 4.0.0");
}
