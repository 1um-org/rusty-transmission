use crate::*;
//@ upstream: libtransmission/blocklist.h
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
//| #include <algorithm> // std::any_of
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <numeric>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::pair
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-macros.h" // for TR_CONSTEXPR20
use crate::tr_macros::*;
//| #include "libtransmission/net.h" // for tr_address
use crate::net::*;
//| #include "libtransmission/observable.h"
use crate::observable::*;
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class Blocklists
//| {
//| public:
// [no-equivalent: access specifier]
//|     Blocklists() = default;
impl Blocklists {
    pub fn new() -> Self {
        let mut this = Self { blocklists_: Vec::new(), folder_: Vec::new(), changed_: SimpleObservable::new() };
        this
    }
}
impl Default for Blocklists {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     [[nodiscard]] bool contains(tr_address const& addr) const noexcept
//|     {
impl Blocklists {
    pub fn contains(&self, addr: &tr_address) -> bool {
//|         return std::any_of(
//|             std::begin(blocklists_),
//|             std::end(blocklists_),
//|             [&addr](auto const& blocklist) { return blocklist.enabled() && blocklist.contains(addr); });
        return self.blocklists_.iter().any(|blocklist| blocklist.enabled() && blocklist.contains(addr));
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto num_lists() const noexcept
//|     {
impl Blocklists {
    pub fn num_lists(&self) -> usize {
//|         return std::size(blocklists_);
        return self.blocklists_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto num_rules() const noexcept
//|     {
impl Blocklists {
    pub fn num_rules(&self) -> usize {
//|         return std::accumulate(
//|             std::begin(blocklists_),
//|             std::end(blocklists_),
//|             size_t{},
//|             [](auto sum, auto& cur) { return sum + std::size(cur); });
        return self.blocklists_.iter().fold(0usize, |sum, cur| sum.wrapping_add(cur.size()));
//|     }
    }
}
//|
//|     void load(std::string_view folder, bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|     void set_enabled(bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|     size_t update_primary_blocklist(std::string_view external_file, bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|
//|     template<typename Observer>
//|     [[nodiscard]] auto observe_changes(Observer observer)
//|     {
impl Blocklists {
    pub fn observe_changes<Observer: FnMut(()) + 'static>(&mut self, observer: Observer) -> ObserverTag {
//|         return changed_.observe(std::move(observer));
        return self.changed_.observe(Box::new(observer));
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     class Blocklist
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         static std::optional<Blocklist> saveNew(std::string_view external_file, std::string_view bin_file, bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|
//|         Blocklist() = default;
impl Blocklists__Blocklist {
    pub fn new() -> Self {
        let mut this = Self { rules_: std::cell::RefCell::new(Vec::new()), bin_file_: Vec::new(), is_enabled_: false, loaded_: std::cell::Cell::new(false) };
        this
    }
}
impl Default for Blocklists__Blocklist {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|         Blocklist(std::string_view bin_file, bool is_enabled)
//|             : bin_file_{ bin_file }
//|             , is_enabled_{ is_enabled }
//|         {
impl Blocklists__Blocklist {
    pub fn new__2(bin_file: &[u8], is_enabled: bool) -> Self {
        let mut this = Self { rules_: std::cell::RefCell::new(Vec::new()), bin_file_: bin_file.to_vec(), is_enabled_: is_enabled, loaded_: std::cell::Cell::new(false) };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] bool contains(tr_address const& addr) const;
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] size_t size() const
//|         {
impl Blocklists__Blocklist {
    pub fn size(&self) -> usize {
//|             ensureLoaded();
        self.ensureLoaded();
//|
//|             return std::size(rules_);
        return self.rules_.borrow().len();
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr bool enabled() const noexcept
//|         {
impl Blocklists__Blocklist {
    pub fn enabled(&self) -> bool {
//|             return is_enabled_;
        return self.is_enabled_;
//|         }
    }
}
//|
//|         constexpr void setEnabled(bool is_enabled) noexcept
//|         {
impl Blocklists__Blocklist {
    pub fn setEnabled(&mut self, is_enabled: bool) {
//|             is_enabled_ = is_enabled;
        self.is_enabled_ = is_enabled;
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto const& binFile() const noexcept
//|         {
impl Blocklists__Blocklist {
    pub fn binFile(&self) -> &Vec<u8> {
//|             return bin_file_;
        return &self.bin_file_;
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         void ensureLoaded() const;
// [no-equivalent: declaration; definition in source section]
//|
//|         mutable std::vector<std::pair<tr_address, tr_address>> rules_;
// [no-equivalent: field; see struct Blocklists__Blocklist below]
//|
//|         std::string bin_file_;
// [no-equivalent: field; see struct Blocklists__Blocklist below]
//|         bool is_enabled_ = false;
// [no-equivalent: field; see struct Blocklists__Blocklist below]
//|     };
#[repr(C)]
#[derive(Clone)]
pub struct Blocklists__Blocklist {
    // [deviation: blocklist.018]
    rules_: std::cell::RefCell<Vec<(tr_address, tr_address)>>,
    bin_file_: Vec<u8>,
    is_enabled_: bool,
    // [deviation: blocklist.103] set on the first load attempt whatever its outcome; upstream used an empty rules_ as
    // "not loaded", so an unusable or zero-record file was re-read on every contains()
    loaded_: std::cell::Cell<bool>,
}
//|
//|     std::vector<Blocklist> blocklists_;
// [no-equivalent: field; see struct Blocklists below]
//|
//|     std::string folder_;
// [no-equivalent: field; see struct Blocklists below]
//|
//|     libtransmission::SimpleObservable<> changed_;
// [no-equivalent: field; see struct Blocklists below]
//|
//|     [[nodiscard]] static std::vector<Blocklist> load_folder(std::string_view folder, bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//| };
#[repr(C)]
pub struct Blocklists {
    blocklists_: Vec<Blocklists__Blocklist>,
    folder_: Vec<u8>,
    changed_: SimpleObservable<()>,
}
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]

//@ upstream: libtransmission/blocklist.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
use std::os::unix::ffi::OsStrExt;
use std::io::{BufRead, Read, Write};
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <fstream>
// [no-equivalent: #include of C++ standard library]
//| #include <initializer_list>
// [no-equivalent: #include of C++ standard library]
//| #include <ios>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string> // std::getline()
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::move, std::pair
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <arpa/inet.h>
use libc;
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//| #include <netinet/in.h>
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/blocklist.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h" // for _(), tr_strerror(), tr_strv_ends_with()
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| // A string at the beginning of .bin files to test & make sure we don't load incompatible files
//| auto constexpr BinContentsPrefix = std::string_view{ "-tr-blocklist-file-format-v3-" };
const BinContentsPrefix: &[u8] = b"-tr-blocklist-file-format-v3-";
//|
//| // In the blocklists directory, the plaintext source file can be anything, e.g. "level1".
//| // The pre-parsed, fast-to-load binary file will have a ".bin" suffix e.g. "level1.bin".
//| auto constexpr BinFileSuffix = std::string_view{ ".bin" };
const BinFileSuffix: &[u8] = b".bin";
//|
//| using address_range_t = std::pair<tr_address, tr_address>;
type address_range_t = (tr_address, tr_address);
// [deviation: blocklist.022]
// The .bin file holds upstream's std::pair<tr_address, tr_address> bytes: first, then second.
// Rust tuple layout is unspecified, so records are copied through this repr(C) mirror.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AddressRangeMirror {
    first: tr_address,
    second: tr_address,
}
// [deviation: blocklist.022]
const _: () = assert!(std::mem::size_of::<AddressRangeMirror>() == 40);
// [deviation: blocklist.022]
// Encodes a pair as its 40 bytes in upstream's layout; every byte not set below stays zero.
fn encode_address_range(first: &tr_address, second: &tr_address) -> [u8; 40] {
    let mut record = [0_u8; 40];
    encode_address(first, &mut record[..20]);
    encode_address(second, &mut record[20..]);
    record
}
// [deviation: blocklist.022]
// Writes type at byte 0 (bytes 1-3 stay zero), then the active union member at bytes 4-19, zero-padded to 16 bytes for IPv4.
fn encode_address(addr: &tr_address, out: &mut [u8]) {
    out[0] = addr.r#type.0;
    if let Some(addr4) = addr.v4_in_addr() {
        out[4..8].copy_from_slice(&addr4.s_addr.to_ne_bytes());
    } else if let Some(addr6) = addr.v6_in6_addr() {
        out[4..20].copy_from_slice(&addr6.s6_addr);
    }
}
// [deviation: blocklist.022]
// Inverse of `encode_address` over upstream's 20-byte layout: type at byte 0, union bytes 4-19 (read as the 16-byte union, so IPv4 uses its first 4).
fn decode_address(bytes: &[u8]) -> tr_address {
    let mut s6_addr = [0_u8; 16];
    s6_addr.copy_from_slice(&bytes[4..20]);
    tr_address { r#type: tr_address_type(bytes[0]), addr: tr_address__addr { addr6: libc::in6_addr { s6_addr } } }
}
//|
//| void save(std::string_view filename, address_range_t const* ranges, size_t n_ranges)
//| {
// [deviation: blocklist.104] the ranges are a slice, not a pointer and a count
fn save(filename: &[u8], ranges: &[address_range_t]) {
    let n_ranges = ranges.len();
//|     auto out = std::ofstream{ tr_pathbuf{ filename }, std::ios_base::out | std::ios_base::trunc | std::ios_base::binary };
    // [deviation: blocklist.013]
    let out = std::fs::OpenOptions::new().write(true).create(true).truncate(true).open(std::ffi::OsStr::from_bytes(tr_pathbuf::new__2((&filename,)).sv()));
//|     if (!out.is_open())
//|     {
    if out.is_err() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", tr_strerror(errno)),
//|                 fmt::arg("error_code", errno)));
        // [deviation: blocklist.001]
        tr_logAddWarn!(shim::fmt_runtime(
            __!(b"Couldn't read '{path}': {error} ({error_code})"),
            &[
                ("path", &shim::B(filename)),
                ("error", &shim::B(&tr_strerror(shim::errno()))),
                ("error_code", &shim::errno()),
            ]
        ));
//|         return;
        return;
//|     }
    }
    let mut out = out.unwrap();
//|
//|     if (!out.write(std::data(BinContentsPrefix), std::size(BinContentsPrefix)) ||
//|         !out.write(reinterpret_cast<char const*>(ranges), n_ranges * sizeof(*ranges)))
//|     {
    let write_failed = out.write_all(BinContentsPrefix).is_err() || {
        // [deviation: blocklist.022]
        let src = ranges;
        let mut bytes = Vec::with_capacity(n_ranges * std::mem::size_of::<AddressRangeMirror>());
        for &(first, second) in src {
            bytes.extend_from_slice(&encode_address_range(&first, &second));
        }
        out.write_all(&bytes).is_err()
    };
    if write_failed {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't save '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", tr_strerror(errno)),
//|                 fmt::arg("error_code", errno)));
        // [deviation: blocklist.002]
        tr_logAddWarn!(shim::fmt_runtime(
            __!(b"Couldn't save '{path}': {error} ({error_code})"),
            &[
                ("path", &shim::B(filename)),
                ("error", &shim::B(&tr_strerror(shim::errno()))),
                ("error_code", &shim::errno()),
            ]
        ));
//|     }
    } else {
//|     else
//|     {
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(
//|                     tr_ngettext("Blocklist '{path}' has {count} entry", "Blocklist '{path}' has {count} entries", n_ranges)),
//|                 fmt::arg("path", tr_sys_path_basename(filename)),
//|                 fmt::arg("count", n_ranges)));
        // [deviation: blocklist.003]
        tr_logAddInfo!(shim::fmt_runtime(
            tr_ngettext!(
                sv!("Blocklist '{path}' has {count} entry"),
                sv!("Blocklist '{path}' has {count} entries"),
                n_ranges
            ),
            &[
                ("path", &shim::B(tr_sys_path_basename(filename, None))),
                ("count", &n_ranges),
            ]
        ));
//|     }
    }
//|
//|     out.close();
    drop(out);
//| }
}
//|
//| namespace ParseHelpers
//| {
mod ParseHelpers {
    use super::*;
//| // P2P plaintext format: "comment:x.x.x.x-y.y.y.y" / "comment:x:x:x:x:x:x:x:x-x:x:x:x:x:x:x:x"
//| // https://web.archive.org/web/20100328075307/http://wiki.phoenixlabs.org/wiki/P2P_Format
//| // https://en.wikipedia.org/wiki/PeerGuardian#P2P_plaintext_format
//| std::optional<address_range_t> parsePeerGuardianLine(std::string_view line)
//| {
pub fn parsePeerGuardianLine(mut line: &[u8]) -> Option<address_range_t> {
//|     // remove leading "comment:"
//|     auto pos = line.find(':');
    let mut pos = line.iter().position(|&c| c == b':').unwrap_or(usize::MAX);
//|     if (pos == std::string_view::npos)
//|     {
//|         return {};
//|     }
    if pos == usize::MAX {
        return None;
    }
//|     line = line.substr(pos + 1);
    line = &line[pos.wrapping_add(1)..];
//|
//|     // parse the leading 'x.x.x.x'
//|     pos = line.find('-');
    pos = line.iter().position(|&c| c == b'-').unwrap_or(usize::MAX);
//|     if (pos == std::string_view::npos)
//|     {
//|         return {};
//|     }
    if pos == usize::MAX {
        return None;
    }
//|
//|     auto addrpair = address_range_t{};
    let mut addrpair = address_range_t::default();
//|     if (auto const addr = tr_address::from_string(line.substr(0, pos)); addr)
//|     {
    {
        let addr = tr_address::from_string(&line[..pos]);
        if addr.is_some() {
//|         addrpair.first = *addr;
            addrpair.0 = addr.unwrap();
//|     }
        }
//|     else
//|     {
        else {
//|         return {};
            return None;
//|     }
        }
    }
//|
//|     line = line.substr(pos + 1);
    line = &line[pos.wrapping_add(1)..];
//|
//|     // parse the trailing 'y.y.y.y'
//|     if (auto const addr = tr_address::from_string(line); addr)
//|     {
    {
        let addr = tr_address::from_string(line);
        if addr.is_some() {
//|         addrpair.second = *addr;
            addrpair.1 = addr.unwrap();
//|     }
        }
//|     else
//|     {
        else {
//|         return {};
            return None;
//|     }
        }
    }
//|
//|     return addrpair;
    return Some(addrpair);
//| }
}
//|
//| // DAT / eMule format: "000.000.000.000 - 000.255.255.255 , 000 , invalid ip"
//| // https://sourceforge.net/p/peerguardian/wiki/dev-blocklist-format-dat/
//| std::optional<address_range_t> parseEmuleLine(std::string_view line)
//| {
pub fn parseEmuleLine(mut line: &[u8]) -> Option<address_range_t> {
//|     static auto constexpr Delim1 = std::string_view{ " - " };
//|     static auto constexpr Delim2 = std::string_view{ " , " };
    const Delim1: &[u8] = b" - ";
    const Delim2: &[u8] = b" , ";
//|
//|     auto pos = line.find(Delim1);
    let mut pos = line.windows(Delim1.len()).position(|w| w == Delim1).unwrap_or(usize::MAX);
//|     if (pos == std::string_view::npos)
//|     {
//|         return {};
//|     }
    if pos == usize::MAX {
        return None;
    }
//|
//|     auto addrpair = address_range_t{};
    let mut addrpair = address_range_t::default();
//|
//|     if (auto const addr = tr_address::from_string(line.substr(0, pos)); addr)
//|     {
    {
        let addr = tr_address::from_string(&line[..pos]);
        if addr.is_some() {
//|         addrpair.first = *addr;
            addrpair.0 = addr.unwrap();
//|     }
        }
//|     else
//|     {
        else {
//|         return {};
            return None;
//|     }
        }
    }
//|
//|     line = line.substr(pos + std::size(Delim1));
    line = &line[pos.wrapping_add(Delim1.len())..];
//|     pos = line.find(Delim2);
    pos = line.windows(Delim2.len()).position(|w| w == Delim2).unwrap_or(usize::MAX);
//|     if (pos == std::string_view::npos)
//|     {
//|         return {};
//|     }
    if pos == usize::MAX {
        return None;
    }
//|
//|     if (auto const addr = tr_address::from_string(line.substr(0, pos)); addr)
//|     {
    {
        let addr = tr_address::from_string(&line[..pos]);
        if addr.is_some() {
//|         addrpair.second = *addr;
            addrpair.1 = addr.unwrap();
//|     }
        }
//|     else
//|     {
        else {
//|         return {};
            return None;
//|     }
        }
    }
//|
//|     return addrpair;
    return Some(addrpair);
//| }
}
//|
//| // CIDR notation: "0.0.0.0/8", "::/64"
//| // https://en.wikipedia.org/wiki/Classless_Inter-Domain_Routing#CIDR_notation
//| // Example: `10.5.6.7/8` will block the range [10.0.0.0 .. 10.255.255.255]
//| std::optional<address_range_t> parseCidrLine(std::string_view line)
//| {
pub fn parseCidrLine(line: &[u8]) -> Option<address_range_t> {
//|     auto addrpair = address_range_t{};
    let mut addrpair = address_range_t::default();
//|
//|     auto pos = line.find('/');
    let pos = line.iter().position(|&c| c == b'/').unwrap_or(usize::MAX);
//|     if (pos == std::string_view::npos)
//|     {
//|         return {};
//|     }
    if pos == usize::MAX {
        return None;
    }
//|
//|     if (auto const addr = tr_address::from_string(line.substr(0, pos)); addr && addr->is_ipv4())
//|     {
    {
        let addr = tr_address::from_string(&line[..pos]);
        if addr.is_some() && addr.as_ref().unwrap().is_ipv4() {
//|         addrpair.first = *addr;
            addrpair.0 = addr.unwrap();
//|     }
        }
//|     else
//|     {
        else {
//|         return {};
            return None;
//|     }
        }
    }
//|
//|     auto const pflen = tr_num_parse<size_t>(line.substr(pos + 1));
    let pflen = tr_num_parse::<usize>(&line[pos.wrapping_add(1)..], None, 10);
//|     if (!pflen)
//|     {
    if pflen.is_none() {
//|         return {};
        return None;
//|     }
    }
    let pflen = pflen.unwrap();
//|
//|     auto const mask = ~(~uint32_t{ 0 } >> *pflen);
    // [upstream-bug: UB-blocklist-001]
    // [deviation: blocklist.101]
    // [p6-fix: UB-blocklist-001] a prefix above 32 is not a valid CIDR mask: ignore the line
    if pflen > 32 {
        return None;
    }
    // [p6-fix: UB-blocklist-001] /32 is a single address: the full mask (a shift by 32 would overflow)
    let mask: u32 = if pflen == 32 { u32::MAX } else { !(!0u32 >> pflen) };
//|     auto const ip_u = ntohl(addrpair.first.addr.addr4.s_addr);
    let ip_u = u32::from_be(addrpair.0.v4_in_addr()?.s_addr);
//|     auto tmp = htonl(ip_u & mask);
    let mut tmp = (ip_u & mask).to_be();
//|     std::tie(addrpair.first, std::ignore) = tr_address::from_compact_ipv4(reinterpret_cast<std::byte*>(&tmp));
    (addrpair.0, _) = tr_address::from_compact_ipv4(&tmp.to_ne_bytes())?;
//|     tmp = htonl(ip_u | (~mask));
    tmp = (ip_u | (!mask)).to_be();
//|     std::tie(addrpair.second, std::ignore) = tr_address::from_compact_ipv4(reinterpret_cast<std::byte*>(&tmp));
    (addrpair.1, _) = tr_address::from_compact_ipv4(&tmp.to_ne_bytes())?;
//|     return addrpair;
    return Some(addrpair);
//| }
}
//|
//| std::optional<address_range_t> parseLine(std::string_view line)
//| {
pub fn parseLine(line: &[u8]) -> Option<address_range_t> {
//|     for (auto const& line_parser : { parsePeerGuardianLine, parseEmuleLine, parseCidrLine })
//|     {
    for line_parser in [parsePeerGuardianLine, parseEmuleLine, parseCidrLine] {
//|         if (auto range = line_parser(line); range)
//|         {
        {
            let range = line_parser(line);
            if range.is_some() {
//|             return range;
                return range;
//|         }
            }
//|     }
        }
    }
//|
//|     return {};
    return None;
//| }
}
//| } // namespace ParseHelpers
}
//|
/// One line of a blocklist source file, without its '\n': Ok(false) at end of file, Err on a read error.
pub(crate) fn read_blocklist_line<R: std::io::BufRead>(r#in: &mut R, line: &mut Vec<u8>) -> std::io::Result<bool> {
    line.clear();
    let n = r#in.read_until(b'\n', line)?;
    if line.last() == Some(&b'\n') {
        line.pop();
    }
    Ok(n > 0)
}
//| auto parseFile(std::string_view filename)
//| {
fn parseFile(filename: &[u8]) -> Vec<address_range_t> {
//|     using namespace ParseHelpers;
// [no-equivalent: using-directive]
//|
//|     auto ranges = std::vector<address_range_t>{};
    let mut ranges: Vec<address_range_t> = Vec::new();
//|
//|     auto in = std::ifstream{ tr_pathbuf{ filename } };
    // [deviation: blocklist.014]
    let r#in = std::fs::File::open(std::ffi::OsStr::from_bytes(tr_pathbuf::new__2((&filename,)).sv()));
//|     if (!in.is_open())
//|     {
    if r#in.is_err() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", tr_strerror(errno)),
//|                 fmt::arg("error_code", errno)));
        // [deviation: blocklist.004]
        tr_logAddWarn!(shim::fmt_runtime(
            __!(b"Couldn't read '{path}': {error} ({error_code})"),
            &[
                ("path", &shim::B(filename)),
                ("error", &shim::B(&tr_strerror(shim::errno()))),
                ("error_code", &shim::errno()),
            ]
        ));
//|         return ranges;
        return ranges;
//|     }
    }
    let mut r#in = std::io::BufReader::new(r#in.unwrap());
//|
//|     auto line = std::string{};
    let mut line: Vec<u8> = Vec::new();
//|     auto line_number = size_t{ 0U };
    let mut line_number: usize = 0;
//|     while (std::getline(in, line))
//|     {
    while {
        line.clear();
        // [deviation: blocklist.015]
        // [deviation: blocklist.105] a read error is logged and ends the parse (upstream's getline() treated it as EOF)
        match read_blocklist_line(&mut r#in, &mut line) {
            Ok(more) => more,
            Err(err) => {
                tr_logAddWarn!(bformat!("Couldn't read '{}': {} ({})", shim::B(filename), err, err.raw_os_error().unwrap_or(0)));
                false
            }
        }
    } {
//|         ++line_number;
        line_number = line_number.wrapping_add(1);
//|         if (auto range = parseLine(line); range && (range->first.type == range->second.type))
//|         {
        {
            let range = ParseHelpers::parseLine(&line);
            if range.is_some() && range.as_ref().unwrap().0.r#type == range.as_ref().unwrap().1.r#type {
//|             ranges.push_back(*range);
                ranges.push(range.unwrap());
//|         }
            }
//|         else
//|         {
            else {
//|             // don't try to display the actual lines - it causes issues
//|             tr_logAddWarn(fmt::format(fmt::runtime(_("Couldn't parse line: '{line}'")), fmt::arg("line", line_number)));
                // [deviation: blocklist.005]
                tr_logAddWarn!(shim::fmt_runtime(
                    __!(b"Couldn't parse line: '{line}'"),
                    &[("line", &line_number)]
                ));
//|         }
            }
        }
//|     }
    }
//|     in.close();
    drop(r#in);
//|
//|     if (std::empty(ranges))
//|     {
    if ranges.is_empty() {
//|         return ranges;
        return ranges;
//|     }
    }
//|
//|     // safeguard against some joker swapping the begin & end ranges
//|     for (auto& [low, high] : ranges)
//|     {
    for (low, high) in ranges.iter_mut() {
//|         if (low > high)
//|         {
        if *low > *high {
//|             std::swap(low, high);
            std::mem::swap(low, high);
//|         }
        }
//|     }
    }
//|
//|     // sort ranges by start address
//|     std::sort(std::begin(ranges), std::end(ranges), [](auto const& a, auto const& b) { return a.first < b.first; });
    ranges.sort_unstable_by(|a, b| {
        if a.0 < b.0 {
            std::cmp::Ordering::Less
        } else if b.0 < a.0 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
//|
//|     // merge overlapping ranges
//|     auto keep = size_t{ 0U };
    let mut keep: usize = 0;
//|     for (auto const& range : ranges)
//|     {
    for i in 0..ranges.len() {
        // [deviation: blocklist.019]
        let range = ranges[i];
//|         if (ranges[keep].second < range.first)
//|         {
        if ranges[keep].1 < range.0 {
//|             ranges[++keep] = range;
            keep = keep.wrapping_add(1);
            ranges[keep] = range;
//|         }
        } else if ranges[keep].1 < range.1 {
//|         else if (ranges[keep].second < range.second)
//|         {
//|             ranges[keep].second = range.second;
            ranges[keep].1 = range.1;
//|         }
        }
//|     }
    }
//|
//|     TR_ASSERT_MSG(keep + 1 <= std::size(ranges), "Can shrink `ranges` or leave intact, but not grow");
    // [deviation: blocklist.010]
    TR_ASSERT_MSG!(keep.wrapping_add(1) <= ranges.len(), b"Can shrink `ranges` or leave intact, but not grow");
//|     ranges.resize(keep + 1);
    ranges.resize(keep.wrapping_add(1), address_range_t::default());
//|
//| #ifdef TR_ENABLE_ASSERTS
// [no-equivalent: preprocessor directive]
#[cfg(debug_assertions)]
{
//|     for (auto const& [low, high] : ranges)
//|     {
    for (low, high) in ranges.iter() {
//|         TR_ASSERT(low <= high);
        TR_ASSERT!(*low <= *high);
//|     }
    }
//|     for (size_t i = 1, n = std::size(ranges); i < n; ++i)
//|     {
    {
        let n = ranges.len();
        let mut i: usize = 1;
        while i < n {
//|         TR_ASSERT(ranges[i - 1].second < ranges[i].first);
            TR_ASSERT!(ranges[i.wrapping_sub(1)].1 < ranges[i].0);
//|     }
            i = i.wrapping_add(1);
        }
    }
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return ranges;
    return ranges;
//| }
}
//|
//| auto getFilenamesInDir(std::string_view folder)
//| {
fn getFilenamesInDir(folder: &[u8]) -> Vec<Vec<u8>> {
//|     auto const prefix = std::string{ folder } + '/';
    let prefix = {
        let mut p = folder.to_vec();
        p.push(b'/');
        p
    };
//|     auto files = tr_sys_dir_get_files(folder);
    // [deviation: blocklist.102]
    // [p6-fix: BUG-36] a listing error is logged (the result stays empty) instead of being dropped
    let mut error = tr_error::new();
    let mut files = tr_sys_dir_get_files(folder, &mut tr_basename_is_not_dotfile, Some(&mut error));
    if error.operator_bool() {
        tr_logAddWarn!(bformat!("Couldn't list '{}': {} ({})", shim::B(folder), shim::B(error.message()), error.code()));
        files = Vec::new();
    }
//|     for (auto& file : files)
//|     {
    for file in files.iter_mut() {
//|         file.insert(0, prefix);
        file.splice(0..0, prefix.iter().copied()).for_each(drop);
//|     }
    }
//|     return files;
    return files;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void Blocklists::Blocklist::ensureLoaded() const
//| {
impl Blocklists__Blocklist {
    fn ensureLoaded(&self) {
//|     if (!std::empty(rules_))
//|     {
        // [deviation: blocklist.103]
        if self.loaded_.get() || !self.rules_.borrow().is_empty() {
//|         return;
            return;
//|     }
        }
        self.loaded_.set(true);
//|
//|     // get the file's size
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     auto const file_info = tr_sys_path_get_info(bin_file_, 0, &error);
        let file_info = tr_sys_path_get_info(&self.bin_file_, 0, Some(&mut error));
//|     if (error)
//|     {
        if error.operator_bool() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", bin_file_),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
            // [deviation: blocklist.006]
            tr_logAddWarn!(shim::fmt_runtime(
                __!(b"Couldn't read '{path}': {error} ({error_code})"),
                &[
                    ("path", &shim::B(&self.bin_file_)),
                    ("error", &shim::B(error.message())),
                    ("error_code", &error.code()),
                ]
            ));
//|     }
        }
//|     if (!file_info)
//|     {
        if file_info.is_none() {
//|         return;
            return;
//|     }
        }
        let file_info = file_info.unwrap();
//|
//|     // open the file
//|     auto in = std::ifstream{ bin_file_, std::ios_base::in | std::ios_base::binary };
        // [deviation: blocklist.016]
        let r#in = std::fs::File::open(std::ffi::OsStr::from_bytes(&self.bin_file_));
//|     if (!in)
//|     {
        if r#in.is_err() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", bin_file_),
//|                 fmt::arg("error", tr_strerror(errno)),
//|                 fmt::arg("error_code", errno)));
            // [deviation: blocklist.007]
            tr_logAddWarn!(shim::fmt_runtime(
                __!(b"Couldn't read '{path}': {error} ({error_code})"),
                &[
                    ("path", &shim::B(&self.bin_file_)),
                    ("error", &shim::B(&tr_strerror(shim::errno()))),
                    ("error_code", &shim::errno()),
                ]
            ));
//|         return;
            return;
//|     }
        }
        let mut r#in = std::io::BufReader::new(r#in.unwrap());
//|
//|     // check to see if the file is usable
//|     bool supported_file = true;
        let mut supported_file = true;
//|     if (file_info->size < std::size(BinContentsPrefix)) // too small
//|     {
        if (file_info.size as usize) < BinContentsPrefix.len() {
//|         supported_file = false;
            supported_file = false;
//|     }
        }
//|     else if (((file_info->size - std::size(BinContentsPrefix)) % sizeof(address_range_t)) != 0) // wrong size
//|     {
        else if ((file_info.size.wrapping_sub(BinContentsPrefix.len() as u64)) % (std::mem::size_of::<AddressRangeMirror>() as u64)) != 0 {
//|         supported_file = false;
            supported_file = false;
//|     }
        }
//|     else
//|     {
        else {
//|         auto tmp = std::array<char, std::size(BinContentsPrefix)>{};
            let mut tmp = [0u8; BinContentsPrefix.len()];
//|         in.read(std::data(tmp), std::size(tmp));
            // [deviation: blocklist.017]
            // [deviation: blocklist.105] a failed prefix read is logged; the file is then unsupported, as before
            if let Err(err) = r#in.read_exact(&mut tmp) {
                tr_logAddWarn!(bformat!("Couldn't read '{}': {} ({})", shim::B(&self.bin_file_), err, err.raw_os_error().unwrap_or(0)));
            }
//|         supported_file = BinContentsPrefix == std::string_view{ std::data(tmp), std::size(tmp) };
            supported_file = BinContentsPrefix == &tmp[..];
//|     }
        }
//|
//|     if (!supported_file)
//|     {
        if !supported_file {
//|         // bad binary file; try to rebuild it
//|         in.close();
            drop(r#in);
//|         if (auto const sz_src_file = std::string{ std::data(bin_file_), std::size(bin_file_) - std::size(BinFileSuffix) };
//|             tr_sys_path_exists(sz_src_file))
//|         {
            {
                // [upstream-bug: UB-blocklist-002]
                // [deviation: blocklist.106] a bin file name without the ".bin" suffix has no source file to rebuild from
                let sz_src_file = self.bin_file_.strip_suffix(BinFileSuffix).map(<[u8]>::to_vec);
                if let Some(sz_src_file) = sz_src_file.filter(|f| tr_sys_path_exists__2(f, None)) {
//|             rules_ = parseFile(sz_src_file);
                    *self.rules_.borrow_mut() = parseFile(&sz_src_file);
//|             if (!std::empty(rules_))
//|             {
                    if !self.rules_.borrow().is_empty() {
//|                 tr_logAddInfo(_("Rewriting old blocklist file format to new format"));
                        // [deviation: blocklist.012]
                        tr_logAddInfo!(bformat!("Rewriting old blocklist file format to new format"));
//|                 tr_sys_path_remove(bin_file_);
                        tr_sys_path_remove__2(&self.bin_file_, None);
//|                 save(bin_file_, std::data(rules_), std::size(rules_));
                        save(&self.bin_file_, &self.rules_.borrow());
//|             }
                    }
//|         }
                }
            }
//|         return;
            return;
//|     }
        }
//|
//|     auto range = address_range_t{};
        // [deviation: blocklist.022]
        let mut record = [0_u8; 40];
//|     rules_.reserve((file_info->size - std::size(BinContentsPrefix)) / sizeof(address_range_t));
        self.rules_.borrow_mut().reserve(((file_info.size as usize).wrapping_sub(BinContentsPrefix.len())) / std::mem::size_of::<AddressRangeMirror>());
//|     while (in.read(reinterpret_cast<char*>(&range), sizeof(range)))
//|     {
        loop {
            // [deviation: blocklist.021]
            // [deviation: blocklist.105] only end of file stops quietly; another read error is logged
            match r#in.read_exact(&mut record) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(err) => {
                    tr_logAddWarn!(bformat!("Couldn't read '{}': {} ({})", shim::B(&self.bin_file_), err, err.raw_os_error().unwrap_or(0)));
                    break;
                }
            }
//|         rules_.emplace_back(range);
            self.rules_.borrow_mut().push((decode_address(&record[..20]), decode_address(&record[20..])));
//|     }
        }
//|
//|     tr_logAddInfo(
//|         fmt::format(
//|             fmt::runtime(tr_ngettext(
//|                 "Blocklist '{path}' has {count} entry",
//|                 "Blocklist '{path}' has {count} entries",
//|                 std::size(rules_))),
//|             fmt::arg("path", tr_sys_path_basename(bin_file_)),
//|             fmt::arg("count", std::size(rules_))));
        // [deviation: blocklist.008]
        tr_logAddInfo!(shim::fmt_runtime(
            tr_ngettext!(
                sv!("Blocklist '{path}' has {count} entry"),
                sv!("Blocklist '{path}' has {count} entries"),
                self.rules_.borrow().len()
            ),
            &[
                ("path", &shim::B(tr_sys_path_basename(&self.bin_file_, None))),
                ("count", &self.rules_.borrow().len()),
            ]
        ));
//| }
    }
}
//|
//| bool Blocklists::Blocklist::contains(tr_address const& addr) const
//| {
impl Blocklists__Blocklist {
    pub fn contains(&self, addr: &tr_address) -> bool {
//|     TR_ASSERT(addr.is_valid());
        TR_ASSERT!(addr.is_valid__2());
//|
//|     if (!is_enabled_)
//|     {
        if !self.is_enabled_ {
//|         return false;
            return false;
//|     }
        }
//|
//|     ensureLoaded();
        self.ensureLoaded();
//|
//|     struct Compare
//|     {
        impl Compare {
//|         [[nodiscard]] static auto compare(tr_address const& a, address_range_t const& b) noexcept // <=>
//|         {
            pub fn compare(a: &tr_address, b: &address_range_t) -> i32 {
//|             if (a < b.first)
//|             {
                if *a < b.0 {
//|                 return -1;
                    return -1;
//|             }
                }
//|             if (b.second < a)
//|             {
                if b.1 < *a {
//|                 return 1;
                    return 1;
//|             }
                }
//|             return 0;
                return 0;
//|         }
            }
//|
//|         [[nodiscard]] static auto compare(address_range_t const& a, tr_address const& b) noexcept // <=>
//|         {
            pub fn compare__2(a: &address_range_t, b: &tr_address) -> i32 {
//|             return -compare(b, a);
                return -Compare::compare(b, a);
//|         }
            }
//|
//|         [[nodiscard]] auto operator()(address_range_t const& a, tr_address const& b) const noexcept // <
//|         {
            pub fn operator_call(&self, a: &address_range_t, b: &tr_address) -> bool {
//|             return compare(a, b) < 0;
                return Compare::compare__2(a, b) < 0;
//|         }
            }
//|
//|         [[nodiscard]] auto operator()(tr_address const& a, address_range_t const& b) const noexcept // <
//|         {
            pub fn operator_call__2(&self, a: &tr_address, b: &address_range_t) -> bool {
//|             return compare(a, b) < 0;
                return Compare::compare(a, b) < 0;
//|         }
            }
        }
//|     };
struct Compare;
//|
//|     return std::binary_search(std::begin(rules_), std::end(rules_), addr, Compare{});
        // binary_search as partition_point plus equality check (RULEBOOK 4.15)
        let rules = self.rules_.borrow();
        let idx = rules.partition_point(|e| Compare.operator_call(e, addr));
        return idx < rules.len() && !Compare.operator_call__2(addr, &rules[idx]);
//| }
    }
}
//|
//| std::optional<Blocklists::Blocklist> Blocklists::Blocklist::saveNew(
//|     std::string_view external_file,
//|     std::string_view bin_file,
//|     bool is_enabled)
//| {
impl Blocklists__Blocklist {
    pub fn saveNew(external_file: &[u8], bin_file: &[u8], is_enabled: bool) -> Option<Blocklists__Blocklist> {
//|     // if we can't parse the file, do nothing
//|     auto rules = parseFile(external_file);
        let rules = parseFile(external_file);
//|     if (std::empty(rules))
//|     {
        if rules.is_empty() {
//|         return {};
            return None;
//|     }
        }
//|
//|     // make a copy of `external_file` for our own safekeeping
//|     auto const src_file = std::string{ std::data(bin_file), std::size(bin_file) - std::size(BinFileSuffix) };
        // [upstream-bug: UB-blocklist-002]
        // [deviation: blocklist.106] a bin file name without the ".bin" suffix is rejected (upstream sliced out of range)
        let Some(src_file) = bin_file.strip_suffix(BinFileSuffix) else {
            return None;
        };
        let src_file: Vec<u8> = src_file.to_vec();
//|     tr_sys_path_remove(src_file.c_str());
        tr_sys_path_remove(shim::c_str(&src_file).as_ptr(), None);
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     auto const copied = tr_sys_path_copy(tr_pathbuf{ external_file }, src_file.c_str(), &error);
        let copied = tr_sys_path_copy(
            shim::c_str(tr_pathbuf::new__2((&external_file,)).sv()).as_ptr(),
            shim::c_str(&src_file).as_ptr(),
            Some(&mut error),
        );
//|     if (error)
//|     {
        if error.operator_bool() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't save '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", src_file),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
            // [deviation: blocklist.009]
            tr_logAddWarn!(shim::fmt_runtime(
                __!(b"Couldn't save '{path}': {error} ({error_code})"),
                &[
                    ("path", &shim::B(&src_file)),
                    ("error", &shim::B(error.message())),
                    ("error_code", &error.code()),
                ]
            ));
//|     }
        }
//|     if (!copied)
//|     {
        if !copied {
//|         return {};
            return None;
//|     }
        }
//|
//|     save(bin_file, std::data(rules), std::size(rules));
        save(bin_file, &rules);
//|
//|     // return a new Blocklist with these rules
//|     auto ret = Blocklist{ bin_file, is_enabled };
        let mut ret = Blocklists__Blocklist::new__2(bin_file, is_enabled);
//|     ret.rules_ = std::move(rules);
        *ret.rules_.borrow_mut() = rules;
        ret.loaded_.set(true);
//|     return ret;
        return Some(ret);
//| }
    }
}
//|
//| // ---
//|
//| void Blocklists::set_enabled(bool is_enabled)
//| {
impl Blocklists {
    pub fn set_enabled(&mut self, is_enabled: bool) {
//|     for (auto& blocklist : blocklists_)
//|     {
        for blocklist in self.blocklists_.iter_mut() {
//|         blocklist.setEnabled(is_enabled);
            blocklist.setEnabled(is_enabled);
//|     }
        }
//|
//|     changed_.emit();
        self.changed_.emit(());
//| }
    }
}
//|
//| void Blocklists::load(std::string_view folder, bool is_enabled)
//| {
impl Blocklists {
    pub fn load(&mut self, folder: &[u8], is_enabled: bool) {
//|     folder_ = folder;
        self.folder_ = folder.to_vec();
//|     blocklists_ = load_folder(folder, is_enabled);
        self.blocklists_ = Blocklists::load_folder(folder, is_enabled);
//|
//|     changed_.emit();
        self.changed_.emit(());
//| }
    }
}
//|
//| // static
//| std::vector<Blocklists::Blocklist> Blocklists::Blocklists::load_folder(std::string_view const folder, bool const is_enabled)
//| {
impl Blocklists {
    fn load_folder(folder: &[u8], is_enabled: bool) -> Vec<Blocklists__Blocklist> {
//|     // check for files that need to be updated
//|     for (auto const& src_file : getFilenamesInDir(folder))
//|     {
        for src_file in getFilenamesInDir(folder) {
//|         if (tr_strv_ends_with(src_file, BinFileSuffix))
//|         {
            if tr_strv_ends_with(&src_file, BinFileSuffix) {
//|             continue;
                continue;
//|         }
            }
//|
//|         // ensure this src_file has an up-to-date corresponding bin_file
//|         auto const src_info = tr_sys_path_get_info(src_file);
            let src_info = tr_sys_path_get_info(&src_file, 0, None);
//|         auto const bin_file = tr_pathbuf{ src_file, BinFileSuffix };
            let bin_file = tr_pathbuf::new__2((&src_file, &BinFileSuffix));
//|         auto const bin_info = tr_sys_path_get_info(bin_file);
            let bin_info = tr_sys_path_get_info(bin_file.sv(), 0, None);
//|         auto const bin_needs_update = src_info && (!bin_info || bin_info->last_modified_at <= src_info->last_modified_at);
            let bin_needs_update = src_info.is_some()
                && (bin_info.is_none()
                    || bin_info.as_ref().unwrap().last_modified_at <= src_info.as_ref().unwrap().last_modified_at);
//|         if (bin_needs_update)
//|         {
            if bin_needs_update {
//|             if (auto const ranges = parseFile(src_file); !std::empty(ranges))
//|             {
                {
                    let ranges = parseFile(&src_file);
                    if !ranges.is_empty() {
//|                 save(bin_file, std::data(ranges), std::size(ranges));
                        save(bin_file.sv(), &ranges);
//|             }
                    }
                }
//|         }
            }
//|     }
        }
//|
//|     auto ret = std::vector<Blocklist>{};
        let mut ret: Vec<Blocklists__Blocklist> = Vec::new();
//|     for (auto const& bin_file : getFilenamesInDir(folder))
//|     {
        for bin_file in getFilenamesInDir(folder) {
//|         if (tr_strv_ends_with(bin_file, BinFileSuffix))
//|         {
            if tr_strv_ends_with(&bin_file, BinFileSuffix) {
//|             ret.emplace_back(bin_file, is_enabled);
                ret.push(Blocklists__Blocklist::new__2(&bin_file, is_enabled));
//|         }
            }
//|     }
        }
//|     return ret;
        return ret;
//| }
    }
}
//|
//| size_t Blocklists::update_primary_blocklist(std::string_view external_file, bool is_enabled)
//| {
impl Blocklists {
    pub fn update_primary_blocklist(&mut self, external_file: &[u8], is_enabled: bool) -> usize {
//|     // These rules will replace the default blocklist.
//|     // Build the path of the default blocklist .bin file where we'll save these rules.
//|     auto const bin_file = tr_pathbuf{ folder_, '/', DEFAULT_BLOCKLIST_FILENAME };
        let bin_file = tr_pathbuf::new__2((&self.folder_, &b'/', &DEFAULT_BLOCKLIST_FILENAME));
//|
//|     // Try to save it
//|     auto added = Blocklist::saveNew(external_file, bin_file, is_enabled);
        let added = Blocklists__Blocklist::saveNew(external_file, bin_file.sv(), is_enabled);
//|     if (!added)
//|     {
        if added.is_none() {
//|         return 0U;
            return 0usize;
//|     }
        }
        let mut added = added.unwrap();
//|
//|     auto const n_rules = std::size(*added);
        let n_rules = added.size();
//|
//|     // Add (or replace) it in our blocklists_ vector
//|     if (auto iter = std::find_if(
//|             std::begin(blocklists_),
//|             std::end(blocklists_),
//|             [&bin_file](auto const& candidate) { return bin_file == candidate.binFile(); });
//|         iter != std::end(blocklists_))
//|     {
        {
            let iter = self.blocklists_.iter().position(|candidate| bin_file.sv() == candidate.binFile().as_slice());
            if iter.is_some() {
//|         *iter = std::move(*added);
                self.blocklists_[iter.unwrap()] = added;
//|     }
            }
//|     else
//|     {
            else {
//|         blocklists_.emplace_back(std::move(*added));
                self.blocklists_.push(added);
//|     }
            }
        }
//|
//|     changed_.emit();
        self.changed_.emit(());
//|
//|     return n_rules;
        return n_rules;
//| }
    }
}
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]

// RW-08 golden tests: the .bin record bytes (upstream's std::pair<tr_address, tr_address> layout) and the decoder.
// [no-equivalent: Rust-only regression tests]
#[cfg(test)]
mod rw08_tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    #[test]
    fn rw08_bin_record_bytes() {
        let a = tr_address::from_string(b"1.2.3.4").unwrap();
        let b = tr_address::from_string(b"1.2.3.255").unwrap();
        assert_eq!(
            hex(&encode_address_range(&a, &b)),
            "000000000102030400000000000000000000000000000000010203ff000000000000000000000000"
        );
        let a = tr_address::from_string(b"2001:db8::").unwrap();
        let b = tr_address::from_string(b"2001:db8::ffff").unwrap();
        assert_eq!(
            hex(&encode_address_range(&a, &b)),
            "0100000020010db80000000000000000000000000100000020010db800000000000000000000ffff"
        );
        assert_eq!(hex(&encode_address_range(&tr_address::new(), &tr_address::new())), "02".to_string() + &"0".repeat(38) + "02" + &"0".repeat(38));
    }

    #[test]
    fn rw08_bin_decode_keeps_raw_bytes() {
        let mut rec = [0u8; 20];
        rec[4..20].copy_from_slice(&[9, 8, 7, 6, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        let v4 = decode_address(&rec);
        assert_eq!(TR_AF_INET, v4.r#type);
        assert_eq!(b"9.8.7.6".to_vec(), v4.display_name__2());
        let mut out = [0u8; 20];
        encode_address(&v4, &mut out);
        assert_eq!(hex(&out), "0000000009080706000000000000000000000000");
        rec[0] = 1;
        let v6 = decode_address(&rec);
        assert_eq!(TR_AF_INET6, v6.r#type);
        encode_address(&v6, &mut out);
        assert_eq!(out, rec);
        rec[0] = 7;
        let odd = decode_address(&rec);
        assert_eq!(tr_address_type(7), odd.r#type);
        let mut out = [0u8; 20];
        encode_address(&odd, &mut out);
        assert_eq!(hex(&out), "07".to_string() + &"0".repeat(38));
        // an unknown type byte is kept whatever the address bytes are
        let mut rec2 = rec;
        rec2[19] ^= 1;
        let odd2 = decode_address(&rec2);
        assert_eq!(odd.r#type, odd2.r#type);
    }
}
