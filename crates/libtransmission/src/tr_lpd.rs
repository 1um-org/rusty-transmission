use crate::*;
//@ upstream: libtransmission/tr-lpd.h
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
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
use crate::ev_loop::evcompat::*;
use crate::timer_ev::FdWatch;
use crate::timer::*;
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/net.h" // for tr_address, tr_port
use crate::net::*;
//|
//| struct event_base;
// [no-equivalent: forward declaration]
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| class TimerMaker;
// [no-equivalent: forward declaration]
//| }
// [no-equivalent: namespace flattened]
//|
//| class tr_lpd
//| {
//| public:
// [no-equivalent: access specifier]
//|     class Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         struct TorrentInfo
//|         {
//|             std::string_view info_hash_str;
// [no-equivalent: field; see struct tr_lpd__Mediator__TorrentInfo below]
//|             tr_torrent_activity activity;
// [no-equivalent: field; see struct tr_lpd__Mediator__TorrentInfo below]
//|             bool allows_lpd;
// [no-equivalent: field; see struct tr_lpd__Mediator__TorrentInfo below]
//|             time_t announce_after;
// [no-equivalent: field; see struct tr_lpd__Mediator__TorrentInfo below]
//|         };
#[derive(Clone, Copy, Debug)]
pub struct tr_lpd__Mediator__TorrentInfo {
    // [gap: stored string_view, now an owned 40-byte copy]
    // [deviation: tr_lpd.018]
    pub info_hash_str: [u8; 40],
    pub activity: tr_torrent_activity,
    pub allows_lpd: bool,
    pub announce_after: i64,
}
//|
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] virtual tr_address bind_address(tr_address_type type) const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_lpd__Mediator below]
//|
//|         [[nodiscard]] virtual tr_port port() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_lpd__Mediator below]
//|
//|         [[nodiscard]] virtual bool allowsLPD() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_lpd__Mediator below]
//|
//|         [[nodiscard]] virtual std::vector<TorrentInfo> torrents() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_lpd__Mediator below]
//|
//|         [[nodiscard]] virtual libtransmission::TimerMaker& timerMaker() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_lpd__Mediator below]
//|
//|         virtual void setNextAnnounceTime(std::string_view info_hash_str, time_t announce_at) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_lpd__Mediator below]
//|
//|         // returns true if info was used
//|         virtual bool onPeerFound(std::string_view info_hash_str, tr_address address, tr_port port) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_lpd__Mediator below]
//|     };
pub trait tr_lpd__Mediator {
    fn bind_address(&self, r#type: tr_address_type) -> tr_address;
    fn port(&self) -> tr_port;
    fn allowsLPD(&self) -> bool;
    fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo>;
    // [deviation: timer.001] RW-19 S5 (RW-17b): `&self` returning `&dyn TimerMaker` (upstream non-const pure virtual)
    fn timerMaker(&self) -> &dyn TimerMaker;
    fn setNextAnnounceTime(&mut self, info_hash_str: &[u8], announce_at: i64);
    fn onPeerFound(&mut self, info_hash_str: &[u8], address: tr_address, port: tr_port) -> bool;
}
//|
//|     virtual ~tr_lpd() = default;
// [no-equivalent: destructor is implicit]
//|     static std::unique_ptr<tr_lpd> create(Mediator& mediator, event_base* event_base);
// [no-equivalent: declaration; definition in source section]
//| };
pub trait tr_lpd {}

//@ upstream: libtransmission/tr-lpd.cc
//| // Except where noted, This file Copyright © Johannes Lieder.
//| // It may be used under the MIT (SPDX: MIT) license.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::time::*;
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint16_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstring>
use libc;
//| #include <ctime> // time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <netinet/in.h> /* sockaddr_in */
// [no-equivalent: already imported]
//| #include <sys/socket.h> /* socket(), bind() */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
// [no-equivalent: already imported]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::fmt::*;
use crate::shim::strings::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/crypto-utils.h" // for tr_rand_obj()
use crate::crypto_utils::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/timer.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-lpd.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/utils.h" // for tr_net_init()
use crate::utils::*;
use std::ffi::c_void;
//| #include "libtransmission/utils-ev.h" // for tr_net_init()
use crate::utils_ev::*;
use crate::sys_net::*;

// [deviation: tr_lpd.200]
// Safe wrappers for the libc and libevent calls this file makes (P6 U13): every call site below used to carry its own unsafe block and
// pointer casts; each wrapper holds the single unsafe call for its function and takes references or slices instead of pointers.
// sendto(sock, buf, buf.len(), 0, to, sizeof(*to)) for a sockaddr_in or sockaddr_in6
fn sys_sendto<T: CPlain>(sock: tr_socket_t, buf: &[u8], to: &T) -> isize {
    // SAFETY: buf is a live slice and to a live reference to a whole sockaddr value of size_of::<T>() bytes; sendto only reads them.
    unsafe { libc::sendto(sock, buf.as_ptr() as *const c_void, buf.len(), 0, to as *const T as *const libc::sockaddr, std::mem::size_of::<T>() as libc::socklen_t) }
}
// the info-hash string of a mediator torrent entry (upstream's string_view field)
fn torrent_info_hash_str(tor: &tr_lpd__Mediator__TorrentInfo) -> &[u8] {
    &tor.info_hash_str
}
// memcpy(&dst, &src, len) of the leading sockaddr bytes of a sockaddr_storage into a sockaddr_in or sockaddr_in6
fn copy_sockaddr<T: CPlain>(dst: &mut T, src: &libc::sockaddr_storage, len: libc::socklen_t) {
    let n = (len as usize).min(std::mem::size_of::<T>()).min(std::mem::size_of::<libc::sockaddr_storage>());
    // SAFETY: src and dst are distinct live references, each valid for n bytes (n is clamped to both sizes); every bit pattern is a valid value of the plain-data struct T.
    unsafe { std::ptr::copy_nonoverlapping(src as *const libc::sockaddr_storage as *const u8, dst as *mut T as *mut u8, n) };
}
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| // Code in this namespace Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only), MIT (SPDX: MIT),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| using ipp_t = std::underlying_type_t<tr_address_type>;
type ipp_t = u8;
//|
//| // opaque value, allowing the sending client to filter out its
//| // own announces if it receives them via multicast loopback
//| auto makeCookie()
//| {
fn makeCookie() -> Vec<u8> {
//|     static auto constexpr Pool = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"sv;
    const Pool: &[u8] = sv!("0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ");
//|
//|     auto buf = tr_rand_obj<std::array<char, 12>>();
    let mut buf = tr_rand_obj::<[u8; 12]>();
//|     for (auto& ch : buf)
//|     {
    for ch in buf.iter_mut() {
//|         ch = Pool[static_cast<unsigned char>(ch) % std::size(Pool)];
        *ch = Pool[((*ch as i32) as usize) % Pool.len()];
//|     }
    }
//|
//|     return std::string{ std::data(buf), std::size(buf) };
    return buf.to_vec();
//| }
}
//|
//| auto constexpr McastSockAddr = std::array{ "239.192.152.143:6771"sv, "[ff15::efc0:988f]:6771"sv };
const McastSockAddr: [&[u8]; 2] = [sv!("239.192.152.143:6771"), sv!("[ff15::efc0:988f]:6771")];
//| static_assert(std::size(McastSockAddr) == NUM_TR_AF_INET_TYPES);
const _: () = assert!(McastSockAddr.len() == NUM_TR_AF_INET_TYPES.0 as usize);
//|
//| /*
//|  * A LSD announce is formatted as follows:
//|  *
//|  * ```
//|  * BT-SEARCH * HTTP/1.1\r\n
//|  * Host: <host>\r\n
//|  * Port: <port>\r\n
//|  * Infohash: <ihash>\r\n
//|  * cookie: <cookie (optional)>\r\n
//|  * \r\n
//|  * \r\n
//|  * ```
//|  *
//|  * An announce may contain multiple, consecutive Infohash headers
//|  * to announce the participation in more than one torrent. This
//|  * may not be supported by older implementations. When sending
//|  * multiple infohashes the packet length should not exceed 1400
//|  * bytes to avoid MTU/fragmentation problems.
//|  */
//| std::string makeAnnounceMsg(
//|     tr_address_type ip_protocol,
//|     std::string_view cookie,
//|     tr_port port,
//|     std::vector<std::string_view> const& info_hash_strings)
//| {
fn makeAnnounceMsg(ip_protocol: tr_address_type, cookie: &[u8], port: tr_port, info_hash_strings: &[&[u8]]) -> Vec<u8> {
//|     TR_ASSERT(tr_address::is_valid(ip_protocol));
    TR_ASSERT!(tr_address::is_valid(ip_protocol));
//|     if (!tr_address::is_valid(ip_protocol))
//|     {
    if !tr_address::is_valid(ip_protocol) {
//|         return {};
        return Vec::new();
//|     }
    }
//|
//|     auto ret = fmt::format(
//|         "BT-SEARCH * HTTP/1.1\r\n"
//|         "Host: {:s}\r\n"
//|         "Port: {:d}\r\n",
//|         McastSockAddr[ip_protocol],
//|         port.host());
    // [deviation: tr_lpd.001]
    let mut ret = bformat!("BT-SEARCH * HTTP/1.1\r\nHost: {}\r\nPort: {}\r\n", B(McastSockAddr[ip_protocol.0 as usize]), port.host());
//|
//|     for (auto const& info_hash : info_hash_strings)
//|     {
    for info_hash in info_hash_strings.iter().copied() {
//|         ret += fmt::format("Infohash: {:s}\r\n", tr_strupper(info_hash));
        // [deviation: tr_lpd.002]
        ret.extend_from_slice(&bformat!("Infohash: {}\r\n", B(&tr_strupper(info_hash))));
//|     }
    }
//|
//|     if (!std::empty(cookie))
//|     {
    if !cookie.is_empty() {
//|         ret += fmt::format("cookie: {:s}\r\n", cookie);
        // [deviation: tr_lpd.003]
        ret.extend_from_slice(&bformat!("cookie: {}\r\n", B(cookie)));
//|     }
    }
//|
//|     return ret + "\r\n\r\n";
    return [ret, b"\r\n\r\n".to_vec()].concat();
//| }
}
//|
//| struct ParsedAnnounce
//| {
//|     int major;
// [no-equivalent: field; see struct ParsedAnnounce below]
//|     int minor;
// [no-equivalent: field; see struct ParsedAnnounce below]
//|     tr_port port;
// [no-equivalent: field; see struct ParsedAnnounce below]
//|     std::vector<std::string_view> info_hash_strings;
// [no-equivalent: field; see struct ParsedAnnounce below]
//|     std::string_view cookie;
// [no-equivalent: field; see struct ParsedAnnounce below]
//| };
#[derive(Clone, Debug)]
struct ParsedAnnounce<'a> {
    major: i32,
    minor: i32,
    port: tr_port,
    // [gap: stored string_view]
    // [deviation: tr_lpd.201]
    info_hash_strings: Vec<&'a [u8]>,
    // [gap: stored string_view]
    cookie: &'a [u8],
}
impl<'a> ParsedAnnounce<'a> {
    pub fn new() -> Self {
        Self {
            major: 0,
            minor: 0,
            port: tr_port::new(),
            info_hash_strings: Vec::new(),
            cookie: &[],
        }
    }
}
impl Default for ParsedAnnounce<'_> {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| std::optional<ParsedAnnounce> parseAnnounceMsg(std::string_view announce)
//| {
fn parseAnnounceMsg(mut announce: &[u8]) -> Option<ParsedAnnounce<'_>> {
//|     static auto constexpr CrLf = "\r\n"sv;
    const CrLf: &[u8] = sv!("\r\n");
//|
//|     auto ret = ParsedAnnounce{};
    let mut ret = ParsedAnnounce::new();
//|
//|     // get major, minor
//|     auto key = "BT-SEARCH * HTTP/"sv;
    let mut key: &[u8] = sv!("BT-SEARCH * HTTP/");
//|     if (auto const pos = announce.find(key); pos != std::string_view::npos)
//|     {
    {
        let pos = sv_find(announce, key);
        if pos != usize::MAX {
//|         // parse `${major}.${minor}`
//|         auto walk = announce.substr(pos + std::size(key));
            let mut walk: &[u8] = &announce[pos.wrapping_add(key.len())..];
//|         if (auto const major = tr_num_parse<int>(walk, &walk); major && tr_strv_starts_with(walk, '.'))
//|         {
            {
                let major = tr_num_parse::<i32>(walk, Some(&mut walk), 10);
                if major.is_some() && tr_strv_starts_with(walk, b'.') {
//|             ret.major = *major;
                    ret.major = major.unwrap();
//|         }
                } else {
//|         else
//|         {
//|             return {};
                    return None;
//|         }
                }
            }
//|
//|         walk.remove_prefix(1); // the '.' between major and minor
            walk = &walk[1..];
//|         if (auto const minor = tr_num_parse<int>(walk, &walk); minor && tr_strv_starts_with(walk, CrLf))
//|         {
            {
                let minor = tr_num_parse::<i32>(walk, Some(&mut walk), 10);
                if minor.is_some() && tr_strv_starts_with__2(walk, CrLf) {
//|             ret.minor = *minor;
                    ret.minor = minor.unwrap();
//|         }
                } else {
//|         else
//|         {
//|             return {};
                    return None;
//|         }
                }
            }
//|     }
        }
    }
//|
//|     key = "Port: "sv;
    key = sv!("Port: ");
//|     if (auto const pos = announce.find(key); pos != std::string_view::npos)
//|     {
    {
        let pos = sv_find(announce, key);
        if pos != usize::MAX {
//|         auto walk = announce.substr(pos + std::size(key));
            let mut walk: &[u8] = &announce[pos.wrapping_add(key.len())..];
//|         if (auto const port = tr_num_parse<uint16_t>(walk, &walk); port && tr_strv_starts_with(walk, CrLf))
//|         {
            {
                let port = tr_num_parse::<u16>(walk, Some(&mut walk), 10);
                if port.is_some() && tr_strv_starts_with__2(walk, CrLf) {
//|             ret.port = tr_port::from_host(*port);
                    ret.port = tr_port::from_host(port.unwrap());
//|         }
                } else {
//|         else
//|         {
//|             return {};
                    return None;
//|         }
                }
            }
//|     }
        }
    }
//|
//|     key = "cookie: "sv;
    key = sv!("cookie: ");
//|     if (auto const pos = announce.find(key); pos != std::string_view::npos)
//|     {
    {
        let pos = sv_find(announce, key);
        if pos != usize::MAX {
//|         auto walk = announce.substr(pos + std::size(key));
            let walk: &[u8] = &announce[pos.wrapping_add(key.len())..];
//|         if (auto const end = walk.find(CrLf); end != std::string_view::npos)
//|         {
            {
                let end = sv_find(walk, CrLf);
                if end != usize::MAX {
//|             ret.cookie = walk.substr(0, end);
                    ret.cookie = &walk[..end];
//|         }
                } else {
//|         else
//|         {
//|             return {};
                    return None;
//|         }
                }
            }
//|     }
        }
    }
//|
//|     key = "Infohash: "sv;
    key = sv!("Infohash: ");
//|     for (;;)
//|     {
    loop {
//|         if (auto const pos = announce.find(key); pos != std::string_view::npos)
//|         {
        {
            let pos = sv_find(announce, key);
            if pos != usize::MAX {
//|             announce.remove_prefix(pos + std::size(key));
                announce = &announce[pos.wrapping_add(key.len())..];
//|         }
            } else {
//|         else
//|         {
//|             break;
                break;
//|         }
            }
        }
//|
//|         if (auto const end = announce.find(CrLf); end != std::string_view::npos)
//|         {
        {
            let end = sv_find(announce, CrLf);
            if end != usize::MAX {
//|             ret.info_hash_strings.push_back(announce.substr(0, end));
                ret.info_hash_strings.push(&announce[..end]);
//|             announce.remove_prefix(end + std::size(CrLf));
                announce = &announce[end.wrapping_add(CrLf.len())..];
//|         }
            } else {
//|         else
//|         {
//|             return {};
                return None;
//|         }
            }
        }
//|     }
    }
//|
//|     return ret;
    return Some(ret);
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| class tr_lpd_impl final : public tr_lpd
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_lpd_impl(Mediator& mediator, struct event_base* event_base)
//|         : mediator_{ mediator }
//|         , announce_timer_{ mediator.timerMaker().create([this]() { announceUpkeep(); }) }
//|         , dos_timer_{ mediator.timerMaker().create([this]() { dosUpkeep(); }) }
//|     {
impl tr_lpd_impl {
    // [deviation: tr_lpd.202] BUG-43a (DHT-UDP-B2): returns the leaked root pointer; the handle (tr_lpd_handle), the timer closures and the event userdata all hold this one pointer; the Box is rebuilt only in the handle's Drop
    pub fn new_raw(mediator: Box<dyn tr_lpd__Mediator>, event_base: *mut event_base) -> *mut Self {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            self_: std::ptr::null_mut(),
            cookie_: makeCookie(),
            // [deviation: tr_lpd.013] [deviation: tr_lpd.204] BUG-43a (DHT-UDP-B3): the object owns its mediator Box, dropped with the object
            mediator_: mediator,
            mcast_sockets_: [TR_BAD_SOCKET; NUM_TR_AF_INET_TYPES.0 as usize],
            events_: std::array::from_fn(|_| None),
            mcast_addr_: CPlain::zeroed(),
            mcast6_addr_: CPlain::zeroed(),
            announce_timer_: None,
            dos_timer_: None,
            messages_received_since_upkeep_: 0,
        }));
        // SAFETY: this_ptr is the box leaked above and stays live until it is returned; the statements below reach the object only through this_ptr, and the object owns its mediator (mediator_, a Box dropped by field drop with the object).
        unsafe {
            (*this_ptr).self_ = this_ptr;
            // [deviation: timer.002] BUG-95: the timer closures must be Send; the pointer travels as a SendPtr (a bare address)
            let this_sp = crate::shim::SendPtr::new(this_ptr);
            (*this_ptr).announce_timer_ = (*this_ptr).mediator().timerMaker().create__2(Box::new(move || {
                // SAFETY: this_ptr outlives the timer that calls this closure; the object is made on the session thread (setSettings) and its timers fire there.
                unsafe { (*this_sp.get()).announceUpkeep() }
            }));
            (*this_ptr).dos_timer_ = (*this_ptr).mediator().timerMaker().create__2(Box::new(move || {
                // SAFETY: this_ptr outlives the timer that calls this closure; made on the session thread, fires there.
                unsafe { (*this_sp.get()).dosUpkeep() }
            }));
//|         if (!init(event_base))
//|         {
//|             return;
            if !(*this_ptr).init(event_base) {
                return this_ptr;
            }
//|         }
//|
//|         announce_timer_->start_repeating(AnnounceInterval);
            (*this_ptr).announce_timer_.as_mut().unwrap().start_repeating(milliseconds::from(Self::AnnounceInterval));
//|         announceUpkeep();
            (*this_ptr).announceUpkeep();
//|         dos_timer_->start_repeating(DosInterval);
            (*this_ptr).dos_timer_.as_mut().unwrap().start_repeating(milliseconds::from(Self::DosInterval));
//|         dosUpkeep();
            (*this_ptr).dosUpkeep();
        }
//|     }
        this_ptr
    } }
//|
//|     tr_lpd_impl(tr_lpd_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_lpd_impl(tr_lpd_impl const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_lpd_impl& operator=(tr_lpd_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_lpd_impl& operator=(tr_lpd_impl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_lpd_impl() override
//|     {
impl Drop for tr_lpd_impl {
    fn drop(&mut self) {
//|         for (auto& event : events_)
//|         {
        for event in self.events_.iter_mut() {
//|             event.reset();
            // [deviation: tr_lpd.012]
            *event = None;
//|         }
        }
//|
//|         for (auto const sock : mcast_sockets_)
//|         {
        for sock in self.mcast_sockets_.iter().copied() {
//|             if (is_valid_socket(sock))
//|             {
            if is_valid_socket(sock) {
//|                 tr_net_close_socket(sock);
                tr_net_close_socket(sock);
//|             }
            }
//|         }
        }
//|
//|         tr_logAddTrace("Done uninitialising Local Peer Discovery");
        // [deviation: tr_lpd.014]
        tr_logAddTrace!(b"Done uninitialising Local Peer Discovery".to_vec());
        // [deviation: tr_lpd.204] BUG-43a (DHT-UDP-B3): the mediator Box is dropped by field drop right after this body (the timers own no mediator state)
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     bool init(struct event_base* event_base)
//|     {
impl tr_lpd_impl {
    // [deviation: tr_lpd.200]
    // The mediator this object owns (upstream's mediator_ reference), for const members.
    fn mediator(&self) -> &dyn tr_lpd__Mediator {
        &*self.mediator_
    }
    // The same mediator for its non-const members.
    fn mediator_mut(&mut self) -> &mut dyn tr_lpd__Mediator {
        &mut *self.mediator_
    }
    fn init(&mut self, event_base: *mut event_base) -> bool {
//|         ipp_t n_success = NUM_TR_AF_INET_TYPES;
        let mut n_success: ipp_t = NUM_TR_AF_INET_TYPES.0;
//|         if (!initImpl<TR_AF_INET>(event_base))
//|         {
        if !(self.initImpl::<{ TR_AF_INET.0 }>(event_base)) {
//|             auto const err = sockerrno;
            let err = sockerrno!();
//|             tr_net_close_socket(mcast_sockets_[TR_AF_INET]);
            tr_net_close_socket(self.mcast_sockets_[TR_AF_INET.0 as usize]);
//|             mcast_sockets_[TR_AF_INET] = TR_BAD_SOCKET;
            self.mcast_sockets_[TR_AF_INET.0 as usize] = TR_BAD_SOCKET;
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't initialize {ip_protocol} LPD: {error} ({error_code})")),
//|                     fmt::arg("ip_protocol", tr_ip_protocol_to_sv(TR_AF_INET)),
//|                     fmt::arg("error", tr_strerror(err)),
//|                     fmt::arg("error_code", err)));
            // [deviation: tr_lpd.004]
            // [deviation: tr_lpd.016]
            tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't initialize {ip_protocol} LPD: {error} ({error_code})"), &[("ip_protocol", &B(tr_ip_protocol_to_sv(TR_AF_INET))), ("error", &B(&strerror_sv(err))), ("error_code", &err)]));
//|             --n_success;
            n_success = n_success.wrapping_sub(1);
//|         }
        }
//|
//|         if (!initImpl<TR_AF_INET6>(event_base))
//|         {
        if !(self.initImpl::<{ TR_AF_INET6.0 }>(event_base)) {
//|             auto const err = sockerrno;
            let err = sockerrno!();
//|             tr_net_close_socket(mcast_sockets_[TR_AF_INET6]);
            tr_net_close_socket(self.mcast_sockets_[TR_AF_INET6.0 as usize]);
//|             mcast_sockets_[TR_AF_INET6] = TR_BAD_SOCKET;
            self.mcast_sockets_[TR_AF_INET6.0 as usize] = TR_BAD_SOCKET;
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't initialize {ip_protocol} LPD: {error} ({error_code})")),
//|                     fmt::arg("ip_protocol", tr_ip_protocol_to_sv(TR_AF_INET6)),
//|                     fmt::arg("error", tr_strerror(err)),
//|                     fmt::arg("error_code", err)));
            // [deviation: tr_lpd.005]
            // [deviation: tr_lpd.016]
            tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't initialize {ip_protocol} LPD: {error} ({error_code})"), &[("ip_protocol", &B(tr_ip_protocol_to_sv(TR_AF_INET6))), ("error", &B(&strerror_sv(err))), ("error_code", &err)]));
//|             --n_success;
            n_success = n_success.wrapping_sub(1);
//|         }
        }
//|
//|         return n_success != 0U;
        return n_success != 0;
//|     }
    } }
//|
//|     /**
//|      * @brief Initializes Local Peer Discovery for this node
//|      *
//|      * For the most part, this means setting up an appropriately configured multicast socket
//|      * and event-based message handling.
//|      */
//|     template<tr_address_type ip_protocol>
//|     bool initImpl(struct event_base* event_base)
//|     {
impl tr_lpd_impl {
    // [gap: enum non-type template parameter; u8 const generic]
    fn initImpl<const ip_protocol: u8>(&mut self, event_base: *mut event_base) -> bool {
//|         auto const opt_on = 1;
        let opt_on: i32 = 1;
//|         auto& sock = mcast_sockets_[ip_protocol];
        let sock = &mut self.mcast_sockets_[ip_protocol as usize];
//|
//|         static_assert(AnnounceScope > 0);
        const _: () = assert!(tr_lpd_impl::AnnounceScope > 0);
//|         static_assert(tr_address::is_valid(ip_protocol));
// [no-equivalent: static_assert]
//|
//|         tr_logAddDebug(fmt::format("Initialising {} Local Peer Discovery", tr_ip_protocol_to_sv(ip_protocol)));
        // [deviation: tr_lpd.006]
        tr_logAddDebug!(bformat!("Initialising {} Local Peer Discovery", B(tr_ip_protocol_to_sv(tr_address_type(ip_protocol)))));
//|
//|         // setup datagram socket
//|         sock = socket(tr_ip_protocol_to_af(ip_protocol), SOCK_DGRAM, 0);
        *sock = sys_socket(tr_ip_protocol_to_af(tr_address_type(ip_protocol)));
//|
//|         if (!is_valid_socket(sock))
//|         {
        if !is_valid_socket(*sock) {
//|             return false;
            return false;
//|         }
        }
//|
//|         if (evutil_make_socket_nonblocking(sock) == -1)
//|         {
        if sys_make_socket_nonblocking(*sock) == -1 {
//|             return false;
            return false;
//|         }
        }
//|
//|         if (setsockopt(sock, SOL_SOCKET, SO_REUSEADDR, reinterpret_cast<char const*>(&opt_on), sizeof(opt_on)) == -1)
//|         {
        if sys_setsockopt(*sock, libc::SOL_SOCKET, libc::SO_REUSEADDR, &opt_on) == -1 {
//|             return false;
            return false;
//|         }
        }
//|
//| #if HAVE_SO_REUSEPORT
// [no-equivalent: preprocessor directive]
//|         if (setsockopt(sock, SOL_SOCKET, SO_REUSEPORT, reinterpret_cast<char const*>(&opt_on), sizeof(opt_on)) == -1)
//|         {
        if sys_setsockopt(*sock, libc::SOL_SOCKET, libc::SO_REUSEPORT, &opt_on) == -1 {
//|             return false;
            return false;
//|         }
        }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|         if constexpr (ip_protocol == TR_AF_INET6)
//|         {
        // [deviation: tr_lpd.017] a plain `if` on the const parameter replaces the `if constexpr` glue
        if ip_protocol == TR_AF_INET6.0 {
            if tr_make_listen_socket_ipv6only(*sock) == -1 {
                return false;
            }
        }
//|             // must be done before binding on Linux
//|             if (tr_make_listen_socket_ipv6only(sock) == -1)
//|             {
//|                 return false;
//|             }
//|         }
//|
//|         auto const mcast_sockaddr = tr_socket_address::from_string(McastSockAddr[ip_protocol]);
        let mcast_sockaddr = tr_socket_address::from_string(McastSockAddr[ip_protocol as usize]);
//|         TR_ASSERT(mcast_sockaddr);
        TR_ASSERT!(mcast_sockaddr.is_some());
//|         auto const [mcast_ss, mcast_sslen] = mcast_sockaddr->to_sockaddr();
        let (mcast_ss, mcast_sslen) = mcast_sockaddr.as_ref().unwrap().to_sockaddr__2();
//|
//|         auto const [bind_ss, bind_sslen] = tr_socket_address::to_sockaddr(tr_address::any(ip_protocol), mcast_sockaddr->port());
        let (bind_ss, bind_sslen) = tr_socket_address::to_sockaddr(&tr_address::any(tr_address_type(ip_protocol)), mcast_sockaddr.as_ref().unwrap().port());
//|         if (bind(sock, reinterpret_cast<sockaddr const*>(&bind_ss), bind_sslen) == -1)
//|         {
        if sys_bind(*sock, &bind_ss, bind_sslen) == -1 {
//|             return false;
            return false;
//|         }
        }
//|
//|         if constexpr (ip_protocol == TR_AF_INET)
//|         {
        // [deviation: tr_lpd.017]
        let joined = if ip_protocol == TR_AF_INET.0 { join_ipv4_group(*sock, self, opt_on, &mcast_ss, mcast_sslen) } else { join_ipv6_group(*sock, self, opt_on, &mcast_ss, mcast_sslen) };
        if !joined {
            return false;
        }
//|             std::memcpy(&mcast_addr_, &mcast_ss, mcast_sslen);
//|
//|             // we want to join that LPD multicast group
//|             struct ip_mreq mcast_req = {};
//|             mcast_req.imr_multiaddr = mcast_addr_.sin_addr;
//|             mcast_req.imr_interface = mediator_.bind_address(ip_protocol).addr.addr4;
//|
//|             if (setsockopt(sock, IPPROTO_IP, IP_ADD_MEMBERSHIP, reinterpret_cast<char const*>(&mcast_req), sizeof(mcast_req)) ==
//|                 -1)
//|             {
//|                 return false;
//|             }
//|
//|             // configure outbound multicast TTL
//|             if (setsockopt(
//|                     sock,
//|                     IPPROTO_IP,
//|                     IP_MULTICAST_TTL,
//|                     reinterpret_cast<char const*>(&AnnounceScope),
//|                     sizeof(AnnounceScope)) == -1)
//|             {
//|                 return false;
//|             }
//|
//|             if (setsockopt(
//|                     sock,
//|                     IPPROTO_IP,
//|                     IP_MULTICAST_IF,
//|                     reinterpret_cast<char const*>(&mcast_req.imr_interface),
//|                     sizeof(mcast_req.imr_interface)) == -1)
//|             {
//|                 return false;
//|             }
//|
//|             // needed to announce to BT clients on the same interface
//|             if (setsockopt(sock, IPPROTO_IP, IP_MULTICAST_LOOP, reinterpret_cast<char const*>(&opt_on), sizeof(opt_on)) == -1)
//|             {
//|                 return false;
//|             }
//|         }
//|         else // TR_AF_INET6
//|         {
//|             std::memcpy(&mcast6_addr_, &mcast_ss, mcast_sslen);
//|
//|             // we want to join that LPD multicast group
//|             struct ipv6_mreq mcast_req = {};
//|             mcast_req.ipv6mr_multiaddr = mcast6_addr_.sin6_addr;
//|             mcast_req.ipv6mr_interface = mediator_.bind_address(ip_protocol).to_interface_index().value_or(0);
//|
//|             if (setsockopt(sock, IPPROTO_IPV6, IPV6_JOIN_GROUP, reinterpret_cast<char const*>(&mcast_req), sizeof(mcast_req)) ==
//|                 -1)
//|             {
//|                 return false;
//|             }
//|
//|             // configure outbound multicast TTL
//|             if (setsockopt(
//|                     sock,
//|                     IPPROTO_IPV6,
//|                     IPV6_MULTICAST_HOPS,
//|                     reinterpret_cast<char const*>(&AnnounceScope),
//|                     sizeof(AnnounceScope)) == -1)
//|             {
//|                 return false;
//|             }
//|
//|             if (setsockopt(
//|                     sock,
//|                     IPPROTO_IPV6,
//|                     IPV6_MULTICAST_IF,
//|                     reinterpret_cast<char const*>(&mcast_req.ipv6mr_interface),
//|                     sizeof(mcast_req.ipv6mr_interface)) == -1)
//|             {
//|                 return false;
//|             }
//|
//|             // needed to announce to BT clients on the same interface
//|             if (setsockopt(sock, IPPROTO_IPV6, IPV6_MULTICAST_LOOP, reinterpret_cast<char const*>(&opt_on), sizeof(opt_on)) ==
//|                 -1)
//|             {
//|                 return false;
//|             }
//|         }
//|
//|         events_[ip_protocol].reset(event_new(event_base, sock, EV_READ | EV_PERSIST, event_callback<ip_protocol>, this));
//|         event_add(events_[ip_protocol].get(), nullptr);
        // [deviation: tr_lpd.017]
        // RW-31b: the socket is watched through the mio bridge of event_base (FdWatch) instead of a libevent event; the callback receives this object as user data, which outlives the watch (the watch is dropped first in Drop). A failed registration leaves the socket unwatched, as an ignored event_add failure did.
        // RW-31f S4b (RS-12): the closure calls onCanRead(ip_protocol) on this object directly; event_callback<ip_protocol> (an extern "C" trampoline taking void* user data and the event type) is gone, see below.
        let this_addr = self.self_ as usize;
        // SAFETY: this_addr is this object (self_), which outlives the watch: events_ is cleared first in Drop, which waits for a running callback. The closure runs on the loop thread of event_base and takes the same &mut access to this object as upstream's event_callback did (static_cast of vself, then onCanRead).
        self.events_[ip_protocol as usize] = FdWatch::new(event_base, self.mcast_sockets_[ip_protocol as usize], Box::new(move |_fd| unsafe { (*(this_addr as *mut tr_lpd_impl)).onCanRead(tr_address_type(ip_protocol)) }));
//|
//|         tr_logAddDebug(fmt::format("{} Local Peer Discovery initialised", tr_ip_protocol_to_sv(ip_protocol)));
        // [deviation: tr_lpd.007]
        tr_logAddDebug!(bformat!("{} Local Peer Discovery initialised", B(tr_ip_protocol_to_sv(tr_address_type(ip_protocol)))));
//|
//|         return true;
        return true;
//|     }
    } }

// [deviation: tr_lpd.017] the two blocks of initImpl's `if constexpr (ip_protocol == TR_AF_INET) ... else ...` as functions; they return false where the upstream block returns false. The `//|` lines of the blocks stay in initImpl.
fn join_ipv4_group(sock: tr_socket_t, this: &mut tr_lpd_impl, opt_on: i32, mcast_ss: &libc::sockaddr_storage, mcast_sslen: libc::socklen_t) -> bool {
    copy_sockaddr(&mut this.mcast_addr_, mcast_ss, mcast_sslen);
    let mut mcast_req: libc::ip_mreq = CPlain::zeroed();
    mcast_req.imr_multiaddr = this.mcast_addr_.sin_addr;
    // [deviation: tr_lpd.205]
    mcast_req.imr_interface = this.mediator().bind_address(TR_AF_INET).v4_in_addr().unwrap_or(libc::in_addr { s_addr: 0 });
    if sys_setsockopt(sock, libc::IPPROTO_IP, libc::IP_ADD_MEMBERSHIP, &mcast_req) == -1 {
        return false;
    }
    if sys_setsockopt(sock, libc::IPPROTO_IP, libc::IP_MULTICAST_TTL, &tr_lpd_impl::AnnounceScope) == -1 {
        return false;
    }
    if sys_setsockopt(sock, libc::IPPROTO_IP, libc::IP_MULTICAST_IF, &mcast_req.imr_interface) == -1 {
        return false;
    }
    if sys_setsockopt(sock, libc::IPPROTO_IP, libc::IP_MULTICAST_LOOP, &opt_on) == -1 {
        return false;
    }
    true
}
fn join_ipv6_group(sock: tr_socket_t, this: &mut tr_lpd_impl, opt_on: i32, mcast_ss: &libc::sockaddr_storage, mcast_sslen: libc::socklen_t) -> bool {
    copy_sockaddr(&mut this.mcast6_addr_, mcast_ss, mcast_sslen);
    let mut mcast_req: libc::ipv6_mreq = CPlain::zeroed();
    mcast_req.ipv6mr_multiaddr = this.mcast6_addr_.sin6_addr;
    mcast_req.ipv6mr_interface = this.mediator().bind_address(TR_AF_INET6).to_interface_index().unwrap_or(0);
    // [deviation: tr_lpd.011]
    if sys_setsockopt(sock, libc::IPPROTO_IPV6, libc::IPV6_ADD_MEMBERSHIP, &mcast_req) == -1 {
        return false;
    }
    if sys_setsockopt(sock, libc::IPPROTO_IPV6, libc::IPV6_MULTICAST_HOPS, &tr_lpd_impl::AnnounceScope) == -1 {
        return false;
    }
    if sys_setsockopt(sock, libc::IPPROTO_IPV6, libc::IPV6_MULTICAST_IF, &mcast_req.ipv6mr_interface) == -1 {
        return false;
    }
    if sys_setsockopt(sock, libc::IPPROTO_IPV6, libc::IPV6_MULTICAST_LOOP, &opt_on) == -1 {
        return false;
    }
    true
}
//|
//|     /**
//|     * @brief Processing of timeout notifications and incoming data on the socket
//|     * @note maximum rate of read events is limited according to @a lpd_maxAnnounceCap
//|     * @see DoS */
//|     template<tr_address_type ip_protocol>
//|     static void event_callback(evutil_socket_t /*s*/, short type, void* vself)
//|     {
//|         if ((type & EV_READ) != 0)
//|         {
//|             static_cast<tr_lpd_impl*>(vself)->onCanRead(ip_protocol);
//|         }
//|     }
// [deviation: tr_lpd.017]
// RW-31f S4b (RS-12): no trampoline. The FdWatch closure registered in initImpl calls onCanRead(ip_protocol) on this
// object itself: the FdWatch only reports reads, so the `type & EV_READ` test is always true and has no counterpart,
// and the object comes typed from the closure instead of a void* user-data cast.
//|
//|     void onCanRead(tr_address_type ip_protocol)
//|     {
impl tr_lpd_impl {
    fn onCanRead(&mut self, ip_protocol: tr_address_type) {
//|         TR_ASSERT(tr_address::is_valid(ip_protocol));
        TR_ASSERT!(tr_address::is_valid(ip_protocol));
//|         if (!tr_address::is_valid(ip_protocol))
//|         {
        if !tr_address::is_valid(ip_protocol) {
//|             return;
            return;
//|         }
        }
//|
//|         if (!mediator_.allowsLPD())
//|         {
        if !self.mediator().allowsLPD() {
//|             return;
            return;
//|         }
        }
//|
//|         // process announcement from foreign peer
//|         struct sockaddr_storage foreign_addr = {};
        let mut foreign_addr: libc::sockaddr_storage = CPlain::zeroed();
//|         auto addr_len = socklen_t{ sizeof(foreign_addr) };
        let mut addr_len: libc::socklen_t = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
//|         auto foreign_msg = std::array<char, MaxDatagramLength>{};
        let mut foreign_msg = [0u8; Self::MaxDatagramLength];
//|         auto const res = recvfrom(
//|             mcast_sockets_[ip_protocol],
//|             std::data(foreign_msg),
//|             MaxDatagramLength,
//|             0,
//|             reinterpret_cast<sockaddr*>(&foreign_addr),
//|             &addr_len);
        // [deviation: tr_lpd.015]
        let res = sys_recvfrom(self.mcast_sockets_[ip_protocol.0 as usize], &mut foreign_msg, &mut foreign_addr, &mut addr_len);
//|
//|         // If we couldn't read it, discard it
//|         if (res < 1)
//|         {
        if res < 1 {
//|             return;
            return;
//|         }
        }
//|         TR_ASSERT(tr_af_to_ip_protocol(foreign_addr.ss_family) == ip_protocol);
        TR_ASSERT!(tr_af_to_ip_protocol(foreign_addr.ss_family as i32) == ip_protocol);
//|
//|         // If it doesn't look like a BEP14 message, discard it
//|         auto const msg = std::string_view{ std::data(foreign_msg), static_cast<size_t>(res) };
        let msg: &[u8] = &foreign_msg[..res as usize];
//|         if (static auto constexpr SearchKey = "BT-SEARCH * HTTP/"sv; msg.find(SearchKey) == std::string_view::npos)
//|         {
        {
            const SearchKey: &[u8] = sv!("BT-SEARCH * HTTP/");
            if sv_find(msg, SearchKey) == usize::MAX {
//|             return;
                return;
//|         }
            }
        }
//|
//|         // If we're receiving too many, discard it
//|         if (++messages_received_since_upkeep_ > MaxIncomingPerUpkeep)
//|         {
        {
            self.messages_received_since_upkeep_ = self.messages_received_since_upkeep_.wrapping_add(1);
            if self.messages_received_since_upkeep_ > Self::MaxIncomingPerUpkeep as usize {
//|             return;
                return;
//|         }
            } }
//|
//|         // If it's an invalid message or the wrong protocol version, discard it.
//|         // Note this comes *after* incrementing the count since there is some
//|         // small CPU overhead in parsing, so don't do it for *every* message
//|         auto const parsed = parseAnnounceMsg(msg);
        let parsed = parseAnnounceMsg(msg);
//|         if (!parsed || parsed->major != 1 || parsed->minor < 1 || parsed->cookie == cookie_)
//|         {
        if parsed.is_none() || parsed.as_ref().unwrap().major != 1 || parsed.as_ref().unwrap().minor < 1 || parsed.as_ref().unwrap().cookie == self.cookie_.as_slice() {
//|             tr_logAddTrace("Discarded invalid multicast message");
            // [deviation: tr_lpd.014]
            tr_logAddTrace!(b"Discarded invalid multicast message".to_vec());
//|             return;
            return;
//|         }
        }
//|
//|         auto peer_sockaddr = tr_socket_address::from_sockaddr(reinterpret_cast<sockaddr*>(&foreign_addr));
        // [deviation: net.024]
        let peer_sockaddr = address_of_storage(&foreign_addr);
//|         if (!peer_sockaddr)
//|         {
        if peer_sockaddr.is_none() {
//|             return;
            return;
//|         }
        }
//|         for (auto const& hash_string : parsed->info_hash_strings)
//|         {
        for hash_string in parsed.as_ref().unwrap().info_hash_strings.iter().copied() {
//|             if (!mediator_.onPeerFound(hash_string, peer_sockaddr->address(), parsed->port))
//|             {
            if !self.mediator_mut().onPeerFound(hash_string, *peer_sockaddr.as_ref().unwrap().address(), parsed.as_ref().unwrap().port) {
//|                 tr_logAddDebug(fmt::format("Cannot serve torrent #{:s}", hash_string));
                // [deviation: tr_lpd.008]
                tr_logAddDebug!(bformat!("Cannot serve torrent #{}", B(hash_string)));
//|             }
            }
//|         }
        }
//|     }
    } }
// [deviation: tr_lpd.206] the TorrentComparator of announceUpkeep as one sort on the key (activity, announce_after)
pub(crate) fn sort_torrents_for_announce(torrents: &mut [tr_lpd__Mediator__TorrentInfo]) {
    torrents.sort_unstable_by_key(|t| (t.activity, t.announce_after));
}

//|
//|     void announceUpkeep()
//|     {
impl tr_lpd_impl {
    fn announceUpkeep(&mut self) {
//|         if (!mediator_.allowsLPD())
//|         {
        if !self.mediator().allowsLPD() {
//|             return;
            return;
//|         }
        }
//|
//|         auto torrents = mediator_.torrents();
        let mut torrents = self.mediator().torrents();
//|
//|         // remove torrents that don't need to be announced
//|         auto const now = tr_time();
        let now = tr_time();
//|         auto const needs_announce = [&now](auto& info)
//|         {
        let needs_announce = |info: &tr_lpd__Mediator__TorrentInfo| -> bool {
//|             return info.allows_lpd && (info.activity == TR_STATUS_DOWNLOAD || info.activity == TR_STATUS_SEED) &&
//|                 info.announce_after < now;
            return info.allows_lpd && (info.activity == TR_STATUS_DOWNLOAD || info.activity == TR_STATUS_SEED) && info.announce_after < now;
//|         };
        };
//|         torrents.erase(
//|             std::remove_if(std::begin(torrents), std::end(torrents), std::not_fn(needs_announce)),
//|             std::end(torrents));
        torrents.retain(|info| needs_announce(info));
//|
//|         if (std::empty(torrents))
//|         {
        if torrents.is_empty() {
//|             return;
            return;
//|         }
        }
//|
//|         // prioritize the remaining torrents
//|         static auto constexpr TorrentComparator = [](auto const& a, auto const& b)
//|         {
//|             if (a.activity != b.activity)
//|             {
//|                 return a.activity < b.activity;
//|             }
//|
//|             if (a.announce_after != b.announce_after)
//|             {
//|                 return a.announce_after < b.announce_after;
//|             }
//|             return false;
//|         };
//|         std::sort(std::begin(torrents), std::end(torrents), TorrentComparator);
        // [deviation: tr_lpd.206] the comparator is the key (activity, announce_after): the same strict weak order
        sort_torrents_for_announce(&mut torrents);
//|
//|         auto const next_announce_after = now + TorrentAnnounceIntervalSec;
        let next_announce_after = now + Self::TorrentAnnounceIntervalSec;
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        // [deviation: tr_lpd.207] a `for` over the families with `continue` replaces the `while` plus labelled block
        {
            for ipp in 0..NUM_TR_AF_INET_TYPES.0 {
                {
//|             auto const ip_protocol = static_cast<tr_address_type>(ipp);
                    let ip_protocol = tr_address_type(ipp);
//|
//|             // cram in as many as will fit in a message
//|             auto const baseline_size = std::size(makeAnnounceMsg(ip_protocol, cookie_, mediator_.port(), {}));
                    let baseline_size = makeAnnounceMsg(ip_protocol, &self.cookie_, self.mediator().port(), &[]).len();
//|             auto const size_with_one = std::size(
//|                 makeAnnounceMsg(ip_protocol, cookie_, mediator_.port(), { torrents.front().info_hash_str }));
                    let size_with_one = makeAnnounceMsg(ip_protocol, &self.cookie_, self.mediator().port(), &[torrent_info_hash_str(&torrents[0])]).len();
//|             auto const size_per_hash = size_with_one - baseline_size;
                    let size_per_hash = size_with_one.wrapping_sub(baseline_size);
//|             auto const max_torrents_per_announce = (MaxDatagramLength - baseline_size) / size_per_hash;
                    let max_torrents_per_announce = (Self::MaxDatagramLength.wrapping_sub(baseline_size)) / size_per_hash;
//|             auto const torrents_this_announce = std::min(std::size(torrents), max_torrents_per_announce);
                    let torrents_this_announce = std::cmp::min(torrents.len(), max_torrents_per_announce);
//|             auto info_hash_strings = std::vector<std::string_view>{};
                    let mut info_hash_strings: Vec<&[u8]> = Vec::new();
//|             info_hash_strings.reserve(torrents_this_announce);
                    info_hash_strings.reserve(torrents_this_announce);
//|             std::transform(
//|                 std::begin(torrents),
//|                 std::begin(torrents) + torrents_this_announce,
//|                 std::back_inserter(info_hash_strings),
//|                 [](auto const& tor) { return tor.info_hash_str; });
                    // [deviation: tr_lpd.016]
                    info_hash_strings.extend(torrents[..torrents_this_announce].iter().map(torrent_info_hash_str));
//|
//|             if (!sendAnnounce(static_cast<tr_address_type>(ipp), info_hash_strings))
//|             {
                    if !self.sendAnnounce(tr_address_type(ipp), &info_hash_strings) {
//|                 continue;
                        continue;
//|             }
                    }
//|
//|             for (auto const& info_hash_string : info_hash_strings)
//|             {
                    for info_hash_string in info_hash_strings.iter().copied() {
//|                 mediator_.setNextAnnounceTime(info_hash_string, next_announce_after);
                        self.mediator_mut().setNextAnnounceTime(info_hash_string, next_announce_after);
//|             }
                    }
//|         }
                }
            }
        }
//|     }
    } }
//|
//|     void dosUpkeep()
//|     {
impl tr_lpd_impl {
    fn dosUpkeep(&mut self) {
//|         if (messages_received_since_upkeep_ > MaxIncomingPerUpkeep)
//|         {
        if self.messages_received_since_upkeep_ > Self::MaxIncomingPerUpkeep as usize {
//|             tr_logAddTrace(
//|                 fmt::format(
//|                     "Dropped {} announces in the last interval (max. {} allowed)",
//|                     messages_received_since_upkeep_ - MaxIncomingPerUpkeep,
//|                     MaxIncomingPerUpkeep));
            // [deviation: tr_lpd.009]
            tr_logAddTrace!(bformat!("Dropped {} announces in the last interval (max. {} allowed)", self.messages_received_since_upkeep_.wrapping_sub(Self::MaxIncomingPerUpkeep as usize), Self::MaxIncomingPerUpkeep));
//|         }
        }
//|
//|         messages_received_since_upkeep_ = 0;
        self.messages_received_since_upkeep_ = 0;
//|     }
    } }
//|
//|     /**
//|      * @brief Announce the given torrent on the local network
//|      *
//|      * @return Returns a success flag
//|      *
//|      * Send a query for torrent t out to the LPD multicast group (or the LAN, for that
//|      * matter). A listening client on the same network might react by adding us to his
//|      * peer pool for torrent t.
//|      */
//|     bool sendAnnounce(tr_address_type ip_protocol, std::vector<std::string_view> const& info_hash_strings)
//|     {
impl tr_lpd_impl {
    fn sendAnnounce(&mut self, ip_protocol: tr_address_type, info_hash_strings: &[&[u8]]) -> bool {
//|         TR_ASSERT(tr_address::is_valid(ip_protocol));
        TR_ASSERT!(tr_address::is_valid(ip_protocol));
//|         if (!tr_address::is_valid(ip_protocol))
//|         {
        if !tr_address::is_valid(ip_protocol) {
//|             return false;
            return false;
//|         }
        }
//|
//|         if (!is_valid_socket(mcast_sockets_[ip_protocol]))
//|         {
        // [deviation: tr_lpd.015]
        if !is_valid_socket(self.mcast_sockets_[ip_protocol.0 as usize]) {
//|             return true;
            return true;
//|         }
        }
//|
//|         auto const announce = makeAnnounceMsg(ip_protocol, cookie_, mediator_.port(), info_hash_strings);
        let announce = makeAnnounceMsg(ip_protocol, &self.cookie_, self.mediator().port(), info_hash_strings);
//|         TR_ASSERT(std::size(announce) <= MaxDatagramLength);
        TR_ASSERT!(announce.len() <= Self::MaxDatagramLength);
//|         auto const res = sendto(
//|             mcast_sockets_[ip_protocol],
//|             std::data(announce),
//|             std::size(announce),
//|             0,
//|             ip_protocol == TR_AF_INET ? reinterpret_cast<sockaddr const*>(&mcast_addr_) :
//|                                         reinterpret_cast<sockaddr const*>(&mcast6_addr_),
//|             ip_protocol == TR_AF_INET ? sizeof(mcast_addr_) : sizeof(mcast6_addr_));
        // [deviation: tr_lpd.015]
        let sock = self.mcast_sockets_[ip_protocol.0 as usize];
        let res = if ip_protocol == TR_AF_INET { sys_sendto(sock, &announce, &self.mcast_addr_) } else { sys_sendto(sock, &announce, &self.mcast6_addr_) };
//|         return res == static_cast<int>(std::size(announce));
        return res == announce.len() as i32 as isize;
//|     }
    } }
//|
//|     std::string const cookie_ = makeCookie();
// [no-equivalent: field; see struct tr_lpd_impl below]
//|     Mediator& mediator_;
// [no-equivalent: field; see struct tr_lpd_impl below]
//|     std::array<tr_socket_t, NUM_TR_AF_INET_TYPES> mcast_sockets_ = { TR_BAD_SOCKET, TR_BAD_SOCKET }; // multicast sockets
// [no-equivalent: field; see struct tr_lpd_impl below]
//|     std::array<libtransmission::evhelpers::event_unique_ptr, NUM_TR_AF_INET_TYPES> events_;
// [no-equivalent: field; see struct tr_lpd_impl below]
//|
//|     static auto constexpr MaxDatagramLength = size_t{ 1400 };
impl tr_lpd_impl {
    const MaxDatagramLength: usize = 1400;
}
//|     sockaddr_in mcast_addr_ = {}; // initialized from the above constants in init()
// [no-equivalent: field; see struct tr_lpd_impl below]
//|     sockaddr_in6 mcast6_addr_ = {}; // initialized from the above constants in init()
// [no-equivalent: field; see struct tr_lpd_impl below]
//|
//|     // BEP14: "To avoid causing multicast storms on large networks a
//|     // client should send no more than 1 announce per minute."
//|     static auto constexpr AnnounceInterval = 1min;
impl tr_lpd_impl {
    const AnnounceInterval: minutes = minutes(1);
}
//|     std::unique_ptr<libtransmission::Timer> announce_timer_;
// [no-equivalent: field; see struct tr_lpd_impl below]
//|
//|     // Flood Protection:
//|     // To protect against message flooding, stop processing search messages
//|     // after processing N per upkeep. If we hit that limit, we're either
//|     // in a *very* crowded multicast group or a hostile host is sending us
//|     // bogus data. Better to drop a few packets than get DoS'ed.
//|     static auto constexpr DosInterval = 5s;
impl tr_lpd_impl {
    const DosInterval: seconds = seconds(5);
}
//|     std::unique_ptr<libtransmission::Timer> dos_timer_;
// [no-equivalent: field; see struct tr_lpd_impl below]
//|     static auto constexpr MaxIncomingPerSecond = 10;
impl tr_lpd_impl {
    const MaxIncomingPerSecond: i32 = 10;
}
//|     static auto constexpr MaxIncomingPerUpkeep = std::chrono::duration_cast<std::chrono::seconds>(DosInterval).count() *
//|         MaxIncomingPerSecond;
impl tr_lpd_impl {
    // [gap: duration_cast of DosInterval in a constant; shim::duration_cast is generic and not const-callable on stable (D-072(2)); the 5 s of DosInterval is written out and must be re-derived if DosInterval changes; shim follow-up: non-generic const fn for seconds]
    const MaxIncomingPerUpkeep: i64 = 5 * (Self::MaxIncomingPerSecond as i64);
}
//|     size_t messages_received_since_upkeep_ = 0U; // throw away messages after this number exceeds MaxIncomingPerUpkeep
// [no-equivalent: field; see struct tr_lpd_impl below]
//|
//|     static auto constexpr TorrentAnnounceIntervalSec = time_t{ 240U }; // how frequently to reannounce the same torrent
impl tr_lpd_impl {
    const TorrentAnnounceIntervalSec: i64 = 240;
}
//|     static auto constexpr TtlSameSubnet = 1;
impl tr_lpd_impl {
    const TtlSameSubnet: i32 = 1;
}
//|     static auto constexpr AnnounceScope = int{ TtlSameSubnet }; // the maximum scope for LPD datagrams
impl tr_lpd_impl {
    const AnnounceScope: i32 = Self::TtlSameSubnet;
}
//| };
pub struct tr_lpd_impl {
    // INVARIANT: the Box::into_raw root of this object; freed only by tr_lpd_handle::drop; timers and the FdWatch are fields of this object.
    self_: *mut tr_lpd_impl,
    cookie_: Vec<u8>,
    // INVARIANT: mediator_ is declared before announce_timer_/dos_timer_ and the FdWatch events, so it drops first; safe only because the drop runs on the session (loop) thread, where no timer or watch callback can be in flight (session.rs closeImplPart1 `lpd_ = None`). Upstream declares the timers last. Do not move this drop off the loop thread.
    mediator_: Box<dyn tr_lpd__Mediator>,
    mcast_sockets_: [tr_socket_t; NUM_TR_AF_INET_TYPES.0 as usize],
    events_: [Option<FdWatch>; NUM_TR_AF_INET_TYPES.0 as usize],
    mcast_addr_: libc::sockaddr_in,
    mcast6_addr_: libc::sockaddr_in6,
    announce_timer_: Option<Box<dyn Timer>>,
    dos_timer_: Option<Box<dyn Timer>>,
    messages_received_since_upkeep_: usize,
}
// [deviation: tr_lpd.202] BUG-43a (DHT-UDP-B2): the owner-side handle holds only the raw root pointer
pub struct tr_lpd_handle {
    root: *mut tr_lpd_impl,
}
impl Drop for tr_lpd_handle {
    fn drop(&mut self) {
        // SAFETY: root came from Box::into_raw in tr_lpd_impl::new_raw and is reclaimed exactly once, here.
        unsafe { drop(Box::from_raw(self.root)) }
    }
}
impl tr_lpd for tr_lpd_handle {}
impl tr_lpd for tr_lpd_impl {}
//|
//| std::unique_ptr<tr_lpd> tr_lpd::create(Mediator& mediator, struct event_base* event_base)
//| {
impl dyn tr_lpd {
    // [deviation: tr_lpd.204] BUG-43a (DHT-UDP-B3): the mediator is moved into the object
    pub fn create(mediator: Box<dyn tr_lpd__Mediator>, event_base: *mut event_base) -> Option<Box<dyn tr_lpd>> {
//|     return std::make_unique<tr_lpd_impl>(mediator, event_base);
        return Some(Box::new(tr_lpd_handle { root: tr_lpd_impl::new_raw(mediator, event_base) }));
//| }
    } }

// Tests for the P6 U13 refactor: the safe wrappers around the libc calls and the borrowed ParsedAnnounce.
#[cfg(test)]
mod p6_u13_tests {
    use super::*;
    use std::net::UdpSocket;
    use std::os::fd::AsRawFd;

    fn loopback_v4(port: u16) -> libc::sockaddr_in {
        let mut a: libc::sockaddr_in = CPlain::zeroed();
        a.sin_family = libc::AF_INET as libc::sa_family_t;
        a.sin_port = port.to_be();
        a.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
        a
    }

    #[test]
    fn announce_message_round_trips_through_borrowed_parse() {
        let h1: &[u8] = b"0123456789abcdef0123456789abcdef01234567";
        let h2: &[u8] = b"fedcba9876543210fedcba9876543210fedcba98";
        let msg = makeAnnounceMsg(TR_AF_INET, b"cookie123456", tr_port::from_host(51413), &vec![h1, h2]);
        let parsed = parseAnnounceMsg(&msg).unwrap();
        assert_eq!((parsed.major, parsed.minor), (1, 1));
        assert_eq!(parsed.port.host(), 51413);
        assert_eq!(parsed.cookie, b"cookie123456");
        assert_eq!(parsed.info_hash_strings, vec![tr_strupper(h1), tr_strupper(h2)]);
    }

    #[test]
    fn parse_rejects_truncated_and_accepts_empty_cookie() {
        assert!(parseAnnounceMsg(b"BT-SEARCH * HTTP/1.1\r\nPort: 6881\r\nInfohash: ABCD").is_none());
        assert!(parseAnnounceMsg(b"BT-SEARCH * HTTP/x\r\n").is_none());
        let p = parseAnnounceMsg(b"BT-SEARCH * HTTP/1.1\r\nHost: h\r\nPort: 6881\r\n\r\n\r\n").unwrap();
        assert!(p.cookie.is_empty());
        assert!(p.info_hash_strings.is_empty());
        assert_eq!(p.port.host(), 6881);
    }

    #[test]
    fn sys_sendto_delivers_a_datagram_to_a_sockaddr_in() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let to = loopback_v4(rx.local_addr().unwrap().port());
        let sock = sys_socket(libc::AF_INET);
        assert!(is_valid_socket(sock));
        assert_eq!(sys_sendto(sock, b"hello lpd", &to), 9);
        let mut buf = [0u8; 32];
        let (n, _) = rx.recv_from(&mut buf).unwrap();
        assert_eq!(&buf[..n], b"hello lpd");
        tr_net_close_socket(sock);
    }

    #[test]
    fn sys_recvfrom_fills_the_buffer_and_the_source_address() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        tx.send_to(b"abc", rx.local_addr().unwrap()).unwrap();
        let mut buf = [0u8; 16];
        let mut from: libc::sockaddr_storage = CPlain::zeroed();
        let mut len = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
        let n = sys_recvfrom(rx.as_raw_fd(), &mut buf, &mut from, &mut len);
        assert_eq!(n, 3);
        assert_eq!(&buf[..3], b"abc");
        assert_eq!(from.ss_family as i32, libc::AF_INET);
        let a = address_of_storage(&from).unwrap();
        assert_eq!(a.port().host(), tx.local_addr().unwrap().port());
    }

    #[test]
    fn sys_setsockopt_and_bind_work_on_a_fresh_socket() {
        let sock = sys_socket(libc::AF_INET);
        assert!(is_valid_socket(sock));
        let on: i32 = 1;
        assert_eq!(sys_setsockopt(sock, libc::SOL_SOCKET, libc::SO_REUSEADDR, &on), 0);
        assert_eq!(sys_make_socket_nonblocking(sock), 0);
        let (ss, sslen) = tr_socket_address::to_sockaddr(&tr_address::any(TR_AF_INET), tr_port::from_host(0));
        assert_eq!(sys_bind(sock, &ss, sslen), 0);
        // an option level the kernel rejects is reported, not crashed on
        assert_eq!(sys_setsockopt(sock, 12345, libc::SO_REUSEADDR, &on), -1);
        tr_net_close_socket(sock);
    }

    #[test]
    fn copy_sockaddr_copies_the_address_and_port() {
        let (ss, sslen) = tr_socket_address::from_string(McastSockAddr[0]).unwrap().to_sockaddr__2();
        let mut a: libc::sockaddr_in = CPlain::zeroed();
        copy_sockaddr(&mut a, &ss, sslen);
        assert_eq!(a.sin_family as i32, libc::AF_INET);
        assert_eq!(a.sin_port, 6771u16.to_be());
        assert_eq!(a.sin_addr.s_addr.to_ne_bytes(), [239, 192, 152, 143]);
        // a length past the destination is clamped to its size
        let mut b: libc::sockaddr_in = CPlain::zeroed();
        copy_sockaddr(&mut b, &ss, std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t);
        assert_eq!(b.sin_port, a.sin_port);
    }

    #[test]
    fn sys_event_add_ignores_a_null_event() {
        assert_eq!(sys_event_add(&evhelpers::event_unique_ptr::default()), -1);
    }

    #[test]
    fn strerror_sv_names_the_errno() {
        assert_eq!(strerror_sv(libc::ENOENT), b"No such file or directory");
    }

    // [BUG-43b] DHT-UDP-B4: an oversized caller length is clamped to the storage size before the kernel sees it
    #[test]
    fn bug43b_sys_recvfrom_clamps_an_oversized_fromlen() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_nonblocking(true).unwrap();
        let mut buf = [0u8; 16];
        let mut from: libc::sockaddr_storage = CPlain::zeroed();
        let mut len: libc::socklen_t = 4096;
        // nothing was sent: recvfrom fails with EAGAIN and leaves *fromlen as the wrapper passed it
        assert_eq!(sys_recvfrom(rx.as_raw_fd(), &mut buf, &mut from, &mut len), -1);
        assert!(len as usize <= std::mem::size_of::<libc::sockaddr_storage>(), "fromlen {} exceeds the storage", len);
    }

    #[test]
    fn bug43b_sys_bind_clamps_an_oversized_sslen() {
        let sock = sys_socket(libc::AF_INET);
        assert!(is_valid_socket(sock));
        let (ss, _) = tr_socket_address::to_sockaddr(&tr_address::any(TR_AF_INET), tr_port::from_host(0));
        assert_eq!(sys_bind(sock, &ss, 4096), 0);
        tr_net_close_socket(sock);
    }
}

// RW-31f S4b review fix (104-RV6): a G0 (non-ignored) test of the FdWatch closure -> onCanRead path. The upstream
// LpdTest_DISABLED_* tests were the only ones that failed under mutation M1 (the closure does not call onCanRead).
#[cfg(test)]
mod rw31f_s4b_lpd_tests {
    use super::*;
    use crate::quark::*;
    use crate::session::*;
    use crate::variant::*;
    use std::collections::BTreeSet;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    // a mediator with no torrents (so this object never announces) that records every onPeerFound hash
    struct FoundMediator {
        session: *mut tr_session,
        found_: Arc<Mutex<BTreeSet<Vec<u8>>>>,
    }
    impl tr_lpd__Mediator for FoundMediator {
        fn bind_address(&self, r#type: tr_address_type) -> tr_address {
            let mut ret = tr_address::new();
            ret.r#type = r#type;
            ret
        }
        fn port(&self) -> tr_port {
            tr_port::from_host(51413)
        }
        fn allowsLPD(&self) -> bool {
            true
        }
        fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo> {
            Vec::new()
        }
        fn timerMaker(&self) -> &dyn TimerMaker {
            // SAFETY: session is the test's session, which is closed only after this mediator's lpd object is dropped.
            unsafe { (*self.session).timerMaker() }
        }
        fn setNextAnnounceTime(&mut self, _info_hash_str: &[u8], _announce_at: i64) {}
        fn onPeerFound(&mut self, info_hash_str: &[u8], _address: tr_address, _port: tr_port) -> bool {
            self.found_.lock().unwrap_or_else(|e| e.into_inner()).insert(info_hash_str.to_vec());
            true
        }
    }

    // Each attempt holds the session thread, sends one BT-SEARCH datagram unicast to 127.0.0.1:6771 from a fresh source
    // port, checks with MSG_PEEK that it is queued on this object's IPv4 socket, releases the thread and waits for the
    // mediator's found_ to get the hash. Port 6771 is bound with SO_REUSEADDR/SO_REUSEPORT by every lpd object of the
    // test binary, so the kernel may hand a datagram to another one (or a foreign announce may sit at the queue head): a
    // missed delivery is retried with a new source port, and the test passes only when found_ holds the hash.
    #[test]
    fn rw31f_s4b_lpd_watch_reads_a_bt_search_datagram() {
        // HK-43: tr_sessionInit writes the process-global log level and queue flag; hold the BUG-69 lock for the whole
        // body (BUG-78 pattern) and restore the level at the end, so a log-state test never sees this init. The restore is
        // a scope guard (HK-43, 2026-11-22): it runs also on a panic, and before `_g` drops (declared after it).
        let _g = crate::shim::gtest::global_state_lock();
        struct OnDrop<F: FnMut()>(F);
        impl<F: FnMut()> Drop for OnDrop<F> {
            fn drop(&mut self) {
                (self.0)();
            }
        }
        let saved = crate::log::tr_logGetLevel();
        let _restore = OnDrop(move || crate::log::tr_logSetLevel(saved));
        crate::utils::tr_lib_init();
        let dir = std::env::temp_dir().join(format!("rw31f-s4b-lpd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.to_str().unwrap().to_string();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let mut settings = tr_sessionGetDefaultSettings();
        {
            let map = settings.get_if::<tr_variant__Map>().unwrap();
            map.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
            map.insert_or_assign(TR_KEY_dht_enabled, false);
            map.insert_or_assign(TR_KEY_lpd_enabled, false);
            map.insert_or_assign(TR_KEY_rpc_enabled, false);
            map.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
            map.insert_or_assign(TR_KEY_peer_port_random_on_start, false);
            map.insert_or_assign(TR_KEY_peer_port, port as i64);
            map.insert_or_assign(TR_KEY_download_dir, dir.as_bytes());
            map.insert_or_assign(TR_KEY_incomplete_dir, dir.as_bytes());
        }
        let session = tr_sessionInit(dir.as_bytes(), false, &settings);
        let hold = || {
            let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
            let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
            // SAFETY: session is live until tr_sessionClose below; the closure only uses its own channels.
            unsafe {
                tr_session::run_in_session_thread(
                    session,
                    move || {
                        held_tx.send(()).unwrap();
                        go_rx.recv().unwrap();
                    },
                    (),
                )
            };
            held_rx.recv().unwrap();
            go_tx
        };

        // created while the session thread is held, so no timer or watch of this object runs during its init
        let found = Arc::new(Mutex::new(BTreeSet::new()));
        let go = hold();
        // SAFETY: session is live until tr_sessionClose below.
        let base = unsafe { (*session).event_base() };
        let lpd = tr_lpd_handle { root: tr_lpd_impl::new_raw(Box::new(FoundMediator { session, found_: found.clone() }), base) };
        // SAFETY: root is live until lpd is dropped below; the session thread (the only other user) is held, and the
        // socket is set by init and not changed later.
        let sock = unsafe { (*lpd.root).mcast_sockets_[TR_AF_INET.0 as usize] };
        go.send(()).unwrap();

        const HASH: &[u8] = b"0123456789ABCDEF0123456789ABCDEF01234567";
        let msg = makeAnnounceMsg(TR_AF_INET, b"rw31fs4bcook", tr_port::from_host(51413), &[HASH]);
        let head_is_msg = || {
            let mut b = [0u8; 1500];
            // SAFETY: b is a live buffer of b.len() bytes; MSG_PEEK leaves the datagram queued and MSG_DONTWAIT never blocks.
            let n = unsafe { libc::recv(sock, b.as_mut_ptr() as *mut c_void, b.len(), libc::MSG_PEEK | libc::MSG_DONTWAIT) };
            n > 0 && b[..n as usize] == msg[..]
        };
        let wait_for = |pred: &dyn Fn() -> bool, limit: Duration| {
            let end = Instant::now() + limit;
            while !pred() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(5));
            }
            pred()
        };
        let has_hash = || found.lock().unwrap_or_else(|e| e.into_inner()).contains(HASH);

        let deadline = Instant::now() + Duration::from_secs(20);
        let (mut delivered, mut read) = (0, false);
        while is_valid_socket(sock) && !read && delivered < 5 && Instant::now() < deadline {
            let go = hold();
            let tx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
            tx.send_to(&msg, ("127.0.0.1", 6771)).unwrap();
            let queued = wait_for(&head_is_msg, Duration::from_millis(200));
            go.send(()).unwrap();
            if queued {
                delivered += 1;
                read = wait_for(&has_hash, Duration::from_secs(2));
            }
        }

        drop(lpd);
        // SAFETY: session came from tr_sessionInit above and is closed once, after the lpd object that uses it.
        unsafe { tr_sessionClose(session, 5) };
        let _ = std::fs::remove_dir_all(&dir);
        assert!(is_valid_socket(sock), "the lpd object has no IPv4 multicast socket");
        assert!(delivered > 0, "no BT-SEARCH datagram reached this lpd object's socket");
        assert!(read, "the session loop never passed a queued BT-SEARCH to onCanRead ({} deliveries; FdWatch closure -> onCanRead)", delivered);
    }
}
