use crate::*;
//@ upstream: libtransmission/crypto-utils.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #ifndef TR_CRYPTO_UTILS_H
// [no-equivalent: include guard]
//| #define TR_CRYPTO_UTILS_H
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <limits>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <random> // for std::uniform_int_distribution<T>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t, tr_sha256_d...
use crate::tr_macros::*;
use crate::shim::*;
use std::os::raw::{c_char, c_void};
use base64::Engine as _;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
// [deviation: crypto_utils.004]
use crate::tr_strbuf::tr_strbuf;
use crate::crypto_utils_openssl::*;
use crate::crypto_utils_fallback::*;
//|
//| #if defined(WITH_CCRYPTO)
// [no-equivalent-block: inactive configuration (WITH_CCRYPTO)]
//| #include <CommonCrypto/CommonDigest.h>
//| using tr_sha1_context_t = CC_SHA1_CTX;
//| using tr_sha256_context_t = CC_SHA256_CTX;
//| #elif defined(WITH_MBEDTLS)
// [no-equivalent-block: inactive configuration (WITH_MBEDTLS)]
//| #include <mbedtls/sha1.h>
//| #include <mbedtls/sha256.h>
//| using tr_sha1_context_t = mbedtls_sha1_context;
//| using tr_sha256_context_t = mbedtls_sha256_context;
//| #elif defined(WITH_OPENSSL)
// [no-equivalent: preprocessor directive]
//| #include <openssl/evp.h>
//| using tr_sha1_context_t = EVP_MD_CTX*;
pub type tr_sha1_context_t = openssl::sha::Sha1;
//| using tr_sha256_context_t = EVP_MD_CTX*;
pub type tr_sha256_context_t = openssl::sha::Sha256;
//| #elif defined(WITH_WOLFSSL)
// [no-equivalent-block: inactive configuration (WITH_WOLFSSL)]
//| #include <wolfssl/options.h>
//| #include <wolfssl/wolfcrypt/sha.h>
//| #include <wolfssl/wolfcrypt/sha256.h>
//| using tr_sha1_context_t = wc_Sha;
//| using tr_sha256_context_t = wc_Sha256;
//| #else
// [no-equivalent-block: inactive configuration (WITH_OPENSSL)]
//| #error no crypto library specified
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /**
//|  * @addtogroup utils Utilities
//|  * @{
//|  */
//|
//| class tr_sha1
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_sha1();
// [no-equivalent: declaration; definition in source section]
//|     tr_sha1(tr_sha1&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_sha1(tr_sha1 const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_sha1& operator=(tr_sha1&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_sha1& operator=(tr_sha1 const&) = delete;
// [no-equivalent: deleted special member]
//|     ~tr_sha1();
// [no-equivalent: declaration; definition in source section]
//|
//|     void add(void const* data, size_t data_length);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] tr_sha1_digest_t finish();
// [no-equivalent: declaration; definition in source section]
//|     void clear();
// [no-equivalent: declaration; definition in source section]
//|
//|     template<typename... T>
//|     [[nodiscard]] static auto digest(T const&... args)
//|     {
impl tr_sha1 {
    pub fn digest<Args: tr_sha1__Args>(args: Args) -> tr_sha1_digest_t {
//|         auto context = tr_sha1{};
    let mut context = tr_sha1::new();
//|         (context.add(std::data(args), std::size(args)), ...);
    args.add_all(&mut context);
//|         return context.finish();
    return context.finish();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_sha1_context_t handle_;
// [no-equivalent: field; see struct tr_sha1 below]
//| };
// [gap: private field is read by the tr_sha1 members defined in crypto_utils_openssl.rs (another module); made pub(crate)]
pub struct tr_sha1 {
    pub(crate) handle_: tr_sha1_context_t,
}
// [gap: variadic static member template digest(); one tuple parameter plus the glue traits tr_sha1__Arg / tr_sha1__Args, as R4.6 prescribes for tr_strbuf]
pub trait tr_sha1__Arg {
    fn data_and_size(&self) -> (*const c_void, usize);
}
impl tr_sha1__Arg for [u8] {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.as_ptr() as *const c_void, self.len()) }
}
impl tr_sha1__Arg for Vec<u8> {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.as_ptr() as *const c_void, self.len()) }
}
impl<const K: usize> tr_sha1__Arg for [u8; K] {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.as_ptr() as *const c_void, self.len()) }
}
impl<const N: usize> tr_sha1__Arg for tr_strbuf<u8, N> {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.data__2() as *const c_void, self.size()) }
}
impl<T: tr_sha1__Arg + ?Sized> tr_sha1__Arg for &T {
    fn data_and_size(&self) -> (*const c_void, usize) { (**self).data_and_size() }
}
pub trait tr_sha1__Args {
    fn add_all(self, context: &mut tr_sha1);
}
macro_rules! tr_sha1__tuple_args {
    ($($T:ident $i:tt),*) => {
        impl<$($T: tr_sha1__Arg),*> tr_sha1__Args for ($($T,)*) {
            fn add_all(self, context: &mut tr_sha1) {
                $( { let (data, size) = self.$i.data_and_size(); context.add(data, size); } )*
            }
        }
    };
}
tr_sha1__tuple_args!(A0 0);
tr_sha1__tuple_args!(A0 0, A1 1);
tr_sha1__tuple_args!(A0 0, A1 1, A2 2);
tr_sha1__tuple_args!(A0 0, A1 1, A2 2, A3 3);
//|
//| class tr_sha256
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_sha256();
// [no-equivalent: declaration; definition in source section]
//|     tr_sha256(tr_sha256&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_sha256(tr_sha256 const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_sha256& operator=(tr_sha256&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_sha256& operator=(tr_sha256 const&) = delete;
// [no-equivalent: deleted special member]
//|     ~tr_sha256();
// [no-equivalent: declaration; definition in source section]
//|
//|     void add(void const* data, size_t data_length);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] tr_sha256_digest_t finish();
// [no-equivalent: declaration; definition in source section]
//|     void clear();
// [no-equivalent: declaration; definition in source section]
//|
//|     template<typename... T>
//|     [[nodiscard]] static auto digest(T const&... args)
//|     {
impl tr_sha256 {
    pub fn digest<Args: tr_sha256__Args>(args: Args) -> tr_sha256_digest_t {
//|         auto context = tr_sha256{};
    let mut context = tr_sha256::new();
//|         (context.add(std::data(args), std::size(args)), ...);
    args.add_all(&mut context);
//|         return context.finish();
    return context.finish();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_sha256_context_t handle_;
// [no-equivalent: field; see struct tr_sha256 below]
//| };
// [gap: private field is read by the tr_sha256 members defined in crypto_utils_openssl.rs (another module); made pub(crate)]
pub struct tr_sha256 {
    pub(crate) handle_: tr_sha256_context_t,
}
// [gap: variadic static member template digest(); one tuple parameter plus the glue traits tr_sha256__Arg / tr_sha256__Args, as R4.6 prescribes for tr_strbuf]
pub trait tr_sha256__Arg {
    fn data_and_size(&self) -> (*const c_void, usize);
}
impl tr_sha256__Arg for [u8] {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.as_ptr() as *const c_void, self.len()) }
}
impl tr_sha256__Arg for Vec<u8> {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.as_ptr() as *const c_void, self.len()) }
}
impl<const K: usize> tr_sha256__Arg for [u8; K] {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.as_ptr() as *const c_void, self.len()) }
}
impl<const N: usize> tr_sha256__Arg for tr_strbuf<u8, N> {
    fn data_and_size(&self) -> (*const c_void, usize) { (self.data__2() as *const c_void, self.size()) }
}
impl<T: tr_sha256__Arg + ?Sized> tr_sha256__Arg for &T {
    fn data_and_size(&self) -> (*const c_void, usize) { (**self).data_and_size() }
}
pub trait tr_sha256__Args {
    fn add_all(self, context: &mut tr_sha256);
}
macro_rules! tr_sha256__tuple_args {
    ($($T:ident $i:tt),*) => {
        impl<$($T: tr_sha256__Arg),*> tr_sha256__Args for ($($T,)*) {
            fn add_all(self, context: &mut tr_sha256) {
                $( { let (data, size) = self.$i.data_and_size(); context.add(data, size); } )*
            }
        }
    };
}
tr_sha256__tuple_args!(A0 0);
tr_sha256__tuple_args!(A0 0, A1 1);
tr_sha256__tuple_args!(A0 0, A1 1, A2 2);
tr_sha256__tuple_args!(A0 0, A1 1, A2 2, A3 3);
//|
//| /** @brief Opaque SSL context type. */
//| using tr_ssl_ctx_t = void*;
pub type tr_ssl_ctx_t = *mut c_void;
//| /** @brief Opaque X509 certificate store type. */
//| using tr_x509_store_t = void*;
pub type tr_x509_store_t = *mut c_void;
//| /** @brief Opaque X509 certificate type. */
//| using tr_x509_cert_t = void*;
pub type tr_x509_cert_t = *mut c_void;
//|
//| /**
//|  * @brief Get X509 certificate store from SSL context.
//|  */
//| tr_x509_store_t tr_ssl_get_x509_store(tr_ssl_ctx_t handle);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Add certificate to X509 certificate store.
//|  */
//| bool tr_x509_store_add(tr_x509_store_t handle, tr_x509_cert_t cert);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Allocate and initialize new X509 certificate from DER-encoded buffer.
//|  */
//| tr_x509_cert_t tr_x509_cert_new(void const* der, size_t der_length);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Free X509 certificate returned by @ref tr_x509_cert_new.
//|  */
//| void tr_x509_cert_free(tr_x509_cert_t handle);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Fill a buffer with random bytes.
//|  */
//| void tr_rand_buffer(void* buffer, size_t length);
// [no-equivalent: declaration; definition in source section]
//|
//| // Client code should use `tr_rand_buffer()`.
//| // These helpers are only exposed here to permit open-box tests.
//| bool tr_rand_buffer_crypto(void* buffer, size_t length);
// [no-equivalent: declaration; definition in source section]
//| void tr_rand_buffer_std(void* buffer, size_t length);
// [no-equivalent: declaration; definition in source section]
//|
//| template<typename T>
//| T tr_rand_obj()
//| {
/// Types that can be filled from random bytes: every bit pattern is a valid value.
/// Sealed (A12-B4): only the integers and byte arrays below implement it, so bool, char, enums, references and NonZero are rejected at compile time.
pub trait RandBytes: rand_bytes_sealed::Sealed + Sized {
    const SIZE: usize;
    fn from_ne_bytes_slice(bytes: &[u8]) -> Self;
}
mod rand_bytes_sealed {
    pub trait Sealed {}
}
macro_rules! rand_bytes_int {
    ($($T:ty),*) => {$(
        impl rand_bytes_sealed::Sealed for $T {}
        impl RandBytes for $T {
            const SIZE: usize = std::mem::size_of::<$T>();
            fn from_ne_bytes_slice(bytes: &[u8]) -> Self {
                <$T>::from_ne_bytes(bytes.try_into().expect("RandBytes: wrong length"))
            }
        }
    )*};
}
rand_bytes_int!(u8, u16, u32, u64, usize);
impl<const N: usize> rand_bytes_sealed::Sealed for [u8; N] {}
impl<const N: usize> RandBytes for [u8; N] {
    const SIZE: usize = N;
    fn from_ne_bytes_slice(bytes: &[u8]) -> Self {
        let mut out = [0u8; N];
        out.copy_from_slice(bytes);
        out
    }
}
// [deviation: crypto_utils.006]
// [deviation: crypto_utils.008] tr_rand_obj bound is the sealed RandBytes trait; value built from random bytes, no mem::zeroed (BUG-45)
pub fn tr_rand_obj<T: RandBytes>() -> T {
//|     auto t = T{};
    // [A12-B4] no mem::zeroed: the value is built from random bytes only, so no invalid bit pattern is ever formed
    let mut bytes = vec![0u8; T::SIZE];
//|     tr_rand_buffer(&t, sizeof(T));
    tr_rand_buffer_slice(&mut bytes);
//|     return t;
    let t: T = T::from_ne_bytes_slice(&bytes);
    return t;
//| }
}
//|
//| /**
//|  * @brief Generate a SSHA password from its plaintext source.
//|  */
//| [[nodiscard]] std::string tr_ssha1(std::string_view plaintext);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Return true if this is salted text, false otherwise
//|  */
//| [[nodiscard]] bool tr_ssha1_test(std::string_view text);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Validate a test password against the a ssha1 password.
//|  */
//| [[nodiscard]] bool tr_ssha1_matches(std::string_view ssha1, std::string_view plaintext);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Translate null-terminated string into base64.
//|  * @return a new std::string with the encoded contents
//|  */
//| [[nodiscard]] std::string tr_base64_encode(std::string_view input);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Translate a character range from base64 into raw form.
//|  * @return a new std::string with the decoded contents.
//|  */
//| [[nodiscard]] std::string tr_base64_decode(std::string_view input);
// [no-equivalent: declaration; definition in source section]
//|
//| using tr_sha1_string = tr_strbuf<char, (sizeof(tr_sha1_digest_t) * 2U) + 1U>;
pub type tr_sha1_string = tr_strbuf<u8, { (std::mem::size_of::<tr_sha1_digest_t>().wrapping_mul(2)).wrapping_add(1) }>;
//|
//| /**
//|  * @brief Generate an ascii hex string for a sha1 digest.
//|  */
//| [[nodiscard]] tr_sha1_string tr_sha1_to_string(tr_sha1_digest_t const& digest);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Generate a sha1 digest from a hex string.
//|  */
//| [[nodiscard]] std::optional<tr_sha1_digest_t> tr_sha1_from_string(std::string_view hex);
// [no-equivalent: declaration; definition in source section]
//|
//| using tr_sha256_string = tr_strbuf<char, (sizeof(tr_sha256_digest_t) * 2U) + 1U>;
pub type tr_sha256_string = tr_strbuf<u8, { (std::mem::size_of::<tr_sha256_digest_t>().wrapping_mul(2)).wrapping_add(1) }>;
//|
//| /**
//|  * @brief Generate an ascii hex string for a sha256 digest.
//|  */
//| [[nodiscard]] tr_sha256_string tr_sha256_to_string(tr_sha256_digest_t const& digest);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Generate a sha256 digest from a hex string.
//|  */
//| [[nodiscard]] std::optional<tr_sha256_digest_t> tr_sha256_from_string(std::string_view hex);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Calculate CRC32-C checksum for a buffer.
//|  */
//| [[nodiscard]] uint32_t tr_crc32c(void const* data, size_t count);
// [no-equivalent: declaration; definition in source section]
//|
//| // Convenience utility to efficiently get many random small values.
//| // Use this instead of making a lot of calls to tr_rand_int().
//| template<typename T = uint8_t, size_t N = 1024U>
//| class tr_salt_shaker // NOLINT(cppcoreguidelines-pro-type-member-init): buf doesn't need to be initialised
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] auto operator()() noexcept
//|     {
impl<T: RandBytes + Copy, const N: usize> tr_salt_shaker<T, N> {
    pub fn operator_call(&mut self) -> T {
//|         if (pos_ == std::size(buf_))
//|         {
        if self.pos_ == self.buf_.len() {
//|             pos_ = 0U;
            self.pos_ = 0;
//|         }
        }
//|
//|         if (pos_ == 0U)
//|         {
        if self.pos_ == 0 {
//|             tr_rand_buffer(std::data(buf_), std::size(buf_) * sizeof(T));
            tr_rand_buffer(self.buf_.as_mut_ptr() as *mut c_void, self.buf_.len().wrapping_mul(std::mem::size_of::<T>()));
//|         }
        }
//|
//|         return buf_[pos_++];
        let __pos = self.pos_;
        self.pos_ = self.pos_.wrapping_add(1);
        return self.buf_[__pos];
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     size_t pos_ = 0;
// [no-equivalent: field; see struct tr_salt_shaker below]
//|     std::array<T, N> buf_;
// [no-equivalent: field; see struct tr_salt_shaker below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_salt_shaker<T = u8, const N: usize = 1024> {
    pos_: usize,
    buf_: [T; N],
}
// [gap: implicit default constructor of a class with no user constructor; Default glue stands in for `tr_salt_shaker<>{}` (buf_ is zero-filled instead of indeterminate)]
impl<T: Copy + Default, const N: usize> Default for tr_salt_shaker<T, N> {
    fn default() -> Self { Self { pos_: 0, buf_: [T::default(); N] } }
}
//|
//| // UniformRandomBitGenerator impl that uses `tr_rand_buffer()`.
//| // See https://en.cppreference.com/w/cpp/named_req/UniformRandomBitGenerator
//| template<typename T, size_t N = 1024U>
//| class tr_urbg
//| {
//| public:
// [no-equivalent: access specifier]
//|     using result_type = T;
pub type tr_urbg__result_type<T> = T;
//|     static_assert(!std::numeric_limits<T>::is_signed);
// [no-equivalent: static_assert]
//|
//|     [[nodiscard]] static constexpr T min() noexcept
//|     {
impl<T: CInt, const N: usize> tr_urbg<T, N> {
    pub fn min() -> T {
//|         return std::numeric_limits<T>::min();
        return T::MIN;
//|     }
    }
}
//|
//|     [[nodiscard]] static constexpr T max() noexcept
//|     {
impl<T: CInt, const N: usize> tr_urbg<T, N> {
    pub fn max() -> T {
//|         return std::numeric_limits<T>::max();
        return T::MAX;
//|     }
    }
}
//|
//|     [[nodiscard]] T operator()() noexcept
//|     {
impl<T: RandBytes + Copy, const N: usize> tr_urbg<T, N> {
    pub fn operator_call(&mut self) -> T {
//|         return buf_();
        return self.buf_.operator_call();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_salt_shaker<T, N> buf_;
// [no-equivalent: field; see struct tr_urbg below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_urbg<T, const N: usize = 1024> {
    buf_: tr_salt_shaker<T, N>,
}
// [gap: implicit default constructor of a class with no user constructor; Default glue stands in for `tr_urbg<T>{}`]
impl<T: Copy + Default, const N: usize> Default for tr_urbg<T, N> {
    fn default() -> Self { Self { buf_: tr_salt_shaker::<T, N>::default() } }
}
//|
//| /**
//|  * @brief Returns a random number in the range of [0...upper_bound).
//|  */
//| template<class T>
//| [[nodiscard]] T tr_rand_int(T upper_bound)
//| {
pub fn tr_rand_int<T: tr_rand_int__Impl>(upper_bound: T) -> T {
//|     static_assert(!std::is_signed<T>());
// [no-equivalent: static_assert]
//|     using dist_type = std::uniform_int_distribution<T>;
// [no-equivalent: std::uniform_int_distribution is implemented inline in the per-type impls of tr_rand_int__Impl below]
//|
//|     thread_local auto rng = tr_urbg<T>{};
// [no-equivalent: thread_local state lives in the per-type impls of tr_rand_int__Impl below]
// [gap: thread_local variable in a function template; one thread_local per instantiation, written in tr_rand_int__Impl]
//|     thread_local auto dist = dist_type{};
// [no-equivalent: stateless distribution object; see tr_rand_int__Impl below]
//|     return dist(rng, typename dist_type::param_type(0, upper_bound - 1));
    // [upstream-bug: UB-crypto_utils-001]
    return T::tr_rand_int_impl(upper_bound);
//| }
}
pub trait tr_rand_int__Impl: Copy {
    fn tr_rand_int_impl(upper_bound: Self) -> Self;
}
// The instantiations used upstream are unsigned int and size_t; the narrower ones are for completeness.
macro_rules! tr_rand_int__impl {
    ($T:ty, $W:ty) => {
        impl tr_rand_int__Impl for $T {
            fn tr_rand_int_impl(upper_bound: $T) -> $T {
                thread_local! {
                    static rng: std::cell::RefCell<tr_urbg<$T, 1024>> = std::cell::RefCell::new(tr_urbg::<$T, 1024>::default());
                }
                // fixes UB-crypto_utils-001 (see tr_rand_int): upstream's upper_bound - 1 wraps for 0, so 0 must return 0 here
                if upper_bound == 0 {
                    return 0;
                }
                // [deviation: crypto_utils.002]
                // std::uniform_int_distribution<T>::operator()(rng, param_type(0, upper_bound - 1)) is replaced by shim::random::uniform_int_below
                return rng.with(|r| {
                    let mut r = r.borrow_mut();
                    uniform_int_below::<$T, $W>(upper_bound.wrapping_sub(1), || r.operator_call())
                });
            }
        }
    };
}
tr_rand_int__impl!(u8, u16);
tr_rand_int__impl!(u16, u32);
tr_rand_int__impl!(u32, u64);
tr_rand_int__impl!(u64, u128);
tr_rand_int__impl!(usize, u128);
//|
//| /** @} */
//|
//| #endif /* TR_CRYPTO_UTILS_H */
// [no-equivalent: include guard]

//@ upstream: libtransmission/crypto-utils.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cctype>
// [no-equivalent: #include of C++ standard library]
use libc;
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <random>
// [no-equivalent: #include of C++ standard library]
// [deviation: crypto_utils.003]
// std::mt19937, std::random_device and std::uniform_int_distribution are replaced by shim::random (libstdc++ algorithms).
use crate::shim::random::*;
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| extern "C"
// [no-equivalent: linkage specification]
//| {
// [no-equivalent: linkage specification]
//| #include <b64/cdecode.h>
// [no-equivalent: libb64 is replaced by the base64 crate (UNS-21); tr-libb64-sys stays linked as the test oracle]
//| #include <b64/cencode.h>
// [no-equivalent: libb64 is replaced by the base64 crate (UNS-21)]
//|
//| #include <crc32iscsi.h>
// [no-equivalent: the C crcany crc32c is no longer called; tr-crcany-sys stays linked as the test oracle of p6_u16_tests]
//| }
// [no-equivalent: linkage specification]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/crypto-utils.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
// [no-equivalent: already imported]
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| constexpr auto TrSha1DigestStrlen = size_t{ 40 };
const TrSha1DigestStrlen: usize = 40;
//|
//| constexpr auto TrSha256DigestStrlen = size_t{ 64 };
const TrSha256DigestStrlen: usize = 64;
//|
//| namespace ssha1_impl
//| {
mod ssha1_impl {
    use super::*;
//|
//| auto constexpr DigestStringSize = TrSha1DigestStrlen;
    pub const DigestStringSize: usize = TrSha1DigestStrlen;
//| auto constexpr SaltedPrefix = "{"sv;
    pub const SaltedPrefix: &[u8] = sv!("{");
//|
//| std::string tr_salt(std::string_view plaintext, std::string_view salt)
//| {
    pub fn tr_salt(plaintext: &[u8], salt: &[u8]) -> Vec<u8> {
//|     static_assert(DigestStringSize == 40);
        const _: () = assert!(DigestStringSize == 40);
//|
//|     // build a sha1 digest of the original content and the salt
//|     auto const digest = tr_sha1::digest(plaintext, salt);
        let digest = tr_sha1::digest((plaintext, salt));
//|
//|     // convert it to a string. string holds three parts:
//|     // DigestPrefix, stringified digest of plaintext + salt, and the salt.
//|     return fmt::format("{:s}{:s}{:s}", SaltedPrefix, tr_sha1_to_string(digest), salt);
        return bformat!("{}{}{}", B(SaltedPrefix), tr_sha1_to_string(&digest), B(salt));
//| }
    }
//|
//| } // namespace ssha1_impl
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::string tr_ssha1(std::string_view plaintext)
//| {
pub fn tr_ssha1(plaintext: &[u8]) -> Vec<u8> {
//|     using namespace ssha1_impl;
    use ssha1_impl::*;
//|
//|     // build an array of random Salter chars
//|     auto constexpr Salter = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ./"sv;
    const Salter: &[u8] = sv!("0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ./");
//|     static_assert(std::size(Salter) == 64);
    const _: () = assert!(Salter.len() == 64);
//|     auto constexpr SaltSize = size_t{ 8 };
    const SaltSize: usize = 8;
//|     auto salt = tr_rand_obj<std::array<char, SaltSize>>();
    let mut salt = tr_rand_obj::<[u8; SaltSize]>();
//|     std::transform(
//|         std::begin(salt),
//|         std::end(salt),
//|         std::begin(salt),
//|         [&Salter](auto ch) { return Salter[ch % std::size(Salter)]; });
    // [gap: stl transform]
    {
        let __f = |ch: u8| -> u8 { Salter[((ch as i32) as usize) % Salter.len()] };
        for __e in salt.iter_mut() {
            *__e = __f(*__e);
        }
    }
//|
//|     return tr_salt(plaintext, std::string_view{ std::data(salt), std::size(salt) });
    return tr_salt(plaintext, &salt[..]);
//| }
}
//|
//| bool tr_ssha1_test(std::string_view text)
//| {
pub fn tr_ssha1_test(text: &[u8]) -> bool {
//|     using namespace ssha1_impl;
    use ssha1_impl::*;
//|
//|     return tr_strv_starts_with(text, SaltedPrefix) && std::size(text) >= std::size(SaltedPrefix) + DigestStringSize;
    return tr_strv_starts_with__2(text, SaltedPrefix) && text.len() >= SaltedPrefix.len().wrapping_add(DigestStringSize);
//| }
}
//|
/// Constant-time byte comparison (A12-B8): no early exit on the first differing byte.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let diff = a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y));
    std::hint::black_box(diff) == 0
}
//| bool tr_ssha1_matches(std::string_view ssha1, std::string_view plaintext)
//| {
// [deviation: crypto_utils.009] salted-hash compare is constant time (ct_eq, black_box fold) (BUG-45)
pub fn tr_ssha1_matches(ssha1: &[u8], plaintext: &[u8]) -> bool {
//|     using namespace ssha1_impl;
    use ssha1_impl::*;
//|
//|     if (!tr_ssha1_test(ssha1))
//|     {
    if !tr_ssha1_test(ssha1) {
//|         return false;
        return false;
//|     }
    }
//|
//|     auto const salt = ssha1.substr(std::size(SaltedPrefix) + DigestStringSize);
    let salt = &ssha1[SaltedPrefix.len().wrapping_add(DigestStringSize)..];
//|     return tr_salt(plaintext, salt) == ssha1;
    // [A12-B8] constant-time compare of the RPC password hash
    let computed = tr_salt(plaintext, salt);
    return ct_eq(&computed, ssha1);
//| }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace base64_impl
//| {
mod base64_impl {
    use super::*;
    use base64::alphabet::STANDARD;
    use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig};
    use base64::engine::DecodePaddingMode;

    /// Standard alphabet, padded output, padding optional on input, trailing bits ignored (libb64 behaviour).
    pub fn engine() -> GeneralPurpose {
        GeneralPurpose::new(
            &STANDARD,
            GeneralPurposeConfig::new()
                .with_encode_padding(true)
                .with_decode_padding_mode(DecodePaddingMode::Indifferent)
                .with_decode_allow_trailing_bits(true),
        )
    }

    /// A byte libb64 decodes to a sextet: `A-Za-z0-9+/` ('=' and everything else is skipped).
    pub fn is_alphabet(c: u8) -> bool {
        c.is_ascii_alphanumeric() || c == b'+' || c == b'/'
    }
//|
//| constexpr size_t base64AllocSize(std::string_view input)
//| {
    #[allow(dead_code)]
    pub fn base64AllocSize(input: &[u8]) -> usize {
//|     size_t ret_length = 4 * ((std::size(input) + 2) / 3); // NOLINT misc-const-correctness
        let mut ret_length: usize = 4usize.wrapping_mul((input.len().wrapping_add(2)) / 3);
//| #ifdef USE_SYSTEM_B64
// [no-equivalent-block: inactive configuration (USE_SYSTEM_B64)]
//|     // Additional space is needed for newlines if we're using unpatched libb64
//|     ret_length += ret_length / 72 + 1;
//| #endif
// [no-equivalent: preprocessor directive]
//|     return ret_length * 8;
        return ret_length.wrapping_mul(8);
//| }
    }
//|
//| } // namespace base64_impl
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::string tr_base64_encode(std::string_view input)
//| {
// [gap: encode/decode run on the `base64` crate with a libb64 parity shim (UNS-21); the libb64 FFI is gone]
pub fn tr_base64_encode(input: &[u8]) -> Vec<u8> {
//|     using namespace base64_impl;
//|
//|     auto buf = std::vector<char>(base64AllocSize(input));
//|     auto state = base64_encodestate{};
//|     base64_init_encodestate(&state);
//|     size_t len = base64_encode_block(std::data(input), std::size(input), std::data(buf), &state);
//|     len += base64_encode_blockend(std::data(buf) + len, &state);
//|     auto str = std::string{};
//|     std::copy_if(
//|         std::data(buf),
//|         std::data(buf) + len,
//|         std::back_inserter(str),
//|         [](auto ch) { return !tr_strv_contains("\r\n"sv, ch); });
//|     return str;
    base64_impl::engine().encode(input).into_bytes()
//| }
}
//|
//| std::string tr_base64_decode(std::string_view input)
//| {
pub fn tr_base64_decode(input: &[u8]) -> Vec<u8> {
//|     auto buf = std::vector<char>(std::size(input) + 8);
//|     auto state = base64_decodestate{};
//|     base64_init_decodestate(&state);
//|     size_t const len = base64_decode_block(std::data(input), std::size(input), std::data(buf), &state);
//|     return std::string{ std::data(buf), len };
    // libb64 parity: bytes outside the alphabet (and '=') are skipped, a lone trailing sextet yields nothing, trailing bits are dropped
    let mut sextets: Vec<u8> = input.iter().copied().filter(|&c| base64_impl::is_alphabet(c)).collect();
    if sextets.len() % 4 == 1 {
        sextets.pop();
    }
    base64_impl::engine().decode(&sextets).unwrap_or_default()
//| }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace hex_impl
//| {
mod hex_impl {
    use super::*;
//|
//| template<typename InIt, typename OutIt>
//| constexpr void tr_binary_to_hex(InIt begin, InIt end, OutIt out)
//| {
    // [gap: iterator type parameters; InIt is fixed to *const u8 (the only instantiation, std::begin/std::end of a digest array) and OutIt is the glue trait tr_binary_to_hex__OutIt]
    pub fn tr_binary_to_hex<OutIt: tr_binary_to_hex__OutIt>(mut begin: *const u8, end: *const u8, mut out: OutIt) {
//|     auto constexpr Hex = "0123456789abcdef"sv;
        const Hex: &[u8] = sv!("0123456789abcdef");
//|
//|     while (begin != end)
//|     {
        while begin != end {
//|         auto const val = static_cast<unsigned int>(*begin++);
            // SAFETY: begin is inside the live range [begin, end), as upstream.
            let val: u32 = (unsafe { *begin }) as u32;
            begin = begin.wrapping_add(1);
//|         *out++ = Hex[val >> 4];
            out.insert(Hex[(val >> 4) as usize]);
//|         *out++ = Hex[val & 0xF];
            out.insert(Hex[(val & 0xF) as usize]);
//|     }
        }
//| }
    }
    // `*out++ = c` on a std::back_insert_iterator
    pub trait tr_binary_to_hex__OutIt {
        fn insert(&mut self, value: u8);
    }
    impl<'a, const N: usize> tr_binary_to_hex__OutIt for &'a mut tr_strbuf<u8, N> {
        fn insert(&mut self, value: u8) { self.push_back(&value); }
    }
//|
//| constexpr void tr_hex_to_binary(char const* input, void* voutput, size_t byte_length)
//| {
    pub fn tr_hex_to_binary(mut input: *const c_char, voutput: *mut c_void, byte_length: usize) {
//|     auto constexpr Hex = "0123456789abcdef"sv;
        const Hex: &[u8] = sv!("0123456789abcdef");
//|
//|     auto* output = static_cast<uint8_t*>(voutput);
        let mut output: *mut u8 = voutput as *mut u8;
//|
//|     for (size_t i = 0; i < byte_length; ++i)
//|     {
        {
            let mut i: usize = 0;
            while i < byte_length {
//|         auto const upper_nibble = Hex.find(std::tolower(*input++));
                // SAFETY: input points to at least 2 * byte_length readable chars (caller contract, as upstream); tolower has no preconditions.
                let upper_nibble: usize = sv_find(Hex, &(unsafe { libc::tolower(*input as i32) } as u8));
                input = input.wrapping_add(1);
//|         auto const lower_nibble = Hex.find(std::tolower(*input++));
                // SAFETY: as above.
                let lower_nibble: usize = sv_find(Hex, &(unsafe { libc::tolower(*input as i32) } as u8));
                input = input.wrapping_add(1);
//|         *output++ = (uint8_t)((upper_nibble << 4) | lower_nibble);
                // SAFETY: output points to at least byte_length writable bytes (caller contract, as upstream).
                unsafe { *output = ((upper_nibble << 4) | lower_nibble) as u8; }
                output = output.wrapping_add(1);
//|     }
                i = i.wrapping_add(1);
            }
        }
//| }
    }
//|
//| } // namespace hex_impl
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_sha1_string tr_sha1_to_string(tr_sha1_digest_t const& digest)
//| {
pub fn tr_sha1_to_string(digest: &tr_sha1_digest_t) -> tr_sha1_string {
//|     using namespace hex_impl;
    use hex_impl::*;
//|
//|     auto str = tr_sha1_string{};
    let mut str = tr_sha1_string::new();
//|     tr_binary_to_hex(std::begin(digest), std::end(digest), std::back_inserter(str));
    tr_binary_to_hex(digest.as_ptr(), digest.as_ptr().wrapping_add(digest.len()), &mut str);
//|     TR_ASSERT(std::size(str) == TrSha1DigestStrlen);
    TR_ASSERT!(str.size() == TrSha1DigestStrlen);
//|     return str;
    return str;
//| }
}
//|
//| tr_sha256_string tr_sha256_to_string(tr_sha256_digest_t const& digest)
//| {
pub fn tr_sha256_to_string(digest: &tr_sha256_digest_t) -> tr_sha256_string {
//|     using namespace hex_impl;
    use hex_impl::*;
//|
//|     auto str = tr_sha256_string{};
    let mut str = tr_sha256_string::new();
//|     tr_binary_to_hex(std::begin(digest), std::end(digest), std::back_inserter(str));
    tr_binary_to_hex(digest.as_ptr(), digest.as_ptr().wrapping_add(digest.len()), &mut str);
//|     TR_ASSERT(std::size(str) == TrSha256DigestStrlen);
    TR_ASSERT!(str.size() == TrSha256DigestStrlen);
//|     return str;
    return str;
//| }
}
//|
//| std::optional<tr_sha1_digest_t> tr_sha1_from_string(std::string_view hex)
//| {
pub fn tr_sha1_from_string(hex: &[u8]) -> Option<tr_sha1_digest_t> {
//|     using namespace hex_impl;
    use hex_impl::*;
//|
//|     if (std::size(hex) != TrSha1DigestStrlen)
//|     {
    if hex.len() != TrSha1DigestStrlen {
//|         return {};
        return None;
//|     }
    }
//|
//|     if (!std::all_of(std::begin(hex), std::end(hex), [](unsigned char ch) { return isxdigit(ch); }))
//|     {
    if !hex.iter().all(|&ch: &u8| {
        // SAFETY: isxdigit has no preconditions for an unsigned char value.
        unsafe { libc::isxdigit(ch as i32) != 0 }
    }) {
//|         return {};
        return None;
//|     }
    }
//|
//|     auto digest = tr_sha1_digest_t{};
    let mut digest: tr_sha1_digest_t = Default::default();
//|     tr_hex_to_binary(std::data(hex), std::data(digest), std::size(digest));
    tr_hex_to_binary(hex.as_ptr() as *const c_char, digest.as_mut_ptr() as *mut c_void, digest.len());
//|     return digest;
    return Some(digest);
//| }
}
//|
//| std::optional<tr_sha256_digest_t> tr_sha256_from_string(std::string_view hex)
//| {
pub fn tr_sha256_from_string(hex: &[u8]) -> Option<tr_sha256_digest_t> {
//|     using namespace hex_impl;
    use hex_impl::*;
//|
//|     if (std::size(hex) != TrSha256DigestStrlen)
//|     {
    if hex.len() != TrSha256DigestStrlen {
//|         return {};
        return None;
//|     }
    }
//|
//|     if (!std::all_of(std::begin(hex), std::end(hex), [](unsigned char ch) { return isxdigit(ch); }))
//|     {
    if !hex.iter().all(|&ch: &u8| {
        // SAFETY: isxdigit has no preconditions for an unsigned char value.
        unsafe { libc::isxdigit(ch as i32) != 0 }
    }) {
//|         return {};
        return None;
//|     }
    }
//|
//|     auto digest = tr_sha256_digest_t{};
    let mut digest: tr_sha256_digest_t = Default::default();
//|     tr_hex_to_binary(std::data(hex), std::data(digest), std::size(digest));
    tr_hex_to_binary(hex.as_ptr() as *const c_char, digest.as_mut_ptr() as *mut c_void, digest.len());
//|     return digest;
    return Some(digest);
//| }
}
//|
// [deviation: crypto_utils.007] table-driven CRC-32C (Castagnoli, reflected 0x82F63B78, init and xorout 0xFFFFFFFF), replaces crcany
const CRC32C_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0x82F6_3B78 } else { c >> 1 };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

fn crc32c_table(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &b| (crc >> 8) ^ CRC32C_TABLE[((crc ^ b as u32) & 0xff) as usize])
}

//| uint32_t tr_crc32c(void const* data, size_t count)
//| {
pub fn tr_crc32c(data: *const c_void, count: usize) -> u32 {
//|     return crc32iscsi_byte(0U, data, count);
    // [deviation: crypto_utils.007]
    if data.is_null() {
        return 0;
    }
    // SAFETY: data is non-null and points to count readable bytes (caller contract, as upstream).
    return crc32c_table(unsafe { std::slice::from_raw_parts(data as *const u8, count) });
//| }
}

// [no-equivalent: BUG-49 (A12-B1) slice form of tr_crc32c, the safe API; the raw-pointer fn stays for peer_mgr.rs]
pub fn tr_crc32c_slice(data: &[u8]) -> u32 {
    crc32c_table(data)
}
//|
//| // fallback implementation in case the system crypto library's RNG fails
//| void tr_rand_buffer_std(void* buffer, size_t length)
//| {
pub fn tr_rand_buffer_std(buffer: *mut c_void, length: usize) {
//|     static thread_local auto gen = std::mt19937{ std::random_device{}() };
    thread_local! {
        static r#gen: std::cell::RefCell<std_mt19937> = std::cell::RefCell::new(std_mt19937::new(std_random_device::new().operator_call()));
    }
//|     static thread_local auto dist = std::uniform_int_distribution<unsigned long long>{};
// [no-equivalent: stateless distribution object; see std_uniform_int_distribution_ull]
//|
//|     for (auto *walk = static_cast<uint8_t*>(buffer), *end = walk + length; walk < end;)
//|     {
    {
        let mut walk: *mut u8 = buffer as *mut u8;
        // SAFETY: walk + length is one past the end of the length-byte buffer the caller passed.
        let end: *mut u8 = unsafe { walk.add(length) };
        while walk < end {
//|         auto const tmp = dist(gen);
            let tmp: u64 = r#gen.with(|g| std_uniform_int_distribution_ull(&mut g.borrow_mut()));
//|         auto const step = std::min(sizeof(tmp), static_cast<size_t>(end - walk));
            // SAFETY: walk and end point into the same buffer, with walk <= end by the loop condition.
            let step: usize = std::cmp::min(std::mem::size_of_val(&tmp), (unsafe { end.offset_from(walk) }) as usize);
//|         walk = std::copy_n(reinterpret_cast<uint8_t const*>(&tmp), step, walk);
            // SAFETY: tmp is a live u64 of at least step bytes and walk has at least step writable bytes left (step <= end - walk).
            unsafe {
                std::ptr::copy_nonoverlapping(&tmp as *const u64 as *const u8, walk, step);
                walk = walk.add(step);
            }
//|     }
        }
    }
//| }
}
//|
// [no-equivalent: BUG-49 (A12-B1) slice form of tr_rand_buffer_std, the safe API; same generator draws as the raw-pointer fn (one u64 per 8 bytes)]
pub fn tr_rand_buffer_std_slice(buffer: &mut [u8]) {
    thread_local! {
        static gen_slice: std::cell::RefCell<std_mt19937> = std::cell::RefCell::new(std_mt19937::new(std_random_device::new().operator_call()));
    }
    for walk in buffer.chunks_mut(std::mem::size_of::<u64>()) {
        let tmp: u64 = gen_slice.with(|g| std_uniform_int_distribution_ull(&mut g.borrow_mut()));
        walk.copy_from_slice(&tmp.to_ne_bytes()[..walk.len()]);
    }
}
//| void tr_rand_buffer(void* buffer, size_t length)
//| {
pub fn tr_rand_buffer(buffer: *mut c_void, length: usize) {
//|     if (!tr_rand_buffer_crypto(buffer, length))
//|     {
    if !tr_rand_buffer_crypto(buffer, length) {
//|         tr_rand_buffer_std(buffer, length);
        tr_rand_buffer_std(buffer, length);
//|     }
    }
//| }
}

// [no-equivalent: BUG-49 (A12-B1) slice form of tr_rand_buffer, the safe API; the raw-pointer fn stays for session.rs, peer_mgr.rs, tr_dht.rs and tests]
pub fn tr_rand_buffer_slice(buffer: &mut [u8]) {
    if !tr_rand_buffer_crypto_slice(buffer) {
        tr_rand_buffer_std_slice(buffer);
    }
}

// BUG-49 (A12-B1): the slice forms are the safe API; they agree with the raw-pointer forms
#[cfg(test)]
mod bug49_slice_tests {
    use super::*;

    #[test]
    fn crc32c_slice_matches_the_raw_form() {
        let data = b"123456789";
        assert_eq!(tr_crc32c_slice(data), 0xE306_9283);
        assert_eq!(tr_crc32c_slice(data), tr_crc32c(data.as_ptr() as *const c_void, data.len()));
        assert_eq!(tr_crc32c_slice(&[]), 0);
    }

    #[test]
    fn rand_buffer_slices_fill_exactly_the_slice() {
        for len in [0usize, 1, 7, 8, 9, 64, 1000] {
            for f in [tr_rand_buffer_slice as fn(&mut [u8]), tr_rand_buffer_std_slice as fn(&mut [u8])] {
                let mut v = vec![0u8; len + 2];
                v[0] = 0x5A;
                v[len + 1] = 0xA5;
                f(&mut v[1..=len]);
                assert_eq!(v[0], 0x5A);
                assert_eq!(v[len + 1], 0xA5);
                if len >= 64 {
                    assert!(v[1..=len].iter().any(|&b| b != 0));
                }
            }
        }
        let mut c = [0u8; 40];
        assert!(tr_rand_buffer_crypto_slice(&mut c));
        assert!(c.iter().any(|&b| b != 0));
    }

    #[test]
    fn sha_add_slice_matches_add() {
        let mut a = tr_sha1::new();
        a.add_slice(b"abc");
        a.add_slice(b"");
        let mut b = tr_sha1::new();
        b.add(b"abc".as_ptr() as *const c_void, 3);
        assert_eq!(a.finish(), b.finish());
        let mut a = tr_sha256::new();
        a.add_slice(b"abc");
        let mut b = tr_sha256::new();
        b.add(b"abc".as_ptr() as *const c_void, 3);
        assert_eq!(a.finish(), b.finish());
    }
}
