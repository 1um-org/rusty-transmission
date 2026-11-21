use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/magnet-metainfo.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/announce-list.h"
use crate::announce_list::*;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/tr-macros.h" // TR_CONSTEXPR20, tr_sha1_digest_t
use crate::tr_macros::*;
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//|
//| class tr_magnet_metainfo
//| {
//|     friend struct MetainfoHandler;
// [no-equivalent: friend]
//|
//| public:
// [no-equivalent: access specifier]
//|     bool parseMagnet(std::string_view magnet_link, tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::string magnet() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto const& info_hash() const noexcept
//|     {
impl tr_magnet_metainfo {
    pub fn info_hash(&self) -> &tr_sha1_digest_t {
//|         return info_hash_;
        return &self.info_hash_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& name() const noexcept
//|     {
impl tr_magnet_metainfo {
    pub fn name(&self) -> &Vec<u8> {
//|         return name_;
        return &self.name_;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto webseed_count() const noexcept
//|     {
impl tr_magnet_metainfo {
    pub fn webseed_count(&self) -> usize {
//|         return std::size(webseed_urls_);
        return self.webseed_urls_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto const& webseed(size_t i) const
//|     {
impl tr_magnet_metainfo {
    pub fn webseed(&self, i: usize) -> &Vec<u8> {
//|         return webseed_urls_.at(i);
        return &self.webseed_urls_[i];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto& announce_list() noexcept
//|     {
impl tr_magnet_metainfo {
    pub fn announce_list(&mut self) -> &mut tr_announce_list {
//|         return announce_list_;
        return &mut self.announce_list_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& announce_list() const noexcept
//|     {
impl tr_magnet_metainfo {
    pub fn announce_list__2(&self) -> &tr_announce_list {
//|         return announce_list_;
        return &self.announce_list_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& info_hash_string() const noexcept
//|     {
impl tr_magnet_metainfo {
    pub fn info_hash_string(&self) -> &tr_sha1_string {
//|         return info_hash_str_;
        return &self.info_hash_str_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& info_hash2_string() const noexcept
//|     {
impl tr_magnet_metainfo {
    pub fn info_hash2_string(&self) -> &tr_sha256_string {
//|         return info_hash2_str_;
        return &self.info_hash2_str_;
//|     }
    }
}
//|
//|     void set_name(std::string_view name);
// [no-equivalent: declaration; definition in source section]
//|
//|     void add_webseed(std::string_view webseed);
// [no-equivalent: declaration; definition in source section]
//|
//| protected:
// [no-equivalent: access specifier]
//|     tr_announce_list announce_list_;
// [no-equivalent: field; see struct tr_magnet_metainfo below]
//|     std::vector<std::string> webseed_urls_;
// [no-equivalent: field; see struct tr_magnet_metainfo below]
//|     tr_sha1_digest_t info_hash_ = {};
// [no-equivalent: field; see struct tr_magnet_metainfo below]
//|     tr_sha256_digest_t info_hash2_ = {};
// [no-equivalent: field; see struct tr_magnet_metainfo below]
//|     tr_sha1_string info_hash_str_;
// [no-equivalent: field; see struct tr_magnet_metainfo below]
//|     tr_sha256_string info_hash2_str_;
// [no-equivalent: field; see struct tr_magnet_metainfo below]
//|     std::string name_;
// [no-equivalent: field; see struct tr_magnet_metainfo below]
//| };
#[derive(Clone, Debug)]
pub struct tr_magnet_metainfo {
    pub(crate) announce_list_: tr_announce_list,
    pub(crate) webseed_urls_: Vec<Vec<u8>>,
    pub(crate) info_hash_: tr_sha1_digest_t,
    pub(crate) info_hash2_: tr_sha256_digest_t,
    pub(crate) info_hash_str_: tr_sha1_string,
    pub(crate) info_hash2_str_: tr_sha256_string,
    pub(crate) name_: Vec<u8>,
}
impl tr_magnet_metainfo {
    pub fn new() -> Self {
        Self { announce_list_: Default::default(), webseed_urls_: Vec::new(), info_hash_: [0; 20], info_hash2_: [0; 32], info_hash_str_: Default::default(), info_hash2_str_: Default::default(), name_: Vec::new() }
    }
}
impl Default for tr_magnet_metainfo {
    fn default() -> Self { Self::new() }
}

//@ upstream: libtransmission/magnet-metainfo.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <iterator> // back_inserter
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/crypto-utils.h"
// [no-equivalent: already imported]
//| #include "libtransmission/error-types.h"
use crate::error_types::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/magnet-metainfo.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-macros.h" // for tr_sha1_digest_t
// [no-equivalent: already imported]
//| #include "libtransmission/tr-strbuf.h" // for tr_urlbuf
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| auto constexpr Base32HashStrLen = size_t{ 32 };
const Base32HashStrLen: usize = 32;
//|
//| /* this base32 code converted from code by Robert Kaye and Gordon Mohr
//|  * and is public domain. see http://bitzi.com/publicdomain for more info */
//| namespace bitzi
//| {
mod bitzi {
use std::ffi::{c_char, c_void};
//|
//| auto constexpr Base32Lookup = std::array<int, 80>{
//|     0xFF, 0xFF, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, /* '0', '1', '2', '3', '4', '5', '6', '7' */
//|     0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, /* '8', '9', ':', ';', '<', '=', '>', '?' */
//|     0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, /* '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G' */
//|     0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, /* 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O' */
//|     0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, /* 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W' */
//|     0x17, 0x18, 0x19, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, /* 'X', 'Y', 'Z', '[', '\', ']', '^', '_' */
//|     0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, /* '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g' */
//|     0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, /* 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o' */
//|     0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, /* 'p', 'q', 'r', 's', 't', 'u', 'v', 'w' */
//|     0x17, 0x18, 0x19, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF /* 'x', 'y', 'z', '{', '|', '}', '~', 'DEL' */
//| };
pub const Base32Lookup: [i32; 80] = [
    0xFF, 0xFF, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06,
    0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
    0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16,
    0x17, 0x18, 0x19, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06,
    0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
    0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16,
    0x17, 0x18, 0x19, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
];
//|
//| void base32_to_sha1(uint8_t* out, char const* in, size_t const inlen)
//| {
pub fn base32_to_sha1(out: &mut [u8; 20], r#in: &[u8], inlen: usize) {
//|     size_t const outlen = 20;
    let outlen: usize = 20;
//|
//|     memset(out, 0, 20);
    out.fill(0);
//|
//|     size_t index = 0;
    let mut index: usize = 0;
//|     size_t offset = 0;
    let mut offset: usize = 0;
//|     for (size_t i = 0; i < inlen; ++i)
//|     {
    { let mut i: usize = 0; 'lp: while i < inlen { 'cont: {
//|         int const lookup = in[i] - '0';
        let lookup: i32 = ((r#in[i] as c_char) as i32) - (b'0' as i32); // `in` is `char const*`: sign-extends on x86_64, zero-extends on aarch64, as upstream
//|
//|         /* Skip chars outside the lookup table */
//|         if (lookup < 0)
//|         {
        if lookup < 0 {
//|             continue;
            break 'cont;
//|         }
        }
//|
//|         /* If this digit is not in the table, ignore it */
//|         int const digit = Base32Lookup[lookup];
        // [upstream-bug: UB-magnet_metainfo-001]
        // [deviation: magnet_metainfo.005] out-of-table lookup (byte >= 0x80 on unsigned char) is skipped, not indexed
        let digit: i32 = match Base32Lookup.get(lookup as usize) { Some(&d) => d, None => 0xFF };
//|
//|         if (digit == 0xFF)
//|         {
        if digit == 0xFF {
//|             continue;
            break 'cont;
//|         }
        }
//|
//|         if (index <= 3)
//|         {
        if index <= 3 {
//|             index = (index + 5) % 8;
            index = (index.wrapping_add(5)) % 8;
//|
//|             if (index == 0)
//|             {
            if index == 0 {
//|                 out[offset] |= digit;
                out[offset] = ((out[offset] as i32) | digit) as u8;
//|                 offset++;
                offset = offset.wrapping_add(1);
//|
//|                 if (offset >= outlen)
//|                 {
                if offset >= outlen {
//|                     break;
                    break 'lp;
//|                 }
                }
//|             }
            }
//|             else
//|             {
            else {
//|                 out[offset] |= digit << (8 - index);
                out[offset] = ((out[offset] as i32) | (digit << (8usize.wrapping_sub(index)))) as u8;
//|             }
            }
//|         }
        }
//|         else
//|         {
        else {
//|             index = (index + 5) % 8;
            index = (index.wrapping_add(5)) % 8;
//|             out[offset] |= digit >> index;
            out[offset] = ((out[offset] as i32) | (digit >> index)) as u8;
//|             offset++;
            offset = offset.wrapping_add(1);
//|
//|             if (offset >= outlen)
//|             {
            if offset >= outlen {
//|                 break;
                break 'lp;
//|             }
            }
//|
//|             out[offset] |= digit << (8 - index);
            out[offset] = ((out[offset] as i32) | (digit << (8usize.wrapping_sub(index)))) as u8;
//|         }
        }
//|     }
    } i = i.wrapping_add(1); } }
//| }
}
//|
//| } // namespace bitzi
}
//|
//| std::optional<tr_sha1_digest_t> parseBase32Hash(std::string_view sv)
//| {
fn parseBase32Hash(sv: &[u8]) -> Option<tr_sha1_digest_t> {
//|     if (std::size(sv) != Base32HashStrLen)
//|     {
    if sv.len() != Base32HashStrLen {
//|         return {};
        return None;
//|     }
    }
//|
//|     if (!std::all_of(
//|             std::begin(sv),
//|             std::end(sv),
//|             [](unsigned char ch)
//|             { return '0' <= ch && ch < '0' + std::size(bitzi::Base32Lookup) && bitzi::Base32Lookup[ch - '0'] != 0xFF; }))
//|     {
    if !sv.iter().all(|&ch: &u8| { return (b'0' as i32) <= (ch as i32) && (ch as usize) < (b'0' as usize).wrapping_add(bitzi::Base32Lookup.len()) && bitzi::Base32Lookup[((ch as i32) - (b'0' as i32)) as usize] != 0xFF; }) {
//|         return {};
        return None;
//|     }
    }
//|
//|     auto digest = tr_sha1_digest_t{};
    let mut digest: tr_sha1_digest_t = [0; 20];
//|     bitzi::base32_to_sha1(reinterpret_cast<uint8_t*>(std::data(digest)), std::data(sv), std::size(sv));
    bitzi::base32_to_sha1(&mut digest, sv, sv.len());
//|     return digest;
    return Some(digest);
//| }
}
//|
//| std::optional<tr_sha1_digest_t> parseHash(std::string_view sv)
//| {
fn parseHash(sv: &[u8]) -> Option<tr_sha1_digest_t> {
//|     // https://www.bittorrent.org/beps/bep_0009.html
//|     // Is the info-hash hex encoded, for a total of 40 characters.
//|     // For compatibility with existing links in the wild, clients
//|     // should also support the 32 character base32 encoded info-hash.
//|
//|     if (auto const hash = tr_sha1_from_string(sv); hash)
//|     {
    // hex first, then base32 (upstream: two `if (hash) return hash;` blocks)
    return tr_sha1_from_string(sv).or_else(|| parseBase32Hash(sv));
//|         return hash;
//|     }
//|     if (auto const hash = parseBase32Hash(sv); hash)
//|     {
//|         return hash;
//|     }
//|
//|     return {};
//| }
}
//|
//| std::optional<tr_sha256_digest_t> parseHash2(std::string_view sv)
//| {
fn parseHash2(sv: &[u8]) -> Option<tr_sha256_digest_t> {
//|     // https://www.bittorrent.org/beps/bep_0009.html
//|     // Is the info-hash v2 hex encoded and tag removed, for a total of 64 characters.
//|
//|     if (auto const hash = tr_sha256_from_string(sv); hash)
//|     {
    { let hash = tr_sha256_from_string(sv); if hash.is_some() {
//|         return hash;
        return hash;
//|     }
    } }
//|
//|     return {};
    return None;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| std::string tr_magnet_metainfo::magnet() const
//| {
impl tr_magnet_metainfo {
    pub fn magnet(&self) -> Vec<u8> {
//|     auto buf = tr_urlbuf{ "magnet:?xt=urn:btih:"sv, info_hash_string() };
        let mut buf = tr_urlbuf::new__2((sv!("magnet:?xt=urn:btih:"), self.info_hash_string()));
//|
//|     if (!std::empty(name_))
//|     {
        if !self.name_.is_empty() {
//|         buf += "&dn="sv;
            buf.operator_add_assign(&sv!("&dn="));
//|         tr_urlPercentEncode(std::back_inserter(buf), name_);
            // SAFETY: the back-insert iterator only appends to buf, which this call holds exclusively.
            unsafe { tr_urlPercentEncode(shim::back_inserter(&mut buf), &self.name_, true) };
//|     }
        }
//|
//|     for (auto const& tracker : this->announce_list())
//|     {
        for tracker in self.announce_list__2().iter() {
//|         buf += "&tr="sv;
            buf.operator_add_assign(&sv!("&tr="));
//|         tr_urlPercentEncode(std::back_inserter(buf), tracker.announce.sv());
            // SAFETY: the back-insert iterator only appends to buf, which this call holds exclusively.
            unsafe { tr_urlPercentEncode(shim::back_inserter(&mut buf), tracker.announce.sv(), true) };
//|     }
        }
//|
//|     for (auto const& webseed : webseed_urls_)
//|     {
        for webseed in self.webseed_urls_.iter() {
//|         buf += "&ws="sv;
            buf.operator_add_assign(&sv!("&ws="));
//|         tr_urlPercentEncode(std::back_inserter(buf), webseed);
            // SAFETY: the back-insert iterator only appends to buf, which this call holds exclusively.
            unsafe { tr_urlPercentEncode(shim::back_inserter(&mut buf), webseed, true) };
//|     }
        }
//|
//|     return std::string{ buf.sv() };
        return buf.sv().to_vec();
//| }
    }
}
//|
//| void tr_magnet_metainfo::set_name(std::string_view name)
//| {
impl tr_magnet_metainfo {
    pub fn set_name(&mut self, name: &[u8]) {
//|     name_ = tr_strv_convert_utf8(name);
        self.name_ = tr_strv_convert_utf8(name);
//| }
    }
}
//|
//| void tr_magnet_metainfo::add_webseed(std::string_view webseed)
//| {
impl tr_magnet_metainfo {
    pub fn add_webseed(&mut self, webseed: &[u8]) {
//|     if (!tr_urlIsValid(webseed))
//|     {
        if !tr_urlIsValid(webseed) {
//|         return;
            return;
//|     }
        }
//|
//|     auto& urls = webseed_urls_;
        let urls = &mut self.webseed_urls_;
//|
//|     if (auto const it = std::find(std::begin(urls), std::end(urls), webseed); it != std::end(urls))
//|     {
        { let it = urls.iter().position(|e| *e == webseed).unwrap_or(urls.len()); if it != urls.len() {
//|         return;
            return;
//|     }
        } }
//|
//|     urls.emplace_back(webseed);
        urls.push(webseed.to_vec());
//| }
    }
}
//|
//| bool tr_magnet_metainfo::parseMagnet(std::string_view magnet_link, tr_error* error)
//| {
impl tr_magnet_metainfo {
    pub fn parseMagnet(&mut self, mut magnet_link: &[u8], mut error: Option<&mut tr_error>) -> bool {
//|     magnet_link = tr_strv_strip(magnet_link);
        magnet_link = tr_strv_strip(magnet_link);
//|     if (auto const hash = parseHash(magnet_link); hash)
//|     {
        { let hash = parseHash(magnet_link); if hash.is_some() {
//|         return parseMagnet(fmt::format("magnet:?xt=urn:btih:{:s}", tr_sha1_to_string(*hash)));
            // [deviation: magnet_metainfo.001]
            return self.parseMagnet(&bformat!("magnet:?xt=urn:btih:{}", B(tr_sha1_to_string(hash.as_ref().unwrap()).sv())), None);
//|     }
        } }
//|
//|     auto const parsed = tr_urlParse(magnet_link);
        let parsed = tr_urlParse(magnet_link);
//|     if (!parsed || parsed->scheme != "magnet"sv)
//|     {
        // SAFETY: scheme points into magnet_link, which outlives this call, as upstream assumes.
        if parsed.is_none() || unsafe { &*parsed.as_ref().unwrap().scheme } != sv!("magnet") {
//|         if (error != nullptr)
//|         {
            if let Some(error) = error.as_deref_mut() {
//|             error->set(TR_ERROR_EINVAL, "Error parsing URL"sv);
                error.set__2(TR_ERROR_EINVAL, sv!("Error parsing URL"));
//|         }
            }
//|
//|         return false;
            return false;
//|     }
        }
//|
//|     bool got_hash = false;
        let mut got_hash: bool = false;
//|     for (auto const& [key, value] : parsed->query_entries())
//|     {
        for (key, value) in parsed.as_ref().unwrap().query_entries() {
//|         if (key == "dn"sv)
//|         {
            if key == sv!("dn") {
//|             this->set_name(tr_urlPercentDecode(value));
                self.set_name(&tr_urlPercentDecode(value));
//|         }
//|         else if (key == "tr"sv || tr_strv_starts_with(key, "tr."sv))
//|         {
            } else if key == sv!("tr") || tr_strv_starts_with__2(key, sv!("tr.")) {
//|             // "tr." explanation @ https://trac.transmissionbt.com/ticket/3341
//|             this->announce_list_.add(tr_urlPercentDecode(value));
                self.announce_list_.add(&tr_urlPercentDecode(value));
//|         }
//|         else if (key == "ws"sv)
//|         {
            } else if key == sv!("ws") {
//|             auto const url = tr_urlPercentDecode(value);
                let url = tr_urlPercentDecode(value);
//|             auto const url_sv = tr_strv_strip(url);
                let url_sv = tr_strv_strip(&url);
//|             if (tr_urlIsValid(url_sv))
//|             {
                if tr_urlIsValid(url_sv) {
//|                 this->webseed_urls_.emplace_back(url_sv);
                    self.webseed_urls_.push(url_sv.to_vec());
//|             }
                }
//|         }
//|         else if (static auto constexpr ValPrefix = "urn:btih:"sv; key == "xt"sv && tr_strv_starts_with(value, ValPrefix))
//|         {
            } else {
                const ValPrefix: &[u8] = sv!("urn:btih:");
                if key == sv!("xt") && tr_strv_starts_with__2(value, ValPrefix) {
//|             // v1 info-hash
//|             if (auto const hash = parseHash(value.substr(std::size(ValPrefix))); hash)
//|             {
                    { let hash = parseHash(&value[ValPrefix.len()..]); if hash.is_some() {
//|                 this->info_hash_ = *hash;
                        self.info_hash_ = hash.unwrap();
//|                 got_hash = true;
                        got_hash = true;
//|             }
                    } }
//|         }
//|         else if (static auto constexpr ValPrefix2 = "urn:btmh:1220"sv; key == "xt"sv && tr_strv_starts_with(value, ValPrefix2))
//|         {
                } else {
                    const ValPrefix2: &[u8] = sv!("urn:btmh:1220");
                    if key == sv!("xt") && tr_strv_starts_with__2(value, ValPrefix2) {
//|             // v2 info-hash
//|             // The 1220 tag identifies the hash as sha256, removing tag before sending to parseHash2
//|             if (auto const hash = parseHash2(value.substr(std::size(ValPrefix2))); hash)
//|             {
                        { let hash = parseHash2(&value[ValPrefix2.len()..]); if hash.is_some() {
//|                 this->info_hash2_ = *hash;
                            // [upstream-bug: UB-magnet_metainfo-002]
                            self.info_hash2_ = hash.unwrap();
                            self.info_hash2_str_ = tr_sha256_to_string(&self.info_hash2_); // [deviation: magnet_metainfo.004]
//|             }
                        } }
//|         }
                    }
                }
            }
//|     }
        }
//|
//|     info_hash_str_ = tr_sha1_to_string(this->info_hash());
        self.info_hash_str_ = tr_sha1_to_string(self.info_hash());
//|
//|     if (std::empty(name()))
//|     {
        if self.name().is_empty() {
//|         this->set_name(info_hash_str_);
            // [deviation: magnet_metainfo.002]
            { let info_hash_str = self.info_hash_str_.clone(); self.set_name(info_hash_str.sv()); }
//|     }
        }
//|
//|     return got_hash;
        return got_hash;
//| }
    }
}

// U4c: regression test for the U4b fix of `bitzi::base32_to_sha1` (docs/phase5/U4b-x86.md). Not translated.
#[cfg(test)]
mod u4c_signedness_tests {
    use super::*;
    use std::ffi::c_char;

    fn decode(input: &[u8]) -> [u8; 20] {
        let mut out = [0u8; 20];
        bitzi::base32_to_sha1(&mut out, input, input.len());
        out
    }

    // magnet-metainfo.cc:61 `int const lookup = in[i] - '0'` with `char const* in`: a byte >= 0x80 is negative on
    // x86_64, so the byte is skipped (`lookup < 0`) and the digest equals the one without it. On aarch64 `char`
    // is unsigned, lookup is >= 80 and upstream reads past Base32Lookup (UB), so there is nothing to assert.
    // The one caller (parseBase32Hash) rejects such bytes first, which is why this needs a direct call.
    #[test]
    fn base32_to_sha1_skips_bytes_with_high_bit_on_signed_char() {
        if c_char::MIN >= 0 {
            return;
        }
        let clean = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let expected = decode(clean);
        assert_ne!(expected, [0u8; 20]);
        for bad in [0x80u8, 0xB0, 0xFF] {
            let mut with_front = vec![bad];
            with_front.extend_from_slice(clean);
            assert_eq!(expected, decode(&with_front), "byte {bad:#x} at the front");

            let mut with_middle = clean[..16].to_vec();
            with_middle.push(bad);
            with_middle.extend_from_slice(&clean[16..]);
            assert_eq!(expected, decode(&with_middle), "byte {bad:#x} in the middle");
        }
    }

    // Rust-only regression test for BUG-27 (UB-magnet_metainfo-001): on unsigned-char targets (aarch64) a byte >= 0x80
    // gives lookup >= 80 and the unchecked Base32Lookup index panicked. Such bytes must be skipped like any other
    // non-table character, so the digest equals the one without them on every target.
    #[test]
    fn base32_to_sha1_skips_out_of_table_bytes() {
        let clean = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let expected = decode(clean);
        assert_ne!(expected, [0u8; 20]);
        for bad in 0x80u8..=0xFF {
            let mut with_front = vec![bad];
            with_front.extend_from_slice(clean);
            assert_eq!(expected, decode(&with_front), "byte {bad:#x} at the front");

            let mut with_middle = clean[..16].to_vec();
            with_middle.push(bad);
            with_middle.extend_from_slice(&clean[16..]);
            assert_eq!(expected, decode(&with_middle), "byte {bad:#x} in the middle");
        }
    }
}

/// UNS-03 S0 golden: the magnet link text (name, two trackers, one webseed, reserved characters) and the scheme check of
/// parseMagnet, pinned on base 18dc8d67 before the percent-encode and tr_url_parsed_t<'a> changes; never edited afterwards.
#[cfg(test)]
mod uns03_golden {
    use super::*;

    #[test]
    fn magnet_text_round_trip() {
        let link: &[u8] = b"magnet:?xt=urn:btih:d2354010a3ca4ade5b7427bb093a62a3899ff381&dn=a%20b%26c%2Fd%E2%9C%93\
&tr=http%3A%2F%2Ftracker.example.com%2Fannounce%3Fk%3Dv&tr=udp%3A%2F%2F%5B%3A%3A1%5D%3A6969\
&ws=http%3A%2F%2Fweb.example.com%2Fpath%2Bplus%2F";
        let mut mm = tr_magnet_metainfo::new();
        assert!(mm.parseMagnet(link, None));
        assert_eq!(mm.name(), &"a b&c/d\u{2713}".as_bytes().to_vec());
        assert_eq!(
            mm.magnet(),
            b"magnet:?xt=urn:btih:d2354010a3ca4ade5b7427bb093a62a3899ff381&dn=a%20b%26c%2Fd%E2%9C%93\
&tr=http%3A%2F%2Ftracker.example.com%2Fannounce%3Fk%3Dv&tr=udp%3A%2F%2F%5B%3A%3A1%5D%3A6969\
&ws=http%3A%2F%2Fweb.example.com%2Fpath%2Bplus%2F"
                .to_vec()
        );
        let mut other = tr_magnet_metainfo::new();
        assert!(!other.parseMagnet(b"http://example.com/?xt=urn:btih:d2354010a3ca4ade5b7427bb093a62a3899ff381", None));
        assert!(!other.parseMagnet(b"not a url at all", None));
    }
}
