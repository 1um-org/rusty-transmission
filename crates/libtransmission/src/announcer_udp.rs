use crate::*;
//@ upstream: libtransmission/announcer-udp.cc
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
    // [deviation: announcer_udp.uns04] UNS-04: the data is session-thread state shared by `Rc` between the requests of one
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
        // [deviation: announcer_udp.uns04] an `Rc` is never null and data_ is never reset, so the request always has its callback data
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
    /// # Safety
    /// `mediator` must stay valid (and not be accessed through another `&mut` during a call into the tracker) for the tracker's whole life, and `authority_in`, `host_in` and `host_lookup_in` must outlive the tracker: it keeps raw views of them.
    // SAFETY: the contract is documented above
    pub unsafe fn new(mediator: *mut tau_tracker__Mediator, resolver: Option<tr_announcer_udp__Resolver>, authority_in: &[u8], host_in: &[u8], host_lookup_in: &[u8], port_in: tr_port) -> Self {
        let mut this = Self {
            authority: authority_in as *const [u8],
            host: host_in as *const [u8],
            host_lookup: host_lookup_in as *const [u8],
            port: port_in,
            connecting_at: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            connection_expiration_time: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            connection_id: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            connection_transaction_id: [0; NUM_TR_AF_INET_TYPES.0 as usize],
            announces: std::collections::LinkedList::new(),
            scrapes: std::collections::LinkedList::new(),
            // SAFETY: only the object lifetime bound is erased; the mediator outlives the tracker, as upstream's Mediator&
            mediator_: unsafe { std::mem::transmute::<*mut (dyn tr_announcer_udp__Mediator + '_), *mut (dyn tr_announcer_udp__Mediator + 'static)>(mediator) },
            resolver_: resolver,
            addr_pending_dns_: std::array::from_fn(|_| None),
            addr_: [None; NUM_TR_AF_INET_TYPES.0 as usize],
            addr_expires_at_: [0; NUM_TR_AF_INET_TYPES.0 as usize],
        };
//|     }
        this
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
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn on_connection_response(this: *mut Self, ip_protocol: tr_address_type, action: tau_action_t, buf: &mut InBuf) {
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
        // SAFETY: this is the live tracker; no reference into it is live
        unsafe { (*this).connecting_at[ip_protocol.0 as usize] = 0; }
//|         connection_transaction_id[ip_protocol] = 0;
        // SAFETY: this is the live tracker; no reference into it is live
        unsafe { (*this).connection_transaction_id[ip_protocol.0 as usize] = 0; }
//|
//|         if (action == TAU_ACTION_CONNECT)
//|         {
        if action == TAU_ACTION_CONNECT {
//|             auto& conn_id = connection_id[ip_protocol];
        // [no-equivalent: local reference alias; its uses are self.connection_id[ip_protocol.0 as usize]]
//|             conn_id = buf.to_uint64();
            let conn_id_value = buf.to_uint64();
            // SAFETY: this is the live tracker; no reference into it is live
            unsafe { (*this).connection_id[ip_protocol.0 as usize] = conn_id_value; }
//|             connection_expiration_time[ip_protocol] = tr_time() + TauConnectionTtlSecs;
            // SAFETY: this is the live tracker; no reference into it is live
            unsafe { (*this).connection_expiration_time[ip_protocol.0 as usize] = tr_time() + TauConnectionTtlSecs; }
//|             logdbg(
//|                 log_name(),
//|                 fmt::format("Got a new {} connection ID from tracker: {}", tr_ip_protocol_to_sv(ip_protocol), conn_id));
            // SAFETY: this is the live tracker; the authority it names outlives it
            let log_name = unsafe { (*this).log_name() };
            // [deviation: announcer_udp.200]
            logdbg!(log_name, bformat!("Got a new {} connection ID from tracker: {}", shim::B(tr_ip_protocol_to_sv(ip_protocol)), conn_id_value));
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
                shim::fmt_runtime(__!(b"{ip_protocol} connection failed"), &[("ip_protocol", &shim::B(tr_ip_protocol_to_sv(ip_protocol)) as &dyn std::fmt::Display)])
            };
//|             fail_all(true, false, errmsg);
            // [deviation: announcer_udp.601]
            // BUG-25: only the failed family's requests fail (see fail_family); upstream fails both families
            // SAFETY: this is the live tracker; fail_family takes the raw receiver because the callbacks it runs can re-enter the tracker
            unsafe { Self::fail_family(this, ip_protocol, true, false, &errmsg); }
//|             logdbg(log_name(), std::move(errmsg));
            // SAFETY: this is the live tracker; the authority it names outlives it
            let log_name = unsafe { (*this).log_name() };
            logdbg!(log_name, errmsg);
//|         }
        }
//|
//|         upkeep();
        // SAFETY: this is the live tracker; upkeep takes the raw receiver
        unsafe { Self::upkeep(this, true); }
//|     }
    } }
//|
//|     void upkeep(bool timeout_reqs = true)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn upkeep(this: *mut Self, timeout_reqs: bool) {
//|         time_t const now = tr_time();
        let now: i64 = tr_time();
//|
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        { let mut ipp: ipp_t = 0; while (ipp as i32) < (NUM_TR_AF_INET_TYPES.0 as i32) {
//|             // do we have a DNS request that's ready?
//|             if (auto& dns = addr_pending_dns_[ipp]; dns && dns->wait_for(0ms) == std::future_status::ready)
//|             {
            // [deviation: announcer_udp.500]
            // SAFETY: this is the live tracker; the lookup thread touches other fields only, and no reference into the tracker is live
            if unsafe { (*this).addr_pending_dns_[ipp as usize].as_ref().is_some_and(|dns| dns.is_ready()) } {
//|                 // TODO(C++23): use std::optional::transform() instead
//|                 if (auto const& addr = dns->get(); addr.has_value())
//|                 {
                // SAFETY: this is the live tracker; the lookup has finished, so get() does not block
                { let addr = unsafe { (*this).addr_pending_dns_[ipp as usize].take().unwrap().get() }; if addr.is_some() {
//|                     addr_[ipp] = addr->to_sockaddr();
                    // SAFETY: this is the live tracker; no reference into it is live
                    unsafe { (*this).addr_[ipp as usize] = Some(addr.as_ref().unwrap().to_sockaddr__2()); }
//|                 }
                } }
//|                 dns.reset();
                // SAFETY: this is the live tracker; no reference into it is live
                unsafe { (*this).addr_pending_dns_[ipp as usize] = None; }
//|                 addr_expires_at_[ipp] = now + DnsRetryIntervalSecs;
                // SAFETY: this is the live tracker; no reference into it is live
                unsafe { (*this).addr_expires_at_[ipp as usize] = now + tau_tracker::DnsRetryIntervalSecs; }
//|             }
            }
//|         }
            ipp = ipp.wrapping_add(1);
        } }
//|
//|         // are there any tracker requests pending?
//|         if (is_idle())
//|         {
        // SAFETY: this is the live tracker; the shared reference ends with the call
        if unsafe { (*this).is_idle() } {
//|             return;
            return;
//|         }
        }
//|
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        { let mut ipp: ipp_t = 0; while (ipp as i32) < (NUM_TR_AF_INET_TYPES.0 as i32) {
//|             auto const ipp_enum = static_cast<tr_address_type>(ipp);
            let ipp_enum = tr_address_type(ipp);
//|
//|             // update the addr if our lookup is past its shelf date
//|             if (auto& dns = addr_pending_dns_[ipp]; !dns && addr_expires_at_[ipp] <= now)
//|             {
            // SAFETY: this is the live tracker; no reference into it is live
            if unsafe { (*this).addr_pending_dns_[ipp as usize].is_none() && (*this).addr_expires_at_[ipp as usize] <= now } {
//|                 addr_[ipp].reset();
                // SAFETY: this is the live tracker; no reference into it is live; this write precedes the spawn, as upstream
                unsafe { (*this).addr_[ipp as usize] = None; }
//|                 dns = std::async(
//|                     std::launch::async,
//|                     [this, ipp_enum] { return mediator_.dns_lookup(ipp_enum, host_lookup, port.host(), log_name()); });
                // BUG-24 (ANNOUNCER-B10): the lookup thread gets owned inputs and a `Send + Sync` resolver and never touches the tracker or the mediator; a mediator without a resolver gets the default lookup, which is the trait's provided `dns_lookup` body
                // SAFETY: this is the live tracker; the clone ends before the spawn
                let resolver = unsafe { (*this).resolver_.clone() };
                // SAFETY: this is the live tracker; the shared reads end before the spawn
                let (host_lookup, port, authority) = unsafe { ((*(*this).host_lookup).to_vec(), (*this).port.host(), (*(*this).authority).to_vec()) };
                let dns_future = Some(shim::async_launch(move || match resolver {
                    Some(resolver) => resolver(ipp_enum, &host_lookup, port, &authority),
                    None => tr_announcer_udp__Mediator__dns_lookup(ipp_enum, &host_lookup, port, &authority),
                }));
                // SAFETY: this is the live tracker; this write touches addr_pending_dns_ only, which the lookup thread never reads, and no reference into the tracker is live
                unsafe { (*this).addr_pending_dns_[ipp as usize] = dns_future; }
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
            // SAFETY: this is the live tracker; the shared references end with each read
            let (log_name, is_connected, expiration_time, connecting_at) = unsafe { ((*this).log_name(), (*this).is_connected(ipp_enum, now), (*this).connection_expiration_time[ipp as usize], (*this).connecting_at[ipp as usize]) };
            // [deviation: announcer_udp.202]
            logtrace!(log_name, bformat!("{} connected {} ({} {}) -- connecting_at {}", shim::B(tr_ip_protocol_to_sv(ipp_enum)), is_connected, expiration_time, now, connecting_at));
//|
//|             // also need a valid connection ID...
//|             if (auto const& addr = addr_[ipp]; addr && !is_connected(ipp_enum, now) && conn_at == 0)
//|             {
            // SAFETY: this is the live tracker; no reference into it is live
            if unsafe { (*this).addr_[ipp as usize].is_some() && !(*this).is_connected(ipp_enum, now) && (*this).connecting_at[ipp as usize] == 0 } {
//|                 TR_ASSERT(addr->first.ss_family == tr_ip_protocol_to_af(ipp_enum));
                // SAFETY: this is the live tracker and addr_[ipp] is set, as checked above
                let addr_family = unsafe { (*this).addr_[ipp as usize].as_ref().unwrap().0.ss_family as i32 };
                TR_ASSERT!(addr_family == tr_ip_protocol_to_af(ipp_enum));
//|                 auto& conn_transc_id = connection_transaction_id[ipp];
                // [no-equivalent: local reference alias; its uses are self.connection_transaction_id[ipp as usize]]
//|
//|                 conn_at = now;
                // SAFETY: this is the live tracker; no reference into it is live
                unsafe { (*this).connecting_at[ipp as usize] = now; }
//|                 conn_transc_id = tau_transaction_new();
                let conn_transc_id = tau_transaction_new();
                // SAFETY: this is the live tracker; no reference into it is live
                unsafe { (*this).connection_transaction_id[ipp as usize] = conn_transc_id; }
//|                 logtrace(
//|                     log_name(),
//|                     fmt::format("Trying to connect {}. Transaction ID is {}", tr_ip_protocol_to_sv(ipp_enum), conn_transc_id));
                // SAFETY: this is the live tracker; the authority it names outlives it
                let log_name = unsafe { (*this).log_name() };
                // [deviation: announcer_udp.203]
                logtrace!(log_name, bformat!("Trying to connect {}. Transaction ID is {}", shim::B(tr_ip_protocol_to_sv(ipp_enum)), conn_transc_id));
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
                // SAFETY: this is the live tracker; the temporary reference ends with the call
                unsafe { (*this).sendto(ipp_enum, buf.as_slice()); }
//|             }
            }
//|         }
            ipp = ipp.wrapping_add(1);
        } }
//|
//|         if (timeout_reqs)
//|         {
        if timeout_reqs {
//|             timeout_requests(now);
            // SAFETY: this is the live tracker; timeout_requests takes the raw receiver because the callbacks it runs can re-enter the tracker
            unsafe { Self::timeout_requests(this, now); }
//|         }
        }
//|
//|         maybe_send_requests(now);
        // SAFETY: this is the live tracker; maybe_send_requests takes the raw receiver
        unsafe { Self::maybe_send_requests(this, now); }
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
    unsafe fn fail_all(this: *mut Self, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
//|         for (auto& req : scrapes)
//|         {
        // [deviation: announcer_udp.050]
        let mut it_scrapes: usize = 0;
        // SAFETY: this is the live tracker; the length is re-read at every step because a callback can append to the list, as std::list's end() is
        while it_scrapes < unsafe { (*this).scrapes.len() } {
            // SAFETY: it_scrapes < len, checked above; only the element pointer is kept, no reference into the list is live across the callback
            let req: *mut tau_scrape_request = unsafe { (*this).scrapes.iter_mut().nth(it_scrapes).unwrap() };
//|             req.fail(did_connect, did_timeout, errmsg);
            // SAFETY: req points at a live element of the list; the callback it runs can re-enter the tracker
            unsafe { (*req).fail(did_connect, did_timeout, errmsg); }
            it_scrapes = it_scrapes.wrapping_add(1);
//|         }
        }
//|
//|         for (auto& req : announces)
//|         {
        // [deviation: announcer_udp.050]
        let mut it_announces: usize = 0;
        // SAFETY: this is the live tracker; the length is re-read at every step because a callback can append to the list, as std::list's end() is
        while it_announces < unsafe { (*this).announces.len() } {
            // SAFETY: it_announces < len, checked above; only the element pointer is kept, no reference into the list is live across the callback
            let req: *mut tau_announce_request = unsafe { (*this).announces.iter_mut().nth(it_announces).unwrap() };
//|             req.fail(did_connect, did_timeout, errmsg);
            // SAFETY: req points at a live element of the list; the callback it runs can re-enter the tracker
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
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    unsafe fn fail_family(this: *mut Self, ip_protocol: tr_address_type, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
        let now = tr_time();
        // SAFETY: this is the live tracker; no reference into it is live
        let other_family_up = (0..NUM_TR_AF_INET_TYPES.0).map(tr_address_type).any(|other| other != ip_protocol && unsafe { (*this).is_connected(other, now) || (*this).connecting_at[other.0 as usize] != 0 });
        let matches = |request_family: tr_address_type| request_family == ip_protocol || (!tr_address::is_valid(request_family) && !other_family_up);
        // SAFETY: this is the live tracker; the lists are walked through raw pointers to it, so callbacks see and may extend the live lists
        unsafe { Self::fail_matching(std::ptr::addr_of_mut!((*this).scrapes), &matches, did_connect, did_timeout, errmsg); }
        // SAFETY: as above
        unsafe { Self::fail_matching(std::ptr::addr_of_mut!((*this).announces), &matches, did_connect, did_timeout, errmsg); }
    }

    // SAFETY: requests points at a list of the live tracker; the length is re-read at every step because a callback can append to the list
    unsafe fn fail_matching<T: tau_tracker__Request>(requests: *mut std::collections::LinkedList<T>, matches: &dyn Fn(tr_address_type) -> bool, did_connect: bool, did_timeout: bool, errmsg: &[u8]) {
        let mut failed: Vec<bool> = Vec::new();
        let mut it: usize = 0;
        // SAFETY: requests points at the live list
        while it < unsafe { (*requests).len() } {
            // SAFETY: it < len, checked above; only the element pointer is kept, no reference into the list is live across the callback
            let req: *mut T = unsafe { (*requests).iter_mut().nth(it).unwrap() };
            // SAFETY: req points at a live element of the list
            let hit = matches(unsafe { (*req).request_ip_protocol() });
            failed.push(hit);
            if hit {
                // SAFETY: req points at a live element of the list; the callback it runs can re-enter the tracker
                unsafe { (*req).fail(did_connect, did_timeout, errmsg); }
            }
            it = it.wrapping_add(1);
        }
        // SAFETY: requests points at the live list; no reference into it is live
        let old = std::mem::take(unsafe { &mut *requests });
        for (i, request) in old.into_iter().enumerate() {
            if !failed.get(i).copied().unwrap_or(false) {
                // SAFETY: requests points at the live list; no reference into it is live
                unsafe { (*requests).push_back(request); }
            }
        }
    }
}
//|     // ---
//|
//|     void timeout_requests(time_t now)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    unsafe fn timeout_requests(this: *mut Self, now: i64) {
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        { let mut ipp: ipp_t = 0; while (ipp as i32) < (NUM_TR_AF_INET_TYPES.0 as i32) {
//|             if (auto const conn_at = connecting_at[ipp]; conn_at != 0 && conn_at + ConnectionRequestTtl < now)
//|             {
            // SAFETY: this is the live tracker; no reference into it is live
            { let conn_at = unsafe { (*this).connecting_at[ipp as usize] }; if conn_at != 0 && conn_at + tau_tracker::ConnectionRequestTtl < now {
//|                 auto empty_buf = PayloadBuffer{};
                let mut empty_buf = PayloadBuffer::new();
//|                 on_connection_response(static_cast<tr_address_type>(ipp), TAU_ACTION_ERROR, empty_buf);
                // SAFETY: this is the live tracker; on_connection_response takes the raw receiver
                unsafe { Self::on_connection_response(this, tr_address_type(ipp), TAU_ACTION_ERROR, &mut empty_buf); }
//|             }
            } }
//|         }
            ipp = ipp.wrapping_add(1);
        } }
//|
//|         timeout_requests(announces, now, "announce"sv);
        // SAFETY: this is the live tracker; the list is walked through a raw pointer to it, so callbacks see and may extend the live list
        unsafe { Self::timeout_requests__2(this, std::ptr::addr_of_mut!((*this).announces), now, b"announce"); }
//|         timeout_requests(scrapes, now, "scrape"sv);
        // SAFETY: this is the live tracker; the list is walked through a raw pointer to it, so callbacks see and may extend the live list
        unsafe { Self::timeout_requests__2(this, std::ptr::addr_of_mut!((*this).scrapes), now, b"scrape"); }
//|     }
    } }
//|
//|     template<typename T>
//|     void timeout_requests(std::list<T>& requests, time_t now, std::string_view name)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.050]
    // [deviation: announcer_udp.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    unsafe fn timeout_requests__2<T: tau_tracker__Request>(this: *mut Self, requests: *mut std::collections::LinkedList<T>, now: i64, name: &[u8]) {
//|         for (auto it = std::begin(requests); it != std::end(requests);)
//|         {
        let mut it: usize = 0;
        // SAFETY: requests points at a list of the live tracker; the length is re-read at every step because a callback can append to the list, as std::list's end() is
        while it < unsafe { (*requests).len() } {
//|             if (auto& req = *it; req.expires_at() <= now)
//|             {
            // SAFETY: it < len, checked above; only the element pointer is kept, no reference into the list is live across the callback
            let req: *mut T = unsafe { (*requests).iter_mut().nth(it).unwrap() };
            // SAFETY: req points at a live element of the list
            if unsafe { (*req).expires_at() } <= now {
//|                 logtrace(log_name(), fmt::format("timeout {} req {}", name, fmt::ptr(&req)));
                // SAFETY: this is the live tracker; the authority it names outlives it
                let log_name = unsafe { (*this).log_name() };
                // [deviation: announcer_udp.204]
                logtrace!(log_name, bformat!("timeout {} req {:p}", shim::B(name), req));
//|                 req.fail(false, true, "");
                // SAFETY: req points at a live element of the list; the callback it runs can re-enter the tracker
                unsafe { (*req).fail(false, true, b""); }
//|                 it = requests.erase(it);
                // the cursor follows req, as std::list's iterator would, if the callback moved it; if the callback removed it nothing is erased
                // SAFETY: requests points at the live list; req is only compared by address
                if let Some(pos) = unsafe { (*requests).iter().position(|r| std::ptr::eq(r as *const T, req as *const T)) } {
                    it = pos;
                    // SAFETY: requests points at the live list; the elements before it stay in place and the one at it is dropped, so the surviving order is unchanged
                    unsafe { let mut tail = (*requests).split_off(it); tail.pop_front(); (*requests).append(&mut tail); }
                }
//|             }
//|             else
//|             {
            } else {
//|                 ++it;
                it = it.wrapping_add(1);
//|             }
            }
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
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    unsafe fn maybe_send_requests(this: *mut Self, now: i64) {
//|     {
//|         if (!has_addr())
//|         {
        // SAFETY: this is the live tracker; the shared reference ends with the call
        if unsafe { !(*this).has_addr() } {
//|             return;
            return;
//|         }
        }
//|
//|         maybe_send_requests(announces, now);
        // SAFETY: this is the live tracker; the list is walked through a raw pointer to it
        unsafe { Self::maybe_send_requests__2(this, std::ptr::addr_of_mut!((*this).announces), now); }
//|         maybe_send_requests(scrapes, now);
        // SAFETY: this is the live tracker; the list is walked through a raw pointer to it
        unsafe { Self::maybe_send_requests__2(this, std::ptr::addr_of_mut!((*this).scrapes), now); }
//|     }
    } }
//|
//|     template<typename T>
//|     void maybe_send_requests(std::list<T>& reqs, time_t now)
//|     {
impl tau_tracker {
    // [deviation: announcer_udp.050]
    // [deviation: announcer_udp.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    unsafe fn maybe_send_requests__2<T: tau_tracker__Request>(this: *mut Self, reqs: *mut std::collections::LinkedList<T>, now: i64) {
//|         for (auto it = std::begin(reqs); it != std::end(reqs);)
//|         {
        let mut it: usize = 0;
        // SAFETY: reqs points at a list of the live tracker; the length is re-read at every step, as std::list's end() is
        while it < unsafe { (*reqs).len() } {
//|             auto& req = *it;
            // SAFETY: it < len, checked above; only the element pointer is kept, no reference into the list is live across the calls below
            let req: *mut T = unsafe { (*reqs).iter_mut().nth(it).unwrap() };
//|
//|             if (req.sent_at != 0 || // it's already been sent; we're awaiting a response
//|                 !maybe_send_request(req.ip_protocol, std::data(req.payload), std::size(req.payload), now))
//|             {
            // SAFETY: req points at a live element of the list; this is the live tracker; the temporary references end with each call
            if unsafe { (*req).request_sent_at() != 0 || !(*this).maybe_send_request((*req).request_ip_protocol(), (*req).request_payload().as_slice().as_ptr(), (*req).request_payload().as_slice().len(), now) } {
//|                 ++it;
                it = it.wrapping_add(1);
//|                 continue;
                continue;
//|             }
            }
//|             logdbg(log_name(), fmt::format("sent req {}", fmt::ptr(&req)));
            // SAFETY: this is the live tracker; the authority it names outlives it
            let log_name = unsafe { (*this).log_name() };
            // [deviation: announcer_udp.205]
            logdbg!(log_name, bformat!("sent req {:p}", req));
//|             req.sent_at = now;
            // SAFETY: req points at a live element of the list
            unsafe { (*req).set_request_sent_at(now); }
//|
//|             if (req.has_callback())
//|             {
            // SAFETY: req points at a live element of the list
            if unsafe { (*req).has_callback() } {
//|                 ++it;
                it = it.wrapping_add(1);
//|                 continue;
                continue;
//|             }
            }
//|
//|             // no response needed, so we can remove it now
//|             it = reqs.erase(it);
            // SAFETY: reqs points at the live list; the elements before it stay in place and the one at it is dropped, so the surviving order is unchanged
            unsafe { let mut tail = (*reqs).split_off(it); tail.pop_front(); (*reqs).append(&mut tail); }
//|         }
        }
//|     }
    } }
//|
//|     bool maybe_send_request(tr_address_type ip_protocol, std::byte const* payload, size_t payload_len, time_t now)
//|     {
impl tau_tracker {
    fn maybe_send_request(&mut self, ip_protocol: tr_address_type, payload: *const u8, payload_len: usize, now: i64) -> bool {
//|         for (uint8_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        { let mut ipp: u8 = 0; while (ipp as i32) < (NUM_TR_AF_INET_TYPES.0 as i32) {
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
                // SAFETY: the caller passes a payload valid for payload_len bytes (maybe_send_request contract, as upstream's pointer and length).
                buf.add_slice(unsafe { shim::slice_from_raw_parts(payload, payload_len) });
//|
//|                 sendto(ipp_enum, std::data(buf), std::size(buf));
                self.sendto(ipp_enum, buf.as_slice());
//|                 return true;
                return true;
//|             }
            }
//|         }
            ipp = ipp.wrapping_add(1);
        } }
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
        // SAFETY: authority points into a buffer that outlives the tracker, as upstream
        return unsafe { &*self.authority };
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
#[repr(C)]
struct tau_tracker {
    pub authority: *const [u8],
    pub host: *const [u8],
    pub host_lookup: *const [u8],
    pub port: tr_port,
    pub connecting_at: [i64; NUM_TR_AF_INET_TYPES.0 as usize],
    pub connection_expiration_time: [i64; NUM_TR_AF_INET_TYPES.0 as usize],
    pub connection_id: [tau_connection_t; NUM_TR_AF_INET_TYPES.0 as usize],
    pub connection_transaction_id: [tau_transaction_t; NUM_TR_AF_INET_TYPES.0 as usize],
    pub announces: std::collections::LinkedList<tau_announce_request>,
    pub scrapes: std::collections::LinkedList<tau_scrape_request>,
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
            trackers_: std::collections::LinkedList::new(),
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
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn announce(this: *mut Self, request: &tr_announce_request, on_response: tr_announce_response_func) {
//|         auto* const tracker = get_tracker_from_url(request.announce_url);
        // SAFETY: this is the live announcer; the temporary reference ends with the call
        let tracker = unsafe { (*this).get_tracker_from_url(request.announce_url) };
//|         if (tracker == nullptr)
        if tracker.is_null() {
//|         {
//|             return;
            return;
//|         }
        }
//|
//|         auto const data = std::make_shared<tau_announce_data>(std::move(on_response));
        let data = std::rc::Rc::new(tau_announce_data::new(on_response));
//|         for (ipp_t ipp = 0; ipp < NUM_TR_AF_INET_TYPES; ++ipp)
//|         {
        let mut ipp: ipp_t = 0;
        while ipp < NUM_TR_AF_INET_TYPES.0 {
//|             tracker->announces.emplace_back(static_cast<tr_address_type>(ipp), mediator_.announce_ip(), request, data);
            // SAFETY: the mediator outlives the announcer (upstream holds it by reference)
            let announce_ip = unsafe { (*(*this).mediator_).announce_ip() };
            // SAFETY: tracker is non-null and points at a node of trackers_, which the list does not move; nothing here removes it
            unsafe { (*tracker).announces.push_back(tau_announce_request::new(tr_address_type(ipp), announce_ip, request, data.clone())); }
//|         }
            ipp = ipp.wrapping_add(1);
        }
//|         tracker->upkeep(false);
        // SAFETY: tracker is non-null and points at a node of trackers_; upkeep takes the raw receiver because its callbacks can re-enter the tracker
        unsafe { tau_tracker::upkeep(tracker, false); }
//|     }
    } }
//|
//|     void scrape(tr_scrape_request const& request, tr_scrape_response_func on_response) override
//|     {
impl tr_announcer_udp_impl {
    // [deviation: announcer_udp.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn scrape(this: *mut Self, request: &tr_scrape_request, on_response: tr_scrape_response_func) {
//|         auto* const tracker = get_tracker_from_url(request.scrape_url);
        // SAFETY: this is the live announcer; the temporary reference ends with the call
        let tracker = unsafe { (*this).get_tracker_from_url(request.scrape_url) };
//|         if (tracker == nullptr)
        if tracker.is_null() {
//|         {
//|             return;
            return;
//|         }
        }
//|
//|         tracker->scrapes.emplace_back(request, std::move(on_response));
        // SAFETY: tracker is non-null and points at a node of trackers_, which the list does not move; nothing here removes it
        unsafe { (*tracker).scrapes.push_back(tau_scrape_request::new(request, on_response)); }
//|         tracker->upkeep(false);
        // SAFETY: tracker is non-null and points at a node of trackers_; upkeep takes the raw receiver because its callbacks can re-enter the tracker
        unsafe { tau_tracker::upkeep(tracker, false); }
//|     }
    } }
//|
//|     void upkeep() override
//|     {
impl tr_announcer_udp_impl {
    // [deviation: announcer_udp.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn upkeep(this: *mut Self) {
//|         for (auto& tracker : trackers_)
//|         {
        // [deviation: announcer_udp.050]
        let mut it: usize = 0;
        // SAFETY: this is the live announcer; the length is re-read at every step, as std::list's end() is
        while it < unsafe { (*this).trackers_.len() } {
            // SAFETY: it < len, checked above; only the element pointer is kept, no reference into the list is live across the call
            let tracker: *mut tau_tracker = unsafe { (*this).trackers_.iter_mut().nth(it).unwrap() };
//|             tracker.upkeep();
            // SAFETY: tracker points at a live node of trackers_; upkeep takes the raw receiver because its callbacks can re-enter the announcer
            unsafe { tau_tracker::upkeep(tracker, true); }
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
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn handle_message(this: *mut Self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) -> bool {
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
        // SAFETY: this is the live announcer; the length is re-read at every step, as std::list's end() is
        while it_trackers < unsafe { (*this).trackers_.len() } {
            // SAFETY: it_trackers < len, checked above; only the element pointer is kept, no reference into the list is live across the callbacks below
            let tracker: *mut tau_tracker = unsafe { (*this).trackers_.iter_mut().nth(it_trackers).unwrap() };
//|         {
//|             // is it a connection response?
//|             if (tr_address::is_valid(ip_protocol) && tracker.connecting_at[ip_protocol] != 0 &&
            // SAFETY: tracker points at a live node of trackers_; the shared reads end with each expression
            if tr_address::is_valid(ip_protocol) && unsafe { (*tracker).connecting_at[ip_protocol.0 as usize] } != 0 &&
//|                 transaction_id == tracker.connection_transaction_id[ip_protocol])
                // SAFETY: tracker points at a live node of trackers_
                transaction_id == unsafe { (*tracker).connection_transaction_id[ip_protocol.0 as usize] } {
//|             {
//|                 logtrace(tracker.log_name(), fmt::format("{} is my connection request!", transaction_id));
                // SAFETY: tracker points at a live node of trackers_; the authority it names outlives it
                let log_name = unsafe { (*tracker).log_name() };
                // [deviation: announcer_udp.207]
                logtrace!(log_name, bformat!("{} is my connection request!", transaction_id));
//|                 tracker.on_connection_response(ip_protocol, action_id, buf);
                // SAFETY: tracker points at a live node of trackers_; on_connection_response takes the raw receiver because its callbacks can re-enter the announcer
                unsafe { tau_tracker::on_connection_response(tracker, ip_protocol, action_id, &mut buf); }
//|                 return true;
                return true;
//|             }
            }
//|
//|             // is it a response to one of this tracker's announces?
//|             if (auto& reqs = tracker.announces; !std::empty(reqs))
            // SAFETY: tracker points at a live node of trackers_
            if unsafe { !(*tracker).announces.is_empty() } {
//|             {
//|                 if (auto it = std::find_if(
//|                         std::begin(reqs),
//|                         std::end(reqs),
//|                         [&transaction_id](auto const& req) { return req.transaction_id == transaction_id; });
//|                     it != std::end(reqs))
                // SAFETY: tracker points at a live node of trackers_; the temporary reference ends with the call
                if let Some(pos) = unsafe { (*tracker).announces.iter().position(|req| req.transaction_id == transaction_id) } {
//|                 {
//|                     logtrace(tracker.log_name(), fmt::format("{} is an announce request!", transaction_id));
                    // SAFETY: tracker points at a live node of trackers_; the authority it names outlives it
                    let log_name = unsafe { (*tracker).log_name() };
                    // [deviation: announcer_udp.208]
                    logtrace!(log_name, bformat!("{} is an announce request!", transaction_id));
//|                     it->on_response(ip_protocol, action_id, buf);
                    // SAFETY: pos is a valid index, found above; only the element pointer is kept, no reference into the list is live across the callback
                    let req: *mut tau_announce_request = unsafe { (*tracker).announces.iter_mut().nth(pos).unwrap() };
                    // SAFETY: req points at a live element of the list; the callback it runs can re-enter the tracker
                    unsafe { (*req).on_response(ip_protocol, action_id, &mut buf); }
//|                     reqs.erase(it);
                    // [deviation: announcer_udp.100]
                    // erase the element at req's current position (a callback can have moved or removed it; std::list's iterator would follow it): keep the front part, drop the first element of the rest, append the rest back
                    // SAFETY: tracker points at a live node of trackers_; req is only compared by address
                    if let Some(pos) = unsafe { (*tracker).announces.iter().position(|r| std::ptr::eq(r, req)) } {
                        // SAFETY: tracker points at a live node of trackers_; no reference into the list is live
                        unsafe { let mut tail = (*tracker).announces.split_off(pos); tail.pop_front(); (*tracker).announces.append(&mut tail); }
                    }
//|                     return true;
                    return true;
//|                 }
                }
//|             }
            }
//|
//|             // is it a response to one of this tracker's scrapes?
//|             if (auto& reqs = tracker.scrapes; !std::empty(reqs))
            // SAFETY: tracker points at a live node of trackers_
            if unsafe { !(*tracker).scrapes.is_empty() } {
//|             {
//|                 if (auto it = std::find_if(
//|                         std::begin(reqs),
//|                         std::end(reqs),
//|                         [&transaction_id](auto const& req) { return req.transaction_id == transaction_id; });
//|                     it != std::end(reqs))
                // SAFETY: tracker points at a live node of trackers_; the temporary reference ends with the call
                if let Some(pos) = unsafe { (*tracker).scrapes.iter().position(|req| req.transaction_id == transaction_id) } {
//|                 {
//|                     logtrace(tracker.log_name(), fmt::format("{} is a scrape request!", transaction_id));
                    // SAFETY: tracker points at a live node of trackers_; the authority it names outlives it
                    let log_name = unsafe { (*tracker).log_name() };
                    // [deviation: announcer_udp.209]
                    logtrace!(log_name, bformat!("{} is a scrape request!", transaction_id));
//|                     it->on_response(action_id, buf);
                    // SAFETY: pos is a valid index, found above; only the element pointer is kept, no reference into the list is live across the callback
                    let req: *mut tau_scrape_request = unsafe { (*tracker).scrapes.iter_mut().nth(pos).unwrap() };
                    // SAFETY: req points at a live element of the list; the callback it runs can re-enter the tracker
                    unsafe { (*req).on_response(action_id, &mut buf); }
//|                     reqs.erase(it);
                    // [deviation: announcer_udp.100]
                    // erase the element at req's current position (a callback can have moved or removed it; std::list's iterator would follow it): keep the front part, drop the first element of the rest, append the rest back
                    // SAFETY: tracker points at a live node of trackers_; req is only compared by address
                    if let Some(pos) = unsafe { (*tracker).scrapes.iter().position(|r| std::ptr::eq(r, req)) } {
                        // SAFETY: tracker points at a live node of trackers_; no reference into the list is live
                        unsafe { let mut tail = (*tracker).scrapes.split_off(pos); tail.pop_front(); (*tracker).scrapes.append(&mut tail); }
                    }
//|                     return true;
                    return true;
//|                 }
                }
//|             }
            }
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
//|     // Finds the tau_tracker struct that corresponds to this url.
//|     // If it doesn't exist yet, create one.
//|     tau_tracker* get_tracker_from_url(tr_interned_string const announce_url)
//|     {
impl tr_announcer_udp_impl {
    fn get_tracker_from_url(&mut self, announce_url: tr_interned_string) -> *mut tau_tracker {
//|         // build a lookup key for this tracker
//|         auto const parsed = tr_urlParseTracker(announce_url);
        let parsed = tr_urlParseTracker(announce_url.sv());
//|         TR_ASSERT(parsed);
        TR_ASSERT!(parsed.is_some());
//|         if (!parsed)
        if parsed.is_none() {
//|         {
//|             return nullptr;
            return std::ptr::null_mut();
//|         }
        }
        let parsed = parsed.unwrap();
//|
//|         // see if we already have it
//|         auto const authority = parsed->authority;
        let authority = parsed.authority;
//|         for (auto& tracker : trackers_)
        for tracker in self.trackers_.iter_mut() {
//|         {
//|             if (tracker.authority == authority)
            // SAFETY: both slices point into interned announce URLs, which outlive this call
            if unsafe { &*tracker.authority == &*authority } {
//|             {
//|                 return &tracker;
                return tracker as *mut tau_tracker;
//|             }
            }
//|         }
        }
//|
//|         // we don't have it -- build a new one
//|         auto& tracker = trackers_.emplace_back(
//|             mediator_,
//|             authority,
//|             parsed->host,
//|             parsed->host_wo_brackets,
//|             tr_port::from_host(parsed->port));
        // SAFETY: self.mediator_ outlives the tracker (the announcer owns the tracker list and the caller of create() keeps the mediator alive), and the three views point into the parsed announce URL, which the tracker keeps alive, as upstream requires
        self.trackers_.push_back(unsafe { tau_tracker::new(
            self.mediator_,
            self.resolver_.clone(),
            // SAFETY: authority points into the parsed announce URL, which the tracker keeps alive, as upstream requires
            unsafe { &*parsed.authority },
            // SAFETY: host points into the parsed announce URL, which the tracker keeps alive, as upstream requires
            unsafe { &*parsed.host },
            // SAFETY: host_wo_brackets points into the parsed announce URL, which the tracker keeps alive, as upstream requires
            unsafe { &*parsed.host_wo_brackets },
            tr_port::from_host(parsed.port),
        ) });
        let tracker = self.trackers_.back_mut().unwrap();
//|         logtrace(tracker.log_name(), "New tau_tracker created");
        logtrace!(tracker.log_name(), b"New tau_tracker created".to_vec());
//|         return &tracker;
        return tracker as *mut tau_tracker;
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
    trackers_: std::collections::LinkedList<tau_tracker>,
    mediator_: *mut (dyn tr_announcer_udp__Mediator + 'static),
    resolver_: Option<tr_announcer_udp__Resolver>,
}
impl tr_announcer_udp for tr_announcer_udp_impl {
    fn announce(&mut self, request: &tr_announce_request, on_response: tr_announce_response_func) {
        // SAFETY: self is the live announcer; the inherent method takes the raw receiver
        unsafe { tr_announcer_udp_impl::announce(self as *mut tr_announcer_udp_impl, request, on_response) }
    }
    fn scrape(&mut self, request: &tr_scrape_request, on_response: tr_scrape_response_func) {
        // SAFETY: self is the live announcer; the inherent method takes the raw receiver
        unsafe { tr_announcer_udp_impl::scrape(self as *mut tr_announcer_udp_impl, request, on_response) }
    }
    fn upkeep(&mut self) {
        // SAFETY: self is the live announcer; the inherent method takes the raw receiver
        unsafe { tr_announcer_udp_impl::upkeep(self as *mut tr_announcer_udp_impl) }
    }
    fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) -> bool {
        // SAFETY: self is the live announcer; the inherent method takes the raw receiver
        unsafe { tr_announcer_udp_impl::handle_message(self as *mut tr_announcer_udp_impl, msg, from, fromlen) }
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
pub fn tr_announcer_udp__Mediator__dns_lookup(ip_protocol: tr_address_type, name: &[u8], service: u16, log_name: &[u8]) -> Option<tr_socket_address> {
//|     auto hints = addrinfo{};
    // SAFETY: all-zero bytes are the value of addrinfo{}, a plain C struct
    let mut hints: libc::addrinfo = unsafe { std::mem::zeroed() };
//|     hints.ai_family = tr_ip_protocol_to_af(ip_protocol);
    hints.ai_family = tr_ip_protocol_to_af(ip_protocol);
//|     hints.ai_protocol = IPPROTO_UDP;
    hints.ai_protocol = libc::IPPROTO_UDP;
//|     hints.ai_socktype = SOCK_DGRAM;
    hints.ai_socktype = libc::SOCK_DGRAM;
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
        logwarn!(
            log_name,
            // [deviation: announcer_udp.211]
            shim::fmt_runtime(__!(b"Couldn't look up '{address}:{port}' in {ip_protocol}: {error} ({error_code})"), &[("address", &shim::B(name) as &dyn std::fmt::Display), ("port", &service as &dyn std::fmt::Display), ("ip_protocol", &shim::B(tr_ip_protocol_to_sv(ip_protocol)) as &dyn std::fmt::Display), ("error", &shim::B(gai_error) as &dyn std::fmt::Display), ("error_code", &rc as &dyn std::fmt::Display)])
        );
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
        // SAFETY: tracker is a live, exclusively owned tracker
        unsafe { tau_tracker::on_connection_response(tracker as *mut tau_tracker, ip_protocol, TAU_ACTION_ERROR, &mut empty) };
    }

    // BUG-25 (UB-announcer_udp-001): a connect ERROR on one family fails only the requests of that family; the other family keeps its queued request.
    #[test]
    fn bug25_connect_error_fails_only_the_requests_of_that_family() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut mediator = NullMediator;
        let mut tracker = tracker_with_requests(&mut mediator, &[TR_AF_INET, TR_AF_INET6], &calls);
        tracker.connection_id[TR_AF_INET.0 as usize] = 0x1234;
        tracker.connection_expiration_time[TR_AF_INET.0 as usize] = tr_time() + 60; // connected (a nonzero id that has not expired)
        tracker.connecting_at[TR_AF_INET6.0 as usize] = 1;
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
        tracker.connecting_at[TR_AF_INET.0 as usize] = 1; // tr_time() is the cached clock and can read 0 in a unit test, which means "not connecting"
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
