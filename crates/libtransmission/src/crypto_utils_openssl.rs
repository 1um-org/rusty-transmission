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
use openssl::error::ErrorStack;
use openssl::sha::{Sha1, Sha256};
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
fn log_openssl_error(file: &'static str, line: i32, stack: &ErrorStack) {
//|     if (!tr_logLevelIsActive(TR_LOG_ERROR))
//|     {
    if !tr_logLevelIsActive(TR_LOG_ERROR) {
//|         return;
        return;
//|     }
    }
//|
//|     auto const error_code = ERR_get_error();
    // UNS-25: the openssl crate already took the entries off the thread's error queue; the first one is what ERR_get_error returned (0 for an empty stack)
    let first = stack.errors().first();
    let error_code: u64 = first.map_or(0, |e| e.code() as u64);
//|
//|     if (static bool strings_loaded = false; !strings_loaded)
//|     {
    {
//| #if OPENSSL_VERSION_NUMBER < 0x10100000 || (defined(LIBRESSL_VERSION_NUMBER) && LIBRESSL_VERSION_NUMBER < 0x20700000)
// [no-equivalent: preprocessor directive]
// [no-equivalent-block: inactive configuration (OPENSSL_VERSION_NUMBER)]
//|         ERR_load_crypto_strings();
//| #else
// [no-equivalent: preprocessor directive]
//|         OPENSSL_init_crypto(OPENSSL_INIT_LOAD_CRYPTO_STRINGS, nullptr);
        // [upstream-bug: UB-crypto_utils_openssl-001]
        // (openssl::init runs OPENSSL_init_ssl, which loads the error strings, once behind a std::sync::Once: no race)
        openssl::init();
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|         strings_loaded = true;
// [no-equivalent: openssl::init is idempotent, no flag needed]
//|     }
    }
//|
//|     auto buf = std::array<char, 512>{};
//|     ERR_error_string_n(error_code, std::data(buf), std::size(buf));
    // [deviation: crypto_utils_openssl.007]
    let error_text: String = first.map_or_else(String::new, |e| e.to_string());
    let error_sv: &[u8] = error_text.as_bytes();
//|     tr_logAddMessage(
//|         file,
//|         line,
//|         TR_LOG_ERROR,
//|         fmt::format(
//|             fmt::runtime(_("{crypto_library} error: {error} ({error_code})")),
//|             fmt::arg("crypto_library", "OpenSSL"),
//|             fmt::arg("error", std::data(buf)),
//|             fmt::arg("error_code", error_code)));
    // [deviation: crypto_utils_openssl.001]
    tr_logAddMessage_str(
        file,
        line as i64,
        TR_LOG_ERROR,
        fmt_runtime(
            __!(b"{crypto_library} error: {error} ({error_code})"),
            &[
                ("crypto_library", &"OpenSSL"),
                ("error", &B(error_sv)),
                ("error_code", &error_code),
            ],
        ),
        b"",
    );
//| }
}
//|
//| #define log_error() log_openssl_error(__FILE__, __LINE__)
// [no-equivalent: macro; log_openssl_error is called directly at the one failure site]
//|
//| bool check_openssl_result(int result, int expected_result, bool expected_equal, char const* file, int line)
//| {
//|     bool const ret = (result == expected_result) == expected_equal;
//|
//|     if (!ret)
//|     {
//|         log_openssl_error(file, line);
//|     }
//|
//|     return ret;
//| }
// [no-equivalent: the openssl crate reports failure as Result<_, ErrorStack>; no result-code checker needed]
//|
//| #define check_result(result) check_openssl_result((result), 1, true, __FILE__, __LINE__)
// [no-equivalent: macro; the openssl crate returns Result, failure is logged where it is seen]
//|
//| void digest_add_bytes(EVP_MD_CTX* ctx, void const* data, size_t data_length)
//| {
//|     if (data_length != 0U)
//|     {
//|         EVP_DigestUpdate(ctx, data, data_length);
//|     }
//| }
// [see digest_add_bytes below: generic over the digester]
//|
//| template<typename DigestType>
//| DigestType digest_finish(EVP_MD_CTX* ctx)
//| {
//|     unsigned int hash_length = 0;
//|     auto digest = DigestType{};
//|     auto* const digest_as_uchar = reinterpret_cast<unsigned char*>(std::data(digest));
//|     [[maybe_unused]] bool const ok = check_result(EVP_DigestFinal_ex(ctx, digest_as_uchar, &hash_length));
//|     TR_ASSERT(!ok || hash_length == std::size(digest));
//|     return digest;
//| }
// [see digest_finish below: generic over the digester]
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
// UNS-25: one generic digester over the openssl crate's streaming hashers (Sha1, Sha256); finish() resets the context as upstream does
trait Digester: Sized {
    type Digest: Default + AsMut<[u8]>;
    fn fresh() -> Self;
    fn update_bytes(&mut self, data: &[u8]);
    fn finish_digest(self) -> Self::Digest;
}
impl Digester for Sha1 {
    type Digest = tr_sha1_digest_t;
    fn fresh() -> Self { Sha1::new() }
    fn update_bytes(&mut self, data: &[u8]) { self.update(data); }
    fn finish_digest(self) -> Self::Digest { self.finish() }
}
impl Digester for Sha256 {
    type Digest = tr_sha256_digest_t;
    fn fresh() -> Self { Sha256::new() }
    fn update_bytes(&mut self, data: &[u8]) { self.update(data); }
    fn finish_digest(self) -> Self::Digest { self.finish() }
}

fn digest_add_bytes<D: Digester>(ctx: &mut D, data: *const c_void, data_length: usize) {
    if data_length != 0 {
        // SAFETY: data points to data_length readable bytes (caller contract, as upstream).
        ctx.update_bytes(unsafe { std::slice::from_raw_parts(data as *const u8, data_length) });
    }
}

fn digest_finish<D: Digester>(ctx: &mut D) -> D::Digest {
    return std::mem::replace(ctx, D::fresh()).finish_digest();
}
//|
//| // --- sha1
//|
//| tr_sha1::tr_sha1()
//|     : handle_{ EVP_MD_CTX_create() }
//| {
//|     clear();
//| }
impl tr_sha1 {
    pub fn new() -> Self {
        Self { handle_: Sha1::new() }
    }
}
//|
//| tr_sha1::~tr_sha1()
//| {
//|     EVP_MD_CTX_destroy(handle_);
//| }
// [no-equivalent: the openssl crate's Sha1 frees its context in its own Drop]
//|
//| void tr_sha1::clear()
//| {
//|     EVP_DigestInit_ex(handle_, EVP_sha1(), nullptr);
//| }
impl tr_sha1 {
    pub fn clear(&mut self) {
        self.handle_ = Sha1::new();
    }
}
//|
//| void tr_sha1::add(void const* data, size_t data_length)
//| {
//|     digest_add_bytes(handle_, data, data_length);
//| }
// [no-equivalent: BUG-49 (A12-B1) slice form of tr_sha1::add; the raw-pointer tr_sha1::add stays: test-only caller left (crypto_utils.rs sha_add_slice_matches_add); removal belongs to DC (TEST-ONLY)]
impl tr_sha1 {
    pub fn add_slice(&mut self, data: &[u8]) {
        self.handle_.update_bytes(data);
    }
}
impl tr_sha1 {
    pub fn add(&mut self, data: *const c_void, data_length: usize) {
        digest_add_bytes(&mut self.handle_, data, data_length);
    }
}
//|
//| tr_sha1_digest_t tr_sha1::finish()
//| {
//|     auto digest = digest_finish<tr_sha1_digest_t>(handle_);
//|     clear();
//|     return digest;
//| }
impl tr_sha1 {
    pub fn finish(&mut self) -> tr_sha1_digest_t {
        return digest_finish(&mut self.handle_);
    }
}
//|
//| // --- sha256
//|
//| tr_sha256::tr_sha256()
//|     : handle_{ EVP_MD_CTX_create() }
//| {
//|     clear();
//| }
impl tr_sha256 {
    pub fn new() -> Self {
        Self { handle_: Sha256::new() }
    }
}
//|
//| tr_sha256::~tr_sha256()
//| {
//|     EVP_MD_CTX_destroy(handle_);
//| }
// [no-equivalent: the openssl crate's Sha256 frees its context in its own Drop]
//|
//| void tr_sha256::clear()
//| {
//|     EVP_DigestInit_ex(handle_, EVP_sha256(), nullptr);
//| }
impl tr_sha256 {
    pub fn clear(&mut self) {
        self.handle_ = Sha256::new();
    }
}
//|
//| void tr_sha256::add(void const* data, size_t data_length)
//| {
//|     digest_add_bytes(handle_, data, data_length);
//| }
// [no-equivalent: BUG-49 (A12-B1) slice form of tr_sha256::add; the raw-pointer tr_sha256::add stays: test-only caller left (crypto_utils.rs sha_add_slice_matches_add); removal belongs to DC (TEST-ONLY)]
impl tr_sha256 {
    pub fn add_slice(&mut self, data: &[u8]) {
        self.handle_.update_bytes(data);
    }
}
impl tr_sha256 {
    pub fn add(&mut self, data: *const c_void, data_length: usize) {
        digest_add_bytes(&mut self.handle_, data, data_length);
    }
}
//|
//| tr_sha256_digest_t tr_sha256::finish()
//| {
//|     auto digest = digest_finish<tr_sha256_digest_t>(handle_);
//|     clear();
//|     return digest;
//| }
impl tr_sha256 {
    pub fn finish(&mut self) -> tr_sha256_digest_t {
        return digest_finish(&mut self.handle_);
    }
}
//|
//| // --- x509
//|
//| tr_x509_store_t tr_ssl_get_x509_store(tr_ssl_ctx_t handle)
//| {
//|     if (handle == nullptr)
//|     {
//|         return nullptr;
//|     }
//|
//|     return SSL_CTX_get_cert_store(static_cast<SSL_CTX const*>(handle));
//| }
// [no-equivalent: UNS-25 dead code removed; nothing calls the x509 functions (no caller, no test), listed for DC-02]
//|
//| bool tr_x509_store_add(tr_x509_store_t handle, tr_x509_cert_t cert)
//| {
//|     TR_ASSERT(handle != nullptr);
//|     TR_ASSERT(cert != nullptr);
//|
//|     return check_result(X509_STORE_add_cert(static_cast<X509_STORE*>(handle), static_cast<X509*>(cert)));
//| }
// [no-equivalent: UNS-25 dead code removed; nothing calls the x509 functions (no caller, no test), listed for DC-02]
//|
//| tr_x509_cert_t tr_x509_cert_new(void const* der, size_t der_length)
//| {
//|     TR_ASSERT(der != nullptr);
//|
//|     X509* const ret = d2i_X509(nullptr, reinterpret_cast<unsigned char const**>(&der), der_length);
//|
//|     if (ret == nullptr)
//|     {
//|         log_error();
//|     }
//|
//|     return ret;
//| }
// [no-equivalent: UNS-25 dead code removed; nothing calls the x509 functions (no caller, no test), listed for DC-02]
//|
//| void tr_x509_cert_free(tr_x509_cert_t handle)
//| {
//|     if (handle == nullptr)
//|     {
//|         return;
//|     }
//|
//|     X509_free(static_cast<X509*>(handle));
//| }
// [no-equivalent: UNS-25 dead code removed; nothing calls the x509 functions (no caller, no test), listed for DC-02]
//|
//| // --- rand
//|
//| bool tr_rand_buffer_crypto(void* buffer, size_t length)
//| {
//|     if (length == 0)
//|     {
//|         return true;
//|     }
//|
//|     TR_ASSERT(buffer != nullptr);
//|
//|     return check_result(RAND_bytes(static_cast<unsigned char*>(buffer), (int)length));
//| }
pub fn tr_rand_buffer_crypto(buffer: *mut c_void, length: usize) -> bool {
    if length == 0 {
        return true;
    }
    TR_ASSERT!(!buffer.is_null());
    // SAFETY: buffer points to length writable bytes (caller contract, asserted non-null above).
    let slice = unsafe { std::slice::from_raw_parts_mut(buffer as *mut u8, length) };
    return tr_rand_buffer_crypto_slice(slice);
}

// [no-equivalent: BUG-49 (A12-B1) slice form of tr_rand_buffer_crypto, the safe API; the raw-pointer fn above delegates to it and stays for its remaining caller tests/uns25_openssl_oracle.rs:116-127 (null buffer with length 0 is true) and tr_rand_buffer]
pub fn tr_rand_buffer_crypto_slice(slice: &mut [u8]) -> bool {
    // [deviation: crypto_utils_openssl.008]
    // rand_bytes asserts len <= i32::MAX (RAND_bytes takes a C int): fill in i32::MAX chunks so a longer length does not panic (A12-B9, was crypto_utils_openssl.006)
    let mut ok = true;
    for chunk in slice.chunks_mut(i32::MAX as usize) {
        if let Err(stack) = openssl::rand::rand_bytes(chunk) {
            log_openssl_error(file!(), line!() as i32, &stack);
            ok = false;
        }
    }
    return ok;
}
