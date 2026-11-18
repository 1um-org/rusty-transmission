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
        // SAFETY: tr_strerror returns a NUL-terminated message (static or owned by libc).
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
                    tr_logAddInfo!(shim::fmt_runtime(__!(b"Found public address '{address}'"), &[("address", &B(address_s.as_bytes()) as &dyn std::fmt::Display)]));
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
                    tr_logAddInfo!(shim::fmt_runtime(__!(b"Port {port} forwarded successfully"), &[("port", &self.local_port_.host() as &dyn std::fmt::Display)]));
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

/// `NATPMP_PORT`: the gateway listens for NAT-PMP requests on this UDP port.
const NATPMP_PORT: u16 = 5351;
/// `NATPMP_MAX_RETRIES`
const NATPMP_MAX_RETRIES: u32 = 9;
/// `NATPMP_PROTOCOL_TCP`
pub(crate) const NATPMP_PROTOCOL_TCP: i32 = 2;
/// `NATPMP_PROTOCOL_UDP`
pub(crate) const NATPMP_PROTOCOL_UDP: i32 = 1;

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

/// `strnatpmperr`: the libnatpmp message of a return code (Unix wording).
pub(crate) fn strnatpmperr(r: i32) -> &'static str {
    match r {
        NATPMP_ERR_INVALIDARGS => "invalid arguments",
        NATPMP_ERR_SOCKETERROR => "socket() failed",
        NATPMP_ERR_CANNOTGETGATEWAY => "cannot get default gateway ip address",
        NATPMP_ERR_CLOSEERR => "close() failed",
        NATPMP_ERR_RECVFROM => "recvfrom() failed",
        NATPMP_ERR_NOPENDINGREQ => "no pending request",
        NATPMP_ERR_NOGATEWAYSUPPORT => "the gateway does not support nat-pmp",
        NATPMP_ERR_CONNECTERR => "connect() failed",
        NATPMP_ERR_WRONGPACKETSOURCE => "packet not received from the default gateway",
        NATPMP_ERR_SENDERR => "send() failed",
        NATPMP_ERR_FCNTLERROR => "fcntl() failed",
        NATPMP_ERR_GETTIMEOFDAYERR => "gettimeofday() failed",
        NATPMP_ERR_UNSUPPORTEDVERSION => "unsupported nat-pmp version error from server",
        NATPMP_ERR_UNSUPPORTEDOPCODE => "unsupported nat-pmp opcode error from server",
        NATPMP_ERR_UNDEFINEDERROR => "undefined nat-pmp server error",
        NATPMP_ERR_NOTAUTHORIZED => "not authorized",
        NATPMP_ERR_NETWORKFAILURE => "network failure",
        NATPMP_ERR_OUTOFRESOURCES => "nat-pmp server out of resources",
        _ => "Unknown libnatpmp error",
    }
}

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

#[cfg(not(target_os = "linux"))]
fn default_gateway() -> Option<Ipv4Addr> {
    None
}

/// What a NAT-PMP reply carried (`natpmpresp_t`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct natpmp_response {
    pub(crate) kind: u16,
    pub(crate) public_address: Ipv4Addr,
    pub(crate) private_port: u16,
    pub(crate) mapped_public_port: u16,
    pub(crate) lifetime: u32,
}

impl Default for natpmp_response {
    fn default() -> Self {
        Self { kind: 0, public_address: Ipv4Addr::UNSPECIFIED, private_port: 0, mapped_public_port: 0, lifetime: 0 }
    }
}

/// One NAT-PMP conversation with the gateway (`natpmp_t`): a connected non-blocking UDP socket and the pending request.
pub(crate) struct natpmp_client {
    socket: Option<UdpSocket>,
    gateway: Ipv4Addr,
    has_pending_request: bool,
    pending_request: [u8; 12],
    pending_request_len: usize,
    try_number: u32,
    retry_time: Instant,
}

impl natpmp_client {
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

    /// `initnatpmp`: 0 or a negative `NATPMP_ERR_*`; `forced` replaces the default gateway lookup.
    pub(crate) fn init(&mut self, forced: Option<Ipv4Addr>) -> i32 {
        *self = Self::new();
        let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else {
            return NATPMP_ERR_SOCKETERROR;
        };
        if socket.set_nonblocking(true).is_err() {
            return NATPMP_ERR_FCNTLERROR;
        }
        // [deviation: port_forwarding_natpmp.010] non-Linux hosts: no gateway lookup, always NATPMP_ERR_CANNOTGETGATEWAY
        let Some(gateway) = forced.or_else(default_gateway) else {
            return NATPMP_ERR_CANNOTGETGATEWAY;
        };
        self.gateway = gateway;
        if socket.connect(SocketAddrV4::new(gateway, NATPMP_PORT)).is_err() {
            return NATPMP_ERR_CONNECTERR;
        }
        self.socket = Some(socket);
        0
    }

    /// `sendpendingrequest`: the bytes sent, or `NATPMP_ERR_SENDERR`.
    pub(crate) fn send_pending_request(&self) -> i32 {
        match self.socket.as_ref().map(|s| s.send(&self.pending_request[..self.pending_request_len])) {
            Some(Ok(n)) => n as i32,
            _ => NATPMP_ERR_SENDERR,
        }
    }

    /// `sendnatpmprequest`: first transmission of the pending request, retry timer 250 ms.
    pub(crate) fn send_request(&mut self) -> i32 {
        self.has_pending_request = true;
        self.try_number = 1;
        let n = self.send_pending_request();
        self.retry_time = Instant::now() + Duration::from_millis(250);
        n
    }

    /// `sendpublicaddressrequest` (RFC 6886 3.2: version 0, opcode 0).
    pub(crate) fn send_public_address_request(&mut self) -> i32 {
        self.pending_request[0] = 0;
        self.pending_request[1] = 0;
        self.pending_request_len = 2;
        self.send_request()
    }

    /// `sendnewportmappingrequest` (RFC 6886 3.3: version 0, opcode 1 UDP or 2 TCP, big-endian ports and lifetime).
    pub(crate) fn send_new_port_mapping_request(&mut self, protocol: i32, private_port: u16, public_port: u16, lifetime: u32) -> i32 {
        if protocol != NATPMP_PROTOCOL_TCP && protocol != NATPMP_PROTOCOL_UDP {
            return NATPMP_ERR_INVALIDARGS;
        }
        self.pending_request[0] = 0;
        self.pending_request[1] = protocol as u8;
        self.pending_request[2] = 0;
        self.pending_request[3] = 0;
        self.pending_request[4..6].copy_from_slice(&private_port.to_be_bytes());
        self.pending_request[6..8].copy_from_slice(&public_port.to_be_bytes());
        self.pending_request[8..12].copy_from_slice(&lifetime.to_be_bytes());
        self.pending_request_len = 12;
        self.send_request()
    }

    /// `readnatpmpresponse`: 0 with `response` filled, `NATPMP_TRYAGAIN`, or a negative `NATPMP_ERR_*`.
    pub(crate) fn read_response(&mut self, response: &mut natpmp_response) -> i32 {
        let Some(socket) = self.socket.as_ref() else {
            return NATPMP_ERR_RECVFROM;
        };
        // [deviation: port_forwarding_natpmp.011] a reply shorter than 16 bytes is parsed from the zero-filled buffer
        let mut buf = [0u8; 16];
        let from = match socket.recv_from(&mut buf) {
            Ok((_, from)) => from,
            Err(e) if e.kind() == ErrorKind::WouldBlock => return NATPMP_TRYAGAIN,
            Err(e) if e.kind() == ErrorKind::ConnectionRefused => return NATPMP_ERR_NOGATEWAYSUPPORT,
            Err(_) => return NATPMP_ERR_RECVFROM,
        };
        if !matches!(from, SocketAddr::V4(a) if *a.ip() == self.gateway) {
            return NATPMP_ERR_WRONGPACKETSOURCE;
        }
        let resultcode = u16::from_be_bytes([buf[2], buf[3]]);
        if buf[0] != 0 {
            return NATPMP_ERR_UNSUPPORTEDVERSION;
        }
        if !(128..=130).contains(&buf[1]) {
            return NATPMP_ERR_UNSUPPORTEDOPCODE;
        }
        match resultcode {
            0 => {}
            1 => return NATPMP_ERR_UNSUPPORTEDVERSION,
            2 => return NATPMP_ERR_NOTAUTHORIZED,
            3 => return NATPMP_ERR_NETWORKFAILURE,
            4 => return NATPMP_ERR_OUTOFRESOURCES,
            5 => return NATPMP_ERR_UNSUPPORTEDOPCODE,
            _ => return NATPMP_ERR_UNDEFINEDERROR,
        }
        response.kind = u16::from(buf[1] & 0x7f);
        if buf[1] == 128 {
            response.public_address = Ipv4Addr::new(buf[8], buf[9], buf[10], buf[11]);
            return 0;
        }
        // A reply for another private port than our pending request is an old one: ignore it and keep waiting.
        if self.pending_request[4..6] != buf[8..10] {
            return NATPMP_TRYAGAIN;
        }
        response.private_port = u16::from_be_bytes([buf[8], buf[9]]);
        response.mapped_public_port = u16::from_be_bytes([buf[10], buf[11]]);
        response.lifetime = u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]);
        0
    }

    /// `readnatpmpresponseorretry`: as `read_response`, plus retransmission with exponential back-off while waiting.
    pub(crate) fn read_response_or_retry(&mut self, response: &mut natpmp_response) -> i32 {
        if !self.has_pending_request {
            return NATPMP_ERR_NOPENDINGREQ;
        }
        let mut n = self.read_response(response);
        if n >= 0 {
            // A reply of another type answers an earlier request (latency, retries): keep waiting without a resend.
            if self.pending_request[1] != response.kind as u8 {
                n = NATPMP_TRYAGAIN;
            } else {
                self.has_pending_request = false;
            }
        } else if n == NATPMP_TRYAGAIN && Instant::now() >= self.retry_time {
            if self.try_number >= NATPMP_MAX_RETRIES {
                return NATPMP_ERR_NOGATEWAYSUPPORT;
            }
            self.retry_time += Duration::from_millis(250 * (1u64 << self.try_number));
            self.try_number += 1;
            let r = self.send_pending_request();
            if r < 0 {
                return r;
            }
        }
        n
    }
}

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
