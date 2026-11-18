use crate::*;
//@ upstream: libtransmission/announcer-http.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::copy_n()
// [no-equivalent: #include of C++ standard library]
//| #include <cctype>
use libc;
//| #include <cstddef> // std::byte, size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // int64_t, uint8_t, uint...
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <iomanip>
// [no-equivalent: #include of C++ standard library]
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <curl/curl.h>
use tr_curl_sys::*;
//|
//| #include <event2/http.h> /* for HTTP_OK */
use tr_libevent_sys::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
use std::ffi::c_void;
//|
//| #define LIBTRANSMISSION_ANNOUNCER_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/announcer-common.h"
use crate::announcer::*;
use crate::announcer_common::*;
//| #include "libtransmission/benc.h"
use crate::benc::*;
use crate::benc::benc;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/peer-mgr.h" /* pex */
use crate::peer_mgr::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h" // tr_strbuf, tr_urlbuf
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//| #include "libtransmission/web.h"
use crate::web::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void verboseLog(std::string_view description, tr_direction direction, std::string_view message)
//| {
fn verboseLog(description: &[u8], direction: tr_direction, message: &[u8]) {
//|     if (static bool const verbose = tr_env_key_exists("TR_CURL_VERBOSE"); !verbose)
//|     {
{
    static verbose: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tr_env_key_exists(c"TR_CURL_VERBOSE".as_ptr()));
    if !*verbose {
//|         return;
        return;
//|     }
} }
//|
//|     auto const direction_sv = direction == TR_DOWN ? "<< "sv : ">> "sv;
let direction_sv: &[u8] = if direction == TR_DOWN { b"<< " } else { b">> " };
//|     auto& out = std::cerr;
// [no-equivalent: reference to std::cerr; output is written by beprint!]
//|     out << description << '\n' << "[raw]"sv << direction_sv;
// [deviation: announcer_http.100]
beprint!("{}\n[raw]{}", B(description), B(direction_sv));
//|     for (unsigned char const ch : message)
//|     {
for ch in message.iter().copied() {
//|         if (isprint(ch) != 0)
//|         {
if ch.is_ascii_graphic() || ch == b' ' {
//|             out << ch;
// [deviation: announcer_http.100]
beprint!("{}", B(&[ch]));
//|         }
//|         else
//|         {
} else {
//|             out << R"(\x)" << std::hex << std::setw(2) << std::setfill('0') << unsigned(ch) << std::dec << std::setw(1)
//|                 << std::setfill(' ');
// [deviation: announcer_http.101]
beprint!("\\x{:02x}", ch as u32);
//|         }
    }
//|     }
    }
//|     out << '\n' << "[b64]"sv << direction_sv << tr_base64_encode(message) << '\n';
// [deviation: announcer_http.102]
beprint!("\n[b64]{}{}\n", B(direction_sv), B(&tr_base64_encode(message)));
//| }
}
//|
//| auto constexpr MaxBencDepth = 8;
const MaxBencDepth: i32 = 8;
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // --- Announce
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace announce_helpers
//| {
mod announce_helpers {
    use super::*;
//| [[nodiscard]] constexpr std::string_view get_event_string(tr_announce_request const& req)
//| {
pub fn get_event_string(req: &tr_announce_request) -> &'static [u8] {
//|     return req.partial_seed && (req.event != TR_ANNOUNCE_EVENT_STOPPED) ? "paused"sv : tr_announce_event_get_string(req.event);
return if req.partial_seed && (req.event != TR_ANNOUNCE_EVENT_STOPPED) { b"paused" } else { tr_announce_event_get_string(req.event) };
//| }
}
//|
//| struct http_announce_data
//| {
//|     http_announce_data(tr_sha1_digest_t info_hash_in, tr_announce_response_func on_response_in, std::string_view log_name_in)
//|         : info_hash{ info_hash_in }
//|         , on_response{ std::move(on_response_in) }
//|         , log_name{ log_name_in }
//|     {
impl http_announce_data {
    pub fn new(info_hash_in: tr_sha1_digest_t, on_response_in: tr_announce_response_func, log_name_in: &[u8]) -> Self {
        let mut this = Self {
            info_hash: info_hash_in,
            failed_response: None,
            on_response: on_response_in,
            requests_sent_count: 0,
            requests_answered_count: 0,
            succeeded: false,
            log_name: log_name_in.to_vec(),
        };
//|     }
        this
    }
}
//|
//|     tr_sha1_digest_t info_hash = {};
// [no-equivalent: field; see struct http_announce_data below]
//|     std::optional<tr_announce_response> failed_response;
// [no-equivalent: field; see struct http_announce_data below]
//|
//|     tr_announce_response_func on_response;
// [no-equivalent: field; see struct http_announce_data below]
//|
//|     uint8_t requests_sent_count = {};
// [no-equivalent: field; see struct http_announce_data below]
//|     uint8_t requests_answered_count = {};
// [no-equivalent: field; see struct http_announce_data below]
//|     bool succeeded = false;
// [no-equivalent: field; see struct http_announce_data below]
//|
//|     std::string log_name;
// [no-equivalent: field; see struct http_announce_data below]
//| };
#[repr(C)]
pub struct http_announce_data {
    pub info_hash: tr_sha1_digest_t,
    pub failed_response: Option<tr_announce_response>,
    pub on_response: tr_announce_response_func,
    pub requests_sent_count: u8,
    pub requests_answered_count: u8,
    pub succeeded: bool,
    pub log_name: Vec<u8>,
}
//|
//| bool handleAnnounceResponse(tr_web::FetchResponse const& web_response, tr_announce_response& response)
//| {
pub fn handleAnnounceResponse(web_response: &tr_web__FetchResponse, response: &mut tr_announce_response) -> bool {
//|     auto const& [status, body, primary_ip, did_connect, did_timeout, vdata] = web_response;
let status = web_response.status;
let body = &web_response.body;
let primary_ip = &web_response.primary_ip;
let did_connect = web_response.did_connect;
let did_timeout = web_response.did_timeout;
let vdata = web_response.user_data;
//|     auto const& log_name = static_cast<http_announce_data const*>(vdata)->log_name;
let data_ptr = vdata as *mut http_announce_data;
// SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
let log_name = &unsafe { announce_data_mut(&data_ptr) }.log_name;
//|
//|     response.did_connect = did_connect;
response.did_connect = did_connect;
//|     response.did_timeout = did_timeout;
response.did_timeout = did_timeout;
//|     tr_logAddTrace("Got announce response", log_name);
tr_logAddTrace!(b"Got announce response".to_vec(), log_name);
//|
//|     if (status != HTTP_OK)
//|     {
    // [deviation: announcer_http.119]
    if status != 200 /* HTTP_OK */ {
//|         auto const* const response_str = tr_webGetResponseStr(status);
        let response_str = tr_webGetResponseStr(status);
//|         response.errmsg = fmt::format("Tracker HTTP response {:d} ({:s})", status, response_str);
        // [deviation: announcer_http.103]
        let response_str_sv = response_str_to_sv(response_str);
        // [deviation: announcer_http.103]
        response.errmsg = bformat!("Tracker HTTP response {} ({})", status, B(response_str_sv));
//|
//|         return false;
        return false;
//|     }
    }
//|
//|     tr_announcerParseHttpAnnounceResponse(response, body, log_name);
tr_announcerParseHttpAnnounceResponse(response, body, log_name);
//|
//|     if (!std::empty(response.errmsg))
//|     {
    if !response.errmsg.is_empty() {
//|         return false;
        return false;
//|     }
    }
//|
//|     if (!std::empty(response.pex6))
//|     {
    if !response.pex6.is_empty() {
//|         tr_logAddTrace(fmt::format("got a peers6 length of {}", std::size(response.pex6)), log_name);
        // [deviation: announcer_http.104]
        tr_logAddTrace!(bformat!("got a peers6 length of {}", response.pex6.len()), log_name);
//|     }
    }
//|
//|     if (!std::empty(response.pex))
//|     {
    if !response.pex.is_empty() {
//|         tr_logAddTrace(fmt::format("got a peers length of {}", std::size(response.pex)), log_name);
        // [deviation: announcer_http.105]
        tr_logAddTrace!(bformat!("got a peers length of {}", response.pex.len()), log_name);
//|     }
    }
//|
//|     return true;
    return true;
//| }
}
//|
//| void onAnnounceDone(tr_web::FetchResponse const& web_response)
//| {
pub fn onAnnounceDone(web_response: &tr_web__FetchResponse) {
//|     auto const& [status, body, primary_ip, did_connect, did_timeout, vdata] = web_response;
let status = web_response.status;
let body = &web_response.body;
let primary_ip = &web_response.primary_ip;
let did_connect = web_response.did_connect;
let did_timeout = web_response.did_timeout;
let vdata = web_response.user_data;
//|     auto* const data = static_cast<http_announce_data*>(vdata);
let data = vdata as *mut http_announce_data;
//|
//|     auto const got_all_responses = ++data->requests_answered_count == data->requests_sent_count;
let got_all_responses = {
    // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
    let d = unsafe { announce_data_mut(&data) };
    d.requests_answered_count = d.requests_answered_count.wrapping_add(1);
    d.requests_answered_count == d.requests_sent_count
};
//|
//|     TR_ASSERT(data->on_response);
// SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
let has_on_response = unsafe { announce_data_mut(&data) }.on_response.is_some();
TR_ASSERT!(has_on_response);
//|     if (data->on_response)
//|     {
    if has_on_response {
//|         tr_announce_response response;
        let mut response = tr_announce_response::new();
//|         response.info_hash = data->info_hash;
        // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
        response.info_hash = unsafe { announce_data_mut(&data) }.info_hash;
//|
//|         if (handleAnnounceResponse(web_response, response))
//|         {
        if handleAnnounceResponse(web_response, &mut response) {
//|             data->on_response(response);
            // the callback does not free data
            // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
            (unsafe { announce_data_mut(&data) }.on_response.as_mut().unwrap())(&response);
//|             data->succeeded = true;
            // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
            unsafe { announce_data_mut(&data) }.succeeded = true;
//|         }
        }
//|         else if (!data->succeeded)
//|         {
        // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
        else if !unsafe { announce_data_mut(&data) }.succeeded {
//|             if (!data->failed_response || tr_announce_response::compare_failed(*data->failed_response, response) < 0)
//|             {
            // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
            if { let d = unsafe { announce_data_mut(&data) }; d.failed_response.is_none() || tr_announce_response::compare_failed(d.failed_response.as_ref().unwrap(), &response) < 0 } {
//|                 data->failed_response = std::move(response);
                // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
                unsafe { announce_data_mut(&data) }.failed_response = Some(response);
//|             }
            }
//|
//|             if (got_all_responses)
//|             {
            if got_all_responses {
//|                 data->on_response(*data->failed_response);
                // failed_response was set above or by an earlier response; the callback does not free data
                // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
                { let d = unsafe { announce_data_mut(&data) }; (d.on_response.as_mut().unwrap())(d.failed_response.as_ref().unwrap()); }
//|             }
            }
//|         }
        }
//|     }
    }
//|
//|     // Free data if no more responses are expected
//|     if (got_all_responses)
//|     {
    if got_all_responses {
//|         delete data;
        // SAFETY: data came from Box::into_raw in tr_tracker_http_announce; no more responses are expected, so this is the last use
        unsafe { drop(Box::from_raw(data)) };
//|     }
    }
//| }
}
//|
//| void announce_url_new(tr_urlbuf& url, tr_session const* session, tr_announce_request const& req)
//| {
pub fn announce_url_new(url: &mut tr_urlbuf, session: &tr_session, req: &tr_announce_request) {
//|     url.clear();
url.clear();
//|     auto out = std::back_inserter(url);
let mut out = shim::back_inserter(url);
//|
//|     auto escaped_info_hash = tr_urlbuf{};
let mut escaped_info_hash = tr_urlbuf::new();
//|     tr_urlPercentEncode(std::back_inserter(escaped_info_hash), req.info_hash);
url_percent_encode_digest(&mut escaped_info_hash, &req.info_hash);
//|
//|     fmt::format_to(
//|         out,
//|         "{url}"
//|         "{sep}info_hash={info_hash}"
//|         "&peer_id={peer_id}"
//|         "&port={port}"
//|         "&uploaded={uploaded}"
//|         "&downloaded={downloaded}"
//|         "&left={left}"
//|         "&numwant={numwant}"
//|         "&key={key:08X}"
//|         "&compact=1"
//|         "&supportcrypto=1",
//|         fmt::arg("url", req.announce_url),
//|         fmt::arg("sep", tr_strv_contains(req.announce_url.sv(), '?') ? '&' : '?'),
//|         fmt::arg("info_hash", std::data(escaped_info_hash)),
//|         fmt::arg("peer_id", std::string_view{ std::data(req.peer_id), std::size(req.peer_id) }),
//|         fmt::arg("port", req.port.host()),
//|         fmt::arg("uploaded", req.up),
//|         fmt::arg("downloaded", req.down),
//|         fmt::arg("left", req.leftUntilComplete),
//|         fmt::arg("numwant", req.numwant),
//|         fmt::arg("key", req.key));
let sep: u8 = if tr_strv_contains(req.announce_url.sv(), b'?') { b'&' } else { b'?' };
// [deviation: announcer_http.106]
out = copy_to_strbuf(
        &bformat!(
            "{}{}info_hash={}&peer_id={}&port={}&uploaded={}&downloaded={}&left={}&numwant={}&key={:08X}&compact=1&supportcrypto=1",
            B(req.announce_url.sv()),
            B(&[sep]),
            B(escaped_info_hash.sv()),
            B(&req.peer_id),
            req.port.host(),
            req.up,
            req.down,
            req.leftUntilComplete,
            req.numwant,
            req.key
        ),
        out,
    );
//|
//|     if (session->encryptionMode() == TR_ENCRYPTION_REQUIRED)
//|     {
    if session.encryptionMode() == TR_ENCRYPTION_REQUIRED {
//|         fmt::format_to(out, "&requirecrypto=1");
        // [deviation: announcer_http.107]
        out = copy_to_strbuf(&bformat!("&requirecrypto=1"), out);
//|     }
    }
//|
//|     if (req.corrupt != 0)
//|     {
    if req.corrupt != 0 {
//|         fmt::format_to(out, "&corrupt={}", req.corrupt);
        // [deviation: announcer_http.108]
        out = copy_to_strbuf(&bformat!("&corrupt={}", req.corrupt), out);
//|     }
    }
//|
//|     if (auto const str = get_event_string(req); !std::empty(str))
//|     {
{
    let str = get_event_string(req);
    if !str.is_empty() {
//|         fmt::format_to(out, "&event={}", str);
        // [deviation: announcer_http.109]
        out = copy_to_strbuf(&bformat!("&event={}", B(str)), out);
//|     }
} }
//|
//|     if (!std::empty(req.tracker_id))
//|     {
    if !req.tracker_id.is_empty() {
//|         fmt::format_to(out, "&trackerid={}", req.tracker_id);
        // [deviation: announcer_http.110]
        out = copy_to_strbuf(&bformat!("&trackerid={}", B(&req.tracker_id)), out);
//|     }
    }
//|
//|     if (auto ipv4_addr = session->global_address(TR_AF_INET); ipv4_addr)
//|     {
{
    let mut ipv4_addr = session.global_address(TR_AF_INET);
    if ipv4_addr.is_some() {
//|         auto buf = std::array<char, INET_ADDRSTRLEN>{};
        let mut buf = [0u8; shim::sys::INET_ADDRSTRLEN as usize];
//|         auto const display_name = ipv4_addr->display_name(std::data(buf), std::size(buf));
        let display_name = ipv4_addr.as_ref().unwrap().display_name(&mut buf);
//|         fmt::format_to(out, "&ipv4=");
        // [deviation: announcer_http.111]
        out = copy_to_strbuf(&bformat!("&ipv4="), out);
//|         tr_urlPercentEncode(out, display_name);
        let mut encoded = tr_urlbuf::new();
        // [deviation: announcer_http.113]
        url_percent_encode(&mut encoded, display_name, true);
        out = copy_to_strbuf(encoded.sv(), out);
//|     }
} }
//|
//|     if (auto ipv6_addr = session->global_address(TR_AF_INET6); ipv6_addr)
//|     {
{
    let mut ipv6_addr = session.global_address(TR_AF_INET6);
    if ipv6_addr.is_some() {
//|         auto buf = std::array<char, INET6_ADDRSTRLEN>{};
        let mut buf = [0u8; shim::sys::INET6_ADDRSTRLEN as usize];
//|         auto const display_name = ipv6_addr->display_name(std::data(buf), std::size(buf));
        let display_name = ipv6_addr.as_ref().unwrap().display_name(&mut buf);
//|         fmt::format_to(out, "&ipv6=");
        // [deviation: announcer_http.112]
        out = copy_to_strbuf(&bformat!("&ipv6="), out);
//|         tr_urlPercentEncode(out, display_name);
        let mut encoded = tr_urlbuf::new();
        // [deviation: announcer_http.114]
        url_percent_encode(&mut encoded, display_name, true);
        out = copy_to_strbuf(encoded.sv(), out);
//|     }
} }
//| }
}
//|
//| [[nodiscard]] std::string format_ip_arg(std::string_view ip)
//| {
pub fn format_ip_arg(ip: &[u8]) -> Vec<u8> {
//|     return fmt::format("&ip={:s}", ip);
// [deviation: announcer_http.115]
return bformat!("&ip={}", B(ip));
//| }
}
//|
//| } // namespace announce_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_tracker_http_announce(
//|     tr_session const* session,
//|     tr_announce_request const& request,
//|     tr_announce_response_func on_response)
//| {
pub fn tr_tracker_http_announce(session: *mut tr_session, request: &tr_announce_request, on_response: tr_announce_response_func) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     auto* const d = new http_announce_data{ request.info_hash, std::move(on_response), request.log_name };
let d = Box::into_raw(Box::new(announce_helpers::http_announce_data::new(request.info_hash, on_response, &request.log_name)));
//|
//|     /* There are two alternative techniques for announcing both IPv4 and
//|        IPv6 addresses. Previous version of BEP-7 suggests adding "ipv4="
//|        and "ipv6=" parameters to the announce URL, while OpenTracker and
//|        newer version of BEP-7 requires that peers announce once per each
//|        public address they want to use.
//|
//|        We should ensure that we send the announce both via IPv6 and IPv4,
//|        and to be safe we also add the "ipv4=" and "ipv6=" parameters, if
//|        we already have them.
//|      */
//|     auto url = tr_urlbuf{};
let mut url = tr_urlbuf::new();
//|     announce_url_new(url, session, request);
// SAFETY: the pointer is the live, uniquely accessed session that the fetch callback was handed, as session_ref documents
announce_helpers::announce_url_new(&mut url, unsafe { session_ref(&session) }, request);
//|     auto options = tr_web::FetchOptions{ url.sv(), onAnnounceDone, d };
let mut options = tr_web__FetchOptions::new(
    url.sv(),
    Box::new(announce_helpers::onAnnounceDone),
    d as *mut c_void,
    tr_web__FetchOptions::DefaultTimeoutSecs,
);
//|     options.timeout_secs = TrAnnounceTimeoutSec;
options.timeout_secs = TrAnnounceTimeoutSec;
//|     options.sndbuf = 4096;
options.sndbuf = Some(4096);
//|     options.rcvbuf = 4096;
options.rcvbuf = Some(4096);
//|
//|     auto do_make_request = [&](std::string_view const& protocol_name, tr_web::FetchOptions&& opt)
//|     {
let do_make_request = |protocol_name: &[u8], opt: tr_web__FetchOptions| {
//|         tr_logAddTrace(fmt::format("Sending {} announce to libcurl: '{}'", protocol_name, opt.url), request.log_name);
        // [deviation: announcer_http.116]
        tr_logAddTrace!(bformat!("Sending {} announce to libcurl: '{}'", B(protocol_name), B(&opt.url)), &request.log_name);
//|         session->fetch(std::move(opt));
        // SAFETY: session is the live session passed by the caller (raw pointer, no `&mut tr_session` held across the call, D-081/D-115(a1)); fetch touches only web_
        unsafe { tr_session::fetch(session, opt) };
//|     };
};
//|
//|     /*
//|      * Before Curl 7.77.0, if we explicitly choose the IP version we want
//|      * to use, it is still possible that the wrong one is used. The workaround
//|      * is expensive (disabling DNS cache), so instead we have to make do with
//|      * a request that we don't know whether it will go through IPv6 or IPv4.
//|      */
//|     static auto const use_curl_workaround = curl_version_info(CURLVERSION_NOW)->version_num < 0x074D00 /* 7.77.0 */;
// [deviation: announcer_http.117]
static use_curl_workaround: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tr_web__Impl::get_curl_version() < 0x074D00);
//|     if (use_curl_workaround || session->useAnnounceIP())
//|     {
    // SAFETY: the pointer is the live, uniquely accessed session that the fetch callback was handed, as session_ref documents
    if *use_curl_workaround || unsafe { session_ref(&session) }.useAnnounceIP() {
//|         if (session->useAnnounceIP())
//|         {
        // SAFETY: the pointer is the live, uniquely accessed session that the fetch callback was handed, as session_ref documents
        if unsafe { session_ref(&session) }.useAnnounceIP() {
//|             options.url += format_ip_arg(session->announceIP());
            // SAFETY: the pointer is the live, uniquely accessed session that the fetch callback was handed, as session_ref documents
            let announce_ip = unsafe { session_ref(&session) }.announceIP();
            options.url.extend_from_slice(&announce_helpers::format_ip_arg(announce_ip));
//|         }
        }
//|
//|         d->requests_sent_count = 1;
        // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
        unsafe { announce_data_mut(&d) }.requests_sent_count = 1;
//|         do_make_request(""sv, std::move(options));
        do_make_request(b"", options);
//|     }
//|     else
//|     {
    } else {
//|         d->requests_sent_count = 2;
        // SAFETY: the pointer is the live, uniquely accessed request state that the fetch callback was handed, as announce_data_mut documents
        unsafe { announce_data_mut(&d) }.requests_sent_count = 2;
//|
//|         // First try to send the announce via IPv4
//|         auto ipv4_options = options;
        // [gap: std::function copy]
        // [deviation: announcer_http.118]
        let mut ipv4_options = tr_web__FetchOptions {
            url: options.url.clone(),
            done_func: Some(Box::new(announce_helpers::onAnnounceDone)),
            done_func_user_data: options.done_func_user_data,
            cookies: options.cookies.clone(),
            range: options.range,
            speed_limit_tag: options.speed_limit_tag,
            sndbuf: options.sndbuf,
            rcvbuf: options.rcvbuf,
            timeout_secs: options.timeout_secs,
            on_data_received: None,
            ip_proto: options.ip_proto,
        };
//|         ipv4_options.ip_proto = tr_web::FetchOptions::IPProtocol::V4;
        ipv4_options.ip_proto = tr_web__FetchOptions__IPProtocol::V4;
//|         do_make_request("IPv4"sv, std::move(ipv4_options));
        do_make_request(b"IPv4", ipv4_options);
//|
//|         // Then try to send via IPv6
//|         options.ip_proto = tr_web::FetchOptions::IPProtocol::V6;
        options.ip_proto = tr_web__FetchOptions__IPProtocol::V6;
//|         do_make_request("IPv6"sv, std::move(options));
        do_make_request(b"IPv6", options);
//|     }
    }
//| }
}
//|
//| void tr_announcerParseHttpAnnounceResponse(tr_announce_response& response, std::string_view benc, std::string_view log_name)
//| {
pub fn tr_announcerParseHttpAnnounceResponse(response: &mut tr_announce_response, benc: &[u8], log_name: &[u8]) {
//|     verboseLog("Announce response:", TR_DOWN, benc);
    verboseLog(b"Announce response:", TR_DOWN, benc);
//|
//|     struct AnnounceHandler final : public transmission::benc::BasicHandler<MaxBencDepth>
//|     {
//|         using BasicHandler = transmission::benc::BasicHandler<MaxBencDepth>;
    type AnnounceHandler__BasicHandler<'a> = benc::BasicHandler<'a, { MaxBencDepth as usize }>;
//|
//|         tr_announce_response& response_;
// [no-equivalent: field; see struct AnnounceHandler below]
//|         std::string_view const log_name_;
// [no-equivalent: field; see struct AnnounceHandler below]
//|         std::optional<size_t> row_;
// [no-equivalent: field; see struct AnnounceHandler below]
//|         tr_pex pex_;
// [no-equivalent: field; see struct AnnounceHandler below]
//|
//|         explicit AnnounceHandler(tr_announce_response& response, std::string_view log_name)
//|             : response_{ response }
//|             , log_name_{ log_name }
//|         {
impl<'a> AnnounceHandler<'a> {
    pub fn new(response: &'a mut tr_announce_response, log_name: &'a [u8]) -> Self {
        let mut this = Self {
            base: AnnounceHandler__BasicHandler::new(),
            response_: response,
            log_name_: log_name,
            row_: None,
            pex_: tr_pex::new(),
            pex_bad_port: false,
        };
//|         }
        this
    }
}
//|
//|         bool StartDict(Context const& context) override
//|         {
impl<'a> AnnounceHandler<'a> {
    pub fn StartDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
//|             BasicHandler::StartDict(context);
        self.base.StartDict(context);
//|
//|             pex_ = {};
        self.pex_ = tr_pex::new();
        self.pex_bad_port = false;
//|
//|             return true;
        return true;
//|         }
    }
}
//|
//|         bool EndDict(Context const& context) override
//|         {
impl<'a> AnnounceHandler<'a> {
    pub fn EndDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
//|             BasicHandler::EndDict(context);
        self.base.EndDict(context);
//|
//|             if (pex_.is_valid())
//|             {
        if self.pex_.is_valid() && !self.pex_bad_port {
//|                 response_.pex.push_back(pex_);
            self.response_.pex.push(self.pex_);
//|                 pex_ = {};
            self.pex_ = tr_pex::new();
//|             }
        }
//|
//|             return true;
        return true;
//|         }
    }
}
//|
//|         bool Int64(int64_t value, Context const& /*context*/) override
//|         {
impl<'a> AnnounceHandler<'a> {
    pub fn Int64(&mut self, value: i64, _: &mut benc::Handler__Context<'a, '_>) -> bool {
        let response = &mut *self.response_;
        let log_name = self.log_name_;
//|             if (pathIs("interval"sv))
//|             {
        if self.base.pathIs((sv!("interval"),)) {
//|                 response_.interval = static_cast<time_t>(value);
            // [deviation: announcer.652] ANNOUNCER-B2: intervals are clamped to 0..=i32::MAX where they are parsed
            response.interval = value.clamp(0, i32::MAX as i64);
//|             }
        }
//|             else if (pathIs("min interval"sv))
//|             {
        else if self.base.pathIs((sv!("min interval"),)) {
//|                 response_.min_interval = static_cast<time_t>(value);
            response.min_interval = value.clamp(0, i32::MAX as i64);
//|             }
        }
//|             else if (pathIs("complete"sv))
//|             {
        else if self.base.pathIs((sv!("complete"),)) {
//|                 response_.seeders = value;
            response.seeders = Some(value);
//|             }
        }
//|             else if (pathIs("incomplete"sv))
//|             {
        else if self.base.pathIs((sv!("incomplete"),)) {
//|                 response_.leechers = value;
            response.leechers = Some(value);
//|             }
        }
//|             else if (pathIs("downloaded"sv))
//|             {
        else if self.base.pathIs((sv!("downloaded"),)) {
//|                 response_.downloads = value;
            response.downloads = Some(value);
//|             }
        }
//|             else if (pathIs("peers"sv, ArrayKey, "port"sv))
//|             {
        else if self.base.pathIs((sv!("peers"), AnnounceHandler__BasicHandler::ArrayKey, sv!("port"))) {
//|                 pex_.socket_address.port_.set_host(static_cast<uint16_t>(value));
            // [deviation: announcer.657] ANNOUNCER-B6: a port outside 0..=65535 leaves the port unset, so the entry is dropped
            if let Ok(port) = u16::try_from(value) {
                self.pex_.socket_address.port_.set_host(port);
            } else {
                self.pex_bad_port = true;
            }
//|             }
        }
//|             else
//|             {
        else {
//|                 tr_logAddDebug(fmt::format("unexpected path '{}' int '{}'", path(), value), log_name_);
            // [deviation: announcer_http.150]
            tr_logAddDebug!(bformat!("unexpected path '{}' int '{}'", B(&self.base.path()), value), log_name);
//|             }
        }
//|
//|             return true;
        return true;
//|         }
    }
}
//|
//|         bool String(std::string_view value, Context const& /*context*/) override
//|         {
impl<'a> AnnounceHandler<'a> {
    pub fn String(&mut self, value: &[u8], _: &mut benc::Handler__Context<'a, '_>) -> bool {
        let response = &mut *self.response_;
        let log_name = self.log_name_;
//|             if (pathIs("failure reason"sv))
//|             {
        if self.base.pathIs((sv!("failure reason"),)) {
//|                 response_.errmsg = value;
            response.errmsg = value.to_vec();
//|             }
        }
//|             else if (pathIs("warning message"sv))
//|             {
        else if self.base.pathIs((sv!("warning message"),)) {
//|                 response_.warning = value;
            response.warning = value.to_vec();
//|             }
        }
//|             else if (pathIs("tracker id"sv))
//|             {
        else if self.base.pathIs((sv!("tracker id"),)) {
//|                 response_.tracker_id = value;
            response.tracker_id = value.to_vec();
//|             }
        }
//|             else if (pathIs("peers"sv))
//|             {
        else if self.base.pathIs((sv!("peers"),)) {
//|                 response_.pex = tr_pex::from_compact_ipv4(std::data(value), std::size(value), nullptr, 0);
            response.pex = tr_pex::from_compact_ipv4(value, &[]);
//|             }
        }
//|             else if (pathIs("peers6"sv))
//|             {
        else if self.base.pathIs((sv!("peers6"),)) {
//|                 response_.pex6 = tr_pex::from_compact_ipv6(std::data(value), std::size(value), nullptr, 0);
            response.pex6 = tr_pex::from_compact_ipv6(value, &[]);
//|             }
        }
//|             else if (pathIs("peers"sv, ArrayKey, "ip"sv))
//|             {
        else if self.base.pathIs((sv!("peers"), AnnounceHandler__BasicHandler::ArrayKey, sv!("ip"))) {
//|                 if (auto const addr = tr_address::from_string(value); addr)
//|                 {
{
    let addr = tr_address::from_string(value);
    if addr.is_some() {
//|                     pex_.socket_address.address_ = *addr;
        self.pex_.socket_address.address_ = addr.unwrap();
//|                 }
} }
//|             }
        }
//|             else if (pathIs("peers"sv, ArrayKey, "peer id"sv))
//|             {
        else if self.base.pathIs((sv!("peers"), AnnounceHandler__BasicHandler::ArrayKey, sv!("peer id"))) {
//|                 // unused
//|             }
        }
//|             else if (pathIs("external ip"sv) && std::size(value) == 4)
//|             {
        else if self.base.pathIs((sv!("external ip"),)) && value.len() == 4 {
//|                 auto const [addr, out] = tr_address::from_compact_ipv4(reinterpret_cast<std::byte const*>(std::data(value)));
            // value holds 4 bytes, so the read succeeds
            let addr = tr_address::from_compact_ipv4(value).map(|(addr, _)| addr);
//|                 response_.external_ip = addr;
            response.external_ip = addr;
//|             }
        }
//|             else
//|             {
        else {
//|                 tr_logAddDebug(fmt::format("unexpected path '{}' int '{}'", path(), value), log_name_);
            // [deviation: announcer_http.151]
            tr_logAddDebug!(bformat!("unexpected path '{}' int '{}'", B(&self.base.path()), B(value)), log_name);
//|             }
        }
//|
//|             return true;
        return true;
//|         }
    }
}
//|     };
#[repr(C)]
pub struct AnnounceHandler<'a> {
    pub base: AnnounceHandler__BasicHandler<'a>,
    pub response_: &'a mut tr_announce_response,
    // [gap: stored string_view]
    pub log_name_: &'a [u8],
    pub row_: Option<usize>,
    pub pex_: tr_pex,
    // [deviation: announcer.657] ANNOUNCER-B6: set when the current peer entry has a port outside 0..=65535; the entry is then dropped
    pub pex_bad_port: bool,
}
impl<'a> benc::Handler<'a> for AnnounceHandler<'a> {
    fn Int64(&mut self, a: i64, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(AnnounceHandler::Int64(self, a, context))
    }
    fn String(&mut self, a: &[u8], context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(AnnounceHandler::String(self, a, context))
    }
    fn StartDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(AnnounceHandler::StartDict(self, context))
    }
    fn Key(&mut self, a: &'a [u8], context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.Key(a, context))
    }
    fn EndDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(AnnounceHandler::EndDict(self, context))
    }
    fn StartArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.StartArray(context))
    }
    fn EndArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.EndArray(context))
    }
}
//|
//|     auto stack = transmission::benc::ParserStack<MaxBencDepth>{};
    let mut stack = benc::ParserStack::<{ MaxBencDepth as usize }>::new();
//|     auto handler = AnnounceHandler{ response, log_name };
    let mut handler = AnnounceHandler::new(response, log_name);
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     transmission::benc::parse(benc, stack, handler, nullptr, &error);
    let _ = benc::parse_with_error(benc, &mut stack, &mut handler, &mut error);
//|     if (error)
//|     {
    if error.operator_bool() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't parse announce response: {error} ({error_code})")),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())),
//|             log_name);
        // [deviation: announcer_http.152]
        tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't parse announce response: {error} ({error_code})"), &[("error", &B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]), log_name);
//|     }
    }
//| }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace scrape_helpers
//| {
mod scrape_helpers {
    use super::*;
//| class scrape_data
//| {
//| public:
// [no-equivalent: access specifier]
//|     scrape_data(tr_scrape_response_func response_func, std::string_view log_name)
//|         : response_func_{ std::move(response_func) }
//|         , log_name_{ log_name }
//|     {
impl scrape_data {
    pub fn new(response_func: tr_scrape_response_func, log_name: &[u8]) -> Self {
        let mut this = Self {
            response_: tr_scrape_response::new(),
            response_func_: response_func,
            log_name_: log_name.to_vec(),
        };
//|     }
        this
    }
}
//|
//|     [[nodiscard]] constexpr auto& response() noexcept
//|     {
impl scrape_data {
    pub fn response(&mut self) -> &mut tr_scrape_response {
//|         return response_;
        return &mut self.response_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& log_name() const noexcept
//|     {
impl scrape_data {
    pub fn log_name(&self) -> &Vec<u8> {
//|         return log_name_;
        return &self.log_name_;
//|     }
    }
}
//|
//|     void invoke_callback() const
//|     {
// [deviation: announcer_http.160]
impl scrape_data {
    pub fn invoke_callback(&mut self) {
//|         if (response_func_)
//|         {
        if self.response_func_.is_some() {
//|             response_func_(response_);
            (self.response_func_.as_mut().unwrap())(&self.response_);
//|         }
        }
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_scrape_response response_ = {};
// [no-equivalent: field; see struct scrape_data below]
//|     tr_scrape_response_func response_func_;
// [no-equivalent: field; see struct scrape_data below]
//|     std::string log_name_;
// [no-equivalent: field; see struct scrape_data below]
//| };
#[repr(C)]
pub struct scrape_data {
    pub response_: tr_scrape_response,
    pub response_func_: tr_scrape_response_func,
    pub log_name_: Vec<u8>,
}
//|
//| void onScrapeDone(tr_web::FetchResponse const& web_response)
//| {
pub fn onScrapeDone(web_response: &tr_web__FetchResponse) {
//|     auto const& [status, body, primary_ip, did_connect, did_timeout, vdata] = web_response;
let status = web_response.status;
let body = &web_response.body;
let primary_ip = &web_response.primary_ip;
let did_connect = web_response.did_connect;
let did_timeout = web_response.did_timeout;
let vdata = web_response.user_data;
//|     auto* const data = static_cast<scrape_data*>(vdata);
let data = vdata as *mut scrape_data;
//|
//|     auto& response = data->response();
// SAFETY: the pointer is the live, uniquely accessed scrape state that the fetch callback was handed, as scrape_data_mut documents
let data_ref = unsafe { scrape_data_mut(&data) };
let response = &mut data_ref.response_;
//|     response.did_connect = did_connect;
response.did_connect = did_connect;
//|     response.did_timeout = did_timeout;
response.did_timeout = did_timeout;
//|
//|     auto const scrape_url_sv = response.scrape_url.sv();
let scrape_url_sv = response.scrape_url.sv();
//|     tr_logAddTrace(fmt::format("Got scrape response for '{}'", scrape_url_sv), data->log_name());
let log_name = &data_ref.log_name_;
// [deviation: announcer_http.156]
tr_logAddTrace!(bformat!("Got scrape response for '{}'", B(scrape_url_sv)), log_name);
//|
//|     if (status != HTTP_OK)
//|     {
    // [deviation: announcer_http.158]
    if status != 200 /* HTTP_OK */ {
//|         auto const* const response_str = tr_webGetResponseStr(status);
        let response_str = tr_webGetResponseStr(status);
//|         response.errmsg = fmt::format("Tracker HTTP response {:d} ({:s})", status, response_str);
        let response_str_sv = response_str_to_sv(response_str);
        // [deviation: announcer_http.157]
        response.errmsg = bformat!("Tracker HTTP response {} ({})", status, B(response_str_sv));
//|     }
    }
//|     else if (!std::empty(body))
//|     {
    else if !body.is_empty() {
//|         tr_announcerParseHttpScrapeResponse(response, body, data->log_name());
        tr_announcerParseHttpScrapeResponse(response, body, log_name);
//|     }
    }
//|
//|     data->invoke_callback();
    data_ref.invoke_callback();
//|     delete data;
    // SAFETY: data came from Box::into_raw in tr_tracker_http_scrape, and this is its last use
    unsafe { drop(Box::from_raw(data)) };
//| }
}
//|
//| void scrape_url_new(tr_pathbuf& scrape_url, tr_scrape_request const& req)
//| {
pub fn scrape_url_new(scrape_url: &mut tr_pathbuf, req: &tr_scrape_request) {
//|     scrape_url = req.scrape_url.sv();
    scrape_url.operator_assign(req.scrape_url.sv());
//|     char delimiter = tr_strv_contains(scrape_url, '?') ? '&' : '?';
    let mut delimiter: u8 = if tr_strv_contains(scrape_url.sv(), b'?') { b'&' } else { b'?' };
//|
//|     for (size_t i = 0; i < req.info_hash_count; ++i)
//|     {
{ let mut i: usize = 0;
    while i < req.info_hash_count {
//|         scrape_url.append(delimiter, "info_hash=");
        scrape_url.append__4((delimiter, b"info_hash="));
//|         tr_urlPercentEncode(std::back_inserter(scrape_url), req.info_hash[i]);
        url_percent_encode_digest(&mut *scrape_url, &req.info_hash[i]);
//|         delimiter = '&';
        delimiter = b'&';
//|     }
        i = i.wrapping_add(1);
} }
//| }
}
//| } // namespace scrape_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_tracker_http_scrape(tr_session const* session, tr_scrape_request const& request, tr_scrape_response_func on_response)
//| {
pub fn tr_tracker_http_scrape(session: *mut tr_session, request: &tr_scrape_request, on_response: tr_scrape_response_func) {
//|     using namespace scrape_helpers;
// [no-equivalent: using-directive]
//|
//|     auto* d = new scrape_data{ std::move(on_response), request.log_name };
    let mut d = Box::new(scrape_helpers::scrape_data::new(on_response, &request.log_name));
//|
//|     auto& response = d->response();
    let response = &mut d.response_;
//|     response.scrape_url = request.scrape_url;
    response.scrape_url = request.scrape_url;
//|     response.row_count = request.info_hash_count;
    response.row_count = request.info_hash_count;
//|     for (size_t i = 0; i < response.row_count; ++i)
//|     {
{ let mut i: usize = 0;
    while i < response.row_count {
//|         response.rows[i].info_hash = request.info_hash[i];
        response.rows[i].info_hash = request.info_hash[i];
//|     }
        i = i.wrapping_add(1);
} }
//|
//|     auto scrape_url = tr_pathbuf{};
    let mut scrape_url = tr_pathbuf::new();
//|     scrape_url_new(scrape_url, request);
    scrape_helpers::scrape_url_new(&mut scrape_url, request);
//|     tr_logAddTrace(fmt::format("Sending scrape to libcurl: '{}'", scrape_url), request.log_name);
    // [deviation: announcer_http.159]
    tr_logAddTrace!(bformat!("Sending scrape to libcurl: '{}'", B(scrape_url.sv())), &request.log_name);
//|     auto options = tr_web::FetchOptions{ scrape_url, onScrapeDone, d };
    // ownership of the scrape state passes to the fetch; onScrapeDone frees it
    let d = Box::into_raw(d);
    let mut options = tr_web__FetchOptions::new(
        scrape_url.sv(),
        Box::new(scrape_helpers::onScrapeDone),
        d as *mut c_void,
        tr_web__FetchOptions::DefaultTimeoutSecs,
    );
//|     options.timeout_secs = TrScrapeTimeoutSec;
    options.timeout_secs = TrScrapeTimeoutSec;
//|     options.sndbuf = 4096;
    options.sndbuf = Some(4096);
//|     options.rcvbuf = 4096;
    options.rcvbuf = Some(4096);
//|     session->fetch(std::move(options));
    // SAFETY: session is the live session passed by the caller (raw pointer, no `&mut tr_session` held across the call, D-081/D-115(a1)); fetch touches only web_
    unsafe { tr_session::fetch(session, options) };
//| }
}
//|
//| void tr_announcerParseHttpScrapeResponse(tr_scrape_response& response, std::string_view benc, std::string_view log_name)
//| {
pub fn tr_announcerParseHttpScrapeResponse(response: &mut tr_scrape_response, benc: &[u8], log_name: &[u8]) {
//|     verboseLog("Scrape response:", TR_DOWN, benc);
    verboseLog(b"Scrape response:", TR_DOWN, benc);
//|
//|     struct ScrapeHandler final : public transmission::benc::BasicHandler<MaxBencDepth>
//|     {
//|         using BasicHandler = transmission::benc::BasicHandler<MaxBencDepth>;
    type ScrapeHandler__BasicHandler<'a> = benc::BasicHandler<'a, { MaxBencDepth as usize }>;
//|
//|         tr_scrape_response& response_;
// [no-equivalent: field; see struct ScrapeHandler below]
//|         std::string_view const log_name_;
// [no-equivalent: field; see struct ScrapeHandler below]
//|         std::optional<size_t> row_;
// [no-equivalent: field; see struct ScrapeHandler below]
//|
//|         explicit ScrapeHandler(tr_scrape_response& response, std::string_view const log_name)
//|             : response_{ response }
//|             , log_name_{ log_name }
//|         {
impl<'a> ScrapeHandler<'a> {
    pub fn new(response: &'a mut tr_scrape_response, log_name: &'a [u8]) -> Self {
        let mut this = Self {
            base: ScrapeHandler__BasicHandler::new(),
            response_: response,
            log_name_: log_name,
            row_: None,
        };
//|         }
        this
    }
}
//|
//|         bool Key(std::string_view value, Context const& context) override
//|         {
impl<'a> ScrapeHandler<'a> {
    pub fn Key(&mut self, value: &'a [u8], context: &mut benc::Handler__Context<'a, '_>) -> bool {
//|             BasicHandler::Key(value, context);
        self.base.Key(value, context);
//|
//|             if (auto cur_depth = depth(); cur_depth < 2U || !pathStartsWith("files"sv))
//|             {
{
    let cur_depth = self.base.depth();
    if cur_depth < 2 || !self.base.pathStartsWith((sv!("files"),)) {
//|                 row_.reset();
        self.row_ = None;
//|             }
    }
//|             else if (cur_depth > 2U)
//|             {
    else if cur_depth > 2 {
//|                 // do nothing
//|             }
    }
//|             else if (std::size(value) != std::tuple_size_v<tr_sha1_digest_t>)
//|             {
    else if value.len() != std::mem::size_of::<tr_sha1_digest_t>() {
//|                 row_.reset();
        self.row_ = None;
//|             }
    }
//|             else if (auto const it = std::find_if(
//|                          std::begin(response_.rows),
//|                          std::end(response_.rows),
//|                          [value](auto const& row)
//|                          {
//|                              auto const row_hash = std::string_view{ reinterpret_cast<char const*>(std::data(row.info_hash)),
//|                                                                      std::size(row.info_hash) };
//|                              return row_hash == value;
//|                          });
//|                      it == std::end(response_.rows))
//|             {
    else {
        // [deviation: announcer_http.500]
        let rows = &self.response_.rows;
        let it: usize = rows.iter().position(|row| &row.info_hash[..] == value).unwrap_or(rows.len());
        if it == rows.len() {
//|                 row_.reset();
            self.row_ = None;
//|             }
        }
//|             else
//|             {
        else {
//|                 row_ = it - std::begin(response_.rows);
            self.row_ = Some(it);
//|             }
        } } }
//|
//|             return true;
        return true;
//|         }
    }
}
//|
//|         bool Int64(int64_t value, Context const& /*context*/) override
//|         {
impl<'a> ScrapeHandler<'a> {
    pub fn Int64(&mut self, value: i64, _: &mut benc::Handler__Context<'a, '_>) -> bool {
        let response = &mut *self.response_;
        let log_name = self.log_name_;
//|             auto const is_value = row_ && depth() == 3U;
        let is_value = self.row_.is_some() && self.base.depth() == 3;
//|             if (auto const key = currentKey(); is_value && key == "complete"sv)
//|             {
{
    let key = self.base.currentKey();
    if is_value && key == Some(sv!("complete")) {
//|                 response_.rows[*row_].seeders = value;
        response.rows[self.row_.unwrap()].seeders = Some(value);
//|             }
    }
//|             else if (is_value && key == "downloaded"sv)
//|             {
    else if is_value && key == Some(sv!("downloaded")) {
//|                 response_.rows[*row_].downloads = value;
        response.rows[self.row_.unwrap()].downloads = Some(value);
//|             }
    }
//|             else if (is_value && key == "incomplete"sv)
//|             {
    else if is_value && key == Some(sv!("incomplete")) {
//|                 response_.rows[*row_].leechers = value;
        response.rows[self.row_.unwrap()].leechers = Some(value);
//|             }
    }
//|             else if (is_value && key == "downloaders"sv)
//|             {
    else if is_value && key == Some(sv!("downloaders")) {
//|                 response_.rows[*row_].downloaders = value;
        response.rows[self.row_.unwrap()].downloaders = Some(value);
//|             }
    }
//|             else if (pathIs("flags"sv, "min_request_interval"sv))
//|             {
    else if self.base.pathIs((sv!("flags"), sv!("min_request_interval"))) {
//|                 response_.min_request_interval = static_cast<time_t>(value);
        // [deviation: announcer.652] ANNOUNCER-B2: clamp to 0..=i32::MAX
        response.min_request_interval = value.clamp(0, i32::MAX as i64);
//|             }
    }
//|             else
//|             {
    else {
//|                 tr_logAddDebug(fmt::format("unexpected path '{}' int '{}'", path(), value), log_name_);
        // [deviation: announcer_http.153]
        tr_logAddDebug!(bformat!("unexpected path '{}' int '{}'", B(&self.base.path()), value), log_name);
//|             }
} }
//|
//|             return true;
        return true;
//|         }
    }
}
//|
//|         bool String(std::string_view value, Context const& /*context*/) override
//|         {
impl<'a> ScrapeHandler<'a> {
    pub fn String(&mut self, value: &[u8], _: &mut benc::Handler__Context<'a, '_>) -> bool {
        let response = &mut *self.response_;
        let log_name = self.log_name_;
//|             if (pathIs("failure reason"sv))
//|             {
        if self.base.pathIs((sv!("failure reason"),)) {
//|                 response_.errmsg = value;
            response.errmsg = value.to_vec();
//|             }
        }
//|             else
//|             {
        else {
//|                 tr_logAddDebug(fmt::format("unexpected path '{}' str '{}'", path(), value), log_name_);
            // [deviation: announcer_http.154]
            tr_logAddDebug!(bformat!("unexpected path '{}' str '{}'", B(&self.base.path()), B(value)), log_name);
//|             }
        }
//|
//|             return true;
        return true;
//|         }
    }
}
//|     };
#[repr(C)]
pub struct ScrapeHandler<'a> {
    pub base: ScrapeHandler__BasicHandler<'a>,
    pub response_: &'a mut tr_scrape_response,
    // [gap: stored string_view]
    pub log_name_: &'a [u8],
    pub row_: Option<usize>,
}
impl<'a> benc::Handler<'a> for ScrapeHandler<'a> {
    fn Int64(&mut self, a: i64, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ScrapeHandler::Int64(self, a, context))
    }
    fn String(&mut self, a: &[u8], context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ScrapeHandler::String(self, a, context))
    }
    fn StartDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.StartDict(context))
    }
    fn Key(&mut self, a: &'a [u8], context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ScrapeHandler::Key(self, a, context))
    }
    fn EndDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.EndDict(context))
    }
    fn StartArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.StartArray(context))
    }
    fn EndArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.EndArray(context))
    }
}
//|
//|     auto stack = transmission::benc::ParserStack<MaxBencDepth>{};
    let mut stack = benc::ParserStack::<{ MaxBencDepth as usize }>::new();
//|     auto handler = ScrapeHandler{ response, log_name };
    let mut handler = ScrapeHandler::new(response, log_name);
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     transmission::benc::parse(benc, stack, handler, nullptr, &error);
    let _ = benc::parse_with_error(benc, &mut stack, &mut handler, &mut error);
//|     if (error)
//|     {
    if error.operator_bool() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't parse scrape response: {error} ({error_code})")),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())),
//|             log_name);
        // [deviation: announcer_http.155]
        tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't parse scrape response: {error} ({error_code})"), &[("error", &B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]), log_name);
//|     }
    }
//| }
}

// ---
// Rust-only helpers (no upstream counterpart): they confine the raw-pointer and FFI operations of this module.

/// Reborrows the request state that `tr_tracker_http_announce` handed to `fetch()` via `Box::into_raw`.
/// Every caller passes either that pointer or `FetchResponse::user_data` (the same pointer); the state is freed
/// only at the end of the last `onAnnounceDone`, requests complete on the session thread, and each returned
/// reference is used for the duration of one expression, so no other reference to the state is live. The result
/// borrows the pointer variable passed in, so it cannot outlive the caller's local; callers must not keep it
/// across a call that frees or re-enters the state.
/// # Safety
/// the pointer must be the live, non-null, uniquely accessed request state, with no other reference to it live while the result is used.
// SAFETY: the contract is documented above
unsafe fn announce_data_mut(p: &*mut announce_helpers::http_announce_data) -> &mut announce_helpers::http_announce_data {
    let p = *p;
    debug_assert!(!p.is_null());
    // SAFETY: see above: p is the live, non-null, uniquely accessed request state.
    unsafe { &mut *p }
}

/// As `announce_data_mut`, for the scrape state `tr_tracker_http_scrape` handed to `fetch()`; freed at the end of
/// `onScrapeDone`.
/// # Safety
/// as `announce_data_mut`, for the scrape state.
// SAFETY: the contract is documented above
unsafe fn scrape_data_mut(p: &*mut scrape_helpers::scrape_data) -> &mut scrape_helpers::scrape_data {
    let p = *p;
    debug_assert!(!p.is_null());
    // SAFETY: see announce_data_mut: p is the live, non-null, uniquely accessed scrape state.
    unsafe { &mut *p }
}

/// Reborrows the session that called `tr_tracker_http_announce`; callers use the result for one call and never
/// keep it across `tr_session::fetch` (which mutates the session's web_ through the raw pointer).
/// # Safety
/// the pointer must be a live, non-null session while the result is used.
// SAFETY: the contract is documented above
unsafe fn session_ref(session: &*mut tr_session) -> &tr_session {
    let session = *session;
    debug_assert!(!session.is_null());
    // SAFETY: the caller of tr_tracker_http_announce passes the live session, as upstream requires; it outlives the call.
    unsafe { &*session }
}

/// `tr_webGetResponseStr()` result as a byte string.
fn response_str_to_sv(response_str: *const std::ffi::c_char) -> &'static [u8] {
    // SAFETY: tr_webGetResponseStr returns a static NUL-terminated string
    unsafe { cstr_to_sv(response_str) }
}

/// `fmt::format_to(out, ...)` / `std::copy` into a `std::back_inserter` of a tr_strbuf: appending to a tr_strbuf cannot fail.
fn copy_to_strbuf<'a, const N: usize>(src: &[u8], out: BackInserter<'a, crate::tr_strbuf::tr_strbuf<u8, N>>) -> BackInserter<'a, crate::tr_strbuf::tr_strbuf<u8, N>> {
    // SAFETY: OutputIt::put for a tr_strbuf back inserter just appends and has no preconditions.
    unsafe { shim::copy(src, out) }
}

/// `tr_urlPercentEncode(std::back_inserter(out), input, escape_reserved)` for a tr_strbuf.
fn url_percent_encode<const N: usize>(out: &mut crate::tr_strbuf::tr_strbuf<u8, N>, input: &[u8], escape_reserved: bool) {
    // SAFETY: the inserter appends to a tr_strbuf, which cannot fail.
    unsafe { tr_urlPercentEncode(shim::back_inserter(out), input, escape_reserved) };
}

/// `tr_urlPercentEncode(std::back_inserter(out), digest)` for a tr_strbuf.
fn url_percent_encode_digest<const N: usize>(out: &mut crate::tr_strbuf::tr_strbuf<u8, N>, digest: &tr_sha1_digest_t) {
    // SAFETY: the inserter appends to a tr_strbuf, which cannot fail.
    unsafe { tr_urlPercentEncode__2(shim::back_inserter(out), digest) };
}
