use crate::*;
//@ upstream: tests/libtransmission/crypto-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cassert>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // std::byte, size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstring>
// [no-equivalent: #include of C++ standard library]
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <unordered_set>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/peer-mse.h>
use crate::peer_mse::*;
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/tr-macros.h>
use crate::tr_macros::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
// [deviation: crypto_test.001]
use crate::crypto_utils_openssl::*;
use crate::shim::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| auto constexpr SomeHash = tr_sha1_digest_t{
//|     std::byte{ 0 },  std::byte{ 1 },  std::byte{ 2 },  std::byte{ 3 },  std::byte{ 4 },  std::byte{ 5 },  std::byte{ 6 },
//|     std::byte{ 7 },  std::byte{ 8 },  std::byte{ 9 },  std::byte{ 10 }, std::byte{ 11 }, std::byte{ 12 }, std::byte{ 13 },
//|     std::byte{ 14 }, std::byte{ 15 }, std::byte{ 16 }, std::byte{ 17 }, std::byte{ 18 }, std::byte{ 19 },
//| };
const SomeHash: tr_sha1_digest_t = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19];
//|
//| template<size_t N>
//| std::string toString(std::array<std::byte, N> const& array)
//| {
fn toString<const N: usize>(array: &[u8; N]) -> Vec<u8> {
//|     auto ostr = std::ostringstream{};
// [gap: stl std::ostringstream; a Vec<u8> is used instead]
    let mut ostr: Vec<u8> = Vec::new();
//|     ostr << '[';
    ostr.push(b'[');
//|     for (auto const b : array)
//|     {
    for b in array.iter().copied() {
//|         ostr << static_cast<unsigned>(b) << ' ';
        ostr.extend_from_slice(format!("{} ", b as u32).as_bytes());
//|     }
    }
//|     ostr << ']';
    ostr.push(b']');
//|     return ostr.str();
    return ostr;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| TEST(Crypto, DH)
//| {
TEST!(Crypto, DH, {
//|     auto a = tr_message_stream_encryption::DH{ tr_message_stream_encryption::DH::randomPrivateKey() };
    // [deviation: crypto_test.004]
    let mut a = DH::new(&DH::randomPrivateKey());
//|     auto b = tr_message_stream_encryption::DH{ tr_message_stream_encryption::DH::randomPrivateKey() };
    // [deviation: crypto_test.004]
    let mut b = DH::new(&DH::randomPrivateKey());
//|
//|     a.setPeerPublicKey(b.publicKey());
    a.setPeerPublicKey(&b.publicKey());
//|     b.setPeerPublicKey(a.publicKey());
    b.setPeerPublicKey(&a.publicKey());
//|     EXPECT_EQ(toString(a.secret()), toString(b.secret()));
    EXPECT_EQ!(toString(a.secret()), toString(b.secret()));
//|     EXPECT_EQ(a.secret(), b.secret());
    EXPECT_EQ!(a.secret(), b.secret());
//|     EXPECT_EQ(96U, std::size(a.secret()));
    EXPECT_EQ!(96, a.secret().len());
//|
//|     auto c = tr_message_stream_encryption::DH{ tr_message_stream_encryption::DH::randomPrivateKey() };
    // [deviation: crypto_test.004]
    let mut c = DH::new(&DH::randomPrivateKey());
//|     c.setPeerPublicKey(b.publicKey());
    c.setPeerPublicKey(&b.publicKey());
//|     EXPECT_NE(a.secret(), c.secret());
    EXPECT_NE!(a.secret(), c.secret());
//|     EXPECT_NE(toString(a.secret()), toString(c.secret()));
    EXPECT_NE!(toString(a.secret()), toString(c.secret()));
//| }
});
//|
//| TEST(Crypto, encryptDecrypt)
//| {
TEST!(Crypto, encryptDecrypt, {
//|     auto a_dh = tr_message_stream_encryption::DH{ tr_message_stream_encryption::DH::randomPrivateKey() };
    // [deviation: crypto_test.004]
    let mut a_dh = DH::new(&DH::randomPrivateKey());
//|     auto b_dh = tr_message_stream_encryption::DH{ tr_message_stream_encryption::DH::randomPrivateKey() };
    // [deviation: crypto_test.004]
    let mut b_dh = DH::new(&DH::randomPrivateKey());
//|
//|     a_dh.setPeerPublicKey(b_dh.publicKey());
    a_dh.setPeerPublicKey(&b_dh.publicKey());
//|     b_dh.setPeerPublicKey(a_dh.publicKey());
    b_dh.setPeerPublicKey(&a_dh.publicKey());
//|
//|     auto constexpr Input1 = "test1"sv;
    const Input1: &[u8] = sv!("test1");
//|     auto encrypted1 = std::array<char, 128>{};
    let mut encrypted1: [u8; 128] = [0; 128];
//|     auto decrypted1 = std::array<char, 128>{};
    let mut decrypted1: [u8; 128] = [0; 128];
//|
//|     auto a = tr_message_stream_encryption::Filter{};
    // [deviation: crypto_test.004]
    let mut a = Filter::new();
//|     a.encrypt_init(false, a_dh, SomeHash);
    a.encrypt_init(false, &a_dh, &SomeHash);
//|     a.encrypt(std::data(Input1), std::size(Input1), std::data(encrypted1));
    a.encrypt(Input1.as_ptr(), Input1.len(), encrypted1.as_mut_ptr());
//|     auto b = tr_message_stream_encryption::Filter{};
    // [deviation: crypto_test.004]
    let mut b = Filter::new();
//|     b.decrypt_init(true, b_dh, SomeHash);
    b.decrypt_init(true, &b_dh, &SomeHash);
//|     b.decrypt(std::data(encrypted1), std::size(Input1), std::data(decrypted1));
    b.decrypt(encrypted1.as_ptr(), Input1.len(), decrypted1.as_mut_ptr());
//|     EXPECT_EQ(Input1, std::data(decrypted1)) << "Input1 " << Input1 << " decrypted1 " << std::data(decrypted1);
    // SAFETY: decrypted1 is zero-initialised and only Input1.len() bytes were written, so a NUL terminates it
    let decrypted1_sv = unsafe { cstr_to_sv(decrypted1.as_ptr() as *const std::os::raw::c_char) };
    EXPECT_EQ!(Input1, decrypted1_sv; "Input1 ", B(Input1), " decrypted1 ", B(decrypted1_sv));
//|
//|     auto constexpr Input2 = "@#)C$@)#(*%bvkdjfhwbc039bc4603756VB3)"sv;
    const Input2: &[u8] = sv!("@#)C$@)#(*%bvkdjfhwbc039bc4603756VB3)");
//|     auto encrypted2 = std::array<char, 128>{};
    let mut encrypted2: [u8; 128] = [0; 128];
//|     auto decrypted2 = std::array<char, 128>{};
    let mut decrypted2: [u8; 128] = [0; 128];
//|
//|     b.encrypt_init(true, b_dh, SomeHash);
    b.encrypt_init(true, &b_dh, &SomeHash);
//|     b.encrypt(std::data(Input2), std::size(Input2), std::data(encrypted2));
    b.encrypt(Input2.as_ptr(), Input2.len(), encrypted2.as_mut_ptr());
//|     a.decrypt_init(false, a_dh, SomeHash);
    a.decrypt_init(false, &a_dh, &SomeHash);
//|     a.decrypt(std::data(encrypted2), std::size(Input2), std::data(decrypted2));
    a.decrypt(encrypted2.as_ptr(), Input2.len(), decrypted2.as_mut_ptr());
//|     EXPECT_EQ(Input2, std::data(decrypted2)) << "Input2 " << Input2 << " decrypted2 " << std::data(decrypted2);
    // SAFETY: decrypted2 is zero-initialised and only Input2.len() bytes were written, so a NUL terminates it
    let decrypted2_sv = unsafe { cstr_to_sv(decrypted2.as_ptr() as *const std::os::raw::c_char) };
    EXPECT_EQ!(Input2, decrypted2_sv; "Input2 ", B(Input2), " decrypted2 ", B(decrypted2_sv));
//| }
});
//|
//| TEST(Crypto, sha1)
//| {
TEST!(Crypto, sha1, {
//|     auto hash1 = tr_sha1::digest("test"sv);
    // [deviation: crypto_test.002]
    let mut hash1 = tr_sha1::digest((sv!("test"),));
//|     EXPECT_EQ(
//|         0,
//|         memcmp(
//|             std::data(hash1),
//|             "\xa9\x4a\x8f\xe5\xcc\xb1\x9b\xa6\x1c\x4c\x08\x73\xd3\x91\xe9\x87\x98\x2f\xbb\xd3",
//|             std::size(hash1)));
    // [gap: libc memcmp on digest bytes]
    // SAFETY: both pointers are valid for the 20 bytes compared, the digest and the 20-byte literal
    EXPECT_EQ!(0, unsafe { libc::memcmp(hash1.as_ptr() as *const std::ffi::c_void, b"\xa9\x4a\x8f\xe5\xcc\xb1\x9b\xa6\x1c\x4c\x08\x73\xd3\x91\xe9\x87\x98\x2f\xbb\xd3".as_ptr() as *const std::ffi::c_void, hash1.len()) });
//|
//|     auto hash2 = tr_sha1::digest("test"sv);
    // [deviation: crypto_test.002]
    let mut hash2 = tr_sha1::digest((sv!("test"),));
//|     EXPECT_EQ(hash1, hash2);
    EXPECT_EQ!(hash1, hash2);
//|
//|     hash1 = tr_sha1::digest("1"sv, "22"sv, "333"sv);
    // [deviation: crypto_test.002]
    hash1 = tr_sha1::digest((sv!("1"), sv!("22"), sv!("333")));
//|     hash2 = tr_sha1::digest("1"sv, "22"sv, "333"sv);
    // [deviation: crypto_test.002]
    hash2 = tr_sha1::digest((sv!("1"), sv!("22"), sv!("333")));
//|     EXPECT_EQ(hash1, hash2);
    EXPECT_EQ!(hash1, hash2);
//|     EXPECT_EQ(
//|         0,
//|         memcmp(
//|             std::data(hash1),
//|             "\x1f\x74\x64\x8e\x50\xa6\xa6\x70\x8e\xc5\x4a\xb3\x27\xa1\x63\xd5\x53\x6b\x7c\xed",
//|             std::size(hash1)));
    // [gap: libc memcmp on digest bytes]
    // SAFETY: both pointers are valid for the 20 bytes compared, the digest and the 20-byte literal
    EXPECT_EQ!(0, unsafe { libc::memcmp(hash1.as_ptr() as *const std::ffi::c_void, b"\x1f\x74\x64\x8e\x50\xa6\xa6\x70\x8e\xc5\x4a\xb3\x27\xa1\x63\xd5\x53\x6b\x7c\xed".as_ptr() as *const std::ffi::c_void, hash1.len()) });
//|
//|     auto const hash3 = tr_sha1::digest("test"sv);
    // [deviation: crypto_test.002]
    let hash3 = tr_sha1::digest((sv!("test"),));
//|     EXPECT_EQ("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"sv, tr_sha1_to_string(hash3));
    // [deviation: crypto_test.003]
    EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash3).operator_basic_string_view());
//|
//|     auto const hash4 = tr_sha1::digest("te"sv, "st"sv);
    // [deviation: crypto_test.002]
    let hash4 = tr_sha1::digest((sv!("te"), sv!("st")));
//|     EXPECT_EQ("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"sv, tr_sha1_to_string(hash4));
    // [deviation: crypto_test.003]
    EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash4).operator_basic_string_view());
//|
//|     auto const hash5 = tr_sha1::digest("t"sv, "e"sv, std::string{ "s" }, std::array<char, 1>{ { 't' } });
    // [deviation: crypto_test.002]
    let hash5 = tr_sha1::digest((sv!("t"), sv!("e"), b"s".to_vec(), [b't']));
//|     EXPECT_EQ("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"sv, tr_sha1_to_string(hash5));
    // [deviation: crypto_test.003]
    EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash5).operator_basic_string_view());
//| }
});
//|
//| TEST(Crypto, ssha1)
//| {
TEST!(Crypto, ssha1, {
//|     struct LocalTest
//|     {
//|         std::string_view plain_text;
// [no-equivalent: field; see struct LocalTest below]
//|         std::string_view ssha1;
// [no-equivalent: field; see struct LocalTest below]
//|     };
struct LocalTest {
    plain_text: &'static [u8],
    ssha1: &'static [u8],
}
//|
//|     static auto constexpr Tests = std::array<LocalTest, 2>{ {
//|         { "test"sv, "{15ad0621b259a84d24dcd4e75b09004e98a3627bAMbyRHJy"sv },
//|         { "QNY)(*#$B)!_X$B !_B#($^!)*&$%CV!#)&$C!@$(P*)"sv, "{10e2d7acbb104d970514a147cd16d51dfa40fb3c0OSwJtOL"sv },
//|     } };
const Tests: [LocalTest; 2] = [
    LocalTest { plain_text: sv!("test"), ssha1: sv!("{15ad0621b259a84d24dcd4e75b09004e98a3627bAMbyRHJy") },
    LocalTest { plain_text: sv!("QNY)(*#$B)!_X$B !_B#($^!)*&$%CV!#)&$C!@$(P*)"), ssha1: sv!("{10e2d7acbb104d970514a147cd16d51dfa40fb3c0OSwJtOL") },
];
//|
//|     static auto constexpr HashCount = size_t{ 4U } * 1024U;
const HashCount: usize = 4usize.wrapping_mul(1024);
//|
//|     for (auto const& [plain_text, ssha1] : Tests)
//|     {
    for &LocalTest { plain_text, ssha1 } in Tests.iter() {
//|         auto hashes = std::unordered_set<std::string>{};
        let mut hashes: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
//|         hashes.reserve(HashCount);
        hashes.reserve(HashCount);
//|
//|         EXPECT_TRUE(tr_ssha1_matches(ssha1, plain_text));
        EXPECT_TRUE!(tr_ssha1_matches(ssha1, plain_text));
//|
//|         for (size_t j = 0; j < HashCount; ++j)
//|         {
        { let mut j: usize = 0; while j < HashCount {
//|             auto const hash = tr_ssha1(plain_text);
            let hash = tr_ssha1(plain_text);
//|             EXPECT_TRUE(tr_ssha1_matches(hash, plain_text));
            EXPECT_TRUE!(tr_ssha1_matches(&hash, plain_text));
//|             hashes.insert(hash);
            hashes.insert(hash);
//|         }
        j = j.wrapping_add(1); } }
//|
//|         // confirm all hashes are different
//|         EXPECT_EQ(HashCount, hashes.size());
        EXPECT_EQ!(HashCount, hashes.len());
//|
//|         /* exchange two first chars */
//|         auto phrase = std::string{ plain_text };
        let mut phrase: Vec<u8> = plain_text.to_vec();
//|         std::swap(phrase[0], phrase[1]);
        phrase.swap(0, 1);
//|
//|         for (auto const& hash : hashes)
//|         {
        for hash in hashes.iter() {
//|             /* changed phrase doesn't match the hashes */
//|             EXPECT_FALSE(tr_ssha1_matches(hash, phrase));
            EXPECT_FALSE!(tr_ssha1_matches(hash, &phrase));
//|         }
        }
//|     }
    }
//|
//|     /* should work with different salt lengths as well */
//|     EXPECT_TRUE(tr_ssha1_matches("{a94a8fe5ccb19ba61c4c0873d391e987982fbbd3", "test"));
    EXPECT_TRUE!(tr_ssha1_matches(b"{a94a8fe5ccb19ba61c4c0873d391e987982fbbd3", b"test"));
//|     EXPECT_TRUE(tr_ssha1_matches("{d209a21d3bc4f8fc4f8faf347e69f3def597eb170pySy4ai1ZPMjeU1", "test"));
    EXPECT_TRUE!(tr_ssha1_matches(b"{d209a21d3bc4f8fc4f8faf347e69f3def597eb170pySy4ai1ZPMjeU1", b"test"));
//| }
});
//|
//| TEST(Crypto, sha1FromString)
//| {
TEST!(Crypto, sha1FromString, {
//|     // bad lengths
//|     EXPECT_FALSE(tr_sha1_from_string(""));
    EXPECT_FALSE!(tr_sha1_from_string(b"").is_some());
//|     EXPECT_FALSE(tr_sha1_from_string("a94a8fe5ccb19ba61c4c0873d391e987982fbbd"sv));
    EXPECT_FALSE!(tr_sha1_from_string(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd")).is_some());
//|     EXPECT_FALSE(tr_sha1_from_string("a94a8fe5ccb19ba61c4c0873d391e987982fbbd33"sv));
    EXPECT_FALSE!(tr_sha1_from_string(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd33")).is_some());
//|     // nonhex
//|     EXPECT_FALSE(tr_sha1_from_string("a94a8fe5ccb19ba61c4cz873d391e987982fbbd3"sv));
    EXPECT_FALSE!(tr_sha1_from_string(sv!("a94a8fe5ccb19ba61c4cz873d391e987982fbbd3")).is_some());
//|     EXPECT_FALSE(tr_sha1_from_string("a94a8fe5ccb19  61c4c0873d391e987982fbbd3"sv));
    EXPECT_FALSE!(tr_sha1_from_string(sv!("a94a8fe5ccb19  61c4c0873d391e987982fbbd3")).is_some());
//|
//|     // lowercase hex
//|     auto const baseline = "a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"sv;
    let baseline: &[u8] = sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3");
//|     auto const lc = tr_sha1_from_string(baseline);
    let lc = tr_sha1_from_string(baseline);
//|     EXPECT_TRUE(lc.has_value());
    EXPECT_TRUE!(lc.is_some());
//|     assert(lc.has_value());
    assert!(lc.is_some());
//|     EXPECT_EQ(baseline, tr_sha1_to_string(*lc));
    // [deviation: crypto_test.003]
    EXPECT_EQ!(baseline, tr_sha1_to_string(&lc.unwrap()).operator_basic_string_view());
//|
//|     // uppercase hex should yield the same result
//|     auto const uc = tr_sha1_from_string(tr_strupper(baseline));
    let uc = tr_sha1_from_string(&tr_strupper(baseline));
//|     EXPECT_TRUE(uc.has_value());
    EXPECT_TRUE!(uc.is_some());
//|     assert(uc.has_value());
    assert!(uc.is_some());
//|     EXPECT_EQ(*lc, *uc);
    EXPECT_EQ!(lc.unwrap(), uc.unwrap());
//| }
});
//|
//| TEST(Crypto, sha256FromString)
//| {
TEST!(Crypto, sha256FromString, {
//|     // bad lengths
//|     EXPECT_FALSE(tr_sha256_from_string(""));
    EXPECT_FALSE!(tr_sha256_from_string(b"").is_some());
//|     EXPECT_FALSE(tr_sha256_from_string("a94a8fe5ccb19ba61c4c0873d391e987982fbbd"sv));
    EXPECT_FALSE!(tr_sha256_from_string(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd")).is_some());
//|     EXPECT_FALSE(tr_sha256_from_string("a94a8fe5ccb19ba61c4c0873d391e987982fbbd33"sv));
    EXPECT_FALSE!(tr_sha256_from_string(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd33")).is_some());
//|     EXPECT_FALSE(tr_sha256_from_string("05d58dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c92"sv));
    EXPECT_FALSE!(tr_sha256_from_string(sv!("05d58dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c92")).is_some());
//|     EXPECT_FALSE(tr_sha256_from_string("05d58dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c9299"sv));
    EXPECT_FALSE!(tr_sha256_from_string(sv!("05d58dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c9299")).is_some());
//|     // nonhex
//|     EXPECT_FALSE(tr_sha256_from_string("a94a8fe5ccb19ba61c4cz873d391e987982fbbd3aaaaaaaaaaaaaaaaaaaaaaa"sv));
    EXPECT_FALSE!(tr_sha256_from_string(sv!("a94a8fe5ccb19ba61c4cz873d391e987982fbbd3aaaaaaaaaaaaaaaaaaaaaaa")).is_some());
//|     EXPECT_FALSE(tr_sha256_from_string("05  8dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c92"sv));
    EXPECT_FALSE!(tr_sha256_from_string(sv!("05  8dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c92")).is_some());
//|
//|     // lowercase hex
//|     auto const baseline = "05d58dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c929"sv;
    let baseline: &[u8] = sv!("05d58dfd14ed21d33add137eb7a2c5d4ef5aaa4a945e654363d32b7c4bf5c929");
//|     auto const lc = tr_sha256_from_string(baseline);
    let lc = tr_sha256_from_string(baseline);
//|     EXPECT_TRUE(lc.has_value());
    EXPECT_TRUE!(lc.is_some());
//|     assert(lc.has_value());
    assert!(lc.is_some());
//|     EXPECT_EQ(baseline, tr_sha256_to_string(*lc));
    // [deviation: crypto_test.003]
    EXPECT_EQ!(baseline, tr_sha256_to_string(&lc.unwrap()).operator_basic_string_view());
//|
//|     // uppercase hex should yield the same result
//|     auto const uc = tr_sha256_from_string(tr_strupper(baseline));
    let uc = tr_sha256_from_string(&tr_strupper(baseline));
//|     EXPECT_TRUE(uc.has_value());
    EXPECT_TRUE!(uc.is_some());
//|     assert(uc.has_value());
    assert!(uc.is_some());
//|     EXPECT_EQ(*lc, *uc);
    EXPECT_EQ!(lc.unwrap(), uc.unwrap());
//| }
});
//|
//| TEST(Crypto, random)
//| {
TEST!(Crypto, random, {
//|     /* test that tr_rand_int() stays in-bounds */
//|     for (int i = 0; i < 100000; ++i)
//|     {
    { let mut i: i32 = 0; while i < 100000 {
//|         auto const val = tr_rand_int(100U);
        let val = tr_rand_int(100u32);
//|         EXPECT_LE(0U, val);
        EXPECT_LE!(0, val);
//|         EXPECT_LT(val, 100U);
        EXPECT_LT!(val, 100);
//|     }
    i += 1; } }
//| }
});
//|
//| using CryptoRandBufferTest = ::testing::TestWithParam<size_t>;
pub struct CryptoRandBufferTest {
    pub param: usize,
}
impl shim::gtest::Fixture for CryptoRandBufferTest {
    fn __new() -> Self {
        Self { param: 0 }
    }
}
impl shim::gtest::WithParam<usize> for CryptoRandBufferTest {
    fn GetParam(&self) -> &usize {
        &self.param
    }
    // [deviation: crypto_test.005]
    fn set_param(&mut self, p: usize) {
        self.param = p;
    }
}
//|
//| TEST_P(CryptoRandBufferTest, randBuf)
//| {
TEST_P!(CryptoRandBufferTest, randBuf, |this| {
//|     static auto constexpr Iterations = 1000U;
    const Iterations: u32 = 1000;
//|
//|     auto const width = GetParam();
    let width: usize = *this.GetParam();
//|     auto const empty = std::vector<uint8_t>(width, 0);
    let empty: Vec<u8> = vec![0u8; width];
//|
//|     auto buf = empty;
    let mut buf = empty.clone();
//|
//|     for (size_t i = 0; i < Iterations; ++i)
//|     {
    { let mut i: usize = 0; while i < (Iterations as usize) {
//|         auto tmp = buf;
        let mut tmp = buf.clone();
//|         tr_rand_buffer(std::data(tmp), std::size(tmp));
        tr_rand_buffer(tmp.as_mut_ptr() as *mut std::ffi::c_void, tmp.len());
//|         EXPECT_NE(tmp, empty);
        EXPECT_NE!(tmp, empty);
//|         EXPECT_NE(tmp, buf);
        EXPECT_NE!(tmp, buf);
//|         buf = tmp;
        buf = tmp;
//|     }
    i = i.wrapping_add(1); } }
//|
//|     for (size_t i = 0; i < Iterations; ++i)
//|     {
    { let mut i: usize = 0; while i < (Iterations as usize) {
//|         auto tmp = buf;
        let mut tmp = buf.clone();
//|         EXPECT_TRUE(tr_rand_buffer_crypto(std::data(tmp), std::size(tmp)));
        EXPECT_TRUE!(tr_rand_buffer_crypto(tmp.as_mut_ptr() as *mut std::ffi::c_void, tmp.len()));
//|         EXPECT_NE(tmp, empty);
        EXPECT_NE!(tmp, empty);
//|         EXPECT_NE(tmp, buf);
        EXPECT_NE!(tmp, buf);
//|         buf = tmp;
        buf = tmp;
//|     }
    i = i.wrapping_add(1); } }
//|
//|     for (size_t i = 0; i < Iterations; ++i)
//|     {
    { let mut i: usize = 0; while i < (Iterations as usize) {
//|         auto tmp = buf;
        let mut tmp = buf.clone();
//|         tr_rand_buffer_std(std::data(tmp), std::size(tmp));
        tr_rand_buffer_std(tmp.as_mut_ptr() as *mut std::ffi::c_void, tmp.len());
//|         EXPECT_NE(tmp, empty);
        EXPECT_NE!(tmp, empty);
//|         EXPECT_NE(tmp, buf);
        EXPECT_NE!(tmp, buf);
//|         buf = tmp;
        buf = tmp;
//|     }
    i = i.wrapping_add(1); } }
//| }
});
//|
//| INSTANTIATE_TEST_SUITE_P(
//|     Crypto,
//|     CryptoRandBufferTest,
//|     ::testing::Values(32, 100, 1024, 3000),
//|     ::testing::PrintToStringParamName{});
INSTANTIATE_TEST_SUITE_P!(Crypto, CryptoRandBufferTest, [randBuf], [32usize, 100, 1024, 3000]);
//|
//| TEST(Crypto, base64)
//| {
TEST!(Crypto, base64, {
//|     auto raw = std::string_view{ "YOYO!"sv };
    let raw: &[u8] = sv!("YOYO!");
//|     auto encoded = tr_base64_encode(raw);
    let encoded = tr_base64_encode(raw);
//|     EXPECT_EQ("WU9ZTyE="sv, encoded);
    EXPECT_EQ!(sv!("WU9ZTyE="), encoded);
//|     EXPECT_EQ(raw, tr_base64_decode(encoded));
    EXPECT_EQ!(raw, tr_base64_decode(&encoded));
//|
//|     EXPECT_EQ(""sv, tr_base64_encode(""sv));
    EXPECT_EQ!(sv!(""), tr_base64_encode(sv!("")));
//|     EXPECT_EQ(""sv, tr_base64_decode(""sv));
    EXPECT_EQ!(sv!(""), tr_base64_decode(sv!("")));
//|
//|     static auto constexpr MaxBufSize = size_t{ 1024 };
    const MaxBufSize: usize = 1024;
//|     for (size_t i = 1; i <= MaxBufSize; ++i)
//|     {
    { let mut i: usize = 1; while i <= MaxBufSize {
//|         auto buf = std::string{};
        let mut buf: Vec<u8> = Vec::new();
//|         for (size_t j = 0; j < i; ++j)
//|         {
        { let mut j: usize = 0; while j < i {
//|             buf += static_cast<char>(tr_rand_int(256U));
            buf.push(tr_rand_int(256u32) as u8);
//|         }
        j = j.wrapping_add(1); } }
//|         EXPECT_EQ(buf, tr_base64_decode(tr_base64_encode(buf)));
        EXPECT_EQ!(buf, tr_base64_decode(&tr_base64_encode(&buf)));
//|
//|         buf = std::string{};
        buf = Vec::new();
//|         for (size_t j = 0; j < i; ++j)
//|         {
        { let mut j: usize = 0; while j < i {
//|             buf += static_cast<char>(1U + tr_rand_int(255U));
            buf.push(1u32.wrapping_add(tr_rand_int(255u32)) as u8);
//|         }
        j = j.wrapping_add(1); } }
//|         EXPECT_EQ(buf, tr_base64_decode(tr_base64_encode(buf)));
        EXPECT_EQ!(buf, tr_base64_decode(&tr_base64_encode(&buf)));
//|     }
    i = i.wrapping_add(1); } }
//| }
});
