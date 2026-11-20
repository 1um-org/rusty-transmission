use crate::*;
//@ upstream: libtransmission/peer-mse.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| // NB: crypto-test-ref.h needs this, so use it instead of #pragma once
//| #ifndef TR_ENCRYPTION_H
// [no-equivalent: include guard]
//| #define TR_ENCRYPTION_H
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <algorithm> // for std::copy_n()
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t, std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t
use crate::tr_macros::*;
//| #include "libtransmission/tr-arc4.h"
use crate::tr_arc4::*;
// the explicit import picks the struct where the glob finds the module of the same name
use crate::tr_arc4::tr_arc4;
//|
//| // Spec: https://wiki.vuze.com/w/Message_Stream_Encryption
//| namespace tr_message_stream_encryption
// [no-equivalent: namespace flattened]
//| {
//|
//| /**
//|  * Holds state for the Diffie-Hellman key exchange that takes place
//|  * during encrypted peer handshakes
//|  */
//| class DH
//| {
//| public:
// [no-equivalent: access specifier]
//|     // MSE spec: "Minimum length [for the private key] is 128 bit.
//|     // Anything beyond 180 bit is not believed to add any further
//|     // security and only increases the necessary calculation time.
//|     // You should use a length of 160bits whenever possible[.]"
//|     static auto constexpr PrivateKeySize = size_t{ 20 };
impl DH {
    pub const PrivateKeySize: usize = 20;
}
//|
//|     // MSE spec: "P, S [the shared secret], Ya and Yb
//|     // [the public keys] are 768bits long[.]"
//|     static auto constexpr KeySize = size_t{ 96 };
impl DH {
    pub const KeySize: usize = 96;
}
//|
//|     // big-endian byte arrays holding the keys and shared secret.
//|     // MSE spec: "The entire handshake is in big-endian."
//|     using private_key_bigend_t = std::array<std::byte, PrivateKeySize>;
pub type DH__private_key_bigend_t = [u8; DH::PrivateKeySize];
//|     using key_bigend_t = std::array<std::byte, KeySize>;
pub type DH__key_bigend_t = [u8; DH::KeySize];
//|
//|     // In actual code, a private key is randomly generated.
//|     // Providing a predefined one is useful for reproducible unit tests.
//|     constexpr explicit DH(private_key_bigend_t const& private_key) noexcept
//|         : private_key_{ private_key }
//|     {
impl DH {
    pub fn new(private_key: &DH__private_key_bigend_t) -> Self {
        let mut this = Self { private_key_: *private_key, public_key_: [0; DH::KeySize], secret_: [0; DH::KeySize] };
//|     }
        this
    }
}
//|
//|     // Returns our own public key to be shared with a peer.
//|     [[nodiscard]] key_bigend_t publicKey() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // Compute the shared secret from our private key and the peer's public key.
//|     void setPeerPublicKey(key_bigend_t const& peer_public_key);
// [no-equivalent: declaration; definition in source section]
//|
//|     // Returns the shared secret.
//|     [[nodiscard]] constexpr auto const& secret() const noexcept
//|     {
impl DH {
    pub fn secret(&self) -> &DH__key_bigend_t {
//|         return secret_;
        return &self.secret_;
//|     }
    }
}
//|
//|     [[nodiscard]] static private_key_bigend_t randomPrivateKey() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     private_key_bigend_t private_key_ = {};
// [no-equivalent: field; see struct DH below]
//|     key_bigend_t public_key_ = {};
// [no-equivalent: field; see struct DH below]
//|     key_bigend_t secret_ = {};
// [no-equivalent: field; see struct DH below]
//| };
#[repr(C)]
// key material: neither Copy nor Debug, so a key is never duplicated or printed by accident
#[derive(Clone)]
pub struct DH {
    private_key_: DH__private_key_bigend_t,
    public_key_: DH__key_bigend_t,
    secret_: DH__key_bigend_t,
}
//|
//| // --- arc4 encryption for both incoming and outgoing stream
//| class Filter
//| {
//| public:
// [no-equivalent: access specifier]
//|     void decrypt_init(bool is_incoming, DH const& dh, tr_sha1_digest_t const& info_hash);
// [no-equivalent: declaration; definition in source section]
//|     constexpr void decrypt_disable() noexcept
//|     {
impl Filter {
    pub fn decrypt_disable(&mut self) {
//|         dec_active_ = false;
        self.dec_active_ = false;
//|     }
    }
}
//|
//|     template<typename T>
//|     constexpr void decrypt(T const* buf_in, size_t buf_len, T* buf_out) noexcept
//|     {
impl Filter {
    // Slice API (BUG-08): buf_out must be at least buf_in.len() long (panics otherwise).
    pub fn decrypt(&mut self, buf_in: &[u8], buf_out: &mut [u8]) {
//|         process(buf_in, buf_len, buf_out, dec_active_, dec_key_);
        Filter::process(buf_in, buf_out, self.dec_active_, &mut self.dec_key_);
//|     }
    }
    pub fn decrypt_in_place(&mut self, buf: &mut [u8]) {
        Filter::process_in_place(buf, self.dec_active_, &mut self.dec_key_);
    }
    // The upstream null-buffer form: advance the keystream without producing output.
    pub fn decrypt_skip(&mut self, n_bytes: usize) {
        Filter::skip(n_bytes, self.dec_active_, &mut self.dec_key_);
    }
}
//|
//|     void encrypt_init(bool is_incoming, DH const& dh, tr_sha1_digest_t const& info_hash);
// [no-equivalent: declaration; definition in source section]
//|     constexpr void encrypt_disable() noexcept
//|     {
impl Filter {
    pub fn encrypt_disable(&mut self) {
//|         enc_active_ = false;
        self.enc_active_ = false;
//|     }
    }
}
//|
//|     template<typename T>
//|     constexpr void encrypt(T const* buf_in, size_t buf_len, T* buf_out) noexcept
//|     {
impl Filter {
    // Slice API (BUG-08): buf_out must be at least buf_in.len() long (panics otherwise).
    pub fn encrypt(&mut self, buf_in: &[u8], buf_out: &mut [u8]) {
//|         process(buf_in, buf_len, buf_out, enc_active_, enc_key_);
        Filter::process(buf_in, buf_out, self.enc_active_, &mut self.enc_key_);
//|     }
    }
    pub fn encrypt_in_place(&mut self, buf: &mut [u8]) {
        Filter::process_in_place(buf, self.enc_active_, &mut self.enc_key_);
    }
    pub fn encrypt_skip(&mut self, n_bytes: usize) {
        Filter::skip(n_bytes, self.enc_active_, &mut self.enc_key_);
    }
}
//|
//|     [[nodiscard]] constexpr auto is_active() const noexcept
//|     {
impl Filter {
    pub fn is_active(&self) -> bool {
//|         return dec_active_ || enc_active_;
        return self.dec_active_ || self.enc_active_;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     template<typename T>
//|     static constexpr void process(T const* buf_in, size_t buf_len, T* buf_out, bool active, tr_arc4& arc4) noexcept
//|     {
impl Filter {
    fn process(buf_in: &[u8], buf_out: &mut [u8], active: bool, arc4: &mut tr_arc4) {
        let buf_out = &mut buf_out[..buf_in.len()];
//|         if (buf_in == nullptr || buf_out == nullptr)
//|         {
//|             skip(buf_len, active, arc4);
// [no-equivalent: a slice is never null; the null form is Filter::skip via decrypt_skip/encrypt_skip]
//|         }
//|         else if (active)
//|         {
        if active {
//|             arc4.process(reinterpret_cast<uint8_t const*>(buf_in), buf_len, reinterpret_cast<uint8_t*>(buf_out));
            arc4.process(buf_in, buf_out);
//|         }
//|         else if (buf_in != buf_out)
//|         {
        } else {
//|             std::copy_n(buf_in, buf_len, buf_out);
            buf_out.copy_from_slice(buf_in);
//|         }
        }
    }
    // In-place form (buf_in == buf_out upstream): inactive means nothing to do.
    fn process_in_place(buf: &mut [u8], active: bool, arc4: &mut tr_arc4) {
        if active {
            for b in buf.iter_mut() {
                let mut one = [*b];
                arc4.process(&[*b], &mut one);
                *b = one[0];
            }
        }
    }
//|     }
}
//|
//|     static constexpr void skip(size_t len, bool active, tr_arc4& arc4)
//|     {
impl Filter {
    fn skip(len: usize, active: bool, arc4: &mut tr_arc4) {
//|         if (active)
//|         {
        if active {
//|             arc4.discard(len);
            arc4.discard(len);
//|         }
        }
//|     }
    }
}
//|
//|     tr_arc4 dec_key_;
// [no-equivalent: field; see struct Filter below]
//|     tr_arc4 enc_key_;
// [no-equivalent: field; see struct Filter below]
//|     bool dec_active_ = false;
// [no-equivalent: field; see struct Filter below]
//|     bool enc_active_ = false;
// [no-equivalent: field; see struct Filter below]
//| };
#[repr(C)]
// key material: no Debug, so a key is never printed by accident. Copy stays for now: tests/bug08_regress.rs (not in this unit's files)
// copies a keyed Filter at lines 57 and 70; with `.clone()` there, `Copy` goes (rest, see the RS-03 note).
#[derive(Clone, Copy)]
pub struct Filter {
    dec_key_: tr_arc4,
    enc_key_: tr_arc4,
    dec_active_: bool,
    enc_active_: bool,
}
impl Filter {
    pub fn new() -> Self {
        Self { dec_key_: tr_arc4::new(), enc_key_: tr_arc4::new(), dec_active_: false, enc_active_: false }
    }
}
impl Default for Filter {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| } // namespace tr_message_stream_encryption
// [no-equivalent: namespace flattened]
//|
//| #endif // TR_ENCRYPTION_H
// [no-equivalent: include guard]

//@ upstream: libtransmission/peer-mse.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <limits> // std::numeric_limits
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <math/wide_integer/uintwide_t.h>
// [no-equivalent: replaced library wide-integer]
use crate::shim::wide::*;
//|
//| #include "libtransmission/crypto-utils.h" // tr_sha1
use crate::crypto_utils::*;
//| #include "libtransmission/peer-mse.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-arc4.h"
// [no-equivalent: already imported with the header section above]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t
// [no-equivalent: already imported with the header section above]
//|
//| // workaround bug in GCC < 10.4
//| // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=99859
//| #if __GNUC__ < 10 || (__GNUC__ == 10 && __GNUC_MINOR__ < 4)
// [no-equivalent-block: inactive configuration (__GNUC__)]
//| #define PRIME_CONSTEXPR const
//| #else
// [no-equivalent: preprocessor directive]
//| #define PRIME_CONSTEXPR constexpr
// [no-equivalent: C++ language-version macro]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
//| namespace wi
//| {
mod wi {
    use super::*;
//| // clang-format off: compatibility with #ifdef
//| using key_t = math::wide_integer::uintwide_t<
//|     tr_message_stream_encryption::DH::KeySize * std::numeric_limits<unsigned char>::digits
//| #ifdef WIDE_INTEGER_HAS_LIMB_TYPE_UINT64
// [no-equivalent: preprocessor directive]
//|     , uint64_t
// [no-equivalent: replaced library math::wide_integer (limb type argument dropped)]
//| #endif
// [no-equivalent: preprocessor directive]
//|     >;
// [deviation: peer_mse.001]
pub type key_t = UintWide<{ DH::KeySize.wrapping_mul(u8::BITS as usize) }>;
//| // clang-format on
//|
//| using private_key_t = math::wide_integer::uintwide_t<
//|     tr_message_stream_encryption::DH::PrivateKeySize * std::numeric_limits<unsigned char>::digits>;
// [deviation: peer_mse.002]
pub type private_key_t = UintWide<{ DH::PrivateKeySize.wrapping_mul(u8::BITS as usize) }>;
//|
//| template<typename UIntWide>
//| auto import_bits(std::array<std::byte, UIntWide::my_width2 / std::numeric_limits<uint8_t>::digits> const& bigend_bin)
//| {
// [deviation: peer_mse.003]
pub fn import_bits<const BITS: usize>(bigend_bin: &[u8]) -> UintWide<BITS> {
    assert_eq!(bigend_bin.len() * (u8::BITS as usize), BITS, "import_bits: the input is not the width of the integer");
//|     auto ret = UIntWide{};
    let mut ret = UintWide::<BITS>::default();
//|     static_assert(sizeof(UIntWide) == sizeof(bigend_bin));
// [no-equivalent: static_assert]
//|
//|     for (auto const walk : bigend_bin)
//|     {
    for walk in bigend_bin.iter().copied() {
//|         ret <<= 8;
        ret <<= 8usize;
//|         ret += static_cast<uint8_t>(walk);
        ret += walk;
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| template<typename UIntWide>
//| auto export_bits(UIntWide i)
//| {
struct ExportWidth<const BITS: usize, const N: usize>;
impl<const BITS: usize, const N: usize> ExportWidth<BITS, N> {
    const MATCHES: () = assert!(BITS == N * (u8::BITS as usize));
}
// [deviation: peer_mse.004]
pub fn export_bits<const BITS: usize, const N: usize>(mut i: UintWide<BITS>) -> [u8; N] {
    // the output length is the width of the integer in bytes (checked when the call is compiled)
    let () = ExportWidth::<BITS, N>::MATCHES;
//|     auto ret = std::array<std::byte, UIntWide::my_width2 / std::numeric_limits<uint8_t>::digits>{};
    let mut ret: [u8; N] = [0; N];
//|
//|     for (auto walk = std::rbegin(ret), end = std::rend(ret); walk != end; ++walk)
//|     {
    {
        let mut walk: usize = 0;
        let end: usize = ret.len();
        while walk != end {
//|         *walk = std::byte(static_cast<uint8_t>(i & 0xFF));
            let __idx: usize = ret.len().wrapping_sub(1).wrapping_sub(walk);
            ret[__idx] = (&i & 0xFF).as_u8();
//|         i >>= 8;
            i >>= 8usize;
//|     }
            walk = walk.wrapping_add(1);
        }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| auto constexpr Generator = wi::key_t{ 2U };
pub static Generator: std::sync::LazyLock<key_t> = std::sync::LazyLock::new(|| key_t::from_u64(2));
//| // NOLINTBEGIN(readability-identifier-naming)
//| auto PRIME_CONSTEXPR Prime = wi::key_t{
//|     "0xFFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563"
//| };
pub static Prime: std::sync::LazyLock<key_t> = std::sync::LazyLock::new(|| key_t::from_hex_str("0xFFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563"));
//| // NOLINTEND(readability-identifier-naming)
//|
//| } // namespace wi
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| namespace tr_message_stream_encryption
// [no-equivalent: namespace flattened]
//| {
//|
//| // --- DH
//|
//| [[nodiscard]] DH::private_key_bigend_t DH::randomPrivateKey() noexcept
//| {
impl DH {
    pub fn randomPrivateKey() -> DH__private_key_bigend_t {
//|     return tr_rand_obj<DH::private_key_bigend_t>();
        return tr_rand_obj::<DH__private_key_bigend_t>();
//| }
    }
}
//|
//| DH::key_bigend_t DH::publicKey() noexcept
//| {
impl DH {
    pub fn publicKey(&mut self) -> DH__key_bigend_t {
//|     if (public_key_ == key_bigend_t{})
//|     {
        if self.public_key_ == [0; DH::KeySize] {
//|         auto const private_key_wi = wi::import_bits<wi::private_key_t>(private_key_);
            let private_key_wi = wi::import_bits::<{ wi::private_key_t::my_width2 }>(&self.private_key_);
//|         auto const public_key_wi = math::wide_integer::powm(wi::Generator, private_key_wi, wi::Prime);
            // [deviation: peer_mse.007]
            let public_key_wi = powm(&wi::Generator, &private_key_wi, &wi::Prime);
//|         public_key_ = wi::export_bits(public_key_wi);
            self.public_key_ = wi::export_bits(public_key_wi);
//|     }
        }
//|
//|     return public_key_;
        return self.public_key_;
//| }
    }
}
//|
//| void DH::setPeerPublicKey(key_bigend_t const& peer_public_key)
//| {
impl DH {
    pub fn setPeerPublicKey(&mut self, peer_public_key: &DH__key_bigend_t) {
//|     auto const secret = math::wide_integer::powm(
//|         wi::import_bits<wi::key_t>(peer_public_key),
//|         wi::import_bits<wi::private_key_t>(private_key_),
//|         wi::Prime);
        // [deviation: peer_mse.008]
        let secret = {
            powm(
                &wi::import_bits::<{ wi::key_t::my_width2 }>(peer_public_key),
                &wi::import_bits::<{ wi::private_key_t::my_width2 }>(&self.private_key_),
                &wi::Prime,
            )
        };
//|     secret_ = wi::export_bits(secret);
        self.secret_ = wi::export_bits(secret);
//| }
    }
}
//|
//| // --- Filter
//|
//| void Filter::decrypt_init(bool is_incoming, DH const& dh, tr_sha1_digest_t const& info_hash)
//| {
impl Filter {
    pub fn decrypt_init(&mut self, is_incoming: bool, dh: &DH, info_hash: &tr_sha1_digest_t) {
//|     auto const key = is_incoming ? "keyA"sv : "keyB"sv;
        let key = if is_incoming { sv!("keyA") } else { sv!("keyB") };
//|     auto const buf = tr_sha1::digest(key, dh.secret(), info_hash);
//|     dec_active_ = true;
        self.dec_active_ = true;
//|     dec_key_.init(std::data(buf), std::size(buf));
//|     dec_key_.discard(1024);
        init_stream_key(&mut self.dec_key_, key, dh, info_hash);
//| }
    }
}
//|
//| void Filter::encrypt_init(bool is_incoming, DH const& dh, tr_sha1_digest_t const& info_hash)
//| {
impl Filter {
    pub fn encrypt_init(&mut self, is_incoming: bool, dh: &DH, info_hash: &tr_sha1_digest_t) {
//|     auto const key = is_incoming ? "keyB"sv : "keyA"sv;
        let key = if is_incoming { sv!("keyB") } else { sv!("keyA") };
//|     auto const buf = tr_sha1::digest(key, dh.secret(), info_hash);
//|     enc_active_ = true;
        self.enc_active_ = true;
//|     enc_key_.init(std::data(buf), std::size(buf));
//|     enc_key_.discard(1024);
        init_stream_key(&mut self.enc_key_, key, dh, info_hash);
//| }
    }
}
//|
//| } // namespace tr_message_stream_encryption
// [no-equivalent: namespace flattened]

// RS-03: the shared tail of encrypt_init and decrypt_init: key the stream with SHA1(label, secret, info hash) and drop the first 1024 bytes.
fn init_stream_key(arc4: &mut tr_arc4, label: &[u8], dh: &DH, info_hash: &tr_sha1_digest_t) {
    let buf = tr_sha1::digest((label, dh.secret(), info_hash));
    let ok = arc4.init(&buf);
    TR_ASSERT!(ok);
    arc4.discard(1024);
}
