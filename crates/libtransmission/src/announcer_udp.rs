use crate::*;
//@ rewritten-from: libtransmission/announcer-udp.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // for std::find_if()
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono> // operator""ms, literals
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C/C++ standard library]
use std::ffi::c_void;
//| #include <cstdint> // uint32_t, uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring> // memcpy()
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <list>
// [no-equivalent: #include of C++ standard library]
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
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #undef gai_strerror
//| #define gai_strerror gai_strerrorA
//| #else
// [no-equivalent: preprocessor directive]
//| #include <netdb.h> // gai_strerror()
use libc;
//| #include <netinet/in.h> // IPPROTO_UDP, in_addr
// [no-equivalent: already imported]
//| #include <sys/socket.h> // sockaddr_storage, AF_INET
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #define LIBTRANSMISSION_ANNOUNCER_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/announcer.h"
use crate::announcer::*;
//| #include "libtransmission/announcer-common.h"
use crate::announcer_common::*;
//| #include "libtransmission/crypto-utils.h" // for tr_rand_obj()
use crate::crypto_utils::*;
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/peer-mgr.h" // for tr_pex::fromCompact4()
use crate::peer_mgr::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-buffer.h"
use crate::tr_buffer::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//|
//| #define logwarn(name, msg) tr_logAddWarn(msg, name)
macro_rules! logwarn {
    ($name:expr, $msg:expr) => {
        tr_logAddWarn!($msg, $name)
    };
}
//| #define logdbg(name, msg) tr_logAddDebug(msg, name)
macro_rules! logdbg {
    ($name:expr, $msg:expr) => {
        tr_logAddDebug!($msg, $name)
    };
}
//| #define logtrace(name, msg) tr_logAddTrace(msg, name)
macro_rules! logtrace {
    ($name:expr, $msg:expr) => {
        tr_logAddTrace!($msg, $name)
    };
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| // size defined by https://www.bittorrent.org/beps/bep_0015.html
//| using tau_connection_t = uint64_t;
type tau_connection_t = u64;
//| using tau_transaction_t = uint32_t;
type tau_transaction_t = u32;
//|
//| using InBuf = libtransmission::BufferReader<std::byte>;
type InBuf = dyn BufferReader<u8>;
//| using PayloadBuffer = libtransmission::StackBuffer<4096, std::byte>;
type PayloadBuffer = StackBuffer<4096, u8>;
//|
//| using ipp_t = std::underlying_type_t<tr_address_type>;
type ipp_t = u8;
//|
//| constexpr auto TauConnectionTtlSecs = time_t{ 45 };
const TauConnectionTtlSecs: i64 = 45;
//|
//| auto tau_transaction_new()
//| {
fn tau_transaction_new() -> tau_transaction_t {
//|     return tr_rand_obj<tau_transaction_t>();
    return tr_rand_obj::<tau_transaction_t>();
//| }
}
//|
//| // used in the "action" field of a request.
//| // Values defined in https://www.bittorrent.org/beps/bep_0015.html
//| enum tau_action_t : uint8_t
//| {
//|     TAU_ACTION_CONNECT = 0,
const TAU_ACTION_CONNECT: tau_action_t = tau_action_t(0);
//|     TAU_ACTION_ANNOUNCE = 1,
const TAU_ACTION_ANNOUNCE: tau_action_t = tau_action_t(1);
//|     TAU_ACTION_SCRAPE = 2,
const TAU_ACTION_SCRAPE: tau_action_t = tau_action_t(2);
//|     TAU_ACTION_ERROR = 3
const TAU_ACTION_ERROR: tau_action_t = tau_action_t(3);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
struct tau_action_t(pub u8);
//|
//| // --- SCRAPE
//|
//| struct tau_scrape_request
//| {
//|     tau_scrape_request(tr_scrape_request const& in, tr_scrape_response_func on_response)
//|         : on_response_{ std::move(on_response) }
//|     {
impl tau_scrape_request {
    pub fn new(r#in: &tr_scrape_request, on_response: tr_scrape_response_func) -> Self {
        let mut this = Self {
            payload: PayloadBuffer::new(),
            sent_at: 0,
            transaction_id: tau_transaction_new(),
            response: tr_scrape_response::new(),
            created_at_: tr_time(),
            on_response_: on_response,
        };
//|         response.scrape_url = in.scrape_url;
        this.response.scrape_url = r#in.scrape_url;
//|         response.row_count = in.info_hash_count;
        this.response.row_count = r#in.info_hash_count;
//|         for (size_t i = 0; i < response.row_count; ++i)
//|         {
        {
            let mut i: usize = 0;
            while i < this.response.row_count {
//|             response.rows[i].info_hash = in.info_hash[i];
                this.response.rows[i].info_hash = r#in.info_hash[i];
//|         }
                i = i.wrapping_add(1);
            }
        }
//|
//|         // build the payload
//|         payload.add_uint32(TAU_ACTION_SCRAPE);
        this.payload.add_uint32(TAU_ACTION_SCRAPE.0 as u32);
//|         payload.add_uint32(transaction_id);
        this.payload.add_uint32(this.transaction_id);
//|         for (size_t i = 0; i < in.info_hash_count; ++i)
//|         {
        {
            let mut i: usize = 0;
            while i < r#in.info_hash_count {
//|             payload.add(in.info_hash[i]);
                this.payload.add__2(&r#in.info_hash[i]);
//|         }
                i = i.wrapping_add(1);
            }
        }
//|     }
        this
    } }
//|
//|     [[nodiscard]] auto has_callback() const noexcept
//|     {
impl tau_scrape_request {
    pub fn has_callback(&self) -> bool {
//|         return !!on_response_;
        return self.on_response_.is_some();
//|     }
    } }
//|
//|     void request_finished() const
//|     {
impl tau_scrape_request {
    // [deviation: announcer_udp.001]
    pub fn request_finished(&mut self) {
//|         if (on_response_)
//|         {
        if self.on_response_.is_some() {
//|             on_response_(response);
            (self.on_response_.as_mut().unwrap())(&self.response);
//|         }
        }
//|     }
    } }
//|
//|     void fail(bool did_connect, bool did_timeout, std::string_view errmsg)
//|     {
impl tau_scrape_request {
    pub fn fail(&mut self, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
//|         response.did_connect = did_connect;
        self.response.did_connect = did_connect;
//|         response.did_timeout = did_timeout;
        self.response.did_timeout = did_timeout;
//|         response.errmsg = errmsg;
        self.response.errmsg = errmsg.to_vec();
//|         request_finished();
        self.request_finished();
//|     }
    } }
//|
//|     void on_response(tau_action_t action, InBuf& buf)
//|     {
impl tau_scrape_request {
    pub fn on_response(&mut self, action: tau_action_t, buf: &mut InBuf) {
//|         response.did_connect = true;
        self.response.did_connect = true;
//|         response.did_timeout = false;
        self.response.did_timeout = false;
//|
//|         if (action == TAU_ACTION_SCRAPE)
//|         {
        if action == TAU_ACTION_SCRAPE {
//|             for (size_t i = 0; i < response.row_count && std::size(buf) >= sizeof(uint32_t) * 3U; ++i)
//|             {
        {
            let mut i: usize = 0;
            while i < self.response.row_count && buf.size() >= std::mem::size_of::<u32>().wrapping_mul(3) {
//|                 auto& row = response.rows[i];
                let row = &mut self.response.rows[i];
//|                 row.seeders = buf.to_uint32();
                row.seeders = Some(buf.to_uint32() as i64);
//|                 row.downloads = buf.to_uint32();
                row.downloads = Some(buf.to_uint32() as i64);
//|                 row.leechers = buf.to_uint32();
                row.leechers = Some(buf.to_uint32() as i64);
//|             }
                i = i.wrapping_add(1);
            }
        }
//|
//|             request_finished();
        self.request_finished();
//|         }
//|         else
//|         {
        } else {
//|             std::string const errmsg = action == TAU_ACTION_ERROR && !std::empty(buf) ? buf.to_string() : _("Unknown error");
            let errmsg: Vec<u8> = if action == TAU_ACTION_ERROR && !buf.empty() { buf.to_string() } else { __!(b"Unknown error").to_vec() };
//|             fail(true, false, errmsg);
            self.fail(true, false, &errmsg);
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto expires_at() const noexcept
//|     {
impl tau_scrape_request {
    pub fn expires_at(&self) -> i64 {
//|         return created_at_ + TrScrapeTimeoutSec.count();
        return self.created_at_ + TrScrapeTimeoutSec.count();
//|     }
    } }
//|
//|     PayloadBuffer payload;
// [no-equivalent: field; see struct tau_scrape_request below]
//|
//|     time_t sent_at = 0;
// [no-equivalent: field; see struct tau_scrape_request below]
//|     tau_transaction_t const transaction_id = tau_transaction_new();
// [no-equivalent: field; see struct tau_scrape_request below]
//|
//|     tr_scrape_response response = {};
// [no-equivalent: field; see struct tau_scrape_request below]
//|
//|     static auto constexpr ip_protocol = TR_AF_UNSPEC; // NOLINT(readability-identifier-naming)
impl tau_scrape_request {
    pub const ip_protocol: tr_address_type = TR_AF_UNSPEC;
}
//|
//| private:
// [no-equivalent: access specifier]
//|     time_t const created_at_ = tr_time();
// [no-equivalent: field; see struct tau_scrape_request below]
//|
//|     tr_scrape_response_func on_response_;
// [no-equivalent: field; see struct tau_scrape_request below]
//| };
#[repr(C)]
struct tau_scrape_request {
    pub payload: PayloadBuffer,
    pub sent_at: i64,
    pub transaction_id: tau_transaction_t,
    pub response: tr_scrape_response,
    created_at_: i64,
    on_response_: tr_scrape_response_func,
}
//|
//| // --- ANNOUNCE
//|
//| class tau_announce_data
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tau_announce_data(tr_announce_response_func&& on_response)
//|         : on_response_{ std::move(on_response) }
//|     {
impl tau_announce_data {
    pub fn new(on_response: tr_announce_response_func) -> Self {
        let mut this = Self {
            succeeded_: std::cell::Cell::new(false),
            failed_responses_: std::cell::RefCell::new(None),
            on_response_: std::cell::RefCell::new(on_response),
            requests_sent_count_: std::cell::Cell::new(0),
            requests_answered_count_: std::cell::Cell::new(0),
        };
//|     }
        this
    } }
//|
//|     constexpr void inc_request_sent_count() noexcept
//|     {
impl tau_announce_data {
    pub fn inc_request_sent_count(&self) {
//|         ++requests_sent_count_;
        self.requests_sent_count_.set(self.requests_sent_count_.get().wrapping_add(1));
//|     }
    } }
//|
//|     void on_response(tr_announce_response&& response, bool is_success)
//|     {
impl tau_announce_data {
    // [deviation: announcer_udp.603] UNS-04: the data is session-thread state shared by `Rc` between the requests of one
    // announce, so every field is a cell and there is no `&mut` to alias. The callback (and the stored failure
    // response) is taken out of its cell for the call, so no `RefCell` borrow spans the callback.
    pub fn on_response(&self, response: tr_announce_response, is_success: bool) {
//|         TR_ASSERT(on_response_);
        TR_ASSERT!(self.on_response_.borrow().is_some());
//|         if (!on_response_)
//|         {
        if self.on_response_.borrow().is_none() {
//|             return;
            return;
//|         }
        }
//|
//|         auto const got_all_responses = ++requests_answered_count_ == requests_sent_count_;
        let got_all_responses = {
            self.requests_answered_count_.set(self.requests_answered_count_.get().wrapping_add(1));
            self.requests_answered_count_.get()
        } == self.requests_sent_count_.get();
//|
//|         if (is_success)
//|         {
        if is_success {
//|             on_response_(response);
            self.call_on_response(&response);
//|             succeeded_ = true;
            self.succeeded_.set(true);
//|         }
//|         else if (!succeeded_)
//|         {
        } else if !self.succeeded_.get() {
//|             if (!failed_responses_ || tr_announce_response::compare_failed(*failed_responses_, response) < 0)
//|             {
            let mut failed = self.failed_responses_.borrow_mut();
            if failed.is_none() || tr_announce_response::compare_failed(failed.as_ref().unwrap(), &response) < 0 {
//|                 failed_responses_ = std::move(response);
                *failed = Some(response);
//|             }
            }
//|
//|             if (got_all_responses)
//|             {
            drop(failed);
            if got_all_responses {
//|                 on_response_(*failed_responses_);
                let failed = self.failed_responses_.borrow_mut().take().unwrap();
                self.call_on_response(&failed);
                *self.failed_responses_.borrow_mut() = Some(failed);
//|             }
            }
//|         }
        }
//|     }
    }
    fn call_on_response(&self, response: &tr_announce_response) {
        let mut cb = self.on_response_.borrow_mut().take();
        if let Some(f) = cb.as_mut() {
            f(response);
        }
        *self.on_response_.borrow_mut() = cb;
    } }
//|
//| private:
// [no-equivalent: access specifier]
//|     bool succeeded_ = false;
// [no-equivalent: field; see struct tau_announce_data below]
//|
//|     std::optional<tr_announce_response> failed_responses_;
// [no-equivalent: field; see struct tau_announce_data below]
//|
//|     tr_announce_response_func on_response_;
// [no-equivalent: field; see struct tau_announce_data below]
//|
//|     uint8_t requests_sent_count_ = {};
// [no-equivalent: field; see struct tau_announce_data below]
//|     uint8_t requests_answered_count_ = {};
// [no-equivalent: field; see struct tau_announce_data below]
//| };
#[repr(C)]
struct tau_announce_data {
    succeeded_: std::cell::Cell<bool>,
    failed_responses_: std::cell::RefCell<Option<tr_announce_response>>,
    on_response_: std::cell::RefCell<tr_announce_response_func>,
    requests_sent_count_: std::cell::Cell<u8>,
    requests_answered_count_: std::cell::Cell<u8>,
}
//|
//| struct tau_announce_request
//| {
//|     tau_announce_request(
//|         tr_address_type ip_protocol_in,
//|         std::optional<tr_address> announce_ip,
//|         tr_announce_request const& in,
//|         std::shared_ptr<tau_announce_data> data)
//|         : ip_protocol{ ip_protocol_in }
//|         , data_{ std::move(data) }
//|     {
impl tau_announce_request {
    pub fn new(ip_protocol_in: tr_address_type, announce_ip: Option<tr_address>, r#in: &tr_announce_request, data: std::rc::Rc<tau_announce_data>) -> Self {
        let mut this = Self {
            payload: PayloadBuffer::new(),
            ip_protocol: ip_protocol_in,
            sent_at: 0,
            transaction_id: tau_transaction_new(),
            response: tr_announce_response::new(),
            created_at_: tr_time(),
            data_: data,
        };
//|         // https://www.bittorrent.org/beps/bep_0015.html sets key size at 32 bits
//|         static_assert(sizeof(tr_announce_request::key) == sizeof(uint32_t));
        const _: () = assert!(std::mem::size_of::<tr_announce_key_t>() == std::mem::size_of::<u32>());
//|
//|         response.info_hash = in.info_hash;
        this.response.info_hash = r#in.info_hash;
//|
//|         // build the payload
//|         payload.add_uint32(TAU_ACTION_ANNOUNCE);
        this.payload.add_uint32(TAU_ACTION_ANNOUNCE.0 as u32);
//|         payload.add_uint32(transaction_id);
        this.payload.add_uint32(this.transaction_id);
//|         payload.add(in.info_hash);
        this.payload.add__2(&r#in.info_hash);
//|         payload.add(in.peer_id);
        this.payload.add__2(&r#in.peer_id);
//|         payload.add_uint64(in.down);
        this.payload.add_uint64(r#in.down);
//|         payload.add_uint64(in.leftUntilComplete);
        this.payload.add_uint64(r#in.leftUntilComplete);
//|         payload.add_uint64(in.up);
        this.payload.add_uint64(r#in.up);
//|         payload.add_uint32(get_tau_announce_event(in.event));
        this.payload.add_uint32(Self::get_tau_announce_event(r#in.event).0 as u32);
//|         if (announce_ip && announce_ip->is_ipv4())
//|         {
        if announce_ip.is_some() && announce_ip.as_ref().unwrap().is_ipv4() {
//|             // Since size of IP field is only 4 bytes long, we can only announce IPv4 addresses
//|             payload.add_address(*announce_ip);
            this.payload.add_address(announce_ip.as_ref().unwrap());
//|         }
        } else {
//|         else
//|         {
//|             payload.add_uint32(0U);
            this.payload.add_uint32(0);
//|         }
        }
//|         payload.add_uint32(in.key);
        this.payload.add_uint32(r#in.key);
//|         payload.add_uint32(in.numwant);
        this.payload.add_uint32(r#in.numwant as u32);
//|         payload.add_port(in.port);
        this.payload.add_port(r#in.port);
//|
//|         data_->inc_request_sent_count();
        this.data_.inc_request_sent_count();
//|     }
        this
    } }
//|
//|     [[nodiscard]] auto has_callback() const noexcept
//|     {
impl tau_announce_request {
    pub fn has_callback(&self) -> bool {
//|         return !!data_;
        // [deviation: announcer_udp.603] an `Rc` is never null and data_ is never reset, so the request always has its callback data
        return true;
//|     }
    } }
//|
//|     void fail(bool did_connect, bool did_timeout, std::string_view errmsg)
//|     {
impl tau_announce_request {
    pub fn fail(&mut self, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
//|         response.did_connect = did_connect;
        self.response.did_connect = did_connect;
//|         response.did_timeout = did_timeout;
        self.response.did_timeout = did_timeout;
//|         response.errmsg = errmsg;
        self.response.errmsg = errmsg.to_vec();
//|         data_->on_response(std::move(response), false);
        self.data_.on_response(std::mem::take(&mut self.response), false);
//|     }
    } }
//|
//|     void on_response(tr_address_type ip_protocol_resp, tau_action_t action, InBuf& buf)
//|     {
impl tau_announce_request {
    pub fn on_response(&mut self, ip_protocol_resp: tr_address_type, action: tau_action_t, buf: &mut InBuf) {
//|         auto const buflen = std::size(buf);
        let buflen = buf.size();
//|
//|         response.did_connect = true;
        self.response.did_connect = true;
//|         response.did_timeout = false;
        self.response.did_timeout = false;
//|
//|         if (action == TAU_ACTION_ANNOUNCE && buflen >= 3 * sizeof(uint32_t))
//|         {
        if action == TAU_ACTION_ANNOUNCE && buflen >= std::mem::size_of::<u32>().wrapping_mul(3) {
//|             response.interval = buf.to_uint32();
            self.response.interval = buf.to_uint32() as i64;
//|             response.leechers = buf.to_uint32();
            self.response.leechers = Some(buf.to_uint32() as i64);
//|             response.seeders = buf.to_uint32();
            self.response.seeders = Some(buf.to_uint32() as i64);
//|
//|             switch (ip_protocol_resp)
//|             {
            match ip_protocol_resp {
//|             case TR_AF_INET:
                TR_AF_INET => {
//|                 response.pex = tr_pex::from_compact_ipv4(std::data(buf), std::size(buf), nullptr, 0);
                    // [deviation: peer_mgr.665] the compact peers are passed as the buffer's byte slice
                    self.response.pex = tr_pex::from_compact_ipv4(buf.to_string_view(), &[]);
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|             case TR_AF_INET6:
                TR_AF_INET6 => {
//|                 response.pex6 = tr_pex::from_compact_ipv6(std::data(buf), std::size(buf), nullptr, 0);
                    self.response.pex6 = tr_pex::from_compact_ipv6(buf.to_string_view(), &[]);
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|             default:
                _ => {
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|             data_->on_response(std::move(response), true);
            self.data_.on_response(std::mem::take(&mut self.response), true);
//|         }
//|         else
//|         {
        } else {
//|             std::string const errmsg = action == TAU_ACTION_ERROR && !std::empty(buf) ? buf.to_string() : _("Unknown error");
            let errmsg: Vec<u8> = if action == TAU_ACTION_ERROR && !buf.empty() { buf.to_string() } else { __!(b"Unknown error").to_vec() };
//|             fail(true, false, errmsg);
            self.fail(true, false, &errmsg);
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto expires_at() const noexcept
//|     {
impl tau_announce_request {
    pub fn expires_at(&self) -> i64 {
//|         return created_at_ + TrAnnounceTimeoutSec.count();
        return self.created_at_ + TrAnnounceTimeoutSec.count();
//|     }
    } }
//|
//|     enum tau_announce_event : uint8_t
//|     {
//|         // https://www.bittorrent.org/beps/bep_0015.html
//|         // Used in the "event" field of an announce request.
//|         TAU_ANNOUNCE_EVENT_NONE = 0,
const TAU_ANNOUNCE_EVENT_NONE: tau_announce_request__tau_announce_event = tau_announce_request__tau_announce_event(0);
//|         TAU_ANNOUNCE_EVENT_COMPLETED = 1,
const TAU_ANNOUNCE_EVENT_COMPLETED: tau_announce_request__tau_announce_event = tau_announce_request__tau_announce_event(1);
//|         TAU_ANNOUNCE_EVENT_STARTED = 2,
const TAU_ANNOUNCE_EVENT_STARTED: tau_announce_request__tau_announce_event = tau_announce_request__tau_announce_event(2);
//|         TAU_ANNOUNCE_EVENT_STOPPED = 3
const TAU_ANNOUNCE_EVENT_STOPPED: tau_announce_request__tau_announce_event = tau_announce_request__tau_announce_event(3);
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
struct tau_announce_request__tau_announce_event(pub u8);
//|
//|     PayloadBuffer payload;
// [no-equivalent: field; see struct tau_announce_request below]
//|
//|     tr_address_type const ip_protocol;
// [no-equivalent: field; see struct tau_announce_request below]
//|     time_t sent_at = 0;
// [no-equivalent: field; see struct tau_announce_request below]
//|     tau_transaction_t const transaction_id = tau_transaction_new();
// [no-equivalent: field; see struct tau_announce_request below]
//|
//|     tr_announce_response response = {};
// [no-equivalent: field; see struct tau_announce_request below]
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] static constexpr tau_announce_event get_tau_announce_event(tr_announce_event e)
//|     {
impl tau_announce_request {
    fn get_tau_announce_event(e: tr_announce_event) -> tau_announce_request__tau_announce_event {
//|         switch (e)
//|         {
        match e {
//|         case TR_ANNOUNCE_EVENT_COMPLETED:
            TR_ANNOUNCE_EVENT_COMPLETED => {
//|             return TAU_ANNOUNCE_EVENT_COMPLETED;
                return TAU_ANNOUNCE_EVENT_COMPLETED;
            }
//|
//|         case TR_ANNOUNCE_EVENT_STARTED:
            TR_ANNOUNCE_EVENT_STARTED => {
//|             return TAU_ANNOUNCE_EVENT_STARTED;
                return TAU_ANNOUNCE_EVENT_STARTED;
            }
//|
//|         case TR_ANNOUNCE_EVENT_STOPPED:
            TR_ANNOUNCE_EVENT_STOPPED => {
//|             return TAU_ANNOUNCE_EVENT_STOPPED;
                return TAU_ANNOUNCE_EVENT_STOPPED;
            }
//|
//|         default:
            _ => {
//|             return TAU_ANNOUNCE_EVENT_NONE;
                return TAU_ANNOUNCE_EVENT_NONE;
            }
//|         }
        }
//|     }
    } }
//|
//|     time_t const created_at_ = tr_time();
// [no-equivalent: field; see struct tau_announce_request below]
//|
//|     std::shared_ptr<tau_announce_data> data_;
// [no-equivalent: field; see struct tau_announce_request below]
//| };
#[repr(C)]
struct tau_announce_request {
    pub payload: PayloadBuffer,
    pub ip_protocol: tr_address_type,
    pub sent_at: i64,
    pub transaction_id: tau_transaction_t,
    pub response: tr_announce_response,
    created_at_: i64,
    data_: std::rc::Rc<tau_announce_data>,
}

//|
//| // --- TRACKER
//|
//| struct tau_tracker
//| {
//|     using Mediator = tr_announcer_udp::Mediator;
type tau_tracker__Mediator = dyn tr_announcer_udp__Mediator;
//|
//|     tau_tracker(
//|         Mediator& mediator,
//|         std::string_view const authority_in,
//|         std::string_view const host_in,
//|         std::string_view const host_lookup_in,
//|         tr_port const port_in)
//|         : authority{ authority_in }
//|         , host{ host_in }
//|         , host_lookup{ host_lookup_in }
//|         , port{ port_in }
//|         , mediator_{ mediator }
//|     {
impl tau_tracker {
    // BUG-24 (MIRI-M-02): the mediator arrives as the raw pointer the announcer holds, so no `&mut` to it is formed here; ANNOUNCER-B10: the DNS resolver, when the mediator supplies one, is `Send + Sync` by type
    // RW-21: the tracker owns its authority, host and lookup name (upstream's string_views into the parsed URL), so the only contract left is the mediator
    /// # Safety
    /// `mediator` must stay valid (and not be accessed through another `&mut` during a call into the tracker) for the tracker's whole life.
    // SAFETY: the contract is documented above
    pub unsafe fn new(mediator: *mut tau_tracker__Mediator, resolver: Option<tr_announcer_udp__Resolver>, authority_in: &[u8], host_in: &[u8], host_lookup_in: &[u8], port_in: tr_port) -> Self {
        Self {
            authority: authority_in.to_vec(),
            host: host_in.to_vec(),
            host_lookup: host_lookup_in.to_vec(),
            port: port_in,
            connecting_at: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            connection_expiration_time: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            connection_id: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            connection_transaction_id: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            announces: std::collections::VecDeque::new(),
            scrapes: std::collections::VecDeque::new(),
            // SAFETY: only the object lifetime bound is erased; the mediator outlives the tracker, as upstream's Mediator&
            mediator_: unsafe { std::mem::transmute::<*mut (dyn tr_announcer_udp__Mediator + '_), *mut (dyn tr_announcer_udp__Mediator + 'static)>(mediator) },
            resolver_: resolver,
            addr_pending_dns_: std::array::from_fn(|_| None),
            addr_: [None; NUM_TR_AF_INET_TYPES.0 as usize],
            addr_expires_at_: [0; NUM_TR_AF_INET_TYPES.0 as usize],
        }
    } }
//|
//|     void sendto(tr_address_type ip_protocol, std::byte const* buf, size_t buflen)
//|     {
impl tau_tracker {
    // BUG-43b (DHT-UDP-B4): the datagram is a slice and the destination a sockaddr_storage; the mediator takes both as such
    pub fn sendto(&mut self, ip_protocol: tr_address_type, buf: &[u8]) {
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
//|         auto const& addr = addr_[ip_protocol];
        let addr = &self.addr_[ip_protocol.0 as usize];
//|         TR_ASSERT(addr);
        TR_ASSERT!(addr.is_some());
//|         if (!addr)
//|         {
        if addr.is_none() {
//|             return;
            return;
//|         }
        }
//|
//|         auto const& [ss, sslen] = *addr;
        let (ss, _sslen) = addr.as_ref().unwrap();
//|         mediator_.sendto(buf, buflen, reinterpret_cast<sockaddr const*>(&ss), sslen);
        // SAFETY: mediator_ outlives the tracker, as upstream: the mediator is the announcer that owns the tracker
        unsafe { (*self.mediator_).sendto(buf, ss) };
    } }
//|     }
//|
//|     void on_connection_response(tr_address_type ip_protocol, tau_action_t action, InBuf& buf)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.600]
    // RW-21: `&mut self`. The failure callbacks run on requests that are already taken out of the queues, so no borrow of the tracker is
    // used across a callback (see `take_next`); the announcer never re-enters the udp announcer from a callback (it calls it from
    // announce/scrape/upkeep only), the same assumption the `&mut self` of the `tr_announcer_udp` methods makes.
    pub fn on_connection_response(&mut self, ip_protocol: tr_address_type, action: tau_action_t, buf: &mut InBuf) {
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
//|         connecting_at[ip_protocol] = 0;
        self.connecting_at[ip_protocol.0 as usize] = 0;
//|         connection_transaction_id[ip_protocol] = 0;
        self.connection_transaction_id[ip_protocol.0 as usize] = 0;
//|
//|         if (action == TAU_ACTION_CONNECT)
//|         {
        if action == TAU_ACTION_CONNECT {
//|             auto& conn_id = connection_id[ip_protocol];
        // [no-equivalent: local reference alias; its uses are self.connection_id[ip_protocol.0 as usize]]
//|             conn_id = buf.to_uint64();
            let conn_id_value = buf.to_uint64();
            self.connection_id[ip_protocol.0 as usize] = conn_id_value;
//|             connection_expiration_time[ip_protocol] = tr_time() + TauConnectionTtlSecs;
            self.connection_expiration_time[ip_protocol.0 as usize] = tr_time() + TauConnectionTtlSecs;
//|             logdbg(
//|                 log_name(),
//|                 fmt::format("Got a new {} connection ID from tracker: {}", tr_ip_protocol_to_sv(ip_protocol), conn_id));
            // [deviation: announcer_udp.200]
            logdbg!(self.log_name(), bformat!("Got a new {} connection ID from tracker: {}", shim::B(tr_ip_protocol_to_sv(ip_protocol)), conn_id_value));
//|         }
//|         else if (action == TAU_ACTION_ERROR)
//|         {
        } else if action == TAU_ACTION_ERROR {
//|             std::string errmsg = !std::empty(buf) ? buf.to_string() :
//|                                                     fmt::format(
//|                                                         fmt::runtime(_("{ip_protocol} connection failed")),
//|                                                         fmt::arg("ip_protocol", tr_ip_protocol_to_sv(ip_protocol)));
            let errmsg: Vec<u8> = if !buf.empty() {
                buf.to_string()
            } else {
                // [deviation: announcer_udp.201]
                shim::fmt_runtime(__!(b"{ip_protocol} connection failed"), &[("ip_protocol", &shim::B(tr_ip_protocol_to_sv(ip_protocol)))])
            };
//|             fail_all(true, false, errmsg);
            // [deviation: announcer_udp.601]
            // BUG-25: only the failed family's requests fail (see fail_family); upstream fails both families
            self.fail_family(ip_protocol, true, false, &errmsg);
//|             logdbg(log_name(), std::move(errmsg));
            logdbg!(self.log_name(), errmsg);
//|         }
        }
//|
//|         upkeep();
        self.upkeep(true);
//|     }
    } }
//|
//|     void upkeep(bool timeout_reqs = true)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.600]
    pub fn upkeep(&mut self, timeout_reqs: bool) {
//|         time_t const now = tr_time();
        let now: i64 = tr_time();
//|
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        for ipp in 0..NUM_TR_AF_INET_TYPES.0 {
            let i = ipp as usize;
//|             // do we have a DNS request that's ready?
//|             if (auto& dns = addr_pending_dns_[ipp]; dns && dns->wait_for(0ms) == std::future_status::ready)
//|             {
            // [deviation: announcer_udp.500]
            if self.addr_pending_dns_[i].as_ref().is_some_and(|dns| dns.is_ready()) {
//|                 // TODO(C++23): use std::optional::transform() instead
//|                 if (auto const& addr = dns->get(); addr.has_value())
//|                 {
                // the lookup has finished, so get() does not block
                let addr = self.addr_pending_dns_[i].take().unwrap().get();
                if let Some(addr) = addr {
//|                     addr_[ipp] = addr->to_sockaddr();
                    self.addr_[i] = Some(addr.to_sockaddr__2());
//|                 }
                }
//|                 dns.reset();
                // (the take above already reset it)
//|                 addr_expires_at_[ipp] = now + DnsRetryIntervalSecs;
                self.addr_expires_at_[i] = now + tau_tracker::DnsRetryIntervalSecs;
//|             }
            }
//|         }
        }
//|
//|         // are there any tracker requests pending?
//|         if (is_idle())
//|         {
        if self.is_idle() {
//|             return;
            return;
//|         }
        }
//|
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        for ipp in 0..NUM_TR_AF_INET_TYPES.0 {
            let i = ipp as usize;
//|             auto const ipp_enum = static_cast<tr_address_type>(ipp);
            let ipp_enum = tr_address_type(ipp);
//|
//|             // update the addr if our lookup is past its shelf date
//|             if (auto& dns = addr_pending_dns_[ipp]; !dns && addr_expires_at_[ipp] <= now)
//|             {
            if self.addr_pending_dns_[i].is_none() && self.addr_expires_at_[i] <= now {
//|                 addr_[ipp].reset();
                self.addr_[i] = None;
//|                 dns = std::async(
//|                     std::launch::async,
//|                     [this, ipp_enum] { return mediator_.dns_lookup(ipp_enum, host_lookup, port.host(), log_name()); });
                // BUG-24 (ANNOUNCER-B10): the lookup thread gets owned inputs and a `Send + Sync` resolver and never touches the tracker or the mediator; a mediator without a resolver gets the default lookup, which is the trait's provided `dns_lookup` body
                let resolver = self.resolver_.clone();
                let (host_lookup, port, authority) = (self.host_lookup.clone(), self.port.host(), self.authority.clone());
                self.addr_pending_dns_[i] = Some(shim::async_launch(move || match resolver {
                    Some(resolver) => resolver(ipp_enum, &host_lookup, port, &authority),
                    None => tr_announcer_udp__Mediator__dns_lookup(ipp_enum, &host_lookup, port, &authority),
                }));
//|             }
            }
//|
//|             auto& conn_at = connecting_at[ipp];
            // [no-equivalent: local reference alias; its uses are self.connecting_at[ipp as usize]]
//|             logtrace(
//|                 log_name(),
//|                 fmt::format(
//|                     "{} connected {} ({} {}) -- connecting_at {}",
//|                     tr_ip_protocol_to_sv(ipp_enum),
//|                     is_connected(ipp_enum, now),
//|                     connection_expiration_time[ipp],
//|                     now,
//|                     conn_at));
            // [deviation: announcer_udp.202]
            logtrace!(self.log_name(), bformat!("{} connected {} ({} {}) -- connecting_at {}", shim::B(tr_ip_protocol_to_sv(ipp_enum)), self.is_connected(ipp_enum, now), self.connection_expiration_time[i], now, self.connecting_at[i]));
//|
//|             // also need a valid connection ID...
//|             if (auto const& addr = addr_[ipp]; addr && !is_connected(ipp_enum, now) && conn_at == 0)
//|             {
            if self.addr_[i].is_some() && !self.is_connected(ipp_enum, now) && self.connecting_at[i] == 0 {
//|                 TR_ASSERT(addr->first.ss_family == tr_ip_protocol_to_af(ipp_enum));
                TR_ASSERT!(self.addr_[i].as_ref().unwrap().0.ss_family as i32 == tr_ip_protocol_to_af(ipp_enum));
//|                 auto& conn_transc_id = connection_transaction_id[ipp];
                // [no-equivalent: local reference alias; its uses are self.connection_transaction_id[ipp as usize]]
//|
//|                 conn_at = now;
                self.connecting_at[i] = now;
//|                 conn_transc_id = tau_transaction_new();
                let conn_transc_id = tau_transaction_new();
                self.connection_transaction_id[i] = conn_transc_id;
//|                 logtrace(
//|                     log_name(),
//|                     fmt::format("Trying to connect {}. Transaction ID is {}", tr_ip_protocol_to_sv(ipp_enum), conn_transc_id));
                // [deviation: announcer_udp.203]
                logtrace!(self.log_name(), bformat!("Trying to connect {}. Transaction ID is {}", shim::B(tr_ip_protocol_to_sv(ipp_enum)), conn_transc_id));
//|
//|                 auto buf = PayloadBuffer{};
                let mut buf = PayloadBuffer::new();
//|                 buf.add_uint64(0x41727101980LL);
                buf.add_uint64(0x41727101980);
//|                 buf.add_uint32(TAU_ACTION_CONNECT);
                buf.add_uint32(TAU_ACTION_CONNECT.0 as u32);
//|                 buf.add_uint32(conn_transc_id);
                buf.add_uint32(conn_transc_id);
//|
//|                 sendto(ipp_enum, std::data(buf), std::size(buf));
                self.sendto(ipp_enum, buf.as_slice());
//|             }
            }
//|         }
        }
//|
//|         if (timeout_reqs)
//|         {
        if timeout_reqs {
//|             timeout_requests(now);
            self.timeout_requests(now);
//|         }
        }
//|
//|         maybe_send_requests(now);
        self.maybe_send_requests(now);
//|     }
    } }
//|
//|     [[nodiscard]] constexpr bool is_idle() const noexcept
//|     {
impl tau_tracker {
    pub fn is_idle(&self) -> bool {
//|         return std::empty(announces) && std::empty(scrapes);
        return self.announces.is_empty() && self.scrapes.is_empty();
//|     }
    } }
//|
//| private:
// [no-equivalent: access specifier]
//|     using Sockaddr = std::pair<sockaddr_storage, socklen_t>;
type tau_tracker__Sockaddr = (libc::sockaddr_storage, libc::socklen_t);
//|     using MaybeSockaddr = std::optional<Sockaddr>;
type tau_tracker__MaybeSockaddr = Option<tau_tracker__Sockaddr>;
//|
//|     [[nodiscard]] constexpr bool is_connected(tr_address_type ip_protocol, time_t now) const noexcept
//|     {
impl tau_tracker {
    fn is_connected(&self, ip_protocol: tr_address_type, now: i64) -> bool {
//|         return connection_id[ip_protocol] != tau_connection_t{} && now < connection_expiration_time[ip_protocol];
        return self.connection_id[ip_protocol.0 as usize] != 0 && now < self.connection_expiration_time[ip_protocol.0 as usize];
//|     }
    } }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool has_addr() const noexcept
//|     {
impl tau_tracker {
    fn has_addr(&self) -> bool {
//|         return std::any_of(std::begin(addr_), std::end(addr_), [](auto const& o) { return !!o; });
        return self.addr_.iter().any(|o| o.is_some());
//|     }
    } }
//|
//|     void fail_all(bool did_connect, bool did_timeout, std::string_view errmsg)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    // (dead code since BUG-25: no caller; removal belongs to the dead-code units, D-3930)
    unsafe fn fail_all(this: *mut Self, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
//|         for (auto& req : scrapes)
//|         {
        // [deviation: announcer_udp.050]
        let mut it_scrapes: usize = 0;
        // SAFETY: this is the live tracker; the length is re-read at every step because the walk's own bookkeeping can change it; no completion callback can reach the queues
        while it_scrapes < unsafe { (*this).scrapes.len() } {
            // SAFETY: it_scrapes < len, checked above; only the element pointer is kept, no reference into the list is live across the callback
            let req: *mut tau_scrape_request = unsafe { (*this).scrapes.iter_mut().nth(it_scrapes).unwrap() };
//|             req.fail(did_connect, did_timeout, errmsg);
            // SAFETY: req points at a live element of the list; the callback it runs cannot re-enter the tracker (see the note on tau_tracker::on_connection_response); the dead-code unit removes this function
            unsafe { (*req).fail(did_connect, did_timeout, errmsg); }
            it_scrapes = it_scrapes.wrapping_add(1);
//|         }
        }
//|
//|         for (auto& req : announces)
//|         {
        // [deviation: announcer_udp.050]
        let mut it_announces: usize = 0;
        // SAFETY: this is the live tracker; the length is re-read at every step because the walk's own bookkeeping can change it; no completion callback can reach the queues
        while it_announces < unsafe { (*this).announces.len() } {
            // SAFETY: it_announces < len, checked above; only the element pointer is kept, no reference into the list is live across the callback
            let req: *mut tau_announce_request = unsafe { (*this).announces.iter_mut().nth(it_announces).unwrap() };
//|             req.fail(did_connect, did_timeout, errmsg);
            // SAFETY: req points at a live element of the list; the callback it runs cannot re-enter the tracker (see the note on tau_tracker::on_connection_response); the dead-code unit removes this function
            unsafe { (*req).fail(did_connect, did_timeout, errmsg); }
            it_announces = it_announces.wrapping_add(1);
//|         }
        }
//|
//|         scrapes.clear();
        // SAFETY: this is the live tracker; no reference into it is live
        unsafe { (*this).scrapes.clear(); }
//|         announces.clear();
        // SAFETY: this is the live tracker; no reference into it is live
        unsafe { (*this).announces.clear(); }
//|     }
    } }
//|
// [gap: Rust-only] BUG-25 (UB-announcer_udp-001): on a connect ERROR only the requests of the failed family are failed, plus the requests of no valid family (UNSPEC) when no other family is connected or connecting; the other family keeps its queued requests
impl tau_tracker {
    fn fail_family(&mut self, ip_protocol: tr_address_type, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
        let now = tr_time();
        let other_family_up = (0..NUM_TR_AF_INET_TYPES.0).map(tr_address_type).any(|other| other != ip_protocol && (self.is_connected(other, now) || self.connecting_at[other.0 as usize] != 0));
        let matches = |request_family: tr_address_type| request_family == ip_protocol || (!tr_address::is_valid(request_family) && !other_family_up);
        Self::fail_matching(&mut self.scrapes, &matches, did_connect, did_timeout, errmsg);
        Self::fail_matching(&mut self.announces, &matches, did_connect, did_timeout, errmsg);
    }

    // The one walk of a request queue that fails the requests `matches` selects (std::list's loop over `requests`): each hit is taken out
    // of the queue and then failed, so the callback runs on an owned request. No completion callback can reach this queue (the entry points are only the announcer's scrape/announce
    // via the raw `announcer_udp_`, its upkeep, and tr_udp.rs handle_message; onAnnounceDone/onScrapeDone and the torrent callback never call them),
    // so the queue only changes through this walk; `take_next` re-reads the length because the walk itself removes elements.
    fn fail_matching<T: tau_tracker__Request>(requests: &mut std::collections::VecDeque<T>, matches: &dyn Fn(tr_address_type) -> bool, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
        let mut it: usize = 0;
        while let Some(mut req) = take_next(requests, &mut it, |r| matches(r.request_ip_protocol())) {
            req.fail(did_connect, did_timeout, errmsg);
        }
    }
}
//|     // ---
//|
//|     void timeout_requests(time_t now)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.600]
    fn timeout_requests(&mut self, now: i64) {
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        for ipp in 0..NUM_TR_AF_INET_TYPES.0 {
//|             if (auto const conn_at = connecting_at[ipp]; conn_at != 0 && conn_at + ConnectionRequestTtl < now)
//|             {
            let conn_at = self.connecting_at[ipp as usize];
            if conn_at != 0 && conn_at + tau_tracker::ConnectionRequestTtl < now {
//|                 auto empty_buf = PayloadBuffer{};
                let mut empty_buf = PayloadBuffer::new();
//|                 on_connection_response(static_cast<tr_address_type>(ipp), TAU_ACTION_ERROR, empty_buf);
                self.on_connection_response(tr_address_type(ipp), TAU_ACTION_ERROR, &mut empty_buf);
//|             }
            }
//|         }
        }
//|
//|         timeout_requests(announces, now, "announce"sv);
        self.timeout_requests__2(|t| &mut t.announces, now, b"announce");
//|         timeout_requests(scrapes, now, "scrape"sv);
        self.timeout_requests__2(|t| &mut t.scrapes, now, b"scrape");
//|     }
    } }
//|
//|     template<typename T>
//|     void timeout_requests(std::list<T>& requests, time_t now, std::string_view name)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.050]
    // [deviation: announcer_udp.600]
    // `queue` picks the request queue (announces or scrapes) out of the tracker, so the walk is one generic function
    fn timeout_requests__2<T: tau_tracker__Request>(&mut self, queue: fn(&mut Self) -> &mut std::collections::VecDeque<T>, now: i64, name: &[u8]) {
//|         for (auto it = std::begin(requests); it != std::end(requests);)
//|         {
        let mut it: usize = 0;
//|             if (auto& req = *it; req.expires_at() <= now)
//|             {
        // each expired request is taken out of the queue and then failed (upstream fails it and then erases it)
        while let Some(mut req) = take_next(queue(self), &mut it, |r| r.expires_at() <= now) {
//|                 logtrace(log_name(), fmt::format("timeout {} req {}", name, fmt::ptr(&req)));
            // [deviation: announcer_udp.204]
            logtrace!(self.log_name(), bformat!("timeout {} req {:p}", shim::B(name), &req as *const T));
//|                 req.fail(false, true, "");
            req.fail(false, true, b"");
//|                 it = requests.erase(it);
//|             }
//|             else
//|             {
//|                 ++it;
//|             }
//|         }
        }
//|     }
    } }
//|
//|     // ---
//|
//|     void maybe_send_requests(time_t now)
impl tau_tracker {
    // [deviation: announcer_udp.600]
    fn maybe_send_requests(&mut self, now: i64) {
//|     {
//|         if (!has_addr())
//|         {
        if !self.has_addr() {
//|             return;
            return;
//|         }
        }
//|
//|         maybe_send_requests(announces, now);
        self.maybe_send_requests__2(|t| &mut t.announces, now);
//|         maybe_send_requests(scrapes, now);
        self.maybe_send_requests__2(|t| &mut t.scrapes, now);
//|     }
    } }
//|
//|     template<typename T>
//|     void maybe_send_requests(std::list<T>& reqs, time_t now)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.050]
    // [deviation: announcer_udp.600]
    fn maybe_send_requests__2<T: tau_tracker__Request>(&mut self, queue: fn(&mut Self) -> &mut std::collections::VecDeque<T>, now: i64) {
//|         for (auto it = std::begin(reqs); it != std::end(reqs);)
//|         {
        let mut it: usize = 0;
        while it < queue(self).len() {
//|             auto& req = *it;
//|
//|             if (req.sent_at != 0 || // it's already been sent; we're awaiting a response
//|                 !maybe_send_request(req.ip_protocol, std::data(req.payload), std::size(req.payload), now))
//|             {
            let (sent_at, ip_protocol, payload) = {
                let req = &queue(self)[it];
                (req.request_sent_at(), req.request_ip_protocol(), if req.request_sent_at() != 0 { Vec::new() } else { req.request_payload().as_slice().to_vec() })
            };
            if sent_at != 0 || !self.maybe_send_request(ip_protocol, &payload, now) {
//|                 ++it;
                it = it.wrapping_add(1);
//|                 continue;
                continue;
//|             }
            }
//|             logdbg(log_name(), fmt::format("sent req {}", fmt::ptr(&req)));
            // [deviation: announcer_udp.205]
            logdbg!(self.log_name(), bformat!("sent req {:p}", &queue(self)[it] as *const T));
//|             req.sent_at = now;
            queue(self)[it].set_request_sent_at(now);
//|
//|             if (req.has_callback())
//|             {
            if queue(self)[it].has_callback() {
//|                 ++it;
                it = it.wrapping_add(1);
//|                 continue;
                continue;
//|             }
            }
//|
//|             // no response needed, so we can remove it now
//|             it = reqs.erase(it);
            queue(self).remove(it);
//|         }
        }
//|     }
    } }
//|
//|     bool maybe_send_request(tr_address_type ip_protocol, std::byte const* payload, size_t payload_len, time_t now)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.050] the payload is a slice (upstream's pointer and length)
    fn maybe_send_request(&mut self, ip_protocol: tr_address_type, payload: &[u8], now: i64) -> bool {
//|         for (uint8_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        for ipp in 0..NUM_TR_AF_INET_TYPES.0 {
//|             auto const ipp_enum = static_cast<tr_address_type>(ipp);
            let ipp_enum = tr_address_type(ipp);
//|             if (addr_[ipp] && (ip_protocol == TR_AF_UNSPEC || ipp == ip_protocol) && is_connected(ipp_enum, now))
//|             {
            if self.addr_[ipp as usize].is_some() && (ip_protocol == TR_AF_UNSPEC || (ipp as i32) == (ip_protocol.0 as i32)) && self.is_connected(ipp_enum, now) {
//|                 auto const conn_id = connection_id[ipp];
                let conn_id = self.connection_id[ipp as usize];
//|                 logdbg(log_name(), fmt::format("sending request w/connection id {}", conn_id));
                // [deviation: announcer_udp.206]
                logdbg!(self.log_name(), bformat!("sending request w/connection id {}", conn_id));
//|
//|                 auto buf = PayloadBuffer{};
                let mut buf = PayloadBuffer::new();
//|                 buf.add_uint64(conn_id);
                buf.add_uint64(conn_id);
//|                 buf.add(payload, payload_len);
                buf.add_slice(payload);
//|
//|                 sendto(ipp_enum, std::data(buf), std::size(buf));
                self.sendto(ipp_enum, buf.as_slice());
//|                 return true;
                return true;
//|             }
            }
//|         }
        }
//|         return false;
        return false;
//|     }
    } }
//|
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] constexpr std::string_view log_name() const noexcept
//|     {
impl tau_tracker {
    pub fn log_name(&self) -> &[u8] {
//|         return authority;
        return &self.authority;
//|     }
    } }
//|
//|     std::string_view const authority;
// [no-equivalent: field; see struct tau_tracker below]
//|     std::string_view const host;
// [no-equivalent: field; see struct tau_tracker below]
//|     std::string_view const host_lookup;
// [no-equivalent: field; see struct tau_tracker below]
//|     tr_port const port;
// [no-equivalent: field; see struct tau_tracker below]
//|
//|     std::array<time_t, NUM_TR_AF_INET_TYPES> connecting_at = {};
// [no-equivalent: field; see struct tau_tracker below]
//|     std::array<time_t, NUM_TR_AF_INET_TYPES> connection_expiration_time = {};
// [no-equivalent: field; see struct tau_tracker below]
//|     std::array<tau_connection_t, NUM_TR_AF_INET_TYPES> connection_id = {};
// [no-equivalent: field; see struct tau_tracker below]
//|     std::array<tau_transaction_t, NUM_TR_AF_INET_TYPES> connection_transaction_id = {};
// [no-equivalent: field; see struct tau_tracker below]
//|
//|     std::list<tau_announce_request> announces;
// [no-equivalent: field; see struct tau_tracker below]
//|     std::list<tau_scrape_request> scrapes;
// [no-equivalent: field; see struct tau_tracker below]
//|
//| private:
// [no-equivalent: access specifier]
//|     Mediator& mediator_;
// [no-equivalent: field; see struct tau_tracker below]
//|
//|     std::array<std::optional<std::future<std::optional<tr_socket_address>>>, NUM_TR_AF_INET_TYPES> addr_pending_dns_;
// [no-equivalent: field; see struct tau_tracker below]
//|
//|     std::array<MaybeSockaddr, NUM_TR_AF_INET_TYPES> addr_ = {};
// [no-equivalent: field; see struct tau_tracker below]
//|     std::array<time_t, NUM_TR_AF_INET_TYPES> addr_expires_at_ = {};
// [no-equivalent: field; see struct tau_tracker below]
//|
//|     static constexpr auto DnsRetryIntervalSecs = time_t{ 3600 };
impl tau_tracker {
    const DnsRetryIntervalSecs: i64 = 3600;
}
//|     static constexpr auto ConnectionRequestTtl = time_t{ 30 };
impl tau_tracker {
    const ConnectionRequestTtl: i64 = 30;
}
//| };
// RW-21 [gap: Rust-only] takes the first request at or after `*it` that `pred` selects out of the queue, leaving `*it` at the element
// that followed it; the caller then runs the request's callback on the owned value, with no borrow of the queue live
fn take_next<T>(queue: &mut std::collections::VecDeque<T>, it: &mut usize, mut pred: impl FnMut(&T) -> bool) -> Option<T> {
    while *it < queue.len() {
        if pred(&queue[*it]) {
            return queue.remove(*it);
        }
        *it = it.wrapping_add(1);
    }
    None
}
#[repr(C)]
struct tau_tracker {
    pub authority: Vec<u8>,
    pub host: Vec<u8>,
    pub host_lookup: Vec<u8>,
    pub port: tr_port,
    pub connecting_at: [i64; NUM_TR_AF_INET_TYPES.0 as usize],
    pub connection_expiration_time: [i64; NUM_TR_AF_INET_TYPES.0 as usize],
    pub connection_id: [tau_connection_t; NUM_TR_AF_INET_TYPES.0 as usize],
    pub connection_transaction_id: [tau_transaction_t; NUM_TR_AF_INET_TYPES.0 as usize],
    pub announces: std::collections::VecDeque<tau_announce_request>,
    pub scrapes: std::collections::VecDeque<tau_scrape_request>,
    mediator_: *mut (dyn tr_announcer_udp__Mediator + 'static),
    resolver_: Option<tr_announcer_udp__Resolver>,
    addr_pending_dns_: [Option<shim::AsyncFuture<Option<tr_socket_address>>>; NUM_TR_AF_INET_TYPES.0 as usize],
    addr_: [tau_tracker__MaybeSockaddr; NUM_TR_AF_INET_TYPES.0 as usize],
    addr_expires_at_: [i64; NUM_TR_AF_INET_TYPES.0 as usize],
}

// glue: the request types that tau_tracker's list walks accept (R4.6 generic constraint)
trait tau_tracker__Request {
    fn expires_at(&self) -> i64;
    fn fail(&mut self, did_connect: bool, did_timeout: bool, errmsg: &[u8]);
    fn has_callback(&self) -> bool;
    fn request_ip_protocol(&self) -> tr_address_type;
    fn request_sent_at(&self) -> i64;
    fn set_request_sent_at(&mut self, now: i64);
    fn request_payload(&self) -> &PayloadBuffer;
}
impl tau_tracker__Request for tau_announce_request {
    fn expires_at(&self) -> i64 { tau_announce_request::expires_at(self) }
    fn fail(&mut self, did_connect: bool, did_timeout: bool, errmsg: &[u8]) { tau_announce_request::fail(self, did_connect, did_timeout, errmsg) }
    fn has_callback(&self) -> bool { tau_announce_request::has_callback(self) }
    fn request_ip_protocol(&self) -> tr_address_type { self.ip_protocol }
    fn request_sent_at(&self) -> i64 { self.sent_at }
    fn set_request_sent_at(&mut self, now: i64) { self.sent_at = now; }
    fn request_payload(&self) -> &PayloadBuffer { &self.payload }
}
impl tau_tracker__Request for tau_scrape_request {
    fn expires_at(&self) -> i64 { tau_scrape_request::expires_at(self) }
    fn fail(&mut self, did_connect: bool, did_timeout: bool, errmsg: &[u8]) { tau_scrape_request::fail(self, did_connect, did_timeout, errmsg) }
    fn has_callback(&self) -> bool { tau_scrape_request::has_callback(self) }
    fn request_ip_protocol(&self) -> tr_address_type { tau_scrape_request::ip_protocol }
    fn request_sent_at(&self) -> i64 { self.sent_at }
    fn set_request_sent_at(&mut self, now: i64) { self.sent_at = now; }
    fn request_payload(&self) -> &PayloadBuffer { &self.payload }
}
//|
//| // --- SESSION
//|
//| class tr_announcer_udp_impl final : public tr_announcer_udp
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_announcer_udp_impl(Mediator& mediator)
//|         : mediator_{ mediator }
//|     {
impl tr_announcer_udp_impl {
    /// # Safety
    /// `mediator` must stay valid for the announcer's whole life.
    // SAFETY: the contract is documented above
    pub unsafe fn new(mediator: *mut tau_tracker__Mediator, resolver: Option<tr_announcer_udp__Resolver>) -> Self {
        Self {
            trackers_: Vec::new(),
            mediator_: mediator,
            resolver_: resolver,
        }
//|     }
    }
}
//|
//|     void announce(tr_announce_request const& request, tr_announce_response_func on_response) override
//|     {
impl tr_announcer_udp_impl {
    // [deviation: announcer_udp.600]
    // RW-21: `&mut self` (see tau_tracker::on_connection_response for why no callback re-enters while it is borrowed)
    pub fn announce(&mut self, request: &tr_announce_request, on_response: tr_announce_response_func) {
//|         auto* const tracker = get_tracker_from_url(request.announce_url);
        let tracker = self.get_tracker_from_url(request.announce_url);
//|         if (tracker == nullptr)
        let Some(tracker) = tracker else {
//|         {
//|             return;
            return;
//|         }
        };
//|
//|         auto const data = std::make_shared<tau_announce_data>(std::move(on_response));
        let data = std::rc::Rc::new(tau_announce_data::new(on_response));
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        for ipp in 0..NUM_TR_AF_INET_TYPES.0 {
//|             tracker->announces.emplace_back(static_cast<tr_address_type>(ipp), mediator_.announce_ip(), request, data);
            let announce_ip = self.announce_ip();
            self.trackers_[tracker].announces.push_back(tau_announce_request::new(tr_address_type(ipp), announce_ip, request, data.clone()));
//|         }
        }
//|         tracker->upkeep(false);
        self.trackers_[tracker].upkeep(false);
//|     }
    } }
//|
//|     void scrape(tr_scrape_request const& request, tr_scrape_response_func on_response) override
//|     {
impl tr_announcer_udp_impl {
    // [deviation: announcer_udp.600]
    pub fn scrape(&mut self, request: &tr_scrape_request, on_response: tr_scrape_response_func) {
//|         auto* const tracker = get_tracker_from_url(request.scrape_url);
        let tracker = self.get_tracker_from_url(request.scrape_url);
//|         if (tracker == nullptr)
        let Some(tracker) = tracker else {
//|         {
//|             return;
            return;
//|         }
        };
//|
//|         tracker->scrapes.emplace_back(request, std::move(on_response));
        self.trackers_[tracker].scrapes.push_back(tau_scrape_request::new(request, on_response));
//|         tracker->upkeep(false);
        self.trackers_[tracker].upkeep(false);
//|     }
    } }
//|
//|     void upkeep() override
//|     {
impl tr_announcer_udp_impl {
    // [deviation: announcer_udp.600]
    pub fn upkeep(&mut self) {
//|         for (auto& tracker : trackers_)
//|         {
        // [deviation: announcer_udp.050]
        let mut it: usize = 0;
        // the length is re-read at every step, as std::list's end() is
        while it < self.trackers_.len() {
//|             tracker.upkeep();
            self.trackers_[it].upkeep(true);
            it = it.wrapping_add(1);
//|         }
        }
//|     }
    } }
//|
//|     // @brief process an incoming udp message if it's a tracker response.
//|     // @return true if msg was a tracker response; false otherwise
//|     bool handle_message(uint8_t const* msg, size_t msglen, struct sockaddr const* from, socklen_t /*fromlen*/) override
//|     {
impl tr_announcer_udp_impl {
    // [deviation: announcer_udp.600]
    pub fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) -> bool {
        let msglen = msg.len();
//|         if (msglen < sizeof(uint32_t) * 2)
        if msglen < std::mem::size_of::<u32>().wrapping_mul(2) {
//|         {
//|             return false;
            return false;
//|         }
        }
//|
//|         // extract the action_id and see if it makes sense
//|         auto buf = PayloadBuffer{};
        let mut buf = PayloadBuffer::new();
//|         buf.add(msg, msglen);
        buf.add_slice(msg);
//|         auto const action_id = static_cast<tau_action_t>(buf.to_uint32());
        let action_id = tau_action_t(buf.to_uint32() as u8);
//|
//|         if (!is_response_message(action_id, msglen))
        if !Self::is_response_message(action_id, msglen) {
//|         {
//|             return false;
            return false;
//|         }
        }
//|
//|         // extract the transaction_id and look for a match
//|         tau_transaction_t const transaction_id = buf.to_uint32();
        let transaction_id: tau_transaction_t = buf.to_uint32();
//|
//|         auto const socket_address = tr_socket_address::from_sockaddr(from);
        // [deviation: net.024]
        // [deviation: announcer_udp.602]
        // BUG-43b (DHT-UDP-B9): the sender's address counts only when fromlen covers the sockaddr its family needs
        let family_len = match from.ss_family as i32 { libc::AF_INET => std::mem::size_of::<libc::sockaddr_in>(), libc::AF_INET6 => std::mem::size_of::<libc::sockaddr_in6>(), _ => 0 };
        let socket_address = if (fromlen as usize) >= family_len { crate::sys_net::address_of_storage(from) } else { None };
//|         auto const ip_protocol = socket_address ? socket_address->address().type : NUM_TR_AF_INET_TYPES;
        let ip_protocol: tr_address_type = socket_address.as_ref().map_or(NUM_TR_AF_INET_TYPES, |sa| sa.address().r#type);
//|         for (auto& tracker : trackers_)
        // [deviation: announcer_udp.050]
        let mut it_trackers: usize = 0;
        // the length is re-read at every step, as std::list's end() is
        while it_trackers < self.trackers_.len() {
            let tracker = &mut self.trackers_[it_trackers];
//|         {
//|             // is it a connection response?
//|             if (tr_address::is_valid(ip_protocol) && tracker.connecting_at[ip_protocol] != 0 &&
//|                 transaction_id == tracker.connection_transaction_id[ip_protocol])
//|             {
            if tr_address::is_valid(ip_protocol) && tracker.connecting_at[ip_protocol.0 as usize] != 0 && transaction_id == tracker.connection_transaction_id[ip_protocol.0 as usize] {
//|                 logtrace(tracker.log_name(), fmt::format("{} is my connection request!", transaction_id));
                // [deviation: announcer_udp.207]
                logtrace!(tracker.log_name(), bformat!("{} is my connection request!", transaction_id));
//|                 tracker.on_connection_response(ip_protocol, action_id, buf);
                tracker.on_connection_response(ip_protocol, action_id, &mut buf);
//|                 return true;
                return true;
//|             }
            }
//|
//|             // is it a response to one of this tracker's announces?
//|             if (auto& reqs = tracker.announces; !std::empty(reqs))
//|             {
//|                 if (auto it = std::find_if(
//|                         std::begin(reqs),
//|                         std::end(reqs),
//|                         [&transaction_id](auto const& req) { return req.transaction_id == transaction_id; });
//|                     it != std::end(reqs))
            if let Some(pos) = tracker.announces.iter().position(|req| req.transaction_id == transaction_id) {
//|                 {
//|                     logtrace(tracker.log_name(), fmt::format("{} is an announce request!", transaction_id));
                // [deviation: announcer_udp.208]
                logtrace!(tracker.log_name(), bformat!("{} is an announce request!", transaction_id));
//|                     it->on_response(ip_protocol, action_id, buf);
//|                     reqs.erase(it);
                // [deviation: announcer_udp.100]
                // the request is taken out of the queue and then answered (upstream answers it and then erases it)
                let mut req = tracker.announces.remove(pos).unwrap();
                req.on_response(ip_protocol, action_id, &mut buf);
//|                     return true;
                return true;
//|                 }
            }
//|             }
//|
//|             // is it a response to one of this tracker's scrapes?
//|             if (auto& reqs = tracker.scrapes; !std::empty(reqs))
//|             {
//|                 if (auto it = std::find_if(
//|                         std::begin(reqs),
//|                         std::end(reqs),
//|                         [&transaction_id](auto const& req) { return req.transaction_id == transaction_id; });
//|                     it != std::end(reqs))
            if let Some(pos) = tracker.scrapes.iter().position(|req| req.transaction_id == transaction_id) {
//|                 {
//|                     logtrace(tracker.log_name(), fmt::format("{} is a scrape request!", transaction_id));
                // [deviation: announcer_udp.209]
                logtrace!(tracker.log_name(), bformat!("{} is a scrape request!", transaction_id));
//|                     it->on_response(action_id, buf);
//|                     reqs.erase(it);
                // [deviation: announcer_udp.100]
                let mut req = tracker.scrapes.remove(pos).unwrap();
                req.on_response(action_id, &mut buf);
//|                     return true;
                return true;
//|                 }
            }
//|             }
            it_trackers = it_trackers.wrapping_add(1);
//|         }
        }
//|
//|         // no match...
//|         return false;
        return false;
//|     }
    } }
//|
//|     [[nodiscard]] bool is_idle() const noexcept override
//|     {
impl tr_announcer_udp_impl {
    pub fn is_idle(&self) -> bool {
//|         return std::all_of(std::begin(trackers_), std::end(trackers_), [](auto const& tracker) { return tracker.is_idle(); });
        return self.trackers_.iter().all(|tracker| tracker.is_idle());
//|     }
    } }
//|
//| private:
// [no-equivalent: access specifier]
impl tr_announcer_udp_impl {
    fn announce_ip(&self) -> Option<tr_address> {
        // SAFETY: the mediator outlives the announcer (upstream holds it by reference)
        unsafe { (*self.mediator_).announce_ip() }
    }
}
//|     // Finds the tau_tracker struct that corresponds to this url.
//|     // If it doesn't exist yet, create one.
//|     tau_tracker* get_tracker_from_url(tr_interned_string const announce_url)
//|     {
impl tr_announcer_udp_impl {
    // RW-21: returns the index of the tracker in trackers_ (upstream's pointer into the std::list)
    fn get_tracker_from_url(&mut self, announce_url: tr_interned_string) -> Option<usize> {
//|         // build a lookup key for this tracker
//|         auto const parsed = tr_urlParseTracker(announce_url);
        let parsed = tr_urlParseTracker(announce_url.sv());
//|         TR_ASSERT(parsed);
        TR_ASSERT!(parsed.is_some());
//|         if (!parsed)
//|         {
        if parsed.is_none() {
//|             return nullptr;
            return None;
//|         }
        }
        let parsed = parsed.unwrap();
//|
//|         // see if we already have it
//|         auto const authority = parsed->authority;
        let authority = crate::announce_list::url_view(parsed.authority);
//|         for (auto& tracker : trackers_)
//|         {
//|             if (tracker.authority == authority)
//|             {
//|                 return &tracker;
//|             }
//|         }
        if let Some(pos) = self.trackers_.iter().position(|tracker| tracker.authority == authority) {
            return Some(pos);
        }
//|
//|         // we don't have it -- build a new one
//|         auto& tracker = trackers_.emplace_back(
//|             mediator_,
//|             authority,
//|             parsed->host,
//|             parsed->host_wo_brackets,
//|             tr_port::from_host(parsed->port));
        // SAFETY: self.mediator_ outlives the tracker (the announcer owns the tracker list and the caller of create() keeps the mediator alive); the tracker copies the three views of the parsed announce URL
        self.trackers_.push(unsafe {
            tau_tracker::new(
                self.mediator_,
                self.resolver_.clone(),
                authority,
                crate::announce_list::url_view(parsed.host),
                crate::announce_list::url_view(parsed.host_wo_brackets),
                tr_port::from_host(parsed.port),
            )
        });
        let tracker = self.trackers_.last().unwrap();
//|         logtrace(tracker.log_name(), "New tau_tracker created");
        logtrace!(tracker.log_name(), b"New tau_tracker created".to_vec());
//|         return &tracker;
        return Some(self.trackers_.len() - 1);
//|     }
    }
//|
//|     [[nodiscard]] static constexpr bool is_response_message(tau_action_t action, size_t msglen) noexcept
//|     {
    fn is_response_message(action: tau_action_t, msglen: usize) -> bool {
//|         if (action == TAU_ACTION_CONNECT)
        if action == TAU_ACTION_CONNECT {
//|         {
//|             return msglen == 16;
            return msglen == 16;
//|         }
        }
//|
//|         if (action == TAU_ACTION_ANNOUNCE)
        if action == TAU_ACTION_ANNOUNCE {
//|         {
//|             return msglen >= 20;
            return msglen >= 20;
//|         }
        }
//|
//|         if (action == TAU_ACTION_SCRAPE)
        if action == TAU_ACTION_SCRAPE {
//|         {
//|             return msglen >= 20;
            return msglen >= 20;
//|         }
        }
//|
//|         if (action == TAU_ACTION_ERROR)
        if action == TAU_ACTION_ERROR {
//|         {
//|             return msglen >= 8;
            return msglen >= 8;
//|         }
        }
//|
//|         return false;
        return false;
//|     }
    }
}
//|
//|     std::list<tau_tracker> trackers_;
// [no-equivalent: field; see struct tr_announcer_udp_impl below]
//|
//|     Mediator& mediator_;
// [no-equivalent: field; see struct tr_announcer_udp_impl below]
//| };
#[repr(C)]
struct tr_announcer_udp_impl {
    trackers_: Vec<tau_tracker>,
    mediator_: *mut (dyn tr_announcer_udp__Mediator + 'static),
    resolver_: Option<tr_announcer_udp__Resolver>,
}
impl tr_announcer_udp for tr_announcer_udp_impl {
    fn announce(&mut self, request: &tr_announce_request, on_response: tr_announce_response_func) {
        tr_announcer_udp_impl::announce(self, request, on_response)
    }
    fn scrape(&mut self, request: &tr_scrape_request, on_response: tr_scrape_response_func) {
        tr_announcer_udp_impl::scrape(self, request, on_response)
    }
    fn upkeep(&mut self) {
        tr_announcer_udp_impl::upkeep(self)
    }
    fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) -> bool {
        tr_announcer_udp_impl::handle_message(self, msg, from, fromlen)
    }
    fn is_idle(&self) -> bool {
        tr_announcer_udp_impl::is_idle(self)
    }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::unique_ptr<tr_announcer_udp> tr_announcer_udp::create(Mediator& mediator)
//| {
impl dyn tr_announcer_udp {
    /// # Safety
    /// `mediator` must outlive the returned announcer (it keeps a raw pointer to it, as upstream's `Mediator&`) and must not be used through another `&mut` during a call into the announcer.
    // SAFETY: the contract is documented above
    pub unsafe fn create(mediator: &mut dyn tr_announcer_udp__Mediator) -> Option<Box<dyn tr_announcer_udp>> {
//|     return std::make_unique<tr_announcer_udp_impl>(mediator);
        // [deviation: announcer_udp.501]
        let resolver = mediator.dns_resolver();
        // SAFETY: the impl keeps only a raw pointer to the mediator, which the caller keeps alive for the announcer's life as upstream's Mediator&; only the object lifetime bound is erased
        let mediator: *mut (dyn tr_announcer_udp__Mediator + 'static) = unsafe { std::mem::transmute(mediator as *mut dyn tr_announcer_udp__Mediator) };
        // SAFETY: the contract of create() is the contract of the impl's constructor
        return Some(Box::new(unsafe { tr_announcer_udp_impl::new(mediator, resolver) }) as Box<dyn tr_announcer_udp>);
//| }
    }
}
//|
//| std::optional<tr_socket_address> tr_announcer_udp::Mediator::dns_lookup(
//|     tr_address_type const ip_protocol,
//|     std::string_view const name,
//|     uint16_t const service,
//|     std::string_view const log_name) const
//| {
// [deviation: announcer_udp.211]
/// The warning text of a failed lookup, as the C++ formats it (pinned by tests/announcer_udp_test.rs).
pub(crate) fn dns_failure_message(name: &[u8], service: u16, ip_protocol: tr_address_type, error: &[u8], error_code: i32) -> Vec<u8> {
    shim::fmt_runtime(__!(b"Couldn't look up '{address}:{port}' in {ip_protocol}: {error} ({error_code})"), &[("address", &shim::B(name)), ("port", &service), ("ip_protocol", &shim::B(tr_ip_protocol_to_sv(ip_protocol))), ("error", &shim::B(error)), ("error_code", &error_code)])
}

pub fn tr_announcer_udp__Mediator__dns_lookup(ip_protocol: tr_address_type, name: &[u8], service: u16, log_name: &[u8]) -> Option<tr_socket_address> {
//|     auto hints = addrinfo{};
    // RW-21: every field is named, so the C struct value addrinfo{} needs no zeroed memory
    let hints = libc::addrinfo {
        ai_flags: 0,
//|     hints.ai_family = tr_ip_protocol_to_af(ip_protocol);
        ai_family: tr_ip_protocol_to_af(ip_protocol),
//|     hints.ai_socktype = SOCK_DGRAM;
        ai_socktype: libc::SOCK_DGRAM,
//|     hints.ai_protocol = IPPROTO_UDP;
        ai_protocol: libc::IPPROTO_UDP,
        ai_addrlen: 0,
        ai_addr: std::ptr::null_mut(),
        ai_canonname: std::ptr::null_mut(),
        ai_next: std::ptr::null_mut(),
    };
//|
//|     addrinfo* info = nullptr;
    let mut info: *mut libc::addrinfo = std::ptr::null_mut();
//|     auto const szname = tr_urlbuf{ name };
    let szname = tr_urlbuf::new__2((name,));
//|     auto szservice = std::array<char, 16>{};
    let mut szservice = [0u8; 16];
//|     *fmt::format_to(std::data(szservice), "{:d}", service) = '\0';
    // the digits go into the zeroed array, so the terminating NUL is already in place
    // [deviation: announcer_udp.210]
    let service_digits = bformat!("{}", service);
    szservice[..service_digits.len()].copy_from_slice(&service_digits);
//|     if (int const rc = getaddrinfo(szname.c_str(), std::data(szservice), &hints, &info); rc != 0)
    // SAFETY: szname and szservice are NUL-terminated and live for the call; hints and info are live locals
    let rc = unsafe { libc::getaddrinfo(szname.c_str() as *const std::ffi::c_char, szservice.as_ptr() as *const std::ffi::c_char, &hints, &mut info) };
    if rc != 0 {
//|     {
//|         logwarn(
//|             log_name,
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't look up '{address}:{port}' in {ip_protocol}: {error} ({error_code})")),
//|                 fmt::arg("address", name),
//|                 fmt::arg("port", service),
//|                 fmt::arg("ip_protocol", tr_ip_protocol_to_sv(ip_protocol)),
//|                 fmt::arg("error", gai_strerror(rc)),
//|                 fmt::arg("error_code", static_cast<int>(rc))));
        // SAFETY: gai_strerror returns a NUL-terminated static string
        let gai_error = unsafe { shim::cstr_to_sv(libc::gai_strerror(rc)) };
        logwarn!(log_name, dns_failure_message(name, service, ip_protocol, gai_error, rc));
//|         return {};
        return None;
//|     }
    }
//|     auto const info_uniq = std::unique_ptr<addrinfo, decltype(&freeaddrinfo)>{ info, freeaddrinfo };
    // guard for std::unique_ptr<addrinfo, decltype(&freeaddrinfo)> (R4.7): freeaddrinfo runs when the guard drops
    struct AddrinfoUniq(*mut libc::addrinfo);
    impl Drop for AddrinfoUniq {
        fn drop(&mut self) {
            // SAFETY: info came from a successful getaddrinfo and is freed exactly once, by this guard
            unsafe { libc::freeaddrinfo(self.0) };
        }
    }
    let _info_uniq = AddrinfoUniq(info);
//|
//|     // N.B. getaddrinfo() will return IPv4-mapped addresses by default on macOS
//|     auto socket_address = tr_socket_address::from_sockaddr(info->ai_addr);
    // [deviation: net.024]
    // SAFETY: getaddrinfo succeeded, so info is a live addrinfo until _info_uniq drops
    let socket_address = unsafe { tr_socket_address::from_sockaddr((*info).ai_addr) };
//|     if (!socket_address || socket_address->address().is_ipv6_ipv4_mapped())
    if socket_address.as_ref().map_or(true, |sa| sa.address().is_ipv6_ipv4_mapped()) {
//|     {
//|         logdbg(
//|             log_name,
//|             fmt::format(
//|                 "Couldn't look up '{address}:{port}' in {ip_protocol}: got invalid address",
//|                 fmt::arg("address", name),
//|                 fmt::arg("port", service),
//|                 fmt::arg("ip_protocol", tr_ip_protocol_to_sv(ip_protocol))));
        // [deviation: announcer_udp.212]
        logdbg!(log_name, bformat!("Couldn't look up '{}:{}' in {}: got invalid address", shim::B(name), service, shim::B(tr_ip_protocol_to_sv(ip_protocol))));
//|         return {};
        return None;
//|     }
    }
//|
//|     logdbg(log_name, fmt::format("{} DNS lookup succeeded", tr_ip_protocol_to_sv(ip_protocol)));
    // [deviation: announcer_udp.213]
    logdbg!(log_name, bformat!("{} DNS lookup succeeded", shim::B(tr_ip_protocol_to_sv(ip_protocol))));
//|     return socket_address;
    return socket_address;
//| }
}

#[cfg(test)]
mod bug24_tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// A mediator whose `dns_lookup` must never run: only the resolver it hands out may.
    struct ResolverMediator {
        sent_: Rc<RefCell<Vec<Vec<u8>>>>,
    }
    impl tr_announcer_udp__Mediator for ResolverMediator {
        fn sendto(&mut self, buf: &[u8], _addr: &libc::sockaddr_storage) {
            self.sent_.borrow_mut().push(buf.to_vec());
        }
        fn announce_ip(&self) -> Option<tr_address> {
            None
        }
        fn dns_lookup(&self, _ip_protocol: tr_address_type, _name: &[u8], _service: u16, _log_name: &[u8]) -> Option<tr_socket_address> {
            panic!("BUG-24: the lookup thread reached the mediator instead of the resolver");
        }
        fn dns_resolver(&self) -> Option<tr_announcer_udp__Resolver> {
            Some(std::sync::Arc::new(|ip_protocol, name: &[u8], service, _log_name: &[u8]| {
                assert_eq!(b"localhost".as_slice(), name);
                if ip_protocol == TR_AF_INET {
                    Some(tr_socket_address::new__2(&tr_address::from_string(b"127.0.0.1").unwrap(), tr_port::from_host(service)))
                } else {
                    None
                }
            }))
        }
    }

    // BUG-24 (ANNOUNCER-B10, MIRI-M-02): the DNS lookup runs on the resolver the mediator supplies, with owned inputs, and the connect request still reaches `sendto`.
    // (the announcer reaches the mediator only through the raw pointer from `create`, and `tau_tracker::new` takes that raw pointer)
    #[test]
    fn bug24_dns_lookup_runs_on_the_resolver_not_the_mediator() {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = ResolverMediator { sent_: sent.clone() };
        // SAFETY: mediator outlives announcer in this test
        let mut announcer = unsafe { <dyn tr_announcer_udp>::create(&mut mediator) }.unwrap();
        let mut request = tr_announce_request::new();
        request.announce_url = tr_interned_string::new__3(b"udp://localhost:6969/announce");
        request.info_hash = tr_rand_obj::<tr_sha1_digest_t>();
        announcer.announce(&request, Some(Box::new(|_response| {})));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while sent.borrow().is_empty() && std::time::Instant::now() < deadline {
            announcer.upkeep();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let sent = sent.borrow();
        assert_eq!(1, sent.len(), "the connect request must be sent once the resolver answered");
        assert_eq!(16, sent[0].len());
    }
}

#[cfg(test)]
mod bug43b_tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct RecordingMediator {
        sent_: Rc<RefCell<Vec<Vec<u8>>>>,
        to_: Rc<RefCell<Vec<(i32, u16)>>>,
    }
    impl tr_announcer_udp__Mediator for RecordingMediator {
        fn sendto(&mut self, buf: &[u8], addr: &libc::sockaddr_storage) {
            self.sent_.borrow_mut().push(buf.to_vec());
            let sa = crate::sys_net::address_of_storage(addr).unwrap();
            self.to_.borrow_mut().push((addr.ss_family as i32, sa.port().host()));
        }
        fn announce_ip(&self) -> Option<tr_address> {
            None
        }
    }

    // BUG-43b (DHT-UDP-B4): `tau_tracker::sendto` takes the datagram as a slice, so the mediator is never handed a length that the buffer does not have.
    #[test]
    fn bug43b_tracker_sendto_takes_a_slice() {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let to = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = RecordingMediator { sent_: sent.clone(), to_: to.clone() };
        // SAFETY: mediator and the literals outlive tracker in this test
        let mut tracker = unsafe { tau_tracker::new(&mut mediator as *mut RecordingMediator as *mut tau_tracker__Mediator, None, b"auth", b"host", b"host", tr_port::from_host(6969)) };
        let addr = tr_socket_address::new__2(&tr_address::from_string(b"127.0.0.1").unwrap(), tr_port::from_host(6969));
        tracker.addr_[TR_AF_INET.0 as usize] = Some(addr.to_sockaddr__2());
        tracker.sendto(TR_AF_INET, &[1, 2, 3, 4]);
        tracker.sendto(TR_AF_INET, &[]);
        assert_eq!(vec![vec![1u8, 2, 3, 4], vec![]], *sent.borrow());
        // the destination reaches the mediator as the whole sockaddr_storage the tracker holds
        assert_eq!(vec![(libc::AF_INET, 6969u16); 2], *to.borrow());
    }
}

#[cfg(test)]
mod bug25_tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Pins the global cached clock (`tr_time()`) to the real time for a test that holds `global_state_lock`. On drop it sets
    /// the clock to the real time again, never to an older value: tests that do not take the lock may read the clock
    /// concurrently and must never see it move backward (it is 0 until something updates it).
    pub(super) struct ClockPin;
    impl ClockPin {
        pub(super) fn new() -> Self {
            tr_timeUpdate(shim::time_now());
            Self
        }
    }
    impl Drop for ClockPin {
        fn drop(&mut self) {
            tr_timeUpdate(shim::time_now());
        }
    }

    struct NullMediator;
    impl tr_announcer_udp__Mediator for NullMediator {
        fn sendto(&mut self, _buf: &[u8], _addr: &libc::sockaddr_storage) {}
        fn announce_ip(&self) -> Option<tr_address> {
            None
        }
    }

    /// A tracker with one queued announce request per family in `families`; `calls` counts the failure callbacks.
    fn tracker_with_requests(mediator: &mut NullMediator, families: &[tr_address_type], calls: &Rc<RefCell<Vec<bool>>>) -> tau_tracker {
        // SAFETY: mediator and the literals outlive tracker in this test
        let mut tracker = unsafe { tau_tracker::new(mediator as *mut NullMediator as *mut tau_tracker__Mediator, None, b"auth", b"host", b"host", tr_port::from_host(6969)) };
        let request = tr_announce_request::new();
        for &family in families {
            let calls = calls.clone();
            let data = std::rc::Rc::new(tau_announce_data::new(Some(Box::new(move |response: &tr_announce_response| {
                calls.borrow_mut().push(response.did_connect);
            }))));
            tracker.announces.push_back(tau_announce_request::new(family, None, &request, data));
        }
        tracker
    }

    fn connect_error(tracker: &mut tau_tracker, ip_protocol: tr_address_type) {
        let mut empty = PayloadBuffer::new();
        tracker.on_connection_response(ip_protocol, TAU_ACTION_ERROR, &mut empty);
    }

    // BUG-25 (UB-announcer_udp-001): a connect ERROR on one family fails only the requests of that family; the other family keeps its queued request.
    #[test]
    fn bug25_connect_error_fails_only_the_requests_of_that_family() {
        // reads and compares `tr_time()`: the fixture tests (AnnouncerUdpTest::SetUp) move that global clock, so serialise with them
        let _lock = crate::shim::gtest::global_state_lock();
        let _clock = ClockPin::new();
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = NullMediator;
        let mut tracker = tracker_with_requests(&mut mediator, &[TR_AF_INET, TR_AF_INET6], &calls);
        tracker.connection_id[TR_AF_INET.0 as usize] = 0x1234;
        tracker.connection_expiration_time[TR_AF_INET.0 as usize] = tr_time() + 60; // connected (a nonzero id that has not expired)
        tracker.connecting_at[TR_AF_INET6.0 as usize] = tr_time(); // connecting now (the clock is pinned above, so nonzero and not timed out)
        connect_error(&mut tracker, TR_AF_INET6);
        assert_eq!(1, calls.borrow().len(), "only the IPv6 request is failed");
        assert_eq!(1, tracker.announces.len(), "the IPv4 request stays queued");
        assert_eq!(TR_AF_INET, tracker.announces.front().unwrap().ip_protocol);
        // the surviving family can still fail on its own error
        connect_error(&mut tracker, TR_AF_INET);
        assert_eq!(2, calls.borrow().len());
        assert!(tracker.announces.is_empty());
    }

    // BUG-25: an UNSPEC request goes with the failed family only when no other family is connected or connecting.
    #[test]
    fn bug25_unspec_request_fails_only_when_no_other_family_is_up() {
        // reads and compares `tr_time()`: the fixture tests (AnnouncerUdpTest::SetUp) move that global clock, so serialise with them
        let _lock = crate::shim::gtest::global_state_lock();
        let _clock = ClockPin::new();
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = NullMediator;
        // IPv4 is connected: the UNSPEC request survives an IPv6 error
        let mut tracker = tracker_with_requests(&mut mediator, &[TR_AF_UNSPEC], &calls);
        tracker.connection_id[TR_AF_INET.0 as usize] = 0x1234;
        tracker.connection_expiration_time[TR_AF_INET.0 as usize] = tr_time() + 60; // connected (a nonzero id that has not expired)
        connect_error(&mut tracker, TR_AF_INET6);
        assert_eq!(0, calls.borrow().len());
        assert_eq!(1, tracker.announces.len());
        // IPv4 is only connecting: the UNSPEC request still survives
        let mut tracker = tracker_with_requests(&mut mediator, &[TR_AF_UNSPEC], &calls);
        tracker.connecting_at[TR_AF_INET.0 as usize] = tr_time(); // connecting now: the clock is pinned above (nonzero, so not "not connecting"), and the upkeep in connect_error does not time it out
        connect_error(&mut tracker, TR_AF_INET6);
        assert_eq!(0, calls.borrow().len());
        assert_eq!(1, tracker.announces.len());
        // no other family is up: the UNSPEC request fails with the error
        let mut tracker = tracker_with_requests(&mut mediator, &[TR_AF_UNSPEC], &calls);
        connect_error(&mut tracker, TR_AF_INET6);
        assert_eq!(1, calls.borrow().len());
        assert!(tracker.announces.is_empty());
    }
}

// RW-21 golden tests: pin the tracker's wire bytes, completion order, timeouts and the per-request failure texts before the
// raw receivers go away. They reach the tracker through the three `call_*` wrappers only.
#[cfg(test)]
mod rw21_golden_tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct RecMediator {
        sent_: Rc<RefCell<Vec<Vec<u8>>>>,
    }
    impl tr_announcer_udp__Mediator for RecMediator {
        fn sendto(&mut self, buf: &[u8], _addr: &libc::sockaddr_storage) {
            self.sent_.borrow_mut().push(buf.to_vec());
        }
        fn announce_ip(&self) -> Option<tr_address> {
            None
        }
    }

    fn call_upkeep(tracker: &mut tau_tracker, timeout_reqs: bool) {
        tracker.upkeep(timeout_reqs)
    }
    fn call_timeout(tracker: &mut tau_tracker, now: i64) {
        tracker.timeout_requests(now)
    }
    fn call_connection_response(tracker: &mut tau_tracker, ip_protocol: tr_address_type, action: tau_action_t, buf: &mut InBuf) {
        tracker.on_connection_response(ip_protocol, action, buf)
    }

    /// A tracker with a resolved, never expiring IPv4 address (so `upkeep` starts no lookup and keeps the address).
    fn new_tracker(mediator: &mut RecMediator) -> tau_tracker {
        let resolver: tr_announcer_udp__Resolver = std::sync::Arc::new(|_ip_protocol, _name: &[u8], _service, _log_name: &[u8]| None);
        // SAFETY: mediator and the literals outlive tracker in these tests
        let mut tracker = unsafe { tau_tracker::new(mediator as *mut RecMediator as *mut tau_tracker__Mediator, Some(resolver), b"auth", b"host", b"host", tr_port::from_host(6969)) };
        let addr = tr_socket_address::new__2(&tr_address::from_string(b"127.0.0.1").unwrap(), tr_port::from_host(6969));
        tracker.addr_[TR_AF_INET.0 as usize] = Some(addr.to_sockaddr__2());
        tracker.addr_expires_at_ = [i64::MAX; NUM_TR_AF_INET_TYPES.0 as usize];
        tracker
    }

    type Seen = Rc<RefCell<Vec<(usize, bool, bool, Vec<u8>)>>>;

    fn push_announce(tracker: &mut tau_tracker, family: tr_address_type, index: usize, seen: &Seen) -> u32 {
        let seen = seen.clone();
        let data = Rc::new(tau_announce_data::new(Some(Box::new(move |response: &tr_announce_response| {
            seen.borrow_mut().push((index, response.did_connect, response.did_timeout, response.errmsg.clone()));
        }))));
        let request = tau_announce_request::new(family, None, &tr_announce_request::new(), data);
        let transaction_id = request.transaction_id;
        tracker.announces.push_back(request);
        transaction_id
    }

    fn connect_response(tracker: &mut tau_tracker, conn_id: u64) {
        let mut buf = PayloadBuffer::new();
        buf.add_uint64(conn_id);
        call_connection_response(tracker, TR_AF_INET, TAU_ACTION_CONNECT, &mut buf);
    }

    // The connect request, then (after the connect response) the announce and the scrape request, byte for byte; each request is sent once.
    #[test]
    fn rw21_golden_wire_bytes_of_connect_announce_and_scrape_requests() {
        let _lock = crate::shim::gtest::global_state_lock();
        let _clock = super::bug25_tests::ClockPin::new();
        let sent = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = RecMediator { sent_: sent.clone() };
        let mut tracker = new_tracker(&mut mediator);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let announce_transaction = push_announce(&mut tracker, TR_AF_INET, 0, &seen);
        let mut scrape_in = tr_scrape_request::new();
        scrape_in.info_hash_count = 1;
        let scrape = tau_scrape_request::new(&scrape_in, Some(Box::new(|_response: &tr_scrape_response| {})));
        let scrape_transaction = scrape.transaction_id;
        tracker.scrapes.push_back(scrape);

        call_upkeep(&mut tracker, false);
        {
            let sent = sent.borrow();
            assert_eq!(1, sent.len(), "only the connect request goes out before a connection id exists");
            let connect = &sent[0];
            assert_eq!(16, connect.len());
            assert_eq!(0x0417_2710_1980u64.to_be_bytes().as_slice(), &connect[..8]);
            assert_eq!(0u32.to_be_bytes().as_slice(), &connect[8..12]);
            assert_eq!(tracker.connection_transaction_id[TR_AF_INET.0 as usize].to_be_bytes().as_slice(), &connect[12..16]);
        }
        // a second upkeep does not repeat the connect request while it is outstanding
        call_upkeep(&mut tracker, false);
        assert_eq!(1, sent.borrow().len());

        connect_response(&mut tracker, 0x1122_3344_5566_7788);
        assert_eq!(0, tracker.connecting_at[TR_AF_INET.0 as usize]);
        assert_eq!(0, tracker.connection_transaction_id[TR_AF_INET.0 as usize]);
        assert_eq!(0x1122_3344_5566_7788, tracker.connection_id[TR_AF_INET.0 as usize]);
        {
            let sent = sent.borrow();
            assert_eq!(3, sent.len(), "the connect response releases the announce and then the scrape request");
            let announce = &sent[1];
            assert_eq!(8 + 90, announce.len());
            assert_eq!(0x1122_3344_5566_7788u64.to_be_bytes().as_slice(), &announce[..8]);
            assert_eq!(1u32.to_be_bytes().as_slice(), &announce[8..12]);
            assert_eq!(announce_transaction.to_be_bytes().as_slice(), &announce[12..16]);
            let scrape = &sent[2];
            assert_eq!(8 + 8 + 20, scrape.len());
            assert_eq!(0x1122_3344_5566_7788u64.to_be_bytes().as_slice(), &scrape[..8]);
            assert_eq!(2u32.to_be_bytes().as_slice(), &scrape[8..12]);
            assert_eq!(scrape_transaction.to_be_bytes().as_slice(), &scrape[12..16]);
        }
        // both are awaiting an answer: nothing is sent twice
        call_upkeep(&mut tracker, false);
        assert_eq!(3, sent.borrow().len());
        assert_eq!(1, tracker.announces.len());
        assert_eq!(1, tracker.scrapes.len());
        assert!(seen.borrow().is_empty());
    }

    // Requests past their deadline fail with did_connect false / did_timeout true / empty text, in queue order, and leave the queue;
    // a request that has not expired stays.
    #[test]
    fn rw21_golden_expired_requests_fail_in_order_and_leave_the_queue() {
        let _lock = crate::shim::gtest::global_state_lock();
        let _clock = super::bug25_tests::ClockPin::new();
        let sent = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = RecMediator { sent_: sent.clone() };
        let mut tracker = new_tracker(&mut mediator);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for index in 0..3 {
            push_announce(&mut tracker, TR_AF_INET, index, &seen);
        }
        // the middle request is the only one that has not expired
        let now = tr_time();
        tracker.announces[0].created_at_ = now - 1000;
        tracker.announces[2].created_at_ = now - 1000;
        let mut scrape_in = tr_scrape_request::new();
        scrape_in.info_hash_count = 1;
        let scrape_seen = Rc::new(RefCell::new(Vec::new()));
        let scrape_seen_cb = scrape_seen.clone();
        let mut scrape = tau_scrape_request::new(&scrape_in, Some(Box::new(move |response: &tr_scrape_response| {
            scrape_seen_cb.borrow_mut().push((response.did_connect, response.did_timeout, response.errmsg.clone()));
        })));
        scrape.created_at_ = now - 1000;
        tracker.scrapes.push_back(scrape);

        call_timeout(&mut tracker, now);

        assert_eq!(vec![(0, false, true, Vec::new()), (2, false, true, Vec::new())], *seen.borrow());
        assert_eq!(1, tracker.announces.len());
        assert!(tracker.scrapes.is_empty());
        assert_eq!(vec![(false, true, Vec::new())], *scrape_seen.borrow());
        // the survivor is still the middle request
        let mut survivors = tracker.announces.iter();
        assert!(survivors.next().unwrap().created_at_ >= now - 1);
        // nothing was sent by a timeout pass (no connect is pending, the address is up but the family is not connected)
        assert!(sent.borrow().iter().all(|p| p.len() == 16));
    }

    // A connect request outstanding for longer than its TTL fails the requests of that family with the connect-failure text, the
    // other family's request stays queued.
    #[test]
    fn rw21_golden_connect_timeout_fails_that_family_with_the_connection_failed_text() {
        let _lock = crate::shim::gtest::global_state_lock();
        let _clock = super::bug25_tests::ClockPin::new();
        let sent = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = RecMediator { sent_: sent.clone() };
        let mut tracker = new_tracker(&mut mediator);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        push_announce(&mut tracker, TR_AF_INET, 0, &seen);
        push_announce(&mut tracker, TR_AF_INET6, 1, &seen);
        push_announce(&mut tracker, TR_AF_INET, 2, &seen);
        let now = tr_time();
        tracker.connecting_at[TR_AF_INET.0 as usize] = now - 1000;
        tracker.connection_transaction_id[TR_AF_INET.0 as usize] = 77;

        call_timeout(&mut tracker, now);

        assert_eq!(vec![(0, true, false, b"IPv4 connection failed".to_vec()), (2, true, false, b"IPv4 connection failed".to_vec())], *seen.borrow());
        assert_eq!(1, tracker.announces.len());
        assert_eq!(TR_AF_INET6, tracker.announces.front().unwrap().ip_protocol);
        // the failed connect attempt is cleared, and the follow-up upkeep started a fresh connect request for IPv4
        assert_ne!(77, tracker.connection_transaction_id[TR_AF_INET.0 as usize]);
        assert_eq!(1, sent.borrow().len());
        assert_eq!(16, sent.borrow()[0].len());
    }

    // A connect ERROR carrying a tracker message fails the family's requests with exactly that message.
    #[test]
    fn rw21_golden_connect_error_text_comes_from_the_tracker() {
        let _lock = crate::shim::gtest::global_state_lock();
        let _clock = super::bug25_tests::ClockPin::new();
        let sent = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = RecMediator { sent_: sent.clone() };
        let mut tracker = new_tracker(&mut mediator);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        push_announce(&mut tracker, TR_AF_INET, 0, &seen);
        push_announce(&mut tracker, TR_AF_INET6, 1, &seen);
        let mut buf = PayloadBuffer::new();
        buf.add_slice(b"go away");
        call_connection_response(&mut tracker, TR_AF_INET, TAU_ACTION_ERROR, &mut buf);
        assert_eq!(vec![(0, true, false, b"go away".to_vec())], *seen.borrow());
        assert_eq!(1, tracker.announces.len());
    }
}

/// BUG-55c (ANNOUNCER-B8): `create` keeps a raw pointer to the mediator, so safe code cannot call it.
///
/// ```compile_fail,E0133
/// use libtransmission::announcer::{tr_announcer_udp, tr_announcer_udp__Mediator};
/// fn f(m: &mut dyn tr_announcer_udp__Mediator) {
///     let _ = <dyn tr_announcer_udp>::create(m);
/// }
/// ```
///
/// The caller stating the contract in an `unsafe` block compiles:
///
/// ```
/// use libtransmission::announcer::{tr_announcer_udp, tr_announcer_udp__Mediator};
/// fn f(m: &mut dyn tr_announcer_udp__Mediator) {
///     // SAFETY: the mediator outlives the announcer in this example
///     let _ = unsafe { <dyn tr_announcer_udp>::create(m) };
/// }
/// ```
#[allow(dead_code)]
const BUG55C_ANNOUNCER_UDP_API_DOC: () = ();
