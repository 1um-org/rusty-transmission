use crate::*;
use std::ffi::c_char;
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
close_discover(self, free_devlist);
//|         FreeUPNPUrls(&urls);
// SAFETY: urls is zeroed or was filled by UPNP_GetValidIGD; FreeUPNPUrls releases only what that call allocated.
unsafe { FreeUPNPUrls(&mut self.urls) };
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
fn upnp_discover(msec: i32, bindaddr: *const c_char) -> *mut UPNPDev {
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
// SAFETY: bindaddr is null or NUL-terminated, and err is a live local written by the call.
ret = unsafe { upnpDiscover(msec, bindaddr, std::ptr::null(), 0, 0, 2, &mut err) };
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
tr_logAddDebug!(discover_error_message(err));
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
fn get_specific_port_mapping_entry(handle: &tr_upnp, proto: *const c_char) -> i32 {
//|     auto int_client = std::array<char, 16>{};
let mut int_client = [0u8; 16];
//|     auto int_port = std::array<char, 6>{};
let mut int_port = [0u8; 6];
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
// SAFETY: controlURL and servicetype are NUL-terminated from the IGD description; the out buffers are live arrays of the sizes the API expects.
let err: i32 = unsafe {
    UPNP_GetSpecificPortMappingEntry(
        handle.urls.controlURL,
        handle.data.first.servicetype.as_ptr(),
        shim::c_str(&port_str).as_ptr(),
        proto,
        std::ptr::null(),
        int_client.as_mut_ptr() as *mut c_char,
        int_port.as_mut_ptr() as *mut c_char,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
    )
};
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
    proto: *const c_char,
    advertised_port: tr_port,
    local_port: tr_port,
    desc: *const c_char,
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
// SAFETY: every string argument is NUL-terminated and lives until the call returns.
let err: i32 = unsafe {
    UPNP_AddPortMapping(
        handle.urls.controlURL,
        handle.data.first.servicetype.as_ptr(),
        shim::c_str(&advertised_port_str).as_ptr(),
        shim::c_str(&local_port_str).as_ptr(),
        shim::c_str(&handle.lanaddr).as_ptr(),
        desc,
        proto,
        std::ptr::null(),
        std::ptr::null(),
    )
};
//|
//|     if (err != 0)
//|     {
if err != 0 {
//|         tr_logAddDebug(fmt::format("{} Port forwarding failed with error {}: {} ({})", proto, err, tr_strerror(errno), errno));
// [deviation: port_forwarding_upnp.003]
// SAFETY: proto is a NUL-terminated C string supplied by the caller.
let proto_s = shim::B(unsafe { shim::cstr_to_sv(proto) });
// [deviation: port_forwarding_upnp.013] BUG-43d: log the miniupnpc code, not errno
// SAFETY: strupnperror returns a pointer to a static NUL-terminated string.
let strerr = shim::B(unsafe { shim::cstr_to_sv(strupnperror(err)) });
tr_logAddDebug!(bformat!("{} Port forwarding failed with error {}: {}", proto_s, err, strerr));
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
fn tr_upnpDeletePortMapping(handle: &tr_upnp, proto: *const c_char, advertised_port: tr_port) {
//|     auto const port_str = std::to_string(advertised_port.host());
let port_str = bformat!("{}", advertised_port.host());
//|
//|     UPNP_DeletePortMapping(handle->urls.controlURL, handle->data.first.servicetype, port_str.c_str(), proto, nullptr);
// SAFETY: every string argument is NUL-terminated and lives until the call returns.
let code: i32 = unsafe {
    UPNP_DeletePortMapping(
        handle.urls.controlURL,
        handle.data.first.servicetype.as_ptr(),
        shim::c_str(&port_str).as_ptr(),
        proto,
        std::ptr::null(),
    )
};
// [deviation: port_forwarding_upnp.014] BUG-43d: report a non-success unmap (was discarded)
if let Some(msg) = delete_mapping_error(proto, advertised_port, code) {
    tr_logAddWarn!(msg);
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
fn discover_thread_func(bindaddr: Vec<u8>) -> *mut UPNPDev {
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
return upnp_discover(2000, multicastif);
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
pub fn tr_upnpInit() -> *mut tr_upnp {
//|     return new tr_upnp();
return Box::into_raw(Box::new(tr_upnp::new()));
//| }
}

//|
//| void tr_upnpClose(tr_upnp* handle)
//| {
pub fn tr_upnpClose(handle: *mut tr_upnp) {
//|     delete handle;
if !handle.is_null() {
    // SAFETY: a non-null handle came from tr_upnpInit (Box::into_raw) and is released once, here.
    unsafe { drop(Box::from_raw(handle)) };
}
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
std::thread::spawn(move || {
    let mut promise = promise.into_inner();
    deliver_discover_result(&handoff, &mut promise, discover_thread_func(bindaddr), free_devlist);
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
// SAFETY: urls is zeroed or was filled by an earlier successful UPNP_GetValidIGD; FreeUPNPUrls releases it.
unsafe { FreeUPNPUrls(&mut handle.urls) };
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
// SAFETY: devlist is a live list from upnpDiscover; lanaddr is writable for the length passed as lanaddrlen.
// [deviation: port_forwarding_upnp.013] BUG-43d: keep the GetValidIGD status for the failure log
let igd_status: i32 = unsafe {
    UPNP_GetValidIGD(
        devlist,
        &mut handle.urls,
        &mut handle.data,
        lanaddr.as_mut_ptr() as *mut c_char,
        lanaddr.len().wrapping_sub(1) as i32,
        std::ptr::null_mut(),
        0,
    )
};
if igd_status == UPNP_IGD_VALID_CONNECTED as i32
{
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("Found Internet Gateway Device '{url}'")),
//|                     fmt::arg("url", handle->urls.controlURL)));
// [deviation: port_forwarding_upnp.004]
// SAFETY: controlURL was set by UPNP_GetValidIGD and is NUL-terminated.
let url_s = shim::B(unsafe { shim::cstr_to_sv(handle.urls.controlURL) });
tr_logAddInfo!(shim::fmt_runtime(
    __!(b"Found Internet Gateway Device '{url}'"),
    &[("url", &url_s as &dyn std::fmt::Display)],
));
//|             tr_logAddInfo(fmt::format(fmt::runtime(_("Local Address is '{address}'")), fmt::arg("address", lanaddr.data())));
// [deviation: port_forwarding_upnp.005]
// SAFETY: lanaddr was NUL-terminated by UPNP_GetValidIGD.
let address_s = shim::B(unsafe { shim::cstr_to_sv(lanaddr.as_ptr() as *const c_char) });
tr_logAddInfo!(shim::fmt_runtime(__!(b"Local Address is '{address}'"), &[("address", &address_s as &dyn std::fmt::Display)]));
//|             handle->state = UpnpState::Idle;
handle.state = UpnpState::Idle;
//|             handle->lanaddr = std::data(lanaddr);
// [deviation: port_forwarding_upnp.005]
// SAFETY: lanaddr was NUL-terminated by UPNP_GetValidIGD; the bytes are copied out before lanaddr is dropped.
handle.lanaddr = unsafe { shim::cstr_to_sv(lanaddr.as_ptr() as *const c_char) }.to_vec();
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
tr_logAddDebug!(valid_igd_error_message(igd_status));
//|             tr_logAddDebug("If your router supports UPnP, please make sure UPnP is enabled!");
tr_logAddDebug!(b"If your router supports UPnP, please make sure UPnP is enabled!".to_vec());
//|         }
}
//|
//|         freeUPNPDevlist(devlist);
free_devlist(devlist);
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
    && (get_specific_port_mapping_entry(handle, c"TCP".as_ptr()) != UPNPCOMMAND_SUCCESS as i32
        || get_specific_port_mapping_entry(handle, c"UDP".as_ptr()) != UPNPCOMMAND_SUCCESS as i32)
{
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(_("Local port {local_port} is not forwarded to {advertised_port}")),
//|                 fmt::arg("local_port", handle->local_port.host()),
//|                 fmt::arg("advertised_port", handle->advertised_port.host())));
// [deviation: port_forwarding_upnp.007]
tr_logAddInfo!(shim::fmt_runtime(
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
tr_upnpDeletePortMapping(handle, c"TCP".as_ptr(), handle.advertised_port);
//|         tr_upnpDeletePortMapping(handle, "UDP", handle->advertised_port);
tr_upnpDeletePortMapping(handle, c"UDP".as_ptr(), handle.advertised_port);
//|
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(_("Stopping port forwarding through '{url}', service '{type}'")),
//|                 fmt::arg("url", handle->urls.controlURL),
//|                 fmt::arg("type", handle->data.first.servicetype)));
// [deviation: port_forwarding_upnp.008]
// SAFETY: controlURL was set by UPNP_GetValidIGD and is NUL-terminated.
let url_s = shim::B(unsafe { shim::cstr_to_sv(handle.urls.controlURL) });
// SAFETY: servicetype is a NUL-terminated array filled by UPNP_GetValidIGD.
let type_s = shim::B(unsafe { shim::cstr_to_sv(handle.data.first.servicetype.as_ptr()) });
tr_logAddInfo!(shim::fmt_runtime(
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
let err_tcp: i32 = upnp_add_port_mapping(handle, c"TCP".as_ptr(), advertised_port, local_port, shim::c_str(&desc).as_ptr());
//|             int const err_udp = upnp_add_port_mapping(handle, "UDP", advertised_port, local_port, desc.c_str());
let err_udp: i32 = upnp_add_port_mapping(handle, c"UDP".as_ptr(), advertised_port, local_port, shim::c_str(&desc).as_ptr());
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
// SAFETY: controlURL is NUL-terminated when set; a null value is read as the empty string (cstr_to_sv).
let url_s = shim::B(unsafe { shim::cstr_to_sv(handle.urls.controlURL) });
// SAFETY: servicetype is a NUL-terminated array filled by UPNP_GetValidIGD.
let type_s = shim::B(unsafe { shim::cstr_to_sv(handle.data.first.servicetype.as_ptr()) });
tr_logAddDebug!(shim::fmt_runtime(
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
tr_logAddInfo!(shim::fmt_runtime(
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
tr_logAddInfo!(__!(b"If your router supports UPnP, please make sure UPnP is enabled!").to_vec());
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
#[derive(Default)]
pub struct DiscoverHandoff {
    closed: bool,
    delivered: bool,
}

type FreeDevlistFn = fn(*mut UPNPDev);

fn free_devlist(devlist: *mut UPNPDev) {
    if !devlist.is_null() {
        // SAFETY: devlist came from upnpDiscover and is freed exactly once by the caller.
        unsafe { freeUPNPDevlist(devlist) };
    }
}

// Hands a devlist from the detached discover thread to the promise, or frees it when the handle was already closed.
fn deliver_discover_result(
    handoff: &std::sync::Mutex<DiscoverHandoff>,
    promise: &mut shim::Promise<*mut UPNPDev>,
    devlist: *mut UPNPDev,
    free: FreeDevlistFn,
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
fn close_discover(handle: &mut tr_upnp, free: FreeDevlistFn) {
    let mut st = handle.discover_handoff.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    st.closed = true;
    if let Some(future) = handle.discover_future.take() {
        if st.delivered {
            free(future.get());
        }
    }
}

fn discover_error_message(err: i32) -> Vec<u8> {
    // SAFETY: strupnperror returns a pointer to a static NUL-terminated string.
    let text = shim::B(unsafe { shim::cstr_to_sv(strupnperror(err)) });
    bformat!("upnpDiscover failed: {} ({})", text, err)
}

fn valid_igd_error_message(status: i32) -> Vec<u8> {
    bformat!("UPNP_GetValidIGD failed: IGD status {}", status)
}

fn delete_mapping_error(proto: *const c_char, port: tr_port, code: i32) -> Option<Vec<u8>> {
    if code == UPNPCOMMAND_SUCCESS as i32 {
        return None;
    }
    // SAFETY: proto is NUL-terminated (a literal from the caller); strupnperror returns a static string.
    let (proto_s, text) = unsafe { (shim::B(shim::cstr_to_sv(proto)), shim::B(shim::cstr_to_sv(strupnperror(code)))) };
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
        assert!(delete_mapping_error(c"TCP".as_ptr(), tr_port::from_host(6881), UPNPCOMMAND_SUCCESS as i32).is_none());
        let msg = delete_mapping_error(c"TCP".as_ptr(), tr_port::from_host(6881), 714).expect("unmap failure must be reported");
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
