use crate::*;
use std::ffi::{c_char, CStr};
//@ upstream: libtransmission/port-forwarding-upnp.h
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
//| /**
//|  * @addtogroup port_forwarding Port Forwarding
//|  * @{
//|  */
//|
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| class tr_port;
// [no-equivalent: forward declaration]
//| struct tr_upnp;
// [no-equivalent: forward declaration]
//|
//| tr_upnp* tr_upnpInit();
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_upnpClose(tr_upnp* handle);
// [no-equivalent: declaration; definition in source section]
//|
//| tr_port_forwarding_state tr_upnpPulse(
//|     tr_upnp* handle,
//|     tr_port advertised_port,
//|     tr_port local_port,
//|     bool is_enabled,
//|     bool do_port_check,
//|     std::string bindaddr);
// [no-equivalent: declaration; definition in source section]
//|
//| /* @} */

//@ upstream: libtransmission/port-forwarding-upnp.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include <miniupnpc/miniupnpc.h>
use tr_miniupnpc_sys::*;
//| #include <miniupnpc/upnpcommands.h>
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
use crate::net::*;
//| #include "libtransmission/port-forwarding-upnp.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h" // TrAddrStrlen
use crate::tr_macros::*;
//| #include "libtransmission/utils.h" // for _(), tr_strerror()
use crate::utils::*;
//|
//| #ifndef MINIUPNPC_API_VERSION
// [no-equivalent-block: inactive configuration (MINIUPNPC_API_VERSION)]
//| #error miniupnpc >= 1.7 is required
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| enum class UpnpState : uint8_t
//| {
//|     Idle,
impl UpnpState {
    pub const Idle: UpnpState = UpnpState(0);
}
//|     WillDiscover, // next action is upnpDiscover()
impl UpnpState {
    pub const WillDiscover: UpnpState = UpnpState(UpnpState::Idle.0 + 1);
}
//|     Discovering, // currently making blocking upnpDiscover() call in a worker thread
impl UpnpState {
    pub const Discovering: UpnpState = UpnpState(UpnpState::WillDiscover.0 + 1);
}
//|     WillMap, // next action is UPNP_AddPortMapping()
impl UpnpState {
    pub const WillMap: UpnpState = UpnpState(UpnpState::Discovering.0 + 1);
}
//|     WillUnmap // next action is UPNP_DeletePortMapping()
impl UpnpState {
    pub const WillUnmap: UpnpState = UpnpState(UpnpState::WillMap.0 + 1);
}
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
struct UpnpState(pub u8);
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]

//|
//| struct tr_upnp
//| {
//|     tr_upnp() = default;
impl tr_upnp {
    pub fn new() -> Self {
        Self::with_seam(std::sync::Arc::new(RealMiniupnpc))
    }
    // [deviation: port_forwarding_upnp.012] the miniupnpc calls go through a replaceable seam (RW-28)
    fn with_seam(mpc: std::sync::Arc<dyn Miniupnpc>) -> Self {
        Self {
            // SAFETY: UPNPUrls is plain C data; all-zero bytes is its `= {}` initial value.
            urls: unsafe { std::mem::zeroed() },
            // SAFETY: IGDdatas is plain C data; all-zero bytes is its `= {}` initial value.
            data: unsafe { std::mem::zeroed() },
            advertised_port: tr_port::new(),
            local_port: tr_port::new(),
            lanaddr: Vec::new(),
            isMapped: false,
            state: UpnpState::WillDiscover,
            discover_future: None,
            discover_handoff: Default::default(),
            mpc: mpc,
        }
    }
}
//|     tr_upnp(tr_upnp&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_upnp(tr_upnp const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_upnp& operator=(tr_upnp&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_upnp& operator=(tr_upnp const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_upnp()
//|     {
impl Drop for tr_upnp {
    fn drop(&mut self) {
//|         TR_ASSERT(!isMapped);
TR_ASSERT!(!self.isMapped);
//|         TR_ASSERT(state == UpnpState::Idle || state == UpnpState::WillDiscover || state == UpnpState::Discovering);
TR_ASSERT!(self.state == UpnpState::Idle || self.state == UpnpState::WillDiscover || self.state == UpnpState::Discovering);
//|
let mpc = self.mpc.clone();
close_discover(self, |d| mpc.free_devlist(d));
//|         FreeUPNPUrls(&urls);
self.mpc.free_urls(&mut self.urls);
//|     }
    }
}
//|
//|     UPNPUrls urls = {};
// [no-equivalent: field; see struct tr_upnp below]
//|     IGDdatas data = {};
// [no-equivalent: field; see struct tr_upnp below]
//|     tr_port advertised_port;
// [no-equivalent: field; see struct tr_upnp below]
//|     tr_port local_port;
// [no-equivalent: field; see struct tr_upnp below]
//|     std::string lanaddr;
// [no-equivalent: field; see struct tr_upnp below]
//|     bool isMapped = false;
// [no-equivalent: field; see struct tr_upnp below]
//|     UpnpState state = UpnpState::WillDiscover;
// [no-equivalent: field; see struct tr_upnp below]
//|
//|     // Used to return the results of upnpDiscover() from a worker thread
//|     // to be processed without blocking in tr_upnpPulse().
//|     // This will be pending while the state is UpnpState::DISCOVERING.
//|     std::optional<std::future<UPNPDev*>> discover_future;
// [no-equivalent: field; see struct tr_upnp below]
//| };
#[repr(C)]
pub struct tr_upnp {
    pub urls: UPNPUrls,
    pub data: IGDdatas,
    pub advertised_port: tr_port,
    pub local_port: tr_port,
    pub lanaddr: Vec<u8>,
    pub isMapped: bool,
    pub state: UpnpState,
    pub discover_future: Option<shim::Future<*mut UPNPDev>>,
    // [deviation: port_forwarding_upnp.012] shared with the detached discover thread (BUG-43d)
    pub discover_handoff: std::sync::Arc<std::sync::Mutex<DiscoverHandoff>>,
    // [deviation: port_forwarding_upnp.012] miniupnpc seam; the real library unless a test replaces it (RW-28)
    mpc: std::sync::Arc<dyn Miniupnpc>,
}
impl Default for tr_upnp {
    fn default() -> Self {
        Self::new()
    }
}

//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| constexpr auto port_fwd_state(UpnpState upnp_state, bool is_mapped)
//| {
fn port_fwd_state(upnp_state: UpnpState, is_mapped: bool) -> tr_port_forwarding_state {
//|     switch (upnp_state)
//|     {
match upnp_state {
//|     case UpnpState::WillDiscover:
//|     case UpnpState::Discovering:
UpnpState::WillDiscover | UpnpState::Discovering => {
//|         return TR_PORT_UNMAPPED;
return TR_PORT_UNMAPPED;
}
//|
//|     case UpnpState::WillMap:
UpnpState::WillMap => {
//|         return TR_PORT_MAPPING;
return TR_PORT_MAPPING;
}
//|
//|     case UpnpState::WillUnmap:
UpnpState::WillUnmap => {
//|         return TR_PORT_UNMAPPING;
return TR_PORT_UNMAPPING;
}
//|
//|     case UpnpState::Idle:
UpnpState::Idle => {
//|         return is_mapped ? TR_PORT_MAPPED : TR_PORT_UNMAPPED;
return if is_mapped { TR_PORT_MAPPED } else { TR_PORT_UNMAPPED };
}
//|
//|     default: // UpnpState::FAILED:
_ => {
//|         return TR_PORT_ERROR;
return TR_PORT_ERROR;
}
//|     }
}
//| }
}

//|
//| [[nodiscard]] UPNPDev* upnp_discover(int msec, char const* bindaddr)
//| {
fn upnp_discover(mpc: &dyn Miniupnpc, msec: i32, bindaddr: *const c_char) -> *mut UPNPDev {
//|     UPNPDev* ret = nullptr;
let mut ret: *mut UPNPDev = std::ptr::null_mut();
//|     auto have_err = bool{};
let mut have_err: bool = false;
//|
//|     // MINIUPNPC_API_VERSION >= 8 (adds ipv6 and error args)
//|     int err = UPNPDISCOVER_SUCCESS;
let mut err: i32 = UPNPDISCOVER_SUCCESS as i32;
//|
//| #if (MINIUPNPC_API_VERSION >= 14) // adds ttl
// [no-equivalent: preprocessor directive]
//|     ret = upnpDiscover(msec, bindaddr, nullptr, 0, 0, 2, &err);
ret = mpc.discover(msec, bindaddr, &mut err);
//| #else
// [no-equivalent-block: inactive configuration (MINIUPNPC_API_VERSION >= 14)]
//|     ret = upnpDiscover(msec, bindaddr, nullptr, 0, 0, &err);
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     have_err = err != UPNPDISCOVER_SUCCESS;
have_err = err != UPNPDISCOVER_SUCCESS as i32;
//|
//|     if (have_err)
//|     {
if have_err {
//|         tr_logAddDebug(fmt::format("upnpDiscover failed: {} ({})", tr_strerror(errno), errno));
// [upstream-bug: UB-port_forwarding_upnp-002]
// [deviation: port_forwarding_upnp.002]
// [deviation: port_forwarding_upnp.013] BUG-43d: log the miniupnpc code, not errno
upnp_log!(mpc, TR_LOG_DEBUG, discover_error_message(err));
//|     }
}
//|
//|     return ret;
return ret;
//| }
}

//|
//| [[nodiscard]] int get_specific_port_mapping_entry(tr_upnp const* handle, char const* proto)
//| {
fn get_specific_port_mapping_entry(handle: &tr_upnp, proto: &CStr) -> i32 {
//|     auto int_client = std::array<char, 16>{};
// [no-equivalent: int_client lives in the miniupnpc seam]
//|     auto int_port = std::array<char, 6>{};
// [no-equivalent: int_port lives in the miniupnpc seam]
//|
//|     auto const port_str = std::to_string(handle->advertised_port.host());
let port_str = bformat!("{}", handle.advertised_port.host());
//|
//| #if (MINIUPNPC_API_VERSION >= 10) /* adds remoteHost arg */
// [no-equivalent: preprocessor directive]
//|     int const err = UPNP_GetSpecificPortMappingEntry(
//|         handle->urls.controlURL,
//|         handle->data.first.servicetype,
//|         port_str.c_str(),
//|         proto,
//|         nullptr /*remoteHost*/,
//|         std::data(int_client),
//|         std::data(int_port),
//|         nullptr /*desc*/,
//|         nullptr /*enabled*/,
//|         nullptr /*duration*/);
let err: i32 = handle.mpc.get_specific_port_mapping_entry(&handle.urls, &handle.data, &port_str, proto);
//| #else // MINIUPNPC_API_VERSION >= 8 (adds desc, enabled and leaseDuration args)
// [no-equivalent-block: inactive configuration (MINIUPNPC_API_VERSION >= 10)]
//|     int const err = UPNP_GetSpecificPortMappingEntry(
//|         handle->urls.controlURL,
//|         handle->data.first.servicetype,
//|         port_str.c_str(),
//|         proto,
//|         std::data(int_client),
//|         std::data(int_port),
//|         nullptr /*desc*/,
//|         nullptr /*enabled*/,
//|         nullptr /*duration*/);
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return err;
return err;
//| }
}

//|
//| [[nodiscard]] int upnp_add_port_mapping(
//|     tr_upnp const* handle,
//|     char const* proto,
//|     tr_port advertised_port,
//|     tr_port local_port,
//|     char const* desc)
//| {
fn upnp_add_port_mapping(
    handle: &tr_upnp,
    proto: &CStr,
    advertised_port: tr_port,
    local_port: tr_port,
    desc: &[u8],
) -> i32 {
//|     int const old_errno = errno;
let old_errno: i32 = shim::errno();
//|     errno = 0;
shim::set_errno(0);
//|
//|     auto const advertised_port_str = std::to_string(advertised_port.host());
let advertised_port_str = bformat!("{}", advertised_port.host());
//|     auto const local_port_str = std::to_string(local_port.host());
let local_port_str = bformat!("{}", local_port.host());
//|
//|     // MINIUPNPC_API_VERSION >= 8
//|     int const err = UPNP_AddPortMapping(
//|         handle->urls.controlURL,
//|         handle->data.first.servicetype,
//|         advertised_port_str.c_str(),
//|         local_port_str.c_str(),
//|         handle->lanaddr.c_str(),
//|         desc,
//|         proto,
//|         nullptr,
//|         nullptr);
let err: i32 = handle.mpc.add_port_mapping(&handle.urls, &handle.data, &advertised_port_str, &local_port_str, &handle.lanaddr, desc, proto);
//|
//|     if (err != 0)
//|     {
if err != 0 {
//|         tr_logAddDebug(fmt::format("{} Port forwarding failed with error {}: {} ({})", proto, err, tr_strerror(errno), errno));
// [deviation: port_forwarding_upnp.003]
let proto_s = shim::B(proto.to_bytes());
// [deviation: port_forwarding_upnp.013] BUG-43d: log the miniupnpc code, not errno
let strerr = shim::B(upnp_error_text(err));
upnp_log!(handle.mpc, TR_LOG_DEBUG, bformat!("{} Port forwarding failed with error {}: {}", proto_s, err, strerr));
//|     }
}
//|
//|     errno = old_errno;
shim::set_errno(old_errno);
//|     return err;
return err;
//| }
}

//|
//| void tr_upnpDeletePortMapping(tr_upnp const* handle, char const* proto, tr_port advertised_port)
//| {
fn tr_upnpDeletePortMapping(handle: &tr_upnp, proto: &CStr, advertised_port: tr_port) {
//|     auto const port_str = std::to_string(advertised_port.host());
let port_str = bformat!("{}", advertised_port.host());
//|
//|     UPNP_DeletePortMapping(handle->urls.controlURL, handle->data.first.servicetype, port_str.c_str(), proto, nullptr);
let code: i32 = handle.mpc.delete_port_mapping(&handle.urls, &handle.data, &port_str, proto);
// [deviation: port_forwarding_upnp.014] BUG-43d: report a non-success unmap (was discarded)
if let Some(msg) = delete_mapping_error(proto, advertised_port, code) {
    upnp_log!(handle.mpc, TR_LOG_WARN, msg);
}
//| }
}

//|
//| enum : uint8_t
//| {
//|     UPNP_IGD_NONE = 0,
const UPNP_IGD_NONE: u8 = 0;
//|     UPNP_IGD_VALID_CONNECTED = 1,
const UPNP_IGD_VALID_CONNECTED: u8 = 1;
//|     UPNP_IGD_VALID_NOT_CONNECTED = 2,
const UPNP_IGD_VALID_NOT_CONNECTED: u8 = 2;
//|     UPNP_IGD_INVALID = 3
const UPNP_IGD_INVALID: u8 = 3;
//| };

//|
//| auto* discover_thread_func(std::string bindaddr) // NOLINT performance-unnecessary-value-param
//| {
fn discover_thread_func(mpc: &dyn Miniupnpc, bindaddr: Vec<u8>) -> *mut UPNPDev {
//|     // If multicastif is not NULL, it will be used instead of the default
//|     // multicast interface for sending SSDP discover packets.
//|     char const* multicastif = std::empty(bindaddr) ? nullptr : bindaddr.c_str();
let bindaddr_c = shim::c_str(&bindaddr);
let multicastif: *const c_char = if bindaddr.is_empty() {
    std::ptr::null()
} else {
    bindaddr_c.as_ptr()
};
//|     return upnp_discover(2000, multicastif);
return upnp_discover(mpc, 2000, multicastif);
//| }
}

//|
//| template<typename T>
//| bool is_future_ready(std::future<T> const& future)
//| {
fn is_future_ready<T>(future: &shim::Future<T>) -> bool {
//|     return future.wait_for(std::chrono::seconds(0)) == std::future_status::ready;
return future.wait_for(shim::seconds(0));
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| tr_upnp* tr_upnpInit()
//| {
pub fn tr_upnpInit() -> Box<tr_upnp> {
//|     return new tr_upnp();
return Box::new(tr_upnp::new());
//| }
}

//|
//| void tr_upnpClose(tr_upnp* handle)
//| {
pub fn tr_upnpClose(handle: Option<Box<tr_upnp>>) {
//|     delete handle;
drop(handle);
//| }
}

//|
//| tr_port_forwarding_state tr_upnpPulse(
//|     tr_upnp* handle,
//|     tr_port advertised_port,
//|     tr_port local_port,
//|     bool is_enabled,
//|     bool do_port_check,
//|     std::string bindaddr)
//| {
pub fn tr_upnpPulse(
    handle: &mut tr_upnp,
    advertised_port: tr_port,
    local_port: tr_port,
    is_enabled: bool,
    do_port_check: bool,
    bindaddr: Vec<u8>,
) -> tr_port_forwarding_state {
//|     if (is_enabled && handle->state == UpnpState::WillDiscover)
//|     {
if is_enabled && handle.state == UpnpState::WillDiscover {
//|         TR_ASSERT(!handle->discover_future);
TR_ASSERT!(handle.discover_future.is_none());
//|
//|         auto task = std::packaged_task<UPNPDev*(std::string)>{ discover_thread_func };
// [no-equivalent: std::packaged_task; see the shim::Promise form below]
// [deviation: port_forwarding_upnp.001]
let mut promise = shim::Promise::<*mut UPNPDev>::new();
//|         handle->discover_future = task.get_future();
handle.discover_future = Some(promise.get_future());
//|         handle->state = UpnpState::Discovering;
handle.state = UpnpState::Discovering;
//|
//|         std::thread(std::move(task), std::move(bindaddr)).detach();
let promise = shim::AssertSend(promise);
let handoff = handle.discover_handoff.clone();
let mpc = handle.mpc.clone();
std::thread::spawn(move || {
    let mut promise = promise.into_inner();
    deliver_discover_result(&handoff, &mut promise, discover_thread_func(&*mpc, bindaddr), |d| mpc.free_devlist(d));
});
//|     }
}
//|
//|     if (is_enabled && handle->state == UpnpState::Discovering && handle->discover_future &&
//|         is_future_ready(*handle->discover_future))
//|     {
if is_enabled
    && handle.state == UpnpState::Discovering
    && handle.discover_future.is_some()
    && is_future_ready(handle.discover_future.as_ref().unwrap())
{
//|         auto* const devlist = handle->discover_future->get();
let devlist: *mut UPNPDev = handle.discover_future.take().unwrap().get();
//|         handle->discover_future.reset();
handle.discover_future = None;
//|
//|         FreeUPNPUrls(&handle->urls);
handle.mpc.free_urls(&mut handle.urls);
//|         auto lanaddr = std::array<char, TrAddrStrlen>{};
let mut lanaddr = [0u8; TrAddrStrlen as usize];
//|         if (
//| #if (MINIUPNPC_API_VERSION >= 18)
// [no-equivalent: preprocessor directive]
//|             UPNP_GetValidIGD(devlist, &handle->urls, &handle->data, std::data(lanaddr), std::size(lanaddr) - 1, nullptr, 0)
//| #else
// [no-equivalent-block: inactive configuration (MINIUPNPC_API_VERSION >= 18)]
//|             UPNP_GetValidIGD(devlist, &handle->urls, &handle->data, std::data(lanaddr), std::size(lanaddr) - 1)
//| #endif
// [no-equivalent: preprocessor directive]
//|             == UPNP_IGD_VALID_CONNECTED)
//|         {
// [deviation: port_forwarding_upnp.013] BUG-43d: keep the GetValidIGD status for the failure log
let igd_status: i32 = handle.mpc.get_valid_igd(devlist, &mut handle.urls, &mut handle.data, &mut lanaddr);
if igd_status == UPNP_IGD_VALID_CONNECTED as i32
{
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("Found Internet Gateway Device '{url}'")),
//|                     fmt::arg("url", handle->urls.controlURL)));
// [deviation: port_forwarding_upnp.004]
let url_s = shim::B(control_url(handle));
upnp_log!(handle.mpc, TR_LOG_INFO, shim::fmt_runtime(
    __!(b"Found Internet Gateway Device '{url}'"),
    &[("url", &url_s as &dyn std::fmt::Display)],
));
//|             tr_logAddInfo(fmt::format(fmt::runtime(_("Local Address is '{address}'")), fmt::arg("address", lanaddr.data())));
// [deviation: port_forwarding_upnp.005]
let lan = lanaddr_bytes(&lanaddr);
let address_s = shim::B(lan);
upnp_log!(handle.mpc, TR_LOG_INFO, shim::fmt_runtime(__!(b"Local Address is '{address}'"), &[("address", &address_s as &dyn std::fmt::Display)]));
//|             handle->state = UpnpState::Idle;
handle.state = UpnpState::Idle;
//|             handle->lanaddr = std::data(lanaddr);
// [deviation: port_forwarding_upnp.005]
handle.lanaddr = lan.to_vec();
//|         }
}
//|         else
//|         {
else {
//|             handle->state = UpnpState::WillDiscover;
handle.state = UpnpState::WillDiscover;
//|             tr_logAddDebug(fmt::format("UPNP_GetValidIGD failed: {} ({})", tr_strerror(errno), errno));
// [upstream-bug: UB-port_forwarding_upnp-002]
// [deviation: port_forwarding_upnp.006]
upnp_log!(handle.mpc, TR_LOG_DEBUG, valid_igd_error_message(igd_status));
//|             tr_logAddDebug("If your router supports UPnP, please make sure UPnP is enabled!");
upnp_log!(handle.mpc, TR_LOG_DEBUG, b"If your router supports UPnP, please make sure UPnP is enabled!".to_vec());
//|         }
}
//|
//|         freeUPNPDevlist(devlist);
handle.mpc.free_devlist(devlist);
//|     }
}
//|
//|     if (handle->state == UpnpState::Idle && handle->isMapped &&
//|         (!is_enabled || handle->advertised_port != advertised_port || handle->local_port != local_port))
//|     {
if handle.state == UpnpState::Idle
    && handle.isMapped
    && (!is_enabled || handle.advertised_port != advertised_port || handle.local_port != local_port)
{
//|         handle->state = UpnpState::WillUnmap;
handle.state = UpnpState::WillUnmap;
//|     }
}
//|
//|     if (is_enabled && handle->isMapped && do_port_check &&
//|         (get_specific_port_mapping_entry(handle, "TCP") != UPNPCOMMAND_SUCCESS ||
//|          get_specific_port_mapping_entry(handle, "UDP") != UPNPCOMMAND_SUCCESS))
//|     {
if is_enabled
    && handle.isMapped
    && do_port_check
    && (get_specific_port_mapping_entry(handle, c"TCP") != UPNPCOMMAND_SUCCESS as i32
        || get_specific_port_mapping_entry(handle, c"UDP") != UPNPCOMMAND_SUCCESS as i32)
{
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(_("Local port {local_port} is not forwarded to {advertised_port}")),
//|                 fmt::arg("local_port", handle->local_port.host()),
//|                 fmt::arg("advertised_port", handle->advertised_port.host())));
// [deviation: port_forwarding_upnp.007]
upnp_log!(handle.mpc, TR_LOG_INFO, shim::fmt_runtime(
    __!(b"Local port {local_port} is not forwarded to {advertised_port}"),
    &[
        ("local_port", &handle.local_port.host() as &dyn std::fmt::Display),
        ("advertised_port", &handle.advertised_port.host() as &dyn std::fmt::Display),
    ],
));
//|         handle->isMapped = false;
handle.isMapped = false;
//|     }
}
//|
//|     if (handle->state == UpnpState::WillUnmap)
//|     {
if handle.state == UpnpState::WillUnmap {
//|         tr_upnpDeletePortMapping(handle, "TCP", handle->advertised_port);
tr_upnpDeletePortMapping(handle, c"TCP", handle.advertised_port);
//|         tr_upnpDeletePortMapping(handle, "UDP", handle->advertised_port);
tr_upnpDeletePortMapping(handle, c"UDP", handle.advertised_port);
//|
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(_("Stopping port forwarding through '{url}', service '{type}'")),
//|                 fmt::arg("url", handle->urls.controlURL),
//|                 fmt::arg("type", handle->data.first.servicetype)));
// [deviation: port_forwarding_upnp.008]
let url_s = shim::B(control_url(handle));
let type_vec = service_type(handle);
let type_s = shim::B(&type_vec);
upnp_log!(handle.mpc, TR_LOG_INFO, shim::fmt_runtime(
    __!(b"Stopping port forwarding through '{url}', service '{type}'"),
    &[("url", &url_s as &dyn std::fmt::Display), ("type", &type_s as &dyn std::fmt::Display)],
));
//|
//|         handle->isMapped = false;
handle.isMapped = false;
//|         handle->state = UpnpState::Idle;
handle.state = UpnpState::Idle;
//|         handle->advertised_port = {};
handle.advertised_port = tr_port::new();
//|         handle->local_port = {};
handle.local_port = tr_port::new();
//|     }
}
//|
//|     if (handle->state == UpnpState::Idle && is_enabled && !handle->isMapped)
//|     {
if handle.state == UpnpState::Idle && is_enabled && !handle.isMapped {
//|         handle->state = UpnpState::WillMap;
handle.state = UpnpState::WillMap;
//|     }
}
//|
//|     if (handle->state == UpnpState::WillMap)
//|     {
if handle.state == UpnpState::WillMap {
//|         errno = 0;
shim::set_errno(0);
//|
//|         if (handle->urls.controlURL == nullptr)
//|         {
if handle.urls.controlURL.is_null() {
//|             handle->isMapped = false;
handle.isMapped = false;
//|         }
//|         else
//|         {
} else {
//|             auto const desc = fmt::format("Transmission at {:d}", local_port.host());
// [deviation: port_forwarding_upnp.009]
let desc = bformat!("Transmission at {}", local_port.host());
//|             int const err_tcp = upnp_add_port_mapping(handle, "TCP", advertised_port, local_port, desc.c_str());
let err_tcp: i32 = upnp_add_port_mapping(handle, c"TCP", advertised_port, local_port, &desc);
//|             int const err_udp = upnp_add_port_mapping(handle, "UDP", advertised_port, local_port, desc.c_str());
let err_udp: i32 = upnp_add_port_mapping(handle, c"UDP", advertised_port, local_port, &desc);
//|
//|             handle->isMapped = err_tcp == 0 || err_udp == 0;
handle.isMapped = err_tcp == 0 || err_udp == 0;
//|         }
}
//|
//|         tr_logAddDebug(
//|             fmt::format(
//|                 fmt::runtime(_("Port forwarding through '{url}', service '{type}'. (local address: {address}:{port})")),
//|                 fmt::arg("url", handle->urls.controlURL),
//|                 fmt::arg("type", handle->data.first.servicetype),
//|                 fmt::arg("address", handle->lanaddr),
//|                 fmt::arg("port", local_port.host())));
// [upstream-bug: UB-port_forwarding_upnp-001]
// [deviation: port_forwarding_upnp.010]
let url_s = shim::B(control_url(handle));
let type_vec = service_type(handle);
let type_s = shim::B(&type_vec);
upnp_log!(handle.mpc, TR_LOG_DEBUG, shim::fmt_runtime(
    __!(b"Port forwarding through '{url}', service '{type}'. (local address: {address}:{port})"),
    &[
        ("url", &url_s as &dyn std::fmt::Display),
        ("type", &type_s as &dyn std::fmt::Display),
        ("address", &shim::B(&handle.lanaddr) as &dyn std::fmt::Display),
        ("port", &local_port.host() as &dyn std::fmt::Display),
    ],
));
//|
//|         if (handle->isMapped)
//|         {
if handle.isMapped {
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("Forwarded local port {local_port} to {advertised_port}")),
//|                     fmt::arg("local_port", local_port.host()),
//|                     fmt::arg("advertised_port", advertised_port.host())));
// [deviation: port_forwarding_upnp.011]
upnp_log!(handle.mpc, TR_LOG_INFO, shim::fmt_runtime(
    __!(b"Forwarded local port {local_port} to {advertised_port}"),
    &[
        ("local_port", &local_port.host() as &dyn std::fmt::Display),
        ("advertised_port", &advertised_port.host() as &dyn std::fmt::Display),
    ],
));
//|             handle->advertised_port = advertised_port;
handle.advertised_port = advertised_port;
//|             handle->local_port = local_port;
handle.local_port = local_port;
//|         }
}
//|         else
//|         {
else {
//|             tr_logAddInfo(_("If your router supports UPnP, please make sure UPnP is enabled!"));
upnp_log!(handle.mpc, TR_LOG_INFO, __!(b"If your router supports UPnP, please make sure UPnP is enabled!").to_vec());
//|             handle->advertised_port = {};
handle.advertised_port = tr_port::new();
//|             handle->local_port = {};
handle.local_port = tr_port::new();
//|         }
}
//|         handle->state = UpnpState::Idle;
handle.state = UpnpState::Idle;
//|     }
}
//|
//|     return port_fwd_state(handle->state, handle->isMapped);
return port_fwd_state(handle.state, handle.isMapped);
//| }
}

// [deviation: port_forwarding_upnp.012] BUG-43d: discover-thread handoff and miniupnpc error-log seams (stubbable without a gateway)
// Logs a pulse message; the seam sees it first (test transcripts), then it goes to the log as before.
macro_rules! upnp_log {
    ($mpc:expr, $level:expr, $msg:expr) => {{
        let msg: Vec<u8> = $msg;
        $mpc.on_log($level, &msg);
        tr_logAddLevel!($level, msg);
    }};
}
use upnp_log;

// The miniupnpc calls the pulse makes. `RealMiniupnpc` is the FFI; tests replace it per handle.
trait Miniupnpc: Send + Sync {
    fn discover(&self, msec: i32, bindaddr: *const c_char, err: &mut i32) -> *mut UPNPDev;
    fn get_valid_igd(&self, devlist: *mut UPNPDev, urls: &mut UPNPUrls, data: &mut IGDdatas, lanaddr: &mut [u8]) -> i32;
    fn free_urls(&self, urls: &mut UPNPUrls);
    fn free_devlist(&self, devlist: *mut UPNPDev);
    fn get_specific_port_mapping_entry(&self, urls: &UPNPUrls, data: &IGDdatas, port: &[u8], proto: &CStr) -> i32;
    fn add_port_mapping(&self, urls: &UPNPUrls, data: &IGDdatas, ext_port: &[u8], int_port: &[u8], lanaddr: &[u8], desc: &[u8], proto: &CStr) -> i32;
    fn delete_port_mapping(&self, urls: &UPNPUrls, data: &IGDdatas, port: &[u8], proto: &CStr) -> i32;
    fn on_log(&self, _level: tr_log_level, _msg: &[u8]) {}
}

struct RealMiniupnpc;

impl Miniupnpc for RealMiniupnpc {
    fn discover(&self, msec: i32, bindaddr: *const c_char, err: &mut i32) -> *mut UPNPDev {
        // SAFETY: bindaddr is null or NUL-terminated, and err is a live local written by the call.
        unsafe { upnpDiscover(msec, bindaddr, std::ptr::null(), 0, 0, 2, err) }
    }
    fn get_valid_igd(&self, devlist: *mut UPNPDev, urls: &mut UPNPUrls, data: &mut IGDdatas, lanaddr: &mut [u8]) -> i32 {
        // SAFETY: devlist is a live list from upnpDiscover; lanaddr is writable for the length passed as lanaddrlen.
        unsafe {
            UPNP_GetValidIGD(devlist, urls, data, lanaddr.as_mut_ptr() as *mut c_char, lanaddr.len().wrapping_sub(1) as i32, std::ptr::null_mut(), 0)
        }
    }
    fn free_urls(&self, urls: &mut UPNPUrls) {
        // SAFETY: urls is zeroed or was filled by UPNP_GetValidIGD; FreeUPNPUrls releases only what that call allocated.
        unsafe { FreeUPNPUrls(urls) };
    }
    fn free_devlist(&self, devlist: *mut UPNPDev) {
        if !devlist.is_null() {
            // SAFETY: devlist came from upnpDiscover and is freed exactly once by the caller.
            unsafe { freeUPNPDevlist(devlist) };
        }
    }
    fn get_specific_port_mapping_entry(&self, urls: &UPNPUrls, data: &IGDdatas, port: &[u8], proto: &CStr) -> i32 {
        let mut int_client = [0u8; 16];
        let mut int_port = [0u8; 6];
        // SAFETY: controlURL and servicetype are NUL-terminated from the IGD description; the out buffers are live arrays of the sizes the API expects.
        unsafe {
            UPNP_GetSpecificPortMappingEntry(
                urls.controlURL,
                data.first.servicetype.as_ptr(),
                shim::c_str(port).as_ptr(),
                proto.as_ptr(),
                std::ptr::null(),
                int_client.as_mut_ptr() as *mut c_char,
                int_port.as_mut_ptr() as *mut c_char,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        }
    }
    fn add_port_mapping(&self, urls: &UPNPUrls, data: &IGDdatas, ext_port: &[u8], int_port: &[u8], lanaddr: &[u8], desc: &[u8], proto: &CStr) -> i32 {
        // SAFETY: every string argument is NUL-terminated and lives until the call returns.
        unsafe {
            UPNP_AddPortMapping(
                urls.controlURL,
                data.first.servicetype.as_ptr(),
                shim::c_str(ext_port).as_ptr(),
                shim::c_str(int_port).as_ptr(),
                shim::c_str(lanaddr).as_ptr(),
                shim::c_str(desc).as_ptr(),
                proto.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
            )
        }
    }
    fn delete_port_mapping(&self, urls: &UPNPUrls, data: &IGDdatas, port: &[u8], proto: &CStr) -> i32 {
        // SAFETY: every string argument is NUL-terminated and lives until the call returns.
        unsafe { UPNP_DeletePortMapping(urls.controlURL, data.first.servicetype.as_ptr(), shim::c_str(port).as_ptr(), proto.as_ptr(), std::ptr::null()) }
    }
}

#[derive(Default)]
pub struct DiscoverHandoff {
    closed: bool,
    delivered: bool,
}

// Hands a devlist from the detached discover thread to the promise, or frees it when the handle was already closed.
fn deliver_discover_result(
    handoff: &std::sync::Mutex<DiscoverHandoff>,
    promise: &mut shim::Promise<*mut UPNPDev>,
    devlist: *mut UPNPDev,
    free: impl Fn(*mut UPNPDev),
) {
    let mut st = handoff.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if st.closed {
        free(devlist);
    } else {
        promise.set_value(devlist);
        st.delivered = true;
    }
}

// Closing the handle: a devlist that was already delivered but never consumed is freed here.
fn close_discover(handle: &mut tr_upnp, free: impl Fn(*mut UPNPDev)) {
    let mut st = handle.discover_handoff.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    st.closed = true;
    if let Some(future) = handle.discover_future.take() {
        if st.delivered {
            free(future.get());
        }
    }
}

// Text of a miniupnpc error code (static string owned by the library).
fn upnp_error_text(code: i32) -> &'static [u8] {
    // SAFETY: strupnperror returns a pointer to a static NUL-terminated string (or null, read as empty).
    unsafe { shim::cstr_to_sv(strupnperror(code)) }
}

// The IGD control URL filled by UPNP_GetValidIGD; empty before discovery.
fn control_url(handle: &tr_upnp) -> &[u8] {
    // SAFETY: controlURL is null or a NUL-terminated string owned by handle.urls until FreeUPNPUrls.
    unsafe { shim::cstr_to_sv(handle.urls.controlURL) }
}

// The IGD service type: a NUL-terminated array inside handle.data.
fn service_type(handle: &tr_upnp) -> Vec<u8> {
    handle.data.first.servicetype.iter().map(|&c| c as u8).take_while(|&b| b != 0).collect()
}

// The NUL-terminated local address UPNP_GetValidIGD wrote into its buffer.
fn lanaddr_bytes(buf: &[u8]) -> &[u8] {
    buf.split(|&b| b == 0).next().unwrap_or(&[])
}

fn discover_error_message(err: i32) -> Vec<u8> {
    let text = shim::B(upnp_error_text(err));
    bformat!("upnpDiscover failed: {} ({})", text, err)
}

fn valid_igd_error_message(status: i32) -> Vec<u8> {
    bformat!("UPNP_GetValidIGD failed: IGD status {}", status)
}

fn delete_mapping_error(proto: &CStr, port: tr_port, code: i32) -> Option<Vec<u8>> {
    if code == UPNPCOMMAND_SUCCESS as i32 {
        return None;
    }
    let (proto_s, text) = (shim::B(proto.to_bytes()), shim::B(upnp_error_text(code)));
    Some(bformat!(
        "UPNP_DeletePortMapping failed for {} port {}: {} ({})",
        proto_s,
        port.host(),
        text,
        code
    ))
}

#[cfg(test)]
mod tests_bug43d {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static FREED: Cell<usize> = const { Cell::new(0) };
    }

    fn count_free(_devlist: *mut UPNPDev) {
        FREED.with(|c| c.set(c.get() + 1));
    }

    fn freed() -> usize {
        FREED.with(Cell::get)
    }

    fn fake_devlist(addr: usize) -> *mut UPNPDev {
        addr as *mut UPNPDev
    }

    #[test]
    fn late_devlist_after_close_is_freed() {
        FREED.with(|c| c.set(0));
        let handoff = std::sync::Mutex::new(DiscoverHandoff {
            closed: true,
            delivered: false,
        });
        let mut promise = shim::Promise::<*mut UPNPDev>::new();
        let _fut = promise.get_future();
        deliver_discover_result(&handoff, &mut promise, fake_devlist(0x10), count_free);
        assert_eq!(freed(), 1, "a devlist that arrives after close must be freed");
    }

    #[test]
    fn devlist_delivered_before_close_is_freed_by_close() {
        FREED.with(|c| c.set(0));
        let mut handle = tr_upnp::new();
        let mut promise = shim::Promise::<*mut UPNPDev>::new();
        handle.discover_future = Some(promise.get_future());
        handle.state = UpnpState::Discovering;
        deliver_discover_result(&handle.discover_handoff, &mut promise, fake_devlist(0x20), count_free);
        close_discover(&mut handle, count_free);
        assert_eq!(freed(), 1, "closing after delivery must free the received devlist once");
        handle.state = UpnpState::Idle;
    }

    #[test]
    fn unmap_failure_is_logged_with_upnp_error_text() {
        assert!(delete_mapping_error(c"TCP", tr_port::from_host(6881), UPNPCOMMAND_SUCCESS as i32).is_none());
        let msg = delete_mapping_error(c"TCP", tr_port::from_host(6881), 714).expect("unmap failure must be reported");
        let text = String::from_utf8_lossy(&msg).into_owned();
        assert!(text.contains("NoSuchEntryInArray"), "{text}");
    }

    #[test]
    fn discover_failure_names_miniupnpc_code_not_errno() {
        shim::set_errno(libc::EACCES);
        let msg = discover_error_message(UPNPDISCOVER_SOCKET_ERROR as i32);
        let text = String::from_utf8_lossy(&msg).into_owned();
        assert!(!text.contains("Permission denied"), "{text}");
        assert!(text.contains("(-101)"), "{text}");
    }

    #[test]
    fn valid_igd_failure_names_status_not_errno() {
        shim::set_errno(libc::EACCES);
        let msg = valid_igd_error_message(3);
        let text = String::from_utf8_lossy(&msg).into_owned();
        assert!(!text.contains("Permission denied"), "{text}");
        assert!(text.contains("status 3"), "{text}");
    }
}

// RW-28: transcript tests. A stub miniupnpc drives tr_upnpPulse through every state; the call
// sequence, the log lines and the returned states are printed as `T| ` lines, which must stay
// byte-identical across the rewrite (ci-logs/seam-C20-RW-28-{before,after}.log).
#[cfg(test)]
mod tests_rw28_seam {
    use super::*;
    use std::sync::{Arc, Condvar, Mutex};

    #[derive(Clone)]
    struct Cfg {
        discover_ok: bool,
        discover_err: i32,
        igd_status: i32,
        igd_null_url: bool,
        add_err: [i32; 2],
        specific_err: [i32; 2],
        delete_err: [i32; 2],
    }

    impl Default for Cfg {
        fn default() -> Self {
            Cfg {
                discover_ok: true,
                discover_err: 0,
                igd_status: 1,
                igd_null_url: false,
                add_err: [0, 0],
                specific_err: [0, 0],
                delete_err: [0, 0],
            }
        }
    }

    struct Stub {
        log: Mutex<Vec<String>>,
        cfg: Mutex<Cfg>,
        permits: (Mutex<u32>, Condvar),
    }

    fn pidx(proto: &CStr) -> usize {
        if proto.to_bytes() == b"TCP" {
            0
        } else {
            1
        }
    }

    fn lvl(level: tr_log_level) -> &'static str {
        if level == TR_LOG_DEBUG {
            "debug"
        } else if level == TR_LOG_INFO {
            "info"
        } else if level == TR_LOG_WARN {
            "warn"
        } else {
            "other"
        }
    }

    impl Stub {
        fn new(cfg: Cfg) -> Arc<Stub> {
            Arc::new(Stub { log: Mutex::new(Vec::new()), cfg: Mutex::new(cfg), permits: (Mutex::new(0), Condvar::new()) })
        }
        fn rec(&self, s: String) {
            self.log.lock().unwrap().push(s);
        }
        fn cfg(&self) -> Cfg {
            self.cfg.lock().unwrap().clone()
        }
        fn permit(&self) {
            *self.permits.0.lock().unwrap() += 1;
            self.permits.1.notify_all();
        }
        fn drain(&self) -> Vec<String> {
            std::mem::take(&mut *self.log.lock().unwrap())
        }
    }

    impl Miniupnpc for Stub {
        fn discover(&self, msec: i32, bindaddr: *const c_char, err: &mut i32) -> *mut UPNPDev {
            {
                let mut n = self.permits.0.lock().unwrap();
                while *n == 0 {
                    n = self.permits.1.wait(n).unwrap();
                }
                *n -= 1;
            }
            let bind = if bindaddr.is_null() {
                "null".to_string()
            } else {
                // SAFETY: the pulse passes null or a NUL-terminated string that lives for the call.
                String::from_utf8_lossy(unsafe { CStr::from_ptr(bindaddr) }.to_bytes()).into_owned()
            };
            let cfg = self.cfg();
            self.rec(format!("discover(msec={msec}, bind={bind})"));
            *err = cfg.discover_err;
            if cfg.discover_ok {
                0x1000 as *mut UPNPDev
            } else {
                std::ptr::null_mut()
            }
        }
        fn get_valid_igd(&self, devlist: *mut UPNPDev, urls: &mut UPNPUrls, data: &mut IGDdatas, lanaddr: &mut [u8]) -> i32 {
            let cfg = self.cfg();
            self.rec(format!("get_valid_igd(devlist={:?}, lanaddr_len={})", devlist, lanaddr.len() - 1));
            if cfg.igd_status == 1 {
                if !cfg.igd_null_url {
                    urls.controlURL = c"http://192.168.1.1:5000/ctl".as_ptr() as *mut c_char;
                }
                for (d, s) in data.first.servicetype.iter_mut().zip(b"urn:test:service:1\0") {
                    *d = *s as c_char;
                }
                lanaddr[..12].copy_from_slice(b"192.168.1.5\0");
            }
            cfg.igd_status
        }
        fn free_urls(&self, urls: &mut UPNPUrls) {
            self.rec("free_urls".to_string());
            urls.controlURL = std::ptr::null_mut();
        }
        fn free_devlist(&self, devlist: *mut UPNPDev) {
            self.rec(format!("free_devlist({:?})", devlist));
        }
        fn get_specific_port_mapping_entry(&self, urls: &UPNPUrls, _data: &IGDdatas, port: &[u8], proto: &CStr) -> i32 {
            let e = self.cfg().specific_err[pidx(proto)];
            self.rec(format!("get_specific({}, port={}, url_null={}) -> {e}", proto.to_str().unwrap(), String::from_utf8_lossy(port), urls.controlURL.is_null()));
            e
        }
        fn add_port_mapping(&self, urls: &UPNPUrls, _data: &IGDdatas, ext_port: &[u8], int_port: &[u8], lanaddr: &[u8], desc: &[u8], proto: &CStr) -> i32 {
            let e = self.cfg().add_err[pidx(proto)];
            self.rec(format!(
                "add_mapping({}, ext={}, int={}, lan={}, desc={}, url_null={}) -> {e}",
                proto.to_str().unwrap(),
                String::from_utf8_lossy(ext_port),
                String::from_utf8_lossy(int_port),
                String::from_utf8_lossy(lanaddr),
                String::from_utf8_lossy(desc),
                urls.controlURL.is_null()
            ));
            e
        }
        fn delete_port_mapping(&self, _urls: &UPNPUrls, _data: &IGDdatas, port: &[u8], proto: &CStr) -> i32 {
            let e = self.cfg().delete_err[pidx(proto)];
            self.rec(format!("delete_mapping({}, port={}) -> {e}", proto.to_str().unwrap(), String::from_utf8_lossy(port)));
            e
        }
        fn on_log(&self, level: tr_log_level, msg: &[u8]) {
            self.rec(format!("log[{}] {}", lvl(level), String::from_utf8_lossy(msg)));
        }
    }

    fn state_name(s: UpnpState) -> &'static str {
        if s == UpnpState::Idle {
            "Idle"
        } else if s == UpnpState::WillDiscover {
            "WillDiscover"
        } else if s == UpnpState::Discovering {
            "Discovering"
        } else if s == UpnpState::WillMap {
            "WillMap"
        } else if s == UpnpState::WillUnmap {
            "WillUnmap"
        } else {
            "?"
        }
    }

    fn t(line: String) {
        println!("T| {line}");
    }

    fn flush(stub: &Stub) {
        for l in stub.drain() {
            t(format!("    {l}"));
        }
    }

    struct Rig {
        h: tr_upnp,
        stub: Arc<Stub>,
    }

    impl Rig {
        fn new(name: &str, cfg: Cfg) -> Rig {
            t(format!("== {name}"));
            let stub = Stub::new(cfg);
            Rig { h: tr_upnp::with_seam(stub.clone()), stub }
        }
        fn pulse(&mut self, label: &str, adv: u16, local: u16, enabled: bool, check: bool, bind: &[u8]) -> tr_port_forwarding_state {
            let r = tr_upnpPulse(&mut self.h, tr_port::from_host(adv), tr_port::from_host(local), enabled, check, bind.to_vec());
            t(format!(
                "pulse {label} (adv={adv}, local={local}, enabled={enabled}, check={check}) -> fwd={} state={} mapped={} adv={} local={} lan={} future={}",
                r.0,
                state_name(self.h.state),
                self.h.isMapped,
                self.h.advertised_port.host(),
                self.h.local_port.host(),
                String::from_utf8_lossy(&self.h.lanaddr),
                self.h.discover_future.is_some()
            ));
            flush(&self.stub);
            r
        }
        // Lets the blocked discover thread run and waits for its result.
        fn finish_discover(&mut self) {
            self.stub.permit();
            while !is_future_ready(self.h.discover_future.as_ref().unwrap()) {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            flush(&self.stub);
        }
        // pulse that starts discovery, discover completes, pulse that consumes the result
        fn connect(&mut self, adv: u16, local: u16) {
            self.pulse("start", adv, local, true, false, b"");
            self.finish_discover();
        }
        fn close(self) {
            let Rig { h, stub } = self;
            drop(h);
            t("drop".to_string());
            flush(&stub);
        }
    }

    #[test]
    fn transcript_all_states() {
        // disabled from the start: nothing is called
        let mut r = Rig::new("disabled-idle", Cfg::default());
        let f = r.pulse("off", 6881, 6881, false, false, b"");
        assert_eq!(f, TR_PORT_UNMAPPED);
        r.close();

        // discover fails (null devlist, miniupnpc error code)
        let mut r = Rig::new("discover-fails", Cfg { discover_ok: false, discover_err: UPNPDISCOVER_SOCKET_ERROR as i32, igd_status: 0, ..Cfg::default() });
        r.connect(6881, 6881);
        let f = r.pulse("consume", 6881, 6881, true, false, b"");
        assert_eq!(f, TR_PORT_UNMAPPED);
        assert!(r.h.state == UpnpState::WillDiscover);
        r.close();

        // devlist found but the IGD is not connected / invalid
        for (name, status) in [("igd-not-connected", 2), ("igd-invalid", 3)] {
            let mut r = Rig::new(name, Cfg { igd_status: status, ..Cfg::default() });
            r.connect(6881, 6881);
            r.pulse("consume", 6881, 6881, true, false, b"");
            r.pulse("disable", 6881, 6881, false, false, b"");
            r.close();
        }

        // discover with a bind address
        let mut r = Rig::new("discover-bindaddr", Cfg { igd_status: 2, ..Cfg::default() });
        r.pulse("start", 6881, 6881, true, false, b"10.0.0.7");
        r.finish_discover();
        r.pulse("consume", 6881, 6881, true, false, b"10.0.0.7");
        r.close();

        // IGD found, both protocols mapped, port checks, port changes, disable
        let mut r = Rig::new("map-ok", Cfg::default());
        r.connect(6881, 6881);
        let f = r.pulse("consume", 6881, 6881, true, false, b"");
        assert_eq!(f, TR_PORT_MAPPED);
        r.pulse("steady", 6881, 6881, true, false, b"");
        r.pulse("check-ok", 6881, 6881, true, true, b"");
        r.pulse("advertised-port-change", 7000, 6881, true, false, b"");
        r.pulse("local-port-change", 7000, 6890, true, false, b"");
        r.pulse("disable-unmaps", 7000, 6890, false, false, b"");
        r.pulse("disabled-steady", 7000, 6890, false, false, b"");
        r.close();

        // IGD found but mapping fails for both protocols
        let mut r = Rig::new("map-fails-both", Cfg { add_err: [718, 718], ..Cfg::default() });
        r.connect(6881, 6881);
        let f = r.pulse("consume", 6881, 6881, true, false, b"");
        assert_eq!(f, TR_PORT_UNMAPPED);
        r.pulse("retry", 6881, 6881, true, false, b"");
        r.close();

        // one protocol maps, the other fails
        for (name, err) in [("map-tcp-ok-udp-fails", [0, 718]), ("map-tcp-fails-udp-ok", [718, 0])] {
            let mut r = Rig::new(name, Cfg { add_err: err, ..Cfg::default() });
            r.connect(6881, 6881);
            let f = r.pulse("consume", 6881, 6881, true, false, b"");
            assert_eq!(f, TR_PORT_MAPPED);
            r.pulse("disable", 6881, 6881, false, false, b"");
            r.close();
        }

        // port check failures: TCP fails (UDP not asked), UDP fails
        for (name, err) in [("check-tcp-fails", [714, 0]), ("check-udp-fails", [0, 714])] {
            let mut r = Rig::new(name, Cfg::default());
            r.connect(6881, 6881);
            r.pulse("consume", 6881, 6881, true, false, b"");
            r.stub.cfg.lock().unwrap().specific_err = err;
            r.pulse("check", 6881, 6881, true, true, b"");
            r.stub.cfg.lock().unwrap().specific_err = [0, 0];
            r.pulse("disable", 6881, 6881, false, false, b"");
            r.close();
        }

        // unmap failures are logged, the state still goes back to Idle
        let mut r = Rig::new("unmap-fails", Cfg::default());
        r.connect(6881, 6881);
        r.pulse("consume", 6881, 6881, true, false, b"");
        r.stub.cfg.lock().unwrap().delete_err = [714, 714];
        r.pulse("disable", 6881, 6881, false, false, b"");
        r.close();

        // valid IGD without a control URL: nothing is mapped
        let mut r = Rig::new("igd-without-control-url", Cfg { igd_null_url: true, ..Cfg::default() });
        r.connect(6881, 6881);
        r.pulse("consume", 6881, 6881, true, false, b"");
        r.pulse("disable", 6881, 6881, false, false, b"");
        r.close();

        // disabled while discovering: the result is not consumed until enabled again
        let mut r = Rig::new("disabled-while-discovering", Cfg::default());
        r.pulse("start", 6881, 6881, true, false, b"");
        r.pulse("disable", 6881, 6881, false, false, b"");
        r.finish_discover();
        r.pulse("still-disabled", 6881, 6881, false, false, b"");
        r.pulse("enable", 6881, 6881, true, false, b"");
        r.pulse("disable-again", 6881, 6881, false, false, b"");
        r.close();
    }
}
