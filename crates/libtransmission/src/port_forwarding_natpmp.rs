use crate::*;
//@ upstream: libtransmission/port-forwarding-natpmp.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef LIBTRANSMISSION_PORT_FORWARDING_MODULE
// [no-equivalent: include restriction]
//| #error only the libtransmission port forwarding module should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <ctime> // time_t
use libc;
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//|
//| #include "natpmp.h"
use tr_libnatpmp_sys::*;
//|
//| #include "libtransmission/transmission.h" // tr_port_forwarding_state
use crate::transmission::*;
//|
//| #include "libtransmission/net.h" // tr_port
use crate::net::*;
//|
//| class tr_natpmp
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_natpmp()
//|     {
impl tr_natpmp {
    pub fn new() -> Self {
        let mut this = Self {
            // SAFETY: natpmp_t is a plain C struct; all-zero bytes are its value-initialised form (`= {}`)
            natpmp_: unsafe { std::mem::zeroed() },
            local_port_: tr_port::new(),
            advertised_port_: tr_port::new(),
            renew_time_: 0,
            command_time_: 0,
            state_: tr_natpmp__State::Discover,
            has_discovered_: false,
            is_mapped_: false,
            forced_gateway_: None,
        };
//|         natpmp_.s = static_cast<decltype(natpmp_.s)>(TR_BAD_SOCKET);
        this.natpmp_.s = TR_BAD_SOCKET as i32;
//|     }
        this
    }
}
//|
//|     ~tr_natpmp()
//|     {
impl Drop for tr_natpmp {
    fn drop(&mut self) {
//|         closenatpmp(&natpmp_);
        // SAFETY: natpmp_ was set up by initnatpmp (or left zeroed) and is closed once, here
        unsafe { closenatpmp(&mut self.natpmp_ as *mut natpmp_t) };
//|     }
    }
}
//|
//|     tr_natpmp(tr_natpmp const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_natpmp(tr_natpmp&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_natpmp& operator=(tr_natpmp const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_natpmp& operator=(tr_natpmp&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     [[nodiscard]] constexpr auto renewTime() const noexcept
//|     {
impl tr_natpmp {
    pub fn renewTime(&self) -> i64 {
//|         return renew_time_;
        return self.renew_time_;
//|     }
    } }
//|
//|     struct PulseResult
//|     {
//|         tr_port_forwarding_state state = TR_PORT_ERROR;
// [no-equivalent: field; see struct tr_natpmp__PulseResult below]
//|
//|         tr_port local_port;
// [no-equivalent: field; see struct tr_natpmp__PulseResult below]
//|         tr_port advertised_port;
// [no-equivalent: field; see struct tr_natpmp__PulseResult below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_natpmp__PulseResult {
    pub state: tr_port_forwarding_state,
    pub local_port: tr_port,
    pub advertised_port: tr_port,
}
//|
//|     PulseResult pulse(tr_port local_port, bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     enum class State : uint8_t
//|     {
//|         Idle,
impl tr_natpmp__State { const Idle: tr_natpmp__State = tr_natpmp__State(0); }
//|         Err,
impl tr_natpmp__State { const Err: tr_natpmp__State = tr_natpmp__State(tr_natpmp__State::Idle.0 + 1); }
//|         Discover,
impl tr_natpmp__State { const Discover: tr_natpmp__State = tr_natpmp__State(tr_natpmp__State::Err.0 + 1); }
//|         RecvPub,
impl tr_natpmp__State { const RecvPub: tr_natpmp__State = tr_natpmp__State(tr_natpmp__State::Discover.0 + 1); }
//|         SendMap,
impl tr_natpmp__State { const SendMap: tr_natpmp__State = tr_natpmp__State(tr_natpmp__State::RecvPub.0 + 1); }
//|         RecvMap,
impl tr_natpmp__State { const RecvMap: tr_natpmp__State = tr_natpmp__State(tr_natpmp__State::SendMap.0 + 1); }
//|         SendUnmap,
impl tr_natpmp__State { const SendUnmap: tr_natpmp__State = tr_natpmp__State(tr_natpmp__State::RecvMap.0 + 1); }
//|         RecvUnmap
impl tr_natpmp__State { const RecvUnmap: tr_natpmp__State = tr_natpmp__State(tr_natpmp__State::SendUnmap.0 + 1); }
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
struct tr_natpmp__State(u8);
//|
//|     static constexpr auto LifetimeSecs = uint32_t{ 3600 };
impl tr_natpmp { const LifetimeSecs: u32 = 3600; }
//|     static constexpr auto CommandWaitSecs = time_t{ 8 };
impl tr_natpmp { const CommandWaitSecs: i64 = 8; }
//|
//|     [[nodiscard]] bool canSendCommand() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void setCommandTime();
// [no-equivalent: declaration; definition in source section]
//|
//|     natpmp_t natpmp_ = {};
// [no-equivalent: field; see struct tr_natpmp below]
//|
//|     tr_port local_port_;
// [no-equivalent: field; see struct tr_natpmp below]
//|     tr_port advertised_port_;
// [no-equivalent: field; see struct tr_natpmp below]
//|
//|     time_t renew_time_ = 0;
// [no-equivalent: field; see struct tr_natpmp below]
//|     time_t command_time_ = 0;
// [no-equivalent: field; see struct tr_natpmp below]
//|     State state_ = State::Discover;
// [no-equivalent: field; see struct tr_natpmp below]
//|
//|     bool has_discovered_ = false;
// [no-equivalent: field; see struct tr_natpmp below]
//|     bool is_mapped_ = false;
// [no-equivalent: field; see struct tr_natpmp below]
//| };
#[repr(C)]
pub struct tr_natpmp {
    natpmp_: natpmp_t,
    local_port_: tr_port,
    advertised_port_: tr_port,
    renew_time_: i64,
    command_time_: i64,
    state_: tr_natpmp__State,
    has_discovered_: bool,
    is_mapped_: bool,
    // Test seam (UNS-26 mock gateway): talk to this gateway instead of the default route's.
    forced_gateway_: Option<std::net::Ipv4Addr>,
}

impl tr_natpmp {
    pub(crate) fn set_forced_gateway(&mut self, gateway: std::net::Ipv4Addr) {
        self.forced_gateway_ = Some(gateway);
    }

    pub(crate) fn reset_command_wait(&mut self) {
        self.command_time_ = 0;
    }
}

//@ upstream: libtransmission/port-forwarding-natpmp.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
use std::ffi::{c_char, c_void};
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h> // AF_INET
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/util.h> /* evutil_inet_ntop() */
use tr_libevent_sys::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #define ENABLE_STRNATPMPERR
// [no-equivalent: preprocessor directive]
//| #include "natpmp.h"
// [no-equivalent: already imported]
//|
//| #define LIBTRANSMISSION_PORT_FORWARDING_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/port-forwarding-natpmp.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/utils.h"
use crate::utils::*;
use crate::shim::{cstr_to_sv, B};
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void log_val(char const* func, int ret)
//| {
fn log_val(func: &'static str, ret: i32) {
//|     if (ret == NATPMP_TRYAGAIN)
//|     {
    if ret == NATPMP_TRYAGAIN {
//|         return;
        return;
//|     }
    }
//|
//|     if (ret >= 0)
//|     {
    if ret >= 0 {
//|         tr_logAddDebug(fmt::format("{} succeeded ({})", func, ret));
        // [deviation: port_forwarding_natpmp.001]
        let func_s = B(func.as_bytes());
        tr_logAddDebug!(bformat!("{} succeeded ({})", func_s, ret));
//|     }
//|     else
//|     {
    } else {
//|         tr_logAddDebug(
//|             fmt::format(
//|                 "{} failed. Natpmp returned {} ({}); errno is {} ({})",
//|                 func,
//|                 ret,
//|                 strnatpmperr(ret),
//|                 errno,
//|                 tr_strerror(errno)));
        // [deviation: port_forwarding_natpmp.002]
        let func_s = B(func.as_bytes());
        // SAFETY: strnatpmperr returns a static NUL-terminated message
        let natpmp_msg = B(unsafe { cstr_to_sv(strnatpmperr(ret)) });
        let errno_val = shim::errno();
        // SAFETY: tr_strerror returns a NUL-terminated message
        let strerr_msg = B(unsafe { cstr_to_sv(tr_strerror(errno_val)) });
        tr_logAddDebug!(bformat!(
            "{} failed. Natpmp returned {} ({}); errno is {} ({})",
            func_s,
            ret,
            natpmp_msg,
            errno_val,
            strerr_msg
        ));
//|     }
    }
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| bool tr_natpmp::canSendCommand() const
//| {
impl tr_natpmp {
    pub fn canSendCommand(&self) -> bool {
//|     return tr_time() >= command_time_;
        return tr_time() >= self.command_time_;
//| }
    } }
//|
//| void tr_natpmp::setCommandTime()
//| {
impl tr_natpmp {
    pub fn setCommandTime(&mut self) {
//|     command_time_ = tr_time() + CommandWaitSecs;
        self.command_time_ = tr_time() + Self::CommandWaitSecs;
//| }
    } }
//|
//| tr_natpmp::PulseResult tr_natpmp::pulse(tr_port local_port, bool is_enabled)
//| {
impl tr_natpmp {
    pub fn pulse(&mut self, local_port: tr_port, is_enabled: bool) -> tr_natpmp__PulseResult {
//|     if (is_enabled && state_ == State::Discover)
//|     {
        if is_enabled && self.state_ == tr_natpmp__State::Discover {
//|         int val = initnatpmp(&natpmp_, 0, 0);
            // SAFETY: natpmp_ is a field of this object and initnatpmp only writes to it
            let mut val = unsafe { initnatpmp(&mut self.natpmp_ as *mut natpmp_t, self.forced_gateway_.is_some() as i32, self.forced_gateway_.map_or(0, |g| u32::from_ne_bytes(g.octets()))) };
//|         log_val("initnatpmp", val);
            log_val("initnatpmp", val);
//|         val = sendpublicaddressrequest(&natpmp_);
            // SAFETY: natpmp_ was initialised by initnatpmp above
            val = unsafe { sendpublicaddressrequest(&mut self.natpmp_ as *mut natpmp_t) };
//|         log_val("sendpublicaddressrequest", val);
            log_val("sendpublicaddressrequest", val);
//|         state_ = val < 0 ? State::Err : State::RecvPub;
            self.state_ = if val < 0 { tr_natpmp__State::Err } else { tr_natpmp__State::RecvPub };
//|         has_discovered_ = true;
            self.has_discovered_ = true;
//|         setCommandTime();
            self.setCommandTime();
//|     }
        }
//|
//|     if (state_ == State::RecvPub && canSendCommand())
//|     {
        if self.state_ == tr_natpmp__State::RecvPub && self.canSendCommand() {
//|         natpmpresp_t response;
            // SAFETY: natpmpresp_t is a plain C struct; it is zeroed before the reply is read into it
            let mut response: natpmpresp_t = unsafe { std::mem::zeroed() };
//|         auto const val = readnatpmpresponseorretry(&natpmp_, &response);
            // SAFETY: natpmp_ is initialised and response is a live local
            let val = unsafe { readnatpmpresponseorretry(&mut self.natpmp_ as *mut natpmp_t, &mut response as *mut natpmpresp_t) };
//|         log_val("readnatpmpresponseorretry", val);
            log_val("readnatpmpresponseorretry", val);
//|
//|         if (val >= 0)
//|         {
            if val >= 0 {
//|             auto str = std::array<char, 128>{};
                let mut str = [0u8; 128];
//|             evutil_inet_ntop(AF_INET, &response.pnu.publicaddress.addr, std::data(str), std::size(str));
                // SAFETY: response holds the public address just read, and str has the 128 bytes the size argument names
                unsafe { evutil_inet_ntop(libc::AF_INET, &response.pnu.publicaddress.addr as *const _ as *const c_void, str.as_mut_ptr() as *mut c_char, str.len()) };
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Found public address '{address}'")), fmt::arg("address", std::data(str))));
                // [deviation: port_forwarding_natpmp.003]
                // SAFETY: evutil_inet_ntop wrote a NUL-terminated string into str
                let address_s = B(unsafe { cstr_to_sv(str.as_ptr() as *const c_char) });
                tr_logAddInfo!(shim::fmt_runtime(__!(b"Found public address '{address}'"), &[("address", &address_s as &dyn std::fmt::Display)]));
//|             state_ = State::Idle;
                self.state_ = tr_natpmp__State::Idle;
//|         }
//|         else if (val != NATPMP_TRYAGAIN)
//|         {
            } else if val != NATPMP_TRYAGAIN {
//|             state_ = State::Err;
                self.state_ = tr_natpmp__State::Err;
//|         }
            }
//|     }
        }
//|
//|     if ((state_ == State::Idle || state_ == State::Err) && is_mapped_ && (!is_enabled || local_port_ != local_port))
//|     {
        if (self.state_ == tr_natpmp__State::Idle || self.state_ == tr_natpmp__State::Err) && self.is_mapped_ && (!is_enabled || self.local_port_.operator_ne(&local_port)) {
//|         state_ = State::SendUnmap;
            self.state_ = tr_natpmp__State::SendUnmap;
//|     }
        }
//|
//|     if (state_ == State::SendUnmap && canSendCommand())
//|     {
        if self.state_ == tr_natpmp__State::SendUnmap && self.canSendCommand() {
//|         auto const val = sendnewportmappingrequest(
//|             &natpmp_,
//|             NATPMP_PROTOCOL_TCP,
//|             local_port_.host(),
//|             advertised_port_.host(),
//|             0);
            // SAFETY: natpmp_ is initialised and this call only reads it
            // [deviation: port_forwarding_natpmp.007]
            let val = unsafe { sendnewportmappingrequest(&mut self.natpmp_ as *mut natpmp_t, NATPMP_PROTOCOL_TCP as i32, self.local_port_.host(), self.advertised_port_.host(), 0) };
//|         log_val("sendnewportmappingrequest", val);
            log_val("sendnewportmappingrequest", val);
//|         state_ = val < 0 ? State::Err : State::RecvUnmap;
            self.state_ = if val < 0 { tr_natpmp__State::Err } else { tr_natpmp__State::RecvUnmap };
//|         setCommandTime();
            self.setCommandTime();
//|     }
        }
//|
//|     if (state_ == State::RecvUnmap)
//|     {
        if self.state_ == tr_natpmp__State::RecvUnmap {
//|         auto resp = natpmpresp_t{};
            // SAFETY: natpmpresp_t is a plain C struct; it is zeroed before the reply is read into it
            let mut resp: natpmpresp_t = unsafe { std::mem::zeroed() };
//|         auto const val = readnatpmpresponseorretry(&natpmp_, &resp);
            // SAFETY: natpmp_ is initialised and resp is a live local
            let val = unsafe { readnatpmpresponseorretry(&mut self.natpmp_ as *mut natpmp_t, &mut resp as *mut natpmpresp_t) };
//|         log_val("readnatpmpresponseorretry", val);
            log_val("readnatpmpresponseorretry", val);
//|
//|         if (val >= 0)
//|         {
            if val >= 0 {
//|             auto const unmapped_port = tr_port::from_host(resp.pnu.newportmapping.privateport);
                // SAFETY: resp was filled by readnatpmpresponseorretry with a port mapping reply
                let unmapped_port = tr_port::from_host(unsafe { resp.pnu.newportmapping.privateport });
//|
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Port {port} is no longer forwarded")), fmt::arg("port", unmapped_port.host())));
                // [deviation: port_forwarding_natpmp.004]
                tr_logAddInfo!(shim::fmt_runtime(__!(b"Port {port} is no longer forwarded"), &[("port", &unmapped_port.host() as &dyn std::fmt::Display)]));
//|
//|             if (local_port_ == unmapped_port)
//|             {
                // [upstream-bug: UB-port_forwarding_natpmp-001]
//|                 local_port_.clear();
//|                 advertised_port_.clear();
//|                 state_ = State::Idle;
//|                 is_mapped_ = false;
//|             }
                // [deviation: port_forwarding_natpmp.008] BUG-43d: the if-body above lives in on_unmap_reply (testable seam), which also resends the unmap for another port's reply
                self.on_unmap_reply(unmapped_port);
//|         }
//|         else if (val != NATPMP_TRYAGAIN)
//|         {
            } else if val != NATPMP_TRYAGAIN {
//|             state_ = State::Err;
                self.state_ = tr_natpmp__State::Err;
//|         }
            }
//|     }
        }
//|
//|     if ((state_ == State::Idle || state_ == State::Err) &&
//|         (is_mapped_ ? tr_time() >= renew_time_ : is_enabled && has_discovered_))
//|     {
        if (self.state_ == tr_natpmp__State::Idle || self.state_ == tr_natpmp__State::Err) && (if self.is_mapped_ { tr_time() >= self.renew_time_ } else { is_enabled && self.has_discovered_ }) {
//|         state_ = State::SendMap;
            self.state_ = tr_natpmp__State::SendMap;
//|     }
        }
//|
//|     if (state_ == State::SendMap && canSendCommand())
//|     {
        if self.state_ == tr_natpmp__State::SendMap && self.canSendCommand() {
//|         auto const val = sendnewportmappingrequest(
//|             &natpmp_,
//|             NATPMP_PROTOCOL_TCP,
//|             local_port.host(),
//|             local_port.host(),
//|             LifetimeSecs);
            // SAFETY: natpmp_ is initialised and this call only reads it
            // [deviation: port_forwarding_natpmp.007]
            let val = unsafe { sendnewportmappingrequest(&mut self.natpmp_ as *mut natpmp_t, NATPMP_PROTOCOL_TCP as i32, local_port.host(), local_port.host(), Self::LifetimeSecs) };
//|         log_val("sendnewportmappingrequest", val);
            log_val("sendnewportmappingrequest", val);
//|         state_ = val < 0 ? State::Err : State::RecvMap;
            self.state_ = if val < 0 { tr_natpmp__State::Err } else { tr_natpmp__State::RecvMap };
//|         setCommandTime();
            self.setCommandTime();
//|     }
        }
//|
//|     if (state_ == State::RecvMap)
//|     {
        if self.state_ == tr_natpmp__State::RecvMap {
//|         auto resp = natpmpresp_t{};
            // SAFETY: natpmpresp_t is a plain C struct; it is zeroed before the reply is read into it
            let mut resp: natpmpresp_t = unsafe { std::mem::zeroed() };
//|         auto const val = readnatpmpresponseorretry(&natpmp_, &resp);
            // SAFETY: natpmp_ is initialised and resp is a live local
            let val = unsafe { readnatpmpresponseorretry(&mut self.natpmp_ as *mut natpmp_t, &mut resp as *mut natpmpresp_t) };
//|         log_val("readnatpmpresponseorretry", val);
            log_val("readnatpmpresponseorretry", val);
//|
//|         if (val >= 0)
//|         {
            if val >= 0 {
//|             state_ = State::Idle;
                self.state_ = tr_natpmp__State::Idle;
//|             is_mapped_ = true;
                self.is_mapped_ = true;
//|             renew_time_ = tr_time() + (resp.pnu.newportmapping.lifetime / 2);
                // SAFETY: resp was filled by readnatpmpresponseorretry with a port mapping reply
                self.renew_time_ = tr_time() + (unsafe { resp.pnu.newportmapping.lifetime } / 2) as i64;
//|             local_port_ = tr_port::from_host(resp.pnu.newportmapping.privateport);
                // SAFETY: resp was filled by readnatpmpresponseorretry with a port mapping reply
                self.local_port_ = tr_port::from_host(unsafe { resp.pnu.newportmapping.privateport });
//|             advertised_port_ = tr_port::from_host(resp.pnu.newportmapping.mappedpublicport);
                // SAFETY: resp was filled by readnatpmpresponseorretry with a port mapping reply
                self.advertised_port_ = tr_port::from_host(unsafe { resp.pnu.newportmapping.mappedpublicport });
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Port {port} forwarded successfully")), fmt::arg("port", local_port_.host())));
                // [deviation: port_forwarding_natpmp.005]
                tr_logAddInfo!(shim::fmt_runtime(__!(b"Port {port} forwarded successfully"), &[("port", &self.local_port_.host() as &dyn std::fmt::Display)]));
//|         }
//|         else if (val != NATPMP_TRYAGAIN)
//|         {
            } else if val != NATPMP_TRYAGAIN {
//|             state_ = State::Err;
                self.state_ = tr_natpmp__State::Err;
//|         }
            }
//|     }
        }
//|
//|     switch (state_)
//|     {
        match self.state_ {
//|     case State::Idle:
//|         return { is_mapped_ ? TR_PORT_MAPPED : TR_PORT_UNMAPPED, local_port_, advertised_port_ };
            tr_natpmp__State::Idle => {
                return tr_natpmp__PulseResult { state: if self.is_mapped_ { TR_PORT_MAPPED } else { TR_PORT_UNMAPPED }, local_port: self.local_port_, advertised_port: self.advertised_port_ };
            }
//|
//|     case State::Discover:
//|         return { TR_PORT_UNMAPPED, {}, {} };
            tr_natpmp__State::Discover => {
                return tr_natpmp__PulseResult { state: TR_PORT_UNMAPPED, local_port: tr_port::new(), advertised_port: tr_port::new() };
            }
//|
//|     case State::RecvPub:
//|     case State::SendMap:
//|     case State::RecvMap:
//|         return { TR_PORT_MAPPING, {}, {} };
            tr_natpmp__State::RecvPub | tr_natpmp__State::SendMap | tr_natpmp__State::RecvMap => {
                return tr_natpmp__PulseResult { state: TR_PORT_MAPPING, local_port: tr_port::new(), advertised_port: tr_port::new() };
            }
//|
//|     case State::SendUnmap:
//|     case State::RecvUnmap:
//|         return { TR_PORT_UNMAPPING, {}, {} };
            tr_natpmp__State::SendUnmap | tr_natpmp__State::RecvUnmap => {
                return tr_natpmp__PulseResult { state: TR_PORT_UNMAPPING, local_port: tr_port::new(), advertised_port: tr_port::new() };
            }
//|
//|     default:
//|         return { TR_PORT_ERROR, {}, {} };
            _ => {
                return tr_natpmp__PulseResult { state: TR_PORT_ERROR, local_port: tr_port::new(), advertised_port: tr_port::new() };
            }
//|     }
        }
//| }
    } }

// [deviation: port_forwarding_natpmp.008] BUG-43d: unmap-reply handling as a seam for stubbed tests
impl tr_natpmp {
    // A reply for another port does not acknowledge our unmap: resend it, never wait in RecvUnmap with nothing pending.
    // [deviation: port_forwarding_natpmp.009] BUG-43d: resend instead of leaving RecvUnmap (UB-port_forwarding_natpmp-001)
    fn on_unmap_reply(&mut self, unmapped_port: tr_port) {
        if self.local_port_.operator_eq(&unmapped_port) {
            self.local_port_.clear();
            self.advertised_port_.clear();
            self.state_ = tr_natpmp__State::Idle;
            self.is_mapped_ = false;
        } else {
            self.state_ = tr_natpmp__State::SendUnmap;
        }
    }
}

#[cfg(test)]
mod tests_bug43d {
    use super::*;

    #[test]
    fn unmap_reply_for_other_port_resends_unmap() {
        let mut natpmp = tr_natpmp::new();
        natpmp.local_port_ = tr_port::from_host(51413);
        natpmp.advertised_port_ = tr_port::from_host(51413);
        natpmp.is_mapped_ = true;
        natpmp.state_ = tr_natpmp__State::RecvUnmap;
        natpmp.on_unmap_reply(tr_port::from_host(6881));
        assert_eq!(natpmp.state_, tr_natpmp__State::SendUnmap, "a reply for another port must resend our unmap");
        assert!(natpmp.is_mapped_, "our mapping is still in place");
    }

    #[test]
    fn unmap_reply_for_our_port_finishes_unmap() {
        let mut natpmp = tr_natpmp::new();
        natpmp.local_port_ = tr_port::from_host(51413);
        natpmp.advertised_port_ = tr_port::from_host(51413);
        natpmp.is_mapped_ = true;
        natpmp.state_ = tr_natpmp__State::RecvUnmap;
        natpmp.on_unmap_reply(tr_port::from_host(51413));
        assert_eq!(natpmp.state_, tr_natpmp__State::Idle);
        assert!(!natpmp.is_mapped_);
    }
}
