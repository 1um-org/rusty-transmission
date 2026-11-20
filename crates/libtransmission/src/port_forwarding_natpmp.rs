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
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//|
//| #include "natpmp.h"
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
        let this = Self {
            natpmp_: natpmp_client::new(),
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
        // [no-equivalent: the client holds no socket until it is initialised]
//|     }
        this
    }
}
//|
//|     ~tr_natpmp()
//|     {
//|         closenatpmp(&natpmp_);
// [no-equivalent: the socket of the client closes when it is dropped]
//|     }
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
//|         Err,
//|         Discover,
//|         RecvPub,
//|         SendMap,
//|         RecvMap,
//|         SendUnmap,
//|         RecvUnmap
//|     };
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum tr_natpmp__State {
    Idle,
    Err,
    Discover,
    RecvPub,
    SendMap,
    RecvMap,
    SendUnmap,
    RecvUnmap,
}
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
pub struct tr_natpmp {
    natpmp_: natpmp_client,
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
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};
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
        let natpmp_msg = B(strnatpmperr(ret).as_bytes());
        let errno_val = shim::errno();
        let strerr_text = tr_strerror(errno_val);
        let strerr_msg = B(&strerr_text);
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
        match self.state_ {
            tr_natpmp__State::Discover if is_enabled => {
//|         int val = initnatpmp(&natpmp_, 0, 0);
                let mut val = self.natpmp_.init(self.forced_gateway_);
//|         log_val("initnatpmp", val);
                log_val("initnatpmp", val);
//|         val = sendpublicaddressrequest(&natpmp_);
                val = self.natpmp_.send_public_address_request();
//|         log_val("sendpublicaddressrequest", val);
                log_val("sendpublicaddressrequest", val);
//|         state_ = val < 0 ? State::Err : State::RecvPub;
                self.state_ = if val < 0 { tr_natpmp__State::Err } else { tr_natpmp__State::RecvPub };
//|         has_discovered_ = true;
                self.has_discovered_ = true;
//|         setCommandTime();
                self.setCommandTime();
            }
            _ => {}
        }
//|     }
//|
//|     if (state_ == State::RecvPub && canSendCommand())
//|     {
        match self.state_ {
            tr_natpmp__State::RecvPub if self.canSendCommand() => {
//|         natpmpresp_t response;
//|         auto const val = readnatpmpresponseorretry(&natpmp_, &response);
//|         log_val("readnatpmpresponseorretry", val);
                let (val, response) = self.recv_response();
//|
//|         if (val >= 0)
//|         {
                if val >= 0 {
//|             auto str = std::array<char, 128>{};
//|             evutil_inet_ntop(AF_INET, &response.pnu.publicaddress.addr, std::data(str), std::size(str));
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Found public address '{address}'")), fmt::arg("address", std::data(str))));
                    // [deviation: port_forwarding_natpmp.003]
                    let address_s = response.public_address.to_string();
                    tr_logAddInfo!(shim::fmt_runtime(__!(b"Found public address '{address}'"), &[("address", &B(address_s.as_bytes()))]));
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
            }
            _ => {}
        }
//|     }
//|
//|     if ((state_ == State::Idle || state_ == State::Err) && is_mapped_ && (!is_enabled || local_port_ != local_port))
//|     {
        match self.state_ {
            tr_natpmp__State::Idle | tr_natpmp__State::Err if self.is_mapped_ && (!is_enabled || self.local_port_.operator_ne(&local_port)) => {
//|         state_ = State::SendUnmap;
                self.state_ = tr_natpmp__State::SendUnmap;
            }
            _ => {}
        }
//|     }
//|
//|     if (state_ == State::SendUnmap && canSendCommand())
//|     {
        match self.state_ {
            tr_natpmp__State::SendUnmap if self.canSendCommand() => {
//|         auto const val = sendnewportmappingrequest(
//|             &natpmp_,
//|             NATPMP_PROTOCOL_TCP,
//|             local_port_.host(),
//|             advertised_port_.host(),
//|             0);
//|         log_val("sendnewportmappingrequest", val);
                // [deviation: port_forwarding_natpmp.007]
                let val = self.send_mapping_request(self.local_port_.host(), self.advertised_port_.host(), 0);
//|         state_ = val < 0 ? State::Err : State::RecvUnmap;
                self.state_ = if val < 0 { tr_natpmp__State::Err } else { tr_natpmp__State::RecvUnmap };
//|         setCommandTime();
                self.setCommandTime();
            }
            _ => {}
        }
//|     }
//|
//|     if (state_ == State::RecvUnmap)
//|     {
        match self.state_ {
            tr_natpmp__State::RecvUnmap => {
//|         auto resp = natpmpresp_t{};
//|         auto const val = readnatpmpresponseorretry(&natpmp_, &resp);
//|         log_val("readnatpmpresponseorretry", val);
                let (val, resp) = self.recv_response();
//|
//|         if (val >= 0)
//|         {
                if val >= 0 {
//|             auto const unmapped_port = tr_port::from_host(resp.pnu.newportmapping.privateport);
                    let unmapped_port = tr_port::from_host(resp.private_port);
//|
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Port {port} is no longer forwarded")), fmt::arg("port", unmapped_port.host())));
                    // [deviation: port_forwarding_natpmp.004]
                    tr_logAddInfo!(shim::fmt_runtime(__!(b"Port {port} is no longer forwarded"), &[("port", &unmapped_port.host())]));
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
            }
            _ => {}
        }
//|     }
//|
//|     if ((state_ == State::Idle || state_ == State::Err) &&
//|         (is_mapped_ ? tr_time() >= renew_time_ : is_enabled && has_discovered_))
//|     {
        match self.state_ {
            tr_natpmp__State::Idle | tr_natpmp__State::Err if if self.is_mapped_ { tr_time() >= self.renew_time_ } else { is_enabled && self.has_discovered_ } => {
//|         state_ = State::SendMap;
                self.state_ = tr_natpmp__State::SendMap;
            }
            _ => {}
        }
//|     }
//|
//|     if (state_ == State::SendMap && canSendCommand())
//|     {
        match self.state_ {
            tr_natpmp__State::SendMap if self.canSendCommand() => {
//|         auto const val = sendnewportmappingrequest(
//|             &natpmp_,
//|             NATPMP_PROTOCOL_TCP,
//|             local_port.host(),
//|             local_port.host(),
//|             LifetimeSecs);
//|         log_val("sendnewportmappingrequest", val);
                // [deviation: port_forwarding_natpmp.007]
                let val = self.send_mapping_request(local_port.host(), local_port.host(), Self::LifetimeSecs);
//|         state_ = val < 0 ? State::Err : State::RecvMap;
                self.state_ = if val < 0 { tr_natpmp__State::Err } else { tr_natpmp__State::RecvMap };
//|         setCommandTime();
                self.setCommandTime();
            }
            _ => {}
        }
//|     }
//|
//|     if (state_ == State::RecvMap)
//|     {
        match self.state_ {
            tr_natpmp__State::RecvMap => {
//|         auto resp = natpmpresp_t{};
//|         auto const val = readnatpmpresponseorretry(&natpmp_, &resp);
//|         log_val("readnatpmpresponseorretry", val);
                let (val, resp) = self.recv_response();
//|
//|         if (val >= 0)
//|         {
                if val >= 0 {
//|             state_ = State::Idle;
                    self.state_ = tr_natpmp__State::Idle;
//|             is_mapped_ = true;
                    self.is_mapped_ = true;
//|             renew_time_ = tr_time() + (resp.pnu.newportmapping.lifetime / 2);
                    self.renew_time_ = tr_time() + (resp.lifetime / 2) as i64;
//|             local_port_ = tr_port::from_host(resp.pnu.newportmapping.privateport);
                    self.local_port_ = tr_port::from_host(resp.private_port);
//|             advertised_port_ = tr_port::from_host(resp.pnu.newportmapping.mappedpublicport);
                    self.advertised_port_ = tr_port::from_host(resp.mapped_public_port);
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Port {port} forwarded successfully")), fmt::arg("port", local_port_.host())));
                    // [deviation: port_forwarding_natpmp.005]
                    tr_logAddInfo!(shim::fmt_runtime(__!(b"Port {port} forwarded successfully"), &[("port", &self.local_port_.host())]));
//|         }
//|         else if (val != NATPMP_TRYAGAIN)
//|         {
                } else if val != NATPMP_TRYAGAIN {
//|             state_ = State::Err;
                    self.state_ = tr_natpmp__State::Err;
//|         }
                }
            }
            _ => {}
        }
//|     }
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

// ---- safe NAT-PMP client (UNS-26): RFC 6886 over std UdpSocket, replacing the libnatpmp FFI ----

//@ upstream: third-party/libnatpmp/natpmp.h
//| /* $Id: natpmp.h,v 1.19 2014/04/01 09:39:29 nanard Exp $ */
//| /* libnatpmp
//| Copyright (c) 2007-2014, Thomas BERNARD
//| All rights reserved.
//|
//| Redistribution and use in source and binary forms, with or without
//| modification, are permitted provided that the following conditions are met:
//|
//|     * Redistributions of source code must retain the above copyright notice,
//|       this list of conditions and the following disclaimer.
//|     * Redistributions in binary form must reproduce the above copyright notice,
//|       this list of conditions and the following disclaimer in the documentation
//|       and/or other materials provided with the distribution.
//|     * The name of the author may not be used to endorse or promote products
//| 	  derived from this software without specific prior written permission.
//|
//| THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
//| AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
//| IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
//| ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
//| LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
//| CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
//| SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
//| INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
//| CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
//| ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
//| POSSIBILITY OF SUCH DAMAGE.
//| */
// [no-equivalent: licence text; kept in the C file]
//| #ifndef __NATPMP_H__
//| #define __NATPMP_H__
//|
// [no-equivalent: include guard; Rust has modules]
//| /* NAT-PMP Port as defined by the NAT-PMP draft */
//| #define NATPMP_PORT (5351)
/// `NATPMP_PORT`: the gateway listens for NAT-PMP requests on this UDP port.
const NATPMP_PORT: u16 = 5351;
//|
//| #include <time.h>
//| #if !defined(_MSC_VER)
//| #include <sys/time.h>
//| #endif	/* !defined(_MSC_VER) */
//|
//| #ifdef _WIN32
//| #include <winsock2.h>
//| #if !defined(_MSC_VER) || _MSC_VER >= 1600
//| #include <stdint.h>
//| #else	/* !defined(_MSC_VER) || _MSC_VER >= 1600 */
//| typedef unsigned long uint32_t;
//| typedef unsigned short uint16_t;
//| #endif	/* !defined(_MSC_VER) || _MSC_VER >= 1600 */
//| #define in_addr_t uint32_t
//| #else	/* _WIN32 */
//| #include <netinet/in.h>
//| #endif	/* _WIN32 */
//| #include "natpmp_declspec.h"
//|
// [no-equivalent: C includes and platform typedefs; the Rust imports are at the top of this file]
//| /* Set to 9 by https://tools.ietf.org/html/rfc6886#section-3.1 which leads to a
//|  * maximum timeout of 127.75 seconds, due to the initial 250 ms timeout doubling
//|  * each time, so we allow a compile-time modification here.*/
//| #ifndef NATPMP_MAX_RETRIES
//| #define NATPMP_MAX_RETRIES (9)
//| #endif
/// `NATPMP_MAX_RETRIES`
const NATPMP_MAX_RETRIES: u32 = 9;
//|
//| typedef struct {
//| 	int s;	/* socket */
//| 	in_addr_t gateway;	/* default gateway (IPv4) */
//| 	int has_pending_request;
//| 	unsigned char pending_request[12];
//| 	int pending_request_len;
//| 	int try_number;
//| 	struct timeval retry_time;
//| } natpmp_t;
// [no-equivalent: struct natpmp_t is struct natpmp_client below (its fields carry the natpmp.h line of the C field)]
//|
//| typedef struct {
//| 	uint16_t type;	/* NATPMP_RESPTYPE_* */
//| 	uint16_t resultcode;	/* NAT-PMP response code */
//| 	uint32_t epoch;	/* Seconds since start of epoch */
//| 	union {
//| 		struct {
//| 			//in_addr_t addr;
//| 			struct in_addr addr;
//| 		} publicaddress;
//| 		struct {
//| 			uint16_t privateport;
//| 			uint16_t mappedpublicport;
//| 			uint32_t lifetime;
//| 		} newportmapping;
//| 	} pnu;
//| } natpmpresp_t;
// [no-equivalent: struct natpmpresp_t is struct natpmp_response below (field by field, as above)]
//|
//| /* possible values for type field of natpmpresp_t */
//| #define NATPMP_RESPTYPE_PUBLICADDRESS (0)
//| #define NATPMP_RESPTYPE_UDPPORTMAPPING (1)
//| #define NATPMP_RESPTYPE_TCPPORTMAPPING (2)
//|
// [no-equivalent: NATPMP_RESPTYPE_*: not named in Rust; response.kind keeps the raw `buf[1] & 0x7f` value and the callers compare 0, 1, 2]
//| /* Values to pass to sendnewportmappingrequest() */
//| #define NATPMP_PROTOCOL_UDP (1)
//| #define NATPMP_PROTOCOL_TCP (2)
// [gap: Rust-only] the two protocol constants are declared TCP first, UDP second (the C order is UDP, TCP)
/// `NATPMP_PROTOCOL_TCP`
pub(crate) const NATPMP_PROTOCOL_TCP: i32 = 2;
/// `NATPMP_PROTOCOL_UDP`
pub(crate) const NATPMP_PROTOCOL_UDP: i32 = 1;

//|
//| /* return values */
//| /* NATPMP_ERR_INVALIDARGS : invalid arguments passed to the function */
//| #define NATPMP_ERR_INVALIDARGS (-1)
//| /* NATPMP_ERR_SOCKETERROR : socket() failed. check errno for details */
//| #define NATPMP_ERR_SOCKETERROR (-2)
//| /* NATPMP_ERR_CANNOTGETGATEWAY : can't get default gateway IP */
//| #define NATPMP_ERR_CANNOTGETGATEWAY (-3)
//| /* NATPMP_ERR_CLOSEERR : close() failed. check errno for details */
//| #define NATPMP_ERR_CLOSEERR (-4)
//| /* NATPMP_ERR_RECVFROM : recvfrom() failed. check errno for details */
//| #define NATPMP_ERR_RECVFROM (-5)
//| /* NATPMP_ERR_NOPENDINGREQ : readnatpmpresponseorretry() called while
//|  * no NAT-PMP request was pending */
//| #define NATPMP_ERR_NOPENDINGREQ (-6)
//| /* NATPMP_ERR_NOGATEWAYSUPPORT : the gateway does not support NAT-PMP */
//| #define NATPMP_ERR_NOGATEWAYSUPPORT (-7)
//| /* NATPMP_ERR_CONNECTERR : connect() failed. check errno for details */
//| #define NATPMP_ERR_CONNECTERR (-8)
//| /* NATPMP_ERR_WRONGPACKETSOURCE : packet not received from the network gateway */
//| #define NATPMP_ERR_WRONGPACKETSOURCE (-9)
//| /* NATPMP_ERR_SENDERR : send() failed. check errno for details */
//| #define NATPMP_ERR_SENDERR (-10)
//| /* NATPMP_ERR_FCNTLERROR : fcntl() failed. check errno for details */
//| #define NATPMP_ERR_FCNTLERROR (-11)
//| /* NATPMP_ERR_GETTIMEOFDAYERR : gettimeofday() failed. check errno for details */
//| #define NATPMP_ERR_GETTIMEOFDAYERR (-12)
//|
//| /* */
//| #define NATPMP_ERR_UNSUPPORTEDVERSION (-14)
//| #define NATPMP_ERR_UNSUPPORTEDOPCODE (-15)
//|
//| /* Errors from the server : */
//| #define NATPMP_ERR_UNDEFINEDERROR (-49)
//| #define NATPMP_ERR_NOTAUTHORIZED (-51)
//| #define NATPMP_ERR_NETWORKFAILURE (-52)
//| #define NATPMP_ERR_OUTOFRESOURCES (-53)
//|
//| /* NATPMP_TRYAGAIN : no data available for the moment. try again later */
//| #define NATPMP_TRYAGAIN (-100)
// [gap: Rust-only] the error constants below are in a different order than natpmp.h (TRYAGAIN first; CLOSEERR and GETTIMEOFDAYERR last); their C lines are the block above
pub(crate) const NATPMP_TRYAGAIN: i32 = -100;
const NATPMP_ERR_INVALIDARGS: i32 = -1;
const NATPMP_ERR_SOCKETERROR: i32 = -2;
const NATPMP_ERR_CANNOTGETGATEWAY: i32 = -3;
const NATPMP_ERR_RECVFROM: i32 = -5;
const NATPMP_ERR_NOPENDINGREQ: i32 = -6;
const NATPMP_ERR_NOGATEWAYSUPPORT: i32 = -7;
const NATPMP_ERR_CONNECTERR: i32 = -8;
const NATPMP_ERR_WRONGPACKETSOURCE: i32 = -9;
const NATPMP_ERR_SENDERR: i32 = -10;
const NATPMP_ERR_FCNTLERROR: i32 = -11;
const NATPMP_ERR_UNSUPPORTEDVERSION: i32 = -14;
const NATPMP_ERR_UNSUPPORTEDOPCODE: i32 = -15;
const NATPMP_ERR_UNDEFINEDERROR: i32 = -49;
const NATPMP_ERR_NOTAUTHORIZED: i32 = -51;
const NATPMP_ERR_NETWORKFAILURE: i32 = -52;
const NATPMP_ERR_OUTOFRESOURCES: i32 = -53;
const NATPMP_ERR_CLOSEERR: i32 = -4;
const NATPMP_ERR_GETTIMEOFDAYERR: i32 = -12;

//|
//| #ifdef __cplusplus
//| extern "C" {
//| #endif
//|
//| /* initnatpmp()
//|  * initialize a natpmp_t object
//|  * With forcegw=1 the gateway is not detected automaticaly.
//|  * Return values :
//|  * 0 = OK
//|  * NATPMP_ERR_INVALIDARGS
//|  * NATPMP_ERR_SOCKETERROR
//|  * NATPMP_ERR_FCNTLERROR
//|  * NATPMP_ERR_CANNOTGETGATEWAY
//|  * NATPMP_ERR_CONNECTERR */
//| NATPMP_LIBSPEC int initnatpmp(natpmp_t * p, int forcegw, in_addr_t forcedgw);
//|
//| /* closenatpmp()
//|  * close resources associated with a natpmp_t object
//|  * Return values :
//|  * 0 = OK
//|  * NATPMP_ERR_INVALIDARGS
//|  * NATPMP_ERR_CLOSEERR */
//| NATPMP_LIBSPEC int closenatpmp(natpmp_t * p);
//|
//| /* sendpublicaddressrequest()
//|  * send a public address NAT-PMP request to the network gateway
//|  * Return values :
//|  * 2 = OK (size of the request)
//|  * NATPMP_ERR_INVALIDARGS
//|  * NATPMP_ERR_SENDERR */
//| NATPMP_LIBSPEC int sendpublicaddressrequest(natpmp_t * p);
//|
//| /* sendnewportmappingrequest()
//|  * send a new port mapping NAT-PMP request to the network gateway
//|  * Arguments :
//|  * protocol is either NATPMP_PROTOCOL_TCP or NATPMP_PROTOCOL_UDP,
//|  * lifetime is in seconds.
//|  * To remove a port mapping, set lifetime to zero.
//|  * To remove all port mappings to the host, set lifetime and both ports
//|  * to zero.
//|  * Return values :
//|  * 12 = OK (size of the request)
//|  * NATPMP_ERR_INVALIDARGS
//|  * NATPMP_ERR_SENDERR */
//| NATPMP_LIBSPEC int sendnewportmappingrequest(natpmp_t * p, int protocol,
//|                               uint16_t privateport, uint16_t publicport,
//| 							  uint32_t lifetime);
//|
//| /* getnatpmprequesttimeout()
//|  * fills the timeval structure with the timeout duration of the
//|  * currently pending NAT-PMP request.
//|  * Return values :
//|  * 0 = OK
//|  * NATPMP_ERR_INVALIDARGS
//|  * NATPMP_ERR_GETTIMEOFDAYERR
//|  * NATPMP_ERR_NOPENDINGREQ */
//| NATPMP_LIBSPEC int getnatpmprequesttimeout(natpmp_t * p, struct timeval * timeout);
//|
//| /* readnatpmpresponseorretry()
//|  * fills the natpmpresp_t structure if possible
//|  * Return values :
//|  * 0 = OK
//|  * NATPMP_TRYAGAIN
//|  * NATPMP_ERR_INVALIDARGS
//|  * NATPMP_ERR_NOPENDINGREQ
//|  * NATPMP_ERR_NOGATEWAYSUPPORT
//|  * NATPMP_ERR_RECVFROM
//|  * NATPMP_ERR_WRONGPACKETSOURCE
//|  * NATPMP_ERR_UNSUPPORTEDVERSION
//|  * NATPMP_ERR_UNSUPPORTEDOPCODE
//|  * NATPMP_ERR_NOTAUTHORIZED
//|  * NATPMP_ERR_NETWORKFAILURE
//|  * NATPMP_ERR_OUTOFRESOURCES
//|  * NATPMP_ERR_UNSUPPORTEDOPCODE
//|  * NATPMP_ERR_UNDEFINEDERROR */
//| NATPMP_LIBSPEC int readnatpmpresponseorretry(natpmp_t * p, natpmpresp_t * response);
//|
//| #ifdef ENABLE_STRNATPMPERR
//| NATPMP_LIBSPEC const char * strnatpmperr(int t);
//| #endif
//|
//| #ifdef __cplusplus
//| }
//| #endif
//|
//| #endif
// [no-equivalent: natpmp.h function prototypes and the extern "C" guards; the Rust functions are the definitions of the natpmp.c section below]
// [gap: Rust-only] strnatpmperr is the last function of natpmp.c; its C lines are at the end of the natpmp.c section below (file order); each arm names the natpmp.c lines it ports
/// `strnatpmperr`: the libnatpmp message of a return code (Unix wording).
pub(crate) fn strnatpmperr(r: i32) -> &'static str {
    match r {
// natpmp.c:339,340 case NATPMP_ERR_INVALIDARGS: s = "invalid arguments";
        NATPMP_ERR_INVALIDARGS => "invalid arguments",
// natpmp.c:342,343 case NATPMP_ERR_SOCKETERROR: s = "socket() failed";
        NATPMP_ERR_SOCKETERROR => "socket() failed",
// natpmp.c:345,346 case NATPMP_ERR_CANNOTGETGATEWAY: s = "cannot get default gateway ip address";
        NATPMP_ERR_CANNOTGETGATEWAY => "cannot get default gateway ip address",
// natpmp.c:348,352 case NATPMP_ERR_CLOSEERR: s = "close() failed";
        NATPMP_ERR_CLOSEERR => "close() failed",
// natpmp.c:355,356 case NATPMP_ERR_RECVFROM: s = "recvfrom() failed";
        NATPMP_ERR_RECVFROM => "recvfrom() failed",
// natpmp.c:358,359 case NATPMP_ERR_NOPENDINGREQ: s = "no pending request";
        NATPMP_ERR_NOPENDINGREQ => "no pending request",
// natpmp.c:361,362 case NATPMP_ERR_NOGATEWAYSUPPORT: s = "the gateway does not support nat-pmp";
        NATPMP_ERR_NOGATEWAYSUPPORT => "the gateway does not support nat-pmp",
// natpmp.c:364,365 case NATPMP_ERR_CONNECTERR: s = "connect() failed";
        NATPMP_ERR_CONNECTERR => "connect() failed",
// natpmp.c:367,368 case NATPMP_ERR_WRONGPACKETSOURCE: s = "packet not received from the default gateway";
        NATPMP_ERR_WRONGPACKETSOURCE => "packet not received from the default gateway",
// natpmp.c:370,371 case NATPMP_ERR_SENDERR: s = "send() failed";
        NATPMP_ERR_SENDERR => "send() failed",
// natpmp.c:373,374 case NATPMP_ERR_FCNTLERROR: s = "fcntl() failed";
        NATPMP_ERR_FCNTLERROR => "fcntl() failed",
// natpmp.c:376,377 case NATPMP_ERR_GETTIMEOFDAYERR: s = "gettimeofday() failed";
        NATPMP_ERR_GETTIMEOFDAYERR => "gettimeofday() failed",
// natpmp.c:379,380 case NATPMP_ERR_UNSUPPORTEDVERSION: s = "unsupported nat-pmp version error from server";
        NATPMP_ERR_UNSUPPORTEDVERSION => "unsupported nat-pmp version error from server",
// natpmp.c:382,383 case NATPMP_ERR_UNSUPPORTEDOPCODE: s = "unsupported nat-pmp opcode error from server";
        NATPMP_ERR_UNSUPPORTEDOPCODE => "unsupported nat-pmp opcode error from server",
// natpmp.c:385,386 case NATPMP_ERR_UNDEFINEDERROR: s = "undefined nat-pmp server error";
        NATPMP_ERR_UNDEFINEDERROR => "undefined nat-pmp server error",
// natpmp.c:388,389 case NATPMP_ERR_NOTAUTHORIZED: s = "not authorized";
        NATPMP_ERR_NOTAUTHORIZED => "not authorized",
// natpmp.c:391,392 case NATPMP_ERR_NETWORKFAILURE: s = "network failure";
        NATPMP_ERR_NETWORKFAILURE => "network failure",
// natpmp.c:394,395 case NATPMP_ERR_OUTOFRESOURCES: s = "nat-pmp server out of resources";
        NATPMP_ERR_OUTOFRESOURCES => "nat-pmp server out of resources",
// natpmp.c:397,398 default: s = "Unknown libnatpmp error";
        _ => "Unknown libnatpmp error",
    }
}

// [gap: Rust-only] default_gateway has no C counterpart: libnatpmp calls getdefaultgateway() (getgateway.c, 580 lines of per-OS code), which is not ported (DEV port_forwarding_natpmp.010); this reads /proc/net/route on Linux
/// The default gateway from the first `/proc/net/route` entry with destination 0 and a non-zero gateway.
#[cfg(target_os = "linux")]
fn default_gateway() -> Option<Ipv4Addr> {
    let table = std::fs::read_to_string("/proc/net/route").ok()?;
    table.lines().skip(1).find_map(|line| {
        let mut cols = line.split_whitespace().skip(1);
        let destination = u32::from_str_radix(cols.next()?, 16).ok()?;
        let gateway = u32::from_str_radix(cols.next()?, 16).ok()?;
        // The table prints the address as a native-endian word of the network-order bytes.
        (destination == 0 && gateway != 0).then(|| Ipv4Addr::from(gateway.to_ne_bytes()))
    })
}

// [gap: Rust-only] default_gateway, other platforms: no C counterpart (getgateway.c not ported, DEV port_forwarding_natpmp.010); always None, so init returns NATPMP_ERR_CANNOTGETGATEWAY
#[cfg(not(target_os = "linux"))]
fn default_gateway() -> Option<Ipv4Addr> {
    None
}

// natpmpresp_t, natpmp.h:71-86 (C lines in the natpmp.h block above)
// [gap: Rust-only] the union pnu is flattened into plain fields; resultcode (natpmp.h:73) and epoch (natpmp.h:74) are not kept: read_response uses the result code as a local and nothing reads the epoch
/// What a NAT-PMP reply carried (`natpmpresp_t`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct natpmp_response {
// natpmp.h:72 uint16_t type
    pub(crate) kind: u16,
// natpmp.h:78 struct in_addr addr (pnu.publicaddress)
    pub(crate) public_address: Ipv4Addr,
// natpmp.h:81 uint16_t privateport (pnu.newportmapping)
    pub(crate) private_port: u16,
// natpmp.h:82 uint16_t mappedpublicport (pnu.newportmapping)
    pub(crate) mapped_public_port: u16,
// natpmp.h:83 uint32_t lifetime (pnu.newportmapping)
    pub(crate) lifetime: u32,
}

// [gap: Rust-only] Default: the zeroed natpmpresp_t the caller passes in C (the tr_natpmp C++ code declares `natpmpresp_t response = {}`)
impl Default for natpmp_response {
    fn default() -> Self {
        Self { kind: 0, public_address: Ipv4Addr::UNSPECIFIED, private_port: 0, mapped_public_port: 0, lifetime: 0 }
    }
}

// natpmp_t, natpmp.h:61-69 (C lines in the natpmp.h block above)
/// One NAT-PMP conversation with the gateway (`natpmp_t`): a connected non-blocking UDP socket and the pending request.
pub(crate) struct natpmp_client {
// natpmp.h:62 int s (socket); None until init has bound it
    socket: Option<UdpSocket>,
// natpmp.h:63 in_addr_t gateway
    gateway: Ipv4Addr,
// natpmp.h:64 int has_pending_request
    has_pending_request: bool,
// natpmp.h:65 unsigned char pending_request[12]
    pending_request: [u8; 12],
// natpmp.h:66 int pending_request_len
    pending_request_len: usize,
// natpmp.h:67 int try_number
    try_number: u32,
// natpmp.h:68 struct timeval retry_time
    retry_time: Instant,
}

//@ upstream: third-party/libnatpmp/natpmp.c
//| /* $Id: natpmp.c,v 1.18 2013/11/26 08:47:36 nanard Exp $ */
//| /* libnatpmp
//| Copyright (c) 2007-2018, Thomas BERNARD
//| All rights reserved.
//|
//| Redistribution and use in source and binary forms, with or without
//| modification, are permitted provided that the following conditions are met:
//|
//|     * Redistributions of source code must retain the above copyright notice,
//|       this list of conditions and the following disclaimer.
//|     * Redistributions in binary form must reproduce the above copyright notice,
//|       this list of conditions and the following disclaimer in the documentation
//|       and/or other materials provided with the distribution.
//|     * The name of the author may not be used to endorse or promote products
//| 	  derived from this software without specific prior written permission.
//|
//| THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
//| AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
//| IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
//| ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
//| LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
//| CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
//| SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
//| INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
//| CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
//| ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
//| POSSIBILITY OF SUCH DAMAGE.
//| */
//| #ifdef __linux__
// [no-equivalent: licence text; kept in the C file]
//| #define _DEFAULT_SOURCE 1
//| #endif
//| #include <string.h>
//| #include <time.h>
//| #if !defined(_MSC_VER)
//| #include <sys/time.h>
//| #endif
//| #ifdef _WIN32
//| #include <errno.h>
//| #include <winsock2.h>
//| #include <ws2tcpip.h>
//| #include <io.h>
//| #ifdef EWOULDBLOCK
//| #undef EWOULDBLOCK
//| #endif
//| #ifdef ECONNREFUSED
//| #undef ECONNREFUSED
//| #endif
//| #define EWOULDBLOCK WSAEWOULDBLOCK
//| #define ECONNREFUSED WSAECONNREFUSED
//| #include "wingettimeofday.h"
//| #define gettimeofday natpmp_gettimeofday
//| #else
//| #include <errno.h>
//| #include <unistd.h>
//| #include <fcntl.h>
//| #include <sys/types.h>
//| #include <sys/socket.h>
//| #define closesocket close
//| #endif
//| #include "natpmp.h"
//| #include "getgateway.h"
//| #include <stdio.h>
//|
// [no-equivalent: C includes, platform macros and the _WIN32 socket shims; the Rust imports are at the top of this file]
impl natpmp_client {
// [gap: Rust-only] new(): the all-zero state; C gets it from the memset in initnatpmp (natpmp.c:74)
    pub(crate) fn new() -> Self {
        Self {
            socket: None,
            gateway: Ipv4Addr::UNSPECIFIED,
            has_pending_request: false,
            pending_request: [0; 12],
            pending_request_len: 0,
            try_number: 0,
            retry_time: Instant::now(),
        }
    }

//| NATPMP_LIBSPEC int initnatpmp(natpmp_t * p, int forcegw, in_addr_t forcedgw)
//| {
    /// `initnatpmp`: 0 or a negative `NATPMP_ERR_*`; `forced` replaces the default gateway lookup.
    pub(crate) fn init(&mut self, forced: Option<Ipv4Addr>) -> i32 {
//| #ifdef _WIN32
//| 	u_long ioctlArg = 1;
//| #else
//| 	int flags;
//| #endif
//| 	struct sockaddr_in addr;
// [no-equivalent: locals; Rust declares each at first use]
//| 	if(!p)
//| 		return NATPMP_ERR_INVALIDARGS;
// [no-equivalent: null check: `&mut self` is never null]
//| 	memset(p, 0, sizeof(natpmp_t));
        *self = Self::new();
//| 	p->s = socket(PF_INET, SOCK_DGRAM, 0);
//| 	if(p->s < 0)
        let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else {
//| 		return NATPMP_ERR_SOCKETERROR;
            return NATPMP_ERR_SOCKETERROR;
        };
//| #ifdef _WIN32
//| 	if(ioctlsocket(p->s, FIONBIO, &ioctlArg) == SOCKET_ERROR)
//| 		return NATPMP_ERR_FCNTLERROR;
//| #else
//| 	if((flags = fcntl(p->s, F_GETFL, 0)) < 0)
//| 		return NATPMP_ERR_FCNTLERROR;
//| 	if(fcntl(p->s, F_SETFL, flags | O_NONBLOCK) < 0)
//| 		return NATPMP_ERR_FCNTLERROR;
//| #endif
// [no-equivalent: _WIN32 branch (78-81, ioctlsocket) not built; F_GETFL plus F_SETFL (82, 84) are one set_nonblocking call; the returns of 83 and 85 are the return below]
        if socket.set_nonblocking(true).is_err() {
            return NATPMP_ERR_FCNTLERROR;
        }
//|
//| 	if(forcegw) {
//| 		p->gateway = forcedgw;
//| 	} else {
//| 		if(getdefaultgateway(&(p->gateway)) < 0)
//| 			return NATPMP_ERR_CANNOTGETGATEWAY;
//| 	}
        // [deviation: port_forwarding_natpmp.010] non-Linux hosts: no gateway lookup, always NATPMP_ERR_CANNOTGETGATEWAY
        let Some(gateway) = forced.or_else(default_gateway) else {
            return NATPMP_ERR_CANNOTGETGATEWAY;
        };
        self.gateway = gateway;
//|
//| 	memset(&addr, 0, sizeof(addr));
//| 	addr.sin_family = AF_INET;
//| 	addr.sin_port = htons(NATPMP_PORT);
//| 	addr.sin_addr.s_addr = p->gateway;
//| 	if(connect(p->s, (struct sockaddr *)&addr, sizeof(addr)) < 0)
        if socket.connect(SocketAddrV4::new(gateway, NATPMP_PORT)).is_err() {
//| 		return NATPMP_ERR_CONNECTERR;
            return NATPMP_ERR_CONNECTERR;
        }
// [gap: Rust-only] the socket moves into the struct here; C stored it in p->s at natpmp.c:75
        self.socket = Some(socket);
//| 	return 0;
//| }
//|
        0
    }

//| NATPMP_LIBSPEC int closenatpmp(natpmp_t * p)
//| {
//| 	if(!p)
//| 		return NATPMP_ERR_INVALIDARGS;
//| 	if(closesocket(p->s) < 0)
//| 		return NATPMP_ERR_CLOSEERR;
//| 	return 0;
//| }
// [no-equivalent: closenatpmp: the UdpSocket closes when natpmp_client is dropped; nothing calls close explicitly]
//|
//| int sendpendingrequest(natpmp_t * p)
//| {
    /// `sendpendingrequest`: the bytes sent, or `NATPMP_ERR_SENDERR`.
    pub(crate) fn send_pending_request(&self) -> i32 {
//| 	int r;
//| /*	struct sockaddr_in addr;*/
//| 	if(!p)
//| 		return NATPMP_ERR_INVALIDARGS;
//| /*	memset(&addr, 0, sizeof(addr));
//| 	addr.sin_family = AF_INET;
//| 	addr.sin_port = htons(NATPMP_PORT);
//| 	addr.sin_addr.s_addr = p->gateway;
//| 	r = (int)sendto(p->s, p->pending_request, p->pending_request_len, 0,
//| 	                   (struct sockaddr *)&addr, sizeof(addr));*/
//| 	r = (int)send(p->s, p->pending_request, p->pending_request_len, 0);
// [no-equivalent: 115-118: local and null check (`&self`); 119-124 are commented-out C in the original]
        match self.socket.as_ref().map(|s| s.send(&self.pending_request[..self.pending_request_len])) {
//| 	return (r<0) ? NATPMP_ERR_SENDERR : r;
//| }
//|
            Some(Ok(n)) => n as i32,
// [gap: Rust-only] no socket (init not called or failed) also gives NATPMP_ERR_SENDERR; C would send on whatever descriptor p->s holds
            _ => NATPMP_ERR_SENDERR,
        }
    }

//| int sendnatpmprequest(natpmp_t * p)
//| {
    /// `sendnatpmprequest`: first transmission of the pending request, retry timer 250 ms.
    pub(crate) fn send_request(&mut self) -> i32 {
//| 	int n;
//| 	if(!p)
//| 		return NATPMP_ERR_INVALIDARGS;
//| 	/* TODO : check if no request is already pending */
//| 	p->has_pending_request = 1;
// [no-equivalent: 131-134: local n; null check; a TODO comment]
        self.has_pending_request = true;
//| 	p->try_number = 1;
        self.try_number = 1;
//| 	n = sendpendingrequest(p);
        let n = self.send_pending_request();
//| 	gettimeofday(&p->retry_time, NULL);	// check errors !
//| 	p->retry_time.tv_usec += 250000;	/* add 250ms */
//| 	if(p->retry_time.tv_usec >= 1000000) {
//| 		p->retry_time.tv_usec -= 1000000;
//| 		p->retry_time.tv_sec++;
//| 	}
// [no-equivalent: gettimeofday plus 250 ms with the microsecond carry is Instant plus Duration (C does not check the gettimeofday result either)]
        self.retry_time = Instant::now() + Duration::from_millis(250);
//| 	return n;
//| }
//|
        n
    }

//| NATPMP_LIBSPEC int getnatpmprequesttimeout(natpmp_t * p, struct timeval * timeout)
//| {
//| 	struct timeval now;
//| 	if(!p || !timeout)
//| 		return NATPMP_ERR_INVALIDARGS;
//| 	if(!p->has_pending_request)
//| 		return NATPMP_ERR_NOPENDINGREQ;
//| 	if(gettimeofday(&now, NULL) < 0)
//| 		return NATPMP_ERR_GETTIMEOFDAYERR;
//| 	timeout->tv_sec = p->retry_time.tv_sec - now.tv_sec;
//| 	timeout->tv_usec = p->retry_time.tv_usec - now.tv_usec;
//| 	if(timeout->tv_usec < 0) {
//| 		timeout->tv_usec += 1000000;
//| 		timeout->tv_sec--;
//| 	}
//| 	return 0;
//| }
// [no-equivalent: getnatpmprequesttimeout: not ported; neither Transmission nor the Rust client calls it]
//|
//| NATPMP_LIBSPEC int sendpublicaddressrequest(natpmp_t * p)
//| {
    /// `sendpublicaddressrequest` (RFC 6886 3.2: version 0, opcode 0).
    pub(crate) fn send_public_address_request(&mut self) -> i32 {
//| 	if(!p)
//| 		return NATPMP_ERR_INVALIDARGS;
//| 	//static const unsigned char request[] = { 0, 0 };
// [no-equivalent: null check; commented-out C]
//| 	p->pending_request[0] = 0;
        self.pending_request[0] = 0;
//| 	p->pending_request[1] = 0;
        self.pending_request[1] = 0;
//| 	p->pending_request_len = 2;
        self.pending_request_len = 2;
//| 	// TODO: return 0 instead of sizeof(request) ??
//| 	return sendnatpmprequest(p);
//| }
//|
        self.send_request()
    }

//| NATPMP_LIBSPEC int sendnewportmappingrequest(natpmp_t * p, int protocol,
//|                               uint16_t privateport, uint16_t publicport,
//| 							  uint32_t lifetime)
//| {
    /// `sendnewportmappingrequest` (RFC 6886 3.3: version 0, opcode 1 UDP or 2 TCP, big-endian ports and lifetime).
    pub(crate) fn send_new_port_mapping_request(&mut self, protocol: i32, private_port: u16, public_port: u16, lifetime: u32) -> i32 {
//| 	if(!p || (protocol!=NATPMP_PROTOCOL_TCP && protocol!=NATPMP_PROTOCOL_UDP))
// [no-equivalent: the `!p` half of the condition: `&mut self` is never null]
        if protocol != NATPMP_PROTOCOL_TCP && protocol != NATPMP_PROTOCOL_UDP {
//| 		return NATPMP_ERR_INVALIDARGS;
            return NATPMP_ERR_INVALIDARGS;
        }
//| 	p->pending_request[0] = 0;
        self.pending_request[0] = 0;
//| 	p->pending_request[1] = protocol;
        self.pending_request[1] = protocol as u8;
//| 	p->pending_request[2] = 0;
        self.pending_request[2] = 0;
//| 	p->pending_request[3] = 0;
        self.pending_request[3] = 0;
//| 	/* break strict-aliasing rules :
//| 	*((uint16_t *)(p->pending_request + 4)) = htons(privateport); */
//| 	p->pending_request[4] = (privateport >> 8) & 0xff;
//| 	p->pending_request[5] = privateport & 0xff;
// [no-equivalent: the two byte stores are one to_be_bytes copy]
        self.pending_request[4..6].copy_from_slice(&private_port.to_be_bytes());
//| 	/* break stric-aliasing rules :
//| 	*((uint16_t *)(p->pending_request + 6)) = htons(publicport); */
//| 	p->pending_request[6] = (publicport >> 8) & 0xff;
//| 	p->pending_request[7] = publicport & 0xff;
// [no-equivalent: the two byte stores are one to_be_bytes copy]
        self.pending_request[6..8].copy_from_slice(&public_port.to_be_bytes());
//| 	/* break stric-aliasing rules :
//| 	*((uint32_t *)(p->pending_request + 8)) = htonl(lifetime); */
//| 	p->pending_request[8] = (lifetime >> 24) & 0xff;
//| 	p->pending_request[9] = (lifetime >> 16) & 0xff;
//| 	p->pending_request[10] = (lifetime >> 8) & 0xff;
//| 	p->pending_request[11] = lifetime & 0xff;
// [no-equivalent: the four byte stores are one to_be_bytes copy]
        self.pending_request[8..12].copy_from_slice(&lifetime.to_be_bytes());
//| 	p->pending_request_len = 12;
        self.pending_request_len = 12;
//| 	return sendnatpmprequest(p);
//| }
//|
        self.send_request()
    }

//| NATPMP_LIBSPEC int readnatpmpresponse(natpmp_t * p, natpmpresp_t * response)
//| {
    /// `readnatpmpresponse`: 0 with `response` filled, `NATPMP_TRYAGAIN`, or a negative `NATPMP_ERR_*`.
    pub(crate) fn read_response(&mut self, response: &mut natpmp_response) -> i32 {
//| 	unsigned char buf[16];
//| 	struct sockaddr_in addr;
//| 	socklen_t addrlen = sizeof(addr);
//| #ifdef _WIN32
//| 	int n;
//| #else
//| 	ssize_t n;
//| #endif
//| 	if(!p)
//| 		return NATPMP_ERR_INVALIDARGS;
// [no-equivalent: 207-214: locals (buf is declared below, addr and addrlen are not needed: recv_from returns the sender); 215-216: null check]
        let Some(socket) = self.socket.as_ref() else {
// [gap: Rust-only] no socket (init not called or failed): no C counterpart; C would call recvfrom on whatever descriptor p->s holds
            return NATPMP_ERR_RECVFROM;
        };
        // [deviation: port_forwarding_natpmp.011] a reply shorter than 16 bytes is parsed from the zero-filled buffer
        let mut buf = [0u8; 16];
//| 	n = recvfrom(p->s, buf, sizeof(buf), 0,
//| 	             (struct sockaddr *)&addr, &addrlen);
//| 	if(n<0)
//| #ifdef _WIN32
//| 		switch(WSAGetLastError()) {
//| #else
//| 		switch(errno) {
//| #endif
//| 		/*case EAGAIN:*/
        let from = match socket.recv_from(&mut buf) {
// [gap: Rust-only] the n >= 0 case: its C is the else-if chain from natpmp.c:235 below
            Ok((_, from)) => from,
//| 		case EWOULDBLOCK:
//| 			n = NATPMP_TRYAGAIN;
//| 			break;
            Err(e) if e.kind() == ErrorKind::WouldBlock => return NATPMP_TRYAGAIN,
//| 		case ECONNREFUSED:
//| 			n = NATPMP_ERR_NOGATEWAYSUPPORT;
//| 			break;
            Err(e) if e.kind() == ErrorKind::ConnectionRefused => return NATPMP_ERR_NOGATEWAYSUPPORT,
//| 		default:
//| 			n = NATPMP_ERR_RECVFROM;
//| 		}
            Err(_) => return NATPMP_ERR_RECVFROM,
        };
//| 	/* check that addr is correct (= gateway) */
//| 	else if(addr.sin_addr.s_addr != p->gateway)
        if !matches!(from, SocketAddr::V4(a) if *a.ip() == self.gateway) {
//| 		n = NATPMP_ERR_WRONGPACKETSOURCE;
            return NATPMP_ERR_WRONGPACKETSOURCE;
        }
//| 	else {
//| 		response->resultcode = ntohs(*((uint16_t *)(buf + 2)));
//| 		response->epoch = ntohl(*((uint32_t *)(buf + 4)));
// [no-equivalent: 240: the epoch is not kept; nothing reads it]
        let resultcode = u16::from_be_bytes([buf[2], buf[3]]);
//| 		if(buf[0] != 0)
        if buf[0] != 0 {
//| 			n = NATPMP_ERR_UNSUPPORTEDVERSION;
            return NATPMP_ERR_UNSUPPORTEDVERSION;
        }
//| 		else if(buf[1] < 128 || buf[1] > 130)
        if !(128..=130).contains(&buf[1]) {
//| 			n = NATPMP_ERR_UNSUPPORTEDOPCODE;
            return NATPMP_ERR_UNSUPPORTEDOPCODE;
        }
//| 		else if(response->resultcode != 0) {
//| 			switch(response->resultcode) {
        match resultcode {
// [gap: Rust-only] resultcode 0 is the success case: the C else branch at natpmp.c:265 follows after this match
            0 => {}
//| 			case 1:
//| 				n = NATPMP_ERR_UNSUPPORTEDVERSION;
//| 				break;
            1 => return NATPMP_ERR_UNSUPPORTEDVERSION,
//| 			case 2:
//| 				n = NATPMP_ERR_NOTAUTHORIZED;
//| 				break;
            2 => return NATPMP_ERR_NOTAUTHORIZED,
//| 			case 3:
//| 				n = NATPMP_ERR_NETWORKFAILURE;
//| 				break;
            3 => return NATPMP_ERR_NETWORKFAILURE,
//| 			case 4:
//| 				n = NATPMP_ERR_OUTOFRESOURCES;
//| 				break;
            4 => return NATPMP_ERR_OUTOFRESOURCES,
//| 			case 5:
//| 				n = NATPMP_ERR_UNSUPPORTEDOPCODE;
//| 				break;
            5 => return NATPMP_ERR_UNSUPPORTEDOPCODE,
//| 			default:
//| 				n = NATPMP_ERR_UNDEFINEDERROR;
//| 			}
            _ => return NATPMP_ERR_UNDEFINEDERROR,
        }
//| 		} else {
//| 			response->type = buf[1] & 0x7f;
        response.kind = u16::from(buf[1] & 0x7f);
//| 			if(buf[1] == 128) {
        if buf[1] == 128 {
//| 				//response->publicaddress.addr = *((uint32_t *)(buf + 8));
//| 				response->pnu.publicaddress.addr.s_addr = *((uint32_t *)(buf + 8));
            response.public_address = Ipv4Addr::new(buf[8], buf[9], buf[10], buf[11]);
//| 				n = 0;
            return 0;
        }
//| 			} else {
//| 				/* check that the private port matches our current request */
//| 				if(*(uint16_t*)(p->pending_request + 4) == *((uint16_t*)(buf + 8))) {
//| 					response->pnu.newportmapping.privateport = ntohs(*((uint16_t*)(buf + 8)));
//| 					response->pnu.newportmapping.mappedpublicport = ntohs(*((uint16_t*)(buf + 10)));
//| 					response->pnu.newportmapping.lifetime = ntohl(*((uint32_t*)(buf + 12)));
//| 					n = 0;
//| 				} else {
//| 					/* ignore the old response and continue waiting */
//| 					n = NATPMP_TRYAGAIN;
//| 				}
// [no-equivalent: the Rust code returns early on the mismatch: the if and else branches of 273-281 swap, so the else branch (278-281) is the `return NATPMP_TRYAGAIN` below and 274-277 are the three assignments after it]
        // A reply for another private port than our pending request is an old one: ignore it and keep waiting.
        if self.pending_request[4..6] != buf[8..10] {
            return NATPMP_TRYAGAIN;
        }
// natpmp.c:274
        response.private_port = u16::from_be_bytes([buf[8], buf[9]]);
// natpmp.c:275
        response.mapped_public_port = u16::from_be_bytes([buf[10], buf[11]]);
// natpmp.c:276
        response.lifetime = u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]);
//| 			}
//| 		}
//| 	}
//| 	return n;
//| }
//|
// [no-equivalent: 282-284: closing braces of the nested else branches (early returns in Rust); 285 is this return]
        0
    }

//| NATPMP_LIBSPEC int readnatpmpresponseorretry(natpmp_t * p, natpmpresp_t * response)
//| {
//| 	int n;
    /// `readnatpmpresponseorretry`: as `read_response`, plus retransmission with exponential back-off while waiting.
    pub(crate) fn read_response_or_retry(&mut self, response: &mut natpmp_response) -> i32 {
//| 	if(!p || !response)
//| 		return NATPMP_ERR_INVALIDARGS;
// [no-equivalent: null check of p and response: both are references]
//| 	if(!p->has_pending_request)
        if !self.has_pending_request {
//| 		return NATPMP_ERR_NOPENDINGREQ;
            return NATPMP_ERR_NOPENDINGREQ;
        }
//| 	n = readnatpmpresponse(p, response);
        let mut n = self.read_response(response);
//| 	if(n<0) {
//| 		if(n==NATPMP_TRYAGAIN) {
//| 			struct timeval now;
//| 			gettimeofday(&now, NULL);	// check errors !
//| 			if(timercmp(&now, &p->retry_time, >=)) {
//| 				int delay, r;
//| 				if(p->try_number >= NATPMP_MAX_RETRIES) {
//| 					return NATPMP_ERR_NOGATEWAYSUPPORT;
//| 				}
//| 				/*printf("retry! %d\n", p->try_number);*/
//| 				delay = 250 * (1<<p->try_number);	// ms
//| 				/*for(i=0; i<p->try_number; i++)
//| 					delay += delay;*/
//| 				p->retry_time.tv_sec += (delay / 1000);
//| 				p->retry_time.tv_usec += (delay % 1000) * 1000;
//| 				if(p->retry_time.tv_usec >= 1000000) {
//| 					p->retry_time.tv_usec -= 1000000;
//| 					p->retry_time.tv_sec++;
//| 				}
//| 				p->try_number++;
//| 				r = sendpendingrequest(p);
//| 				if(r<0)
//| 					return r;
//| 			}
//| 		}
// [gap: Rust-only] the branches are in the swapped order: the Rust code tests n >= 0 (the C else at 321) first; the n < 0 branch above is the `else if` below, whose lines name their natpmp.c lines
        if n >= 0 {
            // A reply of another type answers an earlier request (latency, retries): keep waiting without a resend.
//| 	} else {
//| 		// check the response type
//| 		// we may receive reply from another type being reply to previous request because of network latency and retry mechanisms
//| 		if (p->pending_request[1] != response->type) {
            if self.pending_request[1] != response.kind as u8 {
//| 			n = NATPMP_TRYAGAIN;
//| 			// not a timeout : DON'T increment p->try_number and keep p->retry_time to trigger immediate receive retry, without new sending
                n = NATPMP_TRYAGAIN;
            } else {
//| 		} else {
//| 			p->has_pending_request = 0;
                self.has_pending_request = false;
            }
// natpmp.c:296-300: n < 0, n == NATPMP_TRYAGAIN, now >= retry_time (timercmp); 298-299 are the Instant::now() read
        } else if n == NATPMP_TRYAGAIN && Instant::now() >= self.retry_time {
// natpmp.c:301-302
            if self.try_number >= NATPMP_MAX_RETRIES {
// natpmp.c:303
                return NATPMP_ERR_NOGATEWAYSUPPORT;
            }
// natpmp.c:305-314: delay = 250 * (1 << try_number) ms added to retry_time; the tv_sec/tv_usec carry is the Duration addition
            self.retry_time += Duration::from_millis(250 * (1u64 << self.try_number));
// natpmp.c:315
            self.try_number += 1;
// natpmp.c:316
            let r = self.send_pending_request();
// natpmp.c:317-318
            if r < 0 {
                return r;
            }
        }
//| 		}
//| 	}
//| 	return n;
//| }
// [no-equivalent: 329-330: closing braces of the branches; 331 is this return]
        n
    }
}
//|
//| #ifdef ENABLE_STRNATPMPERR
//| NATPMP_LIBSPEC const char * strnatpmperr(int r)
//| {
//| 	const char * s;
//| 	switch(r) {
//| 	case NATPMP_ERR_INVALIDARGS:
//| 		s = "invalid arguments";
//| 		break;
//| 	case NATPMP_ERR_SOCKETERROR:
//| 		s = "socket() failed";
//| 		break;
//| 	case NATPMP_ERR_CANNOTGETGATEWAY:
//| 		s = "cannot get default gateway ip address";
//| 		break;
//| 	case NATPMP_ERR_CLOSEERR:
//| #ifdef _WIN32
//| 		s = "closesocket() failed";
//| #else
//| 		s = "close() failed";
//| #endif
//| 		break;
//| 	case NATPMP_ERR_RECVFROM:
//| 		s = "recvfrom() failed";
//| 		break;
//| 	case NATPMP_ERR_NOPENDINGREQ:
//| 		s = "no pending request";
//| 		break;
//| 	case NATPMP_ERR_NOGATEWAYSUPPORT:
//| 		s = "the gateway does not support nat-pmp";
//| 		break;
//| 	case NATPMP_ERR_CONNECTERR:
//| 		s = "connect() failed";
//| 		break;
//| 	case NATPMP_ERR_WRONGPACKETSOURCE:
//| 		s = "packet not received from the default gateway";
//| 		break;
//| 	case NATPMP_ERR_SENDERR:
//| 		s = "send() failed";
//| 		break;
//| 	case NATPMP_ERR_FCNTLERROR:
//| 		s = "fcntl() failed";
//| 		break;
//| 	case NATPMP_ERR_GETTIMEOFDAYERR:
//| 		s = "gettimeofday() failed";
//| 		break;
//| 	case NATPMP_ERR_UNSUPPORTEDVERSION:
//| 		s = "unsupported nat-pmp version error from server";
//| 		break;
//| 	case NATPMP_ERR_UNSUPPORTEDOPCODE:
//| 		s = "unsupported nat-pmp opcode error from server";
//| 		break;
//| 	case NATPMP_ERR_UNDEFINEDERROR:
//| 		s = "undefined nat-pmp server error";
//| 		break;
//| 	case NATPMP_ERR_NOTAUTHORIZED:
//| 		s = "not authorized";
//| 		break;
//| 	case NATPMP_ERR_NETWORKFAILURE:
//| 		s = "network failure";
//| 		break;
//| 	case NATPMP_ERR_OUTOFRESOURCES:
//| 		s = "nat-pmp server out of resources";
//| 		break;
//| 	default:
//| 		s = "Unknown libnatpmp error";
//| 	}
//| 	return s;
//| }
//| #endif
//|
// [no-equivalent: strnatpmperr (334-403) is ported as fn strnatpmperr above, before the natpmp.c section: line-check needs the C lines in file order. 349-351 (_WIN32 closesocket text) and the ENABLE_STRNATPMPERR guard (334, 402) have no Rust line; the Rust arms name the lines they port]

impl tr_natpmp {
    // One send helper (log + return code) for both mapping and unmapping requests.
    fn send_mapping_request(&mut self, private_port: u16, public_port: u16, lifetime: u32) -> i32 {
        let val = self.natpmp_.send_new_port_mapping_request(NATPMP_PROTOCOL_TCP, private_port, public_port, lifetime);
        log_val("sendnewportmappingrequest", val);
        val
    }

    // One receive helper (log + return code + reply) for the three Recv states.
    fn recv_response(&mut self) -> (i32, natpmp_response) {
        let mut response = natpmp_response::default();
        let val = self.natpmp_.read_response_or_retry(&mut response);
        log_val("readnatpmpresponseorretry", val);
        (val, response)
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
