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
out.put(ch);
//|         }
}
//|         else
//|         {
else {
//|             fmt::format_to(out, "%{:02X}", ch);
// [deviation: web_utils.001]
            out = shim::copy(&bformat!("%{:02X}", ch), out);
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
    // SAFETY: forwarded from this function's contract (out is valid for OutputIt::put).
    unsafe { tr_urlPercentEncode(out, &digest[..], true) };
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
    // [deviation: web_utils.101]
    return host.iter().all(|&ch| (ch < 128) && !ch.is_ascii_uppercase());
//| }
}
//|
// [gap: libpsl replaced by a safe port of its builtin-list lookup (UNS-24); tr-libpsl-sys stays as the test oracle]
mod psl_port {
    use std::collections::HashMap;
    use std::sync::OnceLock;

    /// The vendored list libpsl's builtin data is generated from (list/public_suffix_list.dat).
    static LIST: &[u8] = include_bytes!("../../../upstream/third-party/libpsl/list/public_suffix_list.dat");

    const EXCEPTION: u8 = 1 << 0;
    const WILDCARD: u8 = 1 << 1;

    /// RFC 3492 punycode of one label (as Python's idna codec, which psl-make-dafsa uses, writes it after "xn--").
    fn punycode_label(label: &str) -> String {
        const BASE: u32 = 36;
        const TMIN: u32 = 1;
        const TMAX: u32 = 26;
        const SKEW: u32 = 38;
        const DAMP: u32 = 700;
        fn digit(d: u32) -> char {
            (if d < 26 { b'a' + d as u8 } else { b'0' + (d - 26) as u8 }) as char
        }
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
        let cps: Vec<u32> = label.chars().map(|c| c as u32).collect();
        let mut out: String = label.chars().filter(|c| c.is_ascii()).collect();
        let b = out.len() as u32;
        let mut h = b;
        if b > 0 {
            out.push('-');
        }
        let (mut n, mut delta, mut bias) = (128u32, 0u32, 72u32);
        while (h as usize) < cps.len() {
            let m = cps.iter().copied().filter(|&c| c >= n).min().unwrap_or(n);
            delta += (m - n) * (h + 1);
            n = m;
            for &c in &cps {
                if c < n {
                    delta += 1;
                }
                if c == n {
                    let mut q = delta;
                    let mut k = BASE;
                    loop {
                        let t = if k <= bias { TMIN } else if k >= bias + TMAX { TMAX } else { k - bias };
                        if q < t {
                            break;
                        }
                        out.push(digit(t + (q - t) % (BASE - t)));
                        q = (q - t) / (BASE - t);
                        k += BASE;
                    }
                    out.push(digit(q));
                    bias = adapt(delta, h + 1, h == b);
                    delta = 0;
                    h += 1;
                }
            }
            delta += 1;
            n += 1;
        }
        out
    }

    /// The ASCII (ACE) form of a rule: non-ASCII labels become `xn--` punycode.
    pub fn to_ace(rule: &str) -> String {
        rule.split('.')
            .map(|l| if l.is_ascii() { l.to_string() } else { format!("xn--{}", punycode_label(&l.to_lowercase())) })
            .collect::<Vec<_>>()
            .join(".")
    }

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

    /// libpsl is_public_suffix(psl_builtin(), domain, PSL_TYPE_ANY).
    fn is_public_suffix(mut domain: &[u8]) -> bool {
        if domain.first() == Some(&b'.') {
            domain = &domain[1..];
        }
        let dots = domain.iter().filter(|&&c| c == b'.').count();
        if dots == 0 {
            return true; // TLD: the prevailing '*' rule
        }
        if dots >= 255 {
            return false;
        }
        let table = table();
        if let Some(&rc) = table.get(domain) {
            return rc & EXCEPTION == 0;
        }
        if let Some(i) = domain.iter().position(|&c| c == b'.') {
            let rest = &domain[i + 1..];
            // libpsl's compiled fixed-set (DAFSA) lookup answers the keys "" (a host ending in '.') and "m" (a host ending in ".m")
            // with a wildcard value although the list has no such rule; both found against the oracle (UNS-24 tests), mirrored here
            if rest.is_empty() || rest == b"m" {
                return true;
            }
            if let Some(&rc) = table.get(rest) {
                return rc & WILDCARD != 0;
            }
        }
        false
    }

    /// libpsl psl_registrable_domain(psl_builtin(), domain): offset of the registrable domain inside `domain`.
    pub fn registrable_offset(domain: &[u8]) -> Option<usize> {
        if domain.is_empty() || domain[0] == b'.' {
            return None;
        }
        let mut start = 0usize;
        let mut nlabels = 0;
        for (i, &c) in domain.iter().enumerate().rev() {
            if c == b'.' {
                nlabels += 1;
                if nlabels > 8 {
                    start = i + 1;
                    break;
                }
            }
        }
        let mut regdom = None;
        while !is_public_suffix(&domain[start..]) {
            match domain[start..].iter().position(|&c| c == b'.') {
                Some(p) => {
                    regdom = Some(start);
                    start += p + 1;
                }
                None => break,
            }
        }
        regdom
    }
}

/// ACE spelling of a list rule (test hook for the oracle test).
#[cfg(test)]
pub(crate) fn psl_ace(rule: &str) -> String {
    psl_port::to_ace(rule)
}

/// psl_str_to_utf8lower without libicu/libidn (the build of upstream's bundled libpsl): an ASCII C string is lowercased, anything else fails.
pub(crate) fn psl_to_lower(host: &[u8]) -> Option<Vec<u8>> {
    let cstr = host.split(|&c| c == 0).next().unwrap_or(&[]);
    if cstr.is_ascii() { Some(cstr.to_ascii_lowercase()) } else { None }
}

/// Offset of the registrable domain inside `host` as libpsl sees it (a C string: cut at the first NUL), None when there is none.
pub(crate) fn psl_registrable_domain(host: &[u8]) -> Option<usize> {
    let cstr = host.split(|&c| c == 0).next().unwrap_or(&[]);
    psl_port::registrable_offset(cstr)
}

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
    return if parsed.is_some() && tr_isValidTrackerScheme(view(parsed.as_ref().unwrap().scheme)) { parsed } else { None };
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
    return parsed.is_some() && Schemes.iter().position(|e| *e == view(parsed.as_ref().unwrap().scheme)).unwrap_or(Schemes.len()) != Schemes.len();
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
