use crate::*;
//@ upstream: libtransmission/crypto-utils-openssl.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #ifdef __APPLE__
// [no-equivalent: preprocessor directive]
// [no-equivalent-block: out-of-scope platform]
//| /* OpenSSL "deprecated" as of OS X 10.7, but we still use it */
//| #pragma GCC diagnostic ignored "-Wdeprecated-declarations"
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//|
//| #include <openssl/crypto.h>
use tr_openssl_sys::*;
use std::fmt::Display;
use std::os::raw::{c_char, c_void};
//| #include <openssl/err.h>
// [no-equivalent: already imported]
//| #include <openssl/evp.h>
// [no-equivalent: already imported]
//| #include <openssl/opensslv.h>
// [no-equivalent: already imported]
//| #include <openssl/rand.h>
// [no-equivalent: already imported]
//| #include <openssl/ssl.h>
// [no-equivalent: already imported]
//| #include <openssl/x509.h>
// [no-equivalent: already imported]
//| #include <openssl/x509_vfy.h>
// [no-equivalent: already imported]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t, tr_sha25...
use crate::tr_macros::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| #if !defined(WITH_OPENSSL)
// [no-equivalent: preprocessor directive]
// [no-equivalent-block: inactive configuration (WITH_OPENSSL)]
//| #error OPENSSL module
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void log_openssl_error(char const* file, int line)
//| {
fn log_openssl_error(file: *const c_char, line: i32) {
//|     if (!tr_logLevelIsActive(TR_LOG_ERROR))
//|     {
    if !tr_logLevelIsActive(TR_LOG_ERROR) {
//|         return;
        return;
//|     }
    }
//|
//|     auto const error_code = ERR_get_error();
    // SAFETY: ERR_get_error has no preconditions; OpenSSL contract.
    let error_code = unsafe { ERR_get_error() };
//|
//|     if (static bool strings_loaded = false; !strings_loaded)
//|     {
    {
        static strings_loaded: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        // [upstream-bug: UB-crypto_utils_openssl-001]
        // (now an atomic flag: the race is gone; a lost update would only repeat the idempotent OPENSSL_init_crypto)
        if !strings_loaded.load(std::sync::atomic::Ordering::Relaxed) {
//| #if OPENSSL_VERSION_NUMBER < 0x10100000 || (defined(LIBRESSL_VERSION_NUMBER) && LIBRESSL_VERSION_NUMBER < 0x20700000)
// [no-equivalent: preprocessor directive]
// [no-equivalent-block: inactive configuration (OPENSSL_VERSION_NUMBER)]
//|         ERR_load_crypto_strings();
//| #else
// [no-equivalent: preprocessor directive]
//|         OPENSSL_init_crypto(OPENSSL_INIT_LOAD_CRYPTO_STRINGS, nullptr);
            // SAFETY: a null settings pointer is allowed by OPENSSL_init_crypto.
            unsafe { OPENSSL_init_crypto(OPENSSL_INIT_LOAD_CRYPTO_STRINGS as u64, std::ptr::null()); }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|         strings_loaded = true;
            // [upstream-bug: UB-crypto_utils_openssl-001]
            strings_loaded.store(true, std::sync::atomic::Ordering::Relaxed);
//|     }
        }
    }
//|
//|     auto buf = std::array<char, 512>{};
    let mut buf: [u8; 512] = [0; 512];
//|     ERR_error_string_n(error_code, std::data(buf), std::size(buf));
    // SAFETY: buf is a live 512-byte buffer and the length passed is its size.
    unsafe { ERR_error_string_n(error_code, buf.as_mut_ptr() as *mut c_char, buf.len()); }
//|     tr_logAddMessage(
//|         file,
//|         line,
//|         TR_LOG_ERROR,
//|         fmt::format(
//|             fmt::runtime(_("{crypto_library} error: {error} ({error_code})")),
//|             fmt::arg("crypto_library", "OpenSSL"),
//|             fmt::arg("error", std::data(buf)),
//|             fmt::arg("error_code", error_code)));
    // SAFETY: buf was NUL-terminated by ERR_error_string_n (it was zero-initialised and the library truncates to the size). cstr_to_sv returns a 'static-typed view, but error_sv is only used within this function while buf is alive.
    let error_sv = unsafe { cstr_to_sv(buf.as_ptr() as *const c_char) };
    // [deviation: crypto_utils_openssl.001]
    tr_logAddMessage(
        file,
        line as i64,
        TR_LOG_ERROR,
        fmt_runtime(
            __!(b"{crypto_library} error: {error} ({error_code})"),
            &[
                ("crypto_library", &"OpenSSL" as &dyn Display),
                ("error", &B(error_sv) as &dyn Display),
                ("error_code", &error_code as &dyn Display),
            ],
        ),
        b"",
    );
//| }
}
//|
//| #define log_error() log_openssl_error(__FILE__, __LINE__)
macro_rules! log_error {
    () => {
        log_openssl_error(concat!(file!(), "\0").as_ptr() as *const c_char, line!() as i32)
    };
}
//|
//| bool check_openssl_result(int result, int expected_result, bool expected_equal, char const* file, int line)
//| {
fn check_openssl_result(result: i32, expected_result: i32, expected_equal: bool, file: *const c_char, line: i32) -> bool {
//|     bool const ret = (result == expected_result) == expected_equal;
    let ret: bool = (result == expected_result) == expected_equal;
//|
//|     if (!ret)
//|     {
    if !ret {
//|         log_openssl_error(file, line);
        log_openssl_error(file, line);
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| #define check_result(result) check_openssl_result((result), 1, true, __FILE__, __LINE__)
macro_rules! check_result {
    ($result:expr) => {
        check_openssl_result(($result), 1, true, concat!(file!(), "\0").as_ptr() as *const c_char, line!() as i32)
    };
}
//|
//| void digest_add_bytes(EVP_MD_CTX* ctx, void const* data, size_t data_length)
//| {
fn digest_add_bytes(ctx: *mut EVP_MD_CTX, data: *const c_void, data_length: usize) {
//|     if (data_length != 0U)
//|     {
    if data_length != 0 {
//|         EVP_DigestUpdate(ctx, data, data_length);
        // SAFETY: ctx is a live digest context owned by the caller; data points to data_length readable bytes (caller contract, as upstream).
        unsafe { EVP_DigestUpdate(ctx, data, data_length); }
//|     }
    }
//| }
}
//|
//| template<typename DigestType>
//| DigestType digest_finish(EVP_MD_CTX* ctx)
//| {
// [deviation: crypto_utils_openssl.006] EVP failures assert instead of returning a zeroed digest (BUG-45)
fn digest_finish<DigestType: Default + AsMut<[u8]>>(ctx: *mut EVP_MD_CTX) -> DigestType {
//|     unsigned int hash_length = 0;
    let mut hash_length: u32 = 0;
//|     auto digest = DigestType{};
    let mut digest = DigestType::default();
//|     auto* const digest_as_uchar = reinterpret_cast<unsigned char*>(std::data(digest));
    let digest_as_uchar: *mut u8 = digest.as_mut().as_mut_ptr();
//|     [[maybe_unused]] bool const ok = check_result(EVP_DigestFinal_ex(ctx, digest_as_uchar, &hash_length));
    // SAFETY: ctx is a live digest context; digest_as_uchar points to a buffer of the digest size, which holds EVP_MAX_MD_SIZE or less.
    let ok: bool = check_result!(unsafe { EVP_DigestFinal_ex(ctx, digest_as_uchar, &mut hash_length) });
    // [A12-B9] a failed finish must not return a zeroed digest in release builds
    assert!(ok, "EVP_DigestFinal_ex failed");
//|     TR_ASSERT(!ok || hash_length == std::size(digest));
    TR_ASSERT!(!ok || (hash_length as usize) == digest.as_mut().len());
//|     return digest;
    return digest;
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // --- sha1
//|
//| tr_sha1::tr_sha1()
//|     : handle_{ EVP_MD_CTX_create() }
//| {
impl tr_sha1 {
    pub fn new() -> Self {
        // [deviation: crypto_utils_openssl.002]
        // SAFETY: EVP_MD_CTX_new has no preconditions; the context is freed in Drop.
        let handle_ = unsafe { EVP_MD_CTX_new() };
        // [A12-B9] a null context would make every later EVP call undefined behaviour
        assert!(!handle_.is_null(), "EVP_MD_CTX_new failed");
        let mut this = Self { handle_ };
//|     clear();
        this.clear();
//| }
        this
    }
}
//|
//| tr_sha1::~tr_sha1()
//| {
impl Drop for tr_sha1 {
    fn drop(&mut self) {
//|     EVP_MD_CTX_destroy(handle_);
        // [deviation: crypto_utils_openssl.003]
        // SAFETY: handle_ was created by EVP_MD_CTX_new in the constructor and is freed once.
        unsafe { EVP_MD_CTX_free(self.handle_); }
//| }
    }
}
//|
//| void tr_sha1::clear()
//| {
impl tr_sha1 {
    pub fn clear(&mut self) {
//|     EVP_DigestInit_ex(handle_, EVP_sha1(), nullptr);
        // SAFETY: handle_ is a live digest context; EVP_sha1() returns a static digest; a null engine is allowed.
        unsafe { EVP_DigestInit_ex(self.handle_, EVP_sha1(), std::ptr::null_mut()); }
//| }
    }
}
//|
//| void tr_sha1::add(void const* data, size_t data_length)
//| {
impl tr_sha1 {
    pub fn add(&mut self, data: *const c_void, data_length: usize) {
//|     digest_add_bytes(handle_, data, data_length);
        digest_add_bytes(self.handle_, data, data_length);
//| }
    }
}
//|
//| tr_sha1_digest_t tr_sha1::finish()
//| {
impl tr_sha1 {
    pub fn finish(&mut self) -> tr_sha1_digest_t {
//|     auto digest = digest_finish<tr_sha1_digest_t>(handle_);
        let mut digest = digest_finish::<tr_sha1_digest_t>(self.handle_);
//|     clear();
        self.clear();
//|     return digest;
        return digest;
//| }
    }
}
//|
//| // --- sha256
//|
//| tr_sha256::tr_sha256()
//|     : handle_{ EVP_MD_CTX_create() }
//| {
impl tr_sha256 {
    pub fn new() -> Self {
        // [deviation: crypto_utils_openssl.004]
        // SAFETY: EVP_MD_CTX_new has no preconditions; the context is freed in Drop.
        let handle_ = unsafe { EVP_MD_CTX_new() };
        // [A12-B9] a null context would make every later EVP call undefined behaviour
        assert!(!handle_.is_null(), "EVP_MD_CTX_new failed");
        let mut this = Self { handle_ };
//|     clear();
        this.clear();
//| }
        this
    }
}
//|
//| tr_sha256::~tr_sha256()
//| {
impl Drop for tr_sha256 {
    fn drop(&mut self) {
//|     EVP_MD_CTX_destroy(handle_);
        // [deviation: crypto_utils_openssl.005]
        // SAFETY: handle_ was created by EVP_MD_CTX_new in the constructor and is freed once.
        unsafe { EVP_MD_CTX_free(self.handle_); }
//| }
    }
}
//|
//| void tr_sha256::clear()
//| {
impl tr_sha256 {
    pub fn clear(&mut self) {
//|     EVP_DigestInit_ex(handle_, EVP_sha256(), nullptr);
        // SAFETY: handle_ is a live digest context; EVP_sha256() returns a static digest; a null engine is allowed.
        unsafe { EVP_DigestInit_ex(self.handle_, EVP_sha256(), std::ptr::null_mut()); }
//| }
    }
}
//|
//| void tr_sha256::add(void const* data, size_t data_length)
//| {
impl tr_sha256 {
    pub fn add(&mut self, data: *const c_void, data_length: usize) {
//|     digest_add_bytes(handle_, data, data_length);
        digest_add_bytes(self.handle_, data, data_length);
//| }
    }
}
//|
//| tr_sha256_digest_t tr_sha256::finish()
//| {
impl tr_sha256 {
    pub fn finish(&mut self) -> tr_sha256_digest_t {
//|     auto digest = digest_finish<tr_sha256_digest_t>(handle_);
        let mut digest = digest_finish::<tr_sha256_digest_t>(self.handle_);
//|     clear();
        self.clear();
//|     return digest;
        return digest;
//| }
    }
}
//|
//| // --- x509
//|
//| tr_x509_store_t tr_ssl_get_x509_store(tr_ssl_ctx_t handle)
//| {
pub fn tr_ssl_get_x509_store(handle: tr_ssl_ctx_t) -> tr_x509_store_t {
//|     if (handle == nullptr)
//|     {
    if handle.is_null() {
//|         return nullptr;
        return std::ptr::null_mut();
//|     }
    }
//|
//|     return SSL_CTX_get_cert_store(static_cast<SSL_CTX const*>(handle));
    // SAFETY: handle is a non-null SSL_CTX supplied by the caller; the returned store is owned by the context.
    return unsafe { SSL_CTX_get_cert_store(handle as *const SSL_CTX) } as tr_x509_store_t;
//| }
}
//|
//| bool tr_x509_store_add(tr_x509_store_t handle, tr_x509_cert_t cert)
//| {
pub fn tr_x509_store_add(handle: tr_x509_store_t, cert: tr_x509_cert_t) -> bool {
//|     TR_ASSERT(handle != nullptr);
    TR_ASSERT!(!handle.is_null());
//|     TR_ASSERT(cert != nullptr);
    TR_ASSERT!(!cert.is_null());
//|
//|     return check_result(X509_STORE_add_cert(static_cast<X509_STORE*>(handle), static_cast<X509*>(cert)));
    // SAFETY: handle is a live X509_STORE and cert a live X509 (caller contract, asserted non-null above).
    return check_result!(unsafe { X509_STORE_add_cert(handle as *mut X509_STORE, cert as *mut X509) });
//| }
}
//|
//| tr_x509_cert_t tr_x509_cert_new(void const* der, size_t der_length)
//| {
pub fn tr_x509_cert_new(mut der: *const c_void, der_length: usize) -> tr_x509_cert_t {
//|     TR_ASSERT(der != nullptr);
    TR_ASSERT!(!der.is_null());
//|
//|     X509* const ret = d2i_X509(nullptr, reinterpret_cast<unsigned char const**>(&der), der_length);
    // SAFETY: der points to der_length readable bytes (caller contract); d2i_X509 only advances the local pointer.
    let ret: *mut X509 = unsafe { d2i_X509(std::ptr::null_mut(), &mut der as *mut *const c_void as *mut *const u8, der_length as i64) };
//|
//|     if (ret == nullptr)
//|     {
    if ret.is_null() {
//|         log_error();
        log_error!();
//|     }
    }
//|
//|     return ret;
    return ret as tr_x509_cert_t;
//| }
}
//|
//| void tr_x509_cert_free(tr_x509_cert_t handle)
//| {
pub fn tr_x509_cert_free(handle: tr_x509_cert_t) {
//|     if (handle == nullptr)
//|     {
    if handle.is_null() {
//|         return;
        return;
//|     }
    }
//|
//|     X509_free(static_cast<X509*>(handle));
    // SAFETY: handle is a non-null X509 returned by tr_x509_cert_new and freed once.
    unsafe { X509_free(handle as *mut X509); }
//| }
}
//|
//| // --- rand
//|
//| bool tr_rand_buffer_crypto(void* buffer, size_t length)
//| {
pub fn tr_rand_buffer_crypto(buffer: *mut c_void, length: usize) -> bool {
//|     if (length == 0)
//|     {
    if length == 0 {
//|         return true;
        return true;
//|     }
    }
//|
//|     TR_ASSERT(buffer != nullptr);
    TR_ASSERT!(!buffer.is_null());
//|
//|     return check_result(RAND_bytes(static_cast<unsigned char*>(buffer), (int)length));
    // [A12-B9] RAND_bytes takes a C int: fill in chunks so a length above i32::MAX does not wrap
    let mut ok = true;
    let mut done: usize = 0;
    while done < length {
        let n = std::cmp::min(length - done, i32::MAX as usize);
        // SAFETY: done..done+n lies inside the caller's length writable bytes (caller contract, asserted non-null above).
        ok &= check_result!(unsafe { RAND_bytes((buffer as *mut u8).add(done), n as i32) });
        done += n;
    }
    return ok;
//| }
}
