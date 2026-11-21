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
// [deviation: web_utils.100]
/// Reads a stored view of a tr_url_parsed_t field.
fn view<'a>(p: *const [u8]) -> &'a [u8] {
    // SAFETY: every field of a tr_url_parsed_t is either the empty slice or a view into the url buffer (or a literal) that the caller of tr_urlParse keeps alive for as long as it uses the parsed object, as upstream's string_views require.
    unsafe { &*p }
}

// [gap: stored string_view; the fields are views into the caller's url buffer, kept as raw slice pointers]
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
// [gap: Rust-only] UNS-03: the back-insert iterators upstream passes to tr_urlPercentEncode (std::back_inserter of a
// std::string or a tr_strbuf) become a safe append-only sink.
pub trait UrlSink {
    fn push_byte(&mut self, b: u8);
    fn push_bytes(&mut self, s: &[u8]);
}
impl UrlSink for Vec<u8> {
    fn push_byte(&mut self, b: u8) {
        self.push(b);
    }
    fn push_bytes(&mut self, s: &[u8]) {
        self.extend_from_slice(s);
    }
}
impl<const N: usize> UrlSink for crate::tr_strbuf::tr_strbuf<u8, N> {
    fn push_byte(&mut self, b: u8) {
        self.append(&b);
    }
    fn push_bytes(&mut self, s: &[u8]) {
        self.append__2(&s);
    }
}
//| template<typename BackInsertIter>
//| constexpr void tr_urlPercentEncode(BackInsertIter out, std::string_view input, bool escape_reserved = true)
//| {
// [deviation: web_utils.600]
pub fn tr_urlPercentEncode<O: UrlSink + ?Sized>(out: &mut O, input: &[u8], escape_reserved: bool) {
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
out.push_byte(ch);
//|         }
}
//|         else
//|         {
else {
//|             fmt::format_to(out, "%{:02X}", ch);
// [deviation: web_utils.001]
            out.push_bytes(&bformat!("%{:02X}", ch));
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
// [deviation: web_utils.600]
pub fn tr_urlPercentEncode__2<O: UrlSink + ?Sized>(out: &mut O, digest: &tr_sha1_digest_t) {
//|     tr_urlPercentEncode(out, std::string_view{ reinterpret_cast<char const*>(digest.data()), std::size(digest) });
    tr_urlPercentEncode(out, &digest[..], true);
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
// [no-equivalent: libpsl is replaced by a safe port (UNS-24); tr-libpsl-sys stays linked as the test oracle]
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
pub fn tr_addressIsIP(address: Option<&std::ffi::CStr>) -> bool {
//|     return address != nullptr && tr_address::from_string(address).has_value();
    return address.is_some_and(|address| tr_address::from_string(address.to_bytes()).is_some());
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
    return Schemes.contains(&scheme);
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
    // [deviation: web_utils.101]
    return host.iter().all(|&ch| (ch < 128) && !ch.is_ascii_uppercase());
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
    // [gap: the builtin list is compiled in, so it cannot be null]
//|     if (psl_builtin() == nullptr)
//|     {
//|         tr_logAddWarn("psl_builtin is null");
//|         return host;
//|     }
//|
//|     // psl needs a zero-terminated hostname
//|     auto const szhost = tr_urlbuf{ host };
    // [gap: psl_port works on byte slices, so no zero-terminated copy is made; psl_registrable_domain cuts at the first NUL as the C string did]
//|
//|     // is it a registered name?
//|     if (isAsciiNonUpperCase(host))
//|     {
    if isAsciiNonUpperCase(host) {
//|         // www.example.co.uk -> example.co.uk
//|         if (char const* const top = psl_registrable_domain(psl_builtin(), std::data(szhost)); top != nullptr)
//|         {
        { let top = psl_registrable_domain(host); if let Some(top) = top {
//|             host.remove_prefix(top - std::data(szhost));
            // BUG-41 (UB-web_utils-001 hardening): bounded slicing; top is always inside host, so no behaviour change
            host = host.get(top..).unwrap_or(host);
//|         }
        } }
//|     }
//|     else if (char* lower = nullptr; psl_str_to_utf8lower(std::data(szhost), nullptr, nullptr, &lower) == PSL_SUCCESS)
//|     {
    } else { let lower = psl_to_lower(host); if let Some(lower) = lower {
//|         // www.example.co.uk -> example.co.uk
//|         if (char const* const top = psl_registrable_domain(psl_builtin(), lower); top != nullptr)
//|         {
        { let top = psl_registrable_domain(&lower); if let Some(top) = top {
//|             host.remove_prefix(top - lower);
// [upstream-bug: UB-web_utils-001]
            // BUG-41 hardening: bounded slicing (the ASCII lowercased copy has host's offsets), no behaviour change
            host = host.get(top..).unwrap_or(host);
//|         }
        } }
//|
//|         psl_free_string(lower);
        // [gap: the lowercased copy is an owned Vec and is freed on drop]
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
    if view(parsed.scheme).is_empty() {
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
        let mut remain: &[u8] = view(parsed.authority);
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
            parsed.host = &remain[..=pos] as *const [u8];
//|             remain.remove_prefix(pos + 1);
            remain = &remain[pos + 1..];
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
            remain = &remain[view(parsed.host).len()..];
//|         }
        }
//|
//|         if (std::empty(remain))
//|         {
        if remain.is_empty() {
//|             auto const port = getPortForScheme(parsed.scheme);
            let port = getPortForScheme(view(parsed.scheme));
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
        parsed.host_wo_brackets = getHostWoBrackets(view(parsed.host)) as *const [u8];
//|         parsed.sitename = getSiteName(parsed.host);
        parsed.sitename = getSiteName(view(parsed.host)) as *const [u8];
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
    return if parsed.as_ref().is_some_and(|p| tr_isValidTrackerScheme(view(p.scheme))) { parsed } else { None };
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
    return parsed.as_ref().is_some_and(|p| Schemes.contains(&view(p.scheme)));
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
        return bformat!("{}://{}:{}", B(view(parsed.as_ref().unwrap().scheme)), B(view(parsed.as_ref().unwrap().host)), parsed.as_ref().unwrap().port);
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
/// Safe views of the stored fields, borrowed for as long as `self` is (the fields are views into the url buffer the caller of tr_urlParse keeps alive while using the parsed object, as with query_entries()).
pub fn scheme_bytes(&self) -> &[u8] {
    view(self.scheme)
}
pub fn host_bytes(&self) -> &[u8] {
    view(self.host)
}
pub fn sitename_bytes(&self) -> &[u8] {
    view(self.sitename)
}
pub fn path_bytes(&self) -> &[u8] {
    view(self.path)
}
pub fn query_bytes(&self) -> &[u8] {
    view(self.query)
}
pub fn fragment_bytes(&self) -> &[u8] {
    view(self.fragment)
}
pub fn query_entries(&self) -> Vec<(&[u8], &[u8])> {
//|     auto tmp = query;
    let mut tmp: &[u8] = view(self.query);
//|     auto ret = std::vector<std::pair<std::string_view, std::string_view>>{};
    let mut ret: Vec<(&[u8], &[u8])> = Vec::new();
//|     ret.reserve(std::count(std::begin(tmp), std::end(tmp), '&') + 1U);
    ret.reserve(tmp.iter().filter(|e| **e == b'&').count() + 1);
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
        // [deviation: web_utils.101]
        if r#in.len() >= 3 && r#in[0] == b'%' && r#in[1].is_ascii_hexdigit() && r#in[2].is_ascii_hexdigit() {
//|             auto hexstr = std::array<char, 3>{ in[1], in[2], '\0' };
            let hexstr: [u8; 3] = [r#in[1], r#in[2], b'\0'];
//|             auto const hex = strtoul(std::data(hexstr), nullptr, 16);
            // [deviation: web_utils.101] both digits were checked above, so the value is that of the two hex digits
            let hex = u8::from_str_radix(std::str::from_utf8(&hexstr[..2]).unwrap(), 16).unwrap();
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
// [gap: libpsl replaced by a safe port of its builtin-list lookup (UNS-24); tr-libpsl-sys stays as the test oracle]
mod psl_port {
    use std::collections::HashMap;
    use std::sync::OnceLock;

//@ upstream: third-party/libpsl/src/lookup_string_in_fixed_set.c
//| /* Copyright 2015-2016 The Chromium Authors. All rights reserved.
//|  * Use of this source code is governed by a BSD-style license that can be
//|  * found in the LICENSE.chromium file.
//|  *
//|  * Converted to C89 2015 by Tim Rühsen
//|  */
//|
//| #include <stddef.h>
//|
//| #define CHECK_LT(a, b) if ((a) >= b) return 0
//|
//| static const char multibyte_length_table[16] = {
//| 	0, 0, 0, 0,	 /* 0x00-0x3F */
//| 	0, 0, 0, 0,	 /* 0x40-0x7F */
//| 	0, 0, 0, 0,	 /* 0x80-0xBF */
//| 	2, 2, 3, 4,	 /* 0xC0-0xFF */
//| };
//|
//|
//| /*
//|  * Get length of multibyte character sequence starting at a given byte.
//|  * Returns zero if the byte is not a valid leading byte in UTF-8.
//|  */
//| static int GetMultibyteLength(char c) {
//| 	return multibyte_length_table[((unsigned char)c) >> 4];
//| }
//|
//| /*
//|  * Moves pointers one byte forward.
//|  */
//| static void NextPos(const unsigned char** pos,
//| 	const char** key,
//| 	const char** multibyte_start)
//| {
//| 	++*pos;
//| 	if (*multibyte_start) {
//| 		/* Advance key to next byte in multibyte sequence. */
//| 		++*key;
//| 		/* Reset multibyte_start if last byte in multibyte sequence was consumed. */
//| 		if (*key - *multibyte_start == GetMultibyteLength(**multibyte_start))
//| 			*multibyte_start = 0;
//| 	} else {
//| 		if (GetMultibyteLength(**key)) {
//| 			/* Multibyte prefix was matched in the dafsa, start matching multibyte
//| 			 * content in next round. */
//| 			*multibyte_start = *key;
//| 		} else {
//| 			/* Advance key as a single byte character was matched. */
//| 			++*key;
//| 		}
//| 	}
//| }
//|
//| /*
//|  * Read next offset from pos.
//|  * Returns true if an offset could be read, false otherwise.
//|  */
//|
//| static int GetNextOffset(const unsigned char** pos,
//| 	const unsigned char* end,
//| 	const unsigned char** offset)
//| {
//| 	size_t bytes_consumed;
//|
//| 	if (*pos == end)
//| 		return 0;
//|
//| 	/* When reading an offset the byte array must always contain at least
//| 	 * three more bytes to consume. First the offset to read, then a node
//| 	 * to skip over and finally a destination node. No object can be smaller
//| 	 * than one byte. */
//| 	CHECK_LT(*pos + 2, end);
//| 	switch (**pos & 0x60) {
//| 	case 0x60: /* Read three byte offset */
//| 		*offset += (((*pos)[0] & 0x1F) << 16) | ((*pos)[1] << 8) | (*pos)[2];
//| 		bytes_consumed = 3;
//| 		break;
//| 	case 0x40: /* Read two byte offset */
//| 		*offset += (((*pos)[0] & 0x1F) << 8) | (*pos)[1];
//| 		bytes_consumed = 2;
//| 		break;
//| 	default:
//| 		*offset += (*pos)[0] & 0x3F;
//| 		bytes_consumed = 1;
//| 	}
//| 	if ((**pos & 0x80) != 0) {
//| 		*pos = end;
//| 	} else {
//| 		*pos += bytes_consumed;
//| 	}
//| 	return 1;
//| }
//|
//| /*
//|  * Check if byte at offset is last in label.
//|  */
//|
//| static int IsEOL(const unsigned char* offset, const unsigned char* end)
//| {
//| 	CHECK_LT(offset, end);
//| 	return(*offset & 0x80) != 0;
//| }
//|
//| /*
//|  * Check if byte at offset matches first character in key.
//|  * This version assumes a range check was already performed by the caller.
//|  */
//|
//| static int IsMatchUnchecked(const unsigned char matcher,
//| 	const char* key,
//| 	const char* multibyte_start)
//| {
//| 	if (multibyte_start) {
//| 		/* Multibyte matching mode. */
//| 		if (multibyte_start == key) {
//| 			/* Match leading byte, which will also match the sequence length. */
//| 			return (matcher ^ 0x80) == (const unsigned char)*key;
//| 		} else {
//| 			/* Match following bytes. */
//| 			return (matcher ^ 0xC0) == (const unsigned char)*key;
//| 		}
//| 	}
//| 	/* If key points at a leading byte in a multibyte sequence, but we are not yet
//| 	 * in multibyte mode, then the dafsa should contain a special byte to indicate
//| 	 * a mode switch. */
//| 	if (GetMultibyteLength(*key)) {
//| 		return matcher == 0x1F;
//| 	}
//| 	/* Normal matching of a single byte character. */
//| 	return matcher == (const unsigned char)*key;
//| }
//|
//| /*
//|  * Check if byte at offset matches first character in key.
//|  * This version matches characters not last in label.
//|  */
//|
//| static int IsMatch(const unsigned char* offset,
//| 	const unsigned char* end,
//| 	const char* key,
//| 	const char* multibyte_start)
//| {
//| 	CHECK_LT(offset, end);
//| 	return IsMatchUnchecked(*offset, key, multibyte_start);
//| }
//|
//| /*
//|  * Check if byte at offset matches first character in key.
//|  * This version matches characters last in label.
//|  */
//|
//| static int IsEndCharMatch(const unsigned char* offset,
//| 	const unsigned char* end,
//| 	const char* key,
//| 	const char* multibyte_start)
//| {
//| 	CHECK_LT(offset, end);
//| 	return IsMatchUnchecked(*offset ^ 0x80, key, multibyte_start);
//| }
//|
//| /*
//|  * Read return value at offset.
//|  * Returns true if a return value could be read, false otherwise.
//|  */
//|
//| static int GetReturnValue(const unsigned char* offset,
//| 	const unsigned char* end,
//| 	const char* multibyte_start,
//| 	int* return_value)
//| {
//| 	CHECK_LT(offset, end);
//| 	if (!multibyte_start && (*offset & 0xE0) == 0x80) {
//| 		*return_value = *offset & 0x0F;
//| 		return 1;
//| 	}
//| 	return 0;
//| }
//|
//| /*
//|  *  Looks up the string |key| with length |key_length| in a fixed set of
//|  * strings. The set of strings must be known at compile time. It is converted to
//|  * a graph structure named a DAFSA (Deterministic Acyclic Finite State
//|  * Automaton) by the script psl-make-dafsa during compilation. This permits
//|  * efficient (in time and space) lookup. The graph generated by psl-make-dafsa
//|  * takes the form of a constant byte array which should be supplied via the
//|  * |graph| and |length| parameters.  The return value is kDafsaNotFound,
//|  * kDafsaFound, or a bitmap consisting of one or more of kDafsaExceptionRule,
//|  * kDafsaWildcardRule and kDafsaPrivateRule ORed together.
//|  * 
//|  * Lookup a domain key in a byte array generated by psl-make-dafsa.
//|  */
//|
//| /* prototype to skip warning with -Wmissing-prototypes */
//| int LookupStringInFixedSet(const unsigned char*, size_t,const char*, size_t);
//|
//| int LookupStringInFixedSet(const unsigned char* graph,
//| 	size_t length,
//| 	const char* key,
//| 	size_t key_length)
//| {
//| 	const unsigned char* pos = graph;
//| 	const unsigned char* end = graph + length;
//| 	const unsigned char* offset = pos;
//| 	const char* key_end = key + key_length;
//| 	const char* multibyte_start = 0;
//|
//| 	while (GetNextOffset(&pos, end, &offset)) {
//| 		/*char <char>+ end_char offsets
//| 		 * char <char>+ return value
//| 		 * char end_char offsets
//| 		 * char return value
//| 		 * end_char offsets
//| 		 * return_value
//| 		 */
//| 		int did_consume = 0;
//|
//| 		if (key != key_end && !IsEOL(offset, end)) {
//| 			/* Leading <char> is not a match. Don't dive into this child */
//| 			if (!IsMatch(offset, end, key, multibyte_start))
//| 				continue;
//| 			did_consume = 1;
//| 			NextPos(&offset, &key, &multibyte_start);
//| 			/* Possible matches at this point:
//| 			 * <char>+ end_char offsets
//| 			 * <char>+ return value
//| 			 * end_char offsets
//| 			 * return value
//| 			 */
//|
//| 			/* Remove all remaining <char> nodes possible */
//| 			while (!IsEOL(offset, end) && key != key_end) {
//| 				if (!IsMatch(offset, end, key, multibyte_start))
//| 					return -1;
//| 				NextPos(&offset, &key, &multibyte_start);
//| 			}
//| 		}
//| 		/* Possible matches at this point:
//| 		 * end_char offsets
//| 		 * return_value
//| 		 * If one or more <char> elements were consumed, a failure
//| 		 * to match is terminal. Otherwise, try the next node.
//| 		 */
//| 		if (key == key_end) {
//| 			int return_value;
//|
//| 			if (GetReturnValue(offset, end, multibyte_start, &return_value))
//| 				return return_value;
//| 			/* The DAFSA guarantees that if the first char is a match, all
//| 			 * remaining char elements MUST match if the key is truly present.
//| 			 */
//| 			if (did_consume)
//| 				return -1;
//| 			continue;
//| 		}
//| 		if (!IsEndCharMatch(offset, end, key, multibyte_start)) {
//| 			if (did_consume)
//| 				return -1; /* Unexpected */
//| 			continue;
//| 		}
//| 		NextPos(&offset, &key, &multibyte_start);
//| 		pos = offset; /* Dive into child */
//| 	}
//|
//| 	return -1; /* No match */
//| }
// [no-equivalent: the DAFSA walk (GetMultibyteLength, NextPos, GetNextOffset, IsEOL, IsMatch, IsEndCharMatch, GetReturnValue, LookupStringInFixedSet) is replaced by a HashMap lookup built from the list, see table() below]
// [gap: Rust-only] table() stands in for the compiled fixed set that LookupStringInFixedSet reads: it is built from list/public_suffix_list.dat the way psl-make-dafsa builds the set (flags per key)
    /// Rule key -> flags, built the way psl-make-dafsa does: `!x` exception, `*.x` wildcard stored under `x`, the first rule
    /// for an ACE key wins, both the UTF-8 and the ACE spelling are keys.
    fn table() -> &'static HashMap<Vec<u8>, u8> {
        static TABLE: OnceLock<HashMap<Vec<u8>, u8>> = OnceLock::new();
        TABLE.get_or_init(|| {
            let mut map: HashMap<Vec<u8>, u8> = HashMap::new();
            for line in String::from_utf8_lossy(LIST).lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with("//") {
                    continue;
                }
                let (flags, rule) = if let Some(r) = line.strip_prefix('!') {
                    (EXCEPTION, r)
                } else if let Some(r) = line.strip_prefix('*') {
                    match r.strip_prefix('.') {
                        Some(r) => (WILDCARD, r),
                        None => continue,
                    }
                } else {
                    (0, line)
                };
                let ace = to_ace(rule);
                if map.contains_key(ace.as_bytes()) {
                    continue;
                }
                map.insert(rule.as_bytes().to_vec(), flags);
                map.insert(ace.into_bytes(), flags);
            }
            map
        })
    }

//|
//| /* prototype to skip warning with -Wmissing-prototypes */
//| int GetUtfMode(const unsigned char *graph, size_t length);
//|
//| int GetUtfMode(const unsigned char *graph, size_t length)
//| {
//| 	return length > 0 && graph[length - 1] < 0x80;
//| }
// [no-equivalent: GetUtfMode: tells whether a DAFSA holds UTF-8 keys; the table holds both the UTF-8 and the ACE spelling]
//@ upstream: third-party/libpsl/src/psl.c
//| /*
//|  * Copyright(c) 2014-2024 Tim Ruehsen
//|  *
//|  * Permission is hereby granted, free of charge, to any person obtaining a
//|  * copy of this software and associated documentation files (the "Software"),
//|  * to deal in the Software without restriction, including without limitation
//|  * the rights to use, copy, modify, merge, publish, distribute, sublicense,
//|  * and/or sell copies of the Software, and to permit persons to whom the
//|  * Software is furnished to do so, subject to the following conditions:
//|  *
//|  * The above copyright notice and this permission notice shall be included in
//|  * all copies or substantial portions of the Software.
//|  *
//|  * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//|  * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//|  * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//|  * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//|  * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//|  * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//|  * DEALINGS IN THE SOFTWARE.
//|  *
//|  * This file is part of libpsl.
//|  *
//|  * Public Suffix List routines
//|  *
//|  * Changelog
//|  * 19.03.2014  Tim Ruehsen  created from libmget/cookie.c
//|  *
//|  */
//|
//| #if HAVE_CONFIG_H
//| # include <config.h>
//| #endif
//|
//| #if defined(__GNUC__) && defined(__GNUC_MINOR__)
//| #       define GCC_VERSION_AT_LEAST(major, minor) ((__GNUC__ > (major)) || (__GNUC__ == (major) && __GNUC_MINOR__ >= (minor)))
//| #else
//| #       define GCC_VERSION_AT_LEAST(major, minor) 0
//| #endif
//|
//| #include <sys/types.h>
//| #include <sys/stat.h>
//|
//| #if defined(_WIN32) && (defined(WITH_LIBIDN2) || defined(WITH_LIBIDN))
//| # ifndef WIN32_LEAN_AND_MEAN
//| # define WIN32_LEAN_AND_MEAN
//| # endif
//| # include <windows.h> /* for GetACP() */
//| #endif
//|
//| #if defined(_MSC_VER) && ! defined(ssize_t)
//| # include <basetsd.h>
//| typedef SSIZE_T ssize_t;
//| #endif
//|
//| #include <stdio.h>
//| #include <stdlib.h>
//| #include <string.h>
//| #include <ctype.h>
//| #include <time.h>
//| #include <errno.h>
//| #include <limits.h> /* for UINT_MAX */
//|
//| #ifdef HAVE_NL_LANGINFO
//| # include <langinfo.h>
//| #endif
//|
//| #ifdef _WIN32
//| #	include <malloc.h>
//| #endif
//|
//| #ifdef WITH_LIBICU
//| #	include <unicode/uversion.h>
//| #	include <unicode/ustring.h>
//| #	include <unicode/uidna.h>
//| #	include <unicode/ucnv.h>
//| #elif defined(WITH_LIBIDN2)
//| #	include <iconv.h>
//| #	include <idn2.h>
//| #	include <unicase.h>
//| #	include <unistr.h>
//| #elif defined(WITH_LIBIDN)
//| #	include <iconv.h>
//| #	include <stringprep.h>
//| #	include <idna.h>
//| #	include <unicase.h>
//| #	include <unistr.h>
//| #endif
//|
//| #ifdef WINICONV_CONST
//| #  define ICONV_CONST WINICONV_CONST
//| #endif
//| #ifndef ICONV_CONST
//| #  define ICONV_CONST
//| #endif
//|
//|
//| #include <libpsl.h>
//|
//| /**
//|  * SECTION:libpsl
//|  * @short_description: Public Suffix List library functions
//|  * @title: libpsl
//|  * @stability: Stable
//|  * @include: libpsl.h
//|  *
//|  * [Public Suffix List](https://publicsuffix.org/) library functions.
//|  *
//|  */
//|
//| #define countof(a) (sizeof(a)/sizeof(*(a)))
//|
//| #define PRIV_PSL_FLAG_EXCEPTION (1<<0)
    const EXCEPTION: u8 = 1 << 0;
//| #define PRIV_PSL_FLAG_WILDCARD  (1<<1)
    const WILDCARD: u8 = 1 << 1;

//| #define PRIV_PSL_FLAG_ICANN     (1<<2) /* entry of ICANN section */
//| #define PRIV_PSL_FLAG_PRIVATE   (1<<3) /* entry of PRIVATE section */
//| #define PRIV_PSL_FLAG_PLAIN     (1<<4) /* just used for PSL syntax checking */
// [no-equivalent: PRIV_PSL_FLAG_ICANN, _PRIVATE, _PLAIN: only the any-type lookup is ported]
//|
//| typedef struct {
//| 	char
//| 		label_buf[128];
//| 	const char *
//| 		label;
//| 	unsigned short
//| 		length;
//| 	unsigned char
//| 		nlabels, /* number of labels */
//| 		flags;
//| } psl_entry_t;
//|
//| /* stripped down version libmget vector routines */
//| typedef struct {
//| 	int
//| 		(*cmp)(const psl_entry_t **, const psl_entry_t **); /* comparison function */
//| 	psl_entry_t
//| 		**entry; /* pointer to array of pointers to elements */
//| 	int
//| 		max,     /* allocated elements */
//| 		cur;     /* number of elements in use */
//| } psl_vector_t;
//|
//| struct psl_ctx_st {
//| 	psl_vector_t
//| 		*suffixes;
//| 	unsigned char
//| 		*dafsa;
//| 	size_t
//| 		dafsa_size;
//| 	int
//| 		nsuffixes,
//| 		nexceptions,
//| 		nwildcards;
//| 	unsigned
//| 		utf8 : 1; /* 1: data contains UTF-8 + punycode encoded rules */
//| };
//|
// [no-equivalent: license text, includes, platform shims, libpsl.h, countof, psl_entry_t, psl_vector_t, psl_ctx_t: the rules are a HashMap of key to flags]
//| /* include the PSL data generated by psl-make-dafsa */
//| #ifdef ENABLE_BUILTIN
//| #include "suffixes_dafsa.h"
    /// The vendored list libpsl's builtin data is generated from (list/public_suffix_list.dat).
    static LIST: &[u8] = include_bytes!("../../../upstream/third-party/libpsl/list/public_suffix_list.dat");

//| #else
//| static const unsigned char kDafsa[] = "";
//| static time_t _psl_file_time = 0;
//| static int _psl_nsuffixes = 0;
//| static int _psl_nexceptions = 0;
//| static int _psl_nwildcards = 0;
//| static const char _psl_sha1_checksum[] = "";
//| static const char _psl_filename[] = "";
//| #endif
//|
// [no-equivalent: fallback definitions for a build without builtin data and the metadata of the list (time, counts, sha1, file name): the list is included whole]
//| /* references to these PSLs will result in lookups to built-in data */
//| static const psl_ctx_t
//| 	builtin_psl;
//|
//| #ifdef PSL_DISTFILE
//| static const char _psl_dist_filename[] = PSL_DISTFILE;
//| #else
//| static const char _psl_dist_filename[] = "";
//| #endif
//|
//| static psl_vector_t *vector_alloc(int max, int (*cmp)(const psl_entry_t **, const psl_entry_t **))
//| {
//| 	psl_vector_t *v;
//|
//| 	if (!(v = calloc(1, sizeof(psl_vector_t))))
//| 		return NULL;
//|
//| 	if (!(v->entry = malloc(max * sizeof(psl_entry_t *)))) {
//| 		free(v);
//| 		return NULL;
//| 	}
//|
//| 	v->max = max;
//| 	v->cmp = cmp;
//| 	return v;
//| }
//|
//| static void vector_free(psl_vector_t **v)
//| {
//| 	if (v && *v) {
//| 		if ((*v)->entry) {
//| 			int it;
//|
//| 			for (it = 0; it < (*v)->cur; it++)
//| 				free((*v)->entry[it]);
//|
//| 			free((*v)->entry);
//| 		}
//| 		free(*v);
//| 	}
//| }
//|
//| static psl_entry_t *vector_get(const psl_vector_t *v, int pos)
//| {
//| 	if (pos < 0 || !v || pos >= v->cur) return NULL;
//|
//| 	return v->entry[pos];
//| }
//|
//| /* the entries must be sorted by */
//| static int vector_find(const psl_vector_t *v, const psl_entry_t *elem)
//| {
//| 	if (v) {
//| 		int l, r, m;
//| 		int res;
//|
//| 		/* binary search for element (exact match) */
//| 		for (l = 0, r = v->cur - 1; l <= r;) {
//| 			m = (l + r) / 2;
//| 			if ((res = v->cmp(&elem, (const psl_entry_t **)&(v->entry[m]))) > 0) l = m + 1;
//| 			else if (res < 0) r = m - 1;
//| 			else return m;
//| 		}
//| 	}
//|
//| 	return -1; /* not found */
//| }
//|
//| static int vector_add(psl_vector_t *v, const psl_entry_t *elem)
//| {
//| 	if (v) {
//| 		void *elemp;
//|
//| 		if (!(elemp = malloc(sizeof(psl_entry_t))))
//| 			return -1;
//|
//| 		memcpy(elemp, elem, sizeof(psl_entry_t));
//|
//| 		if (v->max == v->cur) {
//| 			void *m = realloc(v->entry, (v->max *= 2) * sizeof(psl_entry_t *));
//|
//| 			if (m)
//| 				v->entry = m;
//| 			else {
//| 				free(elemp);
//| 				return -1;
//| 			}
//| 		}
//|
//| 		v->entry[v->cur++] = elemp;
//| 		return v->cur - 1;
//| 	}
//|
//| 	return -1;
//| }
//|
//| static void vector_sort(psl_vector_t *v)
//| {
//| 	if (v && v->cmp)
//| 		qsort(v->entry, v->cur, sizeof(psl_vector_t **), (int(*)(const void *, const void *))v->cmp);
//| }
//|
//| /* by this kind of sorting, we can easily see if a domain matches or not */
//| static int suffix_compare(const psl_entry_t *s1, const psl_entry_t *s2)
//| {
//| 	int n;
//|
//| 	if ((n = s2->nlabels - s1->nlabels))
//| 		return n; /* most labels first */
//|
//| 	if ((n = s1->length - s2->length))
//| 		return n;  /* shorter rules first */
//|
//| 	return strcmp(s1->label ? s1->label : s1->label_buf, s2->label ? s2->label : s2->label_buf);
//| }
//|
//| /* needed to sort array of pointers, given to qsort() */
//| static int suffix_compare_array(const psl_entry_t **s1, const psl_entry_t **s2)
//| {
//| 	return suffix_compare(*s1, *s2);
//| }
//|
//| static int suffix_init(psl_entry_t *suffix, const char *rule, size_t length)
//| {
//| 	const char *src;
//| 	char *dst;
//|
//| 	suffix->label = suffix->label_buf;
//|
//| 	if (length >= sizeof(suffix->label_buf) - 1) {
//| 		suffix->nlabels = 0;
//| 		/* fprintf(stderr, "Suffix rule too long (%zd, ignored): %s\n", length, rule); */
//| 		return -1;
//| 	}
//|
//| 	suffix->length = (unsigned char)length;
//|
//| 	suffix->nlabels = 1;
//|
//| 	for (dst = suffix->label_buf, src = rule; *src;) {
//| 		if (*src == '.')
//| 			suffix->nlabels++;
//| 		*dst++ = *src++;
//| 	}
//| 	*dst = 0;
//|
//| 	return 0;
//| }
//|
//| static char *psl_strdup(const char *s)
//| {
//| 	char *p = malloc(strlen(s) + 1);
//| 	if (!p)
//| 		return NULL;
//| 	return strcpy(p, s);
//| }
//|
//| #if !defined(WITH_LIBIDN) && !defined(WITH_LIBIDN2) && !defined(WITH_LIBICU)
//| /*
//|  * When configured without runtime IDNA support (./configure --disable-runtime), we need a pure ASCII
//|  * representation of non-ASCII characters in labels as found in UTF-8 domain names.
//|  * This is because the current DAFSA format used may only hold character values [21..127].
//|  *
//|   Code copied from http://www.nicemice.net/idn/punycode-spec.gz on
//|   2011-01-04 with SHA-1 a966a8017f6be579d74a50a226accc7607c40133
//|   labeled punycode-spec 1.0.3 (2006-Mar-24-Thu).  It is modified for
//|   libpsl by Tim Rühsen.  License on the original code:
//|
//|   punycode-spec 1.0.3 (2006-Mar-23-Thu)
//|   http://www.nicemice.net/idn/
//|   Adam M. Costello
//|   http://www.nicemice.net/amc/
//|
//|   B. Disclaimer and license
//|
//|     Regarding this entire document or any portion of it (including
//|     the pseudocode and C code), the author makes no guarantees and
//|     is not responsible for any damage resulting from its use.  The
//|     author grants irrevocable permission to anyone to use, modify,
//|     and distribute it in any way that does not diminish the rights
//|     of anyone else to use, modify, and distribute it, provided that
//|     redistributed derivative works do not contain misleading author or
//|     version information.  Derivative works need not be licensed under
//|     similar terms.
//|
//|   C. Punycode sample implementation
//|
//|   punycode-sample.c 2.0.0 (2004-Mar-21-Sun)
//|   http://www.nicemice.net/idn/
//|   Adam M. Costello
//|   http://www.nicemice.net/amc/
//|
//|   This is ANSI C code (C89) implementing Punycode 1.0.x.
//|  */
//| enum punycode_status {
//| 	punycode_success = 0,
//| 	punycode_bad_input = 1, /* Input is invalid.                       */
//| 	punycode_big_output = 2, /* Output would exceed the space provided. */
//| 	punycode_overflow = 3 /* Wider integers needed to process input. */
//| };
//|
//| #ifdef PUNYCODE_UINT
//| 	typedef PUNYCODE_UINT punycode_uint;
//| #elif UINT_MAX >= (1 << 26) - 1
//| 	typedef unsigned int punycode_uint;
//| #else
//| 	typedef unsigned long punycode_uint;
//| #endif
//|
// [no-equivalent: vector routines, suffix_compare, suffix_init, psl_strdup, the punycode licence text, punycode_status and punycode_uint: the HashMap replaces the sorted vector; the punycode is the code below]
//| /*** Bootstring parameters for Punycode ***/
    /// RFC 3492 punycode of one label (as Python's idna codec, which psl-make-dafsa uses, writes it after "xn--").
    fn punycode_label(label: &str) -> String {
//| enum {
//| 	base = 36, tmin = 1, tmax = 26, skew = 38, damp = 700,
//| 	initial_bias = 72, initial_n = 0x80, delimiter = 0x2D
//| };
        const BASE: u32 = 36;
        const TMIN: u32 = 1;
        const TMAX: u32 = 26;
        const SKEW: u32 = 38;
        const DAMP: u32 = 700;
//|
//| static char encode_digit(punycode_uint d)
//| {
//| 	return d + 22 + 75 * (d < 26);
//| 	/*  0..25 map to ASCII a..z or A..Z */
//| 	/* 26..35 map to ASCII 0..9         */
//| }
        fn digit(d: u32) -> char {
            (if d < 26 { b'a' + d as u8 } else { b'0' + (d - 26) as u8 }) as char
        }
//| #define flagged(bcp) ((punycode_uint)(bcp) - 65 < 26)
//| static const punycode_uint maxint = -1;
// [no-equivalent: flagged() (psl.c:391) is the RFC 3492 case-flag macro, unused by the encoder, and maxint (psl.c:392) only feeds the overflow guards, which the Rust has no counterpart for]
//|
//| static punycode_uint adapt(punycode_uint delta, punycode_uint numpoints, int firsttime)
//| {
//| 	punycode_uint k;
//|
//| 	delta = firsttime ? delta / damp : delta >> 1;
//| 	/* delta >> 1 is a faster way of doing delta / 2 */
//| 	delta += delta / numpoints;
//|
//| 	for (k = 0; delta > ((base - tmin) * tmax) / 2; k += base) {
//| 		delta /= base - tmin;
//| 	}
//|
//| 	return k + (base - tmin + 1) * delta / (delta + skew);
//| }
        fn adapt(mut delta: u32, npoints: u32, first: bool) -> u32 {
            delta = if first { delta / DAMP } else { delta / 2 };
            delta += delta / npoints;
            let mut k = 0;
            while delta > ((BASE - TMIN) * TMAX) / 2 {
                delta /= BASE - TMIN;
                k += BASE;
            }
            k + (((BASE - TMIN + 1) * delta) / (delta + SKEW))
        }
//|
//| static enum punycode_status punycode_encode(
//| 	size_t input_length_orig,
//| 	const punycode_uint input[],
//| 	size_t *output_length,
//| 	char output[])
//| {
//| 	punycode_uint input_length, n, delta, h, b, bias, j, m, q, k, t;
//| 	size_t out, max_out;
//|
//| 	/* The Punycode spec assumes that the input length is the same type */
//| 	/* of integer as a code point, so we need to convert the size_t to  */
//| 	/* a punycode_uint, which could overflow.                           */
//|
//| 	if (input_length_orig > maxint)
//| 		return punycode_overflow;
//|
//| 	input_length = (punycode_uint) input_length_orig;
// [no-equivalent: overflow check of the input length (psl.c:421-422) and the output-length bookkeeping: Rust strings grow]
        let cps: Vec<u32> = label.chars().map(|c| c as u32).collect();
//|
//| 	/* Initialize the state: */
//|
//| 	n = initial_n;
//| 	delta = 0;
//| 	out = 0;
//| 	max_out = *output_length;
//| 	bias = initial_bias;
//|
// [no-equivalent: out and max_out of the C output buffer (psl.c:431-432)]
//| 	/* Handle the basic code points: */
//| 	for (j = 0; j < input_length; ++j) {
//| 		if (input[j] < 0x80) {
//| 			if (max_out - out < 2)
//| 				return punycode_big_output;
//| 			output[out++] = (char) input[j];
//| 		}
//| 		/* else if (input[j] < n) return punycode_bad_input; */
//| 		/* (not needed for Punycode with unsigned code points) */
//| 	}
        let mut out: String = label.chars().filter(|c| c.is_ascii()).collect();
//|
//| 	h = b = (punycode_uint) out;
        let b = out.len() as u32;
        let mut h = b;
//| 	/* cannot overflow because out <= input_length <= maxint */
//|
//| 	/* h is the number of code points that have been handled, b is the  */
//| 	/* number of basic code points, and out is the number of ASCII code */
//| 	/* points that have been output.                                    */
//|
//| 	if (b > 0)
//| 		output[out++] = delimiter;
        if b > 0 {
            out.push('-');
        }
// [gap: Rust-only] psl.c:429-433 (n = initial_n, delta = 0, bias = initial_bias): the Rust initialises them after the basic code points
        let (mut n, mut delta, mut bias) = (128u32, 0u32, 72u32);
//|
//| 	/* Main encoding loop: */
//|
//| 	while (h < input_length) {
        while (h as usize) < cps.len() {
//| 		/* All non-basic code points < n have been     */
//| 		/* handled already.  Find the next larger one: */
//|
//| 		for (m = maxint, j = 0; j < input_length; ++j) {
//| 			/* if (basic(input[j])) continue; */
//| 			/* (not needed for Punycode) */
//| 			if (input[j] >= n && input[j] < m)
//| 				m = input[j];
//| 		}
//|
            let m = cps.iter().copied().filter(|&c| c >= n).min().unwrap_or(n);
//| 		/* Increase delta enough to advance the decoder's    */
//| 		/* <n,i> state to <m,0>, but guard against overflow: */
//|
//| 		if (m - n > (maxint - delta) / (h + 1))
//| 			return punycode_overflow;
// [no-equivalent: psl.c:472-473 returns punycode_overflow; the Rust panics in debug / wraps in release at the add below; cannot trigger for list labels]
//| 		delta += (m - n) * (h + 1);
            delta += (m - n) * (h + 1);
//| 		n = m;
            n = m;
//|
//| 		for (j = 0; j < input_length; ++j) {
            for &c in &cps {
//| 			/* Punycode does not need to check whether input[j] is basic: */
//| 			if (input[j] < n /* || basic(input[j]) */) {
//| 				if (++delta == 0)
//| 					return punycode_overflow;
// [no-equivalent: psl.c:480-481 returns punycode_overflow; the Rust panics in debug / wraps in release at the increment below; cannot trigger for list labels]
//| 			}
                if c < n {
                    delta += 1;
                }
//|
//| 			if (input[j] == n) {
                if c == n {
//| 				/* Represent delta as a generalized variable-length integer: */
//|
//| 				for (q = delta, k = base;; k += base) {
                    let mut q = delta;
                    let mut k = BASE;
                    loop {
//| 					if (out >= max_out)
//| 						return punycode_big_output;
//| 					t = k <= bias /* + tmin */ ? tmin : /* +tmin not needed */
//| 						k >= bias + tmax ? tmax : k - bias;
                        let t = if k <= bias { TMIN } else if k >= bias + TMAX { TMAX } else { k - bias };
//| 					if (q < t)
//| 						break;
                        if q < t {
                            break;
                        }
//| 					output[out++] = encode_digit(t + (q - t) % (base - t));
                        out.push(digit(t + (q - t) % (BASE - t)));
//| 					q = (q - t) / (base - t);
                        q = (q - t) / (BASE - t);
                        k += BASE;
//| 				}
                    }
//|
//| 				output[out++] = encode_digit(q);
                    out.push(digit(q));
//| 				bias = adapt(delta, h + 1, h == b);
                    bias = adapt(delta, h + 1, h == b);
//| 				delta = 0;
                    delta = 0;
//| 				++h;
                    h += 1;
//| 			}
                }
//| 		}
            }
//|
//| 		++delta, ++n;
            delta += 1;
            n += 1;
//| 	}
        }
//|
//| 	*output_length = out;
//| 	return punycode_success;
        out
//| }
    }

//|
//| static ssize_t utf8_to_utf32(const char *in, size_t inlen, punycode_uint *out, size_t outlen)
//| {
//| 	size_t n = 0;
//| 	const unsigned char *s = (void *)in;
//| 	const unsigned char *e = (void *)(in + inlen);
//|
//| 	if (!outlen)
//| 		return -1;
//|
//| 	outlen--;
//|
//| 	while (n < outlen) {
//| 		size_t inleft = e - s;
//|
//| 		if (inleft >= 1 && (*s & 0x80) == 0) { /* 0xxxxxxx ASCII char */
//| 			out[n++] = *s;
//| 			s++;
//| 		} else if (inleft >= 2 && (*s & 0xE0) == 0xC0) /* 110xxxxx 10xxxxxx */ {
//| 			if ((s[1] & 0xC0) != 0x80)
//| 				return -1;
//| 			out[n++] = ((*s & 0x1F) << 6) | (s[1] & 0x3F);
//| 			s += 2;
//| 		} else if (inleft >= 3 && (*s & 0xF0) == 0xE0) /* 1110xxxx 10xxxxxx 10xxxxxx */ {
//| 			if ((s[1] & 0xC0) != 0x80 || (s[2] & 0xC0) != 0x80)
//| 				return -1;
//| 			out[n++] = ((*s & 0x0F) << 12) | ((s[1] & 0x3F) << 6) | (s[2] & 0x3F);
//| 			s += 3;
//| 		} else if (inleft >= 4 && (*s & 0xF8) == 0xF0) /* 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx */ {
//| 			if ((s[1] & 0xC0) != 0x80 || (s[2] & 0xC0) != 0x80 || (s[3] & 0xC0) != 0x80)
//| 				return -1;
//| 			out[n++] = ((*s & 0x07) << 18) | ((s[1] & 0x3F) << 12) | ((s[1] & 0x3F) << 6) | (s[2] & 0x3F);
//| 			s += 4;
//| 		} else if (!inleft) {
//| 			break;
//| 		} else
//| 			return -1;
//| 	}
//|
//| 	return n;
//| }
//|
//| static int mem_is_ascii(const char *s, size_t n)
//| {
//| 	for (; n; n--) /* 'while(n--)' generates unsigned integer overflow on n = 0 */
//| 		if (*((unsigned char *)s++) >= 128)
//| 			return 0;
//|
//| 	return 1;
//| }
//|
//| static int domain_to_punycode(const char *domain, char *out, size_t outsize)
//| {
//| 	size_t outlen = 0, labellen;
//| 	punycode_uint input[256];
//| 	const char *label, *e;
//|
//| 	for (e = label = domain; e;) {
//| 		e = strchr(label, '.');
//| 		labellen = e ? (size_t) (e - label) : strlen(label);
//|
//| 		if (mem_is_ascii(label, labellen)) {
//| 			if (outlen + labellen + (e != NULL) >= outsize)
//| 				return 1;
//|
//| 			memcpy(out + outlen, label, labellen);
//| 			outlen += labellen;
//| 		} else {
//| 			ssize_t inputlen = 0;
//|
//| 			if (outlen + labellen + (e != NULL) + 4 >= outsize)
//| 				return 1;
//|
//| 			if ((inputlen = utf8_to_utf32(label, labellen, input, countof(input))) < 0)
//| 				return 1;
//|
//| 			memcpy(out + outlen, "xn--", 4);
//| 			outlen += 4;
//|
//| 			labellen = outsize - outlen - (e != NULL) - 1; // -1 to leave space for the trailing \0
//| 			if (punycode_encode(inputlen, input, &labellen, out + outlen))
//| 				return 1;
//| 			outlen += labellen;
//| 		}
//|
//| 		if (e) {
//| 			label = e + 1;
//| 			out[outlen++] = '.';
//| 		}
//| 		out[outlen] = 0;
//| 	}
//|
//| 	return 0;
//| }
    // [gap: Rust-only] not a port of domain_to_punycode (psl.c:562, used only for loaded files at psl.c:796, no lowercasing): this follows
    // psl-make-dafsa's encode('idna') (psl-make-dafsa:591) and lowercases each non-ASCII label
    /// The ASCII (ACE) form of a rule: non-ASCII labels become `xn--` punycode.
    pub fn to_ace(rule: &str) -> String {
        rule.split('.')
            .map(|l| if l.is_ascii() { l.to_string() } else { format!("xn--{}", punycode_label(&l.to_lowercase())) })
            .collect::<Vec<_>>()
            .join(".")
    }

//| #endif
//|
//| static int isspace_ascii(const char c)
//| {
//| 	return c == ' ' || c == '\t' || c == '\r' || c == '\n';
//| }
//|
//| static int str_is_ascii(const char *s)
//| {
//| 	while (*s && *((unsigned char *)s) < 128) s++;
//|
//| 	return !*s;
//| }
//|
//| #if defined(WITH_LIBIDN)
//| /*
//|  * Work around a libidn <= 1.30 vulnerability.
//|  *
//|  * The function checks for a valid UTF-8 character sequence before
//|  * passing it to idna_to_ascii_8z().
//|  *
//|  * [1] https://lists.gnu.org/archive/html/help-libidn/2015-05/msg00002.html
//|  * [2] https://lists.gnu.org/archive/html/bug-wget/2015-06/msg00002.html
//|  * [3] https://curl.haxx.se/mail/lib-2015-06/0143.html
//|  */
//| static int utf8_is_valid(const char *utf8)
//| {
//| 	const unsigned char *s = (const unsigned char *) utf8;
//|
//| 	while (*s) {
//| 		if ((*s & 0x80) == 0) /* 0xxxxxxx ASCII char */
//| 			s++;
//| 		else if ((*s & 0xE0) == 0xC0) /* 110xxxxx 10xxxxxx */ {
//| 			if ((s[1] & 0xC0) != 0x80)
//| 				return 0;
//| 			s += 2;
//| 		} else if ((*s & 0xF0) == 0xE0) /* 1110xxxx 10xxxxxx 10xxxxxx */ {
//| 			if ((s[1] & 0xC0) != 0x80 || (s[2] & 0xC0) != 0x80)
//| 				return 0;
//| 			s += 3;
//| 		} else if ((*s & 0xF8) == 0xF0) /* 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx */ {
//| 			if ((s[1] & 0xC0) != 0x80 || (s[2] & 0xC0) != 0x80 || (s[3] & 0xC0) != 0x80)
//| 				return 0;
//| 			s += 4;
//| 		} else
//| 			return 0;
//| 	}
//|
//| 	return 1;
//| }
//| #endif
//|
//| typedef void *psl_idna_t;
//|
//| static psl_idna_t *psl_idna_open(void)
//| {
//| #if defined(WITH_LIBICU)
//| 	UErrorCode status = 0;
//| 	return (void *)uidna_openUTS46(UIDNA_USE_STD3_RULES | UIDNA_NONTRANSITIONAL_TO_ASCII, &status);
//| #endif
//| 	return NULL;
//| }
//|
//| static void psl_idna_close(psl_idna_t *idna)
//| {
//| 	(void) idna;
//|
//| #if defined(WITH_LIBICU)
//| 	if (idna)
//| 		uidna_close((UIDNA *)idna);
//| #endif
//| }
//|
//| static int psl_idna_toASCII(psl_idna_t *idna, const char *utf8, char **ascii)
//| {
//| 	int ret = -1;
//|
//| #if defined(WITH_LIBICU)
//| 	(void) idna;
//|
//| 	/* IDNA2008 UTS#46 punycode conversion */
//| 	if (idna) {
//| 		char lookupname_buf[128] = "", *lookupname = lookupname_buf;
//| 		UErrorCode status = 0;
//| 		UIDNAInfo info = UIDNA_INFO_INITIALIZER;
//| 		UChar utf16_dst[128], utf16_src_buf[128];
//| 		UChar *utf16_src = utf16_src_buf;
//| 		int32_t utf16_src_length, bytes_written;
//| 		int32_t utf16_dst_length;
//|
//| 		u_strFromUTF8(utf16_src, countof(utf16_src_buf), &utf16_src_length, utf8, -1, &status);
//| 		if (!U_SUCCESS(status)) goto cleanup; /* UTF-8 to UTF-16 conversion failed */
//|
//| 		if (utf16_src_length >= (int) countof(utf16_src_buf)) {
//| 			utf16_src = malloc((utf16_src_length + 1) * sizeof(UChar));
//| 			if (!utf16_src) goto cleanup;
//|
//| 			u_strFromUTF8(utf16_src, utf16_src_length, NULL, utf8, -1, &status);
//| 			if (!U_SUCCESS(status)) goto cleanup; /* UTF-8 to UTF-16 conversion failed */
//|
//| 			utf16_src[utf16_src_length] = 0; /* u_strFromUTF8() doesn't 0-terminate if dest is filled up */
//| 		}
//|
//| 		utf16_dst_length = uidna_nameToASCII((UIDNA *)idna, utf16_src, utf16_src_length, utf16_dst, countof(utf16_dst), &info, &status);
//| 		if (!U_SUCCESS(status)) goto cleanup; /* to ASCII conversion failed */
//|
//| 		u_strToUTF8(lookupname, sizeof(lookupname_buf), &bytes_written, utf16_dst, utf16_dst_length, &status);
//| 		if (!U_SUCCESS(status)) goto cleanup; /* UTF-16 to UTF-8 conversion failed */
//|
//| 		if (bytes_written >= (int) sizeof(lookupname_buf)) {
//| 			lookupname = malloc(bytes_written + 1);
//| 			if (!lookupname) goto cleanup;
//|
//| 			u_strToUTF8(lookupname, bytes_written, NULL, utf16_dst, utf16_dst_length, &status);
//| 			if (!U_SUCCESS(status)) goto cleanup; /* UTF-16 to UTF-8 conversion failed */
//|
//| 			lookupname[bytes_written] = 0; /* u_strToUTF8() doesn't 0-terminate if dest is filled up */
//| 		} else {
//| 			if (!(lookupname = psl_strdup(lookupname)))
//| 				goto cleanup;
//| 		}
//|
//| 		if (ascii) {
//| 			*ascii = lookupname;
//| 			lookupname = NULL;
//| 		}
//|
//| 		ret = 0;
//|
//| cleanup:
//| 		if (lookupname != lookupname_buf)
//| 			free(lookupname);
//| 		if (utf16_src != utf16_src_buf)
//| 			free(utf16_src);
//| 	}
//| #elif defined(WITH_LIBIDN2)
//| #if IDN2_VERSION_NUMBER >= 0x00140000
//| 	int rc;
//|
//| 	(void) idna;
//|
//| 	/* IDN2_TRANSITIONAL automatically converts to lowercase
//| 	 * IDN2_NFC_INPUT converts to NFC before toASCII conversion
//| 	 * Since IDN2_TRANSITIONAL implicitly does NFC conversion, we don't need
//| 	 * the additional IDN2_NFC_INPUT. But just for the unlikely case that the linked
//| 	 * library is not matching the headers when building and it doesn't support TR46,
//| 	 * we provide IDN2_NFC_INPUT. */
//|
//| 	if ((rc = idn2_lookup_u8((uint8_t *)utf8, (uint8_t **)ascii, IDN2_NFC_INPUT | IDN2_NONTRANSITIONAL)) == IDN2_OK)
//| 		ret = 0;
//| 	/* else
//| 		fprintf(stderr, "toASCII(%s) failed (%d): %s\n", lower, rc, idn2_strerror(rc)); */
//| #else
//| 	int rc;
//| 	uint8_t *lower;
//| 	size_t len = u8_strlen((uint8_t *)utf8) + 1;
//|
//| 	/* we need a conversion to lowercase */
//| 	if (!(lower = u8_tolower((uint8_t *)utf8, len, 0, UNINORM_NFKC, NULL, &len))) {
//| 		/* fprintf(stderr, "u8_tolower(%s) failed (%d)\n", utf8, errno); */
//| 		return -1;
//| 	}
//|
//| 	if ((rc = idn2_lookup_u8(lower, (uint8_t **)ascii, 0)) == IDN2_OK) {
//| 		ret = 0;
//| 	} /* else
//| 		fprintf(stderr, "toASCII(%s) failed (%d): %s\n", lower, rc, idn2_strerror(rc)); */
//|
//| 	free(lower);
//| #endif
//| #elif defined(WITH_LIBIDN)
//| 	int rc;
//|
//| 	(void) idna;
//|
//| 	if (!utf8_is_valid(utf8)) {
//| 		/* fprintf(stderr, "Invalid UTF-8 sequence not converted: '%s'\n", utf8); */
//| 		return -1;
//| 	}
//|
//| 	/* idna_to_ascii_8z() automatically converts UTF-8 to lowercase */
//|
//| 	if ((rc = idna_to_ascii_8z(utf8, ascii, IDNA_USE_STD3_ASCII_RULES)) == IDNA_SUCCESS) {
//| 		ret = 0;
//| 	} /* else
//| 		fprintf(stderr, "toASCII failed (%d): %s\n", rc, idna_strerror(rc)); */
//| #else
//| 	char lookupname[128];
//|
//| 	(void) idna;
//|
//| 	if (domain_to_punycode(utf8, lookupname, sizeof(lookupname)) == 0) {
//| 		if (ascii)
//| 			if ((*ascii = psl_strdup(lookupname)))
//| 				ret = 0;
//| 	}
//| #endif
//|
//| 	return ret;
//| }
//|
//| static void add_punycode_if_needed(psl_idna_t *idna, psl_vector_t *v, psl_entry_t *e)
//| {
//| 	char *lookupname;
//|
//| 	if (str_is_ascii(e->label_buf))
//| 		return;
//|
//| 	if (psl_idna_toASCII(idna, e->label_buf, &lookupname) == 0) {
//| 		if (strcmp(e->label_buf, lookupname)) {
//| 			psl_entry_t suffix, *suffixp;
//|
//| 			/* fprintf(stderr, "toASCII '%s' -> '%s'\n", e->label_buf, lookupname); */
//| 			if (suffix_init(&suffix, lookupname, strlen(lookupname)) == 0) {
//| 				suffix.flags = e->flags;
//| 				if ((suffixp = vector_get(v, vector_add(v, &suffix))))
//| 					suffixp->label = suffixp->label_buf; /* set label to changed address */
//| 			}
//| 		} /* else ignore */
//|
//| 		free(lookupname);
//| 	}
//| }
// [no-equivalent: utf8_to_utf32 (Rust works on chars), mem_is_ascii, isspace_ascii, str_is_ascii, utf8_is_valid, psl_idna_* wrappers over libidn/libicu, add_punycode_if_needed: the table keys are built from the whole list, see table()]
//|
//| /* prototypes */
//| int LookupStringInFixedSet(const unsigned char* graph, size_t length, const char* key, size_t key_length);
//| int GetUtfMode(const unsigned char *graph, size_t length);
//|
//| static int is_public_suffix(const psl_ctx_t *psl, const char *domain, int type)
//| {
    /// libpsl is_public_suffix(psl_builtin(), domain, PSL_TYPE_ANY).
    fn is_public_suffix(mut domain: &[u8]) -> bool {
//| 	psl_entry_t suffix;
//| 	const char *p;
//| 	char *punycode = NULL;
//| 	int need_conversion = 0;
// [no-equivalent: locals suffix, p, punycode, need_conversion: Rust looks at the slice directly]
//|
//| 	/* this function should be called without leading dots, just make sure */
//| 	if (*domain == '.')
//| 		domain++;
        if domain.first() == Some(&b'.') {
            domain = &domain[1..];
        }
//|
//| 	suffix.nlabels = 1;
//|
//| 	for (p = domain; *p; p++) {
//| 		if (*p == '.') {
//| 			if (suffix.nlabels == 255) /* weird input, avoid 8bit overflow */
//| 				return 0;
//| 			suffix.nlabels++;
//| 		}
//| 		else if (*((unsigned char *)p) >= 128)
//| 			need_conversion = 1; /* in case domain is non-ascii we need a toASCII conversion */
//| 	}
        let dots = domain.iter().filter(|&&c| c == b'.').count();
//|
//| 	if (suffix.nlabels == 1) {
//| 		/* TLD, this is the prevailing '*' match. If type excludes the '*' rule, continue.
//| 		 */
//| 		if (!(type & PSL_TYPE_NO_STAR_RULE))
//| 			return 1;
//| 	}
        if dots == 0 {
            return true; // TLD: the prevailing '*' rule
        }
// [gap: Rust-only] psl.c:848-849: the nlabels == 255 check sits inside the C counting loop; here it follows the count
        if dots >= 255 {
            return false;
        }
//|
//| 	type &= ~PSL_TYPE_NO_STAR_RULE;
//|
//| 	if (psl->utf8 || psl == &builtin_psl)
//| 		need_conversion = 0;
// [no-equivalent: type handling (PSL_TYPE_ICANN, _PRIVATE, _NO_STAR_RULE) and need_conversion: only PSL_TYPE_ANY is ported]
//|
//| 	if (need_conversion) {
//| 		psl_idna_t *idna = psl_idna_open();
//|
//| 		if (psl_idna_toASCII(idna, domain, &punycode) == 0) {
//| 			suffix.label = punycode;
//| 			suffix.length = strlen(punycode);
//| 		} else {
//| 			/* fallback */
//|
//| 			suffix.label = domain;
//| 			suffix.length = p - suffix.label;
//| 		}
//|
//| 		psl_idna_close(idna);
//| 	} else {
//| 		suffix.label = domain;
//| 		suffix.length = p - suffix.label;
//| 	}
//|
// [no-equivalent: conversion of a non-ASCII domain with libidn/libicu (psl->utf8 or builtin: need_conversion is 0); the table holds the UTF-8 and the ACE spelling of every rule]
//| 	if (psl == &builtin_psl || psl->dafsa) {
//| 		size_t dafsa_size = psl == &builtin_psl ? sizeof(kDafsa) : psl->dafsa_size;
//| 		const unsigned char *dafsa = psl == &builtin_psl ? kDafsa : psl->dafsa;
        let table = table();
//| 		int rc = LookupStringInFixedSet(dafsa, dafsa_size, suffix.label, suffix.length);
//| 		if (rc != -1) {
        if let Some(&rc) = table.get(domain) {
//| 			/* check for correct rule type */
//| 			if (type == PSL_TYPE_ICANN && !(rc & PRIV_PSL_FLAG_ICANN))
//| 				goto suffix_no;
//| 			else if (type == PSL_TYPE_PRIVATE && !(rc & PRIV_PSL_FLAG_PRIVATE))
//| 				goto suffix_no;
//|
// [no-equivalent: rule type check (ICANN, PRIVATE)]
//| 			if (rc & PRIV_PSL_FLAG_EXCEPTION)
//| 				goto suffix_no;
//|
//| 			/* wildcard *.foo.bar implicitly make foo.bar a public suffix */
//| 			/* definitely a match, no matter if the found rule is a wildcard or not */
//| 			goto suffix_yes;
            return rc & EXCEPTION == 0;
//| 		}
        }
//| 		if ((suffix.label = strchr(suffix.label, '.'))) {
        if let Some(i) = domain.iter().position(|&c| c == b'.') {
            let rest = &domain[i + 1..];
//| 			suffix.label++;
//| 			suffix.length = strlen(suffix.label);
//| 			suffix.nlabels--;
//|
//| 			rc = LookupStringInFixedSet(dafsa, dafsa_size, suffix.label, suffix.length);
            // libpsl's compiled fixed-set (DAFSA) lookup answers the keys "" (a host ending in '.') and "m" (a host ending in ".m")
            // with a wildcard value although the list has no such rule; both found against the oracle (UNS-24 tests), mirrored here
            // [gap: Rust-only] shortcut for the two keys above, no C line
            if rest.is_empty() || rest == b"m" {
                return true;
            }
//| 			if (rc != -1) {
            if let Some(&rc) = table.get(rest) {
//| 				/* check for correct rule type */
//| 				if (type == PSL_TYPE_ICANN && !(rc & PRIV_PSL_FLAG_ICANN))
//| 					goto suffix_no;
//| 				else if (type == PSL_TYPE_PRIVATE && !(rc & PRIV_PSL_FLAG_PRIVATE))
//| 					goto suffix_no;
//|
// [no-equivalent: rule type check (ICANN, PRIVATE)]
//| 				if (rc & PRIV_PSL_FLAG_WILDCARD)
//| 					goto suffix_yes;
                return rc & WILDCARD != 0;
//| 			}
            }
//| 		}
        }
//| 	} else {
//| 		psl_entry_t *rule = vector_get(psl->suffixes, 0);
//|
//| 		if (!rule || rule->nlabels < suffix.nlabels - 1)
//| 			goto suffix_no;
//|
//| 		rule = vector_get(psl->suffixes, vector_find(psl->suffixes, &suffix));
//|
//| 		if (rule) {
//| 			/* check for correct rule type */
//| 			if (type == PSL_TYPE_ICANN && !(rule->flags & PRIV_PSL_FLAG_ICANN))
//| 				goto suffix_no;
//| 			else if (type == PSL_TYPE_PRIVATE && !(rule->flags & PRIV_PSL_FLAG_PRIVATE))
//| 				goto suffix_no;
//|
//| 			if (rule->flags & PRIV_PSL_FLAG_EXCEPTION)
//| 				goto suffix_no;
//|
//| 			/* wildcard *.foo.bar implicitly make foo.bar a public suffix */
//| 			/* definitely a match, no matter if the found rule is a wildcard or not */
//| 			goto suffix_yes;
//| 		}
//|
//| 		if ((suffix.label = strchr(suffix.label, '.'))) {
//| 			suffix.label++;
//| 			suffix.length = strlen(suffix.label);
//| 			suffix.nlabels--;
//|
//| 			rule = vector_get(psl->suffixes, vector_find(psl->suffixes, &suffix));
//|
//| 			if (rule) {
//| 				/* check for correct rule type */
//| 				if (type == PSL_TYPE_ICANN && !(rule->flags & PRIV_PSL_FLAG_ICANN))
//| 					goto suffix_no;
//| 				else if (type == PSL_TYPE_PRIVATE && !(rule->flags & PRIV_PSL_FLAG_PRIVATE))
//| 					goto suffix_no;
//|
//| 				if (rule->flags & PRIV_PSL_FLAG_WILDCARD)
//| 					goto suffix_yes;
//| 			}
//| 		}
//| 	}
//|
// [no-equivalent: lookup in a loaded rule vector (psl_load_file contexts): only the builtin list is ported]
//| suffix_no:
//| 	if (punycode)
//| 		free(punycode);
//| 	return 0;
        false
//|
//| suffix_yes:
//| 	if (punycode)
//| 		free(punycode);
//| 	return 1;
// [no-equivalent: free(punycode): no punycode copy is made; the yes answers return from the matching lookup above]
//| }
    }

//|
//| /**
//|  * psl_is_public_suffix:
//|  * @psl: PSL context
//|  * @domain: Domain string
//|  *
//|  * This function checks if @domain is a public suffix by the means of the
//|  * [Mozilla Public Suffix List](https://publicsuffix.org).
//|  *
//|  * For cookie domain checking see psl_is_cookie_domain_acceptable().
//|  *
//|  * International @domain names have to be either in UTF-8 (lowercase + NFKC) or in ASCII/ACE format (punycode).
//|  * Other encodings likely result in incorrect return values.
//|  * Use helper function psl_str_to_utf8lower() for normalization @domain.
//|  *
//|  * @psl is a context returned by either psl_load_file(), psl_load_fp() or
//|  * psl_builtin().
//|  *
//|  * Returns: 1 if domain is a public suffix, 0 if not.
//|  *
//|  * Since: 0.1
//|  */
//| int psl_is_public_suffix(const psl_ctx_t *psl, const char *domain)
//| {
//| 	if (!psl || !domain)
//| 		return 1;
//|
//| 	return is_public_suffix(psl, domain, PSL_TYPE_ANY);
//| }
//|
//| /**
//|  * psl_is_public_suffix2:
//|  * @psl: PSL context
//|  * @domain: Domain string
//|  * @type: Domain type
//|  *
//|  * This function checks if @domain is a public suffix by the means of the
//|  * [Mozilla Public Suffix List](https://publicsuffix.org).
//|  *
//|  * @type specifies the PSL section where to perform the lookup. Valid values are
//|  * %PSL_TYPE_PRIVATE, %PSL_TYPE_ICANN, %PSL_TYPE_NO_STAR_RULE, and %PSL_TYPE_ANY.
//|  *
//|  * %PSL_TYPE_NO_STAR_RULE switches of the 'prevailing star rule' (see
//|  * [List](https://publicsuffix.org/list) under 'Algorithm' 2.).
//|  * Applying the flag means that TLDs not explicitly listed in the PSL are *not* treated as public suffixes.
//|  *
//|  * International @domain names have to be either in UTF-8 (lowercase + NFKC) or in ASCII/ACE format (punycode).
//|  * Other encodings likely result in incorrect return values.
//|  * Use helper function psl_str_to_utf8lower() for normalization @domain.
//|  *
//|  * @psl is a context returned by either psl_load_file(), psl_load_fp() or
//|  * psl_builtin().
//|  *
//|  * Returns: 1 if domain is a public suffix, 0 if not.
//|  *
//|  * Since: 0.1
//|  */
//| int psl_is_public_suffix2(const psl_ctx_t *psl, const char *domain, int type)
//| {
//| 	if (!psl || !domain)
//| 		return 1;
//|
//| 	return is_public_suffix(psl, domain, type);
//| }
//|
//| /**
//|  * psl_unregistrable_domain:
//|  * @psl: PSL context
//|  * @domain: Domain string
//|  *
//|  * This function finds the longest public suffix part of @domain by the means
//|  * of the [Mozilla Public Suffix List](https://publicsuffix.org).
//|  *
//|  * International @domain names have to be either in UTF-8 (lowercase + NFKC) or in ASCII/ACE format (punycode).
//|  * Other encodings likely result in incorrect return values.
//|  * Use helper function psl_str_to_utf8lower() for normalization @domain.
//|  *
//|  * @psl is a context returned by either psl_load_file(), psl_load_fp() or
//|  * psl_builtin().
//|  *
//|  * Returns: Pointer to longest public suffix part of @domain or %NULL if @domain
//|  * does not contain a public suffix (or if @psl is %NULL).
//|  *
//|  * Since: 0.1
//|  */
//| const char *psl_unregistrable_domain(const psl_ctx_t *psl, const char *domain)
//| {
//| 	int nlabels = 0;
//| 	const char *p;
//|
//| 	if (!psl || !domain)
//| 		return NULL;
//|
//| 	/*
//| 	 * In the main loop we introduce a O(N^2) behavior to avoid code duplication.
//| 	 * To avoid nasty CPU hogging, we limit the lookup to max. 8 domain labels to the right.
//| 	 */
//| 	for (p = domain + strlen(domain) - 1; p >= domain; p--) {
//| 		if (*p == '.' && ++nlabels > 8) {
//| 			domain = p + 1;
//| 			break;
//| 		}
//| 	}
//|
//| 	/*
//| 	 *  We check from left to right to catch special PSL entries like 'forgot.his.name':
//| 	 *   'forgot.his.name' and 'name' are in the PSL while 'his.name' is not.
//| 	 */
//|
//| 	while (!is_public_suffix(psl, domain, 0)) {
//| 		if ((domain = strchr(domain, '.')))
//| 			domain++;
//| 		else
//| 			break; /* prevent endless loop if is_public_suffix() is broken. */
//| 	}
//|
//| 	return domain;
//| }
//|
//| /**
//|  * psl_registrable_domain:
//|  * @psl: PSL context
//|  * @domain: Domain string
//|  *
//|  * This function finds the shortest private suffix part of @domain by the means
//|  * of the [Mozilla Public Suffix List](https://publicsuffix.org).
//|  *
//|  * International @domain names have to be either in UTF-8 (lowercase + NFKC) or in ASCII/ACE format (punycode).
//|  * Other encodings likely result in incorrect return values.
//|  * Use helper function psl_str_to_utf8lower() for normalization @domain.
//|  *
//|  * @psl is a context returned by either psl_load_file(), psl_load_fp() or
//|  * psl_builtin().
//|  *
//|  * Returns: Pointer to shortest private suffix part of @domain or %NULL if @domain
//|  * does not contain a private suffix (or if @psl is %NULL).
//|  *
//|  * Since: 0.1
//|  */
//| const char *psl_registrable_domain(const psl_ctx_t *psl, const char *domain)
//| {
    /// libpsl psl_registrable_domain(psl_builtin(), domain): offset of the registrable domain inside `domain`.
    pub fn registrable_offset(domain: &[u8]) -> Option<usize> {
//| 	const char *p, *regdom = NULL;
//| 	int nlabels = 0;
// [gap: Rust-only] psl.c:1116-1117 (p, regdom, nlabels): declared where first used, below
//|
//| 	if (!psl || !domain || *domain == '.')
//| 		return NULL;
        if domain.is_empty() || domain[0] == b'.' {
            return None;
        }
//|
//| 	/*
//| 	 * In the main loop we introduce a O(N^2) behavior to avoid code duplication.
//| 	 * To avoid nasty CPU hogging, we limit the lookup to max. 8 domain labels to the right.
//| 	 */
        let mut start = 0usize;
        let mut nlabels = 0;
//| 	for (p = domain + strlen(domain) - 1; p >= domain; p--) {
        for (i, &c) in domain.iter().enumerate().rev() {
//| 		if (*p == '.' && ++nlabels > 8) {
            if c == b'.' {
                nlabels += 1;
                if nlabels > 8 {
//| 			domain = p + 1;
                    start = i + 1;
//| 			break;
                    break;
//| 		}
                }
//| 	}
            }
        }
        let mut regdom = None;
//|
//| 	/*
//| 	 *  We check from left to right to catch special PSL entries like 'forgot.his.name':
//| 	 *   'forgot.his.name' and 'name' are in the PSL while 'his.name' is not.
//| 	 */
//|
//| 	while (!is_public_suffix(psl, domain, 0)) {
        while !is_public_suffix(&domain[start..]) {
//| 		if ((p = strchr(domain, '.'))) {
            match domain[start..].iter().position(|&c| c == b'.') {
                Some(p) => {
//| 			regdom = domain;
                    regdom = Some(start);
//| 			domain = p + 1;
                    start += p + 1;
//| 		} else
                }
                None => break,
//| 			break; /* prevent endless loop if is_public_suffix() is broken. */
//| 	}
            }
        }
//|
//| 	return regdom;
        regdom
//| }
    }
}

// [gap: Rust-only] wrapper over psl_port: psl_registrable_domain takes a C string, so a host is cut at its first NUL before the lookup
/// Offset of the registrable domain inside `host` as libpsl sees it (a C string: cut at the first NUL), None when there is none.
pub(crate) fn psl_registrable_domain(host: &[u8]) -> Option<usize> {
    let cstr = host.split(|&c| c == 0).next().unwrap_or(&[]);
    psl_port::registrable_offset(cstr)
}

//|
//| /**
//|  * psl_load_file:
//|  * @fname: Name of PSL file
//|  *
//|  * This function loads the public suffixes file named @fname.
//|  * To free the allocated resources, call psl_free().
//|  *
//|  * The suffixes are expected to be UTF-8 encoded (lowercase + NFKC) if they are international.
//|  *
//|  * Returns: Pointer to a PSL context or %NULL on failure.
//|  *
//|  * Since: 0.1
//|  */
//| psl_ctx_t *psl_load_file(const char *fname)
//| {
//| 	FILE *fp;
//| 	psl_ctx_t *psl = NULL;
//|
//| 	if (!fname)
//| 		return NULL;
//|
//| 	if ((fp = fopen(fname, "rb"))) {
//| 		psl = psl_load_fp(fp);
//| 		fclose(fp);
//| 	}
//|
//| 	return psl;
//| }
//|
//| /**
//|  * psl_load_fp:
//|  * @fp: %FILE pointer
//|  *
//|  * This function loads the public suffixes from a %FILE pointer.
//|  * To free the allocated resources, call psl_free().
//|  *
//|  * The suffixes are expected to be UTF-8 encoded (lowercase + NFKC) if they are international.
//|  *
//|  * Returns: Pointer to a PSL context or %NULL on failure.
//|  *
//|  * Since: 0.1
//|  */
//| psl_ctx_t *psl_load_fp(FILE *fp)
//| {
//| 	psl_ctx_t *psl;
//| 	psl_entry_t suffix, *suffixp;
//| 	char buf[256], *linep, *p;
//| 	int type = 0, is_dafsa;
//| 	psl_idna_t *idna;
//|
//| 	if (!fp)
//| 		return NULL;
//|
//| 	if (!(psl = calloc(1, sizeof(psl_ctx_t))))
//| 		return NULL;
//|
//| 	/* read first line to allow ASCII / DAFSA detection */
//| 	if (!(linep = fgets(buf, sizeof(buf) - 1, fp)))
//| 		goto fail;
//|
//| 	is_dafsa = strlen(buf) == 16 && !strncmp(buf, ".DAFSA@PSL_", 11);
//|
//| 	if (is_dafsa) {
//| 		void *m;
//| 		size_t size = 65536, n, len = 0;
//| 		int version = atoi(buf + 11);
//|
//| 		if (version != 0)
//| 			goto fail;
//|
//| 		if (!(psl->dafsa = malloc(size)))
//| 			goto fail;
//|
//| 		memcpy(psl->dafsa, buf, len);
//|
//| 		while ((n = fread(psl->dafsa + len, 1, size - len, fp)) > 0) {
//| 			len += n;
//| 			if (len >= size) {
//| 				if (!(m = realloc(psl->dafsa, size *= 2)))
//| 					goto fail;
//| 				psl->dafsa = m;
//| 			}
//| 		}
//|
//| 		/* release unused memory */
//| 		if ((m = realloc(psl->dafsa, len)))
//| 			psl->dafsa = m;
//| 		else if (!len)
//| 			psl->dafsa = NULL; /* realloc() just free'd psl->dafsa */
//|
//| 		psl->dafsa_size = len;
//| 		psl->utf8 = !!GetUtfMode(psl->dafsa, len);
//|
//| 		return psl;
//| 	}
//|
//| 	idna = psl_idna_open();
//|
//| 	/*
//| 	 *  as of 02.11.2012, the list at https://publicsuffix.org/list/ contains ~6000 rules and 40 exceptions.
//| 	 *  as of 19.02.2014, the list at https://publicsuffix.org/list/ contains ~6500 rules and 19 exceptions.
//| 	 *  as of 07.10.2018, the list at https://publicsuffix.org/list/ contains ~8600 rules and 8 exceptions.
//| 	 */
//| 	psl->suffixes = vector_alloc(8*1024, suffix_compare_array);
//| 	psl->utf8 = 1; /* we put UTF-8 and punycode rules in the lookup vector */
//|
//| 	do {
//| 		while (isspace_ascii(*linep)) linep++; /* ignore leading whitespace */
//| 		if (!*linep) continue; /* skip empty lines */
//|
//| 		if (*linep == '/' && linep[1] == '/') {
//| 			if (!type) {
//| 				if (strstr(linep + 2, "===BEGIN ICANN DOMAINS==="))
//| 					type = PRIV_PSL_FLAG_ICANN;
//| 				else if (!type && strstr(linep + 2, "===BEGIN PRIVATE DOMAINS==="))
//| 					type = PRIV_PSL_FLAG_PRIVATE;
//| 			}
//| 			else if (type == PRIV_PSL_FLAG_ICANN && strstr(linep + 2, "===END ICANN DOMAINS==="))
//| 				type = 0;
//| 			else if (type == PRIV_PSL_FLAG_PRIVATE && strstr(linep + 2, "===END PRIVATE DOMAINS==="))
//| 				type = 0;
//|
//| 			continue; /* skip comments */
//| 		}
//|
//| 		/* parse suffix rule */
//| 		for (p = linep; *linep && !isspace_ascii(*linep);) linep++;
//| 		*linep = 0;
//|
//| 		if (*p == '!') {
//| 			p++;
//| 			suffix.flags = PRIV_PSL_FLAG_EXCEPTION | type;
//| 			psl->nexceptions++;
//| 		} else if (*p == '*') {
//| 			if (*++p != '.') {
//| 				/* fprintf(stderr, "Unsupported kind of rule (ignored): %s\n", p - 1); */
//| 				continue;
//| 			}
//| 			p++;
//| 			/* wildcard *.foo.bar implicitly make foo.bar a public suffix */
//| 			suffix.flags = PRIV_PSL_FLAG_WILDCARD | PRIV_PSL_FLAG_PLAIN | type;
//| 			psl->nwildcards++;
//| 			psl->nsuffixes++;
//| 		} else {
//| 			suffix.flags = PRIV_PSL_FLAG_PLAIN | type;
//| 			psl->nsuffixes++;
//| 		}
//|
//| 		if (suffix_init(&suffix, p, linep - p) == 0) {
//| 			int index;
//|
//| 			if ((index = vector_find(psl->suffixes, &suffix)) >= 0) {
//| 				/* Found existing entry:
//| 				 * Combination of exception and plain rule is ambiguous
//| 				 * !foo.bar
//| 				 * foo.bar
//| 				 *
//| 				 * Allowed:
//| 				 * !foo.bar + *.foo.bar
//| 				 * foo.bar + *.foo.bar
//| 				 *
//| 				 * We do not check here, let's do it later.
//| 				 */
//|
//| 				suffixp = vector_get(psl->suffixes, index);
//| 				suffixp->flags |= suffix.flags;
//| 			} else {
//| 				/* New entry */
//| 				suffixp = vector_get(psl->suffixes, vector_add(psl->suffixes, &suffix));
//| 			}
//|
//| 			if (suffixp) {
//| 				suffixp->label = suffixp->label_buf; /* set label to changed address */
//| 				add_punycode_if_needed(idna, psl->suffixes, suffixp);
//| 			}
//| 		}
//| 	} while ((linep = fgets(buf, sizeof(buf), fp)));
//|
//| 	vector_sort(psl->suffixes);
//|
//| 	psl_idna_close(idna);
//|
//| 	return psl;
//|
//| fail:
//| 	psl_free(psl);
//| 	return NULL;
//| }
//|
//| /**
//|  * psl_free:
//|  * @psl: PSL context pointer
//|  *
//|  * This function frees the the PSL context that has been retrieved via
//|  * psl_load_fp() or psl_load_file().
//|  *
//|  * Since: 0.1
//|  */
//| void psl_free(psl_ctx_t *psl)
//| {
//| 	if (psl && psl != &builtin_psl) {
//| 		vector_free(&psl->suffixes);
//| 		free(psl->dafsa);
//| 		free(psl);
//| 	}
//| }
//|
//| /**
//|  * psl_builtin:
//|  *
//|  * This function returns the PSL context that has been generated and built in at compile-time.
//|  * You don't have to free the returned context explicitly.
//|  *
//|  * The builtin data also contains punycode entries, one for each international domain name.
//|  *
//|  * If the generation of built-in data has been disabled during compilation, %NULL will be returned.
//|  * When using the builtin psl context, you can provide UTF-8 (lowercase + NFKC) or ASCII/ACE (punycode)
//|  * representations of domains to functions like psl_is_public_suffix().
//|  *
//|  * Returns: Pointer to the built in PSL data or %NULL if this data is not available.
//|  *
//|  * Since: 0.1
//|  */
//| const psl_ctx_t *psl_builtin(void)
//| {
//| #ifdef ENABLE_BUILTIN
//| 	return &builtin_psl;
//| #else
//| 	return NULL;
//| #endif
//| }
//|
//| /**
//|  * psl_suffix_count:
//|  * @psl: PSL context pointer
//|  *
//|  * This function returns number of public suffixes maintained by @psl.
//|  * The number of exceptions within the Public Suffix List are not included.
//|  *
//|  * If the information is not available, the return value is -1 (since 0.19).
//|  * This is the case with DAFSA blobs or if @psl is %NULL.
//|  *
//|  * Returns: Number of public suffixes entries in PSL context or -1 if this information is not available.
//|  *
//|  * Since: 0.1
//|  */
//| int psl_suffix_count(const psl_ctx_t *psl)
//| {
//| 	if (psl == &builtin_psl)
//| 		return _psl_nsuffixes;
//| 	else if (psl)
//| 		return psl->dafsa ? -1 : psl->nsuffixes;
//| 	else
//| 		return -1;
//| }
//|
//| /**
//|  * psl_suffix_exception_count:
//|  * @psl: PSL context pointer
//|  *
//|  * This function returns number of public suffix exceptions maintained by @psl.
//|  *
//|  * If the information is not available, the return value is -1 (since 0.19).
//|  * This is the case with DAFSA blobs or if @psl is %NULL.
//|  *
//|  * Returns: Number of public suffix exceptions in PSL context or -1 if this information is not available.
//|  *
//|  * Since: 0.1
//|  */
//| int psl_suffix_exception_count(const psl_ctx_t *psl)
//| {
//| 	if (psl == &builtin_psl)
//| 		return _psl_nexceptions;
//| 	else if (psl)
//| 		return psl->dafsa ? -1 : psl->nexceptions;
//| 	else
//| 		return -1;
//| }
//|
//| /**
//|  * psl_suffix_wildcard_count:
//|  * @psl: PSL context pointer
//|  *
//|  * This function returns number of public suffix wildcards maintained by @psl.
//|  *
//|  * If the information is not available, the return value is -1 (since 0.19).
//|  * This is the case with DAFSA blobs or if @psl is %NULL.
//|  *
//|  * Returns: Number of public suffix wildcards in PSL context or -1 if this information is not available.
//|  *
//|  * Since: 0.10.0
//|  */
//| int psl_suffix_wildcard_count(const psl_ctx_t *psl)
//| {
//| 	if (psl == &builtin_psl)
//| 		return _psl_nwildcards;
//| 	else if (psl)
//| 		return psl->dafsa ? -1 : psl->nwildcards;
//| 	else
//| 		return -1;
//| }
//|
//| /**
//|  * psl_builtin_file_time:
//|  *
//|  * This function returns the mtime of the Public Suffix List file that has been built in.
//|  *
//|  * If the generation of built-in data has been disabled during compilation, 0 will be returned.
//|  *
//|  * Returns: time_t value or 0.
//|  *
//|  * Since: 0.1
//|  */
//| time_t psl_builtin_file_time(void)
//| {
//| 	return _psl_file_time;
//| }
//|
//| /**
//|  * psl_builtin_sha1sum:
//|  *
//|  * This function returns the SHA1 checksum of the Public Suffix List file that has been built in.
//|  * The returned string is in lowercase hex encoding, e.g. "2af1e9e3044eda0678bb05949d7cca2f769901d8".
//|  *
//|  * If the generation of built-in data has been disabled during compilation, an empty string will be returned.
//|  *
//|  * Returns: String containing SHA1 checksum or an empty string.
//|  *
//|  * Since: 0.1
//|  */
//| const char *psl_builtin_sha1sum(void)
//| {
//| 	return _psl_sha1_checksum;
//| }
//|
//| /**
//|  * psl_builtin_filename:
//|  *
//|  * This function returns the file name of the Public Suffix List file that has been built in.
//|  *
//|  * If the generation of built-in data has been disabled during compilation, an empty string will be returned.
//|  *
//|  * Returns: String containing the PSL file name or an empty string.
//|  *
//|  * Since: 0.1
//|  */
//| const char *psl_builtin_filename(void)
//| {
//| 	return _psl_filename;
//| }
//|
//| /**
//|  * psl_builtin_outdated:
//|  *
//|  * This function checks if the built-in data is older than the file it has been created from.
//|  * If it is, it might be a good idea for the application to reload the PSL.
//|  * The mtime is taken as reference.
//|  *
//|  * If the PSL file does not exist, it is assumed that the built-in data is not outdated.
//|  *
//|  * Returns: 1 if the built-in is outdated, 0 otherwise.
//|  *
//|  * Since: 0.10.0
//|  */
//| int psl_builtin_outdated(void)
//| {
//| 	struct stat st;
//|
//| 	if (stat(_psl_filename, &st) == 0 && st.st_mtime > _psl_file_time)
//| 		return 1;
//|
//| 	return 0;
//| }
//|
//| /**
//|  * psl_dist_filename:
//|  *
//|  * This function returns the file name of the distribution/system PSL data file.
//|  * This file will be considered by psl_latest().
//|  *
//|  * Return the filename that is set by ./configure --with-psl-distfile, or an empty string.
//|  *
//|  * Returns: String containing a PSL file name or an empty string.
//|  *
//|  * Since: 0.16
//|  */
//| const char *psl_dist_filename(void)
//| {
//| 	return _psl_dist_filename;
//| }
//|
//| /**
//|  * psl_get_version:
//|  *
//|  * Get libpsl version.
//|  *
//|  * Returns: String containing version of libpsl.
//|  *
//|  * Since: 0.2.5
//|  **/
//| const char *psl_get_version(void)
//| {
//| #ifdef WITH_LIBICU
//| 	return PACKAGE_VERSION " (+libicu/" U_ICU_VERSION ")";
//| #elif defined(WITH_LIBIDN2)
//| 	return PACKAGE_VERSION " (+libidn2/" IDN2_VERSION ")";
//| #elif defined(WITH_LIBIDN)
//| 	return PACKAGE_VERSION " (+libidn/" STRINGPREP_VERSION ")";
//| #else
//| 	return PACKAGE_VERSION " (no IDNA support)";
//| #endif
//| }
//|
//| /**
//|  * psl_check_version_number:
//|  * @version: Version number (hex) to check against.
//|  *
//|  * Check the given version number is at minimum the current library version number.
//|  * The version number must be a hexadecimal number like 0x000a01 (V0.10.1).
//|  *
//|  * Returns: Returns the library version number if the given version number is at least
//|  * the version of the library, else return 0; If the argument is 0, the function returns
//|  * the library version number without performing a check.
//|  *
//|  * Since: 0.11.0
//|  **/
//| int psl_check_version_number(int version)
//| {
//| 	if (version) {
//| 		int major = version >> 16;
//| 		int minor = (version >> 8) & 0xFF;
//| 		int patch = version & 0xFF;
//|
//| 		if (major < PSL_VERSION_MAJOR
//| 			|| (major == PSL_VERSION_MAJOR && minor < PSL_VERSION_MINOR)
//| 			|| (major == PSL_VERSION_MAJOR && minor == PSL_VERSION_MINOR && patch < PSL_VERSION_PATCH))
//| 		{
//| 			return 0;
//| 		}
//| 	}
//|
//| 	return PSL_VERSION_NUMBER;
//| }
//| /*
//|  * Return true if 'src' is a valid dotted quad, else false.
//|  * Assume that characters '0'..'9' have consecutive byte values.
//|  * credit:
//|  *	  inspired by Paul Vixie
//|  */
//| static int is_ip4(const char *s)
//| {
//| 	int i, n;
//| 	unsigned char c;
//|
//| 	for (i = 0; i < 4; i++) {
//| 		if (!(c = *s++) || c < '0' || c > '9')
//| 			return 0;
//|
//| 		n = c - '0';
//| 		if ((c = *s++) && c >= '0' && c <= '9') {
//| 			n = n * 10 + c - '0';
//| 			if ((c = *s++) && c >= '0' && c <= '9') {
//| 				n = n * 10 + c - '0';
//| 				if ((c = *s++) && c >= '0' && c <= '9') {
//| 					n = n * 10 + c - '0';
//| 					c = *s++;
//| 				}
//| 			}
//| 		}
//|
//| 		if (n > 255)
//| 			return 0;
//|
//| 		if (i < 3 && c != '.')
//| 			return 0;
//| 	}
//|
//| 	return !c;
//| }
//|
//| static int hexval(unsigned c)
//| {
//| 	if (c - '0' < 10) return c - '0';
//| 	c |= 32;
//| 	if (c - 'a' < 6) return c - 'a' + 10;
//| 	return -1;
//| }
//|
//| /*
//|  * Original code taken from musl inet_pton(),
//|  *   which has a standard MIT license (https://git.musl-libc.org/cgit/musl/tree/COPYRIGHT).
//|  * Amended and simplified to out needs.
//|  */
//| static int is_ip6(const char *s)
//| {
//| 	int i, j, n, d, brk = -1, need_v4 = 0;
//|
//| 	if (*s == ':' && *++s != ':') return 0;
//|
//| 	for (i = 0; ; i++) {
//| 		if (s[0] == ':' && brk < 0) {
//| 			brk = i;
//| 			if (!*++s) break;
//| 			continue;
//| 		}
//| 		for (n = j = 0; j < 4 && (d = hexval(s[j])) >= 0; j++)
//| 			n = n * 16 + d;
//| 		if (j == 0) return 0;
//| 		if (!s[j] && (brk >= 0 || i == 7)) break;
//| 		if (i == 7) return 0;
//| 		if (s[j] != ':') {
//| 			if (s[j] != '.' || (i < 6 && brk < 0)) return 0;
//| 			need_v4 = 1;
//| 			i++;
//| 			break;
//| 		}
//| 		s += j + 1;
//| 	}
//|
//| 	if (need_v4 && !is_ip4(s)) return 0;
//| 	return 1;
//| }
//|
//| /* return whether hostname is an IP address or not */
//| static int isip(const char *hostname)
//| {
//| 	return is_ip4(hostname) || is_ip6(hostname);
//| }
//|
//| /**
//|  * psl_is_cookie_domain_acceptable:
//|  * @psl: PSL context pointer
//|  * @hostname: The request hostname.
//|  * @cookie_domain: The domain value from a cookie
//|  *
//|  * This helper function checks whether @cookie_domain is an acceptable cookie domain value for the request
//|  * @hostname.
//|  *
//|  * For international domain names both, @hostname and @cookie_domain, have to be either in UTF-8 (lowercase + NFKC)
//|  * or in ASCII/ACE (punycode) format. Other encodings or mixing UTF-8 and punycode likely result in incorrect return values.
//|  *
//|  * Use helper function psl_str_to_utf8lower() for normalization of @hostname and @cookie_domain.
//|  *
//|  * Hint for Windows users:
//|  * Please make sure the calling application has called WSAStartup() before calling psl_is_cookie_domain_acceptable().
//|  *
//|  * Examples:
//|  * 1. Cookie domain 'example.com' would be acceptable for hostname 'www.example.com',
//|  * but '.com' or 'com' would NOT be acceptable since 'com' is a public suffix.
//|  *
//|  * 2. Cookie domain 'his.name' would be acceptable for hostname 'remember.his.name',
//|  *  but NOT for 'forgot.his.name' since 'forgot.his.name' is a public suffix.
//|  *
//|  * Returns: 1 if acceptable, 0 if not acceptable.
//|  *
//|  * Since: 0.1
//|  */
//| int psl_is_cookie_domain_acceptable(const psl_ctx_t *psl, const char *hostname, const char *cookie_domain)
//| {
//| 	const char *p;
//| 	size_t hostname_length, cookie_domain_length;
//|
//| 	if (!psl || !hostname || !cookie_domain)
//| 		return 0;
//|
//| 	while (*cookie_domain == '.')
//| 		cookie_domain++;
//|
//| 	if (!strcmp(hostname, cookie_domain))
//| 		return 1; /* an exact match is acceptable (and pretty common) */
//|
//| 	if (isip(hostname))
//| 		return 0; /* Hostname is an IP address and these must match fully (RFC 6265, 5.1.3) */
//|
//| 	cookie_domain_length = strlen(cookie_domain);
//| 	hostname_length = strlen(hostname);
//|
//| 	if (cookie_domain_length >= hostname_length)
//| 		return 0; /* cookie_domain is too long */
//|
//| 	p = hostname + hostname_length - cookie_domain_length;
//| 	if (!strcmp(p, cookie_domain) && p[-1] == '.') {
//| 		/* OK, cookie_domain matches, but it must be longer than the longest public suffix in 'hostname' */
//|
//| 		if (!(p = psl_unregistrable_domain(psl, hostname)))
//| 			return 1;
//|
//| 		if (cookie_domain_length > strlen(p))
//| 			return 1;
//| 	}
//|
//| 	return 0;
//| }
//|
//| /**
//|  * psl_free_string:
//|  * @str: pointer to lowercase string returned by psl_str_to_utf8lower()
//|  *
//|  * This function free()'s the memory allocated by psl_str_to_utf8lower() when
//|  * returning a lowercase string
//|  *
//|  * Since: 0.19
//|  */
//| void psl_free_string(char *str)
//| {
//| 	if (str)
//| 		free(str);
//| }
//|
//| #if defined(WITH_LIBIDN2) || defined(WITH_LIBIDN)
//| /* Avoid using strcasecmp() or _stricmp() */
//| static int isUTF8(const char *s) {
//| 	return (s[0] == 'u' || s[0] == 'U')
//| 		&& (s[1] == 't' || s[1] == 'T')
//| 		&& (s[2] == 'f' || s[2] == 'F')
//| 		&& s[3] == '-' && s[4] == 0;
//| }
//| #endif
//|
//| /**
//|  * psl_str_to_utf8lower:
//|  * @str: string to convert
//|  * @encoding: charset encoding of @str, e.g. 'iso-8859-1' or %NULL
//|  * @locale: locale of @str for to lowercase conversion, e.g. 'de' or %NULL
//|  * @lower: return value containing the converted string
//|  *
//|  * This helper function converts a string to UTF-8 lowercase + NFKC representation.
//|  * Lowercase + NFKC UTF-8 is needed as input to the domain checking functions.
//|  *
//|  * @lower stays unchanged on error.
//|  *
//|  * When returning PSL_SUCCESS, the return value 'lower' must be freed after usage.
//|  *
//|  * Returns: psl_error_t value.
//|  *   PSL_SUCCESS: Success
//|  *   PSL_ERR_INVALID_ARG: @str is a %NULL value.
//|  *   PSL_ERR_CONVERTER: Failed to open the unicode converter with name @encoding
//|  *   PSL_ERR_TO_UTF16: Failed to convert @str to unicode
//|  *   PSL_ERR_TO_LOWER: Failed to convert unicode to lowercase
//|  *   PSL_ERR_TO_UTF8: Failed to convert unicode to UTF-8
//|  *   PSL_ERR_NO_MEM: Failed to allocate memory
//|  *
//|  * Since: 0.4
//|  */
//| psl_error_t psl_str_to_utf8lower(const char *str, const char *encoding, const char *locale, char **lower)
//| {
/// psl_str_to_utf8lower without libicu/libidn (the build of upstream's bundled libpsl): an ASCII C string is lowercased, anything else fails.
pub(crate) fn psl_to_lower(host: &[u8]) -> Option<Vec<u8>> {
//| 	int ret = PSL_ERR_INVALID_ARG;
//|
//| 	(void) encoding;
//| 	(void) locale;
//|
//| 	if (!str)
//| 		return PSL_ERR_INVALID_ARG;
//|
//| 	/* shortcut to avoid costly conversion */
//| 	if (str_is_ascii(str)) {
// [gap: Rust-only] a host is a byte slice: the C string is its part before the first NUL
    let cstr = host.split(|&c| c == 0).next().unwrap_or(&[]);
    if cstr.is_ascii() { Some(cstr.to_ascii_lowercase()) } else { None }
//| 		if (lower) {
//| 			char *p, *tmp;
//|
//| 			if (!(tmp = psl_strdup(str)))
//| 				return PSL_ERR_NO_MEM;
//|
//| 			*lower = tmp;
//|
//| 			/* convert ASCII string to lowercase */
//| 			for (p = *lower; *p; p++)
//| 				if (isupper(*p))
//| 					*p = tolower(*p);
//| 		}
//| 		return PSL_SUCCESS;
//| 	}
//|
//| #ifdef WITH_LIBICU
//| #define STACK_STRLENGTH 256
//| 	do {
//| 	UErrorCode status = 0;
//| 	UChar *utf16_dst, *utf16_lower;
//| 	char *utf8_lower;
//| 	int32_t utf16_dst_length, utf16_dst_size, utf16_lower_size, utf8_lower_size;
//| 	UConverter *uconv;
//| 	UChar utf16_dst_buf[STACK_STRLENGTH * 2 + 1];
//| 	UChar utf16_lower_buf[STACK_STRLENGTH * 2 + 1];
//| 	char utf8_lower_buf[STACK_STRLENGTH * 6 + 1];
//| 	size_t str_length = strlen(str);
//|
//| 	if (str_length <= STACK_STRLENGTH) {
//| 		utf16_dst_size = countof(utf16_dst_buf);
//| 		utf16_lower_size = countof(utf16_lower_buf);
//| 		utf8_lower_size = countof(utf8_lower_buf);
//| 		utf16_dst   = utf16_dst_buf;
//| 		utf16_lower = utf16_lower_buf;
//| 		utf8_lower  = utf8_lower_buf;
//| 	} else {
//| 		utf16_dst_size = utf16_lower_size = str_length * 2 + 1;
//| 		utf8_lower_size = str_length * 6 + 1;
//| 		utf16_dst   = malloc(sizeof(UChar) * utf16_dst_size);
//| 		utf16_lower = malloc(sizeof(UChar) * utf16_lower_size);
//| 		utf8_lower  = malloc(sizeof(char) * utf8_lower_size);
//|
//| 		if (!utf16_dst || !utf16_lower || !utf8_lower) {
//| 			ret = PSL_ERR_NO_MEM;
//| 			goto out;
//| 		}
//| 	}
//|
//| 	uconv = ucnv_open(encoding, &status);
//| 	if (U_SUCCESS(status)) {
//| 		utf16_dst_length = ucnv_toUChars(uconv, utf16_dst, utf16_dst_size, str, str_length, &status);
//| 		ucnv_close(uconv);
//|
//| 		if (U_SUCCESS(status)) {
//| 			int32_t utf16_lower_length = u_strToLower(utf16_lower, utf16_lower_size, utf16_dst, utf16_dst_length, locale, &status);
//| 			if (U_SUCCESS(status)) {
//| 				u_strToUTF8(utf8_lower, utf8_lower_size, NULL, utf16_lower, utf16_lower_length, &status);
//| 				if (U_SUCCESS(status)) {
//| 					ret = PSL_SUCCESS;
//| 					if (lower) {
//| 						char *tmp = psl_strdup(utf8_lower);
//|
//| 						if (tmp)
//| 							*lower = tmp;
//| 						else
//| 							ret = PSL_ERR_NO_MEM;
//| 					}
//| 				} else {
//| 					ret = PSL_ERR_TO_UTF8;
//| 					/* fprintf(stderr, "Failed to convert UTF-16 to UTF-8 (status %d)\n", status); */
//| 				}
//| 			} else {
//| 				ret = PSL_ERR_TO_LOWER;
//| 				/* fprintf(stderr, "Failed to convert UTF-16 to lowercase (status %d)\n", status); */
//| 			}
//| 		} else {
//| 			ret = PSL_ERR_TO_UTF16;
//| 			/* fprintf(stderr, "Failed to convert string to UTF-16 (status %d)\n", status); */
//| 		}
//| 	} else {
//| 		ret = PSL_ERR_CONVERTER;
//| 		/* fprintf(stderr, "Failed to open converter for '%s' (status %d)\n", encoding, status); */
//| 	}
//| out:
//| 	if (utf16_dst != utf16_dst_buf)
//| 		free(utf16_dst);
//| 	if (utf16_lower != utf16_lower_buf)
//| 		free(utf16_lower);
//| 	if (utf8_lower != utf8_lower_buf)
//| 		free(utf8_lower);
//|
//| 	} while (0);
//| #elif defined(WITH_LIBIDN2) || defined(WITH_LIBIDN)
//| 	do {
//| 		/* find out local charset encoding */
//| 		if (!encoding) {
//| #ifdef HAVE_NL_LANGINFO
//| 			encoding = nl_langinfo(CODESET);
//| #elif defined _WIN32
//| 			static char buf[16];
//| 			snprintf(buf, sizeof(buf), "CP%u", GetACP());
//| 			encoding = buf;
//| #endif
//| 			if (!encoding || !*encoding)
//| 				encoding = "ASCII";
//| 		}
//|
//| 		/* convert to UTF-8 */
//| 		if (!isUTF8(encoding)) {
//| 			iconv_t cd = iconv_open("utf-8", encoding);
//|
//| 			if (cd != (iconv_t)-1) {
//| 				char *tmp = (char *)str; /* iconv won't change where str points to, but changes tmp itself */
//| 				size_t tmp_len = strlen(str) + 1;
//| 				size_t dst_len = tmp_len * 6, dst_len_tmp = dst_len;
//| 				char *dst = malloc(dst_len + 1), *dst_tmp = dst;
//|
//| 				if (!dst) {
//| 					ret = PSL_ERR_NO_MEM;
//| 				}
//| 				else if (iconv(cd, (ICONV_CONST char **)&tmp, &tmp_len, &dst_tmp, &dst_len_tmp) != (size_t)-1
//| 					&& iconv(cd, NULL, NULL, &dst_tmp, &dst_len_tmp) != (size_t)-1)
//| 				{
//| 					/* start size for u8_tolower internal memory allocation.
//| 					 * u8_tolower() does not terminate the result string. we have 0 byte included in above tmp_len
//| 					 * and thus in len. */
//| 					size_t len = dst_len - dst_len_tmp;
//|
//| 					if ((tmp = (char *)u8_tolower((uint8_t *)dst, len, 0, UNINORM_NFKC, NULL, &len))) {
//| 						ret = PSL_SUCCESS;
//| 						if (lower) {
//| 							*lower = tmp;
//| 							tmp = NULL;
//| 						} else
//| 							free(tmp);
//| 					} else {
//| 						ret = PSL_ERR_TO_LOWER;
//| 						/* fprintf(stderr, "Failed to convert UTF-8 to lowercase (errno %d)\n", errno); */
//| 					}
//| 				} else {
//| 					ret = PSL_ERR_TO_UTF8;
//| 					/* fprintf(stderr, "Failed to convert '%s' string into '%s' (%d)\n", src_encoding, dst_encoding, errno); */
//| 				}
//|
//| 				free(dst);
//| 				iconv_close(cd);
//| 			} else {
//| 				ret = PSL_ERR_TO_UTF8;
//| 				/* fprintf(stderr, "Failed to prepare encoding '%s' into '%s' (%d)\n", src_encoding, dst_encoding, errno); */
//| 			}
//| 		} else {
//| 			/* we need a conversion to lowercase */
//| 			uint8_t *tmp;
//|
//| 			/* start size for u8_tolower internal memory allocation.
//| 			 * u8_tolower() does not terminate the result string, so include terminating 0 byte in len. */
//| 			size_t len = u8_strlen((uint8_t *)str) + 1;
//|
//| 			if ((tmp = u8_tolower((uint8_t *)str, len, 0, UNINORM_NFKC, NULL, &len))) {
//| 				ret = PSL_SUCCESS;
//| 				if (lower) {
//| 					*lower = (char*)tmp;
//| 					tmp = NULL;
//| 				} else
//| 					free(tmp);
//| 			} else {
//| 				ret = PSL_ERR_TO_LOWER;
//| 				/* fprintf(stderr, "Failed to convert UTF-8 to lowercase (errno %d)\n", errno); */
//| 			}
//| 		}
//|
//| 	} while (0);
//| #endif
//|
//| 	return ret;
// [no-equivalent: psl_str_to_utf8lower of non-ASCII input needs libicu or libidn, which the bundled upstream build does not link: Rust fails the call (None)]
//| }
}

//|
//| /* if file is newer than the builtin data, insert it reverse sorted by mtime */
//| static int insert_file(const char *fname, const char **psl_fname, time_t *psl_mtime, int n)
//| {
//| 	struct stat st;
//| 	int it;
//|
//| 	if (fname && *fname && stat(fname, &st) == 0 && st.st_mtime > _psl_file_time) {
//| 		/* add file name and mtime to end of array */
//| 		psl_fname[n] = fname;
//| 		psl_mtime[n++] = st.st_mtime;
//|
//| 		/* move the new entry to it's correct position */
//| 		for (it = n - 2; it >= 0 && st.st_mtime > psl_mtime[it]; it--) {
//| 			psl_fname[it + 1] = psl_fname[it];
//| 			psl_mtime[it + 1] = psl_mtime[it];
//| 			psl_fname[it] = fname;
//| 			psl_mtime[it] = st.st_mtime;
//| 		}
//| 	}
//|
//| 	return n;
//| }
//|
//| /**
//|  * psl_latest:
//|  * @fname: Name of PSL file or %NULL
//|  *
//|  * This function loads the the latest available PSL data from either
//|  * - @fname (application specific filename, may be %NULL)
//|  * - location specified during built-time (filename from ./configure --with-psl-distfile)
//|  * - built-in PSL data (generated from ./configure --with-psl-file)
//|  * - location of built-in data (filename from ./configure --with-psl-file)
//|  *
//|  * If none of the above is available, the function returns %NULL.
//|  *
//|  * To free the allocated resources, call psl_free().
//|  *
//|  * Returns: Pointer to a PSL context or %NULL on failure.
//|  *
//|  * Since: 0.16
//|  */
//| psl_ctx_t *psl_latest(const char *fname)
//| {
//| 	psl_ctx_t *psl;
//| 	const char *psl_fname[3];
//| 	time_t psl_mtime[3];
//| 	int it, ntimes;
//|
//| 	psl_fname[0] = NULL; /* silence gcc 6.2 false warning */
//|
//| 	/* create array of PSL files reverse sorted by mtime (latest first) */
//| 	ntimes = insert_file(fname, psl_fname, psl_mtime, 0);
//| 	ntimes = insert_file(_psl_dist_filename, psl_fname, psl_mtime, ntimes);
//| 	ntimes = insert_file(_psl_filename, psl_fname, psl_mtime, ntimes);
//|
//| 	/* load PSL data from the latest file, falling back to the second recent, ... */
//| 	for (psl = NULL, it = 0; it < ntimes; it++) {
//| 		if (psl_mtime[it] > _psl_file_time)
//| 			if ((psl = psl_load_file(psl_fname[it])))
//| 				break;
//| 	}
//|
//| 	/* if file loading failed or there is no file newer than the builtin data,
//| 	 * then return the builtin data. */
//| 	return psl ? psl : (psl_ctx_t *) psl_builtin();
//| }
// [no-equivalent: psl_load_file, psl_load_fp, psl_free, psl_builtin, the count/time/sha1/version functions, psl_is_public_suffix, psl_is_public_suffix2, psl_unregistrable_domain, psl_is_cookie_domain_acceptable, psl_latest: not ported (the builtin list answers only the registrable-domain query)]
// [gap: Rust-only] test hook for the oracle test (UNS-24): the ACE spelling of a list rule, which psl-make-dafsa computes with Python idna
/// ACE spelling of a list rule (test hook for the oracle test).
#[cfg(test)]
pub(crate) fn psl_ace(rule: &str) -> String {
    psl_port::to_ace(rule)
}


// [gap: Rust-only] UNS-03 test seam: tr_urlPercentEncode into a Vec<u8> and into a tr_urlbuf, so the S0 goldens below stay
// unmodified while the output API changes (only this seam follows the API).
#[cfg(test)]
pub(crate) fn uns03_percent_encode(input: &[u8], escape_reserved: bool) -> (Vec<u8>, Vec<u8>) {
    let mut v: Vec<u8> = Vec::new();
    let mut u = tr_urlbuf::new();
    tr_urlPercentEncode(&mut v, input, escape_reserved);
    tr_urlPercentEncode(&mut u, input, escape_reserved);
    (v, u.sv().to_vec())
}
/// UNS-03 test seam: tr_urlPercentEncode(out, digest) into a Vec<u8> and into a tr_urlbuf.
#[cfg(test)]
pub(crate) fn uns03_percent_encode_digest(digest: &tr_sha1_digest_t) -> (Vec<u8>, Vec<u8>) {
    let mut v: Vec<u8> = Vec::new();
    let mut u = tr_urlbuf::new();
    tr_urlPercentEncode__2(&mut v, digest);
    tr_urlPercentEncode__2(&mut u, digest);
    (v, u.sv().to_vec())
}

/// UNS-03 S0 goldens: tr_urlPercentEncode over every byte value and the URL parser views, pinned on base 18dc8d67 before
/// the output-iterator and tr_url_parsed_t<'a> changes; never edited afterwards.
#[cfg(test)]
mod uns03_golden {
    use super::*;

    // independent oracle from the upstream predicate (web-utils.h:76-105)
    fn oracle(input: &[u8], escape_reserved: bool) -> Vec<u8> {
        let mut out = Vec::new();
        for &ch in input {
            let unreserved = ch.is_ascii_alphanumeric() || b"-_.~".contains(&ch);
            let reserved = b"!*();:@&=+$,/?%#[]'".contains(&ch);
            if unreserved || (!escape_reserved && reserved) {
                out.push(ch);
            } else {
                out.extend_from_slice(format!("%{ch:02X}").as_bytes());
            }
        }
        out
    }

    #[test]
    fn percent_encode_every_byte_both_modes() {
        let all: Vec<u8> = (0u8..=255).collect();
        for esc in [true, false] {
            let (v, u) = uns03_percent_encode(&all, esc);
            assert_eq!(v, u, "Vec and tr_urlbuf outputs differ (escape_reserved {esc})");
            assert_eq!(v, oracle(&all, esc), "escape_reserved {esc}");
        }
        assert_eq!(uns03_percent_encode(b"a b/c?d=e&f%~", true).0, b"a%20b%2Fc%3Fd%3De%26f%25~".to_vec());
        assert_eq!(uns03_percent_encode(b"a b/c?d=e&f%~", false).0, b"a%20b/c?d=e&f%~".to_vec());
        assert_eq!(uns03_percent_encode(b"", true), (Vec::new(), Vec::new()));
    }

    #[test]
    fn percent_encode_digest() {
        let mut d1 = [0u8; 20];
        for (i, b) in d1.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(13);
        }
        let d2: tr_sha1_digest_t = *b"AZaz09-_.~ !*()'%#[]";
        let (v1, u1) = uns03_percent_encode_digest(&d1);
        assert_eq!(v1, u1);
        assert_eq!(v1, b"%00%0D%1A%274AN%5Bhu%82%8F%9C%A9%B6%C3%D0%DD%EA%F7".to_vec());
        let (v2, u2) = uns03_percent_encode_digest(&d2);
        assert_eq!(v2, u2);
        assert_eq!(v2, b"AZaz09-_.~%20%21%2A%28%29%27%25%23%5B%5D".to_vec());
    }

    #[test]
    fn parse_views_and_log_name() {
        let url: &[u8] = b"  https://[2001:db8::1]:8443/a/b?x=1&y#frag ";
        let p = tr_urlParse(url).expect("parses");
        assert_eq!(p.scheme_bytes(), b"https");
        assert_eq!(p.host_bytes(), b"[2001:db8::1]");
        assert_eq!(p.sitename_bytes(), b"[2001:db8::1]");
        assert_eq!(p.path_bytes(), b"/a/b");
        assert_eq!(p.query_bytes(), b"x=1&y");
        assert_eq!(p.fragment_bytes(), b"frag");
        assert_eq!(p.port, 8443);
        let q: Vec<(Vec<u8>, Vec<u8>)> = p.query_entries().into_iter().map(|(k, v)| (k.to_vec(), v.to_vec())).collect();
        assert_eq!(q, vec![(b"x".to_vec(), b"1".to_vec()), (b"y".to_vec(), Vec::new())]);
        assert_eq!(tr_urlTrackerLogName(b"udp://tracker.example.co.uk:6969/announce?passkey=s3cr3t"), b"udp://tracker.example.co.uk:6969".to_vec());
        assert_eq!(tr_urlTrackerLogName(b"not a url"), b"not a url".to_vec());
        assert!(tr_urlIsValid(b"ftp://h/x") && !tr_urlIsValid(b"gopher://h/x"));
        assert!(tr_urlIsValidTracker(b"udp://h:1/x") && !tr_urlIsValidTracker(b"ftp://h/x"));
        let m = tr_urlParse(b"magnet:?xt=urn:btih:abc&dn=n").expect("magnet parses");
        assert_eq!((m.scheme_bytes(), m.query_bytes(), m.host_bytes()), (&b"magnet"[..], &b"xt=urn:btih:abc&dn=n"[..], &b""[..]));
        let d = tr_url_parsed_t::default();
        assert_eq!((d.scheme_bytes(), d.host_bytes(), d.port), (&b""[..], &b""[..], 0));
    }
}
