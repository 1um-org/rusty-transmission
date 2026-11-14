use crate::*;
use std::ffi::c_char;
//@ upstream: libtransmission/web-utils.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint> // uint16_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t
use crate::tr_macros::*;
//|
//| /** @brief convenience function to determine if an address is an IP address (IPv4 or IPv6) */
//| bool tr_addressIsIP(char const* address);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @brief return true if the url is a http or https or UDP url that Transmission understands */
//| bool tr_urlIsValidTracker(std::string_view url);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @brief return true if the url is a [ http, https, ftp, sftp ] url that Transmission understands */
//| bool tr_urlIsValid(std::string_view url);
// [no-equivalent: declaration; definition in source section]
//|
//| struct tr_url_parsed_t
//| {
//|     // http://example.com:80/over/there?name=ferret#nose
//|
//|     std::string_view scheme; // "http"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view authority; // "example.com:80"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view host; // "example.com"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view host_wo_brackets; // "example.com" ("[::1]" -> "::1")
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view sitename; // "example"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view path; // /"over/there"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view query; // "name=ferret"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view fragment; // "nose"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     std::string_view full; // "http://example.com:80/over/there?name=ferret#nose"
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|     uint16_t port = 0;
// [no-equivalent: field; see struct tr_url_parsed_t below]
//|
//|     // returns a vector of key,val pairs, e.g.
//|     // `first=hello&second=world` -> [<"first","hello">,<"second","world">]
//|     [[nodiscard]] std::vector<std::pair<std::string_view, std::string_view>> query_entries() const;
// [no-equivalent: declaration; definition in source section]
//| };
// [gap: stored string_view; the fields are views into the caller's url buffer, kept as raw slice pointers]
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_url_parsed_t {
    pub scheme: *const [u8],
    pub authority: *const [u8],
    pub host: *const [u8],
    pub host_wo_brackets: *const [u8],
    pub sitename: *const [u8],
    pub path: *const [u8],
    pub query: *const [u8],
    pub fragment: *const [u8],
    pub full: *const [u8],
    pub port: u16,
}
impl tr_url_parsed_t {
    pub fn new() -> Self {
        Self {
            scheme: &[] as &[u8] as *const [u8],
            authority: &[] as &[u8] as *const [u8],
            host: &[] as &[u8] as *const [u8],
            host_wo_brackets: &[] as &[u8] as *const [u8],
            sitename: &[] as &[u8] as *const [u8],
            path: &[] as &[u8] as *const [u8],
            query: &[] as &[u8] as *const [u8],
            fragment: &[] as &[u8] as *const [u8],
            full: &[] as &[u8] as *const [u8],
            port: 0,
        }
    }
}
impl Default for tr_url_parsed_t {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| [[nodiscard]] std::optional<tr_url_parsed_t> tr_urlParse(std::string_view url);
// [no-equivalent: declaration; definition in source section]
//|
//| // like tr_urlParse(), but with the added constraint that 'scheme'
//| // must be one we that Transmission supports for announce and scrape
//| [[nodiscard]] std::optional<tr_url_parsed_t> tr_urlParseTracker(std::string_view url);
// [no-equivalent: declaration; definition in source section]
//|
//| // Convenience function to get a log-safe version of a tracker URL.
//| // This is to avoid logging sensitive info, e.g. a personal announcer id in the URL.
//| [[nodiscard]] std::string tr_urlTrackerLogName(std::string_view url);
// [no-equivalent: declaration; definition in source section]
//|
//| template<typename BackInsertIter>
//| constexpr void tr_urlPercentEncode(BackInsertIter out, std::string_view input, bool escape_reserved = true)
//| {
// SAFETY: out must be valid for OutputIt::put (as upstream's back-insert iterator is); the caller guarantees it.
pub unsafe fn tr_urlPercentEncode<BackInsertIter: shim::OutputIt<u8>>(mut out: BackInsertIter, input: &[u8], escape_reserved: bool) {
//|     auto constexpr IsUnreserved = [](unsigned char ch)
//|     {
let IsUnreserved = |ch: u8| -> bool {
//|         return ('0' <= ch && ch <= '9') || ('a' <= ch && ch <= 'z') || ('A' <= ch && ch <= 'Z') || ch == '-' || ch == '_' ||
//|             ch == '.' || ch == '~';
            return (b'0' <= ch && ch <= b'9') || (b'a' <= ch && ch <= b'z') || (b'A' <= ch && ch <= b'Z') || ch == b'-' || ch == b'_' ||
                ch == b'.' || ch == b'~';
//|     };
};
//|
//|     auto constexpr IsReserved = [](unsigned char ch)
//|     {
let IsReserved = |ch: u8| -> bool {
//|         return ch == '!' || ch == '*' || ch == '(' || ch == ')' || ch == ';' || ch == ':' || ch == '@' || ch == '&' ||
//|             ch == '=' || ch == '+' || ch == '$' || ch == ',' || ch == '/' || ch == '?' || ch == '%' || ch == '#' || ch == '[' ||
//|             ch == ']' || ch == '\'';
            return ch == b'!' || ch == b'*' || ch == b'(' || ch == b')' || ch == b';' || ch == b':' || ch == b'@' || ch == b'&' ||
                ch == b'=' || ch == b'+' || ch == b'$' || ch == b',' || ch == b'/' || ch == b'?' || ch == b'%' || ch == b'#' || ch == b'[' ||
                ch == b']' || ch == b'\'';
//|     };
};
//|
//|     for (unsigned char ch : input)
//|     {
for ch in input.iter().copied() {
//|         if (IsUnreserved(ch) || (!escape_reserved && IsReserved(ch)))
//|         {
if IsUnreserved(ch) || (!escape_reserved && IsReserved(ch)) {
//|             out = ch;
// SAFETY: forwarded from this function's contract.
unsafe { out.put(ch) };
//|         }
}
//|         else
//|         {
else {
//|             fmt::format_to(out, "%{:02X}", ch);
// [deviation: web_utils.001]
// SAFETY: forwarded from this function's contract.
            out = unsafe { shim::copy(&bformat!("%{:02X}", ch), out) };
//|         }
}
//|     }
}
//| }
}
//|
//| template<typename BackInsertIter>
//| constexpr void tr_urlPercentEncode(BackInsertIter out, tr_sha1_digest_t const& digest)
//| {
// SAFETY: out must be valid for OutputIt::put, as for tr_urlPercentEncode; the caller guarantees it.
pub unsafe fn tr_urlPercentEncode__2<BackInsertIter: shim::OutputIt<u8>>(out: BackInsertIter, digest: &tr_sha1_digest_t) {
//|     tr_urlPercentEncode(out, std::string_view{ reinterpret_cast<char const*>(digest.data()), std::size(digest) });
// SAFETY: digest is a live 20-byte array, so the pointer and the length describe valid bytes.
    unsafe { tr_urlPercentEncode(out, shim::slice_from_raw_parts(digest.as_ptr(), digest.len()), true) };
//| }
}
//|
//| [[nodiscard]] char const* tr_webGetResponseStr(long response_code);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] std::string tr_urlPercentDecode(std::string_view /*url*/);
// [no-equivalent: declaration; definition in source section]

//@ upstream: libtransmission/web-utils.cc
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
use libc;
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdlib> // for strtoul()
// [no-equivalent: already imported]
//| #include <limits>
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
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #define PSL_STATIC
// [no-equivalent: preprocessor directive]
//| #include <libpsl.h>
use tr_libpsl_sys::*;
//|
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web-utils.h"
// [no-equivalent: header of this module is in the same file]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| // ---
//|
//| bool tr_addressIsIP(char const* address)
//| {
pub fn tr_addressIsIP(address: *const c_char) -> bool {
//|     return address != nullptr && tr_address::from_string(address).has_value();
// SAFETY: a non-null address is a NUL-terminated string, as upstream requires.
    return !address.is_null() && tr_address::from_string(unsafe { shim::cstr_to_sv(address) }).is_some();
//| }
}
//|
//| char const* tr_webGetResponseStr(long code)
//| {
pub fn tr_webGetResponseStr(code: i64) -> *const c_char {
//|     switch (code)
//|     {
    match code {
//|     case 0:
        0 => {
//|         return "No Response";
            return c"No Response".as_ptr();
        }
//|
//|     case 101:
        101 => {
//|         return "Switching Protocols";
            return c"Switching Protocols".as_ptr();
        }
//|
//|     case 200:
        200 => {
//|         return "OK";
            return c"OK".as_ptr();
        }
//|
//|     case 201:
        201 => {
//|         return "Created";
            return c"Created".as_ptr();
        }
//|
//|     case 202:
        202 => {
//|         return "Accepted";
            return c"Accepted".as_ptr();
        }
//|
//|     case 203:
        203 => {
//|         return "Non-Authoritative Information";
            return c"Non-Authoritative Information".as_ptr();
        }
//|
//|     case 204:
        204 => {
//|         return "No Content";
            return c"No Content".as_ptr();
        }
//|
//|     case 205:
        205 => {
//|         return "Reset Content";
            return c"Reset Content".as_ptr();
        }
//|
//|     case 206:
        206 => {
//|         return "Partial Content";
            return c"Partial Content".as_ptr();
        }
//|
//|     case 300:
        300 => {
//|         return "Multiple Choices";
            return c"Multiple Choices".as_ptr();
        }
//|
//|     case 301:
        301 => {
//|         return "Moved Permanently";
            return c"Moved Permanently".as_ptr();
        }
//|
//|     case 302:
        302 => {
//|         return "Found";
            return c"Found".as_ptr();
        }
//|
//|     case 303:
        303 => {
//|         return "See Other";
            return c"See Other".as_ptr();
        }
//|
//|     case 304:
        304 => {
//|         return "Not Modified";
            return c"Not Modified".as_ptr();
        }
//|
//|     case 305:
        305 => {
//|         return "Use Proxy";
            return c"Use Proxy".as_ptr();
        }
//|
//|     case 306:
        306 => {
//|         return " (Unused)";
            return c" (Unused)".as_ptr();
        }
//|
//|     case 307:
        307 => {
//|         return "Temporary Redirect";
            return c"Temporary Redirect".as_ptr();
        }
//|
//|     case 400:
        400 => {
//|         return "Bad Request";
            return c"Bad Request".as_ptr();
        }
//|
//|     case 401:
        401 => {
//|         return "Unauthorized";
            return c"Unauthorized".as_ptr();
        }
//|
//|     case 402:
        402 => {
//|         return "Payment Required";
            return c"Payment Required".as_ptr();
        }
//|
//|     case 403:
        403 => {
//|         return "Forbidden";
            return c"Forbidden".as_ptr();
        }
//|
//|     case 404:
        404 => {
//|         return "Not Found";
            return c"Not Found".as_ptr();
        }
//|
//|     case 405:
        405 => {
//|         return "Method Not Allowed";
            return c"Method Not Allowed".as_ptr();
        }
//|
//|     case 406:
        406 => {
//|         return "Not Acceptable";
            return c"Not Acceptable".as_ptr();
        }
//|
//|     case 407:
        407 => {
//|         return "Proxy Authentication Required";
            return c"Proxy Authentication Required".as_ptr();
        }
//|
//|     case 408:
        408 => {
//|         return "Request Timeout";
            return c"Request Timeout".as_ptr();
        }
//|
//|     case 409:
        409 => {
//|         return "Conflict";
            return c"Conflict".as_ptr();
        }
//|
//|     case 410:
        410 => {
//|         return "Gone";
            return c"Gone".as_ptr();
        }
//|
//|     case 411:
        411 => {
//|         return "Length Required";
            return c"Length Required".as_ptr();
        }
//|
//|     case 412:
        412 => {
//|         return "Precondition Failed";
            return c"Precondition Failed".as_ptr();
        }
//|
//|     case 413:
        413 => {
//|         return "Request Entity Too Large";
            return c"Request Entity Too Large".as_ptr();
        }
//|
//|     case 414:
        414 => {
//|         return "Request-URI Too Long";
            return c"Request-URI Too Long".as_ptr();
        }
//|
//|     case 415:
        415 => {
//|         return "Unsupported Media Type";
            return c"Unsupported Media Type".as_ptr();
        }
//|
//|     case 416:
        416 => {
//|         return "Requested Range Not Satisfiable";
            return c"Requested Range Not Satisfiable".as_ptr();
        }
//|
//|     case 417:
        417 => {
//|         return "Expectation Failed";
            return c"Expectation Failed".as_ptr();
        }
//|
//|     case 421:
        421 => {
//|         return "Misdirected Request";
            return c"Misdirected Request".as_ptr();
        }
//|
//|     case 500:
        500 => {
//|         return "Internal Server Error";
            return c"Internal Server Error".as_ptr();
        }
//|
//|     case 501:
        501 => {
//|         return "Not Implemented";
            return c"Not Implemented".as_ptr();
        }
//|
//|     case 502:
        502 => {
//|         return "Bad Gateway";
            return c"Bad Gateway".as_ptr();
        }
//|
//|     case 503:
        503 => {
//|         return "Service Unavailable";
            return c"Service Unavailable".as_ptr();
        }
//|
//|     case 504:
        504 => {
//|         return "Gateway Timeout";
            return c"Gateway Timeout".as_ptr();
        }
//|
//|     case 505:
        505 => {
//|         return "HTTP Version Not Supported";
            return c"HTTP Version Not Supported".as_ptr();
        }
//|
//|     default:
        _ => {
//|         return "Unknown Error";
            return c"Unknown Error".as_ptr();
        }
//|     }
    }
//| }
}
//|
//| // --- URLs
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| constexpr std::optional<uint16_t> getPortForScheme(std::string_view scheme)
//| {
fn getPortForScheme(scheme: &[u8]) -> Option<u16> {
//|     auto constexpr KnownSchemes = std::array<std::pair<std::string_view, uint16_t>, 5>{ {
//|         { "ftp"sv, 21U },
//|         { "http"sv, 80U },
//|         { "https"sv, 443U },
//|         { "sftp"sv, 22U },
//|         { "udp"sv, 80U },
//|     } };
    let KnownSchemes: [(&[u8], u16); 5] = [(sv!("ftp"), 21), (sv!("http"), 80), (sv!("https"), 443), (sv!("sftp"), 22), (sv!("udp"), 80)];
//|
//|     for (auto const& [known_scheme, port] : KnownSchemes)
//|     {
    for (known_scheme, port) in KnownSchemes.iter() {
//|         if (scheme == known_scheme)
//|         {
        if scheme == *known_scheme {
//|             return port;
            return Some(*port);
//|         }
        }
//|     }
    }
//|
//|     return {};
    return None;
//| }
}
//|
//| TR_CONSTEXPR20 bool urlCharsAreValid(std::string_view url)
//| {
fn urlCharsAreValid(url: &[u8]) -> bool {
//|     // rfc2396
//|     auto constexpr ValidChars = std::string_view{
//|         "abcdefghijklmnopqrstuvwxyz" // lowalpha
//|         "ABCDEFGHIJKLMNOPQRSTUVWXYZ" // upalpha
//|         "0123456789" // digit
//|         "-_.!~*'()" // mark
//|         ";/?:@&=+$," // reserved
//|         "<>#%<\"" // delims
//|         "{}|\\^[]`" // unwise
//|     };
    let ValidChars: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.!~*'();/?:@&=+$,<>#%<\"{}|\\^[]`";
//|
//|     return !std::empty(url) &&
//|         std::all_of(std::begin(url), std::end(url), [&ValidChars](auto ch) { return tr_strv_contains(ValidChars, ch); });
    return !url.is_empty() && url.iter().all(|&ch| tr_strv_contains(ValidChars, ch));
//| }
}
//|
//| bool tr_isValidTrackerScheme(std::string_view scheme)
//| {
fn tr_isValidTrackerScheme(scheme: &[u8]) -> bool {
//|     auto constexpr Schemes = std::array<std::string_view, 3>{ "http"sv, "https"sv, "udp"sv };
    let Schemes: [&[u8]; 3] = [sv!("http"), sv!("https"), sv!("udp")];
//|     return std::find(std::begin(Schemes), std::end(Schemes), scheme) != std::end(Schemes);
    return Schemes.iter().position(|e| *e == scheme).unwrap_or(Schemes.len()) != Schemes.len();
//| }
}
//|
//| bool isAsciiNonUpperCase(std::string_view host)
//| {
fn isAsciiNonUpperCase(host: &[u8]) -> bool {
//|     return std::all_of(
//|         std::begin(host),
//|         std::end(host),
//|         [](unsigned char ch) { return (ch < 128) && (std::isupper(ch) == 0); });
// SAFETY: isupper is only called on a byte value (0..=255), after the ch < 128 check, as upstream does.
    return host.iter().all(|&ch| (ch < 128) && (unsafe { libc::isupper(ch as i32) } == 0));
//| }
}
//|
//| // www.example.com -> example
//| // www.example.co.uk -> example
//| // 127.0.0.1 -> 127.0.0.1
//| std::string_view getSiteName(std::string_view host)
//| {
fn getSiteName(mut host: &[u8]) -> &[u8] {
//|     // is it empty?
//|     if (std::empty(host))
//|     {
    if host.is_empty() {
//|         return host;
        return host;
//|     }
    }
//|
//|     // is it an IP?
//|     if (auto const addr = tr_address::from_string(host); addr)
//|     {
    { let addr = tr_address::from_string(host); if addr.is_some() {
//|         return host;
        return host;
//|     }
    } }
//|
//|     TR_ASSERT(psl_builtin() != nullptr);
// SAFETY: psl_builtin takes no arguments and has no precondition; the null result is what the next check tests.
    TR_ASSERT!(!unsafe { psl_builtin() }.is_null());
//|     if (psl_builtin() == nullptr)
//|     {
// SAFETY: psl_builtin takes no arguments and has no precondition; this call tests its null result.
    if unsafe { psl_builtin() }.is_null() {
//|         tr_logAddWarn("psl_builtin is null");
        tr_logAddWarn!(b"psl_builtin is null".to_vec());
//|         return host;
        return host;
//|     }
    }
//|
//|     // psl needs a zero-terminated hostname
//|     auto const szhost = tr_urlbuf{ host };
    let szhost = tr_urlbuf::new__2((host,));
//|
//|     // is it a registered name?
//|     if (isAsciiNonUpperCase(host))
//|     {
    if isAsciiNonUpperCase(host) {
//|         // www.example.co.uk -> example.co.uk
//|         if (char const* const top = psl_registrable_domain(psl_builtin(), std::data(szhost)); top != nullptr)
//|         {
// SAFETY: psl_builtin is static, and szhost is a NUL-terminated copy of host that outlives this call.
        { let top: *const c_char = unsafe { psl_registrable_domain(psl_builtin(), szhost.data__2() as *const c_char) }; if !top.is_null() {
//|             host.remove_prefix(top - std::data(szhost));
// SAFETY: top points into szhost, so the offset lies within szhost's buffer.
            host = &host[(unsafe { top.offset_from(szhost.data__2() as *const c_char) }) as usize..];
//|         }
        } }
//|     }
//|     else if (char* lower = nullptr; psl_str_to_utf8lower(std::data(szhost), nullptr, nullptr, &lower) == PSL_SUCCESS)
//|     {
// SAFETY: szhost is a NUL-terminated string, and lower is set by psl_str_to_utf8lower on success.
    } else { let mut lower: *mut c_char = std::ptr::null_mut(); if unsafe { psl_str_to_utf8lower(szhost.data__2() as *const c_char, std::ptr::null(), std::ptr::null(), &mut lower) } == psl_error_t::PSL_SUCCESS {
//|         // www.example.co.uk -> example.co.uk
//|         if (char const* const top = psl_registrable_domain(psl_builtin(), lower); top != nullptr)
//|         {
// SAFETY: psl_builtin is static, and lower is the NUL-terminated string that psl_str_to_utf8lower wrote.
        { let top: *const c_char = unsafe { psl_registrable_domain(psl_builtin(), lower as *const c_char) }; if !top.is_null() {
//|             host.remove_prefix(top - lower);
// [upstream-bug: UB-web_utils-001]
// SAFETY: top points into lower, so the offset lies within lower's buffer.
            host = &host[(unsafe { top.offset_from(lower as *const c_char) }) as usize..];
//|         }
        } }
//|
//|         psl_free_string(lower);
// SAFETY: lower was allocated by psl_str_to_utf8lower and is freed exactly once, here.
        unsafe { psl_free_string(lower) };
//|     }
    } }
//|
//|     // example.co.uk -> example
//|     if (auto const dot_pos = host.find('.'); dot_pos != std::string_view::npos)
//|     {
    { let dot_pos = shim::sv_find(host, &b'.'); if dot_pos != usize::MAX {
//|         host = host.substr(0, dot_pos);
        host = &host[0..std::cmp::min(dot_pos, host.len())];
//|     }
    } }
//|
//|     return host;
    return host;
//| }
}
//|
//| // Not part of the RFC3986 standard, but included for convenience
//| // when using the result with API that does not accept IPv6 address
//| // strings that are wrapped in square brackets (e.g. inet_pton())
//| std::string_view getHostWoBrackets(std::string_view host)
//| {
fn getHostWoBrackets(mut host: &[u8]) -> &[u8] {
//|     if (tr_strv_starts_with(host, '['))
//|     {
    if tr_strv_starts_with(host, b'[') {
//|         host.remove_prefix(1);
        host = &host[1..];
//|         host.remove_suffix(1);
        host = &host[..host.len() - 1];
//|     }
    }
//|     return host;
    return host;
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::optional<tr_url_parsed_t> tr_urlParse(std::string_view url)
//| {
pub fn tr_urlParse(mut url: &[u8]) -> Option<tr_url_parsed_t> {
//|     url = tr_strv_strip(url);
    url = tr_strv_strip(url);
//|
//|     auto parsed = tr_url_parsed_t{};
    let mut parsed = tr_url_parsed_t::new();
//|     parsed.full = url;
    parsed.full = url as *const [u8];
//|
//|     // So many magnet links are malformed, e.g. not escaping text
//|     // in the display name, that we're better off handling magnets
//|     // as a special case before even scanning for invalid chars.
//|     if (auto constexpr MagnetStart = "magnet:?"sv; tr_strv_starts_with(url, MagnetStart))
//|     {
    { let MagnetStart = sv!("magnet:?"); if tr_strv_starts_with__2(url, MagnetStart) {
//|         parsed.scheme = "magnet"sv;
        parsed.scheme = sv!("magnet") as *const [u8];
//|         parsed.query = url.substr(std::size(MagnetStart));
        parsed.query = &url[MagnetStart.len()..] as *const [u8];
//|         return parsed;
        return Some(parsed);
//|     }
    } }
//|
//|     if (!urlCharsAreValid(url))
//|     {
    if !urlCharsAreValid(url) {
//|         return std::nullopt;
        return None;
//|     }
    }
//|
//|     // scheme
//|     parsed.scheme = tr_strv_sep(&url, ':');
    parsed.scheme = tr_strv_sep__3(&mut url, b':') as *const [u8];
//|     if (std::empty(parsed.scheme))
//|     {
// [deviation: web_utils.003]
// SAFETY: parsed.scheme was just set to a view into url, which outlives parsed.
    if unsafe { (&*parsed.scheme).is_empty() } {
//|         return std::nullopt;
        return None;
//|     }
    }
//|
//|     // authority
//|     // The authority component is preceded by a double slash ("//") and is
//|     // terminated by the next slash ("/"), question mark ("?"), or number
//|     // sign ("#") character, or by the end of the URI.
//|     if (auto key = "//"sv; tr_strv_starts_with(url, key))
//|     {
    { let key = sv!("//"); if tr_strv_starts_with__2(url, key) {
//|         url.remove_prefix(std::size(key));
        url = &url[key.len()..];
//|         auto pos = url.find_first_of("/?#");
        let mut pos = shim::sv_find_first_of(url, b"/?#");
//|         parsed.authority = url.substr(0, pos);
        parsed.authority = &url[0..std::cmp::min(pos, url.len())] as *const [u8];
//|         url = pos == std::string_view::npos ? ""sv : url.substr(pos);
        url = if pos == usize::MAX { sv!("") } else { &url[pos..] };
//|
//|         // A host identified by an Internet Protocol literal address, version 6
//|         // [RFC3513] or later, is distinguished by enclosing the IP literal
//|         // within square brackets ("[" and "]").  This is the only place where
//|         // square bracket characters are allowed in the URI syntax.
//|         auto remain = parsed.authority;
// SAFETY: parsed.authority was just set to a view into url, which outlives this call.
        let mut remain: &[u8] = unsafe { &*parsed.authority };
//|         if (tr_strv_starts_with(remain, '['))
//|         {
        if tr_strv_starts_with(remain, b'[') {
//|             pos = remain.find(']');
            pos = shim::sv_find(remain, &b']');
//|             if (pos == std::string_view::npos)
//|             {
            if pos == usize::MAX {
//|                 return std::nullopt;
                return None;
//|             }
            }
//|             parsed.host = remain.substr(0, pos + 1);
            parsed.host = &remain[0..std::cmp::min(pos.wrapping_add(1), remain.len())] as *const [u8];
//|             remain.remove_prefix(pos + 1);
            remain = &remain[pos.wrapping_add(1)..];
//|         }
//|         // Not legal by RFC3986 standards, but sometimes users omit
//|         // square brackets for an IPv6 address with an implicit port
//|         else if (std::count(std::begin(remain), std::end(remain), ':') > 1U)
//|         {
        } else if remain.iter().filter(|e| **e == b':').count() > 1 {
//|             parsed.host = remain;
            parsed.host = remain as *const [u8];
//|             remain = ""sv;
            remain = sv!("");
//|         }
//|         else
//|         {
        } else {
//|             pos = remain.find(':');
            pos = shim::sv_find(remain, &b':');
//|             parsed.host = remain.substr(0, pos);
            parsed.host = &remain[0..std::cmp::min(pos, remain.len())] as *const [u8];
//|             remain.remove_prefix(std::size(parsed.host));
// [deviation: web_utils.004]
// SAFETY: parsed.host was just set to a view into remain's buffer, which outlives this use.
            remain = &remain[unsafe { (&*parsed.host).len() }..];
//|         }
        }
//|
//|         if (std::empty(remain))
//|         {
        if remain.is_empty() {
//|             auto const port = getPortForScheme(parsed.scheme);
// SAFETY: parsed.scheme is a view into url, which outlives parsed.
            let port = getPortForScheme(unsafe { &*parsed.scheme });
//|             if (!port)
//|             {
            if port.is_none() {
//|                 return std::nullopt;
                return None;
//|             }
            }
//|             parsed.port = *port;
            parsed.port = port.unwrap();
//|         }
//|         else if (tr_strv_starts_with(remain, ':'))
//|         {
        } else if tr_strv_starts_with(remain, b':') {
//|             remain.remove_prefix(1);
            remain = &remain[1..];
//|             auto const port = tr_num_parse<uint16_t>(remain);
            let port = tr_num_parse::<u16>(remain, None, 10);
//|             if (!port || *port == 0U)
//|             {
            if port.is_none() || port.unwrap() == 0 {
//|                 return std::nullopt;
                return None;
//|             }
            }
//|             parsed.port = *port;
            parsed.port = port.unwrap();
//|         }
//|         else
//|         {
        } else {
//|             return std::nullopt;
            return None;
//|         }
        }
//|
//|         parsed.host_wo_brackets = getHostWoBrackets(parsed.host);
// SAFETY: parsed.host is a view into url, which outlives parsed.
        parsed.host_wo_brackets = getHostWoBrackets(unsafe { &*parsed.host }) as *const [u8];
//|         parsed.sitename = getSiteName(parsed.host);
// SAFETY: parsed.host is a view into url, which outlives parsed.
        parsed.sitename = getSiteName(unsafe { &*parsed.host }) as *const [u8];
//|     }
    } }
//|
//|     //  The path is terminated by the first question mark ("?") or
//|     //  number sign ("#") character, or by the end of the URI.
//|     auto pos = url.find_first_of("?#");
    let mut pos = shim::sv_find_first_of(url, b"?#");
//|     parsed.path = url.substr(0, pos);
    parsed.path = &url[0..std::cmp::min(pos, url.len())] as *const [u8];
//|     url = pos == std::string_view::npos ? ""sv : url.substr(pos);
    url = if pos == usize::MAX { sv!("") } else { &url[pos..] };
//|
//|     // query
//|     if (tr_strv_starts_with(url, '?'))
//|     {
    if tr_strv_starts_with(url, b'?') {
//|         url.remove_prefix(1);
        url = &url[1..];
//|         pos = url.find('#');
        pos = shim::sv_find(url, &b'#');
//|         parsed.query = url.substr(0, pos);
        parsed.query = &url[0..std::cmp::min(pos, url.len())] as *const [u8];
//|         url = pos == std::string_view::npos ? ""sv : url.substr(pos);
        url = if pos == usize::MAX { sv!("") } else { &url[pos..] };
//|     }
    }
//|
//|     // fragment
//|     if (tr_strv_starts_with(url, '#'))
//|     {
    if tr_strv_starts_with(url, b'#') {
//|         parsed.fragment = url.substr(1);
        parsed.fragment = &url[1..] as *const [u8];
//|     }
    }
//|
//|     return parsed;
    return Some(parsed);
//| }
}
//|
//| std::optional<tr_url_parsed_t> tr_urlParseTracker(std::string_view url)
//| {
pub fn tr_urlParseTracker(url: &[u8]) -> Option<tr_url_parsed_t> {
//|     auto const parsed = tr_urlParse(url);
    let parsed = tr_urlParse(url);
//|     return parsed && tr_isValidTrackerScheme(parsed->scheme) ? parsed : std::nullopt;
// SAFETY: the && makes parsed Some before its scheme is read, and the scheme view points into url, which outlives this call.
    return if parsed.is_some() && tr_isValidTrackerScheme(unsafe { &*parsed.as_ref().unwrap().scheme }) { parsed } else { None };
//| }
}
//|
//| bool tr_urlIsValidTracker(std::string_view url)
//| {
pub fn tr_urlIsValidTracker(url: &[u8]) -> bool {
//|     return !!tr_urlParseTracker(url);
    return tr_urlParseTracker(url).is_some();
//| }
}
//|
//| bool tr_urlIsValid(std::string_view url)
//| {
pub fn tr_urlIsValid(url: &[u8]) -> bool {
//|     auto constexpr Schemes = std::array<std::string_view, 5>{ "http"sv, "https"sv, "ftp"sv, "sftp"sv, "udp"sv };
    let Schemes: [&[u8]; 5] = [sv!("http"), sv!("https"), sv!("ftp"), sv!("sftp"), sv!("udp")];
//|     auto const parsed = tr_urlParse(url);
    let parsed = tr_urlParse(url);
//|     return parsed && std::find(std::begin(Schemes), std::end(Schemes), parsed->scheme) != std::end(Schemes);
// SAFETY: the && makes parsed Some before its scheme is read, and the scheme view points into url, which outlives this call.
    return parsed.is_some() && Schemes.iter().position(|e| *e == unsafe { &*parsed.as_ref().unwrap().scheme }).unwrap_or(Schemes.len()) != Schemes.len();
//| }
}
//|
//| std::string tr_urlTrackerLogName(std::string_view url)
//| {
pub fn tr_urlTrackerLogName(url: &[u8]) -> Vec<u8> {
//|     if (auto const parsed = tr_urlParse(url); parsed)
//|     {
    { let parsed = tr_urlParse(url); if parsed.is_some() {
//|         return fmt::format("{:s}://{:s}:{:d}", parsed->scheme, parsed->host, parsed->port);
// [deviation: web_utils.002]
// SAFETY: parsed is Some in this branch, and its views point into url, which outlives this call.
        return unsafe { bformat!("{}://{}:{}", B(&*parsed.as_ref().unwrap().scheme), B(&*parsed.as_ref().unwrap().host), parsed.as_ref().unwrap().port) };
//|     }
    } }
//|
//|     // we have an invalid URL, we log the full string
//|     return std::string{ url };
    return url.to_vec();
//| }
}
//|
//| std::vector<std::pair<std::string_view, std::string_view>> tr_url_parsed_t::query_entries() const
//| {
impl tr_url_parsed_t {
pub fn query_entries(&self) -> Vec<(&[u8], &[u8])> {
//|     auto tmp = query;
// SAFETY: query is a view into the url buffer, which outlives the parsed object, as in upstream.
    let mut tmp: &[u8] = unsafe { &*self.query };
//|     auto ret = std::vector<std::pair<std::string_view, std::string_view>>{};
    let mut ret: Vec<(&[u8], &[u8])> = Vec::new();
//|     ret.reserve(std::count(std::begin(tmp), std::end(tmp), '&') + 1U);
    ret.reserve((tmp.iter().filter(|e| **e == b'&').count() as isize + 1) as usize);
//|     while (!std::empty(tmp))
//|     {
    while !tmp.is_empty() {
//|         auto val = tr_strv_sep(&tmp, '&');
        let mut val = tr_strv_sep__3(&mut tmp, b'&');
//|         auto key = tr_strv_sep(&val, '=');
        let key = tr_strv_sep__3(&mut val, b'=');
//|         ret.emplace_back(key, val);
        ret.push((key, val));
//|     }
    }
//|     return ret;
    return ret;
//| }
} }
//|
//| std::string tr_urlPercentDecode(std::string_view in)
//| {
pub fn tr_urlPercentDecode(mut r#in: &[u8]) -> Vec<u8> {
//|     auto out = std::string{};
    let mut out: Vec<u8> = Vec::new();
//|     out.reserve(std::size(in));
    out.reserve(r#in.len());
//|
//|     for (;;)
//|     {
    loop {
//|         auto pos = in.find('%');
        let pos = shim::sv_find(r#in, &b'%');
//|         out += in.substr(0, pos);
        out.extend_from_slice(&r#in[0..std::cmp::min(pos, r#in.len())]);
//|         if (pos == std::string_view::npos)
//|         {
        if pos == usize::MAX {
//|             break;
            break;
//|         }
        }
//|
//|         in.remove_prefix(pos);
        r#in = &r#in[pos..];
//|         if (std::size(in) >= 3 && in[0] == '%' && (std::isxdigit(in[1]) != 0) && (std::isxdigit(in[2]) != 0))
//|         {
// SAFETY: isxdigit is only called on byte values (0..=255), as upstream does.
        if r#in.len() >= 3 && r#in[0] == b'%' && unsafe { (libc::isxdigit(r#in[1] as i32) != 0) && (libc::isxdigit(r#in[2] as i32) != 0) } {
//|             auto hexstr = std::array<char, 3>{ in[1], in[2], '\0' };
            let hexstr: [u8; 3] = [r#in[1], r#in[2], b'\0'];
//|             auto const hex = strtoul(std::data(hexstr), nullptr, 16);
// SAFETY: hexstr is a NUL-terminated three-byte buffer, as strtoul requires.
            let hex = unsafe { libc::strtoul(hexstr.as_ptr() as *const c_char, std::ptr::null_mut(), 16) };
//|             out += char(hex);
            out.push(hex as u8);
//|             in.remove_prefix(3);
            r#in = &r#in[3..];
//|         }
        }
//|         else
//|         {
        else {
//|             out += in.front();
            out.push(r#in[0]);
//|             in.remove_prefix(1);
            r#in = &r#in[1..];
//|         }
        }
//|     }
    }
//|
//|     return out;
    return out;
//| }
}
