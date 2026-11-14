use crate::*;
//@ upstream: libtransmission/tr-macros.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // for std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // for uint32_t
// [no-equivalent: #include of C++ standard library]
//|
//| // ---
//|
//| #if __cplusplus >= 202002L || _MSVC_LANG >= 202002L
// [no-equivalent: preprocessor directive]
//| #define TR_CONSTEXPR20 constexpr
// [no-equivalent: C++ language-version macro]
//| #else
// [no-equivalent: preprocessor directive]
//| #define TR_CONSTEXPR20
// [no-equivalent: inactive configuration (__cplusplus)]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #if __cplusplus >= 202302L // _MSVC_LANG value for C++23 not available yet
// [no-equivalent: preprocessor directive]
//| #define TR_CONSTEXPR23 constexpr
// [no-equivalent: inactive configuration (__cplusplus)]
//| #else
// [no-equivalent: preprocessor directive]
//| #define TR_CONSTEXPR23
// [no-equivalent: C++ language-version macro]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| // ---
//|
//| #ifdef _WIN32
// [no-equivalent: preprocessor directive]
//| #define TR_IF_WIN32(ThenValue, ElseValue) ThenValue
// [no-equivalent: out-of-scope platform]
//| #else
// [no-equivalent: preprocessor directive]
//| #define TR_IF_WIN32(ThenValue, ElseValue) ElseValue
#[macro_export]
macro_rules! TR_IF_WIN32 {
    ($ThenValue:expr, $ElseValue:expr) => {
        $ElseValue
    };
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __UCLIBC__
// [no-equivalent: preprocessor directive]
//| #define TR_UCLIBC_CHECK_VERSION(major, minor, micro) \
// [no-equivalent: out-of-scope platform]
//|     (__UCLIBC_MAJOR__ > (major) || (__UCLIBC_MAJOR__ == (major) && __UCLIBC_MINOR__ > (minor)) || \
// [no-equivalent: out-of-scope platform]
//|      (__UCLIBC_MAJOR__ == (major) && __UCLIBC_MINOR__ == (minor) && __UCLIBC_SUBLEVEL__ >= (micro)))
// [no-equivalent: out-of-scope platform]
//| #else
// [no-equivalent: preprocessor directive]
//| #define TR_UCLIBC_CHECK_VERSION(major, minor, micro) 0
#[macro_export]
macro_rules! TR_UCLIBC_CHECK_VERSION {
    ($major:expr, $minor:expr, $micro:expr) => {
        0
    };
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| // ---
//|
//| inline auto constexpr TrInet6AddrStrlen = 46U;
pub const TrInet6AddrStrlen: u32 = 46;
//|
//| inline auto constexpr TrAddrStrlen = 64U;
pub const TrAddrStrlen: u32 = 64;
//|
//| // https://www.bittorrent.org/beps/bep_0007.html
//| // "The client SHOULD include a key parameter in its announces. The key
//| // should remain the same for a particular infohash during a torrent
//| // session. Together with the peer_id this allows trackers to uniquely
//| // identify clients for the purpose of statistics-keeping when they
//| // announce from multiple IP.
//| // The key should be generated so it has at least 32bits worth of entropy."
//| //
//| // https://www.bittorrent.org/beps/bep_0015.html
//| // "Clients that resolve hostnames to v4 and v6 and then announce to both
//| // should use the same [32-bit integer] key for both so that trackers that
//| // care about accurate statistics-keeping can match the two announces."
//| using tr_announce_key_t = uint32_t;
pub type tr_announce_key_t = u32;
//|
//| // https://www.bittorrent.org/beps/bep_0003.html
//| // A string of length 20 which this downloader uses as its id. Each
//| // downloader generates its own id at random at the start of a new
//| // download. This value will also almost certainly have to be escaped.
//| using tr_peer_id_t = std::array<char, 20>;
pub type tr_peer_id_t = [u8; 20];
//|
//| using tr_sha1_digest_t = std::array<std::byte, 20>;
pub type tr_sha1_digest_t = [u8; 20];
//|
//| using tr_sha256_digest_t = std::array<std::byte, 32>;
pub type tr_sha256_digest_t = [u8; 32];
