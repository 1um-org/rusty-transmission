use crate::*;
//@ upstream: libtransmission/clients.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-macros.h" // tr_peer_id_t
use crate::tr_macros::*;
//|
//| /**
//|  * @brief parse a peer-id into a human-readable client name and version number
//|  * @ingroup utils
//|  */
//| void tr_clientForId(char* buf, size_t buflen, tr_peer_id_t peer_id);
// [no-equivalent: declaration; definition in source section]

//@ upstream: libtransmission/clients.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| /* thanks amc1! */
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cctype> /* isprint() */
use libc;
use std::ffi::c_char;
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/clients.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-macros.h" // tr_peer_id_t
use crate::tr_macros::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| template<typename T>
//| constexpr std::pair<char*, size_t> buf_append(char* buf, size_t buflen, T const& value)
//| {
fn buf_append<T: std::fmt::Display>(buf: *mut c_char, buflen: usize, value: &T) -> (*mut c_char, usize) {
//|     if (buflen == 0)
//|     {
if buflen == 0 {
//|         return { buf, buflen };
return (buf, buflen);
//|     }
}
//|
//|     auto const [out, len] = fmt::format_to_n(buf, buflen, "{}", value);
// [deviation: clients.001]
// SAFETY: buf is valid for buflen writes, as upstream's caller guarantees
let FormatToNResult { out, size: len } = unsafe { format_to_n(buf, buflen, format_args!("{}", value)) };
//|     auto* const end = buf + std::min(buflen - 1, static_cast<size_t>(out - buf));
// SAFETY: out lies within the buflen bytes at buf, so the offset is non-negative, as upstream
let end: *mut c_char = unsafe { buf.add(std::cmp::min(buflen.wrapping_sub(1), out.offset_from(buf) as usize)) };
//|     *end = '\0';
// SAFETY: end is at most buflen - 1 bytes past buf, inside the caller's buffer, as upstream
unsafe { *end = 0 };
//|     return { end, buflen - (end - buf) };
// SAFETY: end and buf point into the same buffer
let used: usize = unsafe { end.offset_from(buf) } as usize;
return (end, buflen.wrapping_sub(used));
//| }
}
//|
//| template<typename T, typename... ArgTypes>
//| constexpr std::pair<char*, size_t> buf_append(char* buf, size_t buflen, T t, ArgTypes... args)
//| {
macro_rules! buf_append__2 {
//|     std::tie(buf, buflen) = buf_append(buf, buflen, t);
    ($buf:ident, $buflen:ident, $t:expr, $last:expr $(,)?) => {{
        ($buf, $buflen) = buf_append($buf, $buflen, &$t);
//|     return buf_append(buf, buflen, args...);
        buf_append($buf, $buflen, &$last)
    }};
    ($buf:ident, $buflen:ident, $t:expr, $($rest:expr),+ $(,)?) => {{
        ($buf, $buflen) = buf_append($buf, $buflen, &$t);
        buf_append__2!($buf, $buflen, $($rest),+)
    }};
//| }
}
//|
//| constexpr std::string_view base62str(uint8_t chr)
//| {
fn base62str(chr: u8) -> &'static [u8] {
//|     // clang-format off: 90 characters per column
//|     auto constexpr Strings = std::array<std::string_view, 256>{
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "0"sv,  "1"sv,
//|          "2"sv,  "3"sv,  "4"sv,  "5"sv,  "6"sv,  "7"sv,  "8"sv,  "9"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv, "10"sv, "11"sv, "12"sv, "13"sv, "14"sv,
//|         "15"sv, "16"sv, "17"sv, "18"sv, "19"sv, "20"sv, "21"sv, "22"sv, "23"sv, "24"sv,
//|         "25"sv, "26"sv, "27"sv, "28"sv, "29"sv, "30"sv, "31"sv, "32"sv, "33"sv, "34"sv,
//|         "35"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv, "36"sv, "37"sv, "38"sv,
//|         "39"sv, "40"sv, "41"sv, "42"sv, "43"sv, "44"sv, "45"sv, "46"sv, "47"sv, "48"sv,
//|         "49"sv, "50"sv, "51"sv, "52"sv, "53"sv, "54"sv, "55"sv, "56"sv, "57"sv, "58"sv,
//|         "59"sv, "60"sv, "61"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,
//|          "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv,  "x"sv
//|     } ;
const Strings: [&[u8]; 256] = [
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("0"), sv!("1"),
    sv!("2"), sv!("3"), sv!("4"), sv!("5"), sv!("6"), sv!("7"), sv!("8"), sv!("9"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("10"), sv!("11"), sv!("12"), sv!("13"), sv!("14"),
    sv!("15"), sv!("16"), sv!("17"), sv!("18"), sv!("19"), sv!("20"), sv!("21"), sv!("22"), sv!("23"), sv!("24"),
    sv!("25"), sv!("26"), sv!("27"), sv!("28"), sv!("29"), sv!("30"), sv!("31"), sv!("32"), sv!("33"), sv!("34"),
    sv!("35"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("36"), sv!("37"), sv!("38"),
    sv!("39"), sv!("40"), sv!("41"), sv!("42"), sv!("43"), sv!("44"), sv!("45"), sv!("46"), sv!("47"), sv!("48"),
    sv!("49"), sv!("50"), sv!("51"), sv!("52"), sv!("53"), sv!("54"), sv!("55"), sv!("56"), sv!("57"), sv!("58"),
    sv!("59"), sv!("60"), sv!("61"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
    sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"), sv!("x"),
];
//|     // clang-format on
//|
//|     return Strings[chr];
return Strings[chr as usize];
//| }
}
//|
//| int strint(char const* pch, int span, int base = 10)
//| {
fn strint(pch: *const u8, span: i32, base: i32) -> i32 {
//|     auto sv = std::string_view{ pch, static_cast<size_t>(span) };
// SAFETY: pch points at span readable bytes, as the callers pass it
let sv: &[u8] = unsafe { shim::slice_from_raw_parts(pch, span as usize) };
//|     return tr_num_parse<int>(sv, nullptr, base).value_or(0);
return tr_num_parse::<i32>(sv, None, base).unwrap_or(0);
//| }
}
//|
//| constexpr std::string_view utSuffix(uint8_t ch)
//| {
fn utSuffix(ch: u8) -> &'static [u8] {
//|     switch (ch)
//|     {
match ch {
//|     case 'b':
//|     case 'B':
//|         return " (Beta)"sv;
b'b' | b'B' => {
    return sv!(" (Beta)");
}
//|
//|     case 'd':
//|         return " (Debug)"sv;
b'd' => {
    return sv!(" (Debug)");
}
//|
//|     case 'x':
//|     case 'X':
//|     case 'Z':
//|         return " (Dev)"sv;
b'x' | b'X' | b'Z' => {
    return sv!(" (Dev)");
}
//|
//|     default:
//|         return ""sv;
_ => {
    return sv!("");
}
//|     }
}
//| }
}
//|
//| void two_major_two_minor_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn two_major_two_minor_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     std::tie(buf, buflen) = buf_append(buf, buflen, name, ' ', strint(&id[3], 2), '.');
// [deviation: clients.014]
(buf, buflen) = buf_append__2!(buf, buflen, B(name), ' ', strint(id[3..].as_ptr(), 2, 10), '.');
//|     *fmt::format_to_n(buf, buflen - 1, "{:02d}", strint(&id[5], 2)).out = '\0';
// [deviation: clients.002]
// [deviation: clients.014]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("{:02}", strint(id[5..].as_ptr(), 2, 10))) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//| }
}
//|
//| // Shad0w with his experimental BitTorrent implementation and BitTornado
//| // introduced peer ids that begin with a character which is``T`` in the
//| // case of BitTornado followed by up to five ascii characters for version
//| // number, padded with dashes if less than 5, followed by ---. The ascii
//| // characters denoting version are limited to the following characters:
//| // 0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.-
//| // For example: 'S58B-----'... for Shadow's 5.8.11
//| std::optional<int> get_shad0w_int(char ch)
//| {
fn get_shad0w_int(ch: u8) -> Option<i32> {
//|     auto constexpr Str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.-"sv;
const Str: &[u8] = sv!("0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.-");
//|
//|     if (auto const pos = Str.find(ch); pos != std::string_view::npos)
//|     {
{
let pos: usize = shim::sv_find(Str, &ch);
if pos != usize::MAX {
//|         return pos;
return Some(pos as i32);
//|     }
} }
//|
//|     return {};
return None;
//| }
}
//|
//| bool decodeShad0wClient(char* buf, size_t buflen, std::string_view in)
//| {
fn decodeShad0wClient(mut buf: *mut c_char, mut buflen: usize, r#in: &[u8]) -> bool {
//|     auto const* const buf_in = buf;
let buf_in: *const c_char = buf;
//|
//|     auto peer_id = std::string_view{ std::data(in), 9 };
// upstream reads nine bytes here even if `in` is shorter; this panics instead (UB-clients-001)
// [upstream-bug: UB-clients-001]
let mut peer_id: &[u8] = &r#in[..9];
//|
//|     if (std::size(peer_id) != 9 || peer_id[6] != '-' || peer_id[7] != '-' || peer_id[8] != '-')
//|     {
if peer_id.len() != 9 || peer_id[6] != b'-' || peer_id[7] != b'-' || peer_id[8] != b'-' {
//|         return false;
return false;
//|     }
}
//|     while (!std::empty(peer_id) && peer_id.back() == '-')
//|     {
while !peer_id.is_empty() && *peer_id.last().unwrap() == b'-' {
//|         peer_id.remove_suffix(1);
peer_id = &peer_id[..peer_id.len() - 1];
//|     }
}
//|     auto vals = std::vector<int>{};
let mut vals: Vec<i32> = Vec::new();
//|     while (std::size(peer_id) > 1)
//|     {
while peer_id.len() > 1 {
//|         auto const num = get_shad0w_int(peer_id.back());
let num = get_shad0w_int(*peer_id.last().unwrap());
//|         if (!num)
//|         {
if num.is_none() {
//|             return false;
return false;
//|         }
}
//|         vals.push_back(*num);
vals.push(num.unwrap());
//|         peer_id.remove_suffix(1);
peer_id = &peer_id[..peer_id.len() - 1];
//|     }
}
//|
//|     auto name = std::string_view{};
let mut name: &[u8] = &[];
//|     switch (peer_id.front())
//|     {
// front() reads the first byte of the view's data, which is in[0] even when the view is empty (UB-clients-002)
// [upstream-bug: UB-clients-002]
match r#in[0] {
//|     case 'A':
//|         name = "ABC"sv;
b'A' => {
name = sv!("ABC");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     case 'O':
//|         name = "Osprey"sv;
b'O' => {
name = sv!("Osprey");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     case 'Q':
//|         name = "BTQueue"sv;
b'Q' => {
name = sv!("BTQueue");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     case 'R':
//|         name = "Tribler"sv;
b'R' => {
name = sv!("Tribler");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     case 'S':
//|         name = "Shad0w"sv;
b'S' => {
name = sv!("Shad0w");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     case 'T':
//|         name = "BitTornado"sv;
b'T' => {
name = sv!("BitTornado");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     case 'U':
//|         name = "UPnP NAT Bit Torrent"sv;
b'U' => {
name = sv!("UPnP NAT Bit Torrent");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     default:
//|         return false;
_ => {
return false;
}
//|     }
}
//|
//|     std::tie(buf, buflen) = buf_append(buf, buflen, name, ' ');
(buf, buflen) = buf_append__2!(buf, buflen, B(name), ' ');
//|     std::for_each(
//|         std::rbegin(vals),
//|         std::rend(vals),
//|         [&buf, &buflen](int num) { std::tie(buf, buflen) = buf_append(buf, buflen, num, '.'); });
vals.iter().rev().for_each(|&num| {
(buf, buflen) = buf_append__2!(buf, buflen, num, '.');
});
//|     if (buf > buf_in)
//|     {
if (buf as *const c_char) > buf_in {
//|         buf[-1] = '\0'; // remove trailing '.'
// SAFETY: buf is past buf_in, so buf - 1 is inside the caller's buffer, as upstream
unsafe { *buf.sub(1) = 0 };
//|     }
}
//|     return true;
return true;
//| }
}
//|
//| bool decodeBitCometClient(char* buf, size_t buflen, std::string_view peer_id)
//| {
fn decodeBitCometClient(mut buf: *mut c_char, mut buflen: usize, peer_id: &[u8]) -> bool {
//|     // BitComet produces peer ids that consists of four ASCII characters exbc,
//|     // followed by two bytes x and y, followed by random characters. The version
//|     // number is x in decimal before the decimal point and y as two decimal
//|     // digits after the decimal point. BitLord uses the same scheme, but adds
//|     // LORD after the version bytes. An unofficial patch for BitComet once
//|     // replaced exbc with FUTB. The encoding for BitComet Peer IDs changed
//|     // to Azureus-style as of BitComet version 0.59.
//|     auto mod = std::string_view{};
let mut r#mod: &[u8] = &[];
//|     if (auto const lead = std::string_view{ std::data(peer_id), std::min(std::size(peer_id), size_t{ 4 }) }; lead == "exbc")
//|     {
{
let lead: &[u8] = &peer_id[..std::cmp::min(peer_id.len(), 4)];
if lead == b"exbc" {
//|         mod = ""sv;
r#mod = sv!("");
//|     }
//|     else if (lead == "FUTB")
//|     {
} else if lead == b"FUTB" {
//|         mod = "(Solidox Mod) "sv;
r#mod = sv!("(Solidox Mod) ");
//|     }
//|     else if (lead == "xUTB"sv)
//|     {
} else if lead == b"xUTB" {
//|         mod = "(Mod 2) "sv;
r#mod = sv!("(Mod 2) ");
//|     }
//|     else
//|     {
} else {
//|         return false;
return false;
//|     }
} }
//|
//|     bool const is_bitlord = std::string_view(std::data(peer_id) + 6, 4) == "LORD"sv;
// [upstream-bug: UB-clients-003]
let is_bitlord: bool = &peer_id[6..10] == b"LORD";
//|     auto const name = is_bitlord ? "BitLord"sv : "BitComet"sv;
let name: &[u8] = if is_bitlord { sv!("BitLord") } else { sv!("BitComet") };
//|     int const major = uint8_t(peer_id[4]);
let major: i32 = peer_id[4] as i32;
//|     int const minor = uint8_t(peer_id[5]);
let minor: i32 = peer_id[5] as i32;
//|
//|     std::tie(buf, buflen) = buf_append(buf, buflen, name, ' ', mod, major, '.');
(buf, buflen) = buf_append__2!(buf, buflen, B(name), ' ', B(r#mod), major, '.');
//|     *fmt::format_to_n(buf, buflen - 1, "{:02d}", minor).out = '\0';
// [deviation: clients.003]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("{:02}", minor)) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//|     return true;
return true;
//| }
}
//|
//| using format_func = void (*)(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id);
type format_func = Option<fn(*mut c_char, usize, &[u8], [u8; 20])>;
//|
//| constexpr void three_digit_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn three_digit_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', base62str(id[4]), '.', base62str(id[5]));
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(base62str(id[4])), '.', B(base62str(id[5])));
//| }
}
//|
//| constexpr void four_digit_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn four_digit_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', base62str(id[4]), '.', base62str(id[5]), '.', base62str(id[6]));
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(base62str(id[4])), '.', B(base62str(id[5])), '.', B(base62str(id[6])));
//| }
}
//|
//| void no_version_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t /*id*/)
//| {
fn no_version_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], _: [u8; 20]) {
//|     buf_append(buf, buflen, name);
buf_append(buf, buflen, &B(name));
//| }
}
//|
//| // specific clients
//|
//| constexpr void amazon_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn amazon_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', id[3], '.', id[5], '.', id[7]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[5..6]), '.', B(&id[7..8]));
//| }
}
//|
//| constexpr void aria2_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn aria2_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     if (id[4] == '-' && id[6] == '-' && id[8] == '-')
//|     {
if id[4] == b'-' && id[6] == b'-' && id[8] == b'-' {
//|         buf_append(buf, buflen, name, ' ', id[3], '.', id[5], '.', id[7]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[5..6]), '.', B(&id[7..8]));
//|     }
//|     else if (id[4] == '-' && id[7] == '-' && id[9] == '-')
//|     {
} else if id[4] == b'-' && id[7] == b'-' && id[9] == b'-' {
//|         buf_append(buf, buflen, name, ' ', id[3], '.', id[5], id[6], '.', id[8]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[5..6]), B(&id[6..7]), '.', B(&id[8..9]));
//|     }
//|     else
//|     {
} else {
//|         buf_append(buf, buflen, name);
buf_append(buf, buflen, &B(name));
//|     }
}
//| }
}
//|
//| constexpr void bitbuddy_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn bitbuddy_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', id[3], '.', id[4], id[5], id[6]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[4..5]), B(&id[5..6]), B(&id[6..7]));
//| }
}
//|
//| constexpr void bitlord_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn bitlord_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', id[3], '.', id[4], '.', id[5], '-', std::string_view(&id[6], 3));
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[4..5]), '.', B(&id[5..6]), '-', B(&id[6..9]));
//| }
}
//|
//| constexpr void bitrocket_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn bitrocket_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', id[3], '.', id[4], ' ', '(', id[5], id[6], ')');
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[4..5]), ' ', '(', B(&id[5..6]), B(&id[6..7]), ')');
//| }
}
//|
//| void bittorrent_dna_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn bittorrent_dna_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     std::tie(buf, buflen) = buf_append(buf, buflen, name, ' ');
(buf, buflen) = buf_append__2!(buf, buflen, B(name), ' ');
//|     *fmt::format_to_n(buf, buflen - 1, "{:d}.{:d}.{:d}", strint(&id[3], 2), strint(&id[5], 2), strint(&id[7], 2)).out = '\0';
// [deviation: clients.004]
// [deviation: clients.014]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("{}.{}.{}", strint(id[3..].as_ptr(), 2, 10), strint(id[5..].as_ptr(), 2, 10), strint(id[7..].as_ptr(), 2, 10))) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//| }
}
//|
//| void bits_on_wheels_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn bits_on_wheels_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     // Bits on Wheels uses the pattern -BOWxxx-yyyyyyyyyyyy, where y is random
//|     // (uppercase letters) and x depends on the version.
//|     // Version 1.0.6 has xxx = A0C.
//|
//|     if (std::equal(&id[4], &id[7], "A0B"))
//|     {
if &id[4..7] == b"A0B" {
//|         buf_append(buf, buflen, name, " 1.0.5"sv);
buf_append__2!(buf, buflen, B(name), B(sv!(" 1.0.5")));
//|     }
//|     else if (std::equal(&id[4], &id[7], "A0C"))
//|     {
} else if &id[4..7] == b"A0C" {
//|         buf_append(buf, buflen, name, " 1.0.6"sv);
buf_append__2!(buf, buflen, B(name), B(sv!(" 1.0.6")));
//|     }
//|     else
//|     {
} else {
//|         buf_append(buf, buflen, name, ' ', id[4], '.', id[5], '.', id[6]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[4..5]), '.', B(&id[5..6]), '.', B(&id[6..7]));
//|     }
}
//| }
}
//|
//| constexpr void blizzard_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn blizzard_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', int(id[3] + 1), int(id[4]));
// [deviation: clients.011]
// upstream: `char` is signed on x86_64 and unsigned on aarch64; (id[3] as c_char) is the same conversion
buf_append__2!(buf, buflen, B(name), ' ', ((id[3] as c_char) as i32) + 1, (id[4] as c_char) as i32);
//| }
}
//|
//| constexpr void btpd_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn btpd_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', std::string_view(&id[5], 3));
buf_append__2!(buf, buflen, B(name), ' ', B(&id[5..8]));
//| }
}
//|
//| constexpr void burst_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn burst_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', id[5], '.', id[7], '.', id[9]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[5..6]), '.', B(&id[7..8]), '.', B(&id[9..10]));
//| }
}
//|
//| constexpr void ctorrent_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn ctorrent_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', base62str(id[4]), '.', id[5], id[6]);
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(base62str(id[4])), '.', B(&id[5..6]), B(&id[6..7]));
//| }
}
//|
//| constexpr void folx_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn folx_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', 'x');
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', 'x');
//| }
}
//|
//| constexpr void ktorrent_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn ktorrent_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     if (id[5] == 'D')
//|     {
if id[5] == b'D' {
//|         buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', base62str(id[4]), " Dev "sv, base62str(id[6]));
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(base62str(id[4])), B(sv!(" Dev ")), B(base62str(id[6])));
//|     }
//|     else if (id[5] == 'R')
//|     {
} else if id[5] == b'R' {
//|         buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', base62str(id[4]), " RC "sv, base62str(id[6]));
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(base62str(id[4])), B(sv!(" RC ")), B(base62str(id[6])));
//|     }
//|     else
//|     {
} else {
//|         three_digit_formatter(buf, buflen, name, id);
three_digit_formatter(buf, buflen, name, id);
//|     }
}
//| }
}
//|
//| constexpr void mainline_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn mainline_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     // Queen Bee uses Bram`s new style:
//|     // Q1-0-0-- or Q1-10-0- followed by random bytes.
//|
//|     if (id[4] == '-' && id[6] == '-') // Mx-y-z--
//|     {
if id[4] == b'-' && id[6] == b'-' {
//|         buf_append(buf, buflen, name, ' ', id[1], '.', id[3], '.', id[5]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[1..2]), '.', B(&id[3..4]), '.', B(&id[5..6]));
//|     }
//|     else if (id[5] == '-') // Mx-yy-z-
//|     {
} else if id[5] == b'-' {
//|         buf_append(buf, buflen, name, ' ', id[1], '.', id[3], id[4], '.', id[6]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[1..2]), '.', B(&id[3..4]), B(&id[4..5]), '.', B(&id[6..7]));
//|     }
//|     else
//|     {
} else {
//|         buf_append(buf, buflen, name);
buf_append(buf, buflen, &B(name));
//|     }
}
//| }
}
//|
//| constexpr void mediaget_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn mediaget_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', base62str(id[4]));
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(base62str(id[4])));
//| }
}
//|
//| constexpr void mldonkey_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn mldonkey_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     // MLdonkey use the following peer_id scheme: the first characters are
//|     // -ML followed by a dotted version then a - followed by randomness.
//|     // e.g. -ML2.7.2-kgjjfkd
//|     buf_append(buf, buflen, name, ' ', std::string_view(&id[3], 5));
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..8]));
//| }
}
//|
//| constexpr void opera_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn opera_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     // Opera 8 previews and Opera 9.x releases use the following peer_id
//|     // scheme: The first two characters are OP and the next four digits equal
//|     // the build number. All following characters are random lowercase
//|     // hexadecimal digits.
//|     buf_append(buf, buflen, name, ' ', std::string_view(&id[2], 4));
buf_append__2!(buf, buflen, B(name), ' ', B(&id[2..6]));
//| }
}
//|
//| constexpr void picotorrent_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn picotorrent_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', id[4], id[5], '.', base62str(id[6]));
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(&id[4..5]), B(&id[5..6]), '.', B(base62str(id[6])));
//| }
}
//|
//| constexpr void plus_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn plus_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', id[4], '.', id[5], id[6]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[4..5]), '.', B(&id[5..6]), B(&id[6..7]));
//| }
}
//|
//| constexpr void qvod_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn qvod_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', base62str(id[4]), '.', base62str(id[5]), '.', base62str(id[6]), '.', base62str(id[7]));
buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[4])), '.', B(base62str(id[5])), '.', B(base62str(id[6])), '.', B(base62str(id[7])));
//| }
}
//|
//| void transmission_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn transmission_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     std::tie(buf, buflen) = buf_append(buf, buflen, name, ' ');
(buf, buflen) = buf_append__2!(buf, buflen, B(name), ' ');
//|
//|     if (std::equal(&id[3], &id[6], "000")) // very old client style: -TR0006- is 0.6
//|     {
if &id[3..6] == b"000" {
//|         *fmt::format_to_n(buf, buflen - 1, "0.{:c}", id[6]).out = '\0';
// [deviation: clients.005]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("0.{}", B(&id[6..7]))) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//|     }
//|     else if (std::equal(&id[3], &id[5], "00")) // pre-1.0 style: -TR0072- is 0.72
//|     {
} else if &id[3..5] == b"00" {
//|         *fmt::format_to_n(buf, buflen - 1, "0.{:02d}", strint(&id[5], 2)).out = '\0';
// [deviation: clients.006]
// [deviation: clients.014]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("0.{:02}", strint(id[5..].as_ptr(), 2, 10))) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//|     }
//|     else if (id[3] <= '3') // style up through 3.00: -TR111Z- is 1.11+
//|     {
// [deviation: clients.012]
// upstream compares `char` values: signed on x86_64 (0x80.. is <= '3'), unsigned on aarch64
} else if (id[3] as c_char) <= (b'3' as c_char) {
//|         *fmt::format_to_n(buf, buflen - 1, "{:s}.{:02d}{:s}", base62str(id[3]), strint(&id[4], 2), utSuffix(id[6])).out = '\0';
// [deviation: clients.007]
// [deviation: clients.014]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("{}.{:02}{}", B(base62str(id[3])), strint(id[4..].as_ptr(), 2, 10), B(utSuffix(id[6])))) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//|     }
//|     else // -TR400X- is 4.0.0 (Beta)"
//|     {
} else {
//|         buf_append(buf, buflen, base62str(id[3]), '.', base62str(id[4]), '.', base62str(id[5]), utSuffix(id[6]));
buf_append__2!(buf, buflen, B(base62str(id[3])), '.', B(base62str(id[4])), '.', B(base62str(id[5])), B(utSuffix(id[6])));
//|     }
}
//| }
}
//|
//| void utorrent_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn utorrent_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     if (id[7] == '-')
//|     {
if id[7] == b'-' {
//|         buf_append(
//|             buf,
//|             buflen,
//|             name,
//|             ' ',
//|             strint(&id[3], 1, 16),
//|             '.',
//|             strint(&id[4], 1, 16),
//|             '.',
//|             strint(&id[5], 1, 16),
//|             utSuffix(id[6]));
// [deviation: clients.014]
buf_append__2!(buf, buflen, B(name), ' ', strint(id[3..].as_ptr(), 1, 16), '.', strint(id[4..].as_ptr(), 1, 16), '.', strint(id[5..].as_ptr(), 1, 16), B(utSuffix(id[6])));
//|     }
//|     else // uTorrent replaces the trailing dash with an extra digit for longer version numbers
//|     {
} else {
//|         buf_append(
//|             buf,
//|             buflen,
//|             name,
//|             ' ',
//|             strint(&id[3], 1, 16),
//|             '.',
//|             strint(&id[4], 1, 16),
//|             '.',
//|             strint(&id[5], 2, 10),
//|             utSuffix(id[7]));
// [deviation: clients.014]
buf_append__2!(buf, buflen, B(name), ' ', strint(id[3..].as_ptr(), 1, 16), '.', strint(id[4..].as_ptr(), 1, 16), '.', strint(id[5..].as_ptr(), 2, 10), B(utSuffix(id[7])));
//|     }
}
//| }
}
//|
//| constexpr void xbt_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn xbt_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     buf_append(buf, buflen, name, ' ', id[3], '.', id[4], '.', id[5], utSuffix(id[6]));
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[4..5]), '.', B(&id[5..6]), B(utSuffix(id[6])));
//| }
}
//|
//| constexpr void xfplay_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn xfplay_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     if (id[6] == '0')
//|     {
if id[6] == b'0' {
//|         three_digit_formatter(buf, buflen, name, id);
three_digit_formatter(buf, buflen, name, id);
//|     }
//|     else
//|     {
} else {
//|         buf_append(buf, buflen, name, ' ', id[3], '.', id[4], '.', id[5], id[6]);
buf_append__2!(buf, buflen, B(name), ' ', B(&id[3..4]), '.', B(&id[4..5]), '.', B(&id[5..6]), B(&id[6..7]));
//|     }
}
//| }
}
//|
//| void xtorrent_formatter(char* buf, size_t buflen, std::string_view name, tr_peer_id_t id)
//| {
fn xtorrent_formatter(mut buf: *mut c_char, mut buflen: usize, name: &[u8], id: [u8; 20]) {
//|     std::tie(buf, buflen) = buf_append(buf, buflen, name, ' ', base62str(id[3]), '.', base62str(id[4]), " ("sv);
(buf, buflen) = buf_append__2!(buf, buflen, B(name), ' ', B(base62str(id[3])), '.', B(base62str(id[4])), B(sv!(" (")));
//|     *fmt::format_to_n(buf, buflen - 1, "{:d}", strint(&id[5], 2)).out = '\0';
// [deviation: clients.008]
// [deviation: clients.014]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("{}", strint(id[5..].as_ptr(), 2, 10))) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//| }
}
//|
//| struct Client
//| {
//|     std::string_view begins_with;
// [no-equivalent: field; see struct Client below]
//|     std::string_view name;
// [no-equivalent: field; see struct Client below]
//|     format_func formatter;
// [no-equivalent: field; see struct Client below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Client {
    begins_with: &'static [u8],
    name: &'static [u8],
    formatter: format_func,
}
//|
//| auto constexpr Clients = std::array<Client, 131>{ {
//|     { "-AD", "Advanced Download Manager", three_digit_formatter },
//|     { "-AG", "Ares", four_digit_formatter },
//|     { "-AR", "Arctic", four_digit_formatter },
//|     { "-AT", "Artemis", four_digit_formatter },
//|     { "-AV", "Avicora", four_digit_formatter },
//|     { "-AX", "BitPump", two_major_two_minor_formatter },
//|     { "-AZ", "Azureus / Vuze", four_digit_formatter },
//|     { "-A~", "Ares", three_digit_formatter },
//|     { "-BB", "BitBuddy", bitbuddy_formatter },
//|     { "-BC", "BitComet", two_major_two_minor_formatter },
//|     { "-BE", "BitTorrent SDK", four_digit_formatter },
//|     { "-BF", "BitFlu", no_version_formatter },
//|     { "-BG", "BTGetit", four_digit_formatter },
//|     { "-BH", "BitZilla", four_digit_formatter },
//|     { "-BI", "BiglyBT", four_digit_formatter },
//|     { "-BL", "BitLord", bitlord_formatter },
//|     { "-BM", "BitMagnet", four_digit_formatter },
//|     { "-BN", "Baidu Netdisk", no_version_formatter },
//|     { "-BOW", "Bits on Wheels", bits_on_wheels_formatter },
//|     { "-BP", "BitTorrent Pro (Azureus + Spyware)", four_digit_formatter },
//|     { "-BR", "BitRocket", bitrocket_formatter },
//|     { "-BS", "BTSlave", four_digit_formatter },
//|     { "-BT", "BitTorrent", utorrent_formatter },
//|     { "-BW", "BitTorrent Web", utorrent_formatter },
//|     { "-BX", "BittorrentX", four_digit_formatter },
//|     { "-CD", "Enhanced CTorrent", two_major_two_minor_formatter },
//|     { "-CT", "CTorrent", ctorrent_formatter },
//|     { "-DE", "Deluge", four_digit_formatter },
//|     { "-DP", "Propagate Data Client", four_digit_formatter },
//|     { "-EB", "EBit", four_digit_formatter },
//|     { "-ES", "Electric Sheep", three_digit_formatter },
//|     { "-FC", "FileCroc", four_digit_formatter },
//|     { "-FD", "Free Download Manager", three_digit_formatter },
//|     { "-FG", "FlashGet", two_major_two_minor_formatter },
//|     { "-FL", "Folx", folx_formatter },
//|     { "-FT", "FoxTorrent/RedSwoosh", four_digit_formatter },
//|     { "-FW", "FrostWire", three_digit_formatter },
//|     { "-FX", "Freebox", four_digit_formatter },
//|     { "-G3", "G3 Torrent", no_version_formatter },
//|     { "-GR", "GetRight", four_digit_formatter },
//|     { "-GS", "GSTorrent", four_digit_formatter },
//|     { "-HK", "Hekate", four_digit_formatter },
//|     { "-HL", "Halite", three_digit_formatter },
//|     { "-HN", "Hydranode", four_digit_formatter },
//|     { "-KG", "KGet", four_digit_formatter },
//|     { "-KT", "KTorrent", ktorrent_formatter },
//|     { "-LC", "LeechCraft", four_digit_formatter },
//|     { "-LH", "LH-ABC", four_digit_formatter },
//|     { "-LP", "Lphant", two_major_two_minor_formatter },
//|     { "-LT", "libtorrent (Rasterbar)", three_digit_formatter },
//|     { "-LW", "LimeWire", no_version_formatter },
//|     { "-Lr", "LibreTorrent", three_digit_formatter },
//|     { "-MG", "MediaGet", mediaget_formatter },
//|     { "-MK", "Meerkat", four_digit_formatter },
//|     { "-ML", "MLDonkey", mldonkey_formatter },
//|     { "-MO", "MonoTorrent", four_digit_formatter },
//|     { "-MP", "MooPolice", three_digit_formatter },
//|     { "-MR", "Miro", four_digit_formatter },
//|     { "-MT", "Moonlight", four_digit_formatter },
//|     { "-NE", "BT Next Evolution", four_digit_formatter },
//|     { "-NX", "Net Transport", four_digit_formatter },
//|     { "-OS", "OneSwarm", four_digit_formatter },
//|     { "-OT", "OmegaTorrent", four_digit_formatter },
//|     { "-PD", "Pando", four_digit_formatter },
//|     { "-PI", "PicoTorrent", picotorrent_formatter },
//|     { "-QD", "QQDownload", four_digit_formatter },
//|     { "-QT", "QT 4 Torrent example", four_digit_formatter },
//|     { "-RS", "Rufus", four_digit_formatter },
//|     { "-RT", "Retriever", four_digit_formatter },
//|     { "-RZ", "RezTorrent", four_digit_formatter },
//|     { "-SB", "~Swiftbit", four_digit_formatter },
//|     { "-SD", "Thunder", four_digit_formatter },
//|     { "-SM", "SoMud", four_digit_formatter },
//|     { "-SP", "BitSpirit", three_digit_formatter },
//|     { "-SS", "SwarmScope", four_digit_formatter },
//|     { "-ST", "SymTorrent", four_digit_formatter },
//|     { "-SZ", "Shareaza", four_digit_formatter },
//|     { "-S~", "Shareaza", four_digit_formatter },
//|     { "-TB", "Torch Browser", no_version_formatter },
//|     { "-TN", "Torrent .NET", four_digit_formatter },
//|     { "-TR", "Transmission", transmission_formatter },
//|     { "-TS", "Torrentstorm", four_digit_formatter },
//|     { "-TT", "TuoTu", four_digit_formatter },
//|     { "-UE", "\xc2\xb5Torrent Embedded", utorrent_formatter },
//|     { "-UL", "uLeecher!", four_digit_formatter },
//|     { "-UM", "\xc2\xb5Torrent Mac", utorrent_formatter },
//|     { "-UT", "\xc2\xb5Torrent", utorrent_formatter },
//|     { "-UW", "\xc2\xb5Torrent Web", utorrent_formatter },
//|     { "-VG", "Vagaa", four_digit_formatter },
//|     { "-WS", "HTTP Seed", no_version_formatter },
//|     { "-WT", "BitLet", four_digit_formatter },
//|     { "-WT-", "BitLet", no_version_formatter },
//|     { "-WW", "WebTorrent", four_digit_formatter },
//|     { "-WY", "FireTorrent", four_digit_formatter },
//|     { "-XC", "Xtorrent", xtorrent_formatter },
//|     { "-XF", "Xfplay", xfplay_formatter },
//|     { "-XL", "Xunlei", four_digit_formatter },
//|     { "-XS", "XSwifter", four_digit_formatter },
//|     { "-XT", "XanTorrent", four_digit_formatter },
//|     { "-XX", "Xtorrent", xtorrent_formatter },
//|     { "-ZO", "Zona", four_digit_formatter },
//|     { "-ZT", "Zip Torrent", four_digit_formatter },
//|     { "-bk", "BitKitten (libtorrent)", four_digit_formatter },
//|     { "-lt", "libTorrent (Rakshasa)", three_digit_formatter },
//|     { "-pb", "pbTorrent", three_digit_formatter },
//|     { "-qB", "qBittorrent", three_digit_formatter },
//|     { "-st", "SharkTorrent", four_digit_formatter },
//|     { "10-------", "JVtorrent", no_version_formatter },
//|     { "346-", "TorrentTopia", no_version_formatter },
//|     { "A2", "aria2", aria2_formatter },
//|     { "AZ2500BT", "BitTyrant (Azureus Mod)", no_version_formatter },
//|     { "BLZ", "Blizzard Downloader", blizzard_formatter },
//|     { "DNA", "BitTorrent DNA", bittorrent_dna_formatter },
//|     { "FD6", "Free Download Manager 6", no_version_formatter },
//|     { "LIME", "Limewire", no_version_formatter },
//|     { "M", "BitTorrent", mainline_formatter },
//|     { "Mbrst", "burst!", burst_formatter },
//|     { "OP", "Opera", opera_formatter },
//|     { "Pando", "Pando", no_version_formatter },
//|     { "Plus", "Plus!", plus_formatter },
//|     { "Q", "Queen Bee", mainline_formatter },
//|     { "QVOD", "QVOD", qvod_formatter },
//|     { "S3", "Amazon S3", amazon_formatter },
//|     { "TIX", "Tixati", two_major_two_minor_formatter },
//|     { "XBT", "XBT Client", xbt_formatter },
//|     { "a00---0", "Swarmy", no_version_formatter },
//|     { "a02---0", "Swarmy", no_version_formatter },
//|     { "aria2-", "aria2", no_version_formatter },
//|     { "btpd", "BT Protocol Daemon", btpd_formatter },
//|     { "eX", "eXeem", no_version_formatter },
//|     { "martini", "Martini Man", no_version_formatter },
//| } };
const Clients: [Client; 131] = [
    Client { begins_with: b"-AD", name: b"Advanced Download Manager", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-AG", name: b"Ares", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-AR", name: b"Arctic", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-AT", name: b"Artemis", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-AV", name: b"Avicora", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-AX", name: b"BitPump", formatter: Some(two_major_two_minor_formatter) },
    Client { begins_with: b"-AZ", name: b"Azureus / Vuze", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-A~", name: b"Ares", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-BB", name: b"BitBuddy", formatter: Some(bitbuddy_formatter) },
    Client { begins_with: b"-BC", name: b"BitComet", formatter: Some(two_major_two_minor_formatter) },
    Client { begins_with: b"-BE", name: b"BitTorrent SDK", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-BF", name: b"BitFlu", formatter: Some(no_version_formatter) },
    Client { begins_with: b"-BG", name: b"BTGetit", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-BH", name: b"BitZilla", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-BI", name: b"BiglyBT", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-BL", name: b"BitLord", formatter: Some(bitlord_formatter) },
    Client { begins_with: b"-BM", name: b"BitMagnet", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-BN", name: b"Baidu Netdisk", formatter: Some(no_version_formatter) },
    Client { begins_with: b"-BOW", name: b"Bits on Wheels", formatter: Some(bits_on_wheels_formatter) },
    Client { begins_with: b"-BP", name: b"BitTorrent Pro (Azureus + Spyware)", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-BR", name: b"BitRocket", formatter: Some(bitrocket_formatter) },
    Client { begins_with: b"-BS", name: b"BTSlave", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-BT", name: b"BitTorrent", formatter: Some(utorrent_formatter) },
    Client { begins_with: b"-BW", name: b"BitTorrent Web", formatter: Some(utorrent_formatter) },
    Client { begins_with: b"-BX", name: b"BittorrentX", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-CD", name: b"Enhanced CTorrent", formatter: Some(two_major_two_minor_formatter) },
    Client { begins_with: b"-CT", name: b"CTorrent", formatter: Some(ctorrent_formatter) },
    Client { begins_with: b"-DE", name: b"Deluge", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-DP", name: b"Propagate Data Client", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-EB", name: b"EBit", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-ES", name: b"Electric Sheep", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-FC", name: b"FileCroc", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-FD", name: b"Free Download Manager", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-FG", name: b"FlashGet", formatter: Some(two_major_two_minor_formatter) },
    Client { begins_with: b"-FL", name: b"Folx", formatter: Some(folx_formatter) },
    Client { begins_with: b"-FT", name: b"FoxTorrent/RedSwoosh", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-FW", name: b"FrostWire", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-FX", name: b"Freebox", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-G3", name: b"G3 Torrent", formatter: Some(no_version_formatter) },
    Client { begins_with: b"-GR", name: b"GetRight", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-GS", name: b"GSTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-HK", name: b"Hekate", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-HL", name: b"Halite", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-HN", name: b"Hydranode", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-KG", name: b"KGet", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-KT", name: b"KTorrent", formatter: Some(ktorrent_formatter) },
    Client { begins_with: b"-LC", name: b"LeechCraft", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-LH", name: b"LH-ABC", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-LP", name: b"Lphant", formatter: Some(two_major_two_minor_formatter) },
    Client { begins_with: b"-LT", name: b"libtorrent (Rasterbar)", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-LW", name: b"LimeWire", formatter: Some(no_version_formatter) },
    Client { begins_with: b"-Lr", name: b"LibreTorrent", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-MG", name: b"MediaGet", formatter: Some(mediaget_formatter) },
    Client { begins_with: b"-MK", name: b"Meerkat", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-ML", name: b"MLDonkey", formatter: Some(mldonkey_formatter) },
    Client { begins_with: b"-MO", name: b"MonoTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-MP", name: b"MooPolice", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-MR", name: b"Miro", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-MT", name: b"Moonlight", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-NE", name: b"BT Next Evolution", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-NX", name: b"Net Transport", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-OS", name: b"OneSwarm", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-OT", name: b"OmegaTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-PD", name: b"Pando", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-PI", name: b"PicoTorrent", formatter: Some(picotorrent_formatter) },
    Client { begins_with: b"-QD", name: b"QQDownload", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-QT", name: b"QT 4 Torrent example", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-RS", name: b"Rufus", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-RT", name: b"Retriever", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-RZ", name: b"RezTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-SB", name: b"~Swiftbit", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-SD", name: b"Thunder", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-SM", name: b"SoMud", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-SP", name: b"BitSpirit", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-SS", name: b"SwarmScope", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-ST", name: b"SymTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-SZ", name: b"Shareaza", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-S~", name: b"Shareaza", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-TB", name: b"Torch Browser", formatter: Some(no_version_formatter) },
    Client { begins_with: b"-TN", name: b"Torrent .NET", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-TR", name: b"Transmission", formatter: Some(transmission_formatter) },
    Client { begins_with: b"-TS", name: b"Torrentstorm", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-TT", name: b"TuoTu", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-UE", name: b"\xc2\xb5Torrent Embedded", formatter: Some(utorrent_formatter) },
    Client { begins_with: b"-UL", name: b"uLeecher!", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-UM", name: b"\xc2\xb5Torrent Mac", formatter: Some(utorrent_formatter) },
    Client { begins_with: b"-UT", name: b"\xc2\xb5Torrent", formatter: Some(utorrent_formatter) },
    Client { begins_with: b"-UW", name: b"\xc2\xb5Torrent Web", formatter: Some(utorrent_formatter) },
    Client { begins_with: b"-VG", name: b"Vagaa", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-WS", name: b"HTTP Seed", formatter: Some(no_version_formatter) },
    Client { begins_with: b"-WT", name: b"BitLet", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-WT-", name: b"BitLet", formatter: Some(no_version_formatter) },
    Client { begins_with: b"-WW", name: b"WebTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-WY", name: b"FireTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-XC", name: b"Xtorrent", formatter: Some(xtorrent_formatter) },
    Client { begins_with: b"-XF", name: b"Xfplay", formatter: Some(xfplay_formatter) },
    Client { begins_with: b"-XL", name: b"Xunlei", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-XS", name: b"XSwifter", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-XT", name: b"XanTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-XX", name: b"Xtorrent", formatter: Some(xtorrent_formatter) },
    Client { begins_with: b"-ZO", name: b"Zona", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-ZT", name: b"Zip Torrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-bk", name: b"BitKitten (libtorrent)", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"-lt", name: b"libTorrent (Rakshasa)", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-pb", name: b"pbTorrent", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-qB", name: b"qBittorrent", formatter: Some(three_digit_formatter) },
    Client { begins_with: b"-st", name: b"SharkTorrent", formatter: Some(four_digit_formatter) },
    Client { begins_with: b"10-------", name: b"JVtorrent", formatter: Some(no_version_formatter) },
    Client { begins_with: b"346-", name: b"TorrentTopia", formatter: Some(no_version_formatter) },
    Client { begins_with: b"A2", name: b"aria2", formatter: Some(aria2_formatter) },
    Client { begins_with: b"AZ2500BT", name: b"BitTyrant (Azureus Mod)", formatter: Some(no_version_formatter) },
    Client { begins_with: b"BLZ", name: b"Blizzard Downloader", formatter: Some(blizzard_formatter) },
    Client { begins_with: b"DNA", name: b"BitTorrent DNA", formatter: Some(bittorrent_dna_formatter) },
    Client { begins_with: b"FD6", name: b"Free Download Manager 6", formatter: Some(no_version_formatter) },
    Client { begins_with: b"LIME", name: b"Limewire", formatter: Some(no_version_formatter) },
    Client { begins_with: b"M", name: b"BitTorrent", formatter: Some(mainline_formatter) },
    Client { begins_with: b"Mbrst", name: b"burst!", formatter: Some(burst_formatter) },
    Client { begins_with: b"OP", name: b"Opera", formatter: Some(opera_formatter) },
    Client { begins_with: b"Pando", name: b"Pando", formatter: Some(no_version_formatter) },
    Client { begins_with: b"Plus", name: b"Plus!", formatter: Some(plus_formatter) },
    Client { begins_with: b"Q", name: b"Queen Bee", formatter: Some(mainline_formatter) },
    Client { begins_with: b"QVOD", name: b"QVOD", formatter: Some(qvod_formatter) },
    Client { begins_with: b"S3", name: b"Amazon S3", formatter: Some(amazon_formatter) },
    Client { begins_with: b"TIX", name: b"Tixati", formatter: Some(two_major_two_minor_formatter) },
    Client { begins_with: b"XBT", name: b"XBT Client", formatter: Some(xbt_formatter) },
    Client { begins_with: b"a00---0", name: b"Swarmy", formatter: Some(no_version_formatter) },
    Client { begins_with: b"a02---0", name: b"Swarmy", formatter: Some(no_version_formatter) },
    Client { begins_with: b"aria2-", name: b"aria2", formatter: Some(no_version_formatter) },
    Client { begins_with: b"btpd", name: b"BT Protocol Daemon", formatter: Some(btpd_formatter) },
    Client { begins_with: b"eX", name: b"eXeem", formatter: Some(no_version_formatter) },
    Client { begins_with: b"martini", name: b"Martini Man", formatter: Some(no_version_formatter) },
];
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_clientForId(char* buf, size_t buflen, tr_peer_id_t peer_id)
//| {
pub fn tr_clientForId(buf: *mut c_char, buflen: usize, peer_id: [u8; 20]) {
// [upstream-bug: UB-clients-004]
assert!(buflen > 0);
//|     *buf = '\0';
// SAFETY: buf is the caller's buffer, which holds at least one byte (asserted above), as upstream
unsafe { *buf = 0 };
//|
//|     auto const key = std::string_view{ std::data(peer_id), std::size(peer_id) };
let key: &[u8] = &peer_id;
//|
//|     if (decodeShad0wClient(buf, buflen, key) || decodeBitCometClient(buf, buflen, key))
//|     {
if decodeShad0wClient(buf, buflen, key) || decodeBitCometClient(buf, buflen, key) {
//|         return;
return;
//|     }
}
//|
//|     if (peer_id[0] == '\0' && peer_id[2] == 'B' && peer_id[3] == 'S')
//|     {
if peer_id[0] == 0 && peer_id[2] == b'B' && peer_id[3] == b'S' {
//|         *fmt::format_to_n(buf, buflen - 1, "BitSpirit {:d}", peer_id[1] == '\0' ? 1 : int(peer_id[1])).out = '\0';
// [deviation: clients.009]
// [deviation: clients.013]
// SAFETY: buf holds buflen bytes, and at most buflen - 1 of them are written, as upstream
let r = unsafe { format_to_n(buf, buflen.wrapping_sub(1), format_args!("BitSpirit {}", if peer_id[1] == 0 { 1 } else { (peer_id[1] as c_char) as i32 })) };
// SAFETY: r.out is one past the last byte written, inside buf, as upstream
unsafe { *r.out = 0 };
//|         return;
return;
//|     }
}
//|
//|     struct Compare
//|     {
//|         bool operator()(std::string_view const& key, Client const& client) const
//|         {
impl Compare {
pub fn operator_call(&self, key: &[u8], client: &Client) -> bool {
//|             return key.substr(0, std::min(std::size(key), std::size(client.begins_with))) < client.begins_with;
return &key[..std::cmp::min(key.len(), client.begins_with.len())] < client.begins_with;
//|         }
} }
//|         bool operator()(Client const& client, std::string_view const& key) const
//|         {
impl Compare {
pub fn operator_call__2(&self, client: &Client, key: &[u8]) -> bool {
//|             return client.begins_with < key.substr(0, std::min(std::size(key), std::size(client.begins_with)));
return client.begins_with < &key[..std::cmp::min(key.len(), client.begins_with.len())];
//|         }
} }
//|     };
#[derive(Clone, Copy, Debug)]
struct Compare;
impl Compare {
    pub fn new() -> Self {
        Self
    }
}
impl Default for Compare {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     if (auto const [eq_begin, eq_end] = std::equal_range(std::begin(Clients), std::end(Clients), key, Compare{});
//|         eq_begin != std::end(Clients) && eq_begin != eq_end)
//|     {
{
let comp = Compare::new();
// [deviation: clients.015]
let (eq_begin, eq_end): (usize, usize) = shim::equal_range(&Clients, key, |e, k| comp.operator_call__2(e, k), |k, e| comp.operator_call(k, e));
if eq_begin != Clients.len() && eq_begin != eq_end {
//|         eq_begin->formatter(buf, buflen, eq_begin->name, peer_id);
(Clients[eq_begin].formatter.unwrap())(buf, buflen, Clients[eq_begin].name, peer_id);
//|         return;
return;
//|     }
} }
//|
//|     // no match
//|     if (*buf == '\0')
//|     {
// SAFETY: buf is the caller's buffer, which holds at least one byte, as upstream
if unsafe { *buf } == 0 {
//|         auto out = std::array<char, 32>{};
let mut out: [u8; 32] = [0; 32];
//|         char* walk = std::data(out);
let mut walk: *mut u8 = out.as_mut_ptr();
//|         char const* const begin = walk;
let begin: *const u8 = walk;
//|         char const* const end = begin + std::size(out);
// SAFETY: one past the end of out, as upstream
let end: *const u8 = unsafe { begin.add(out.len()) };
//|
//|         for (size_t i = 0; i < 8; ++i)
//|         {
{
let mut i: usize = 0;
while i < 8 {
//|             char const c = peer_id[i];
let c: u8 = peer_id[i];
//|
//|             if (isprint((unsigned char)c) != 0)
//|             {
// SAFETY: isprint accepts any unsigned char value, as upstream
if unsafe { libc::isprint(c as i32) } != 0 {
//|                 *walk++ = c;
// SAFETY: walk stays inside out, which has room for the output of the loop, as upstream
unsafe { *walk = c; walk = walk.add(1); }
//|             }
//|             else
//|             {
} else {
//|                 walk = fmt::format_to_n(walk, end - walk - 1, "%{:02X}", static_cast<unsigned char>(c)).out;
// [deviation: clients.010]
// SAFETY: walk and end point into out, so their difference is a valid offset, as upstream
let room: isize = unsafe { end.offset_from(walk as *const u8) } - 1;
// SAFETY: room bytes after walk fit in out, as upstream
let r = unsafe { format_to_n(walk, room as usize, format_args!("%{:02X}", c)) };
walk = r.out;
//|             }
}
//|         }
i = i.wrapping_add(1);
} }
//|
//|         buf_append(buf, buflen, std::string_view(begin, walk - begin));
// SAFETY: begin..walk is the part of out written above, as upstream
let written: &[u8] = unsafe { shim::slice_from_raw_parts(begin, (walk as *const u8).offset_from(begin) as usize) };
buf_append(buf, buflen, &B(written));
//|     }
}
//| }
}
