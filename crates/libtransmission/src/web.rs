use crate::*;
//@ upstream: libtransmission/web.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
use std::ffi::c_void;
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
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
//| class tr_web
//| {
//| public:
// [no-equivalent: access specifier]
//|     // The response struct passed to the user's FetchDoneFunc callback
//|     // when a fetch() finishes.
//|     struct FetchResponse
//|     {
//|         long status = 0; // http server response, e.g. 200
// [no-equivalent: field; see struct tr_web__FetchResponse below]
//|         std::string body;
// [no-equivalent: field; see struct tr_web__FetchResponse below]
//|         std::string primary_ip;
// [no-equivalent: field; see struct tr_web__FetchResponse below]
//|         bool did_connect = false;
// [no-equivalent: field; see struct tr_web__FetchResponse below]
//|         bool did_timeout = false;
// [no-equivalent: field; see struct tr_web__FetchResponse below]
//|         void* user_data = nullptr;
// [no-equivalent: field; see struct tr_web__FetchResponse below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_web__FetchResponse {
    pub status: i64,
    pub body: Vec<u8>,
    pub primary_ip: Vec<u8>,
    pub did_connect: bool,
    pub did_timeout: bool,
    /// Always null: the done closure owns its state. Kept only for the held test helpers that build responses.
    pub user_data: *mut c_void,
}
impl tr_web__FetchResponse {
    pub fn new() -> Self {
        Self { status: 0, body: Vec::new(), primary_ip: Vec::new(), did_connect: false, did_timeout: false, user_data: std::ptr::null_mut() }
    }
}
impl Default for tr_web__FetchResponse {
    fn default() -> Self { Self::new() }
}
//|
//|     // Callback to invoke when fetch() is done
//|     using FetchDoneFunc = std::function<void(FetchResponse const&)>;
pub type tr_web__FetchDoneFunc = Box<dyn FnMut(&tr_web__FetchResponse)>;
//|
//|     class FetchOptions
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         enum class IPProtocol : uint8_t
//|         {
//|             ANY,
impl tr_web__FetchOptions__IPProtocol {
    pub const ANY: tr_web__FetchOptions__IPProtocol = tr_web__FetchOptions__IPProtocol(0);
}
//|             V4,
impl tr_web__FetchOptions__IPProtocol {
    pub const V4: tr_web__FetchOptions__IPProtocol = tr_web__FetchOptions__IPProtocol(tr_web__FetchOptions__IPProtocol::ANY.0 + 1);
}
//|             V6,
impl tr_web__FetchOptions__IPProtocol {
    pub const V6: tr_web__FetchOptions__IPProtocol = tr_web__FetchOptions__IPProtocol(tr_web__FetchOptions__IPProtocol::V4.0 + 1);
}
//|         };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_web__FetchOptions__IPProtocol(pub u8);
//|
//|         FetchOptions(
//|             std::string_view url_in,
//|             FetchDoneFunc&& done_func_in,
//|             void* done_func_user_data_in,
//|             std::chrono::seconds timeout_secs_in = DefaultTimeoutSecs)
//|             : url{ url_in }
//|             , done_func{ std::move(done_func_in) }
//|             , done_func_user_data{ done_func_user_data_in }
//|             , timeout_secs{ timeout_secs_in }
//|         {
/// State owned by a fetch done closure that is touched and dropped only on the session thread, in the run path.
/// If the closure is dropped unrun (web shutdown on the curl thread, a torn-down job queue) the state is leaked, never
/// dropped there, as upstream where it is a raw `done_func_user_data` that nothing frees (UNS-06).
pub struct LeakUnrun<T>(Option<T>);
impl<T> LeakUnrun<T> {
    pub fn new(v: T) -> Self {
        Self(Some(v))
    }
    /// Takes the state out; the caller (the run path, on the session thread) then owns and drops it.
    pub fn take(&mut self) -> Option<T> {
        self.0.take()
    }
    /// Drops the state now; call only from the run path on the session thread.
    pub fn release(&mut self) {
        drop(self.0.take());
    }
}
impl<T> Drop for LeakUnrun<T> {
    fn drop(&mut self) {
        // unrun state is leaked, not dropped on whichever thread drops the closure
        std::mem::forget(self.0.take());
    }
}
impl<T> std::ops::Deref for LeakUnrun<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0.as_ref().expect("state already released")
    }
}
impl<T> std::ops::DerefMut for LeakUnrun<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0.as_mut().expect("state already released")
    }
}
impl tr_web__FetchOptions {
    /// Compatibility constructor for callers that still pass the C++ `done_func_user_data` slot (always null): the
    /// closure owns its state, so the slot is gone; use `with_closure` in new code.
    pub fn new(url_in: &[u8], done_func_in: tr_web__FetchDoneFunc, done_func_user_data_in: *mut c_void, timeout_secs_in: seconds) -> Self {
        debug_assert!(done_func_user_data_in.is_null(), "done_func_user_data is gone: capture the state in the closure");
        Self::with_boxed(url_in, done_func_in, timeout_secs_in)
    }
    /// Boxes a done function, the compiler checking that it is `Send` (it may be dropped on the curl thread).
    pub fn send_done<F: FnMut(&tr_web__FetchResponse) + Send + 'static>(f: F) -> tr_web__FetchDoneFunc {
        Box::new(f)
    }
    /// `done_func` owns its state (captured by the closure); it is dropped after it ran, or with the request.
    /// The closure must be `Send`: a pending request is dropped on the curl thread at web shutdown, and the closure with it.
    pub fn with_closure<F: FnMut(&tr_web__FetchResponse) + Send + 'static>(url_in: &[u8], done_func_in: F, timeout_secs_in: seconds) -> Self {
        Self::with_boxed(url_in, Self::send_done(done_func_in), timeout_secs_in)
    }
    fn with_boxed(url_in: &[u8], done_func_in: tr_web__FetchDoneFunc, timeout_secs_in: seconds) -> Self {
        let mut this = Self {
            url: url_in.to_vec(),
            done_func: Some(done_func_in),
            cookies: None,
            range: None,
            speed_limit_tag: None,
            sndbuf: None,
            rcvbuf: None,
            timeout_secs: timeout_secs_in,
            on_data_received: None,
            ip_proto: tr_web__FetchOptions__IPProtocol::ANY,
        };
//|         }
        this
    }
}
//|
//|         // the URL to fetch
//|         std::string url;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // Callback to invoke with a FetchResponse when done
//|         FetchDoneFunc done_func = nullptr;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|         void* done_func_user_data = nullptr;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // If you need to set multiple cookies, set them all using a single
//|         // option concatenated like this: "name1=content1; name2=content2;"
//|         std::optional<std::string> cookies;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // If set, bytes [range->first...range->second] are requested.
//|         // https://developer.mozilla.org/en-US/docs/Web/HTTP/Range_requests
//|         std::optional<std::pair<uint64_t, uint64_t>> range;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // Tag used by tr_web::Mediator to limit some transfers' bandwidth
//|         std::optional<int> speed_limit_tag;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // Optionally set the underlying sockets' send/receive buffers' size.
//|         // Can be used to conserve resources for scrapes and announces, where
//|         // the payload is known to be small.
//|         std::optional<int> sndbuf;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|         std::optional<int> rcvbuf;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // Maximum time to wait before timeout
//|         std::chrono::seconds timeout_secs = DefaultTimeoutSecs;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // Called periodically by the web internals when data is received.
//|         // Used by webseeds to report to tr_bandwidth for data xfer stats
//|         std::function<void(size_t /*n_bytes*/)> on_data_received;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         // IP protocol to use when making the request
//|         IPProtocol ip_proto = IPProtocol::ANY;
// [no-equivalent: field; see struct tr_web__FetchOptions below]
//|
//|         static auto constexpr DefaultTimeoutSecs = std::chrono::seconds{ 120 };
impl tr_web__FetchOptions {
    pub const DefaultTimeoutSecs: seconds = seconds(120);
}
//|     };
#[repr(C)]
pub struct tr_web__FetchOptions {
    pub url: Vec<u8>,
    pub done_func: Option<tr_web__FetchDoneFunc>,
    pub cookies: Option<Vec<u8>>,
    pub range: Option<(u64, u64)>,
    pub speed_limit_tag: Option<i32>,
    pub sndbuf: Option<i32>,
    pub rcvbuf: Option<i32>,
    pub timeout_secs: seconds,
    pub on_data_received: Option<Box<dyn FnMut(usize)>>,
    pub ip_proto: tr_web__FetchOptions__IPProtocol,
}
//|
//|     void fetch(FetchOptions&& options);
// [no-equivalent: declaration; definition in source section]
//|
//|     // Notify tr_web that it's going to be destroyed soon.
//|     // New fetch() tasks will be rejected, but already-running tasks
//|     // are left alone so that they can finish.
//|     void startShutdown(std::chrono::milliseconds /*deadline*/);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool is_idle() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // If you want to give running tasks a chance to finish, call closeSoon()
//|     // before destroying the tr_web object. Deleting the object will cancel
//|     // all of its tasks.
//|     ~tr_web();
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_web(tr_web const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_web(tr_web&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_web& operator=(tr_web const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_web& operator=(tr_web&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     /**
//|      * Mediates between `tr_web` and its clients.
//|      *
//|      * NB: Note that `tr_web` calls all these methods from its own thread.
//|      * Overridden methods should take care to be threadsafe.
//|      */
//|     class Mediator
//|     {
pub trait tr_web__Mediator {
//|     public:
// [no-equivalent: access specifier]
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         // Return the location of the cookie file, or nullopt to not use one
//|         [[nodiscard]] virtual std::optional<std::string> cookieFile() const
//|         {
    fn cookieFile(&self) -> Option<Vec<u8>> {
//|             return std::nullopt;
        return None;
//|         }
    }
//|
//|         // Return IPv4 user public address string, or nullopt to not use one
//|         [[nodiscard]] virtual std::optional<std::string> bind_address_V4() const
//|         {
    fn bind_address_V4(&self) -> Option<Vec<u8>> {
//|             return std::nullopt;
        return None;
//|         }
    }
//|
//|         // Return IPv6 user public address string, or nullopt to not use one
//|         [[nodiscard]] virtual std::optional<std::string> bind_address_V6() const
//|         {
    fn bind_address_V6(&self) -> Option<Vec<u8>> {
//|             return std::nullopt;
        return None;
//|         }
    }
//|
//|         // Return the preferred user aagent, or nullopt to not use one
//|         [[nodiscard]] virtual std::optional<std::string_view> userAgent() const
//|         {
    fn userAgent(&self) -> Option<&[u8]> {
//|             return std::nullopt;
        return None;
//|         }
    }
//|
//|         // Return the number of bytes that should be allowed. See tr_bandwidth::clamp()
//|         [[nodiscard]] virtual size_t clamp([[maybe_unused]] int bandwidth_tag, size_t byte_count) const
//|         {
    fn clamp(&self, bandwidth_tag: i32, byte_count: usize) -> usize {
//|             return byte_count;
        return byte_count;
//|         }
    }
//|
//|         // Return the preferred proxy url
//|         [[nodiscard]] virtual std::optional<std::string> proxyUrl() const
//|         {
    fn proxyUrl(&self) -> Option<Vec<u8>> {
//|             return std::nullopt;
        return None;
//|         }
    }
//|
//|         // Invoke the user-provided fetch callback
//|         virtual void run(FetchDoneFunc&& func, FetchResponse&& response) const
//|         {
    fn run(&self, mut func: tr_web__FetchDoneFunc, response: tr_web__FetchResponse) {
//|             func(response);
        func(&response);
//|         }
    }
//|
//|         [[nodiscard]] virtual time_t now() const
//|         {
    fn now(&self) -> i64 {
//|             return time(nullptr);
        return shim::time_now();
//|         }
    }
//|     };
}
//|
//|     // Note that tr_web does no management of the `mediator` reference.
//|     // The caller must ensure `mediator` is valid for tr_web's lifespan.
//|     [[nodiscard]] static std::unique_ptr<tr_web> create(Mediator& mediator);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     class Impl;
// [no-equivalent: forward declaration]
//|     std::unique_ptr<Impl> const impl_;
// [no-equivalent: field; see struct tr_web below]
//|     explicit tr_web(Mediator& mediator);
// [no-equivalent: declaration; definition in source section]
//| };
#[repr(C)]
pub struct tr_web {
    // [deviation: web.026]
    impl_: *mut tr_web__Impl,
}
//|
//| void tr_sessionFetch(struct tr_session* session, tr_web::FetchOptions&& options);
pub use crate::session::tr_sessionFetch;
//@ upstream: libtransmission/web.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <array>
//| #endif
// [no-equivalent: preprocessor directive]
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <condition_variable>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // for uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional> // for std::less()
// [no-equivalent: #include of C++ standard library]
//| #include <list>
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <stack>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h>
//| #include <wincrypt.h>
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h> // setsockopt, SOL_SOCKET, SO_RC...
use libc;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <curl/curl.h>
use tr_curl_sys::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include "libtransmission/crypto-utils.h"
//| #endif
// [no-equivalent: preprocessor directive]
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace curl_helpers
//| {
mod curl_helpers {
// [deviation: web.001]
use super::*;
//|
//| struct ShareDeleter
//| {
//|     void operator()(CURLSH* shared)
//|     {
impl ShareDeleter {
    pub fn operator_call(&mut self, shared: Option<&mut CURLSH>) {
//|         if (shared == nullptr)
//|         {
if shared.is_none() {
//|             return;
return;
//|         }
}
//|
//|         [[maybe_unused]] auto const status = curl_share_cleanup(shared);
// SAFETY: shared is a live CURLSH owned by the guard that runs this deleter; libcurl contract.
let status = unsafe { curl_share_cleanup(shared.unwrap()) };
//|         TR_ASSERT(status == CURLSHE_OK);
TR_ASSERT!(status == CURLSHE_OK);
//|     }
} }
//| };
pub struct ShareDeleter;
//|
//| using shared_unique_ptr = std::unique_ptr<CURLSH, ShareDeleter>;
// [no-equivalent: alias; the guard type is struct shared_unique_ptr below]
// [deviation: web.002]
impl shared_unique_ptr {
    pub fn new(ptr: *mut CURLSH) -> Self {
        Self { ptr_: ptr }
    }
    pub fn get(&self) -> *mut CURLSH {
        self.ptr_
    }
    pub fn release(&mut self) -> *mut CURLSH {
        std::mem::replace(&mut self.ptr_, std::ptr::null_mut())
    }
}
#[repr(C)]
pub struct shared_unique_ptr {
    ptr_: *mut CURLSH,
}
impl Drop for shared_unique_ptr {
    fn drop(&mut self) {
        if !self.ptr_.is_null() {
            // SAFETY: ptr_ is owned by this guard and is a live CURLSH; unique_ptr runs the deleter only on non-null.
            ShareDeleter.operator_call(unsafe { self.ptr_.as_mut() });
        }
    }
}
//|
//| struct MultiDeleter
//| {
//|     void operator()(CURLM* multi) const
//|     {
impl MultiDeleter {
    pub fn operator_call(&self, multi: Option<&mut CURLM>) {
//|         if (multi == nullptr)
//|         {
if multi.is_none() {
//|             return;
return;
//|         }
}
//|
//|         [[maybe_unused]] auto const status = curl_multi_cleanup(multi);
// SAFETY: multi is a live CURLM owned by the guard that runs this deleter; libcurl contract.
let status = unsafe { curl_multi_cleanup(multi.unwrap()) };
//|         TR_ASSERT(status == CURLM_OK);
TR_ASSERT!(status == CURLM_OK);
//|     }
} }
//| };
pub struct MultiDeleter;
//|
//| using multi_unique_ptr = std::unique_ptr<CURLM, MultiDeleter>;
// [no-equivalent: alias; the guard type is struct multi_unique_ptr below]
// [deviation: web.003]
impl multi_unique_ptr {
    pub fn new(ptr: *mut CURLM) -> Self {
        Self { ptr_: ptr }
    }
    pub fn get(&self) -> *mut CURLM {
        self.ptr_
    }
    pub fn release(&mut self) -> *mut CURLM {
        std::mem::replace(&mut self.ptr_, std::ptr::null_mut())
    }
}
#[repr(C)]
pub struct multi_unique_ptr {
    ptr_: *mut CURLM,
}
impl Drop for multi_unique_ptr {
    fn drop(&mut self) {
        if !self.ptr_.is_null() {
            // SAFETY: ptr_ is owned by this guard and is a live CURLM; unique_ptr runs the deleter only on non-null.
            MultiDeleter.operator_call(unsafe { self.ptr_.as_mut() });
        }
    }
}
//|
//| struct EasyDeleter
//| {
//|     void operator()(CURL* val) const noexcept
//|     {
impl EasyDeleter {
    pub fn operator_call(&self, val: Option<&mut CURL>) {
//|         if (val != nullptr)
//|         {
if val.is_some() {
//|             curl_easy_cleanup(val);
// SAFETY: val is a live CURL easy handle owned by the guard that runs this deleter; libcurl contract.
unsafe { curl_easy_cleanup(val.unwrap()) };
//|         }
}
//|     }
} }
//| };
pub struct EasyDeleter;
//|
//| using easy_unique_ptr = std::unique_ptr<CURL, EasyDeleter>;
// [no-equivalent: alias; the guard type is struct easy_unique_ptr below]
// [deviation: web.004]
impl easy_unique_ptr {
    pub fn new(ptr: *mut CURL) -> Self {
        Self { ptr_: ptr }
    }
    pub fn get(&self) -> *mut CURL {
        self.ptr_
    }
    pub fn release(&mut self) -> *mut CURL {
        std::mem::replace(&mut self.ptr_, std::ptr::null_mut())
    }
}
#[repr(C)]
pub struct easy_unique_ptr {
    ptr_: *mut CURL,
}
impl Drop for easy_unique_ptr {
    fn drop(&mut self) {
        if !self.ptr_.is_null() {
            // SAFETY: ptr_ is owned by this guard and is a live CURL; unique_ptr runs the deleter only on non-null.
            EasyDeleter.operator_call(unsafe { self.ptr_.as_mut() });
        }
    }
}
//|
//| } // namespace curl_helpers
}
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| CURLcode ssl_context_func(CURL* /*curl*/, void* ssl_ctx, void* /*user_data*/)
//| {
//|     auto const cert_store = tr_ssl_get_x509_store(ssl_ctx);
//|     if (cert_store == nullptr)
//|     {
//|         return CURLE_OK;
//|     }
//|
//|     curl_version_info_data const* const curl_ver = curl_version_info(CURLVERSION_NOW);
//|     if (curl_ver->age >= 0 && strncmp(curl_ver->ssl_version, "Schannel", 8) == 0)
//|     {
//|         return CURLE_OK;
//|     }
//|
//|     static auto constexpr SysStoreNames = std::array<LPCWSTR, 2>{
//|         L"CA",
//|         L"ROOT",
//|     };
//|
//|     for (auto& sys_store_name : SysStoreNames)
//|     {
//|         auto* const sys_cert_store = CertOpenSystemStoreW(0, sys_store_name);
//|         if (sys_cert_store == nullptr)
//|         {
//|             continue;
//|         }
//|
//|         PCCERT_CONTEXT sys_cert = nullptr;
//|
//|         while (true)
//|         {
//|             sys_cert = CertFindCertificateInStore(sys_cert_store, X509_ASN_ENCODING, 0, CERT_FIND_ANY, nullptr, sys_cert);
//|             if (sys_cert == nullptr)
//|             {
//|                 break;
//|             }
//|
//|             auto* const cert = tr_x509_cert_new(sys_cert->pbCertEncoded, sys_cert->cbCertEncoded);
//|             if (cert == nullptr)
//|             {
//|                 continue;
//|             }
//|
//|             tr_x509_store_add(cert_store, cert);
//|             tr_x509_cert_free(cert);
//|         }
//|
//|         CertCloseStore(sys_cert_store, 0);
//|     }
//|
//|     return CURLE_OK;
//| }
//| #endif
// [no-equivalent: preprocessor directive]
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| class tr_web::Impl
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit Impl(Mediator& mediator_in)
//|         : mediator{ mediator_in }
//|     {
impl tr_web__Impl {
// [deviation: web.026]
pub fn new(mediator_in: &mut dyn tr_web__Mediator) -> *mut Self {
let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
    curl_verbose: tr_env_key_exists(c"TR_CURL_VERBOSE".as_ptr()),
    curl_ssl_verify: !tr_env_key_exists(c"TR_CURL_SSL_NO_VERIFY".as_ptr()),
    curl_proxy_ssl_verify: !tr_env_key_exists(c"TR_CURL_PROXY_SSL_NO_VERIFY".as_ptr()),
    curl_avoid_http2: tr_web__Impl::check_curl_gh10936() || tr_web__Impl::check_curl_gh6312(),
    // [deviation: web.009]
    // SAFETY: the caller keeps the mediator valid for tr_web's whole lifespan (upstream contract); only the borrow lifetime is erased.
    mediator: unsafe { std::mem::transmute::<&mut dyn tr_web__Mediator, *mut (dyn tr_web__Mediator + 'static)>(mediator_in) },
    curl_ca_bundle: Vec::new(),
    cookie_file: Vec::new(),
    user_agent: Vec::new(),
    // [deviation: web.026]
    curl_thread: Box::into_raw(Box::new(None)),
    // [deviation: web.023]
    curl_thread_id: std::sync::OnceLock::new(),
    deadline_: std::sync::atomic::AtomicI64::new(0),
    // SAFETY: curl_share_init has no preconditions; the handle is owned by the guard.
    curlsh_: curl_helpers::shared_unique_ptr::new(unsafe { curl_share_init() }),
    easy_pool_: std::collections::BTreeMap::new(),
    // [deviation: web.025]
    tasks_mutex_: Box::new(shim::Mutex::new()),
    queued_tasks_cv_: shim::Condvar::new(),
    queued_tasks_: std::collections::LinkedList::new(),
    running_tasks_: std::collections::LinkedList::new(),
    paused_easy_handles: std::collections::BTreeMap::new(),
}));
//|         auto const curl_version_num = get_curl_version();
let curl_version_num = tr_web__Impl::get_curl_version();
//|         if (curl_version_num == 0x080901)
//|         {
if curl_version_num == 0x080901 {
//|             tr_logAddWarn(_("Consider upgrading your curl installation."));
tr_logAddWarn!(__!(b"Consider upgrading your curl installation.").to_vec());
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("curl {curl_version} is prone to SIGPIPE crashes. {details_url}")),
//|                     fmt::arg("curl_version", "8.9.1"),
//|                     fmt::arg("details_url", "https://github.com/transmission/transmission/issues/7035")));
// [deviation: web.005]
tr_logAddWarn!(shim::fmt_runtime(__!(b"curl {curl_version} is prone to SIGPIPE crashes. {details_url}"), &[("curl_version", &B(b"8.9.1")), ("details_url", &B(b"https://github.com/transmission/transmission/issues/7035"))]));
//|         }
}
//|
//|         if (curl_version_num == 0x080B01)
//|         {
if curl_version_num == 0x080B01 {
//|             tr_logAddWarn(_("Consider upgrading your curl installation."));
tr_logAddWarn!(__!(b"Consider upgrading your curl installation.").to_vec());
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(
//|                         _("curl {curl_version} is prone to an eventfd double close vulnerability that might cause SIGABRT "
//|                           "crashes for the transmission-daemon systemd service. {details_url}")),
//|                     fmt::arg("curl_version", "8.11.1"),
//|                     fmt::arg("details_url", "https://curl.se/docs/CVE-2025-0665.html")));
// [deviation: web.006]
tr_logAddWarn!(shim::fmt_runtime(__!(b"curl {curl_version} is prone to an eventfd double close vulnerability that might cause SIGABRT crashes for the transmission-daemon systemd service. {details_url}"), &[("curl_version", &B(b"8.11.1")), ("details_url", &B(b"https://curl.se/docs/CVE-2025-0665.html"))]));
//|         }
}
//|
//|         if (auto bundle = tr_env_get_string("CURL_CA_BUNDLE"); !std::empty(bundle))
//|         {
{
let bundle = tr_env_get_string(b"CURL_CA_BUNDLE", b"");
if !bundle.is_empty() {
//|             curl_ca_bundle = std::move(bundle);
// SAFETY: this_ptr is the box leaked above and nothing else touches it until the constructor returns.
unsafe { (*this_ptr).curl_ca_bundle = bundle; }
//|         }
} }
//|
//|         share_setopt();
// SAFETY: this_ptr is the box leaked above and nothing else touches it until the constructor returns.
unsafe { (*this_ptr).share_setopt(); }
//|
//|         if (curl_ssl_verify)
//|         {
// SAFETY: this_ptr is the box leaked above and nothing else touches it until the constructor returns.
if unsafe { (*this_ptr).curl_ssl_verify } {
//|             auto const* bundle = std::empty(curl_ca_bundle) ? "none" : curl_ca_bundle.c_str();
// [deviation: web.007]
// [deviation: web.022]
// SAFETY: this_ptr is the box leaked above and nothing else touches it until the constructor returns.
let bundle: &[u8] = unsafe { if (*this_ptr).curl_ca_bundle.is_empty() { &b"none"[..] } else { (&(*this_ptr).curl_ca_bundle).as_slice() } };
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("Will verify tracker certs using envvar CURL_CA_BUNDLE: {bundle}")),
//|                     fmt::arg("bundle", bundle)));
// [deviation: web.008]
tr_logAddInfo!(shim::fmt_runtime(__!(b"Will verify tracker certs using envvar CURL_CA_BUNDLE: {bundle}"), &[("bundle", &B(bundle))]));
//|             tr_logAddInfo(_("NB: this only works if you built against libcurl with openssl or gnutls, NOT nss"));
tr_logAddInfo!(__!(b"NB: this only works if you built against libcurl with openssl or gnutls, NOT nss").to_vec());
//|             tr_logAddInfo(_("NB: Invalid certs will appear as 'Could not connect to tracker' like many other errors"));
tr_logAddInfo!(__!(b"NB: Invalid certs will appear as 'Could not connect to tracker' like many other errors").to_vec());
//|         }
}
//|
//|         if (auto const& file = mediator.cookieFile(); file)
//|         {
{
// SAFETY: this_ptr is the box leaked above and the mediator outlives tr_web (upstream contract).
let file = unsafe { (*(*this_ptr).mediator).cookieFile() };
if file.is_some() {
//|             this->cookie_file = *file;
// SAFETY: this_ptr is the box leaked above and nothing else touches it until the constructor returns.
unsafe { (*this_ptr).cookie_file = file.as_ref().unwrap().clone(); }
//|         }
} }
//|
//|         if (auto const& ua = mediator.userAgent(); ua)
//|         {
{
// SAFETY: this_ptr is the box leaked above and the mediator outlives tr_web (upstream contract).
let ua = unsafe { (*(*this_ptr).mediator).userAgent() };
if ua.is_some() {
//|             this->user_agent = *ua;
// SAFETY: this_ptr is the box leaked above and nothing else touches it until the constructor returns.
unsafe { (*this_ptr).user_agent = ua.unwrap().to_vec(); }
//|         }
} }
//|
//|         auto const lock = std::unique_lock{ tasks_mutex_ };
// SAFETY: this_ptr is the box leaked above; the guard is released when the constructor returns, as in upstream.
let lock = unsafe { (*this_ptr).tasks_mutex_.lock() };
//|         curl_thread = std::make_unique<std::thread>(&Impl::curlThreadFunc, this);
// [deviation: web.026]
// SAFETY: this_ptr is the box leaked above; the field is only read, and the cell it points to is never reached by the curl thread.
let curl_thread_cell = unsafe { (*this_ptr).curl_thread };
// the Impl outlives its curl thread, which ~Impl joins; the thread reaches it only through the fields its own comments name
let this_send = SendPtr::new(this_ptr);
// [deviation: web.026]
// SAFETY: curl_thread_cell is the live cell allocated above, owned by this spawner until ~Impl; no Impl field is written after the spawn.
unsafe { *curl_thread_cell = Some(std::thread::spawn(move || {
    let this_ptr = this_send.get();
    // [deviation: web.023]
    // SAFETY: the Impl outlives its curl thread, which ~Impl joins; the id cell is written once, by this thread.
    let _ = unsafe { &(*this_ptr).curl_thread_id }.set(std::thread::current().id());
    // SAFETY: the Impl outlives its curl thread, which ~Impl joins.
    unsafe { tr_web__Impl::curlThreadFunc(this_ptr); }
})); }
//|     }
// [deviation: web.026]
this_ptr
} }
//|
//|     Impl(Impl&&) = delete;
// [no-equivalent: deleted special member]
//|     Impl(Impl const&) = delete;
// [no-equivalent: deleted special member]
//|     Impl& operator=(Impl&&) = delete;
// [no-equivalent: deleted special member]
//|     Impl& operator=(Impl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~Impl()
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this came from Impl::new and is destroyed exactly once, here; no whole-object reference is held while the curl thread runs.
    pub unsafe fn destructor(this: *mut tr_web__Impl) {
//|         startShutdown(0ms);
// SAFETY: this is the live Impl (see the function note above).
unsafe { tr_web__Impl::startShutdown(this, milliseconds(0)) };
//|         curl_thread->join();
// [deviation: web.010]
// SAFETY: curl_thread is the cell allocated by Impl::new; the curl thread never reaches it.
unsafe { (*(*this).curl_thread).take().unwrap().join().unwrap() };
//|     }
// [deviation: web.026]
// SAFETY: the curl thread is joined, so nothing else touches the Impl or the cell; both were leaked by Impl::new and are reclaimed once.
unsafe { drop(Box::from_raw((*this).curl_thread)); drop(Box::from_raw(this)); }
} }
//|
//|     void startShutdown(std::chrono::milliseconds deadline)
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; only individual fields are accessed, shared ones under tasks_mutex_ as upstream.
    pub unsafe fn startShutdown(this: *mut tr_web__Impl, deadline: milliseconds) {
//|         // Set the deadline under the mutex.
//|         // curlThreadFunc() tests the deadline to decide whether to sleep.
//|         // An unsynchronized store could land between that test and the
//|         // sleep and go unnoticed.
//|         {
{
//|             auto const lock = std::unique_lock{ tasks_mutex_ };
// [deviation: web.026]
// SAFETY: the mutex is boxed in the live Impl and only read; the guard does not borrow the whole Impl.
let lock = unsafe { (*this).tasks_mutex_.lock() };
//|             deadline_ = mediator.now() + std::chrono::duration_cast<std::chrono::seconds>(deadline).count();
// SAFETY: the mediator outlives tr_web (upstream contract); deadline_ is an atomic.
unsafe { (*this).deadline_.store((*(*this).mediator).now() + duration_cast::<seconds>(deadline).count(), std::sync::atomic::Ordering::SeqCst) };
//|         }
}
//|         queued_tasks_cv_.notify_one();
// SAFETY: this is the live Impl; the condvar synchronises internally.
unsafe { (*this).queued_tasks_cv_.notify_one() };
//|     }
} }
//|
//|     void fetch(FetchOptions&& options)
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; only individual fields are accessed, shared ones under tasks_mutex_ as upstream.
    pub unsafe fn fetch(this: *mut tr_web__Impl, options: tr_web__FetchOptions) {
//|         auto const lock = std::unique_lock{ tasks_mutex_ };
// [deviation: web.011]
// SAFETY: the mutex is boxed in the live Impl and only read.
let mutex: *const shim::Mutex = unsafe { &*(*this).tasks_mutex_ };
// [deviation: web.028]
// BUG-15a (NW-B3): the mediator values are read here, before tasks_mutex_ is taken (the mediator may take the session lock; is_idle takes tasks_mutex_ under it)
// SAFETY: the mediator outlives tr_web (upstream contract).
let (proxy_snap, v4_snap, v6_snap) = unsafe { ((*(*this).mediator).proxyUrl(), (*(*this).mediator).bind_address_V4(), (*(*this).mediator).bind_address_V6()) };
// SAFETY: mutex is the boxed mutex of the Impl, which has a stable address and outlives the guard; the guard does not borrow the Impl.
let lock = unsafe { (*mutex).lock() };
//|
//|         if (deadline_exists()) // no new tasks once shutdown has begun
//|         {
// SAFETY: this is the live Impl (see the function note above).
if unsafe { tr_web__Impl::deadline_exists(this) } {
//|             return;
return;
//|         }
}
//|
//|         queued_tasks_.emplace_back(*this, std::move(options));
// SAFETY: this is the live Impl and tasks_mutex_ is held.
let mut task = unsafe { tr_web__Impl__Task::new(this, options) };
task.proxy_url_ = proxy_snap;
task.bind_v4_ = v4_snap;
task.bind_v6_ = v6_snap;
// [deviation: web.027]
// BUG-40 (NW-B2): a task without an easy handle (URL that does not parse, or curl_easy_init failed) can never be driven by libcurl; it completes at once with status 0 and did_connect false, outside tasks_mutex_ (the done function may call fetch)
if task.easy().is_null() {
drop(lock);
task.done();
return;
}
// SAFETY: this is the live Impl and tasks_mutex_ is held, which guards queued_tasks_.
unsafe { (*this).queued_tasks_.push_back(task) };
//|         queued_tasks_cv_.notify_one();
// SAFETY: this is the live Impl; the condvar synchronises internally.
unsafe { (*this).queued_tasks_cv_.notify_one() };
//|     }
} }
//|
//|     [[nodiscard]] bool is_idle() const noexcept
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; only the two list fields are read, under tasks_mutex_ (BUG-15a, UB-web-002).
    pub unsafe fn is_idle(this: *const tr_web__Impl) -> bool {
//|         return std::empty(queued_tasks_) && std::empty(running_tasks_);
// [deviation: web.028]
// [upstream-bug: UB-web-002] fixed here (BUG-15a): the lists are read under tasks_mutex_
// SAFETY: this is the live Impl (see the function note above); tasks_mutex_ is boxed in it and the guard lives only for this read.
let _lock = unsafe { (*this).tasks_mutex_.lock() };
// SAFETY: as above, and tasks_mutex_ is held.
return unsafe { tr_web__Impl::is_idle_locked(this) };
//|     }
} }
impl tr_web__Impl {
    // The body of is_idle for callers that already hold tasks_mutex_ (the mutex is not recursive).
    // SAFETY: this is the live Impl and the caller holds tasks_mutex_.
    pub unsafe fn is_idle_locked(this: *const tr_web__Impl) -> bool {
        // SAFETY: this is the live Impl and tasks_mutex_ is held.
        unsafe { (*this).queued_tasks_.is_empty() && (*this).running_tasks_.is_empty() }
    }
}
//|
//|     class Task
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         Task(tr_web::Impl& impl_in, tr_web::FetchOptions&& options_in)
//|             : impl{ impl_in }
//|             , options_{ std::move(options_in) }
//|         {
impl tr_web__Impl__Task {
// [deviation: web.026]
// SAFETY: impl_in is the live Impl constructing this task; only individual fields are accessed through it.
pub unsafe fn new(impl_in: *mut tr_web__Impl, options_in: tr_web__FetchOptions) -> Self {
let mut this = Self { r#impl: impl_in, response: tr_web__FetchResponse::new(), options_: options_in, easy_: std::ptr::null_mut(), proxy_url_: None, bind_v4_: None, bind_v6_: None };
//|             auto const parsed = tr_urlParse(options_.url);
let parsed = tr_urlParse(&this.options_.url);
//|             easy_ = parsed ? impl.get_easy(parsed->host) : nullptr;
if parsed.is_some() {
    // SAFETY: impl is the live Impl constructing this task; the host view points into options_.url, which this task owns.
    this.easy_ = unsafe { tr_web__Impl::get_easy(this.r#impl, &*parsed.as_ref().unwrap().host) };
} else {
    this.easy_ = std::ptr::null_mut();
}
//|
//|             response.user_data = options_.done_func_user_data;
//|
//|             if (options_.range)
//|             {
if this.options_.range.is_some() {
//|                 // preallocate the response body buffer
//|                 auto const& [first, last] = *options_.range;
let (first, last) = *this.options_.range.as_ref().unwrap();
//|                 response.body.reserve(last + 1U - first);
this.response.body.reserve(last.wrapping_add(1).wrapping_sub(first) as usize);
//|             }
}
//|         }
this
} }
//|
//|         // Some of the curl_easy_setopt() args took a pointer to this task.
//|         // Disable moving so that we don't accidentally invalidate those pointers.
//|         Task(Task&&) = delete;
// [no-equivalent: deleted special member]
//|         Task(Task const&) = delete;
// [no-equivalent: deleted special member]
//|         Task& operator=(Task&&) = delete;
// [no-equivalent: deleted special member]
//|         Task& operator=(Task const&) = delete;
// [no-equivalent: deleted special member]
//|
//|         ~Task()
//|         {
impl Drop for tr_web__Impl__Task {
    fn drop(&mut self) {
//|             easy_dispose(easy_);
self.easy_dispose(self.easy_);
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto* easy() const
//|         {
impl tr_web__Impl__Task {
    pub fn easy(&self) -> *mut CURL {
//|             return easy_;
return self.easy_;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto const& speedLimitTag() const
//|         {
impl tr_web__Impl__Task {
    pub fn speedLimitTag(&self) -> &Option<i32> {
//|             return options_.speed_limit_tag;
return &self.options_.speed_limit_tag;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto const& url() const
//|         {
impl tr_web__Impl__Task {
    pub fn url(&self) -> &Vec<u8> {
//|             return options_.url;
return &self.options_.url;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto const& range() const
//|         {
impl tr_web__Impl__Task {
    pub fn range(&self) -> &Option<(u64, u64)> {
//|             return options_.range;
return &self.options_.range;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto const& cookies() const
//|         {
impl tr_web__Impl__Task {
    pub fn cookies(&self) -> &Option<Vec<u8>> {
//|             return options_.cookies;
return &self.options_.cookies;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto const& sndbuf() const
//|         {
impl tr_web__Impl__Task {
    pub fn sndbuf(&self) -> &Option<i32> {
//|             return options_.sndbuf;
return &self.options_.sndbuf;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto const& rcvbuf() const
//|         {
impl tr_web__Impl__Task {
    pub fn rcvbuf(&self) -> &Option<i32> {
//|             return options_.rcvbuf;
return &self.options_.rcvbuf;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto const& timeoutSecs() const
//|         {
impl tr_web__Impl__Task {
    pub fn timeoutSecs(&self) -> &seconds {
//|             return options_.timeout_secs;
return &self.options_.timeout_secs;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto ipProtocol() const
//|         {
impl tr_web__Impl__Task {
    pub fn ipProtocol(&self) -> i32 {
//|             switch (options_.ip_proto)
//|             {
match self.options_.ip_proto {
//|             case FetchOptions::IPProtocol::V4:
//|                 return CURL_IPRESOLVE_V4;
tr_web__FetchOptions__IPProtocol::V4 => {
    return CURL_IPRESOLVE_V4 as i32;
}
//|             case FetchOptions::IPProtocol::V6:
//|                 return CURL_IPRESOLVE_V6;
tr_web__FetchOptions__IPProtocol::V6 => {
    return CURL_IPRESOLVE_V6 as i32;
}
//|             default:
//|                 return CURL_IPRESOLVE_WHATEVER;
_ => {
    return CURL_IPRESOLVE_WHATEVER as i32;
}
//|             }
}
//|         }
} }
//|
//|         [[nodiscard]] auto bind_address() const
//|         {
impl tr_web__Impl__Task {
    pub fn bind_address(&self) -> Option<Vec<u8>> {
//|             switch (options_.ip_proto)
//|             {
match self.options_.ip_proto {
//|             case FetchOptions::IPProtocol::V4:
//|                 return impl.mediator.bind_address_V4();
tr_web__FetchOptions__IPProtocol::V4 => {
    // SAFETY: the mediator outlives tr_web (upstream contract).
    return self.bind_v4_.clone();
}
//|             case FetchOptions::IPProtocol::V6:
//|                 return impl.mediator.bind_address_V6();
tr_web__FetchOptions__IPProtocol::V6 => {
    // SAFETY: the mediator outlives tr_web (upstream contract).
    return self.bind_v6_.clone();
}
//|             default:
//|                 auto ip = impl.mediator.bind_address_V4();
_ => {
    // SAFETY: the mediator outlives tr_web (upstream contract).
    let mut ip = self.bind_v4_.clone();
//|                 if (ip == std::nullopt)
//|                 {
if ip.is_none() {
//|                     ip = impl.mediator.bind_address_V6();
ip = self.bind_v6_.clone();
//|                 }
}
//|
//|                 return ip;
return ip;
}
//|             }
}
//|         }
} }
//|
//|         void add_data(void const* data, size_t const n_bytes)
//|         {
impl tr_web__Impl__Task {
    pub fn add_data(&mut self, data: *const std::ffi::c_void, n_bytes: usize) {
//|             response.body.append(static_cast<char const*>(data), n_bytes);
// SAFETY: curl hands us n_bytes readable bytes at data.
self.response.body.extend_from_slice(unsafe { slice_from_raw_parts(data as *const u8, n_bytes) });
//|             tr_logAddTrace(fmt::format("wrote {} bytes to task {}'s buffer", n_bytes, fmt::ptr(this)));
// [deviation: web.013]
tr_logAddTrace!(bformat!("wrote {} bytes to task {:p}'s buffer", n_bytes, self as *const Self));
//|
//|             if (options_.on_data_received)
//|             {
if self.options_.on_data_received.is_some() {
//|                 options_.on_data_received(n_bytes);
(self.options_.on_data_received.as_mut().unwrap())(n_bytes);
//|             }
}
//|         }
} }
//|
//|         void done()
//|         {
impl tr_web__Impl__Task {
    pub fn done(&mut self) {
//|             if (!options_.done_func)
//|             {
if self.options_.done_func.is_none() {
//|                 return;
return;
//|             }
}
//|
//|             impl.mediator.run(std::move(options_.done_func), std::move(this->response));
// SAFETY: the mediator outlives tr_web (upstream contract).
unsafe { (*(*self.r#impl).mediator).run(std::mem::take(&mut self.options_.done_func).unwrap(), std::mem::take(&mut self.response)); }
//|             options_.done_func = {};
self.options_.done_func = None;
//|         }
} }
//|
//|         [[nodiscard]] bool operator==(Task const& that) const noexcept
//|         {
impl tr_web__Impl__Task {
    pub fn operator_eq(&self, that: &tr_web__Impl__Task) -> bool {
//|             return easy() == that.easy();
return self.easy() == that.easy();
//|         }
} }
//|
//|         tr_web::Impl& impl;
// [no-equivalent: field; see struct tr_web__Impl__Task below]
//|         tr_web::FetchResponse response;
// [no-equivalent: field; see struct tr_web__Impl__Task below]
//|
//|     private:
// [no-equivalent: access specifier]
//|         void easy_dispose(CURL* easy)
//|         {
impl tr_web__Impl__Task {
    fn easy_dispose(&mut self, easy: *mut CURL) {
//|             if (easy == nullptr)
//|             {
if easy.is_null() {
//|                 return;
return;
//|             }
}
//|
//|             impl.paused_easy_handles.erase(easy_);
// SAFETY: impl is the Impl that owns this task and outlives it.
unsafe { (*self.r#impl).paused_easy_handles.remove(&self.easy_); }
//|
//|             if (auto const url = tr_urlParse(options_.url); url)
//|             {
{
let url = tr_urlParse(&self.options_.url);
if url.is_some() {
//|                 curl_easy_reset(easy);
// SAFETY: easy is the live easy handle this task owns; libcurl contract.
unsafe { curl_easy_reset(easy) };
//|                 impl.easy_pool_[std::string{ url->host }].emplace(easy);
// SAFETY: impl is the Impl that owns this task and outlives it; the host view points into options_.url.
unsafe { (*self.r#impl).easy_pool_.entry((&*url.as_ref().unwrap().host).to_vec()).or_default().push(curl_helpers::easy_unique_ptr::new(easy)); }
//|             }
//|             else
//|             {
} else {
//|                 curl_easy_cleanup(easy);
// SAFETY: easy is the live easy handle this task owns; libcurl contract.
unsafe { curl_easy_cleanup(easy) };
//|             }
} }
//|         }
} }
//|
//|         tr_web::FetchOptions options_;
// [no-equivalent: field; see struct tr_web__Impl__Task below]
//|
//|         CURL* easy_;
// [no-equivalent: field; see struct tr_web__Impl__Task below]
//|     };
#[repr(C)]
pub struct tr_web__Impl__Task {
    pub r#impl: *mut tr_web__Impl,
    pub response: tr_web__FetchResponse,
    options_: tr_web__FetchOptions,
    easy_: *mut CURL,
    // [deviation: web.028]
    // BUG-15a (NW-B3): proxy and bind addresses, read from the mediator by `fetch` on the caller's thread, so that the curl thread never calls into the session for them
    proxy_url_: Option<Vec<u8>>,
    bind_v4_: Option<Vec<u8>>,
    bind_v6_: Option<Vec<u8>>,
}
//|
//|     [[nodiscard]] static unsigned int get_curl_version() noexcept
//|     {
impl tr_web__Impl {
    pub fn get_curl_version() -> u32 {
//|         static auto const ver = curl_version_info(CURLVERSION_NOW)->version_num;
// [deviation: web.021]
const CURLVERSION_NOW: CURLversion = CURLVERSION_ELEVENTH;
// SAFETY: curl_version_info returns a pointer to static data valid for the program's lifetime; libcurl contract.
static ver: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| unsafe { (*curl_version_info(CURLVERSION_NOW)).version_num });
//|         return ver;
return *ver;
//|     }
} }
//|
//|     // https://github.com/curl/curl/issues/10936
//|     [[nodiscard]] static bool check_curl_gh10936() noexcept
//|     {
impl tr_web__Impl {
    pub fn check_curl_gh10936() -> bool {
//|         static bool const in_range = 0x075700 /* 7.87.0 */ <= get_curl_version() && get_curl_version() <= 0x080500 /* 8.5.0 */;
static in_range: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| 0x075700 <= tr_web__Impl::get_curl_version() && tr_web__Impl::get_curl_version() <= 0x080500);
//|         return in_range;
return *in_range;
//|     }
} }
//|
//|     // https://github.com/curl/curl/issues/6312
//|     [[nodiscard]] static bool check_curl_gh6312() noexcept
//|     {
impl tr_web__Impl {
    pub fn check_curl_gh6312() -> bool {
//|         static bool const in_range = 0x074700 /* 7.71.0 */ <= get_curl_version() && get_curl_version() <= 0x074a00 /* 7.74.0 */;
static in_range: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| 0x074700 <= tr_web__Impl::get_curl_version() && tr_web__Impl::get_curl_version() <= 0x074a00);
//|         return in_range;
return *in_range;
//|     }
} }
//|
//|     static auto constexpr BandwidthPauseMsec = long{ 500 };
impl tr_web__Impl {
    pub const BandwidthPauseMsec: i64 = 500;
}
//|     static auto constexpr DnsCacheTimeoutSecs = long{ 60 * 60 };
impl tr_web__Impl {
    pub const DnsCacheTimeoutSecs: i64 = 60 * 60;
}
//|     static auto constexpr MaxRedirects = long{ 10 };
impl tr_web__Impl {
    pub const MaxRedirects: i64 = 10;
}
//|
//|     bool const curl_verbose = tr_env_key_exists("TR_CURL_VERBOSE");
// [no-equivalent: field; see struct tr_web__Impl below]
//|     bool const curl_ssl_verify = !tr_env_key_exists("TR_CURL_SSL_NO_VERIFY");
// [no-equivalent: field; see struct tr_web__Impl below]
//|     bool const curl_proxy_ssl_verify = !tr_env_key_exists("TR_CURL_PROXY_SSL_NO_VERIFY");
// [no-equivalent: field; see struct tr_web__Impl below]
//|     bool const curl_avoid_http2 = check_curl_gh10936() || check_curl_gh6312(); // both related to curl http2 bugs
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     Mediator& mediator;
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     std::string curl_ca_bundle;
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     std::string cookie_file;
// [no-equivalent: field; see struct tr_web__Impl below]
//|     std::string user_agent;
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     std::unique_ptr<std::thread> curl_thread;
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     // if unset: steady-state, all is good
//|     // if set: do not accept new tasks
//|     // if set and deadline reached: kill all remaining tasks
//|     std::atomic<time_t> deadline_ = {}; // NOLINT(readability-redundant-member-init)
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     [[nodiscard]] auto deadline() const
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; deadline_ is an atomic.
    pub unsafe fn deadline(this: *const tr_web__Impl) -> i64 {
//|         return deadline_.load();
return (*this).deadline_.load(std::sync::atomic::Ordering::SeqCst);
//|     }
} }
//|
//|     [[nodiscard]] bool deadline_exists() const
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; deadline_ is an atomic.
    pub unsafe fn deadline_exists(this: *const tr_web__Impl) -> bool {
//|         return deadline() != time_t{};
return tr_web__Impl::deadline(this) != 0i64;
//|     }
} }
//|
//|     [[nodiscard]] bool deadline_reached() const
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; deadline_ is an atomic and mediator is only read.
    pub unsafe fn deadline_reached(this: *const tr_web__Impl) -> bool {
//|         return deadline_exists() && deadline() <= mediator.now();
// SAFETY: the mediator outlives tr_web (upstream contract).
return tr_web__Impl::deadline_exists(this) && tr_web__Impl::deadline(this) <= unsafe { (*(*this).mediator).now() };
//|     }
} }
//|
//|     [[nodiscard]] CURL* get_easy(std::string_view host)
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; only the easy_pool_ field is accessed.
    pub unsafe fn get_easy(this: *mut tr_web__Impl, host: &[u8]) -> *mut CURL {
//|         CURL* easy = nullptr;
let mut easy: *mut CURL = std::ptr::null_mut();
//|
//|         if (auto iter = easy_pool_.find(host); iter != std::end(easy_pool_) && !std::empty(iter->second))
//|         {
{
let mut iter = (*this).easy_pool_.get_mut(host);
if iter.is_some() && !iter.as_ref().unwrap().is_empty() {
//|             easy = iter->second.top().release();
easy = iter.as_mut().unwrap().last_mut().unwrap().release();
//|             iter->second.pop();
iter.as_mut().unwrap().pop();
//|         }
} }
//|
//|         if (easy == nullptr)
//|         {
if easy.is_null() {
//|             easy = curl_easy_init();
// SAFETY: curl_easy_init has no preconditions.
easy = unsafe { curl_easy_init() };
//|         }
}
//|
//|         return easy;
return easy;
//|     }
} }
//|
//|     static size_t onDataReceived(void* data, size_t size, size_t nmemb, void* vtask)
//|     {
impl tr_web__Impl {
// SAFETY: libcurl calls this write callback with its own arguments and the task pointer registered as CURLOPT_WRITEDATA.
pub unsafe extern "C" fn onDataReceived(data: *mut std::ffi::c_void, size: usize, nmemb: usize, vtask: *mut std::ffi::c_void) -> usize {
//|         size_t const bytes_used = size * nmemb;
let bytes_used: usize = size.wrapping_mul(nmemb);
//|         auto* task = static_cast<Task*>(vtask);
let task = vtask as *mut tr_web__Impl__Task;
//|         TR_ASSERT(std::this_thread::get_id() == task->impl.curl_thread->get_id());
// SAFETY: task is the live task registered as CURLOPT_WRITEDATA; its Impl outlives the callback.
let impl_tid = unsafe { (*(*task).r#impl).curl_thread_id.get().copied().unwrap() };
TR_ASSERT!(std::thread::current().id() == impl_tid);
//|
//|         if (auto const range = task->range())
//|         {
{
// SAFETY: task is the live task of this callback.
let range = unsafe { *(*task).range() };
if range.is_some() {
//|             // https://curl.se/libcurl/c/CURLINFO_RESPONSE_CODE.html
//|             // "The stored value will be zero if no server response code has been received"
//|             static auto constexpr NoResponseCode = 0L;
const NoResponseCode: i64 = 0;
//|             static auto constexpr PartialContentResponseCode = 206L;
const PartialContentResponseCode: i64 = 206;
//|
//|             // Test for webservers that don't support partial-content, see GH #4595
//|             auto code = long{};
let mut code: i64 = 0;
//|             (void)curl_easy_getinfo(task->easy(), CURLINFO_RESPONSE_CODE, &code);
// SAFETY: the easy handle of the live task is valid and code is a live long out parameter; libcurl contract.
let _ = unsafe { curl_easy_getinfo((*task).easy(), CURLINFO_RESPONSE_CODE, &mut code as *mut i64) };
//|             if (code != NoResponseCode && code != PartialContentResponseCode)
//|             {
if code != NoResponseCode && code != PartialContentResponseCode {
//|                 tr_logAddWarn(
//|                     fmt::format(
//|                         fmt::runtime(
//|                             _("Couldn't fetch '{url}': expected HTTP response code {expected_code}, got {actual_code}")),
//|                         fmt::arg("url", task->url()),
//|                         fmt::arg("expected_code", PartialContentResponseCode),
//|                         fmt::arg("actual_code", code)));
// [deviation: web.014]
// SAFETY: task is the live task of this callback; its URL is only read here.
let task_url: &Vec<u8> = unsafe { (*task).url() };
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't fetch '{url}': expected HTTP response code {expected_code}, got {actual_code}"), &[("url", &B(task_url)), ("expected_code", &PartialContentResponseCode), ("actual_code", &code)]));
//|
//|                 // Tell curl to error out. Returning anything that's not
//|                 // `bytes_used` signals an error and causes the transfer
//|                 // to be aborted w/CURLE_WRITE_ERROR.
//|                 return bytes_used + 1;
return bytes_used.wrapping_add(1);
//|             }
}
//|         }
} }
//|
//|         if (auto const& tag = task->speedLimitTag(); tag)
//|         {
{
// SAFETY: task is the live task of this callback; the tag is copied out before use.
let tag = unsafe { *(*task).speedLimitTag() };
if tag.is_some() {
//|             // If this is more bandwidth than is allocated for this tag,
//|             // then pause the torrent for a tick. curl will deliver `data`
//|             // again when the transfer is unpaused.
//|             if (task->impl.mediator.clamp(*tag, bytes_used) < bytes_used)
//|             {
// SAFETY: task and its Impl are live; the mediator outlives tr_web (upstream contract).
let clamped = unsafe { (*(*(*task).r#impl).mediator).clamp(tag.unwrap(), bytes_used) };
if clamped < bytes_used {
//|                 task->impl.paused_easy_handles.emplace(task->easy(), tr_time_msec());
// SAFETY: task and its Impl are live; this callback runs on the curl thread, which owns the paused map.
let paused = unsafe { &mut (*(*task).r#impl).paused_easy_handles };
// SAFETY: task is the live task of this callback.
let easy = unsafe { (*task).easy() };
if !paused.contains_key(&easy) {
    paused.insert(easy, tr_time_msec());
}
//|                 return CURL_WRITEFUNC_PAUSE;
return CURL_WRITEFUNC_PAUSE as usize;
//|             }
}
//|         }
} }
//|
//|         task->add_data(data, bytes_used);
// SAFETY: task is the live task of this callback; add_data reads bytes_used bytes from data as libcurl promised.
unsafe { (*task).add_data(data, bytes_used) };
//|         return bytes_used;
return bytes_used;
//|     }
} }
//|
//|     static int onSocketCreated(void* vtask, curl_socket_t fd, curlsocktype /*purpose*/)
//|     {
impl tr_web__Impl {
// [deviation: web.015]
// SAFETY: libcurl calls this sockopt callback with the task pointer registered as CURLOPT_SOCKOPTDATA.
pub unsafe extern "C" fn onSocketCreated(vtask: *mut std::ffi::c_void, fd: curl_socket_t, _: std::ffi::c_uint) -> i32 {
//|         auto const* const task = static_cast<Task const*>(vtask);
let task = vtask as *const tr_web__Impl__Task;
//|         TR_ASSERT(std::this_thread::get_id() == task->impl.curl_thread->get_id());
// SAFETY: task is the live task registered as CURLOPT_SOCKOPTDATA; its Impl outlives the callback.
let impl_tid = unsafe { (*(*task).r#impl).curl_thread_id.get().copied().unwrap() };
TR_ASSERT!(std::thread::current().id() == impl_tid);
//|
//|         // Ignore the sockopt() return values -- these are suggestions
//|         // rather than hard requirements & it's OK for them to fail
//|
//|         if (auto const& buf = task->sndbuf(); buf)
//|         {
{
// SAFETY: task is the live task of this callback; the option value is only read here.
let buf = unsafe { (*task).sndbuf() };
if buf.is_some() {
//|             (void)setsockopt(fd, SOL_SOCKET, SO_SNDBUF, reinterpret_cast<char const*>(&*buf), sizeof(*buf));
// SAFETY: fd is the socket libcurl just created and buf points to the live option value of this task.
let _ = unsafe { libc::setsockopt(fd, libc::SOL_SOCKET, libc::SO_SNDBUF, buf.as_ref().unwrap() as *const i32 as *const std::ffi::c_void, std::mem::size_of::<i32>() as libc::socklen_t) };
//|         }
} }
//|         if (auto const& buf = task->rcvbuf(); buf)
//|         {
{
// SAFETY: task is the live task of this callback; the option value is only read here.
let buf = unsafe { (*task).rcvbuf() };
if buf.is_some() {
//|             (void)setsockopt(fd, SOL_SOCKET, SO_RCVBUF, reinterpret_cast<char const*>(&*buf), sizeof(*buf));
// SAFETY: fd is the socket libcurl just created and buf points to the live option value of this task.
let _ = unsafe { libc::setsockopt(fd, libc::SOL_SOCKET, libc::SO_RCVBUF, buf.as_ref().unwrap() as *const i32 as *const std::ffi::c_void, std::mem::size_of::<i32>() as libc::socklen_t) };
//|         }
} }
//|
//|         // return nonzero if this function encountered an error
//|         return 0;
return 0;
//|     }
} }
//|
//|     void initEasy(Task& task)
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl, used on the curl thread; only individual fields are accessed, all written before the thread was spawned.
    pub unsafe fn initEasy(this: *mut tr_web__Impl, task: &mut tr_web__Impl__Task) {
//|         TR_ASSERT(std::this_thread::get_id() == curl_thread->get_id());
TR_ASSERT!(std::thread::current().id() == (*this).curl_thread_id.get().copied().unwrap());
//|         auto* const e = task.easy();
let e = task.easy();
//|
//|         (void)curl_easy_setopt(e, CURLOPT_SHARE, shared());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_SHARE, tr_web__Impl::shared(this)) };
//|         (void)curl_easy_setopt(e, CURLOPT_DNS_CACHE_TIMEOUT, DnsCacheTimeoutSecs);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_DNS_CACHE_TIMEOUT, tr_web__Impl::DnsCacheTimeoutSecs) };
//|         (void)curl_easy_setopt(e, CURLOPT_AUTOREFERER, 1L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_AUTOREFERER, 1i64) };
//|         (void)curl_easy_setopt(e, CURLOPT_ACCEPT_ENCODING, "");
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_ACCEPT_ENCODING, c"".as_ptr()) };
//|         (void)curl_easy_setopt(e, CURLOPT_FOLLOWLOCATION, 1L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_FOLLOWLOCATION, 1i64) };
//|         (void)curl_easy_setopt(e, CURLOPT_MAXREDIRS, MaxRedirects);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_MAXREDIRS, tr_web__Impl::MaxRedirects) };
//|         (void)curl_easy_setopt(e, CURLOPT_NOSIGNAL, 1L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_NOSIGNAL, 1i64) };
//|         (void)curl_easy_setopt(e, CURLOPT_PRIVATE, &task);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_PRIVATE, &mut *task as *mut tr_web__Impl__Task as *mut std::ffi::c_void) };
//|         (void)curl_easy_setopt(e, CURLOPT_IPRESOLVE, task.ipProtocol());
// [upstream-bug: UB-web-001]
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_IPRESOLVE, task.ipProtocol() as i64) };
//|         (void)curl_easy_setopt(e, CURLOPT_SOCKOPTFUNCTION, onSocketCreated);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_SOCKOPTFUNCTION, tr_web__Impl::onSocketCreated as unsafe extern "C" fn(*mut std::ffi::c_void, curl_socket_t, std::ffi::c_uint) -> i32) };
//|         (void)curl_easy_setopt(e, CURLOPT_SOCKOPTDATA, &task);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_SOCKOPTDATA, &mut *task as *mut tr_web__Impl__Task as *mut std::ffi::c_void) };
//|
//|         if (!curl_ssl_verify)
//|         {
if !(*this).curl_ssl_verify {
//|             (void)curl_easy_setopt(e, CURLOPT_CAINFO, nullptr);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_CAINFO, std::ptr::null::<std::ffi::c_char>()) };
//|             (void)curl_easy_setopt(e, CURLOPT_CAPATH, nullptr);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_CAPATH, std::ptr::null::<std::ffi::c_char>()) };
//| #if LIBCURL_VERSION_NUM >= 0x073400 /* 7.52.0 */
// [no-equivalent: preprocessor directive]
//|             (void)curl_easy_setopt(e, CURLOPT_SSL_VERIFYHOST, 0L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_SSL_VERIFYHOST, 0i64) };
//|             (void)curl_easy_setopt(e, CURLOPT_SSL_VERIFYPEER, 0L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_SSL_VERIFYPEER, 0i64) };
//| #endif
// [no-equivalent: preprocessor directive]
//|         }
//|         else if (!std::empty(curl_ca_bundle))
//|         {
} else if !(*this).curl_ca_bundle.is_empty() {
//|             (void)curl_easy_setopt(e, CURLOPT_CAINFO, curl_ca_bundle.c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_CAINFO, shim::c_str(&(*this).curl_ca_bundle).as_ptr()) };
//|         }
//|         else
//|         {
} else {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|             (void)curl_easy_setopt(e, CURLOPT_SSL_CTX_FUNCTION, ssl_context_func);
//| #endif
// [no-equivalent: preprocessor directive]
//|         }
}
//|
//|         if (!curl_proxy_ssl_verify)
//|         {
if !(*this).curl_proxy_ssl_verify {
//| #if LIBCURL_VERSION_NUM >= 0x073400 /* 7.52.0 */
// [no-equivalent: preprocessor directive]
//|             (void)curl_easy_setopt(e, CURLOPT_PROXY_SSL_VERIFYHOST, 0L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_PROXY_SSL_VERIFYHOST, 0i64) };
//|             (void)curl_easy_setopt(e, CURLOPT_PROXY_SSL_VERIFYPEER, 0L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_PROXY_SSL_VERIFYPEER, 0i64) };
//| #endif
// [no-equivalent: preprocessor directive]
//|         }
//|         else if (!std::empty(curl_ca_bundle))
//|         {
} else if !(*this).curl_ca_bundle.is_empty() {
//| #if LIBCURL_VERSION_NUM >= 0x073400 /* 7.52.0 */
// [no-equivalent: preprocessor directive]
//|             (void)curl_easy_setopt(e, CURLOPT_PROXY_CAINFO, curl_ca_bundle.c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_PROXY_CAINFO, shim::c_str(&(*this).curl_ca_bundle).as_ptr()) };
//| #endif
// [no-equivalent: preprocessor directive]
//|         }
}
//|
//|         if (auto const& ua = user_agent; !std::empty(ua))
//|         {
{
let ua = &(*this).user_agent;
if !ua.is_empty() {
//|             (void)curl_easy_setopt(e, CURLOPT_USERAGENT, ua.c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_USERAGENT, shim::c_str(ua).as_ptr()) };
//|         }
} }
//|
//|         (void)curl_easy_setopt(e, CURLOPT_TIMEOUT, static_cast<long>(task.timeoutSecs().count()));
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_TIMEOUT, task.timeoutSecs().count() as i64) };
//|         (void)curl_easy_setopt(e, CURLOPT_URL, task.url().c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_URL, shim::c_str(task.url()).as_ptr()) };
//|         (void)curl_easy_setopt(e, CURLOPT_VERBOSE, curl_verbose ? 1L : 0L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_VERBOSE, if (*this).curl_verbose { 1i64 } else { 0i64 }) };
//|         (void)curl_easy_setopt(e, CURLOPT_WRITEDATA, &task);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_WRITEDATA, &mut *task as *mut tr_web__Impl__Task as *mut std::ffi::c_void) };
//|         (void)curl_easy_setopt(e, CURLOPT_WRITEFUNCTION, &tr_web::Impl::onDataReceived);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_WRITEFUNCTION, tr_web__Impl::onDataReceived as unsafe extern "C" fn(*mut std::ffi::c_void, usize, usize, *mut std::ffi::c_void) -> usize) };
//|
//|         if (auto const addrstr = task.bind_address(); addrstr)
//|         {
{
let addrstr = task.bind_address();
if addrstr.is_some() {
//|             (void)curl_easy_setopt(e, CURLOPT_INTERFACE, addrstr->c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_INTERFACE, shim::c_str(addrstr.as_ref().unwrap()).as_ptr()) };
//|         }
} }
//|
//|         if (auto const& cookies = task.cookies(); cookies)
//|         {
{
let cookies = task.cookies();
if cookies.is_some() {
//|             (void)curl_easy_setopt(e, CURLOPT_COOKIE, cookies->c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_COOKIE, shim::c_str(cookies.as_ref().unwrap()).as_ptr()) };
//|         }
} }
//|
//|         if (auto const& file = cookie_file; !std::empty(file))
//|         {
{
let file = &(*this).cookie_file;
if !file.is_empty() {
//|             (void)curl_easy_setopt(e, CURLOPT_COOKIEFILE, file.c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_COOKIEFILE, shim::c_str(file).as_ptr()) };
//|         }
} }
//|
//|         if (auto const& proxy_url = mediator.proxyUrl(); proxy_url)
//|         {
{
// [deviation: web.028]
// BUG-15a (NW-B3): the proxy URL was snapshotted by fetch
let proxy_url = task.proxy_url_.clone();
if proxy_url.is_some() {
//|             (void)curl_easy_setopt(e, CURLOPT_PROXY, proxy_url->c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_PROXY, shim::c_str(proxy_url.as_ref().unwrap()).as_ptr()) };
//|         }
//|         else
//|         {
} else {
//|             (void)curl_easy_setopt(e, CURLOPT_PROXY, nullptr);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_PROXY, std::ptr::null::<std::ffi::c_char>()) };
//|         }
} }
//|
//|         if (auto const& range = task.range())
//|         {
{
let range = task.range();
if range.is_some() {
//|             // don't bother asking the server to compress webseed fragments
//|             (void)curl_easy_setopt(e, CURLOPT_ACCEPT_ENCODING, "identity");
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_ACCEPT_ENCODING, c"identity".as_ptr()) };
//|             (void)curl_easy_setopt(e, CURLOPT_HTTP_CONTENT_DECODING, 0L);
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_HTTP_CONTENT_DECODING, 0i64) };
//|
//|             // set the range request
//|             auto const& [first, last] = *range;
let (first, last) = *range.as_ref().unwrap();
//|             auto const str = fmt::format("{:d}-{:d}", first, last);
// [deviation: web.016]
let str = bformat!("{}-{}", first, last);
//|             (void)curl_easy_setopt(e, CURLOPT_RANGE, str.c_str());
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_RANGE, shim::c_str(&str).as_ptr()) };
//|         }
} }
//|
//|         if (curl_avoid_http2)
//|         {
if (*this).curl_avoid_http2 {
//|             (void)curl_easy_setopt(e, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_1_1);
// [upstream-bug: UB-web-001]
// SAFETY: e is the live easy handle of this task and the value has the type libcurl reads for this option.
let _ = unsafe { curl_easy_setopt(e, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_1_1 as i64) };
//|         }
}
//|     }
} }
//|
//|     void resumePausedTasks()
//|     {
impl tr_web__Impl {
// [deviation: web.024]
// SAFETY: this is the live Impl and is only used on the curl thread; no reference into the Impl is kept across curl_easy_pause.
    pub unsafe fn resumePausedTasks(this: *mut tr_web__Impl) {
//|         TR_ASSERT(std::this_thread::get_id() == curl_thread->get_id());
// SAFETY: this is the live Impl on the curl thread.
let impl_tid = unsafe { (*this).curl_thread_id.get().copied().unwrap() };
TR_ASSERT!(std::thread::current().id() == impl_tid);
//|
//|         auto& paused = paused_easy_handles;
// [no-equivalent: alias of paused_easy_handles; each use reads (*this).paused_easy_handles]
//|         if (std::empty(paused))
//|         {
// SAFETY: this is the live Impl on the curl thread.
if unsafe { (*this).paused_easy_handles.is_empty() } {
//|             return;
return;
//|         }
}
//|
//|         auto const now = tr_time_msec();
let now = tr_time_msec();
//|
//|         for (auto it = std::begin(paused); it != std::end(paused);)
//|         {
// [gap: stl map iterator; the iterator is the position in key order]
{
let mut it: usize = 0;
// SAFETY: this is the live Impl; the length is read through this at every step, with no reference kept.
while it != unsafe { (*this).paused_easy_handles.len() } {
//|             if (it->second + BandwidthPauseMsec < now)
//|             {
// SAFETY: this is the live Impl; the entry at it is copied out so that no reference is held across curl_easy_pause.
let (easy_key, paused_at) = unsafe {
    let (k, v) = (*this).paused_easy_handles.iter().nth(it).unwrap();
    (*k, *v)
};
if paused_at.wrapping_add(tr_web__Impl::BandwidthPauseMsec as u64) < now {
//|                 // N.B. The paused handles map iterator *MUST* be erased before calling `curl_easy_pause`,
//|                 // because `curl_easy_pause` may call the write callback synchronously, which might
//|                 // try to insert this easy handle back into the paused handles map.
//|                 auto* const easy = it->first;
let easy = easy_key;
//|                 it = paused.erase(it);
// SAFETY: this is the live Impl; easy is a key read from the map just above.
unsafe { (*this).paused_easy_handles.remove(&easy); } // `it` now designates the element after the erased one
//|                 curl_easy_pause(easy, CURLPAUSE_CONT);
// SAFETY: easy is a live easy handle that was paused by onDataReceived; libcurl contract.
unsafe { curl_easy_pause(easy, CURLPAUSE_CONT as i32) };
//|             }
//|             else
//|             {
} else {
//|                 ++it;
it = it.wrapping_add(1);
//|             }
}
//|         }
} }
//|     }
} }
//|
//|     void remove_task(Task const& task)
//|     {
impl tr_web__Impl {
    // [deviation: web.017]
    // [deviation: web.026]
    // SAFETY: this is the live Impl; only individual fields are accessed, the task lists under tasks_mutex_.
    pub unsafe fn remove_task(this: *mut tr_web__Impl, task: *const tr_web__Impl__Task) -> Option<tr_web__Impl__Task> {
//|         auto const lock = std::unique_lock{ tasks_mutex_ };
// SAFETY: the mutex is boxed in the live Impl and only read; the guard does not borrow the whole Impl.
let lock = unsafe { (*this).tasks_mutex_.lock() };
//|
//|         auto const iter = std::find(std::begin(running_tasks_), std::end(running_tasks_), task);
// SAFETY: task points into running_tasks_ or is a live task of the caller; it is not freed before the comparison ends.
let iter = (*this).running_tasks_.iter().position(|e| e.operator_eq(unsafe { &*task })).unwrap_or((*this).running_tasks_.len());
//|         TR_ASSERT(iter != std::end(running_tasks_));
TR_ASSERT!(iter != (*this).running_tasks_.len());
//|         if (iter == std::end(running_tasks_))
//|         {
if iter == (*this).running_tasks_.len() {
//|             return;
return None;
//|         }
}
//|
//|         iter->done();
(*this).running_tasks_.iter_mut().nth(iter).unwrap().done();
//|         running_tasks_.erase(iter);
// [gap: stl list erase; the node at position iter is split off, dropped and the rest re-appended]
let mut tail = (*this).running_tasks_.split_off(iter);
let removed = tail.pop_front();
(*this).running_tasks_.append(&mut tail);
return removed;
//|     }
} }
//|
//|     void timeout_task(Task& task)
//|     {
impl tr_web__Impl {
    // [deviation: web.017]
    // [deviation: web.026]
    // SAFETY: this is the live Impl and task a live task of running_tasks_.
    pub unsafe fn timeout_task(this: *mut tr_web__Impl, task: *mut tr_web__Impl__Task) -> Option<tr_web__Impl__Task> {
//|         task.response.status = 408; // request timed out
// SAFETY: task points to a live task in running_tasks_.
unsafe { (*task).response.status = 408; } // request timed out
//|         task.response.did_timeout = true;
// SAFETY: task points to a live task in running_tasks_.
unsafe { (*task).response.did_timeout = true; }
//|         remove_task(task);
return tr_web__Impl::remove_task(this, task);
//|     }
} }
//|
//|     // the thread started by Impl.curl_thread runs this function
//|     void curlThreadFunc()
//|     {
impl tr_web__Impl {
// [deviation: web.024]
// SAFETY: this is the live Impl, which ~Impl joins before it is freed; the thread reaches it only through short reborrows, never a whole-object &mut kept across a call.
    pub unsafe fn curlThreadFunc(this: *mut tr_web__Impl) {
//|         auto const multi = curl_helpers::multi_unique_ptr{ curl_multi_init() };
// SAFETY: curl_multi_init has no preconditions; the handle is owned by the guard.
let multi = curl_helpers::multi_unique_ptr::new(unsafe { curl_multi_init() });
//|
//|         auto repeats = unsigned{};
let mut repeats: u32 = 0;
// [deviation: web.027]
// BUG-40 (NW-B2): without a multi handle no task can run; tasks queued meanwhile are failed at once
if multi.get().is_null() {
tr_logAddError!(b"curl_multi_init failed; web requests will fail".to_vec());
}
//|         for (;;)
//|         {
loop {
//|             if (deadline_reached())
//|             {
// SAFETY: this is the live Impl (see the function note above).
if unsafe { tr_web__Impl::deadline_reached(this) } {
//|                 while (!std::empty(running_tasks_))
//|                 {
// [upstream-bug: UB-web-002]
// SAFETY: this is the live Impl (see the function note above); the list is read without tasks_mutex_, as upstream.
while unsafe { !(*this).running_tasks_.is_empty() } {
//|                     auto& task = running_tasks_.front();
// [deviation: web.018]
// SAFETY: this is the live Impl; the pointer is used only while the task stays in running_tasks_.
let task: *mut tr_web__Impl__Task = unsafe { (*this).running_tasks_.front_mut().unwrap() as *mut tr_web__Impl__Task };
//|                     curl_multi_remove_handle(multi.get(), task.easy());
// SAFETY: task points to the live front task of running_tasks_ and multi is a live multi handle; libcurl contract.
unsafe { curl_multi_remove_handle(multi.get(), (*task).easy()) };
//|                     timeout_task(task);
// SAFETY: this is the live Impl; the removed task is dropped after the borrow of the Impl ends.
let removed = unsafe { tr_web__Impl::timeout_task(this, task) };
drop(removed);
//|                 }
}
//|             }
}
//|
//|             if (auto lock = std::unique_lock{ tasks_mutex_ }; lock.owns_lock())
//|             {
let mut failed_tasks: std::collections::LinkedList<tr_web__Impl__Task> = std::collections::LinkedList::new();
{
// [deviation: web.019]
// SAFETY: the mutex is boxed in the live Impl, so its address is stable and the guard does not borrow the Impl.
let mutex: *const shim::Mutex = unsafe { &*(*this).tasks_mutex_ as *const shim::Mutex };
// SAFETY: mutex is the live boxed mutex of this Impl.
let mut lock = unsafe { (*mutex).lock() };
if lock.owns_lock() {
//|                 auto const stop_waiting = [this]()
//|                 {
let stop_waiting = || {
//|                     return !is_idle() || deadline_exists();
// SAFETY: this is the live Impl and the lock is held, so the task lists do not change.
return unsafe { !tr_web__Impl::is_idle_locked(this) || tr_web__Impl::deadline_exists(this) };
//|                 };
};
//|
//|                 // A pending shutdown ends the wait so that the loop reaches
//|                 // the exit check below.
//|                 // The timeout keeps libcurl's connection cache serviced
//|                 // while no tasks are running.
//|                 static auto constexpr IdleUpkeepInterval = std::chrono::seconds{ 1 };
const IdleUpkeepInterval: seconds = seconds(1);
//|                 if (!stop_waiting())
//|                 {
if !stop_waiting() {
//|                     queued_tasks_cv_.wait_for(lock, IdleUpkeepInterval, stop_waiting);
// SAFETY: this is the live Impl; the condvar is waited on with the lock it guards.
unsafe { (*this).queued_tasks_cv_.wait_for(&mut lock, IdleUpkeepInterval, stop_waiting) };
//|                 }
}
//|
//|                 if (deadline_exists() && is_idle())
//|                 {
// SAFETY: this is the live Impl and the lock is held.
if unsafe { tr_web__Impl::deadline_exists(this) && tr_web__Impl::is_idle_locked(this) } {
//|                     break;
break;
//|                 }
}
//|
// [deviation: web.027]
// BUG-40 (NW-B2): no multi handle, so nothing queued can run: take the queued tasks out to fail them below, outside the lock
if multi.get().is_null() {
// SAFETY: this is the live Impl and the lock is held, which guards queued_tasks_.
unsafe { failed_tasks.append(&mut (*this).queued_tasks_) };
}
//|                 // add queued tasks
//|                 if (!std::empty(queued_tasks_))
//|                 {
// SAFETY: this is the live Impl and the lock is held.
if unsafe { !(*this).queued_tasks_.is_empty() } {
//|                     for (auto& task : queued_tasks_)
//|                     {
// [deviation: web.020]
// SAFETY: queued_tasks_ is a field of the live Impl; the list is re-read through this pointer at every step.
let queued: *mut std::collections::LinkedList<tr_web__Impl__Task> = unsafe { &mut (*this).queued_tasks_ as *mut std::collections::LinkedList<tr_web__Impl__Task> };
let mut i: usize = 0;
// SAFETY: queued is a live field pointer of the Impl.
while i < unsafe { (*queued).len() } {
    // SAFETY: i is below len, so the element exists; it is re-derived from the list on every step.
    let task: *mut tr_web__Impl__Task = unsafe { (*queued).iter_mut().nth(i).unwrap() as *mut tr_web__Impl__Task };
//|                         initEasy(task);
    // SAFETY: this is the live Impl and task is a live element of its queue, which initEasy leaves in place.
    unsafe { tr_web__Impl::initEasy(this, &mut *task) };
//|                         curl_multi_add_handle(multi.get(), task.easy());
    // SAFETY: multi is a live multi handle and task.easy() a live easy handle initialised above; libcurl contract.
    unsafe { curl_multi_add_handle(multi.get(), (*task).easy()) };
//|                     }
    i = i.wrapping_add(1);
}
//|
//|                     running_tasks_.splice(std::end(running_tasks_), queued_tasks_);
// [gap: stl list splice; append moves every node without moving the tasks' contents]
// SAFETY: this is the live Impl; running_tasks_ and queued_tasks_ are distinct fields.
unsafe { (*this).running_tasks_.append(&mut (*this).queued_tasks_) };
//|                 }
}
//|             }
} }
//|
//|             resumePausedTasks();
if !failed_tasks.is_empty() {
for task in failed_tasks.iter_mut() {
task.done();
}
failed_tasks.clear();
continue;
}
// SAFETY: this is the live Impl, used on the curl thread only.
unsafe { tr_web__Impl::resumePausedTasks(this) };
//|
//|             // Adapted from https://curl.se/libcurl/c/curl_multi_wait.html docs.
//|             // 'numfds' being zero means either a timeout or no file descriptors to
//|             // wait for. Try timeout on first occurrence, then assume no file
//|             // descriptors and no file descriptors to wait for means wait for 100
//|             // milliseconds.
//|             auto numfds = int{};
let mut numfds: i32 = 0;
//|             curl_multi_wait(multi.get(), nullptr, 0, 1000, &numfds);
// SAFETY: multi is a live multi handle and numfds a live int; libcurl contract.
unsafe { curl_multi_wait(multi.get(), std::ptr::null_mut(), 0, 1000, &mut numfds) };
//|             if (numfds == 0)
//|             {
if numfds == 0 {
//|                 ++repeats;
repeats = repeats.wrapping_add(1);
//|                 if (repeats > 1U)
//|                 {
if repeats > 1 {
//|                     std::this_thread::sleep_for(100ms);
sleep_for(milliseconds(100));
//|                 }
}
//|             }
//|             else
//|             {
} else {
//|                 repeats = 0;
repeats = 0;
//|             }
}
//|
//|             // nonblocking update of the tasks
//|             auto n_running = int{};
let mut n_running: i32 = 0;
//|             curl_multi_perform(multi.get(), &n_running);
// SAFETY: multi is a live multi handle and n_running a live int; libcurl contract.
unsafe { curl_multi_perform(multi.get(), &mut n_running) };
//|
//|             // process any tasks that just finished
//|             CURLMsg* msg = nullptr;
let mut msg: *mut CURLMsg = std::ptr::null_mut();
//|             auto unused = int{};
let mut unused: i32 = 0;
//|             while ((msg = curl_multi_info_read(multi.get(), &unused)) != nullptr)
//|             {
while {
    // SAFETY: multi is a live multi handle and unused a live int; libcurl contract.
    msg = unsafe { curl_multi_info_read(multi.get(), &mut unused) };
    !msg.is_null()
} {
//|                 if (msg->msg == CURLMSG_DONE && msg->easy_handle != nullptr)
//|                 {
// SAFETY: msg is the non-null message libcurl just returned.
if unsafe { (*msg).msg == CURLMSG_DONE && !(*msg).easy_handle.is_null() } {
//|                     auto* const e = msg->easy_handle;
// SAFETY: msg is the non-null message libcurl just returned.
let e = unsafe { (*msg).easy_handle };
//|
//|                     Task* task = nullptr;
let mut task: *mut tr_web__Impl__Task = std::ptr::null_mut();
//|                     curl_easy_getinfo(e, CURLINFO_PRIVATE, &task);
// SAFETY: e is a live easy handle whose CURLOPT_PRIVATE was set to a task pointer in initEasy.
unsafe { curl_easy_getinfo(e, CURLINFO_PRIVATE, &mut task as *mut *mut tr_web__Impl__Task) };
//|
//|                     auto req_bytes_sent = long{};
let mut req_bytes_sent: i64 = 0;
//|                     auto total_time = double{};
let mut total_time: f64 = 0.0;
//|                     char* primary_ip = nullptr;
let mut primary_ip: *mut std::ffi::c_char = std::ptr::null_mut();
//|                     curl_easy_getinfo(e, CURLINFO_REQUEST_SIZE, &req_bytes_sent);
// SAFETY: e is a live easy handle and req_bytes_sent a live long; libcurl contract.
unsafe { curl_easy_getinfo(e, CURLINFO_REQUEST_SIZE, &mut req_bytes_sent as *mut i64) };
//|                     curl_easy_getinfo(e, CURLINFO_TOTAL_TIME, &total_time);
// SAFETY: e is a live easy handle and total_time a live double; libcurl contract.
unsafe { curl_easy_getinfo(e, CURLINFO_TOTAL_TIME, &mut total_time as *mut f64) };
//|                     curl_easy_getinfo(e, CURLINFO_RESPONSE_CODE, &task->response.status);
// SAFETY: e is a live easy handle and task points to its live task; libcurl contract.
unsafe { curl_easy_getinfo(e, CURLINFO_RESPONSE_CODE, &mut (*task).response.status as *mut i64) };
//|                     curl_easy_getinfo(e, CURLINFO_PRIMARY_IP, &primary_ip);
// SAFETY: e is a live easy handle and primary_ip a live char*; libcurl contract.
unsafe { curl_easy_getinfo(e, CURLINFO_PRIMARY_IP, &mut primary_ip as *mut *mut std::ffi::c_char) };
//|                     task->response.did_connect = task->response.status > 0 || req_bytes_sent > 0;
// SAFETY: task points to the live task of the finished easy handle.
unsafe { (*task).response.did_connect = (*task).response.status > 0 || req_bytes_sent > 0; }
//|                     task->response.did_timeout = task->response.status == 0 &&
//|                         std::chrono::duration<double>(total_time) >= task->timeoutSecs();
// [gap: chrono duration<double>; the elapsed seconds are compared as f64]
// SAFETY: task points to the live task of the finished easy handle.
unsafe { (*task).response.did_timeout = (*task).response.status == 0 && total_time >= ((*task).timeoutSecs().count() as f64); }
//|                     task->response.primary_ip = primary_ip;
// SAFETY: task points to the live task of the finished easy handle and primary_ip is the NUL-terminated string libcurl returned.
unsafe { (*task).response.primary_ip = cstr_to_sv(primary_ip).to_vec(); }
//|                     curl_multi_remove_handle(multi.get(), e);
// SAFETY: multi is a live multi handle and e a handle added to it; libcurl contract.
unsafe { curl_multi_remove_handle(multi.get(), e) };
//|                     remove_task(*task);
// SAFETY: this is the live Impl; the removed task is dropped after the borrow of the Impl ends.
let removed = unsafe { tr_web__Impl::remove_task(this, task) };
drop(removed);
//|                 }
}
//|             }
}
//|         }
}
//|     }
} }
//|
//|     curl_helpers::shared_unique_ptr const curlsh_{ curl_share_init() };
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     std::map<std::string /*host*/, std::stack<curl_helpers::easy_unique_ptr>, std::less<>> easy_pool_;
// [no-equivalent: field; see struct tr_web__Impl below]
// [gap: stl stack; std::stack<T> is a Vec used through push/last_mut/pop]
//|
//|     std::mutex tasks_mutex_;
// [no-equivalent: field; see struct tr_web__Impl below]
//|     std::condition_variable queued_tasks_cv_;
// [no-equivalent: field; see struct tr_web__Impl below]
//|     std::list<Task> queued_tasks_;
// [no-equivalent: field; see struct tr_web__Impl below]
//|     std::list<Task> running_tasks_;
// [no-equivalent: field; see struct tr_web__Impl below]
//|
//|     CURLSH* shared()
//|     {
impl tr_web__Impl {
    // [deviation: web.026]
    // SAFETY: this is the live Impl; only the curlsh_ field is read.
    pub unsafe fn shared(this: *mut tr_web__Impl) -> *mut CURLSH {
//|         return curlsh_.get();
return (*this).curlsh_.get();
//|     }
} }
//|
//|     void share_setopt()
//|     {
impl tr_web__Impl {
    pub fn share_setopt(&mut self) {
//|         // Do *not* share HSTS cache
//|         // https://github.com/transmission/transmission/issues/5199
//|
//|         auto* const sh = shared();
// SAFETY: self is the live Impl, not yet shared with any thread.
let sh = unsafe { tr_web__Impl::shared(self) };
//|         curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_COOKIE);
// SAFETY: sh is the live share handle owned by curlsh_; libcurl contract.
unsafe { curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_COOKIE as i32) };
//|         curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_DNS);
// SAFETY: sh is the live share handle owned by curlsh_; libcurl contract.
unsafe { curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_DNS as i32) };
//| #if LIBCURL_VERSION_NUM >= 0x071700 /* 7.23.0 */
// [no-equivalent: preprocessor directive]
//|         curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_SSL_SESSION);
// SAFETY: sh is the live share handle owned by curlsh_; libcurl contract.
unsafe { curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_SSL_SESSION as i32) };
//| #endif
// [no-equivalent: preprocessor directive]
//| #if LIBCURL_VERSION_NUM >= 0x073900 /* 7.57.0 */
// [no-equivalent: preprocessor directive]
//|         curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_CONNECT);
// SAFETY: sh is the live share handle owned by curlsh_; libcurl contract.
unsafe { curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_CONNECT as i32) };
//| #endif
// [no-equivalent: preprocessor directive]
//| #if LIBCURL_VERSION_NUM >= 0x073D00 /* 7.61.0 */
// [no-equivalent: preprocessor directive]
//|         curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_PSL);
// SAFETY: sh is the live share handle owned by curlsh_; libcurl contract.
unsafe { curl_share_setopt(sh, CURLSHOPT_SHARE, CURL_LOCK_DATA_PSL as i32) };
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
} }
//|
//|     std::map<CURL*, uint64_t /*tr_time_msec()*/> paused_easy_handles;
// [no-equivalent: field; see struct tr_web__Impl below]
//| };
// [gap: drop order; fields are declared in reverse of the C++ order so Rust drops them as ~Impl does]
#[repr(C)]
pub struct tr_web__Impl {
    pub paused_easy_handles: std::collections::BTreeMap<*mut CURL, u64>,
    pub running_tasks_: std::collections::LinkedList<tr_web__Impl__Task>,
    pub queued_tasks_: std::collections::LinkedList<tr_web__Impl__Task>,
    pub queued_tasks_cv_: shim::Condvar,
    // [deviation: web.025]
    pub tasks_mutex_: Box<shim::Mutex>,
    pub easy_pool_: std::collections::BTreeMap<Vec<u8>, Vec<curl_helpers::easy_unique_ptr>>,
    pub curlsh_: curl_helpers::shared_unique_ptr,
    pub deadline_: std::sync::atomic::AtomicI64,
    // [deviation: web.026]
    pub curl_thread: *mut Option<std::thread::JoinHandle<()>>,
    // [deviation: web.023]
    pub curl_thread_id: std::sync::OnceLock<std::thread::ThreadId>,
    pub user_agent: Vec<u8>,
    pub cookie_file: Vec<u8>,
    pub curl_ca_bundle: Vec<u8>,
    pub mediator: *mut (dyn tr_web__Mediator + 'static),
    pub curl_avoid_http2: bool,
    pub curl_proxy_ssl_verify: bool,
    pub curl_ssl_verify: bool,
    pub curl_verbose: bool,
}
//|
//| tr_web::tr_web(Mediator& mediator)
//|     : impl_{ std::make_unique<Impl>(mediator) }
//| {
impl tr_web {
    fn new(mediator: &mut dyn tr_web__Mediator) -> Self {
let mut this = Self { impl_: tr_web__Impl::new(mediator) };
//| }
this
} }
//|
//| // ~Impl() itself starts an immediate shutdown before joining the curl
//| // thread, so there's nothing to do here beyond destroying the members
//| tr_web::~tr_web() = default;
// [deviation: web.026]
impl Drop for tr_web {
    fn drop(&mut self) {
        // SAFETY: impl_ came from Impl::new and is destroyed exactly once, here; tr_web holds no reference into it.
        unsafe { tr_web__Impl::destructor(self.impl_) };
    }
}
//|
//| std::unique_ptr<tr_web> tr_web::create(Mediator& mediator)
//| {
impl tr_web {
    pub fn create(mediator: &mut dyn tr_web__Mediator) -> Option<Box<tr_web>> {
//|     return std::unique_ptr<tr_web>(new tr_web(mediator));
return Some(Box::new(tr_web::new(mediator)));
//| }
} }
//|
//| void tr_web::fetch(FetchOptions&& options)
//| {
impl tr_web {
    pub fn fetch(&mut self, options: tr_web__FetchOptions) {
//|     impl_->fetch(std::move(options));
// SAFETY: impl_ is the live Impl owned by this tr_web; no whole-object reference to it exists.
unsafe { tr_web__Impl::fetch(self.impl_, options) };
//| }
} }
//|
//| void tr_web::startShutdown(std::chrono::milliseconds deadline)
//| {
impl tr_web {
    pub fn startShutdown(&mut self, deadline: milliseconds) {
//|     impl_->startShutdown(deadline);
// SAFETY: impl_ is the live Impl owned by this tr_web; no whole-object reference to it exists.
unsafe { tr_web__Impl::startShutdown(self.impl_, deadline) };
//| }
} }
//|
//| bool tr_web::is_idle() const noexcept
//| {
impl tr_web {
    pub fn is_idle(&self) -> bool {
//|     return impl_->is_idle();
// SAFETY: impl_ is the live Impl owned by this tr_web; no whole-object reference to it exists.
return unsafe { tr_web__Impl::is_idle(self.impl_) };
//| }
} }
