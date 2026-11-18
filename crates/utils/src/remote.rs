use crate::*;
use std::ffi::{c_char, c_int, c_void};
//@ upstream: utils/remote.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cctype> // isspace
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cmath> // floor
// [no-equivalent: #include of C/C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdio>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdlib>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring> /* strcmp */
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <limits>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
use std::collections::BTreeSet;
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
//| #include <curl/curl.h>
use tr_curl_sys::*;
//|
//| #include <fmt/chrono.h>
// [no-equivalent: #include of a C++ library; formatting is done by bformat!/bprint!/beprint! (libraries.md)]
//| #include <fmt/format.h>
use libtransmission::shim;
// [no-equivalent: #include of a C++ library; formatting is done by bformat!/bprint!/beprint! (libraries.md)]
//|
//| #include <libtransmission/transmission.h>
use libtransmission::transmission::*;
//|
//| #include <libtransmission/api-compat.h>
use libtransmission::api_compat::*;
use libtransmission::api_compat;
//| #include <libtransmission/crypto-utils.h>
use libtransmission::crypto_utils::*;
//| #include <libtransmission/file.h>
use libtransmission::file::*;
//| #include <libtransmission/quark.h>
use libtransmission::quark::*;
//| #include <libtransmission/rpcimpl.h>
use libtransmission::rpcimpl::*;
//| #include <libtransmission/tr-assert.h>
use libtransmission::tr_assert::*;
//| #include <libtransmission/tr-getopt.h>
use libtransmission::tr_getopt::*;
//| #include <libtransmission/utils.h>
use libtransmission::utils::*;
//| #include <libtransmission/values.h>
use libtransmission::values::*;
//| #include <libtransmission/variant.h>
use libtransmission::variant::*;
//| #include <libtransmission/version.h>
use libtransmission::version::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace api_compat = libtransmission::api_compat;
// [no-equivalent: namespace alias; api_compat items are imported above]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| #define SPEED_K_STR "kB/s"
pub const SPEED_K_STR: &[u8] = b"kB/s";
//| #define MEM_M_STR "MiB"
pub const MEM_M_STR: &[u8] = b"MiB";
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| auto constexpr DefaultPort = uint16_t{ TrDefaultRpcPort };
const DefaultPort: u16 = TrDefaultRpcPort as u16;
//| char constexpr DefaultHost[] = "localhost";
const DefaultHost: &[u8] = b"localhost";
//| char constexpr DefaultUrl[] = TR_DEFAULT_RPC_URL_STR "rpc/";
const DefaultUrl: &[u8] = b"/transmission/rpc/";
//|
//| char constexpr MyName[] = "transmission-remote";
const MyName: &[u8] = b"transmission-remote";
// [deviation: remote.1623] BUG-44 (A12-B7): the most values a range argument (ids, file indices, days) may expand to
const RangeMax: usize = 1 << 20;
//| char constexpr Usage[] = "transmission-remote " LONG_VERSION_STRING
//|                          "\n"
//|                          "A fast and easy BitTorrent client\n"
//|                          "https://transmissionbt.com/\n"
//|                          "\n"
//|                          "Usage: transmission-remote [host] [options]\n"
//|                          "       transmission-remote [port] [options]\n"
//|                          "       transmission-remote [host:port] [options]\n"
//|                          "       transmission-remote [http(s?)://host:port/transmission/] [options]\n"
//|                          "\n"
//|                          "See the man page for detailed explanations and many examples.";
// [deviation: remote.002] LONG_VERSION_STRING is a runtime byte slice, so the usage text is built by concatenation in a function.
fn Usage() -> Vec<u8> {
    [
        b"transmission-remote ".as_slice(),
        LONG_VERSION_STRING,
        b"\nA fast and easy BitTorrent client\nhttps://transmissionbt.com/\n\nUsage: transmission-remote [host] [options]\n       transmission-remote [port] [options]\n       transmission-remote [host:port] [options]\n       transmission-remote [http(s?)://host:port/transmission/] [options]\n\nSee the man page for detailed explanations and many examples.".as_slice(),
    ]
    .concat()
}
//|
//| struct RemoteConfig
//| {
//|     std::string auth;
// [no-equivalent: field; see struct RemoteConfig below]
//|     std::string filter;
// [no-equivalent: field; see struct RemoteConfig below]
//|     std::string netrc;
// [no-equivalent: field; see struct RemoteConfig below]
//|     std::string session_id;
// [no-equivalent: field; see struct RemoteConfig below]
//|     std::string torrent_ids;
// [no-equivalent: field; see struct RemoteConfig below]
//|     std::string unix_socket_path;
// [no-equivalent: field; see struct RemoteConfig below]
//|
//|     bool debug = false;
// [no-equivalent: field; see struct RemoteConfig below]
//|     bool json = false;
// [no-equivalent: field; see struct RemoteConfig below]
//|     bool use_ssl = false;
// [no-equivalent: field; see struct RemoteConfig below]
//|
//|     api_compat::Style network_style = api_compat::Style::Tr4;
// [no-equivalent: field; see struct RemoteConfig below]
//| };
struct RemoteConfig {
    auth: Vec<u8>,
    filter: Vec<u8>,
    netrc: Vec<u8>,
    session_id: Vec<u8>,
    torrent_ids: Vec<u8>,
    unix_socket_path: Vec<u8>,
    debug: bool,
    json: bool,
    use_ssl: bool,
    network_style: Style,
}
impl Default for RemoteConfig {
    fn default() -> Self {
        Self {
            auth: Vec::new(),
            filter: Vec::new(),
            netrc: Vec::new(),
            session_id: Vec::new(),
            torrent_ids: Vec::new(),
            unix_socket_path: Vec::new(),
            debug: false,
            json: false,
            use_ssl: false,
            network_style: Style::Tr4,
        }
    }
}
//|
//| // --- Display Utilities
//|
//| [[nodiscard]] std::string eta_to_string(int64_t eta)
//| {
fn eta_to_string(eta: i64) -> Vec<u8> {
//|     if (eta < 0)
//|     {
    if eta < 0 {
//|         return "Unknown"s;
        return b"Unknown".to_vec();
//|     }
    }
//|
//|     if (eta < 60)
//|     {
    if eta < 60 {
//|         return fmt::format("{:d} sec", eta);
        // [deviation: remote.008] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} sec", eta);
//|     }
    }
//|
//|     if (eta < (60 * 60))
//|     {
    if eta < (60 * 60) {
//|         return fmt::format("{:d} min", eta / 60);
        // [deviation: remote.009] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} min", eta / 60);
//|     }
    }
//|
//|     if (eta < (60 * 60 * 24))
//|     {
    if eta < (60 * 60 * 24) {
//|         return fmt::format("{:d} hrs", eta / (60 * 60));
        // [deviation: remote.010] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} hrs", eta / (60 * 60));
//|     }
    }
//|
//|     if (eta < (60 * 60 * 24 * 30))
//|     {
    if eta < (60 * 60 * 24 * 30) {
//|         return fmt::format("{:d} days", eta / (60 * 60 * 24));
        // [deviation: remote.011] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} days", eta / (60 * 60 * 24));
//|     }
    }
//|
//|     if (eta < (60 * 60 * 24 * 30 * 12))
//|     {
    if eta < (60 * 60 * 24 * 30 * 12) {
//|         return fmt::format("{:d} months", eta / (60 * 60 * 24 * 30));
        // [deviation: remote.012] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} months", eta / (60 * 60 * 24 * 30));
//|     }
    }
//|
//|     if (eta < (60 * 60 * 24 * 365 * 1000LL)) // up to 999 years
//|     {
    if eta < (60 * 60 * 24 * 365 * 1000) {
//|         return fmt::format("{:d} years", eta / (60 * 60 * 24 * 365));
        // [deviation: remote.013] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} years", eta / (60 * 60 * 24 * 365));
//|     }
    }
//|
//|     return "∞"s;
    return b"\xE2\x88\x9E".to_vec();
//| }
}
//|
//| [[nodiscard]] auto tr_strltime(time_t seconds)
//| {
fn tr_strltime(mut seconds: i64) -> Vec<u8> {
//|     if (seconds < 0)
//|     {
    if seconds < 0 {
//|         seconds = 0;
        seconds = 0;
//|     }
    }
//|
//|     auto const total_seconds = seconds;
    let total_seconds = seconds;
//|     auto const days = seconds / 86400;
    let days = seconds / 86400;
//|     auto const hours = (seconds % 86400) / 3600;
    let hours = (seconds % 86400) / 3600;
//|     auto const minutes = (seconds % 3600) / 60;
    let minutes = (seconds % 3600) / 60;
//|     seconds = (seconds % 3600) % 60;
    seconds = (seconds % 3600) % 60;
//|
//|     auto tmpstr = std::string{};
    let mut tmpstr: Vec<u8> = Vec::new();
//|
//|     auto const hstr = fmt::format("{:d} {:s}", hours, tr_ngettext("hour", "hours", hours));
    // [deviation: remote.014] fmt::format becomes bformat! (libraries.md 5.1)
    let hstr = bformat!("{} {}", hours, shim::B(tr_ngettext!(&b"hour"[..], &b"hours"[..], hours)));
//|     auto const mstr = fmt::format("{:d} {:s}", minutes, tr_ngettext("minute", "minutes", minutes));
    // [deviation: remote.015] fmt::format becomes bformat! (libraries.md 5.1)
    let mstr = bformat!("{} {}", minutes, shim::B(tr_ngettext!(&b"minute"[..], &b"minutes"[..], minutes)));
//|     auto const sstr = fmt::format("{:d} {:s}", seconds, tr_ngettext("seconds", "seconds", seconds));
    // [deviation: remote.016] fmt::format becomes bformat! (libraries.md 5.1)
    let sstr = bformat!("{} {}", seconds, shim::B(tr_ngettext!(&b"seconds"[..], &b"seconds"[..], seconds)));
//|
//|     if (days > 0)
//|     {
    if days > 0 {
//|         auto const dstr = fmt::format("{:d} {:s}", days, tr_ngettext("day", "days", days));
        // [deviation: remote.017] fmt::format becomes bformat! (libraries.md 5.1)
        let dstr = bformat!("{} {}", days, shim::B(tr_ngettext!(&b"day"[..], &b"days"[..], days)));
//|         tmpstr = days >= 4 || hours == 0 ? dstr : fmt::format("{:s}, {:s}", dstr, hstr);
        // [deviation: remote.018] fmt::format becomes bformat! (libraries.md 5.1)
        tmpstr = if days >= 4 || hours == 0 { dstr } else { bformat!("{}, {}", shim::B(&dstr), shim::B(&hstr)) };
//|     }
    }
//|     else if (hours > 0)
//|     {
    else if hours > 0 {
//|         tmpstr = hours >= 4 || minutes == 0 ? hstr : fmt::format("{:s}, {:s}", hstr, mstr);
        // [deviation: remote.019] fmt::format becomes bformat! (libraries.md 5.1)
        tmpstr = if hours >= 4 || minutes == 0 { hstr } else { bformat!("{}, {}", shim::B(&hstr), shim::B(&mstr)) };
//|     }
    }
//|     else if (minutes > 0)
//|     {
    else if minutes > 0 {
//|         tmpstr = minutes >= 4 || seconds == 0 ? mstr : fmt::format("{:s}, {:s}", mstr, sstr);
        // [deviation: remote.020] fmt::format becomes bformat! (libraries.md 5.1)
        tmpstr = if minutes >= 4 || seconds == 0 { mstr } else { bformat!("{}, {}", shim::B(&mstr), shim::B(&sstr)) };
//|     }
    }
//|     else
//|     {
    else {
//|         tmpstr = sstr;
        tmpstr = sstr;
//|     }
    }
//|
//|     auto const totstr = fmt::format("{:d} {:s}", total_seconds, tr_ngettext("seconds", "seconds", total_seconds));
    // [deviation: remote.021] fmt::format becomes bformat! (libraries.md 5.1)
    let totstr = bformat!(
        "{} {}",
        total_seconds,
        shim::B(tr_ngettext!(&b"seconds"[..], &b"seconds"[..], total_seconds))
    );
//|     return fmt::format("{:s} ({:s})", tmpstr, totstr);
    // [deviation: remote.022] fmt::format becomes bformat! (libraries.md 5.1)
    return bformat!("{} ({})", shim::B(&tmpstr), shim::B(&totstr));
//| }
}
//|
//| [[nodiscard]] auto strlpercent(double x)
//| {
fn strlpercent(x: f64) -> Vec<u8> {
//|     return tr_strpercent(x);
    return tr_strpercent(x);
//| }
}
//|
//| [[nodiscard]] auto strlratio2(double ratio)
//| {
fn strlratio2(ratio: f64) -> Vec<u8> {
//|     return tr_strratio(ratio, "None", "Inf");
    return tr_strratio(ratio, b"None", b"Inf");
//| }
}
//|
//| [[nodiscard]] auto strlratio(int64_t numerator, int64_t denominator)
//| {
fn strlratio(numerator: i64, denominator: i64) -> Vec<u8> {
//|     return strlratio2(tr_getRatio(numerator, denominator));
    // [deviation: remote.1617] server-supplied negatives are clamped to 0 before the unsigned ratio (A14-B5)
    return strlratio2(tr_getRatio(numerator.max(0) as u64, denominator.max(0) as u64));
//| }
}
//|
//| [[nodiscard]] auto strlsize(int64_t bytes)
//| {
fn strlsize(bytes: i64) -> Vec<u8> {
//|     if (bytes < 0)
//|     {
    if bytes < 0 {
//|         return "Unknown"s;
        return b"Unknown".to_vec();
//|     }
    }
//|
//|     if (bytes == 0)
//|     {
    if bytes == 0 {
//|         return "None"s;
        return b"None".to_vec();
//|     }
    }
//|
//|     return Storage{ bytes, Storage::Units::Bytes }.to_string();
    return Storage::new__2(bytes as u64, StorageUnits::Bytes).to_string__2();
//| }
}
//|
//| enum
//| {
// [no-equivalent: anonymous enum; enumerators are module-level consts]
//|     ID_NOOP,
const ID_NOOP: c_int = 0;
//|     ID_SESSION,
const ID_SESSION: c_int = 1;
//|     ID_STATS,
const ID_STATS: c_int = 2;
//|     ID_DETAILS,
const ID_DETAILS: c_int = 3;
//|     ID_FILES,
const ID_FILES: c_int = 4;
//|     ID_FILTER,
const ID_FILTER: c_int = 5;
//|     ID_GROUPS,
const ID_GROUPS: c_int = 6;
//|     ID_LIST,
const ID_LIST: c_int = 7;
//|     ID_PEERS,
const ID_PEERS: c_int = 8;
//|     ID_PIECES,
const ID_PIECES: c_int = 9;
//|     ID_PORTTEST,
const ID_PORTTEST: c_int = 10;
//|     ID_TORRENT_ADD,
const ID_TORRENT_ADD: c_int = 11;
//|     ID_TRACKERS,
const ID_TRACKERS: c_int = 12;
//|     ID_BLOCKLIST,
const ID_BLOCKLIST: c_int = 13;
//| };
//|
//| // --- Command-Line Arguments
//|
//| using Arg = tr_option::Arg;
type Arg = tr_option__Arg;
//| auto constexpr Options = std::array<tr_option, 106>{ {
const Options: [tr_option; 106] = [
//|     { 'a', "add", "Add torrent files by filename or URL", "a", Arg::None, nullptr },
    tr_option { val: b'a' as i32, longName: b"add", description: b"Add torrent files by filename or URL", shortName: b"a", arg: Arg::None, argName: b"" },
//|     { 970, "alt-speed", "Use the alternate Limits", "as", Arg::None, nullptr },
    tr_option { val: 970, longName: b"alt-speed", description: b"Use the alternate Limits", shortName: b"as", arg: Arg::None, argName: b"" },
//|     { 971, "no-alt-speed", "Don't use the alternate Limits", "AS", Arg::None, nullptr },
    tr_option { val: 971, longName: b"no-alt-speed", description: b"Don't use the alternate Limits", shortName: b"AS", arg: Arg::None, argName: b"" },
//|     { 972, "alt-speed-downlimit", "max alternate download speed (in " SPEED_K_STR ")", "asd", Arg::Required, "<speed>" },
    tr_option { val: 972, longName: b"alt-speed-downlimit", description: b"max alternate download speed (in kB/s)", shortName: b"asd", arg: Arg::Required, argName: b"<speed>" },
//|     { 973, "alt-speed-uplimit", "max alternate upload speed (in " SPEED_K_STR ")", "asu", Arg::Required, "<speed>" },
    tr_option { val: 973, longName: b"alt-speed-uplimit", description: b"max alternate upload speed (in kB/s)", shortName: b"asu", arg: Arg::Required, argName: b"<speed>" },
//|     { 974, "alt-speed-scheduler", "Use the scheduled on/off times", "asc", Arg::None, nullptr },
    tr_option { val: 974, longName: b"alt-speed-scheduler", description: b"Use the scheduled on/off times", shortName: b"asc", arg: Arg::None, argName: b"" },
//|     { 975, "no-alt-speed-scheduler", "Don't use the scheduled on/off times", "ASC", Arg::None, nullptr },
    tr_option { val: 975, longName: b"no-alt-speed-scheduler", description: b"Don't use the scheduled on/off times", shortName: b"ASC", arg: Arg::None, argName: b"" },
//|     { 976, "alt-speed-time-begin", "Time to start using the alt speed limits (in hhmm)", nullptr, Arg::Required, "<time>" },
    tr_option { val: 976, longName: b"alt-speed-time-begin", description: b"Time to start using the alt speed limits (in hhmm)", shortName: b"", arg: Arg::Required, argName: b"<time>" },
//|     { 977, "alt-speed-time-end", "Time to stop using the alt speed limits (in hhmm)", nullptr, Arg::Required, "<time>" },
    tr_option { val: 977, longName: b"alt-speed-time-end", description: b"Time to stop using the alt speed limits (in hhmm)", shortName: b"", arg: Arg::Required, argName: b"<time>" },
//|     { 978, "alt-speed-days", "Numbers for any/all days of the week - eg. \"1-7\"", nullptr, Arg::Required, "<days>" },
    tr_option { val: 978, longName: b"alt-speed-days", description: b"Numbers for any/all days of the week - eg. \"1-7\"", shortName: b"", arg: Arg::Required, argName: b"<days>" },
//|     { 963, "blocklist-update", "Blocklist update", nullptr, Arg::None, nullptr },
    tr_option { val: 963, longName: b"blocklist-update", description: b"Blocklist update", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 'c', "incomplete-dir", "Where to store new torrents until they're complete", "c", Arg::Required, "<dir>" },
    tr_option { val: b'c' as i32, longName: b"incomplete-dir", description: b"Where to store new torrents until they're complete", shortName: b"c", arg: Arg::Required, argName: b"<dir>" },
//|     { 'C', "no-incomplete-dir", "Don't store incomplete torrents in a different location", "C", Arg::None, nullptr },
    tr_option { val: b'C' as i32, longName: b"no-incomplete-dir", description: b"Don't store incomplete torrents in a different location", shortName: b"C", arg: Arg::None, argName: b"" },
//|     { 'b', "debug", "Print debugging information", "b", Arg::None, nullptr },
    tr_option { val: b'b' as i32, longName: b"debug", description: b"Print debugging information", shortName: b"b", arg: Arg::None, argName: b"" },
//|     { 730, "bandwidth-group", "Set the current torrents' bandwidth group", "bwg", Arg::Required, "<group>" },
    tr_option { val: 730, longName: b"bandwidth-group", description: b"Set the current torrents' bandwidth group", shortName: b"bwg", arg: Arg::Required, argName: b"<group>" },
//|     { 731, "no-bandwidth-group", "Reset the current torrents' bandwidth group", "nwg", Arg::None, nullptr },
    tr_option { val: 731, longName: b"no-bandwidth-group", description: b"Reset the current torrents' bandwidth group", shortName: b"nwg", arg: Arg::None, argName: b"" },
//|     { 732, "list-groups", "Show bandwidth groups with their parameters", "lg", Arg::None, nullptr },
    tr_option { val: 732, longName: b"list-groups", description: b"Show bandwidth groups with their parameters", shortName: b"lg", arg: Arg::None, argName: b"" },
//|     { 'd',
//|       "downlimit",
//|       "Set the max download speed in " SPEED_K_STR " for the current torrent(s) or globally",
//|       "d",
//|       Arg::Required,
//|       "<speed>" },
    tr_option { val: b'd' as i32, longName: b"downlimit", description: b"Set the max download speed in kB/s for the current torrent(s) or globally", shortName: b"d", arg: Arg::Required, argName: b"<speed>" },
//|     { 'D', "no-downlimit", "Disable max download speed for the current torrent(s) or globally", "D", Arg::None, nullptr },
    tr_option { val: b'D' as i32, longName: b"no-downlimit", description: b"Disable max download speed for the current torrent(s) or globally", shortName: b"D", arg: Arg::None, argName: b"" },
//|     { 'e', "cache", "Set the maximum size of the session's memory cache (in " MEM_M_STR ")", "e", Arg::Required, "<size>" },
    tr_option { val: b'e' as i32, longName: b"cache", description: b"Set the maximum size of the session's memory cache (in MiB)", shortName: b"e", arg: Arg::Required, argName: b"<size>" },
//|     { 910, "encryption-required", "Encrypt all peer connections", "er", Arg::None, nullptr },
    tr_option { val: 910, longName: b"encryption-required", description: b"Encrypt all peer connections", shortName: b"er", arg: Arg::None, argName: b"" },
//|     { 911, "encryption-preferred", "Prefer encrypted peer connections", "ep", Arg::None, nullptr },
    tr_option { val: 911, longName: b"encryption-preferred", description: b"Prefer encrypted peer connections", shortName: b"ep", arg: Arg::None, argName: b"" },
//|     { 912, "encryption-tolerated", "Prefer unencrypted peer connections", "et", Arg::None, nullptr },
    tr_option { val: 912, longName: b"encryption-tolerated", description: b"Prefer unencrypted peer connections", shortName: b"et", arg: Arg::None, argName: b"" },
//|     { 850, "exit", "Tell the transmission session to shut down", nullptr, Arg::None, nullptr },
    tr_option { val: 850, longName: b"exit", description: b"Tell the transmission session to shut down", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 940, "files", "List the current torrent(s)' files", "f", Arg::None, nullptr },
    tr_option { val: 940, longName: b"files", description: b"List the current torrent(s)' files", shortName: b"f", arg: Arg::None, argName: b"" },
//|     { 'F', "filter", "Filter the current torrent(s)", "F", Arg::Required, "criterion" },
    tr_option { val: b'F' as i32, longName: b"filter", description: b"Filter the current torrent(s)", shortName: b"F", arg: Arg::Required, argName: b"criterion" },
//|     { 'g', "get", "Mark files for download", "g", Arg::Required, "<files>" },
    tr_option { val: b'g' as i32, longName: b"get", description: b"Mark files for download", shortName: b"g", arg: Arg::Required, argName: b"<files>" },
//|     { 'G', "no-get", "Mark files for not downloading", "G", Arg::Required, "<files>" },
    tr_option { val: b'G' as i32, longName: b"no-get", description: b"Mark files for not downloading", shortName: b"G", arg: Arg::Required, argName: b"<files>" },
//|     { 'i', "info", "Show the current torrent(s)' details", "i", Arg::None, nullptr },
    tr_option { val: b'i' as i32, longName: b"info", description: b"Show the current torrent(s)' details", shortName: b"i", arg: Arg::None, argName: b"" },
//|     { 944, "print-ids", "Print the current torrent(s)' ids", "ids", Arg::None, nullptr },
    tr_option { val: 944, longName: b"print-ids", description: b"Print the current torrent(s)' ids", shortName: b"ids", arg: Arg::None, argName: b"" },
//|     { 940, "info-files", "List the current torrent(s)' files", "if", Arg::None, nullptr },
    tr_option { val: 940, longName: b"info-files", description: b"List the current torrent(s)' files", shortName: b"if", arg: Arg::None, argName: b"" },
//|     { 941, "info-peers", "List the current torrent(s)' peers", "ip", Arg::None, nullptr },
    tr_option { val: 941, longName: b"info-peers", description: b"List the current torrent(s)' peers", shortName: b"ip", arg: Arg::None, argName: b"" },
//|     { 942, "info-pieces", "List the current torrent(s)' pieces", "ic", Arg::None, nullptr },
    tr_option { val: 942, longName: b"info-pieces", description: b"List the current torrent(s)' pieces", shortName: b"ic", arg: Arg::None, argName: b"" },
//|     { 943, "info-trackers", "List the current torrent(s)' trackers", "it", Arg::None, nullptr },
    tr_option { val: 943, longName: b"info-trackers", description: b"List the current torrent(s)' trackers", shortName: b"it", arg: Arg::None, argName: b"" },
//|     { 'j', "json", "Return RPC response as a JSON string if the request was not a notification", "j", Arg::None, nullptr },
    tr_option { val: b'j' as i32, longName: b"json", description: b"Return RPC response as a JSON string if the request was not a notification", shortName: b"j", arg: Arg::None, argName: b"" },
//|     { 920, "session-info", "Show the session's details", "si", Arg::None, nullptr },
    tr_option { val: 920, longName: b"session-info", description: b"Show the session's details", shortName: b"si", arg: Arg::None, argName: b"" },
//|     { 921, "session-stats", "Show the session's statistics", "st", Arg::None, nullptr },
    tr_option { val: 921, longName: b"session-stats", description: b"Show the session's statistics", shortName: b"st", arg: Arg::None, argName: b"" },
//|     { 'l', "list", "List all torrents", "l", Arg::None, nullptr },
    tr_option { val: b'l' as i32, longName: b"list", description: b"List all torrents", shortName: b"l", arg: Arg::None, argName: b"" },
//|     { 'L', "labels", "Set the current torrents' labels", "L", Arg::Required, "<label[,label...]>" },
    tr_option { val: b'L' as i32, longName: b"labels", description: b"Set the current torrents' labels", shortName: b"L", arg: Arg::Required, argName: b"<label[,label...]>" },
//|     { 960, "move", "Move current torrent's data to a new folder", nullptr, Arg::Required, "<path>" },
    tr_option { val: 960, longName: b"move", description: b"Move current torrent's data to a new folder", shortName: b"", arg: Arg::Required, argName: b"<path>" },
//|     { 968, "unix-socket", "Use a Unix domain socket", nullptr, Arg::Required, "<path>" },
    tr_option { val: 968, longName: b"unix-socket", description: b"Use a Unix domain socket", shortName: b"", arg: Arg::Required, argName: b"<path>" },
//|     { 961, "find", "Tell Transmission where to find a torrent's data", nullptr, Arg::Required, "<path>" },
    tr_option { val: 961, longName: b"find", description: b"Tell Transmission where to find a torrent's data", shortName: b"", arg: Arg::Required, argName: b"<path>" },
//|     { 964, "rename", "Rename torrents root folder or a file", nullptr, Arg::Required, "<name>" },
    tr_option { val: 964, longName: b"rename", description: b"Rename torrents root folder or a file", shortName: b"", arg: Arg::Required, argName: b"<name>" },
//|     { 965, "path", "Provide path for rename functions", nullptr, Arg::Required, "<path>" },
    tr_option { val: 965, longName: b"path", description: b"Provide path for rename functions", shortName: b"", arg: Arg::Required, argName: b"<path>" },
//|     { 'm', "portmap", "Enable portmapping via NAT-PMP or UPnP", "m", Arg::None, nullptr },
    tr_option { val: b'm' as i32, longName: b"portmap", description: b"Enable portmapping via NAT-PMP or UPnP", shortName: b"m", arg: Arg::None, argName: b"" },
//|     { 'M', "no-portmap", "Disable portmapping", "M", Arg::None, nullptr },
    tr_option { val: b'M' as i32, longName: b"no-portmap", description: b"Disable portmapping", shortName: b"M", arg: Arg::None, argName: b"" },
//|     { 'n', "auth", "Set username and password", "n", Arg::Required, "<user:pw>" },
    tr_option { val: b'n' as i32, longName: b"auth", description: b"Set username and password", shortName: b"n", arg: Arg::Required, argName: b"<user:pw>" },
//|     { 810, "authenv", "Set authentication info from the TR_AUTH environment variable (user:pw)", "ne", Arg::None, nullptr },
    tr_option { val: 810, longName: b"authenv", description: b"Set authentication info from the TR_AUTH environment variable (user:pw)", shortName: b"ne", arg: Arg::None, argName: b"" },
//|     { 'N', "netrc", "Set authentication info from a .netrc file", "N", Arg::Required, "<file>" },
    tr_option { val: b'N' as i32, longName: b"netrc", description: b"Set authentication info from a .netrc file", shortName: b"N", arg: Arg::Required, argName: b"<file>" },
//|     { 820, "ssl", "Use SSL when talking to daemon", nullptr, Arg::None, nullptr },
    tr_option { val: 820, longName: b"ssl", description: b"Use SSL when talking to daemon", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 'o', "dht", "Enable distributed hash tables (DHT)", "o", Arg::None, nullptr },
    tr_option { val: b'o' as i32, longName: b"dht", description: b"Enable distributed hash tables (DHT)", shortName: b"o", arg: Arg::None, argName: b"" },
//|     { 'O', "no-dht", "Disable distributed hash tables (DHT)", "O", Arg::None, nullptr },
    tr_option { val: b'O' as i32, longName: b"no-dht", description: b"Disable distributed hash tables (DHT)", shortName: b"O", arg: Arg::None, argName: b"" },
//|     { 'p', "port", "Port for incoming peers (Default: " TR_DEFAULT_PEER_PORT_STR ")", "p", Arg::Required, "<port>" },
    tr_option { val: b'p' as i32, longName: b"port", description: b"Port for incoming peers (Default: 51413)", shortName: b"p", arg: Arg::Required, argName: b"<port>" },
//|     { 962, "port-test", "Port testing", "pt", Arg::None, nullptr },
    tr_option { val: 962, longName: b"port-test", description: b"Port testing", shortName: b"pt", arg: Arg::None, argName: b"" },
//|     { 'P', "random-port", "Random port for incoming peers", "P", Arg::None, nullptr },
    tr_option { val: b'P' as i32, longName: b"random-port", description: b"Random port for incoming peers", shortName: b"P", arg: Arg::None, argName: b"" },
//|     { 900, "priority-high", "Try to download these file(s) first", "ph", Arg::Required, "<files>" },
    tr_option { val: 900, longName: b"priority-high", description: b"Try to download these file(s) first", shortName: b"ph", arg: Arg::Required, argName: b"<files>" },
//|     { 901, "priority-normal", "Try to download these file(s) normally", "pn", Arg::Required, "<files>" },
    tr_option { val: 901, longName: b"priority-normal", description: b"Try to download these file(s) normally", shortName: b"pn", arg: Arg::Required, argName: b"<files>" },
//|     { 902, "priority-low", "Try to download these file(s) last", "pl", Arg::Required, "<files>" },
    tr_option { val: 902, longName: b"priority-low", description: b"Try to download these file(s) last", shortName: b"pl", arg: Arg::Required, argName: b"<files>" },
//|     { 700, "bandwidth-high", "Give this torrent first chance at available bandwidth", "Bh", Arg::None, nullptr },
    tr_option { val: 700, longName: b"bandwidth-high", description: b"Give this torrent first chance at available bandwidth", shortName: b"Bh", arg: Arg::None, argName: b"" },
//|     { 701, "bandwidth-normal", "Give this torrent bandwidth left over by high priority torrents", "Bn", Arg::None, nullptr },
    tr_option { val: 701, longName: b"bandwidth-normal", description: b"Give this torrent bandwidth left over by high priority torrents", shortName: b"Bn", arg: Arg::None, argName: b"" },
//|     { 702,
//|       "bandwidth-low",
//|       "Give this torrent bandwidth left over by high and normal priority torrents",
//|       "Bl",
//|       Arg::None,
//|       nullptr },
    tr_option { val: 702, longName: b"bandwidth-low", description: b"Give this torrent bandwidth left over by high and normal priority torrents", shortName: b"Bl", arg: Arg::None, argName: b"" },
//|     { 600, "reannounce", "Reannounce the current torrent(s)", nullptr, Arg::None, nullptr },
    tr_option { val: 600, longName: b"reannounce", description: b"Reannounce the current torrent(s)", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 'r', "remove", "Remove the current torrent(s)", "r", Arg::None, nullptr },
    tr_option { val: b'r' as i32, longName: b"remove", description: b"Remove the current torrent(s)", shortName: b"r", arg: Arg::None, argName: b"" },
//|     { 930, "peers", "Set the maximum number of peers for the current torrent(s) or globally", "pr", Arg::Required, "<max>" },
    tr_option { val: 930, longName: b"peers", description: b"Set the maximum number of peers for the current torrent(s) or globally", shortName: b"pr", arg: Arg::Required, argName: b"<max>" },
//|     { 840, "remove-and-delete", "Remove the current torrent(s) and delete local data", "rad", Arg::None, nullptr },
    tr_option { val: 840, longName: b"remove-and-delete", description: b"Remove the current torrent(s) and delete local data", shortName: b"rad", arg: Arg::None, argName: b"" },
//|     { 800, "torrent-done-script", "A script to run when a torrent finishes downloading", nullptr, Arg::Required, "<file>" },
    tr_option { val: 800, longName: b"torrent-done-script", description: b"A script to run when a torrent finishes downloading", shortName: b"", arg: Arg::Required, argName: b"<file>" },
//|     { 801, "no-torrent-done-script", "Don't run the done-downloading script", nullptr, Arg::None, nullptr },
    tr_option { val: 801, longName: b"no-torrent-done-script", description: b"Don't run the done-downloading script", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 802, "torrent-done-seeding-script", "A script to run when a torrent finishes seeding", nullptr, Arg::Required, "<file>" },
    tr_option { val: 802, longName: b"torrent-done-seeding-script", description: b"A script to run when a torrent finishes seeding", shortName: b"", arg: Arg::Required, argName: b"<file>" },
//|     { 803, "no-torrent-done-seeding-script", "Don't run the done-seeding script", nullptr, Arg::None, nullptr },
    tr_option { val: 803, longName: b"no-torrent-done-seeding-script", description: b"Don't run the done-seeding script", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 950, "seedratio", "Let the current torrent(s) seed until a specific ratio", "sr", Arg::Required, "ratio" },
    tr_option { val: 950, longName: b"seedratio", description: b"Let the current torrent(s) seed until a specific ratio", shortName: b"sr", arg: Arg::Required, argName: b"ratio" },
//|     { 951, "seedratio-default", "Let the current torrent(s) use the global seedratio settings", "srd", Arg::None, nullptr },
    tr_option { val: 951, longName: b"seedratio-default", description: b"Let the current torrent(s) use the global seedratio settings", shortName: b"srd", arg: Arg::None, argName: b"" },
//|     { 952, "no-seedratio", "Let the current torrent(s) seed regardless of ratio", "SR", Arg::None, nullptr },
    tr_option { val: 952, longName: b"no-seedratio", description: b"Let the current torrent(s) seed regardless of ratio", shortName: b"SR", arg: Arg::None, argName: b"" },
//|     { 953,
//|       "global-seedratio",
//|       "All torrents, unless overridden by a per-torrent setting, should seed until a specific ratio",
//|       "gsr",
//|       Arg::Required,
//|       "ratio" },
    tr_option { val: 953, longName: b"global-seedratio", description: b"All torrents, unless overridden by a per-torrent setting, should seed until a specific ratio", shortName: b"gsr", arg: Arg::Required, argName: b"ratio" },
//|     { 954,
//|       "no-global-seedratio",
//|       "All torrents, unless overridden by a per-torrent setting, should seed regardless of ratio",
//|       "GSR",
//|       Arg::None,
//|       nullptr },
    tr_option { val: 954, longName: b"no-global-seedratio", description: b"All torrents, unless overridden by a per-torrent setting, should seed regardless of ratio", shortName: b"GSR", arg: Arg::None, argName: b"" },
//|     { 955,
//|       "idle-seeding-limit",
//|       "Let the current torrent(s) seed until a specific amount idle time",
//|       "isl",
//|       Arg::Required,
//|       "<minutes>" },
    tr_option { val: 955, longName: b"idle-seeding-limit", description: b"Let the current torrent(s) seed until a specific amount idle time", shortName: b"isl", arg: Arg::Required, argName: b"<minutes>" },
//|     { 956,
//|       "default-idle-seeding-limit",
//|       "Let the current torrent(s) use the default idle seeding settings",
//|       "isld",
//|       Arg::None,
//|       nullptr },
    tr_option { val: 956, longName: b"default-idle-seeding-limit", description: b"Let the current torrent(s) use the default idle seeding settings", shortName: b"isld", arg: Arg::None, argName: b"" },
//|     { 957, "no-idle-seeding-limit", "Let the current torrent(s) seed regardless of idle time", "ISL", Arg::None, nullptr },
    tr_option { val: 957, longName: b"no-idle-seeding-limit", description: b"Let the current torrent(s) seed regardless of idle time", shortName: b"ISL", arg: Arg::None, argName: b"" },
//|     { 958,
//|       "global-idle-seeding-limit",
//|       "All torrents, unless overridden by a per-torrent setting, should seed until a specific amount of idle time",
//|       "gisl",
//|       Arg::Required,
//|       "<minutes>" },
    tr_option { val: 958, longName: b"global-idle-seeding-limit", description: b"All torrents, unless overridden by a per-torrent setting, should seed until a specific amount of idle time", shortName: b"gisl", arg: Arg::Required, argName: b"<minutes>" },
//|     { 959,
//|       "no-global-idle-seeding-limit",
//|       "All torrents, unless overridden by a per-torrent setting, should seed regardless of idle time",
//|       "GISL",
//|       Arg::None,
//|       nullptr },
    tr_option { val: 959, longName: b"no-global-idle-seeding-limit", description: b"All torrents, unless overridden by a per-torrent setting, should seed regardless of idle time", shortName: b"GISL", arg: Arg::None, argName: b"" },
//|     { 710, "tracker-add", "Add a tracker to a torrent", "td", Arg::Required, "<tracker>" },
    tr_option { val: 710, longName: b"tracker-add", description: b"Add a tracker to a torrent", shortName: b"td", arg: Arg::Required, argName: b"<tracker>" },
//|     { 712, "tracker-remove", "Remove a tracker from a torrent", "tr", Arg::Required, "<trackerId>" },
    tr_option { val: 712, longName: b"tracker-remove", description: b"Remove a tracker from a torrent", shortName: b"tr", arg: Arg::Required, argName: b"<trackerId>" },
//|     { 's', "start", "Start the current torrent(s)", "s", Arg::None, nullptr },
    tr_option { val: b's' as i32, longName: b"start", description: b"Start the current torrent(s)", shortName: b"s", arg: Arg::None, argName: b"" },
//|     { 'S', "stop", "Stop the current torrent(s)", "S", Arg::None, nullptr },
    tr_option { val: b'S' as i32, longName: b"stop", description: b"Stop the current torrent(s)", shortName: b"S", arg: Arg::None, argName: b"" },
//|     { 't', "torrent", "Set the current torrent(s)", "t", Arg::Required, "<torrent>" },
    tr_option { val: b't' as i32, longName: b"torrent", description: b"Set the current torrent(s)", shortName: b"t", arg: Arg::Required, argName: b"<torrent>" },
//|     { 990, "start-paused", "Start added torrents paused", nullptr, Arg::None, nullptr },
    tr_option { val: 990, longName: b"start-paused", description: b"Start added torrents paused", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 991, "no-start-paused", "Start added torrents unpaused", nullptr, Arg::None, nullptr },
    tr_option { val: 991, longName: b"no-start-paused", description: b"Start added torrents unpaused", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 992, "trash-torrent", "Delete torrents after adding", nullptr, Arg::None, nullptr },
    tr_option { val: 992, longName: b"trash-torrent", description: b"Delete torrents after adding", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 993, "no-trash-torrent", "Do not delete torrents after adding", nullptr, Arg::None, nullptr },
    tr_option { val: 993, longName: b"no-trash-torrent", description: b"Do not delete torrents after adding", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 994,
//|       "sequential-download",
//|       "Download the torrent sequentially, starting from <piece> or 0",
//|       "seq",
//|       Arg::Optional,
//|       "<piece>" },
    tr_option { val: 994, longName: b"sequential-download", description: b"Download the torrent sequentially, starting from <piece> or 0", shortName: b"seq", arg: Arg::Optional, argName: b"<piece>" },
//|     { 995, "no-sequential-download", "Download the torrent normally", "SEQ", Arg::None, nullptr },
    tr_option { val: 995, longName: b"no-sequential-download", description: b"Download the torrent normally", shortName: b"SEQ", arg: Arg::None, argName: b"" },
//|     { 984, "honor-session", "Make the current torrent(s) honor the session limits", "hl", Arg::None, nullptr },
    tr_option { val: 984, longName: b"honor-session", description: b"Make the current torrent(s) honor the session limits", shortName: b"hl", arg: Arg::None, argName: b"" },
//|     { 985, "no-honor-session", "Make the current torrent(s) not honor the session limits", "HL", Arg::None, nullptr },
    tr_option { val: 985, longName: b"no-honor-session", description: b"Make the current torrent(s) not honor the session limits", shortName: b"HL", arg: Arg::None, argName: b"" },
//|     { 'u',
//|       "uplimit",
//|       "Set the max upload speed in " SPEED_K_STR " for the current torrent(s) or globally",
//|       "u",
//|       Arg::Required,
//|       "<speed>" },
    tr_option { val: b'u' as i32, longName: b"uplimit", description: b"Set the max upload speed in kB/s for the current torrent(s) or globally", shortName: b"u", arg: Arg::Required, argName: b"<speed>" },
//|     { 'U', "no-uplimit", "Disable max upload speed for the current torrent(s) or globally", "U", Arg::None, nullptr },
    tr_option { val: b'U' as i32, longName: b"no-uplimit", description: b"Disable max upload speed for the current torrent(s) or globally", shortName: b"U", arg: Arg::None, argName: b"" },
//|     { 830,
//|       "preferred-transports",
//|       "Comma-separated list specifying preference of transport protocols",
//|       nullptr,
//|       Arg::Required,
//|       "<protocol(s)>" },
    tr_option { val: 830, longName: b"preferred-transports", description: b"Comma-separated list specifying preference of transport protocols", shortName: b"", arg: Arg::Required, argName: b"<protocol(s)>" },
//|     { 831, "utp", "*DEPRECATED* Enable µTP for peer connections", nullptr, Arg::None, nullptr },
    tr_option { val: 831, longName: b"utp", description: b"*DEPRECATED* Enable \xc2\xb5TP for peer connections", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 832, "no-utp", "*DEPRECATED* Disable µTP for peer connections", nullptr, Arg::None, nullptr },
    tr_option { val: 832, longName: b"no-utp", description: b"*DEPRECATED* Disable \xc2\xb5TP for peer connections", shortName: b"", arg: Arg::None, argName: b"" },
//|     { 'v', "verify", "Verify the current torrent(s)", "v", Arg::None, nullptr },
    tr_option { val: b'v' as i32, longName: b"verify", description: b"Verify the current torrent(s)", shortName: b"v", arg: Arg::None, argName: b"" },
//|     { 'V', "version", "Show version number and exit", "V", Arg::None, nullptr },
    tr_option { val: b'V' as i32, longName: b"version", description: b"Show version number and exit", shortName: b"V", arg: Arg::None, argName: b"" },
//|     { 'w',
//|       "download-dir",
//|       "When used in conjunction with --add, set the new torrent's download folder. "
//|       "Otherwise, set the default download folder",
//|       "w",
//|       Arg::Required,
//|       "<path>" },
    tr_option { val: b'w' as i32, longName: b"download-dir", description: b"When used in conjunction with --add, set the new torrent's download folder. Otherwise, set the default download folder", shortName: b"w", arg: Arg::Required, argName: b"<path>" },
//|     { 'x', "pex", "Enable peer exchange (PEX)", "x", Arg::None, nullptr },
    tr_option { val: b'x' as i32, longName: b"pex", description: b"Enable peer exchange (PEX)", shortName: b"x", arg: Arg::None, argName: b"" },
//|     { 'X', "no-pex", "Disable peer exchange (PEX)", "X", Arg::None, nullptr },
    tr_option { val: b'X' as i32, longName: b"no-pex", description: b"Disable peer exchange (PEX)", shortName: b"X", arg: Arg::None, argName: b"" },
//|     { 'y', "lpd", "Enable local peer discovery (LPD)", "y", Arg::None, nullptr },
    tr_option { val: b'y' as i32, longName: b"lpd", description: b"Enable local peer discovery (LPD)", shortName: b"y", arg: Arg::None, argName: b"" },
//|     { 'Y', "no-lpd", "Disable local peer discovery (LPD)", "Y", Arg::None, nullptr },
    tr_option { val: b'Y' as i32, longName: b"no-lpd", description: b"Disable local peer discovery (LPD)", shortName: b"Y", arg: Arg::None, argName: b"" },
//|     { 941, "peer-info", "List the current torrent(s)' peers", "pi", Arg::None, nullptr },
    tr_option { val: 941, longName: b"peer-info", description: b"List the current torrent(s)' peers", shortName: b"pi", arg: Arg::None, argName: b"" },
//|     { 0, nullptr, nullptr, nullptr, Arg::None, nullptr },
    tr_option { val: 0, longName: b"", description: b"", shortName: b"", arg: Arg::None, argName: b"" },
//| } };
];
//| static_assert(Options[std::size(Options) - 2].val != 0);
const _: () = assert!(Options[Options.len().wrapping_sub(2)].val != 0);
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void show_usage()
//| {
fn show_usage() {
//|     tr_getopt_usage(MyName, Usage, std::data(Options));
    tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), shim::strings::c_str(&Usage()).to_bytes(), &Options);
//| }
}
//|
//| [[nodiscard]] auto numarg(std::string_view arg)
//| {
fn numarg(arg: &[u8]) -> i64 {
//|     auto remainder = std::string_view{};
    let mut remainder: &[u8] = b"";
//|     auto const num = tr_num_parse<int64_t>(arg, &remainder);
    let num = tr_num_parse::<i64>(arg, Some(&mut remainder), 10);
//|     if (!num || !std::empty(remainder))
//|     {
    if num.is_none() || !remainder.is_empty() {
//|         fmt::print(stderr, "Not a number: '{:s}'\n", arg);
        // [deviation: remote.050] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("Not a number: '{}'\n", shim::B(arg));
//|         show_usage();
        show_usage();
//|         exit(EXIT_FAILURE);
        // [deviation: remote.051] exit(EXIT_FAILURE) becomes std::process::exit(libc::EXIT_FAILURE), as in show.rs
        std::process::exit(libc::EXIT_FAILURE);
//|     }
    }
//|
//|     return *num;
    return num.unwrap();
//| }
}
//|
//| enum
//| {
// [no-equivalent: anonymous enum; enumerators are module-level consts]
//|     MODE_META_COMMAND = 0,
const MODE_META_COMMAND: c_int = 0;
//|     MODE_TORRENT_ACTION = 1 << 0,
const MODE_TORRENT_ACTION: c_int = 1 << 0;
//|     MODE_TORRENT_ADD = 1 << 1,
const MODE_TORRENT_ADD: c_int = 1 << 1;
//|     MODE_TORRENT_GET = 1 << 2,
const MODE_TORRENT_GET: c_int = 1 << 2;
//|     MODE_TORRENT_REMOVE = 1 << 3,
const MODE_TORRENT_REMOVE: c_int = 1 << 3;
//|     MODE_TORRENT_SET = 1 << 4,
const MODE_TORRENT_SET: c_int = 1 << 4;
//|     MODE_TORRENT_START_STOP = 1 << 5,
const MODE_TORRENT_START_STOP: c_int = 1 << 5;
//|     MODE_SESSION_SET = 1 << 6
const MODE_SESSION_SET: c_int = 1 << 6;
//| };
//|
//| [[nodiscard]] int get_opt_mode(int val)
//| {
fn get_opt_mode(val: c_int) -> c_int {
//|     switch (val)
//|     {
    match val {
//|     case TR_OPT_ERR:
        // [deviation: remote.052] TR_OPT_ERR and TR_OPT_UNK are i8 constants; the c_int switch uses their literal values as patterns (never guard arms)
        -1 /* TR_OPT_ERR */
//|     case TR_OPT_UNK:
        | -2 /* TR_OPT_UNK */
//|     case 'a': /* add torrent */
        | 97 /* 'a' */
//|     case 'b': /* debug */
        | 98 /* 'b' */
//|     case 'n': /* auth */
        | 110 /* 'n' */
//|     case 968: /* Unix domain socket */
        | 968
//|     case 'j': /* JSON */
        | 106 /* 'j' */
//|     case 810: /* authenv */
        | 810
//|     case 'N': /* netrc */
        | 78 /* 'N' */
//|     case 820: /* UseSSL */
        | 820
//|     case 't': /* set current torrent */
        | 116 /* 't' */
//|     case 'V': /* show version number */
        | 86 /* 'V' */
//|     case 944: /* print selected torrents' ids */
        | 944
//|         return MODE_META_COMMAND;
        => return MODE_META_COMMAND,
//|
//|     case 'c': /* incomplete-dir */
        99 /* 'c' */
//|     case 'C': /* no-incomplete-dir */
        | 67 /* 'C' */
//|     case 'e': /* cache */
        | 101 /* 'e' */
//|     case 'm': /* portmap */
        | 109 /* 'm' */
//|     case 'M': /* no-portmap */
        | 77 /* 'M' */
//|     case 'o': /* dht */
        | 111 /* 'o' */
//|     case 'O': /* no-dht */
        | 79 /* 'O' */
//|     case 'p': /* incoming peer port */
        | 112 /* 'p' */
//|     case 'P': /* random incoming peer port */
        | 80 /* 'P' */
//|     case 'x': /* pex */
        | 120 /* 'x' */
//|     case 'X': /* no-pex */
        | 88 /* 'X' */
//|     case 'y': /* lpd */
        | 121 /* 'y' */
//|     case 'Y': /* no-lpd */
        | 89 /* 'Y' */
//|     case 800: /* torrent-done-script */
        | 800
//|     case 801: /* no-torrent-done-script */
        | 801
//|     case 802: /* torrent-done-seeding-script */
        | 802
//|     case 803: /* no-torrent-done-seeding-script */
        | 803
//|     case 830: /* preferred-transports */
        | 830
//|     case 831: /* utp */
        | 831
//|     case 832: /* no-utp */
        | 832
//|     case 970: /* alt-speed */
        | 970
//|     case 971: /* no-alt-speed */
        | 971
//|     case 972: /* alt-speed-downlimit */
        | 972
//|     case 973: /* alt-speed-uplimit */
        | 973
//|     case 974: /* alt-speed-scheduler */
        | 974
//|     case 975: /* no-alt-speed-scheduler */
        | 975
//|     case 976: /* alt-speed-time-begin */
        | 976
//|     case 977: /* alt-speed-time-end */
        | 977
//|     case 978: /* alt-speed-days */
        | 978
//|     case 910: /* encryption-required */
        | 910
//|     case 911: /* encryption-preferred */
        | 911
//|     case 912: /* encryption-tolerated */
        | 912
//|     case 953: /* global-seedratio */
        | 953
//|     case 954: /* no-global-seedratio */
        | 954
//|     case 958: /* global-idle-seeding-limit */
        | 958
//|     case 959: /* no-global-idle-seeding-limit */
        | 959
//|     case 990: /* start-paused */
        | 990
//|     case 991: /* no-start-paused */
        | 991
//|     case 992: /* trash-torrent */
        | 992
//|     case 993: /* no-trash-torrent */
        | 993
//|         return MODE_SESSION_SET;
        => return MODE_SESSION_SET,
//|
//|     case 712: /* tracker-remove */
        712
//|     case 950: /* seedratio */
        | 950
//|     case 951: /* seedratio-default */
        | 951
//|     case 952: /* no-seedratio */
        | 952
//|     case 955: /* idle-seeding-limit */
        | 955
//|     case 956: /* default-idle-seeding-limit */
        | 956
//|     case 957: /* no-idle-seeding-limit*/
        | 957
//|     case 984: /* honor-session */
        | 984
//|     case 985: /* no-honor-session */
        | 985
//|         return MODE_TORRENT_SET;
        => return MODE_TORRENT_SET,
//|
//|     case 'g': /* get */
        | 103 /* 'g' */
//|     case 'G': /* no-get */
        | 71 /* 'G' */
//|     case 'L': /* labels */
        | 76 /* 'L' */
//|     case 700: /* torrent priority-high */
        | 700
//|     case 701: /* torrent priority-normal */
        | 701
//|     case 702: /* torrent priority-low */
        | 702
//|     case 710: /* tracker-add */
        | 710
//|     case 900: /* file priority-high */
        | 900
//|     case 901: /* file priority-normal */
        | 901
//|     case 902: /* file priority-low */
        | 902
//|     case 730: /* set bandwidth group */
        | 730
//|     case 731: /* reset bandwidth group */
        | 731
//|         return MODE_TORRENT_SET | MODE_TORRENT_ADD;
        => return MODE_TORRENT_SET | MODE_TORRENT_ADD,
//|
//|     case 'i': /* info */
        105 /* 'i' */
//|     case 'l': /* list all torrents */
        | 108 /* 'l' */
//|     case 940: /* info-files */
        | 940
//|     case 941: /* info-peer */
        | 941
//|     case 942: /* info-pieces */
        | 942
//|     case 943: /* info-tracker */
        | 943
//|     case 'F': /* filter torrents */
        | 70 /* 'F' */
//|         return MODE_TORRENT_GET;
        => return MODE_TORRENT_GET,
//|
//|     case 'd': /* download speed limit */
        100 /* 'd' */
//|     case 'D': /* no download speed limit */
        | 68 /* 'D' */
//|     case 'u': /* upload speed limit */
        | 117 /* 'u' */
//|     case 'U': /* no upload speed limit */
        | 85 /* 'U' */
//|     case 930: /* peers */
        | 930
//|         return MODE_SESSION_SET | MODE_TORRENT_SET;
        => return MODE_SESSION_SET | MODE_TORRENT_SET,
//|
//|     case 994: /* sequential-download */
        994
//|     case 995: /* no-sequential-download */
        | 995
//|         return MODE_SESSION_SET | MODE_TORRENT_SET | MODE_TORRENT_ADD;
        => return MODE_SESSION_SET | MODE_TORRENT_SET | MODE_TORRENT_ADD,
//|
//|     case 'r': /* remove */
        114 /* 'r' */
//|     case 840: /* remove and delete */
        | 840
//|         return MODE_TORRENT_REMOVE;
        => return MODE_TORRENT_REMOVE,
//|
//|     case 's': /* start */
        115 /* 's' */
//|     case 'S': /* stop */
        | 83 /* 'S' */
//|         return MODE_TORRENT_START_STOP;
        => return MODE_TORRENT_START_STOP,
//|
//|     case 'v': /* verify */
        118 /* 'v' */
//|     case 600: /* reannounce */
        | 600
//|         return MODE_TORRENT_ACTION;
        => return MODE_TORRENT_ACTION,
//|
//|     case 'w': /* download-dir */
        119 /* 'w' */
//|     case 850: /* session-close */
        | 850
//|     case 732: /* List groups */
        | 732
//|     case 920: /* session-info */
        | 920
//|     case 921: /* session-stats */
        | 921
//|     case 960: /* move */
        | 960
//|     case 961: /* find */
        | 961
//|     case 962: /* port-test */
        | 962
//|     case 963: /* blocklist-update */
        | 963
//|     case 964: /* rename */
        | 964
//|     case 965: /* path */
        | 965
//|         return -1;
        => return -1,
//|
//|     default:
        _ => {
//|         fmt::print(stderr, "unrecognized argument {:d}\n", val);
            // [deviation: remote.053] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
            beprint!("unrecognized argument {}\n", val);
//|         TR_ASSERT_MSG(false, "unrecognized argument");
            TR_ASSERT_MSG!(false, b"unrecognized argument");
//|         return -2;
            return -2;
        }
//|     }
    }
//| }
}
//|
//| [[nodiscard]] std::string get_encoded_metainfo(char const* filename)
//| {
fn get_encoded_metainfo(filename: *const c_char) -> Vec<u8> {
//|     if (auto contents = std::vector<char>{}; tr_sys_path_exists(filename) && tr_file_read(filename, contents))
//|     {
    {
        let mut contents: Vec<u8> = Vec::new();
        // SAFETY: filename is the NUL-terminated option argument getopt hands out (or null, which cstr_to_sv maps to the empty view); it outlives this call.
        if tr_sys_path_exists(filename, None) && tr_file_read(unsafe { shim::cstr_to_sv(filename) }, &mut contents, None) {
//|         return tr_base64_encode({ std::data(contents), std::size(contents) });
            return tr_base64_encode(&contents);
//|     }
        }
    }
//|
//|     return {};
    return Vec::new();
//| }
}
//|
//| /**
//|  * - values that are all-digits are numbers
//|  * - values that are all-digits or commas are number lists
//|  * - anything else is a string
//|  */
//| [[nodiscard]] tr_variant rpc_parse_list_str(std::string_view str)
//| {
fn rpc_parse_list_str(str: &[u8]) -> tr_variant {
//|     auto const values = tr_num_parse_range(str);
    // [deviation: remote.1623] BUG-44 (A12-B7): capped expansion; a malformed list is reported and sent as a string
    let values = tr_num_parse_range(str, RangeMax);
//|     auto const n_values = std::size(values);
    let n_values = values.len();
//|
//|     if (n_values == 0)
//|     {
    if n_values == 0 {
        beprint!("Invalid range: '{}'\n", shim::B(str));
//|         return { str };
        return tr_variant::new__2(str);
//|     }
    }
//|
//|     if (n_values == 1)
//|     {
    if n_values == 1 {
//|         return { values[0] };
        return tr_variant::new__2(values[0]);
//|     }
    }
//|
//|     auto num_vec = tr_variant::Vector{};
    let mut num_vec: tr_variant__Vector = Vec::new();
//|     num_vec.resize(n_values);
    num_vec.resize_with(n_values, tr_variant::new);
//|     std::copy_n(std::cbegin(values), n_values, std::begin(num_vec));
    // [deviation: remote.650] shim::copy_n needs an OutputIt<i32>, and no shim iterator assigns an int into a tr_variant element (tr_variant::operator=(int)); this local output iterator does that assignment.
    struct VariantOut(*mut tr_variant);
    impl shim::OutputIt<i32> for VariantOut {
        // SAFETY: this implements the unsafe trait method shim::OutputIt::put; its contract (self.0 valid for one write and advancing it stays within the same allocation) is the one the caller below guarantees.
        unsafe fn put(&mut self, value: i32) {
            // SAFETY: the caller of copy_n guarantees self.0 points at an initialised tr_variant inside the destination vector's allocation.
            *self.0 = tr_variant::new__2(value);
            self.0 = self.0.add(1);
        }
    }
    // SAFETY: num_vec was resized to n_values just above, and copy_n writes exactly n_values elements, so every write stays inside its allocation.
    unsafe { shim::copy_n(&values[..], n_values, VariantOut(num_vec.as_mut_ptr())) };
//|     return { std::move(num_vec) };
    return tr_variant::new__2(num_vec);
//| }
}
//|
//| void add_id_arg(tr_variant::Map& params, std::string_view id_str, std::string_view fallback = "")
//| {
fn add_id_arg<'a>(params: &mut tr_variant__Map, mut id_str: &'a [u8], fallback: &'a [u8]) {
//|     if (std::empty(id_str))
//|     {
    if id_str.is_empty() {
//|         id_str = fallback;
        id_str = fallback;
//|     }
    }
//|
//|     if (std::empty(id_str))
//|     {
    if id_str.is_empty() {
//|         fmt::print(stderr, "No torrent specified!  Please use the -t option first.\n");
        // [deviation: remote.054] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("No torrent specified!  Please use the -t option first.\n");
//|         id_str = "-1"sv; // no torrent will have this ID, so will act as a no-op
        id_str = sv!("-1"); // no torrent will have this ID, so will act as a no-op
//|     }
    }
//|
//|     static auto constexpr IdActive = "active"sv;
    const IdActive: &[u8] = sv!("active");
//|     static auto constexpr IdAll = "all"sv;
    const IdAll: &[u8] = sv!("all");
//|
//|     if (IdActive == id_str)
//|     {
    if IdActive == id_str {
//|         params.insert_or_assign(TR_KEY_ids, tr_variant::unmanaged_string(TR_KEY_recently_active));
        params.insert_or_assign(TR_KEY_ids, tr_variant::unmanaged_string__2(TR_KEY_recently_active));
//|     }
    }
//|     else if (IdAll != id_str)
//|     {
    else if IdAll != id_str {
//|         bool const is_list = id_str.find_first_of(",-") != std::string_view::npos;
        let is_list = shim::sv_find_first_of(id_str, b",-") != usize::MAX;
//|         bool is_num = true;
        let mut is_num = true;
//|
//|         for (auto const& ch : id_str)
//|         {
        for &ch in id_str {
//|             is_num = is_num && isdigit(ch);
            // SAFETY: isdigit has no precondition for a value in the unsigned char range; ch is a byte, passed as an int.
            is_num = is_num && unsafe { libc::isdigit(ch as c_int) } != 0;
//|         }
        }
//|
//|         if (is_num || is_list)
//|         {
        if is_num || is_list {
//|             params.insert_or_assign(TR_KEY_ids, rpc_parse_list_str(id_str));
            params.insert_or_assign(TR_KEY_ids, rpc_parse_list_str(id_str));
//|         }
        }
//|         else
//|         {
        else {
//|             params.insert_or_assign(TR_KEY_ids, id_str); /* it's a torrent sha hash */
            params.insert_or_assign(TR_KEY_ids, id_str); /* it's a torrent sha hash */
//|         }
        }
//|     }
    }
//| }
}
//|
//| void add_id_arg(tr_variant::Map& args, RemoteConfig const& config, std::string_view fallback = "")
//| {
fn add_id_arg__2(args: &mut tr_variant__Map, config: &RemoteConfig, fallback: &[u8]) {
//|     return add_id_arg(args, config.torrent_ids, fallback);
    return add_id_arg(args, &config.torrent_ids, fallback);
//| }
}
//|
//| void add_time(tr_variant::Map& args, tr_quark const key, std::string_view arg)
//| {
fn add_time(args: &mut tr_variant__Map, key: tr_quark, arg: &[u8]) {
//|     if (std::size(arg) == 4)
//|     {
    if arg.len() == 4 {
//|         auto const hour = tr_num_parse<int>(arg.substr(0, 2)).value_or(-1);
        let hour = tr_num_parse::<i32>(&arg[0..2], None, 10).unwrap_or(-1);
//|         auto const min = tr_num_parse<int>(arg.substr(2, 2)).value_or(-1);
        let min = tr_num_parse::<i32>(&arg[2..4], None, 10).unwrap_or(-1);
//|
//|         if (0 <= hour && hour < 24 && 0 <= min && min < 60)
//|         {
        if 0 <= hour && hour < 24 && 0 <= min && min < 60 {
//|             args.insert_or_assign(key, min + hour * 60);
            args.insert_or_assign(key, min + hour * 60);
//|             return;
            return;
//|         }
        }
//|     }
    }
//|
//|     fmt::print(stderr, "Please specify the time of day in 'hhmm' format.\n");
    // [deviation: remote.055] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
    beprint!("Please specify the time of day in 'hhmm' format.\n");
//| }
}
//|
//| void add_days(tr_variant::Map& args, tr_quark const key, std::string_view arg)
//| {
fn add_days(args: &mut tr_variant__Map, key: tr_quark, arg: &[u8]) {
//|     int days = 0;
    let mut days: i32 = 0;
//|
//|     if (!std::empty(arg))
//|     {
    if !arg.is_empty() {
//|         for (int& day : tr_num_parse_range(arg))
//|         {
        // [deviation: remote.1623] BUG-44 (A12-B7): capped expansion; a malformed list gives no days (the message below)
        for day in tr_num_parse_range(arg, RangeMax).iter_mut() {
//|             if (day < 0 || day > 7)
//|             {
            if *day < 0 || *day > 7 {
//|                 continue;
                continue;
//|             }
            }
//|
//|             if (day == 7)
//|             {
            if *day == 7 {
//|                 day = 0;
                *day = 0;
//|             }
            }
//|
//|             days |= 1 << day;
            days |= 1 << *day;
//|         }
        }
//|     }
    }
//|
//|     if (days != 0)
//|     {
    if days != 0 {
//|         args.insert_or_assign(key, days);
        args.insert_or_assign(key, days);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "Please specify the days of the week in '1-3,4,7' format.\n");
        // [deviation: remote.056] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("Please specify the days of the week in '1-3,4,7' format.\n");
//|     }
    }
//| }
}
//|
//| void add_labels(tr_variant::Map& args, std::string_view comma_delimited_labels)
//| {
fn add_labels(args: &mut tr_variant__Map, mut comma_delimited_labels: &[u8]) {
//|     auto* labels = args.find_if<tr_variant::Vector>(TR_KEY_labels);
//|     if (labels == nullptr)
//|     {
    // [deviation: remote.057] the get-or-insert of the labels vector is split into an insert-if-absent and a lookup (borrow checker: the first lookup's borrow cannot outlive the insert)
    if args.find_if::<tr_variant__Vector>(TR_KEY_labels).is_none() {
//|         labels = args.insert_or_assign(TR_KEY_labels, tr_variant::make_vector(10)).first.get_if<tr_variant::Vector>();
        args.insert_or_assign(TR_KEY_labels, tr_variant::make_vector(10));
//|     }
    }
    let mut labels = args.find_if::<tr_variant__Vector>(TR_KEY_labels).unwrap();
//|
//|     auto label = std::string_view{};
    let mut label: &[u8] = b"";
//|     while (tr_strv_sep(&comma_delimited_labels, &label, ','))
//|     {
    while tr_strv_sep__4(&mut comma_delimited_labels, &mut label, b',') {
//|         labels->emplace_back(label);
        labels.push(tr_variant::new__2(label));
//|     }
    }
//| }
}
//|
//| void set_group(tr_variant::Map& args, std::string_view group)
//| {
fn set_group(args: &mut tr_variant__Map, group: &[u8]) {
//|     args.insert_or_assign(TR_KEY_group, tr_variant::unmanaged_string(group));
    // [deviation: remote.653] copies: unmanaged_string() takes only static data (VARIANT-B2)
    args.insert_or_assign(TR_KEY_group, tr_variant::new__2(group));
//| }
}
//|
//| void set_preferred_transports(tr_variant::Map& args, std::string_view comma_delimited_protocols)
//| {
fn set_preferred_transports(args: &mut tr_variant__Map, mut comma_delimited_protocols: &[u8]) {
//|     auto* preferred_protocols = args.find_if<tr_variant::Vector>(TR_KEY_preferred_transports);
//|     if (preferred_protocols == nullptr)
//|     {
    // [deviation: remote.058] the get-or-insert of the preferred_transports vector is split into an insert-if-absent and a lookup (borrow checker, as remote.057)
    if args.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports).is_none() {
//|         preferred_protocols = args.insert_or_assign(TR_KEY_preferred_transports, tr_variant::make_vector(10))
//|                                   .first.get_if<tr_variant::Vector>();
        args.insert_or_assign(TR_KEY_preferred_transports, tr_variant::make_vector(10));
//|     }
    }
    let mut preferred_protocols = args.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports).unwrap();
//|
//|     auto protocol = std::string_view{};
    let mut protocol: &[u8] = b"";
//|     while (tr_strv_sep(&comma_delimited_protocols, &protocol, ','))
//|     {
    while tr_strv_sep__4(&mut comma_delimited_protocols, &mut protocol, b',') {
//|         preferred_protocols->emplace_back(protocol);
        preferred_protocols.push(tr_variant::new__2(protocol));
//|     }
    }
//| }
}
//|
//| [[nodiscard]] auto make_files_list(std::string_view str_in)
//| {
fn make_files_list(mut str_in: &[u8]) -> tr_variant__Vector {
//|     if (std::empty(str_in))
//|     {
    if str_in.is_empty() {
//|         fmt::print(stderr, "No files specified!\n");
        // [deviation: remote.059] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("No files specified!\n");
//|         str_in = "-1"sv; // no file will have this index, so should be a no-op
        str_in = sv!("-1"); // no file will have this index, so should be a no-op
//|     }
    }
//|
//|     auto files = tr_variant::Vector{};
    let mut files: tr_variant__Vector = Vec::new();
//|
//|     if (str_in != "all"sv)
//|     {
    if str_in != sv!("all") {
//|         files.reserve(100U);
        files.reserve(100);
//|         for (auto const& idx : tr_num_parse_range(str_in))
//|         {
        // [deviation: remote.1623] BUG-44 (A12-B7): capped expansion; a malformed list is reported and selects no file
        let indices = tr_num_parse_range(str_in, RangeMax);
        if indices.is_empty() {
            beprint!("Invalid range: '{}'\n", shim::B(str_in));
        }
        for idx in indices {
//|             files.emplace_back(idx);
            files.push(tr_variant::new__2(idx));
//|         }
        }
//|     }
    }
//|
//|     return files;
    return files;
//| }
}
//|
//| auto constexpr FilesKeys = std::array<tr_quark, 4>{
const FilesKeys: [tr_quark; 4] = [
//|     TR_KEY_files,
    TR_KEY_files,
//|     TR_KEY_name,
    TR_KEY_name,
//|     TR_KEY_priorities,
    TR_KEY_priorities,
//|     TR_KEY_wanted,
    TR_KEY_wanted,
//| };
];
//| static_assert(FilesKeys[std::size(FilesKeys) - 1] != tr_quark{});
const _: () = assert!(FilesKeys[FilesKeys.len().wrapping_sub(1)] != TR_KEY_NONE);
//|
//| auto constexpr DetailsKeys = std::array<tr_quark, 57>{
const DetailsKeys: [tr_quark; 57] = [
//|     TR_KEY_activity_date,
    TR_KEY_activity_date,
//|     TR_KEY_added_date,
    TR_KEY_added_date,
//|     TR_KEY_bandwidth_priority,
    TR_KEY_bandwidth_priority,
//|     TR_KEY_comment,
    TR_KEY_comment,
//|     TR_KEY_corrupt_ever,
    TR_KEY_corrupt_ever,
//|     TR_KEY_creator,
    TR_KEY_creator,
//|     TR_KEY_date_created,
    TR_KEY_date_created,
//|     TR_KEY_desired_available,
    TR_KEY_desired_available,
//|     TR_KEY_done_date,
    TR_KEY_done_date,
//|     TR_KEY_download_dir,
    TR_KEY_download_dir,
//|     TR_KEY_downloaded_ever,
    TR_KEY_downloaded_ever,
//|     TR_KEY_download_limit,
    TR_KEY_download_limit,
//|     TR_KEY_download_limited,
    TR_KEY_download_limited,
//|     TR_KEY_error,
    TR_KEY_error,
//|     TR_KEY_error_string,
    TR_KEY_error_string,
//|     TR_KEY_eta,
    TR_KEY_eta,
//|     TR_KEY_group,
    TR_KEY_group,
//|     TR_KEY_hash_string,
    TR_KEY_hash_string,
//|     TR_KEY_have_unchecked,
    TR_KEY_have_unchecked,
//|     TR_KEY_have_valid,
    TR_KEY_have_valid,
//|     TR_KEY_honors_session_limits,
    TR_KEY_honors_session_limits,
//|     TR_KEY_id,
    TR_KEY_id,
//|     TR_KEY_is_finished,
    TR_KEY_is_finished,
//|     TR_KEY_is_private,
    TR_KEY_is_private,
//|     TR_KEY_labels,
    TR_KEY_labels,
//|     TR_KEY_left_until_done,
    TR_KEY_left_until_done,
//|     TR_KEY_magnet_link,
    TR_KEY_magnet_link,
//|     TR_KEY_name,
    TR_KEY_name,
//|     TR_KEY_peers_connected,
    TR_KEY_peers_connected,
//|     TR_KEY_peers_getting_from_us,
    TR_KEY_peers_getting_from_us,
//|     TR_KEY_peers_sending_to_us,
    TR_KEY_peers_sending_to_us,
//|     TR_KEY_peer_limit,
    TR_KEY_peer_limit,
//|     TR_KEY_percent_done,
    TR_KEY_percent_done,
//|     TR_KEY_piece_count,
    TR_KEY_piece_count,
//|     TR_KEY_piece_size,
    TR_KEY_piece_size,
//|     TR_KEY_rate_download,
    TR_KEY_rate_download,
//|     TR_KEY_rate_upload,
    TR_KEY_rate_upload,
//|     TR_KEY_recheck_progress,
    TR_KEY_recheck_progress,
//|     TR_KEY_seconds_downloading,
    TR_KEY_seconds_downloading,
//|     TR_KEY_seconds_seeding,
    TR_KEY_seconds_seeding,
//|     TR_KEY_seed_idle_mode,
    TR_KEY_seed_idle_mode,
//|     TR_KEY_seed_idle_limit,
    TR_KEY_seed_idle_limit,
//|     TR_KEY_seed_ratio_mode,
    TR_KEY_seed_ratio_mode,
//|     TR_KEY_seed_ratio_limit,
    TR_KEY_seed_ratio_limit,
//|     TR_KEY_sequential_download,
    TR_KEY_sequential_download,
//|     TR_KEY_sequential_download_from_piece,
    TR_KEY_sequential_download_from_piece,
//|     TR_KEY_size_when_done,
    TR_KEY_size_when_done,
//|     TR_KEY_source,
    TR_KEY_source,
//|     TR_KEY_start_date,
    TR_KEY_start_date,
//|     TR_KEY_status,
    TR_KEY_status,
//|     TR_KEY_total_size,
    TR_KEY_total_size,
//|     TR_KEY_uploaded_ever,
    TR_KEY_uploaded_ever,
//|     TR_KEY_upload_limit,
    TR_KEY_upload_limit,
//|     TR_KEY_upload_limited,
    TR_KEY_upload_limited,
//|     TR_KEY_upload_ratio,
    TR_KEY_upload_ratio,
//|     TR_KEY_webseeds,
    TR_KEY_webseeds,
//|     TR_KEY_webseeds_sending_to_us,
    TR_KEY_webseeds_sending_to_us,
//| };
];
//| static_assert(DetailsKeys[std::size(DetailsKeys) - 1] != tr_quark{});
const _: () = assert!(DetailsKeys[DetailsKeys.len().wrapping_sub(1)] != TR_KEY_NONE);
//|
//| auto constexpr ListKeys = std::array<tr_quark, 15U>{
const ListKeys: [tr_quark; 15] = [
//|     TR_KEY_added_date,
    TR_KEY_added_date,
//|     TR_KEY_error,
    TR_KEY_error,
//|     TR_KEY_error_string,
    TR_KEY_error_string,
//|     TR_KEY_eta,
    TR_KEY_eta,
//|     TR_KEY_id,
    TR_KEY_id,
//|     TR_KEY_is_finished,
    TR_KEY_is_finished,
//|     TR_KEY_left_until_done,
    TR_KEY_left_until_done,
//|     TR_KEY_name,
    TR_KEY_name,
//|     TR_KEY_peers_getting_from_us,
    TR_KEY_peers_getting_from_us,
//|     TR_KEY_peers_sending_to_us,
    TR_KEY_peers_sending_to_us,
//|     TR_KEY_rate_download,
    TR_KEY_rate_download,
//|     TR_KEY_rate_upload,
    TR_KEY_rate_upload,
//|     TR_KEY_size_when_done,
    TR_KEY_size_when_done,
//|     TR_KEY_status,
    TR_KEY_status,
//|     TR_KEY_upload_ratio,
    TR_KEY_upload_ratio,
//| };
];
//| static_assert(ListKeys[std::size(ListKeys) - 1] != tr_quark{});
const _: () = assert!(ListKeys[ListKeys.len().wrapping_sub(1)] != TR_KEY_NONE);
//|
//| [[nodiscard]] size_t write_func(void* ptr, size_t size, size_t nmemb, void* vbuf)
//| {
// SAFETY: libcurl calls this callback with ptr valid for size * nmemb bytes and the user-data pointer registered through curl_easy_setopt, which stays live for the whole transfer.
unsafe extern "C" fn write_func(ptr: *mut c_void, size: usize, nmemb: usize, vbuf: *mut c_void) -> usize {
//|     auto const n_bytes = size * nmemb;
    let n_bytes = size.wrapping_mul(nmemb);
//|     static_cast<std::string*>(vbuf)->append(static_cast<char const*>(ptr), n_bytes);
    // SAFETY: vbuf is the Vec<u8> registered as this callback's user data; it is live for the whole transfer.
    let buf = unsafe { &mut *(vbuf as *mut Vec<u8>) };
    // SAFETY: libcurl passes ptr to n_bytes readable bytes for the duration of this callback.
    buf.extend_from_slice(unsafe { shim::slice_from_raw_parts(ptr as *const u8, n_bytes) });
//|     return n_bytes;
    return n_bytes;
//| }
}
//|
//| namespace header_utils
//| {
mod header_utils {
    use super::*;
//| // `${name}: {$value}` --> std::pair<name, value>
//| [[nodiscard]] std::optional<std::pair<std::string_view, std::string_view>> parse_header(std::string_view const line)
//| {
    pub fn parse_header(line: &[u8]) -> Option<(&[u8], &[u8])> {
//|     static auto constexpr Delimiter = ": "sv;
        const Delimiter: &[u8] = sv!(": ");
//|     if (auto const pos = line.find(Delimiter); pos != std::string_view::npos)
        let pos = shim::sv_find(line, Delimiter);
//|     {
        if pos != usize::MAX {
//|         auto const name = tr_strv_strip(line.substr(0, pos));
            let name = tr_strv_strip(&line[..pos]);
//|         auto const value = tr_strv_strip(line.substr(pos + std::size(Delimiter)));
            let value = tr_strv_strip(&line[pos.wrapping_add(Delimiter.len())..]);
//|         return std::make_pair(name, value);
            return Some((name, value));
//|     }
        }
//|     return {};
        return None;
//| }
    }
//|
//| void warn_if_unsupported_rpc_version(std::string_view const semver)
//| {
    pub fn warn_if_unsupported_rpc_version(semver: &[u8]) {
//|     static auto constexpr ExpectedMajor = TrRpcVersionSemverMajor;
        const ExpectedMajor: i32 = TrRpcVersionSemverMajor;
//|     auto const major_str = semver.substr(0, semver.find('.'));
        let dot = shim::sv_find(semver, &b'.');
        let major_str = &semver[..std::cmp::min(dot, semver.len())];
//|     if (auto const major = tr_num_parse<int>(major_str); major && *major > ExpectedMajor)
        let major = tr_num_parse::<i32>(major_str, None, 10);
//|     {
        if major.is_some_and(|m| m > ExpectedMajor) {
//|         fmt::print(
//|             stderr,
//|             "Warning: Server RPC version is {:s}, which may be incompatible with our version {:s}.\n",
//|             semver,
//|             TrRpcVersionSemver);
            // [deviation: remote.101] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1); {:s} is B(...)
            beprint!("Warning: Server RPC version is {}, which may be incompatible with our version {}.\n", shim::B(semver), shim::B(TrRpcVersionSemver.as_bytes()));
//|     }
        }
//| }
    }
//| } // namespace header_utils
}
//|
//| // look for a session id in the header
//| // in case the server gives back a 409
//| [[nodiscard]] size_t parse_response_header(void* ptr, size_t size, size_t nmemb, void* vconfig)
//| {
// SAFETY: libcurl calls this callback with ptr valid for size * nmemb bytes and the user-data pointer registered through curl_easy_setopt, which stays live for the whole transfer.
unsafe extern "C" fn parse_response_header(ptr: *mut c_void, size: usize, nmemb: usize, vconfig: *mut c_void) -> usize {
//|     using namespace header_utils;
    use header_utils::*;
//|     static auto const session_id_header = tr_strlower(TR_RPC_SESSION_ID_HEADER);
    static session_id_header: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(|| tr_strlower(TR_RPC_SESSION_ID_HEADER));
//|     static auto const rpc_version_header = tr_strlower(TR_RPC_RPC_VERSION_HEADER);
    static rpc_version_header: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(|| tr_strlower(TR_RPC_RPC_VERSION_HEADER));
//|
//|     auto& config = *static_cast<RemoteConfig*>(vconfig);
    // SAFETY: vconfig is the RemoteConfig registered as this callback's user data; it outlives the transfer.
    let mut config = unsafe { &mut *(vconfig as *mut RemoteConfig) };
//|
//|     auto const line = std::string_view{ static_cast<char const*>(ptr), size * nmemb };
    // SAFETY: libcurl passes ptr to size * nmemb readable bytes for the duration of this callback.
    let line = unsafe { shim::slice_from_raw_parts(ptr as *const u8, size.wrapping_mul(nmemb)) };
//|
//|     if (auto const parsed = parse_header(line))
//|     {
    if let Some(parsed) = parse_header(line) {
//|         auto const [key, val] = *parsed;
        let (key, val) = parsed;
//|         auto const key_lower = tr_strlower(key);
        let key_lower = tr_strlower(key);
//|
//|         if (key_lower == session_id_header)
//|         {
        if key_lower == *session_id_header {
//|             config.session_id = val;
            config.session_id = val.to_vec();
//|         }
//|         else if (key_lower == rpc_version_header)
//|         {
        } else if key_lower == *rpc_version_header {
//|             config.network_style = api_compat::Style::Tr5;
            config.network_style = api_compat::Style::Tr5;
//|             warn_if_unsupported_rpc_version(val);
            warn_if_unsupported_rpc_version(val);
//|         }
        }
//|     }
    }
//|
//|     return std::size(line);
    return line.len();
//| }
}
//|
//| [[nodiscard]] std::string get_status_string(tr_variant::Map const& t)
//| {
fn get_status_string(t: &tr_variant__Map) -> Vec<u8> {
//|     auto const status = t.value_if<int64_t>(TR_KEY_status);
    let status = t.value_if::<i64>(TR_KEY_status);
//|     if (!status)
//|     {
    if status.is_none() {
//|         return ""s;
        return b"".to_vec();
//|     }
    }
    let status = status.unwrap();
//|
//|     switch (*status)
//|     {
    // [deviation: remote.105] switch on the int64 status: it is converted to tr_torrent_activity; values outside u8 take the default arm (u8::MAX is no status)
    match tr_torrent_activity(u8::try_from(status).unwrap_or(u8::MAX)) {
//|     case TR_STATUS_DOWNLOAD_WAIT:
//|     case TR_STATUS_SEED_WAIT:
        TR_STATUS_DOWNLOAD_WAIT | TR_STATUS_SEED_WAIT => {
//|         return "Queued"s;
            return b"Queued".to_vec();
        }
//|
//|     case TR_STATUS_STOPPED:
        TR_STATUS_STOPPED => {
//|         if (t.value_if<bool>(TR_KEY_is_finished).value_or(false))
//|         {
            if t.value_if::<bool>(TR_KEY_is_finished).unwrap_or(false) {
//|             return "Finished"s;
                return b"Finished".to_vec();
//|         }
            }
//|         return "Stopped"s;
            return b"Stopped".to_vec();
        }
//|
//|     case TR_STATUS_CHECK_WAIT:
        TR_STATUS_CHECK_WAIT => {
//|         if (auto const percent = t.value_if<double>(TR_KEY_recheck_progress))
//|         {
            if let Some(percent) = t.value_if::<f64>(TR_KEY_recheck_progress) {
//|             return fmt::format("Will Verify ({:.0f}%)", floor(*percent * 100.0));
                // [deviation: remote.102] fmt::format becomes bformat! (libraries.md 5.1); `{:.0f}` becomes `{:.0}` (same output for the floored value)
                return bformat!("Will Verify ({:.0}%)", (percent * 100.0).floor());
//|         }
            }
//|         return "Will Verify"s;
            return b"Will Verify".to_vec();
        }
//|
//|     case TR_STATUS_CHECK:
        TR_STATUS_CHECK => {
//|         if (auto const percent = t.value_if<double>(TR_KEY_recheck_progress))
//|         {
            if let Some(percent) = t.value_if::<f64>(TR_KEY_recheck_progress) {
//|             return fmt::format("Verifying ({:.0f}%)", floor(*percent * 100.0));
                // [deviation: remote.103] fmt::format becomes bformat! (libraries.md 5.1); `{:.0f}` becomes `{:.0}` (same output for the floored value)
                return bformat!("Verifying ({:.0}%)", (percent * 100.0).floor());
//|         }
            }
//|         return "Verifying"s;
            return b"Verifying".to_vec();
        }
//|
//|     case TR_STATUS_DOWNLOAD:
//|     case TR_STATUS_SEED:
        TR_STATUS_DOWNLOAD | TR_STATUS_SEED => {
//|         if (auto const from_us = t.value_if<int64_t>(TR_KEY_peers_getting_from_us).value_or(0),
//|             to_us = t.value_if<int64_t>(TR_KEY_peers_sending_to_us).value_or(0);
//|             from_us != 0 && to_us != 0)
            let from_us = t.value_if::<i64>(TR_KEY_peers_getting_from_us).unwrap_or(0);
            let to_us = t.value_if::<i64>(TR_KEY_peers_sending_to_us).unwrap_or(0);
//|         {
            if from_us != 0 && to_us != 0 {
//|             return "Up & Down"s;
                return b"Up & Down".to_vec();
//|         }
//|         else if (to_us != 0)
//|         {
            } else if to_us != 0 {
//|             return "Downloading"s;
                return b"Downloading".to_vec();
//|         }
//|         else if (from_us == 0)
//|         {
            } else if from_us == 0 {
//|             return "Idle"s;
                return b"Idle".to_vec();
//|         }
            }
//|         if (auto left_until_done = t.value_if<int64_t>(TR_KEY_left_until_done).value_or(0); left_until_done > 0)
        let mut left_until_done = t.value_if::<i64>(TR_KEY_left_until_done).unwrap_or(0);
//|         {
        if left_until_done > 0 {
//|             return "Uploading"s;
            return b"Uploading".to_vec();
//|         }
        }
//|         return "Seeding"s;
        return b"Seeding".to_vec();
        }
//|
//|     default:
        _ => {
//|         return "Unknown"s;
            return b"Unknown".to_vec();
        }
//|     }
    }
//| }
}
//|
//| auto constexpr BandwidthPriorityNames = std::array<std::string_view, 4>{
const BandwidthPriorityNames: [&[u8]; 4] = [
//|     "Low"sv,
    sv!("Low"),
//|     "Normal"sv,
    sv!("Normal"),
//|     "High"sv,
    sv!("High"),
//|     "Invalid"sv,
    sv!("Invalid"),
//| };
];
//| static_assert(!BandwidthPriorityNames[std::size(BandwidthPriorityNames) - 1].empty());
const _: () = assert!(!BandwidthPriorityNames[BandwidthPriorityNames.len().wrapping_sub(1)].is_empty());
//|
//| template<size_t N>
//| std::string_view format_date(std::array<char, N>& buf, time_t now)
//| {
fn format_date<'a, const N: usize>(buf: &'a mut [u8; N], now: i64) -> &'a [u8] {
//|     auto begin = std::data(buf);
    let mut begin = buf.as_mut_ptr();
//|     auto end = fmt::format_to_n(begin, N, "{:%a %b %d %T %Y}", *std::localtime(&now)).out;
    // [deviation: remote.104] fmt chrono spec `{:%a %b %d %T %Y}` on *std::localtime(&now) becomes shim::fmt_strftime (C strftime, C locale) passed to shim::format_to_n as text; same bytes, truncated to N by format_to_n
    // [upstream-bug: UB-remote-100]
    // SAFETY: begin points at the N bytes of buf, which stay writable for the whole call; format_to_n writes at most N bytes. (The null dereference of std::localtime is the upstream bug above: shim::fmt_strftime uses localtime_r and never dereferences a null.)
    let mut end = unsafe { shim::format_to_n(begin, N, format_args!("{}", shim::B(&shim::fmt_strftime("%a %b %d %T %Y", now)))) }.out;
//|     return { begin, static_cast<size_t>(end - begin) };
    // SAFETY: end lies in buf after begin (format_to_n advanced it by at most N), so end - begin bytes of buf are initialised and live for 'a.
    return unsafe { shim::slice_from_raw_parts(begin as *const u8, end.offset_from(begin) as usize) };
//| }
}
//|
//| void print_details(tr_variant::Map const& result)
//| {
fn print_details(result: &tr_variant__Map) {
//|     auto* const torrents = result.find_if<tr_variant::Vector>(TR_KEY_torrents);
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
//|     if (torrents == nullptr)
//|     {
    let Some(torrents) = torrents else {
//|         return;
        return;
//|     }
    };
//|
//|     for (auto const& t_var : *torrents)
//|     {
    for t_var in torrents.iter() {
//|         auto* t = t_var.get_if<tr_variant::Map>();
        let mut t = t_var.get_if__2::<tr_variant__Map>();
//|         if (t == nullptr)
//|         {
        let Some(t) = t else {
//|             continue;
            continue;
//|         }
        };
//|
//|         std::array<char, 512> buf = {};
        let mut buf: [u8; 512] = [0; 512];
//|
// [deviation: remote.150] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|         fmt::print("NAME\n");
        bprint!("NAME\n");
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_id))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_id) {
// [deviation: remote.151] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("  Id: {:d}\n", *i);
            bprint!("  Id: {}\n", i);
//|         }
        }
//|
//|         if (auto const sv = t->value_if<std::string_view>(TR_KEY_name))
//|         {
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_name) {
// [deviation: remote.152] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Name: {:s}\n", *sv);
            bprint!("  Name: {}\n", shim::B(sv));
//|         }
        }
//|
//|         if (auto const sv = t->value_if<std::string_view>(TR_KEY_hash_string))
//|         {
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_hash_string) {
// [deviation: remote.153] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Hash: {:s}\n", *sv);
            bprint!("  Hash: {}\n", shim::B(sv));
//|         }
        }
//|
//|         if (auto const sv = t->value_if<std::string_view>(TR_KEY_magnet_link))
//|         {
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_magnet_link) {
// [deviation: remote.154] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Magnet: {:s}\n", *sv);
            bprint!("  Magnet: {}\n", shim::B(sv));
//|         }
        }
//|
//|         if (auto* l = t->find_if<tr_variant::Vector>(TR_KEY_labels); l != nullptr)
//|         {
        if let Some(l) = t.find_if__2::<tr_variant__Vector>(TR_KEY_labels) {
// [deviation: remote.155] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("  Labels: ");
            bprint!("  Labels: ");
//|
//|             for (auto it = std::begin(*l), begin = std::begin(*l), end = std::end(*l); it != end; ++it)
//|             {
            { let mut it: usize = 0; let mut begin: usize = 0; let mut end: usize = l.len();
            while it != end {
//|                 if (auto sv = it->value_if<std::string_view>(); sv)
//|                 {
                if let Some(sv) = l[it].value_if__2::<&[u8]>() {
// [deviation: remote.156] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                     fmt::print("{:s}{:s}", it != begin ? ", " : "", *sv);
                    bprint!("{}{}", shim::B(if it != begin { &b", "[..] } else { &b""[..] }), shim::B(sv));
//|                 }
                }
//|             }
            it = it.wrapping_add(1); } }
//|
// [deviation: remote.157] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("\n");
            bprint!("\n");
//|         }
        }
//|
//|         if (auto sv = t->value_if<std::string_view>(TR_KEY_group).value_or(""sv); !std::empty(sv))
//|         {
        let mut sv = t.value_if::<&[u8]>(TR_KEY_group).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.158] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Bandwidth group: {:s}\n", sv);
            bprint!("  Bandwidth group: {}\n", shim::B(sv));
//|         }
        }
//|
// [deviation: remote.159] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("\n");
        bprint!("\n");
//|
// [deviation: remote.160] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|         fmt::print("TRANSFER\n");
        bprint!("TRANSFER\n");
// [deviation: remote.161] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("  State: {:s}\n", get_status_string(*t));
        bprint!("  State: {}\n", shim::B(&get_status_string(t)));
//|
//|         if (auto const sv = t->value_if<std::string_view>(TR_KEY_download_dir))
//|         {
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_download_dir) {
// [deviation: remote.162] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Location: {:s}\n", *sv);
            bprint!("  Location: {}\n", shim::B(sv));
//|         }
        }
//|
//|         if (auto const b = t->value_if<bool>(TR_KEY_sequential_download))
//|         {
        if let Some(b) = t.value_if::<bool>(TR_KEY_sequential_download) {
// [deviation: remote.163] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Sequential Download: {:s}\n", *b ? "Yes" : "No");
            bprint!("  Sequential Download: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|             if (auto i = t->value_if<int64_t>(TR_KEY_sequential_download_from_piece); i)
//|             {
            if let Some(i) = t.value_if::<i64>(TR_KEY_sequential_download_from_piece) {
// [deviation: remote.164] fmt::print becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Sequential Download from piece: {:d}\n", *i);
                bprint!("  Sequential Download from piece: {}\n", i);
//|             }
            }
//|         }
        }
//|
//|         if (auto const d = t->value_if<double>(TR_KEY_percent_done))
//|         {
        if let Some(d) = t.value_if::<f64>(TR_KEY_percent_done) {
// [deviation: remote.165] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Percent Done: {:s}%\n", strlpercent(100.0 * *d));
            bprint!("  Percent Done: {}%\n", shim::B(&strlpercent(100.0 * d)));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_eta); i)
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_eta) {
// [deviation: remote.166] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  ETA: {:s}\n", tr_strltime(*i));
            bprint!("  ETA: {}\n", shim::B(&tr_strltime(i)));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_rate_download))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_rate_download) {
// [deviation: remote.167] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
//|             fmt::print("  Download Speed: {:s}\n", Speed{ *i, Speed::Units::Byps }.to_string());
            bprint!("  Download Speed: {}\n", shim::B(&Speed::new__3(i, SpeedUnits::Byps).to_string__2()));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_rate_upload))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_rate_upload) {
// [deviation: remote.168] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
//|             fmt::print("  Upload Speed: {:s}\n", Speed{ *i, Speed::Units::Byps }.to_string());
            bprint!("  Upload Speed: {}\n", shim::B(&Speed::new__3(i, SpeedUnits::Byps).to_string__2()));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_have_unchecked), j = t->value_if<int64_t>(TR_KEY_have_valid); i && j)
//|         {
        if let (Some(i), Some(j)) = (t.value_if::<i64>(TR_KEY_have_unchecked), t.value_if::<i64>(TR_KEY_have_valid)) {
// [deviation: remote.169] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Have: {:s} ({:s} verified)\n", strlsize(*i + *j), strlsize(*j));
            // [deviation: remote.1617] server integers use saturating arithmetic (A14-B5)
            bprint!("  Have: {} ({} verified)\n", shim::B(&strlsize(i.saturating_add(j))), shim::B(&strlsize(j)));
//|         }
        }
//|
//|         if (auto const oi = t->value_if<int64_t>(TR_KEY_size_when_done))
//|         {
        if let Some(oi) = t.value_if::<i64>(TR_KEY_size_when_done) {
//|             auto const i = *oi;
            let i = oi;
//|             if (i < 1)
//|             {
            if i < 1 {
// [deviation: remote.170] fmt::print becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Availability: None\n");
                bprint!("  Availability: None\n");
//|             }
            }
//|             else if (auto j = t->value_if<int64_t>(TR_KEY_desired_available), k = t->value_if<int64_t>(TR_KEY_left_until_done);
//|                      j && k)
//|             {
            else if let (Some(j), Some(k)) = (t.value_if::<i64>(TR_KEY_desired_available), t.value_if::<i64>(TR_KEY_left_until_done)) {
// [deviation: remote.171] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                 fmt::print("  Availability: {:s}%\n", strlpercent(100.0 * (*j + i - *k) / i));
                // [deviation: remote.1617] saturating availability arithmetic (A14-B5)
                bprint!("  Availability: {}%\n", shim::B(&strlpercent(availability_pct(j, i, k))));
//|             }
            }
//|
//|             if (auto j = t->value_if<int64_t>(TR_KEY_total_size))
//|             {
            if let Some(j) = t.value_if::<i64>(TR_KEY_total_size) {
// [deviation: remote.172] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                 fmt::print("  Total size: {:s} ({:s} wanted)\n", strlsize(*j), strlsize(i));
                bprint!("  Total size: {} ({} wanted)\n", shim::B(&strlsize(j)), shim::B(&strlsize(i)));
//|             }
            }
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_downloaded_ever))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_downloaded_ever) {
//|             if (auto corrupt = t->value_if<int64_t>(TR_KEY_corrupt_ever).value_or(0); corrupt != 0)
//|             {
            let mut corrupt = t.value_if::<i64>(TR_KEY_corrupt_ever).unwrap_or(0);
            if corrupt != 0 {
// [deviation: remote.173] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                 fmt::print("  Downloaded: {:s} (+{:s} discarded after failed checksum)\n", strlsize(*i), strlsize(corrupt));
                bprint!("  Downloaded: {} (+{} discarded after failed checksum)\n", shim::B(&strlsize(i)), shim::B(&strlsize(corrupt)));
//|             }
            }
//|             else
//|             {
            else {
// [deviation: remote.174] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                 fmt::print("  Downloaded: {:s}\n", strlsize(*i));
                bprint!("  Downloaded: {}\n", shim::B(&strlsize(i)));
//|             }
            }
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_uploaded_ever))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_uploaded_ever) {
// [deviation: remote.175] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Uploaded: {:s}\n", strlsize(*i));
            bprint!("  Uploaded: {}\n", shim::B(&strlsize(i)));
//|
//|             if (auto const j = t->value_if<int64_t>(TR_KEY_size_when_done))
//|             {
            if let Some(j) = t.value_if::<i64>(TR_KEY_size_when_done) {
// [deviation: remote.176] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                 fmt::print("  Ratio: {:s}\n", strlratio(*i, *j));
                bprint!("  Ratio: {}\n", shim::B(&strlratio(i, j)));
//|             }
            }
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_error).value_or(0); i != 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_error).unwrap_or(0);
        if i != 0 {
//|             if (auto const sv = t->value_if<std::string_view>(TR_KEY_error_string).value_or(""sv); !std::empty(sv))
//|             {
            let sv = t.value_if::<&[u8]>(TR_KEY_error_string).unwrap_or(sv!(""));
            if !sv.is_empty() {
//|                 switch (i)
//|                 {
// [deviation: remote.1317] switch on TR_STAT_* constants becomes literal arms over the i64 value (show.100 form)
                match i {
//|                 case TR_STAT_TRACKER_WARNING:
                    1 /* TR_STAT_TRACKER_WARNING */ => {
// [deviation: remote.177] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                     fmt::print("  Tracker gave a warning: {:s}\n", sv);
                        bprint!("  Tracker gave a warning: {}\n", shim::B(sv));
//|                     break;
// [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|                 case TR_STAT_TRACKER_ERROR:
                    2 /* TR_STAT_TRACKER_ERROR */ => {
// [deviation: remote.178] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                     fmt::print("  Tracker gave an error: {:s}\n", sv);
                        bprint!("  Tracker gave an error: {}\n", shim::B(sv));
//|                     break;
// [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|                 case TR_STAT_LOCAL_ERROR:
                    3 /* TR_STAT_LOCAL_ERROR */ => {
// [deviation: remote.179] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                     fmt::print("  Error: {:s}\n", sv);
                        bprint!("  Error: {}\n", shim::B(sv));
//|                     break;
// [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|                 default:
                    _ => {} /* no error */
//|                     break; /* no error */
// [no-equivalent: trailing break; the match arm ends the case]
//|                 }
                }
//|             }
            }
//|         }
        }
//|
//|         if (auto i = t->value_if<int64_t>(TR_KEY_peers_connected),
//|             j = t->value_if<int64_t>(TR_KEY_peers_getting_from_us),
//|             k = t->value_if<int64_t>(TR_KEY_peers_sending_to_us);
//|             i && j && k)
//|         {
        if let (Some(i), Some(j), Some(k)) = (t.value_if::<i64>(TR_KEY_peers_connected), t.value_if::<i64>(TR_KEY_peers_getting_from_us), t.value_if::<i64>(TR_KEY_peers_sending_to_us)) {
// [deviation: remote.180] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("  Peers: connected to {:d}, uploading to {:d}, downloading from {:d}\n", *i, *j, *k);
            bprint!("  Peers: connected to {}, uploading to {}, downloading from {}\n", i, j, k);
//|         }
        }
//|
//|         if (auto const* const l = t->find_if<tr_variant::Vector>(TR_KEY_webseeds); l != nullptr)
//|         {
        if let Some(l) = t.find_if__2::<tr_variant__Vector>(TR_KEY_webseeds) {
//|             if (auto const n = std::size(*l); n > 0)
//|             {
            let n = l.len();
            if n > 0 {
//|                 if (auto const i = t->value_if<int64_t>(TR_KEY_webseeds_sending_to_us))
//|                 {
                if let Some(i) = t.value_if::<i64>(TR_KEY_webseeds_sending_to_us) {
// [deviation: remote.181] fmt::print becomes bprint! (libraries.md 5.1)
//|                     fmt::print("  Web Seeds: downloading from {:d} of {:d} web seeds\n", *i, n);
                    bprint!("  Web Seeds: downloading from {} of {} web seeds\n", i, n);
//|                 }
                }
//|             }
            }
//|         }
        }
//|
// [deviation: remote.182] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("\n");
        bprint!("\n");
//|
// [deviation: remote.183] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|         fmt::print("HISTORY\n");
        bprint!("HISTORY\n");
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_added_date).value_or(0); i != 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_added_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.184] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Date added:       {:s}\n", format_date(buf, i));
            bprint!("  Date added:       {}\n", shim::B(format_date(&mut buf, i)));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_done_date).value_or(0); i != 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_done_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.185] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Date finished:    {:s}\n", format_date(buf, i));
            bprint!("  Date finished:    {}\n", shim::B(format_date(&mut buf, i)));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_start_date).value_or(0); i != 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_start_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.186] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Date started:     {:s}\n", format_date(buf, i));
            bprint!("  Date started:     {}\n", shim::B(format_date(&mut buf, i)));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_activity_date).value_or(0); i != 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_activity_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.187] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Latest activity:  {:s}\n", format_date(buf, i));
            bprint!("  Latest activity:  {}\n", shim::B(format_date(&mut buf, i)));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_seconds_downloading).value_or(0); i > 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_seconds_downloading).unwrap_or(0);
        if i > 0 {
// [deviation: remote.188] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Downloading Time: {:s}\n", tr_strltime(i));
            bprint!("  Downloading Time: {}\n", shim::B(&tr_strltime(i)));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_seconds_seeding).value_or(0); i > 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_seconds_seeding).unwrap_or(0);
        if i > 0 {
// [deviation: remote.189] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Seeding Time:     {:s}\n", tr_strltime(i));
            bprint!("  Seeding Time:     {}\n", shim::B(&tr_strltime(i)));
//|         }
        }
//|
// [deviation: remote.190] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("\n");
        bprint!("\n");
//|
// [deviation: remote.191] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|         fmt::print("ORIGINS\n");
        bprint!("ORIGINS\n");
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_date_created).value_or(0); i != 0)
//|         {
        let i = t.value_if::<i64>(TR_KEY_date_created).unwrap_or(0);
        if i != 0 {
// [deviation: remote.192] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Date created: {:s}\n", format_date(buf, i));
            bprint!("  Date created: {}\n", shim::B(format_date(&mut buf, i)));
//|         }
        }
//|
//|         if (auto const b = t->value_if<bool>(TR_KEY_is_private))
//|         {
        if let Some(b) = t.value_if::<bool>(TR_KEY_is_private) {
// [deviation: remote.193] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Public torrent: {:s}\n", *b ? "No" : "Yes");
            bprint!("  Public torrent: {}\n", shim::B(if b { &b"No"[..] } else { &b"Yes"[..] }));
//|         }
        }
//|
//|         if (auto const sv = t->value_if<std::string_view>(TR_KEY_comment).value_or(""sv); !std::empty(sv))
//|         {
        let sv = t.value_if::<&[u8]>(TR_KEY_comment).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.194] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Comment: {:s}\n", sv);
            bprint!("  Comment: {}\n", shim::B(sv));
//|         }
        }
//|
//|         if (auto const sv = t->value_if<std::string_view>(TR_KEY_creator).value_or(""sv); !std::empty(sv))
//|         {
        let sv = t.value_if::<&[u8]>(TR_KEY_creator).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.195] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Creator: {:s}\n", sv);
            bprint!("  Creator: {}\n", shim::B(sv));
//|         }
        }
//|
//|         if (auto const sv = t->value_if<std::string_view>(TR_KEY_source).value_or(""sv); !std::empty(sv))
//|         {
        let sv = t.value_if::<&[u8]>(TR_KEY_source).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.196] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Source: {:s}\n", sv);
            bprint!("  Source: {}\n", shim::B(sv));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_piece_count))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_piece_count) {
// [deviation: remote.197] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("  Piece Count: {:d}\n", *i);
            bprint!("  Piece Count: {}\n", i);
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_piece_size))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_piece_size) {
// [deviation: remote.198] fmt::print becomes bprint! over shim::B; the Memory value prints through to_string__2 (libraries.md 5.1)
//|             fmt::print("  Piece Size: {:s}\n", Memory{ *i, Memory::Units::Bytes }.to_string());
            bprint!("  Piece Size: {}\n", shim::B(&Memory::new__3(i, MemoryUnits::Bytes).to_string__2()));
//|         }
        }
//|
// [deviation: remote.199] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("\n");
        bprint!("\n");
//|
// [deviation: remote.1300] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|         fmt::print("LIMITS & BANDWIDTH\n");
        bprint!("LIMITS & BANDWIDTH\n");
//|
//|         if (auto const b = t->value_if<bool>(TR_KEY_download_limited))
//|         {
        if let Some(b) = t.value_if::<bool>(TR_KEY_download_limited) {
//|             if (auto const i = t->value_if<int64_t>(TR_KEY_download_limit))
//|             {
            if let Some(i) = t.value_if::<i64>(TR_KEY_download_limit) {
// [deviation: remote.1301] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Download Limit: ");
                bprint!("  Download Limit: ");
//|
//|                 if (*b)
//|                 {
                if b {
// [deviation: remote.1302] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
//|                     fmt::print("{:s}\n", Speed{ *i, Speed::Units::KByps }.to_string());
                    bprint!("{}\n", shim::B(&Speed::new__3(i, SpeedUnits::KByps).to_string__2()));
//|                 }
                }
//|                 else
//|                 {
                else {
// [deviation: remote.1303] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                     fmt::print("Unlimited\n");
                    bprint!("Unlimited\n");
//|                 }
                }
//|             }
            }
//|         }
        }
//|
//|         if (auto b = t->value_if<bool>(TR_KEY_upload_limited))
//|         {
        if let Some(b) = t.value_if::<bool>(TR_KEY_upload_limited) {
//|             if (auto i = t->value_if<int64_t>(TR_KEY_upload_limit))
//|             {
            if let Some(i) = t.value_if::<i64>(TR_KEY_upload_limit) {
// [deviation: remote.1304] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Upload Limit: ");
                bprint!("  Upload Limit: ");
//|
//|                 if (*b)
//|                 {
                if b {
// [deviation: remote.1305] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
//|                     fmt::print("{:s}\n", Speed{ *i, Speed::Units::KByps }.to_string());
                    bprint!("{}\n", shim::B(&Speed::new__3(i, SpeedUnits::KByps).to_string__2()));
//|                 }
                }
//|                 else
//|                 {
                else {
// [deviation: remote.1306] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                     fmt::print("Unlimited\n");
                    bprint!("Unlimited\n");
//|                 }
                }
//|             }
            }
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_seed_ratio_mode))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_seed_ratio_mode) {
//|             switch (*i)
//|             {
// [deviation: remote.1318] switch on TR_RATIOLIMIT_* constants becomes literal arms over the i64 value (show.100 form)
            match i {
//|             case TR_RATIOLIMIT_GLOBAL:
                0 /* TR_RATIOLIMIT_GLOBAL */ => {
// [deviation: remote.1307] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Ratio Limit: Default\n");
                    bprint!("  Ratio Limit: Default\n");
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case TR_RATIOLIMIT_SINGLE:
                1 /* TR_RATIOLIMIT_SINGLE */ => {
//|                 if (auto const d = t->value_if<double>(TR_KEY_seed_ratio_limit))
//|                 {
                    if let Some(d) = t.value_if::<f64>(TR_KEY_seed_ratio_limit) {
// [deviation: remote.1308] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                     fmt::print("  Ratio Limit: {:s}\n", strlratio2(*d));
                        bprint!("  Ratio Limit: {}\n", shim::B(&strlratio2(d)));
//|                 }
                    }
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case TR_RATIOLIMIT_UNLIMITED:
                2 /* TR_RATIOLIMIT_UNLIMITED */ => {
// [deviation: remote.1309] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Ratio Limit: Unlimited\n");
                    bprint!("  Ratio Limit: Unlimited\n");
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
                _ => {}
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
//|             }
            }
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_seed_idle_mode))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_seed_idle_mode) {
//|             switch (*i)
//|             {
// [deviation: remote.1319] switch on TR_IDLELIMIT_* constants becomes literal arms over the i64 value (show.100 form)
            match i {
//|             case TR_IDLELIMIT_GLOBAL:
                0 /* TR_IDLELIMIT_GLOBAL */ => {
// [deviation: remote.1310] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Idle Limit: Default\n");
                    bprint!("  Idle Limit: Default\n");
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case TR_IDLELIMIT_SINGLE:
                1 /* TR_IDLELIMIT_SINGLE */ => {
//|                 if (auto const j = t->value_if<int64_t>(TR_KEY_seed_idle_limit))
//|                 {
                    if let Some(j) = t.value_if::<i64>(TR_KEY_seed_idle_limit) {
// [deviation: remote.1311] fmt::print becomes bprint! (libraries.md 5.1)
//|                     fmt::print("  Idle Limit: {} minutes\n", *j);
                        bprint!("  Idle Limit: {} minutes\n", j);
//|                 }
                    }
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case TR_IDLELIMIT_UNLIMITED:
                2 /* TR_IDLELIMIT_UNLIMITED */ => {
// [deviation: remote.1312] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|                 fmt::print("  Idle Limit: Unlimited\n");
                    bprint!("  Idle Limit: Unlimited\n");
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
                _ => {}
//|                 break;
// [no-equivalent: trailing break; the match arm ends the case]
//|             }
            }
//|         }
        }
//|
//|         if (auto const b = t->value_if<bool>(TR_KEY_honors_session_limits))
//|         {
        if let Some(b) = t.value_if::<bool>(TR_KEY_honors_session_limits) {
// [deviation: remote.1313] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Honors Session Limits: {:s}\n", *b ? "Yes" : "No");
            bprint!("  Honors Session Limits: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_peer_limit))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_peer_limit) {
// [deviation: remote.1314] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("  Peer limit: {:d}\n", *i);
            bprint!("  Peer limit: {}\n", i);
//|         }
        }
//|
//|         if (auto const i = t->value_if<int64_t>(TR_KEY_bandwidth_priority))
//|         {
        if let Some(i) = t.value_if::<i64>(TR_KEY_bandwidth_priority) {
// [deviation: remote.1315] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Bandwidth Priority: {:s}\n", BandwidthPriorityNames[(*i + 1) & 0b11]);
            // [deviation: remote.1617] wrapping index into the 4 names (A14-B5)
            bprint!("  Bandwidth Priority: {}\n", shim::B(BandwidthPriorityNames[bandwidth_priority_index(i)]));
//|         }
        }
//|
// [deviation: remote.1316] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("\n");
        bprint!("\n");
//|     }
    }
//| }
}
//|
//| void print_file_list(tr_variant::Map const& result)
//| {
fn print_file_list(result: &tr_variant__Map) {
//|     auto* const torrents = result.find_if<tr_variant::Vector>(TR_KEY_torrents);
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
//|     if (torrents == nullptr)
//|     {
    if torrents.is_none() {
//|         return;
        return;
//|     }
    }
    let torrents = torrents.unwrap();
//|
//|     for (auto const& t_var : *torrents)
//|     {
    for t_var in torrents.iter() {
//|         auto* const t = t_var.get_if<tr_variant::Map>();
        let t = t_var.get_if__2::<tr_variant__Map>();
//|         if (t == nullptr)
//|         {
        if t.is_none() {
//|             continue;
            continue;
//|         }
        }
        let t = t.unwrap();
//|
//|         auto* const files = t->find_if<tr_variant::Vector>(TR_KEY_files);
        let files = t.find_if__2::<tr_variant__Vector>(TR_KEY_files);
//|         auto* const priorities = t->find_if<tr_variant::Vector>(TR_KEY_priorities);
        let priorities = t.find_if__2::<tr_variant__Vector>(TR_KEY_priorities);
//|         auto* const wanteds = t->find_if<tr_variant::Vector>(TR_KEY_wanted);
        let wanteds = t.find_if__2::<tr_variant__Vector>(TR_KEY_wanted);
//|         auto name = t->value_if<std::string_view>(TR_KEY_name);
        let mut name = t.value_if::<&[u8]>(TR_KEY_name);
//|
//|         if (!name || files == nullptr || priorities == nullptr || wanteds == nullptr)
//|         {
        if name.is_none() || files.is_none() || priorities.is_none() || wanteds.is_none() {
//|             continue;
            continue;
//|         }
        }
        let (name, files, priorities, wanteds) = (name.unwrap(), files.unwrap(), priorities.unwrap(), wanteds.unwrap());
//|
//|         auto const n = std::size(*files);
        let n = files.len();
//|         fmt::print("{:s} ({:d} files):\n", *name, n);
        // [deviation: remote.200] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("{} ({} files):\n", shim::B(name), n);
//|         fmt::print("{:>3s}  {:>5s} {:>8s} {:>3s} {:>9s}  {:s}\n", "#", "Done", "Priority", "Get", "Size", "Name");
        // [deviation: remote.201] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("{:>3}  {:>5} {:>8} {:>3} {:>9}  {}\n", "#", "Done", "Priority", "Get", "Size", "Name");
//|
//|         for (size_t i = 0; i < n; ++i)
//|         {
        {
            let mut i: usize = 0;
            while i < n {
                'cont: {
//|             auto* const file = (*files)[i].get_if<tr_variant::Map>();
                let file = files[i].get_if__2::<tr_variant__Map>();
//|             if (file == nullptr)
//|             {
                if file.is_none() {
//|                 continue;
                    break 'cont;
//|             }
                }
                let file = file.unwrap();
//|
//|             auto const have = file->value_if<int64_t>(TR_KEY_bytes_completed);
                let have = file.value_if::<i64>(TR_KEY_bytes_completed);
//|             auto const length = file->value_if<int64_t>(TR_KEY_length);
                let length = file.value_if::<i64>(TR_KEY_length);
//|             auto const priority = priorities->at(i).value_if<int64_t>();
                // [deviation: remote.1618] short priorities/wanted arrays: a missing entry skips the row instead of panicking (A14-B6)
            let priority = priorities.get(i).and_then(|p| p.value_if__2::<i64>());
//|             auto const wanted = wanteds->at(i).value_if<bool>();
                let wanted = wanteds.get(i).and_then(|w| w.value_if__2::<bool>());
//|             auto const filename = file->value_if<std::string_view>(TR_KEY_name);
                let filename = file.value_if::<&[u8]>(TR_KEY_name);
//|
//|             if (!length || !filename || !have || !priority || !wanted)
//|             {
                if length.is_none() || filename.is_none() || have.is_none() || priority.is_none() || wanted.is_none() {
//|                 continue;
                    break 'cont;
//|             }
                }
                let (length, filename, have, priority, wanted) =
                    (length.unwrap(), filename.unwrap(), have.unwrap(), priority.unwrap(), wanted.unwrap());
//|
//|             static auto constexpr Pristr = [](int64_t p)
//|             {
                let Pristr = |p: i64| -> &'static [u8] {
//|                 switch (p)
//|                 {
                    const PriLow: i64 = TR_PRI_LOW.0 as i64;
                    const PriHigh: i64 = TR_PRI_HIGH.0 as i64;
                    match p {
//|                 case TR_PRI_LOW:
//|                     return "Low"sv;
                        PriLow => return sv!("Low"),
//|                 case TR_PRI_HIGH:
//|                     return "High"sv;
                        PriHigh => return sv!("High"),
//|                 default:
//|                     return "Normal"sv;
                        _ => return sv!("Normal"),
//|                 }
                    }
//|             };
                };
//|
//|             fmt::print(
//|                 "{:3d}: {:>4s}% {:<8s} {:<3s} {:9s}  {:s}\n",
//|                 i,
//|                 strlpercent(100.0 * *have / *length),
//|                 Pristr(*priority),
//|                 *wanted ? "Yes" : "No",
//|                 strlsize(*length),
//|                 *filename);
                // [deviation: remote.202] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!(
                    "{:3}: {:>4}% {:<8} {:<3} {:<9}  {}\n",
                    i,
                    shim::B(&strlpercent(100.0 * (have as f64) / (length as f64))),
                    shim::B(Pristr(priority)),
                    if wanted { "Yes" } else { "No" },
                    shim::B(&strlsize(length)),
                    shim::B(filename)
                );
//|         }
                }
                i = i.wrapping_add(1);
            }
        }
//|     }
    }
//| }
}
//|
//| void print_peers_impl(tr_variant::Vector const& peers)
//| {
fn print_peers_impl(peers: &tr_variant__Vector) {
//|     fmt::print("{:<40s}  {:<12s}  {:<5s} {:>8s}  {:>8s}  {:s}\n", "Address", "Flags", "Done", "Down", "Up", "Client");
    // [deviation: remote.203] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("{:<40}  {:<12}  {:<5} {:>8}  {:>8}  {}\n", "Address", "Flags", "Done", "Down", "Up", "Client");
//|
//|     for (auto const& peer_var : peers)
//|     {
    for peer_var in peers.iter() {
//|         auto* const peer = peer_var.get_if<tr_variant::Map>();
        let peer = peer_var.get_if__2::<tr_variant__Map>();
//|         if (peer == nullptr)
//|         {
        if peer.is_none() {
//|             continue;
            continue;
//|         }
        }
        let peer = peer.unwrap();
//|
//|         auto const address = peer->value_if<std::string_view>(TR_KEY_address);
        let address = peer.value_if::<&[u8]>(TR_KEY_address);
//|         auto const client = peer->value_if<std::string_view>(TR_KEY_client_name);
        let client = peer.value_if::<&[u8]>(TR_KEY_client_name);
//|         auto const flagstr = peer->value_if<std::string_view>(TR_KEY_flag_str);
        let flagstr = peer.value_if::<&[u8]>(TR_KEY_flag_str);
//|         auto const progress = peer->value_if<double>(TR_KEY_progress);
        let progress = peer.value_if::<f64>(TR_KEY_progress);
//|         auto const rate_to_client = peer->value_if<int64_t>(TR_KEY_rate_to_client);
        let rate_to_client = peer.value_if::<i64>(TR_KEY_rate_to_client);
//|         auto const rate_to_peer = peer->value_if<int64_t>(TR_KEY_rate_to_peer);
        let rate_to_peer = peer.value_if::<i64>(TR_KEY_rate_to_peer);
//|
//|         if (address && client && progress && flagstr && rate_to_client && rate_to_peer)
//|         {
        if address.is_some() && client.is_some() && progress.is_some() && flagstr.is_some() && rate_to_client.is_some() && rate_to_peer.is_some() {
            let (address, client, progress, flagstr, rate_to_client, rate_to_peer) = (
                address.unwrap(),
                client.unwrap(),
                progress.unwrap(),
                flagstr.unwrap(),
                rate_to_client.unwrap(),
                rate_to_peer.unwrap(),
            );
//|             fmt::print(
//|                 "{:<40s}  {:<12s}  {:<5s} {:8.1f}  {:8.1f}  {:s}\n",
//|                 *address,
//|                 *flagstr,
//|                 strlpercent(*progress * 100.0),
//|                 Speed{ *rate_to_client, Speed::Units::Byps }.count(Speed::Units::KByps),
//|                 Speed{ *rate_to_peer, Speed::Units::Byps }.count(Speed::Units::KByps),
//|                 *client);
            // [deviation: remote.204] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!(
                "{:<40}  {:<12}  {:<5} {:8.1}  {:8.1}  {}\n",
                shim::B(address),
                shim::B(flagstr),
                shim::B(&strlpercent(progress * 100.0)),
                Speed::new__3(rate_to_client, SpeedUnits::Byps).count(SpeedUnits::KByps),
                Speed::new__3(rate_to_peer, SpeedUnits::Byps).count(SpeedUnits::KByps),
                shim::B(client)
            );
//|         }
        }
//|     }
    }
//| }
}
//|
//| void print_peers(tr_variant::Map const& result)
//| {
fn print_peers(result: &tr_variant__Map) {
//|     auto* const torrents = result.find_if<tr_variant::Vector>(TR_KEY_torrents);
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
//|     if (torrents == nullptr)
//|     {
    if torrents.is_none() {
//|         return;
        return;
//|     }
    }
    let torrents = torrents.unwrap();
//|
//|     for (auto it = std::begin(*torrents), end = std::end(*torrents); it != end; ++it)
//|     {
    {
        let mut end = torrents.len();
        let mut it: usize = 0;
        while it != end {
            'cont: {
//|         auto* const t = it->get_if<tr_variant::Map>();
                let t = torrents[it].get_if__2::<tr_variant__Map>();
//|         if (t == nullptr)
//|         {
                if t.is_none() {
//|             continue;
                    break 'cont;
//|         }
                }
                let t = t.unwrap();
//|
//|         if (auto* peers = t->find_if<tr_variant::Vector>(TR_KEY_peers); peers != nullptr)
//|         {
                { let mut peers = t.find_if__2::<tr_variant__Vector>(TR_KEY_peers);
                if peers.is_some() {
                    let peers = peers.unwrap();
//|             print_peers_impl(*peers);
                    print_peers_impl(peers);
//|
//|             if (it < std::prev(end))
//|             {
                    if it.wrapping_add(1) < end {
//|                 fmt::print("\n");
                        // [deviation: remote.205] fmt::print becomes bprint! (libraries.md 5.1)
                        bprint!("\n");
//|             }
                    }
//|         }
                } }
//|     }
            }
            it = it.wrapping_add(1);
        }
    }
//| }
}
//|
//| void print_pieces_impl(std::string_view const raw, size_t const piece_count)
//| {
fn print_pieces_impl(raw: &[u8], piece_count: usize) {
//|     auto const str = tr_base64_decode(raw);
    let str = tr_base64_decode(raw);
//|     fmt::print("  ");
    // [deviation: remote.206] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("  ");
//|
//|     size_t piece = 0;
    let mut piece: usize = 0;
//|     static size_t constexpr col_width = 0b111111; // 64 - 1
    const col_width: usize = 0b111111; // 64 - 1
//|     for (auto const ch : str)
//|     {
    for &ch in str.iter() {
//|         for (int bit = 0; piece < piece_count && bit < 8; ++bit, ++piece)
//|         {
        { let mut bit: i32 = 0;
            while piece < piece_count && bit < 8 {
//|             fmt::print("{:c}", (ch & (1 << (7 - bit))) != 0 ? '1' : '0');
                // [deviation: remote.207] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("{}", shim::B(&[if ((ch as i32) & (1 << (7 - bit))) != 0 { b'1' } else { b'0' }]));
//|         }
            bit += 1;
            piece = piece.wrapping_add(1);
            } }
//|
//|         fmt::print(" ");
        // [deviation: remote.208] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!(" ");
//|
//|         if ((piece & col_width) == 0) // piece % 64 == 0
//|         {
        if (piece & col_width) == 0 {
//|             fmt::print("\n  ");
            // [deviation: remote.209] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\n  ");
//|         }
        }
//|     }
    }
//|
//|     fmt::print("\n");
    // [deviation: remote.210] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("\n");
//| }
}
//|
//| void print_pieces(tr_variant::Map const& result)
//| {
fn print_pieces(result: &tr_variant__Map) {
//|     auto const* const torrents = result.find_if<tr_variant::Vector>(TR_KEY_torrents);
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
//|     if (torrents == nullptr)
//|     {
    if torrents.is_none() {
//|         return;
        return;
//|     }
    }
    let torrents = torrents.unwrap();
//|
//|     for (auto it = std::cbegin(*torrents), end = std::cend(*torrents); it != end; ++it)
//|     {
    {
        let mut end = torrents.len();
        let mut it: usize = 0;
        while it != end {
            'cont: {
//|         auto const* const t = it->get_if<tr_variant::Map>();
                let t = torrents[it].get_if__2::<tr_variant__Map>();
//|         if (t == nullptr)
//|         {
                if t.is_none() {
//|             continue;
                    break 'cont;
//|         }
                }
                let t = t.unwrap();
//|
//|         auto const piece_count = t->value_if<int64_t>(TR_KEY_piece_count);
                let piece_count = t.value_if::<i64>(TR_KEY_piece_count);
//|         auto const pieces = t->value_if<std::string_view>(TR_KEY_pieces);
                let pieces = t.value_if::<&[u8]>(TR_KEY_pieces);
//|
//|         if (!piece_count || !pieces)
//|         {
                if piece_count.is_none() || pieces.is_none() {
//|             continue;
                    break 'cont;
//|         }
                }
                let (piece_count, pieces) = (piece_count.unwrap(), pieces.unwrap());
//|
//|         TR_ASSERT(*piece_count >= 0);
                TR_ASSERT!(piece_count >= 0);
//|         print_pieces_impl(*pieces, static_cast<size_t>(*piece_count));
                print_pieces_impl(pieces, piece_count as usize);
//|
//|         if (it < std::prev(end))
//|         {
                if it.wrapping_add(1) < end {
//|             fmt::print("\n");
                    // [deviation: remote.211] fmt::print becomes bprint! (libraries.md 5.1)
                    bprint!("\n");
//|         }
                }
//|     }
            }
            it = it.wrapping_add(1);
        }
    }
//| }
}
//|
//| void print_port_test(tr_variant::Map const& result)
//| {
fn print_port_test(result: &tr_variant__Map) {
//|     if (auto is_open = result.value_if<bool>(TR_KEY_port_is_open); is_open)
//|     {
    { let mut is_open = result.value_if::<bool>(TR_KEY_port_is_open);
    if is_open.is_some() {
        let is_open = is_open.unwrap();
//|         fmt::print("Port is open: {:s}\n", *is_open ? "Yes" : "No");
        // [deviation: remote.212] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("Port is open: {}\n", if is_open { "Yes" } else { "No" });
//|     }
    } }
//| }
}
//|
//| void print_torrent_list(tr_variant::Map const& result)
//| {
fn print_torrent_list(result: &tr_variant__Map) {
//|     auto const* const torrents = result.find_if<tr_variant::Vector>(TR_KEY_torrents);
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
//|     if (torrents == nullptr)
//|     {
    if torrents.is_none() {
//|         return;
        return;
//|     }
    }
    let torrents = torrents.unwrap();
//|
//|     fmt::print(
//|         "{:>6s}   {:>5s}  {:>9s}  {:<9s}  {:>8s}  {:>8s}  {:<5s}  {:<11s}  {:<s}\n",
//|         "ID",
//|         "Done",
//|         "Have",
//|         "ETA",
//|         "Up",
//|         "Down",
//|         "Ratio",
//|         "Status",
//|         "Name");
    // [deviation: remote.213] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!(
        "{:>6}   {:>5}  {:>9}  {:<9}  {:>8}  {:>8}  {:<5}  {:<11}  {}\n",
        "ID",
        "Done",
        "Have",
        "ETA",
        "Up",
        "Down",
        "Ratio",
        "Status",
        "Name"
    );
//|
//|     auto tptrs = std::vector<tr_variant::Map const*>{};
    let mut tptrs: Vec<&tr_variant__Map> = Vec::new();
//|     tptrs.reserve(std::size(*torrents));
    tptrs.reserve(torrents.len());
//|     for (auto const& t_var : *torrents)
//|     {
    for t_var in torrents.iter() {
//|         if (auto* t = t_var.get_if<tr_variant::Map>(); t != nullptr && t->value_if<int64_t>(TR_KEY_id))
//|         {
        { let mut t = t_var.get_if__2::<tr_variant__Map>();
        if t.is_some() && t.unwrap().value_if::<i64>(TR_KEY_id).is_some() {
//|             tptrs.push_back(t);
            tptrs.push(t.unwrap());
//|         }
        } }
//|     }
    }
//|
//|     std::sort(
//|         tptrs.begin(),
//|         tptrs.end(),
//|         [](tr_variant::Map const* f, tr_variant::Map const* s)
//|         {
    tptrs.sort_unstable_by(|f, s| {
//|             static auto constexpr Min = std::numeric_limits<int64_t>::min();
        const Min: i64 = i64::MIN;
//|             auto const f_time = f->value_if<int64_t>(TR_KEY_added_date).value_or(Min);
        let f_time = f.value_if::<i64>(TR_KEY_added_date).unwrap_or(Min);
//|             auto const s_time = s->value_if<int64_t>(TR_KEY_added_date).value_or(Min);
        let s_time = s.value_if::<i64>(TR_KEY_added_date).unwrap_or(Min);
//|             return f_time < s_time;
        return f_time.cmp(&s_time);
//|         });
    });
//|
//|     int64_t total_size = 0;
    let mut total_size: i64 = 0;
//|     int64_t total_up = 0;
    let mut total_up: i64 = 0;
//|     int64_t total_down = 0;
    let mut total_down: i64 = 0;
//|     for (auto const& t : tptrs)
//|     {
    for t in tptrs.iter() {
//|         auto o_tor_id = t->value_if<int64_t>(TR_KEY_id);
        let mut o_tor_id = t.value_if::<i64>(TR_KEY_id);
//|         auto o_eta = t->value_if<int64_t>(TR_KEY_eta);
        let mut o_eta = t.value_if::<i64>(TR_KEY_eta);
//|         auto o_status = t->value_if<int64_t>(TR_KEY_status);
        let mut o_status = t.value_if::<i64>(TR_KEY_status);
//|         auto o_up = t->value_if<int64_t>(TR_KEY_rate_upload);
        let mut o_up = t.value_if::<i64>(TR_KEY_rate_upload);
//|         auto o_down = t->value_if<int64_t>(TR_KEY_rate_download);
        let mut o_down = t.value_if::<i64>(TR_KEY_rate_download);
//|         auto o_size_when_done = t->value_if<int64_t>(TR_KEY_size_when_done);
        let mut o_size_when_done = t.value_if::<i64>(TR_KEY_size_when_done);
//|         auto o_left_until_done = t->value_if<int64_t>(TR_KEY_left_until_done);
        let mut o_left_until_done = t.value_if::<i64>(TR_KEY_left_until_done);
//|         auto o_ratio = t->value_if<double>(TR_KEY_upload_ratio);
        let mut o_ratio = t.value_if::<f64>(TR_KEY_upload_ratio);
//|         auto o_name = t->value_if<std::string_view>(TR_KEY_name);
        let mut o_name = t.value_if::<&[u8]>(TR_KEY_name);
//|
//|         if (!o_eta || !o_tor_id || !o_left_until_done || !o_name || !o_down || !o_up || !o_size_when_done || !o_status ||
//|             !o_ratio)
//|         {
        if o_eta.is_none()
            || o_tor_id.is_none()
            || o_left_until_done.is_none()
            || o_name.is_none()
            || o_down.is_none()
            || o_up.is_none()
            || o_size_when_done.is_none()
            || o_status.is_none()
            || o_ratio.is_none()
        {
//|             continue;
            continue;
//|         }
        }
//|
//|         auto const eta = *o_eta;
        let eta = o_eta.unwrap();
//|         auto const up = *o_up;
        let up = o_up.unwrap();
//|         auto const down = *o_down;
        let down = o_down.unwrap();
//|         auto const size_when_done = *o_size_when_done;
        let size_when_done = o_size_when_done.unwrap();
//|         auto const left_until_done = *o_left_until_done;
        let left_until_done = o_left_until_done.unwrap();
//|
//|         auto const eta_str = left_until_done != 0 || eta != -1 ? eta_to_string(eta) : "Done";
        let eta_str: Vec<u8> = if left_until_done != 0 || eta != -1 { eta_to_string(eta) } else { b"Done".to_vec() };
//|         auto const error_mark = t->value_if<int64_t>(TR_KEY_error).value_or(0) != 0 ? '*' : ' ';
        let error_mark: u8 = if t.value_if::<i64>(TR_KEY_error).unwrap_or(0) != 0 { b'*' } else { b' ' };
//|         auto const done_str = size_when_done != 0 ?
//|             strlpercent(100.0 * (size_when_done - left_until_done) / size_when_done) + '%' :
//|             std::string{ "n/a" };
        let done_str: Vec<u8> = if size_when_done != 0 {
            let mut s = strlpercent(100.0 * ((size_when_done - left_until_done) as f64) / (size_when_done as f64));
            s.push(b'%');
            s
        } else {
            b"n/a".to_vec()
        };
//|
//|         fmt::print(
//|             "{:>6d}{:c}  {:>5s}  {:>9s}  {:<9s}  {:8.1f}  {:8.1f}  {:>5s}  {:<11s}  {:<s}\n",
//|             *o_tor_id,
//|             error_mark,
//|             done_str,
//|             strlsize(size_when_done - left_until_done),
//|             eta_str,
//|             Speed{ up, Speed::Units::Byps }.count(Speed::Units::KByps),
//|             Speed{ down, Speed::Units::Byps }.count(Speed::Units::KByps),
//|             strlratio2(*o_ratio),
//|             get_status_string(*t),
//|             *o_name);
        // [deviation: remote.214] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!(
            "{:>6}{}  {:>5}  {:>9}  {:<9}  {:8.1}  {:8.1}  {:>5}  {:<11}  {}\n",
            o_tor_id.unwrap(),
            shim::B(&[error_mark]),
            shim::B(&done_str),
            shim::B(&strlsize(size_when_done - left_until_done)),
            shim::B(&eta_str),
            Speed::new__3(up, SpeedUnits::Byps).count(SpeedUnits::KByps),
            Speed::new__3(down, SpeedUnits::Byps).count(SpeedUnits::KByps),
            shim::B(&strlratio2(o_ratio.unwrap())),
            shim::B(&get_status_string(*t)),
            shim::B(o_name.unwrap())
        );
//|
//|         total_up += up;
        total_up += up;
//|         total_down += down;
        total_down += down;
//|         total_size += size_when_done - left_until_done;
        total_size += size_when_done - left_until_done;
//|     }
    }
//|
//|     fmt::print(
//|         "Sum:            {:>9s}             {:8.1f}  {:8.1f}\n",
//|         strlsize(total_size).c_str(),
//|         Speed{ total_up, Speed::Units::Byps }.count(Speed::Units::KByps),
//|         Speed{ total_down, Speed::Units::Byps }.count(Speed::Units::KByps));
    // [deviation: remote.215] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
    bprint!(
        "Sum:            {:>9}             {:8.1}  {:8.1}\n",
        shim::B(&strlsize(total_size)),
        Speed::new__3(total_up, SpeedUnits::Byps).count(SpeedUnits::KByps),
        Speed::new__3(total_down, SpeedUnits::Byps).count(SpeedUnits::KByps)
    );
//| }
}
//|
//| void print_trackers_impl(tr_variant::Vector const& tracker_stats)
//| {
fn print_trackers_impl(tracker_stats: &tr_variant__Vector) {
//|     for (auto const& t_var : tracker_stats)
//|     {
    for t_var in tracker_stats.iter() {
//|         auto* const t = t_var.get_if<tr_variant::Map>();
        let t = t_var.get_if__2::<tr_variant__Map>();
//|         if (t == nullptr)
//|         {
        let Some(t) = t else {
//|             continue;
            continue;
//|         }
        };
//|
//|         auto const announce_state = t->value_if<int64_t>(TR_KEY_announce_state);
        let announce_state = t.value_if::<i64>(TR_KEY_announce_state);
//|         auto const download_count = t->value_if<int64_t>(TR_KEY_download_count);
        let download_count = t.value_if::<i64>(TR_KEY_download_count);
//|         auto const has_announced = t->value_if<bool>(TR_KEY_has_announced);
        let has_announced = t.value_if::<bool>(TR_KEY_has_announced);
//|         auto const has_scraped = t->value_if<bool>(TR_KEY_has_scraped);
        let has_scraped = t.value_if::<bool>(TR_KEY_has_scraped);
//|         auto const host = t->value_if<std::string_view>(TR_KEY_host);
        let host = t.value_if::<&[u8]>(TR_KEY_host);
//|         auto const is_backup = t->value_if<bool>(TR_KEY_is_backup);
        let is_backup = t.value_if::<bool>(TR_KEY_is_backup);
//|         auto const last_announce_peer_count = t->value_if<int64_t>(TR_KEY_last_announce_peer_count);
        let last_announce_peer_count = t.value_if::<i64>(TR_KEY_last_announce_peer_count);
//|         auto const last_announce_result = t->value_if<std::string_view>(TR_KEY_last_announce_result);
        let last_announce_result = t.value_if::<&[u8]>(TR_KEY_last_announce_result);
//|         auto const last_announce_start_time = t->value_if<int64_t>(TR_KEY_last_announce_start_time);
        let last_announce_start_time = t.value_if::<i64>(TR_KEY_last_announce_start_time);
//|         auto const last_announce_time = t->value_if<int64_t>(TR_KEY_last_announce_time);
        let last_announce_time = t.value_if::<i64>(TR_KEY_last_announce_time);
//|         auto const last_scrape_result = t->value_if<std::string_view>(TR_KEY_last_scrape_result);
        let last_scrape_result = t.value_if::<&[u8]>(TR_KEY_last_scrape_result);
//|         auto const last_scrape_start_time = t->value_if<int64_t>(TR_KEY_last_scrape_start_time);
        let last_scrape_start_time = t.value_if::<i64>(TR_KEY_last_scrape_start_time);
//|         auto const last_scrape_succeeded = t->value_if<bool>(TR_KEY_last_scrape_succeeded);
        let last_scrape_succeeded = t.value_if::<bool>(TR_KEY_last_scrape_succeeded);
//|         auto const last_scrape_time = t->value_if<int64_t>(TR_KEY_last_scrape_time);
        let last_scrape_time = t.value_if::<i64>(TR_KEY_last_scrape_time);
//|         auto const last_scrape_timed_out = t->value_if<bool>(TR_KEY_last_scrape_timed_out);
        let last_scrape_timed_out = t.value_if::<bool>(TR_KEY_last_scrape_timed_out);
//|         auto const leecher_count = t->value_if<int64_t>(TR_KEY_leecher_count);
        let leecher_count = t.value_if::<i64>(TR_KEY_leecher_count);
//|         auto const next_announce_time = t->value_if<int64_t>(TR_KEY_next_announce_time);
        let next_announce_time = t.value_if::<i64>(TR_KEY_next_announce_time);
//|         auto const next_scrape_time = t->value_if<int64_t>(TR_KEY_next_scrape_time);
        let next_scrape_time = t.value_if::<i64>(TR_KEY_next_scrape_time);
//|         auto const scrape_state = t->value_if<int64_t>(TR_KEY_scrape_state);
        let scrape_state = t.value_if::<i64>(TR_KEY_scrape_state);
//|         auto const seeder_count = t->value_if<int64_t>(TR_KEY_seeder_count);
        let seeder_count = t.value_if::<i64>(TR_KEY_seeder_count);
//|         auto const tier = t->value_if<int64_t>(TR_KEY_tier);
        let tier = t.value_if::<i64>(TR_KEY_tier);
//|         auto const tracker_id = t->value_if<int64_t>(TR_KEY_id);
        let tracker_id = t.value_if::<i64>(TR_KEY_id);
//|         auto const last_announce_succeeded = t->value_if<bool>(TR_KEY_last_announce_succeeded);
        let last_announce_succeeded = t.value_if::<bool>(TR_KEY_last_announce_succeeded);
//|         auto const last_announce_timed_out = t->value_if<bool>(TR_KEY_last_announce_timed_out);
        let last_announce_timed_out = t.value_if::<bool>(TR_KEY_last_announce_timed_out);
//|
//|         if (!download_count || !has_announced || !has_scraped || !host || !tracker_id || !is_backup || !announce_state ||
//|             !scrape_state || !last_announce_peer_count || !last_announce_result || !last_announce_start_time ||
//|             !last_announce_succeeded || !last_announce_time || !last_announce_timed_out || !last_scrape_result ||
//|             !last_scrape_start_time || !last_scrape_succeeded || !last_scrape_time || !last_scrape_timed_out ||
//|             !leecher_count || !next_announce_time || !next_scrape_time || !seeder_count || !tier)
//|         {
        let (Some(download_count), Some(has_announced), Some(has_scraped), Some(host), Some(tracker_id), Some(is_backup), Some(announce_state), Some(scrape_state), Some(last_announce_peer_count), Some(last_announce_result), Some(last_announce_start_time), Some(last_announce_succeeded), Some(last_announce_time), Some(last_announce_timed_out), Some(last_scrape_result), Some(last_scrape_start_time), Some(last_scrape_succeeded), Some(last_scrape_time), Some(last_scrape_timed_out), Some(leecher_count), Some(next_announce_time), Some(next_scrape_time), Some(seeder_count), Some(tier)) = (download_count, has_announced, has_scraped, host, tracker_id, is_backup, announce_state, scrape_state, last_announce_peer_count, last_announce_result, last_announce_start_time, last_announce_succeeded, last_announce_time, last_announce_timed_out, last_scrape_result, last_scrape_start_time, last_scrape_succeeded, last_scrape_time, last_scrape_timed_out, leecher_count, next_announce_time, next_scrape_time, seeder_count, tier) else {
//|             continue;
            continue;
//|         }
        };
//|
//|         time_t const now = time(nullptr);
        let now: i64 = shim::time_now();
//|
//|         fmt::print("\n");
// [deviation: remote.251] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("\n");
//|         fmt::print("  Tracker {:d}: {:s}\n", *tracker_id, *host);
// [deviation: remote.252] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Tracker {}: {}\n", tracker_id, shim::B(host));
//|
//|         if (*is_backup)
//|         {
        if is_backup {
//|             fmt::print("  Backup on tier {:d}\n", *tier);
// [deviation: remote.253] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Backup on tier {}\n", tier);
//|             continue;
            continue;
//|         }
        }
//|         fmt::print("  Active in tier {:d}\n", *tier);
// [deviation: remote.254] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  Active in tier {}\n", tier);
//|
//|         if (*has_announced && *announce_state != TR_TRACKER_INACTIVE)
//|         {
        if has_announced && announce_state != TR_TRACKER_INACTIVE.0 as i64 {
//|             auto const timestr = tr_strltime(now - *last_announce_time);
            let timestr = tr_strltime(now - last_announce_time);
//|
//|             if (*last_announce_succeeded)
//|             {
            if last_announce_succeeded {
//|                 fmt::print("  Got a list of {:d} peers {:s} ago\n", *last_announce_peer_count, timestr);
// [deviation: remote.255] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Got a list of {} peers {} ago\n", last_announce_peer_count, shim::B(&timestr));
//|             }
            }
//|             else if (*last_announce_timed_out)
//|             {
            else if last_announce_timed_out {
//|                 fmt::print("  Peer list request timed out; will retry\n");
// [deviation: remote.256] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Peer list request timed out; will retry\n");
//|             }
            }
//|             else
//|             {
            else {
//|                 fmt::print("  Got an error '{:s}' {:s} ago\n", *last_announce_result, timestr);
// [deviation: remote.257] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Got an error '{}' {} ago\n", shim::B(last_announce_result), shim::B(&timestr));
//|             }
            }
//|         }
        }
//|
//|         switch (*announce_state)
//|         {
// [deviation: remote.258] switch on TR_TRACKER_* constants becomes literal arms over the i64 value (show.100 form)
        match announce_state {
//|         case TR_TRACKER_INACTIVE:
            0 /* TR_TRACKER_INACTIVE */ => {
//|             fmt::print("  No updates scheduled\n");
// [deviation: remote.259] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  No updates scheduled\n");
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_TRACKER_WAITING:
            1 /* TR_TRACKER_WAITING */ => {
//|             fmt::print("  Asking for more peers in {:s}\n", tr_strltime(*next_announce_time - now));
// [deviation: remote.260] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for more peers in {}\n", shim::B(&tr_strltime(next_announce_time - now)));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_TRACKER_QUEUED:
            2 /* TR_TRACKER_QUEUED */ => {
//|             fmt::print("  Queued to ask for more peers\n");
// [deviation: remote.261] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Queued to ask for more peers\n");
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_TRACKER_ACTIVE:
            3 /* TR_TRACKER_ACTIVE */ => {
//|             fmt::print("  Asking for more peers now... {:s}\n", tr_strltime(now - *last_announce_start_time));
// [deviation: remote.262] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for more peers now... {}\n", shim::B(&tr_strltime(now - last_announce_start_time)));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         default:
            _ => {}
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
//|         }
        }
//|
//|         if (*has_scraped)
//|         {
        if has_scraped {
//|             auto const timestr = tr_strltime(now - *last_scrape_time);
            let timestr = tr_strltime(now - last_scrape_time);
//|
//|             if (*last_scrape_succeeded)
//|             {
            if last_scrape_succeeded {
//|                 fmt::print("  Tracker had {:d} seeders and {:d} leechers {:s} ago\n", *seeder_count, *leecher_count, timestr);
// [deviation: remote.263] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Tracker had {} seeders and {} leechers {} ago\n", seeder_count, leecher_count, shim::B(&timestr));
//|             }
            }
//|             else if (*last_scrape_timed_out)
//|             {
            else if last_scrape_timed_out {
//|                 fmt::print("  Tracker scrape timed out; will retry\n");
// [deviation: remote.264] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Tracker scrape timed out; will retry\n");
//|             }
            }
//|             else
//|             {
            else {
//|                 fmt::print("  Got a scrape error '{:s}' {:s} ago\n", *last_scrape_result, timestr);
// [deviation: remote.265] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Got a scrape error '{}' {} ago\n", shim::B(last_scrape_result), shim::B(&timestr));
//|             }
            }
//|         }
        }
//|
//|         switch (*scrape_state)
//|         {
// [deviation: remote.266] switch on TR_TRACKER_* constants becomes literal arms over the i64 value (show.100 form)
        match scrape_state {
//|         case TR_TRACKER_WAITING:
            1 /* TR_TRACKER_WAITING */ => {
//|             fmt::print("  Asking for peer counts in {:s}\n", tr_strltime(*next_scrape_time - now));
// [deviation: remote.267] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for peer counts in {}\n", shim::B(&tr_strltime(next_scrape_time - now)));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_TRACKER_QUEUED:
            2 /* TR_TRACKER_QUEUED */ => {
//|             fmt::print("  Queued to ask for peer counts\n");
// [deviation: remote.268] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Queued to ask for peer counts\n");
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_TRACKER_ACTIVE:
            3 /* TR_TRACKER_ACTIVE */ => {
//|             fmt::print("  Asking for peer counts now... {:s}\n", tr_strltime(now - *last_scrape_start_time));
// [deviation: remote.269] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for peer counts now... {}\n", shim::B(&tr_strltime(now - last_scrape_start_time)));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         default: // TR_TRACKER_INACTIVE
            _ => {}
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
//|         }
        }
//|     }
    }
//| }
}
//|
//| void print_trackers(tr_variant::Map const& result)
//| {
fn print_trackers(result: &tr_variant__Map) {
//|     auto const* const torrents = result.find_if<tr_variant::Vector>(TR_KEY_torrents);
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
//|     if (torrents == nullptr)
//|     {
    let Some(torrents) = torrents else {
//|         return;
        return;
//|     }
    };
//|
//|     for (auto it = std::cbegin(*torrents), end = std::cend(*torrents); it != end; ++it)
//|     {
    {
        let mut end = torrents.len();
        let mut it: usize = 0;
        while it != end {
            'cont: {
//|         auto const* const t = it->get_if<tr_variant::Map>();
        let t = torrents[it].get_if__2::<tr_variant__Map>();
//|         if (t == nullptr)
//|         {
        let Some(t) = t else {
//|             continue;
            break 'cont;
//|         }
        };
//|
//|         if (auto const* const tracker_stats = t->find_if<tr_variant::Vector>(TR_KEY_tracker_stats))
//|         {
        if let Some(tracker_stats) = t.find_if__2::<tr_variant__Vector>(TR_KEY_tracker_stats) {
//|             print_trackers_impl(*tracker_stats);
            print_trackers_impl(tracker_stats);
//|
//|             if (it < std::prev(end))
//|             {
            if it.wrapping_add(1) < end {
//|                 fmt::print("\n");
// [deviation: remote.270] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("\n");
//|             }
            }
//|         }
        }
//|     }
            }
            it = it.wrapping_add(1);
        }
    }
//| }
}
//|
//| void print_session(tr_variant::Map const& result)
//| {
fn print_session(result: &tr_variant__Map) {
//|     fmt::print("VERSION\n");
// [deviation: remote.271] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("VERSION\n");
//|
//|     if (auto sv = result.value_if<std::string_view>(TR_KEY_version))
//|     {
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_version) {
//|         fmt::print("  Daemon version: {:s}\n", *sv);
// [deviation: remote.272] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Daemon version: {}\n", shim::B(sv));
//|     }
    }
//|
//|     if (auto i = result.value_if<int64_t>(TR_KEY_rpc_version))
//|     {
    if let Some(i) = result.value_if::<i64>(TR_KEY_rpc_version) {
//|         fmt::print("  RPC version: {:d}\n", *i);
// [deviation: remote.273] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  RPC version: {}\n", i);
//|     }
    }
//|
//|     if (auto i = result.value_if<int64_t>(TR_KEY_rpc_version_minimum))
//|     {
    if let Some(i) = result.value_if::<i64>(TR_KEY_rpc_version_minimum) {
//|         fmt::print("  RPC minimum version: {:d}\n", *i);
// [deviation: remote.274] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  RPC minimum version: {}\n", i);
//|     }
    }
//|
//|     fmt::print("\n");
// [deviation: remote.275] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("\n");
//|
//|     fmt::print("CONFIG\n");
// [deviation: remote.276] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("CONFIG\n");
//|
//|     if (auto sv = result.value_if<std::string_view>(TR_KEY_config_dir))
//|     {
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_config_dir) {
//|         fmt::print("  Configuration directory: {:s}\n", *sv);
// [deviation: remote.277] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Configuration directory: {}\n", shim::B(sv));
//|     }
    }
//|
//|     if (auto sv = result.value_if<std::string_view>(TR_KEY_download_dir))
//|     {
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_download_dir) {
//|         fmt::print("  Download directory: {:s}\n", *sv);
// [deviation: remote.278] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Download directory: {}\n", shim::B(sv));
//|     }
    }
//|
//|     if (auto i = result.value_if<int64_t>(TR_KEY_peer_port))
//|     {
    if let Some(i) = result.value_if::<i64>(TR_KEY_peer_port) {
//|         fmt::print("  Listen port: {:d}\n", *i);
// [deviation: remote.279] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  Listen port: {}\n", i);
//|     }
    }
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_port_forwarding_enabled))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_port_forwarding_enabled) {
//|         fmt::print("  Port forwarding enabled: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.280] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Port forwarding enabled: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_utp_enabled))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_utp_enabled) {
//|         fmt::print("  µTP enabled: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.281] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  µTP enabled: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_dht_enabled))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_dht_enabled) {
//|         fmt::print("  Distributed hash table enabled: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.282] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Distributed hash table enabled: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_lpd_enabled))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_lpd_enabled) {
//|         fmt::print("  Local peer discovery enabled: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.283] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Local peer discovery enabled: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_pex_enabled))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_pex_enabled) {
//|         fmt::print("  Peer exchange allowed: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.284] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Peer exchange allowed: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//|
//|     if (auto sv = result.value_if<std::string_view>(TR_KEY_encryption))
//|     {
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_encryption) {
//|         fmt::print("  Encryption: {:s}\n", *sv);
// [deviation: remote.285] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Encryption: {}\n", shim::B(sv));
//|     }
    }
//|
//|     if (auto i = result.value_if<int64_t>(TR_KEY_cache_size_mib))
//|     {
    if let Some(i) = result.value_if::<i64>(TR_KEY_cache_size_mib) {
//|         fmt::print("  Maximum memory cache size: {:s}\n", Memory{ *i, Memory::Units::MBytes }.to_string());
// [deviation: remote.286] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Maximum memory cache size: {}\n", shim::B(&Memory::new__3(i, MemoryUnits::MBytes).to_string__2()));
//|     }
    }
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_sequential_download))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_sequential_download) {
//|         fmt::print("  Sequential download: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.287] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Sequential download: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//|
//|     auto const alt_enabled = result.value_if<bool>(TR_KEY_alt_speed_enabled);
    let alt_enabled = result.value_if::<bool>(TR_KEY_alt_speed_enabled);
//|     auto const alt_time_enabled = result.value_if<bool>(TR_KEY_alt_speed_time_enabled);
    let alt_time_enabled = result.value_if::<bool>(TR_KEY_alt_speed_time_enabled);
//|     auto const up_enabled = result.value_if<bool>(TR_KEY_speed_limit_up_enabled);
    let up_enabled = result.value_if::<bool>(TR_KEY_speed_limit_up_enabled);
//|     auto const down_enabled = result.value_if<bool>(TR_KEY_speed_limit_down_enabled);
    let down_enabled = result.value_if::<bool>(TR_KEY_speed_limit_down_enabled);
//|     auto const speed_ratio_limited = result.value_if<bool>(TR_KEY_seed_ratio_limited);
    let speed_ratio_limited = result.value_if::<bool>(TR_KEY_seed_ratio_limited);
//|     auto const idle_seeding_limited = result.value_if<bool>(TR_KEY_idle_seeding_limit_enabled);
    let idle_seeding_limited = result.value_if::<bool>(TR_KEY_idle_seeding_limit_enabled);
//|     auto const alt_down = result.value_if<int64_t>(TR_KEY_alt_speed_down);
    let alt_down = result.value_if::<i64>(TR_KEY_alt_speed_down);
//|     auto const alt_up = result.value_if<int64_t>(TR_KEY_alt_speed_up);
    let alt_up = result.value_if::<i64>(TR_KEY_alt_speed_up);
//|     auto const alt_begin = result.value_if<int64_t>(TR_KEY_alt_speed_time_begin);
    let alt_begin = result.value_if::<i64>(TR_KEY_alt_speed_time_begin);
//|     auto const alt_end = result.value_if<int64_t>(TR_KEY_alt_speed_time_end);
    let alt_end = result.value_if::<i64>(TR_KEY_alt_speed_time_end);
//|     auto const alt_day = result.value_if<int64_t>(TR_KEY_alt_speed_time_day);
    let alt_day = result.value_if::<i64>(TR_KEY_alt_speed_time_day);
//|     auto const up_limit = result.value_if<int64_t>(TR_KEY_speed_limit_up);
    let up_limit = result.value_if::<i64>(TR_KEY_speed_limit_up);
//|     auto const down_limit = result.value_if<int64_t>(TR_KEY_speed_limit_down);
    let down_limit = result.value_if::<i64>(TR_KEY_speed_limit_down);
//|     auto const peer_limit = result.value_if<int64_t>(TR_KEY_peer_limit_global);
    let peer_limit = result.value_if::<i64>(TR_KEY_peer_limit_global);
//|     auto const idle_seeding_limit = result.value_if<int64_t>(TR_KEY_idle_seeding_limit);
    let idle_seeding_limit = result.value_if::<i64>(TR_KEY_idle_seeding_limit);
//|     auto const seed_ratio_limit = result.value_if<double>(TR_KEY_seed_ratio_limit);
    let seed_ratio_limit = result.value_if::<f64>(TR_KEY_seed_ratio_limit);
//|
//|     if (alt_down && alt_enabled && alt_begin && alt_time_enabled && alt_end && alt_day && alt_up && peer_limit && down_limit &&
//|         down_enabled && up_limit && up_enabled && seed_ratio_limit && speed_ratio_limited && idle_seeding_limited &&
//|         idle_seeding_limit)
//|     {
    if alt_down.is_some() && alt_enabled.is_some() && alt_begin.is_some() && alt_time_enabled.is_some() && alt_end.is_some() && alt_day.is_some() && alt_up.is_some() && peer_limit.is_some() && down_limit.is_some() && down_enabled.is_some() && up_limit.is_some() && up_enabled.is_some() && seed_ratio_limit.is_some() && speed_ratio_limited.is_some() && idle_seeding_limited.is_some() && idle_seeding_limit.is_some() {
        let (alt_down, alt_enabled, alt_begin, alt_time_enabled, alt_end, alt_day, alt_up, peer_limit, down_limit, down_enabled, up_limit, up_enabled, seed_ratio_limit, speed_ratio_limited, idle_seeding_limited, idle_seeding_limit) = (alt_down.unwrap(), alt_enabled.unwrap(), alt_begin.unwrap(), alt_time_enabled.unwrap(), alt_end.unwrap(), alt_day.unwrap(), alt_up.unwrap(), peer_limit.unwrap(), down_limit.unwrap(), down_enabled.unwrap(), up_limit.unwrap(), up_enabled.unwrap(), seed_ratio_limit.unwrap(), speed_ratio_limited.unwrap(), idle_seeding_limited.unwrap(), idle_seeding_limit.unwrap());
//|         fmt::print("\n");
// [deviation: remote.288] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("\n");
//|         fmt::print("LIMITS\n");
// [deviation: remote.289] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("LIMITS\n");
//|         fmt::print("  Peer limit: {:d}\n", *peer_limit);
// [deviation: remote.290] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  Peer limit: {}\n", peer_limit);
//|
//|         fmt::print("  Default seed ratio limit: {:s}\n", *speed_ratio_limited ? strlratio2(*seed_ratio_limit) : "Unlimited");
// [deviation: remote.291] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Default seed ratio limit: {}\n", shim::B(&if speed_ratio_limited { strlratio2(seed_ratio_limit) } else { b"Unlimited".to_vec() }));
//|
// [deviation: remote.292] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print(
//|             "  Default idle seeding time limit: {:s}\n",
//|             *idle_seeding_limited ? std::to_string(*idle_seeding_limit) + " minutes" : "Unlimited");
        bprint!(
            "  Default idle seeding time limit: {}\n",
            shim::B(&if idle_seeding_limited { [idle_seeding_limit.to_string().into_bytes(), b" minutes".to_vec()].concat() } else { b"Unlimited".to_vec() }));
//|
//|         std::string effective_up_limit;
        let mut effective_up_limit: Vec<u8> = Vec::new();
//|
//|         if (*alt_enabled)
//|         {
        if alt_enabled {
//|             effective_up_limit = Speed{ *alt_up, Speed::Units::KByps }.to_string();
            effective_up_limit = Speed::new__3(alt_up, SpeedUnits::KByps).to_string__2();
//|         }
        }
//|         else if (*up_enabled)
//|         {
        else if up_enabled {
//|             effective_up_limit = Speed{ *up_limit, Speed::Units::KByps }.to_string();
            effective_up_limit = Speed::new__3(up_limit, SpeedUnits::KByps).to_string__2();
//|         }
        }
//|         else
//|         {
        else {
//|             effective_up_limit = "Unlimited"s;
            effective_up_limit = b"Unlimited".to_vec();
//|         }
        }
//|
// [deviation: remote.293] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print(
//|             "  Upload speed limit: {:s} ({:s} limit: {:s}; {:s} turtle limit: {:s})\n",
//|             effective_up_limit,
//|             *up_enabled ? "Enabled" : "Disabled",
//|             Speed{ *up_limit, Speed::Units::KByps }.to_string(),
//|             *alt_enabled ? "Enabled" : "Disabled",
//|             Speed{ *alt_up, Speed::Units::KByps }.to_string());
        bprint!(
            "  Upload speed limit: {} ({} limit: {}; {} turtle limit: {})\n",
            shim::B(&effective_up_limit),
            shim::B(if up_enabled { &b"Enabled"[..] } else { &b"Disabled"[..] }),
            shim::B(&Speed::new__3(up_limit, SpeedUnits::KByps).to_string__2()),
            shim::B(if alt_enabled { &b"Enabled"[..] } else { &b"Disabled"[..] }),
            shim::B(&Speed::new__3(alt_up, SpeedUnits::KByps).to_string__2()));
//|
//|         std::string effective_down_limit;
        let mut effective_down_limit: Vec<u8> = Vec::new();
//|
//|         if (*alt_enabled)
//|         {
        if alt_enabled {
//|             effective_down_limit = Speed{ *alt_down, Speed::Units::KByps }.to_string();
            effective_down_limit = Speed::new__3(alt_down, SpeedUnits::KByps).to_string__2();
//|         }
        }
//|         else if (*down_enabled)
//|         {
        else if down_enabled {
//|             effective_down_limit = Speed{ *down_limit, Speed::Units::KByps }.to_string();
            effective_down_limit = Speed::new__3(down_limit, SpeedUnits::KByps).to_string__2();
//|         }
        }
//|         else
//|         {
        else {
//|             effective_down_limit = "Unlimited"s;
            effective_down_limit = b"Unlimited".to_vec();
//|         }
        }
//|
// [deviation: remote.294] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print(
//|             "  Download speed limit: {:s} ({:s} limit: {:s}; {:s} turtle limit: {:s})\n",
//|             effective_down_limit,
//|             *down_enabled ? "Enabled" : "Disabled",
//|             Speed{ *down_limit, Speed::Units::KByps }.to_string(),
//|             *alt_enabled ? "Enabled" : "Disabled",
//|             Speed{ *alt_down, Speed::Units::KByps }.to_string());
        bprint!(
            "  Download speed limit: {} ({} limit: {}; {} turtle limit: {})\n",
            shim::B(&effective_down_limit),
            shim::B(if down_enabled { &b"Enabled"[..] } else { &b"Disabled"[..] }),
            shim::B(&Speed::new__3(down_limit, SpeedUnits::KByps).to_string__2()),
            shim::B(if alt_enabled { &b"Enabled"[..] } else { &b"Disabled"[..] }),
            shim::B(&Speed::new__3(alt_down, SpeedUnits::KByps).to_string__2()));
//|
//|         if (*alt_time_enabled)
//|         {
        if alt_time_enabled {
// [deviation: remote.295] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print(
//|                 "  Turtle schedule: {:02d}:{:02d} - {:02d}:{:02d}  ",
//|                 *alt_begin / 60,
//|                 *alt_begin % 60,
//|                 *alt_end / 60,
//|                 *alt_end % 60);
            bprint!(
                "  Turtle schedule: {:02}:{:02} - {:02}:{:02}  ",
                alt_begin / 60,
                alt_begin % 60,
                alt_end / 60,
                alt_end % 60);
//|
// [deviation: remote.296] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
//|             if ((*alt_day & TR_SCHED_SUN) != 0)
//|             {
            if (alt_day & TR_SCHED_SUN.0 as i64) != 0 {
//|                 fmt::print("Sun ");
// [deviation: remote.297] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Sun ");
//|             }
            }
//|
// [deviation: remote.298] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
//|             if ((*alt_day & TR_SCHED_MON) != 0)
//|             {
            if (alt_day & TR_SCHED_MON.0 as i64) != 0 {
//|                 fmt::print("Mon ");
// [deviation: remote.299] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Mon ");
//|             }
            }
//|
// [deviation: remote.1600] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
//|             if ((*alt_day & TR_SCHED_TUES) != 0)
//|             {
            if (alt_day & TR_SCHED_TUES.0 as i64) != 0 {
//|                 fmt::print("Tue ");
// [deviation: remote.1601] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Tue ");
//|             }
            }
//|
// [deviation: remote.1602] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
//|             if ((*alt_day & TR_SCHED_WED) != 0)
//|             {
            if (alt_day & TR_SCHED_WED.0 as i64) != 0 {
//|                 fmt::print("Wed ");
// [deviation: remote.1603] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Wed ");
//|             }
            }
//|
// [deviation: remote.1604] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
//|             if ((*alt_day & TR_SCHED_THURS) != 0)
//|             {
            if (alt_day & TR_SCHED_THURS.0 as i64) != 0 {
//|                 fmt::print("Thu ");
// [deviation: remote.1605] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Thu ");
//|             }
            }
//|
// [deviation: remote.1606] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
//|             if ((*alt_day & TR_SCHED_FRI) != 0)
//|             {
            if (alt_day & TR_SCHED_FRI.0 as i64) != 0 {
//|                 fmt::print("Fri ");
// [deviation: remote.1607] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Fri ");
//|             }
            }
//|
// [deviation: remote.1608] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
//|             if ((*alt_day & TR_SCHED_SAT) != 0)
//|             {
            if (alt_day & TR_SCHED_SAT.0 as i64) != 0 {
//|                 fmt::print("Sat ");
// [deviation: remote.1609] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Sat ");
//|             }
            }
//|
//|             fmt::print("\n");
// [deviation: remote.1610] fmt::print without arguments becomes bprint! (libraries.md 5.1)
            bprint!("\n");
//|         }
        }
//|     }
    }
//|
//|     fmt::print("\n");
// [deviation: remote.1611] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("\n");
//|
//|     fmt::print("MISC\n");
// [deviation: remote.1612] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("MISC\n");
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_start_added_torrents))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_start_added_torrents) {
//|         fmt::print("  Autostart added torrents: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.1613] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Autostart added torrents: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//|
//|     if (auto b = result.value_if<bool>(TR_KEY_trash_original_torrent_files))
//|     {
    if let Some(b) = result.value_if::<bool>(TR_KEY_trash_original_torrent_files) {
//|         fmt::print("  Delete automatically added torrents: {:s}\n", *b ? "Yes" : "No");
// [deviation: remote.1614] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Delete automatically added torrents: {}\n", shim::B(if b { &b"Yes"[..] } else { &b"No"[..] }));
//|     }
    }
//| }
}
//|
//| void print_session_stats(tr_variant::Map const& result)
//| {
fn print_session_stats(result: &tr_variant__Map) {
//|     if (auto const* const stats = result.find_if<tr_variant::Map>(TR_KEY_current_stats))
//|     {
    if let Some(stats) = result.find_if__2::<tr_variant__Map>(TR_KEY_current_stats) {
//|         auto const up = stats->value_if<int64_t>(TR_KEY_uploaded_bytes);
        let up = stats.value_if::<i64>(TR_KEY_uploaded_bytes);
//|         auto const down = stats->value_if<int64_t>(TR_KEY_downloaded_bytes);
        let down = stats.value_if::<i64>(TR_KEY_downloaded_bytes);
//|         auto const secs = stats->value_if<int64_t>(TR_KEY_seconds_active);
        let secs = stats.value_if::<i64>(TR_KEY_seconds_active);
//|
//|         if (up && down && secs)
//|         {
        if let (Some(up), Some(down), Some(secs)) = (up, down, secs) {
// [deviation: remote.300] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|             fmt::print("\nCURRENT SESSION\n");
            bprint!("\nCURRENT SESSION\n");
// [deviation: remote.301] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Uploaded:   {:s}\n", strlsize(*up));
            bprint!("  Uploaded:   {}\n", shim::B(&strlsize(up)));
// [deviation: remote.302] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Downloaded: {:s}\n", strlsize(*down));
            bprint!("  Downloaded: {}\n", shim::B(&strlsize(down)));
// [deviation: remote.303] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Ratio:      {:s}\n", strlratio(*up, *down));
            bprint!("  Ratio:      {}\n", shim::B(&strlratio(up, down)));
// [deviation: remote.304] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Duration:   {:s}\n", tr_strltime(*secs));
            bprint!("  Duration:   {}\n", shim::B(&tr_strltime(secs)));
//|         }
        }
//|     }
    }
//|
//|     if (auto const* const stats = result.find_if<tr_variant::Map>(TR_KEY_cumulative_stats))
//|     {
    if let Some(stats) = result.find_if__2::<tr_variant__Map>(TR_KEY_cumulative_stats) {
//|         auto const up = stats->value_if<int64_t>(TR_KEY_uploaded_bytes);
        let up = stats.value_if::<i64>(TR_KEY_uploaded_bytes);
//|         auto const down = stats->value_if<int64_t>(TR_KEY_downloaded_bytes);
        let down = stats.value_if::<i64>(TR_KEY_downloaded_bytes);
//|         auto const secs = stats->value_if<int64_t>(TR_KEY_seconds_active);
        let secs = stats.value_if::<i64>(TR_KEY_seconds_active);
//|         auto const sessions = stats->value_if<int64_t>(TR_KEY_session_count);
        let sessions = stats.value_if::<i64>(TR_KEY_session_count);
//|
//|         if (up && down && secs && sessions)
//|         {
        if let (Some(up), Some(down), Some(secs), Some(sessions)) = (up, down, secs, sessions) {
// [deviation: remote.305] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|             fmt::print("\nTOTAL\n");
            bprint!("\nTOTAL\n");
// [deviation: remote.306] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("  Started {:d} times\n", *sessions);
            bprint!("  Started {} times\n", sessions);
// [deviation: remote.307] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Uploaded:   {:s}\n", strlsize(*up));
            bprint!("  Uploaded:   {}\n", shim::B(&strlsize(up)));
// [deviation: remote.308] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Downloaded: {:s}\n", strlsize(*down));
            bprint!("  Downloaded: {}\n", shim::B(&strlsize(down)));
// [deviation: remote.309] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Ratio:      {:s}\n", strlratio(*up, *down));
            bprint!("  Ratio:      {}\n", shim::B(&strlratio(up, down)));
// [deviation: remote.310] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Duration:   {:s}\n", tr_strltime(*secs));
            bprint!("  Duration:   {}\n", shim::B(&tr_strltime(secs)));
//|         }
        }
//|     }
    }
//| }
}
//|
//| void print_groups(tr_variant::Map const& result)
//| {
fn print_groups(result: &tr_variant__Map) {
//|     auto const* const groups = result.find_if<tr_variant::Vector>(TR_KEY_group);
    let groups = result.find_if__2::<tr_variant__Vector>(TR_KEY_group);
//|     if (groups == nullptr)
//|     {
    let Some(groups) = groups else {
//|         return;
        return;
//|     }
    };
//|
//|     for (auto const& group_var : *groups)
//|     {
    for group_var in groups.iter() {
//|         auto const* const group = group_var.get_if<tr_variant::Map>();
        let group = group_var.get_if__2::<tr_variant__Map>();
//|         if (group == nullptr)
//|         {
        let Some(group) = group else {
//|             continue;
            continue;
//|         }
        };
//|
//|         auto const name = group->value_if<std::string_view>(TR_KEY_name);
        let name = group.value_if::<&[u8]>(TR_KEY_name);
//|         auto const up_enabled = group->value_if<bool>(TR_KEY_speed_limit_up_enabled);
        let up_enabled = group.value_if::<bool>(TR_KEY_speed_limit_up_enabled);
//|         auto const down_enabled = group->value_if<bool>(TR_KEY_speed_limit_down_enabled);
        let down_enabled = group.value_if::<bool>(TR_KEY_speed_limit_down_enabled);
//|         auto const up_limit = group->value_if<int64_t>(TR_KEY_speed_limit_up);
        let up_limit = group.value_if::<i64>(TR_KEY_speed_limit_up);
//|         auto const down_limit = group->value_if<int64_t>(TR_KEY_speed_limit_down);
        let down_limit = group.value_if::<i64>(TR_KEY_speed_limit_down);
//|         auto const honors = group->value_if<bool>(TR_KEY_honors_session_limits);
        let honors = group.value_if::<bool>(TR_KEY_honors_session_limits);
//|         if (name && down_limit && down_enabled && up_limit && up_enabled && honors)
//|         {
        if let (Some(name), Some(down_limit), Some(down_enabled), Some(up_limit), Some(up_enabled), Some(honors)) = (name, down_limit, down_enabled, up_limit, up_enabled, honors) {
// [deviation: remote.311] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("{:s}: ", *name);
            bprint!("{}: ", shim::B(name));
// [deviation: remote.312] fmt::print becomes bprint! over shim::B; the Speed values print through to_string__2 (libraries.md 5.1)
//|             fmt::print(
//|                 "Upload speed limit: {:s}, Download speed limit: {:s}, {:s} session bandwidth limits\n",
//|                 *up_enabled ? Speed{ *up_limit, Speed::Units::KByps }.to_string() : "unlimited"s,
//|                 *down_enabled ? Speed{ *down_limit, Speed::Units::KByps }.to_string() : "unlimited"s,
//|                 *honors ? "honors" : "does not honor");
            bprint!(
                "Upload speed limit: {}, Download speed limit: {}, {} session bandwidth limits\n",
                shim::B(&if up_enabled { Speed::new__3(up_limit, SpeedUnits::KByps).to_string__2() } else { b"unlimited".to_vec() }),
                shim::B(&if down_enabled { Speed::new__3(down_limit, SpeedUnits::KByps).to_string__2() } else { b"unlimited".to_vec() }),
                shim::B(if honors { &b"honors"[..] } else { &b"does not honor"[..] }));
//|         }
        }
//|     }
    }
//| }
}
//|
//| void filter_ids(tr_variant::Map const& result, RemoteConfig& config)
//| {
fn filter_ids(result: &tr_variant__Map, config: &mut RemoteConfig) {
//|     auto const* const torrents = result.find_if<tr_variant::Vector>(TR_KEY_torrents);
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
//|     if (torrents == nullptr)
//|     {
    let Some(torrents) = torrents else {
//|         return;
        return;
//|     }
    };
//|
//|     std::set<int64_t> ids;
    let mut ids: BTreeSet<i64> = BTreeSet::new();
//|
//|     size_t pos = 0;
    let mut pos: usize = 0;
//|     bool negate = false;
    let mut negate = false;
//|     std::string_view arg;
    let mut arg: &[u8] = b"";
//|
//|     if (config.filter[pos] == '~')
//|     {
// [deviation: remote.317] std::string operator[] at size() yields NUL; the filter byte is read with get() and a 0 default
    if config.filter.get(pos) == Some(&b'~') {
//|         ++pos;
        pos = pos.wrapping_add(1);
//|         negate = true;
        negate = true;
//|     }
    }
//|     if (std::size(config.filter) > pos + 1 && config.filter[pos + 1] == ':')
//|     {
    if config.filter.len() > pos.wrapping_add(1) && config.filter[pos.wrapping_add(1)] == b':' {
//|         arg = &config.filter[pos + 2];
        arg = &config.filter[pos.wrapping_add(2)..];
//|     }
    }
//|
//|     for (auto const& t_var : *torrents)
//|     {
    for t_var in torrents.iter() {
//|         auto const* const t = t_var.get_if<tr_variant::Map>();
        let t = t_var.get_if__2::<tr_variant__Map>();
//|         if (t == nullptr)
//|         {
        let Some(t) = t else {
//|             continue;
            continue;
//|         }
        };
//|
//|         auto const tor_id = t->value_if<int64_t>(TR_KEY_id).value_or(-1);
        let tor_id = t.value_if::<i64>(TR_KEY_id).unwrap_or(-1);
//|         if (tor_id < 0)
//|         {
        if tor_id < 0 {
//|             continue;
            continue;
//|         }
        }
//|
//|         bool include = negate;
        let mut include = negate;
//|         auto const status = get_status_string(*t);
        let status = get_status_string(t);
//|         switch (config.filter[pos])
//|         {
// [deviation: remote.317] std::string operator[] at size() yields NUL; the filter byte is read with get() and a 0 default
        match config.filter.get(pos).copied().unwrap_or(0) {
//|         case 'i': // Status = Idle
            b'i' => { // Status = Idle
//|             if (status == "Idle")
//|             {
                if status == b"Idle" {
//|                 include = !include;
                    include = !include;
//|             }
                }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         case 'd': // Downloading (Status is Downloading or Up&Down)
            b'd' => { // Downloading (Status is Downloading or Up&Down)
//|             if (status.find("Down") != std::string::npos)
//|             {
                if shim::sv_find(&status, b"Down") != usize::MAX {
//|                 include = !include;
                    include = !include;
//|             }
                }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         case 'u': // Uploading (Status is Uploading, Up&Down or Seeding
            b'u' => { // Uploading (Status is Uploading, Up&Down or Seeding
//|             if (status.find("Up") != std::string::npos || status == "Seeding")
//|             {
                if shim::sv_find(&status, b"Up") != usize::MAX || status == b"Seeding" {
//|                 include = !include;
                    include = !include;
//|             }
                }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         case 'l': // label
            b'l' => { // label
//|             if (auto* l = t->find_if<tr_variant::Vector>(TR_KEY_labels); l != nullptr)
//|             {
                if let Some(l) = t.find_if__2::<tr_variant__Vector>(TR_KEY_labels) {
//|                 for (auto const& label_var : *l)
//|                 {
                    for label_var in l.iter() {
//|                     if (auto sv = label_var.value_if<std::string_view>(); sv && arg == *sv)
//|                     {
                        if let Some(sv) = label_var.value_if__2::<&[u8]>().filter(|sv| *sv == arg) {
//|                         include = !include;
                            include = !include;
//|                         break;
                            break;
//|                     }
                        }
//|                 }
                    }
//|             }
                }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         case 'n': // Torrent name substring
            b'n' => { // Torrent name substring
//|             if (auto name = t->value_if<std::string_view>(TR_KEY_name); !name)
//|             {
            let Some(name) = t.value_if::<&[u8]>(TR_KEY_name) else {
//|                 continue;
                continue;
//|             }
            };
//|             else if (name->find(arg) != std::string::npos)
//|             {
            if shim::sv_find(name, arg) != usize::MAX {
//|                 include = !include;
                include = !include;
//|             }
            }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         case 'r': // Minimal ratio
            b'r' => { // Minimal ratio
//|             if (auto ratio = t->value_if<double>(TR_KEY_upload_ratio); !ratio)
//|             {
            let Some(ratio) = t.value_if::<f64>(TR_KEY_upload_ratio) else {
//|                 continue;
                continue;
//|             }
            };
//|             else if (*ratio >= std::stof(std::string{ arg }))
//|             {
            // [deviation: remote.1619] malformed ratio filter is reported and exits 1 instead of panicking (A14-B7)
            let Some(stof_value) = parse_ratio_filter(arg) else {
                beprint!("Invalid ratio filter\n");
                std::process::exit(libc::EXIT_FAILURE);
            };
            if ratio >= f64::from(stof_value) {
//|                 include = !include;
                include = !include;
//|             }
            }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         case 'w': // Not all torrent wanted
            b'w' => { // Not all torrent wanted
//|             if (auto total_size = t->value_if<int64_t>(TR_KEY_total_size).value_or(-1); total_size < 0)
//|             {
            let mut total_size = t.value_if::<i64>(TR_KEY_total_size).unwrap_or(-1);
            if total_size < 0 {
//|                 continue;
                continue;
//|             }
            }
//|             else if (auto size_when_done = t->value_if<int64_t>(TR_KEY_size_when_done).value_or(-1); size_when_done < 0)
//|             {
            let mut size_when_done = t.value_if::<i64>(TR_KEY_size_when_done).unwrap_or(-1);
            if size_when_done < 0 {
//|                 continue;
                continue;
//|             }
            }
//|             else if (total_size > size_when_done)
//|             {
            if total_size > size_when_done {
//|                 include = !include;
                include = !include;
//|             }
            }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         default:
            _ => {}
//|             break;
            // [no-equivalent: trailing break; the match arm ends the case]
//|         }
        }
//|
//|         if (include)
//|         {
        if include {
//|             ids.insert(tor_id);
            ids.insert(tor_id);
//|         }
        }
//|     }
    }
//|
//|     auto& res = config.torrent_ids;
    let mut res = &mut config.torrent_ids;
//|     res.clear();
    res.clear();
//|     for (auto const& i : ids)
//|     {
    for i in ids.iter() {
//|         res += std::to_string(i) + ",";
        res.extend_from_slice(&[i.to_string().into_bytes(), b",".to_vec()].concat());
//|     }
    }
//|     if (res.empty())
//|     {
    if res.is_empty() {
//|         res = ","; // no selected torrents
        *res = b",".to_vec(); // no selected torrents
//|     }
    }
//| }
}
//|
//| void print_blocklist_size(tr_variant::Map const& result)
//| {
fn print_blocklist_size(result: &tr_variant__Map) {
//|     if (auto const i = result.value_if<int64_t>(TR_KEY_blocklist_size))
//|     {
    if let Some(i) = result.value_if::<i64>(TR_KEY_blocklist_size) {
// [deviation: remote.318] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("Blocklist size: {:d}\n", *i);
        bprint!("Blocklist size: {}\n", i);
//|     }
    }
//| }
}
//|
// [deviation: remote.319] char const* rpcurl becomes &[u8] (the caller holds the URL as a byte string; it prints without the NUL)
//| int process_response(char const* rpcurl, std::string_view const response, RemoteConfig& config)
//| {
fn process_response(rpcurl: &[u8], response: &[u8], config: &mut RemoteConfig) -> c_int {
//|     if (config.json)
//|     {
    if config.json {
// [deviation: remote.320] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("{:s}\n", response);
        bprint!("{}\n", shim::B(response));
//|         return EXIT_SUCCESS;
        return libc::EXIT_SUCCESS;
//|     }
    }
//|
//|     if (config.debug)
//|     {
    if config.debug {
// [deviation: remote.321] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1)
//|         fmt::print(stderr, "got response (len {:d}):\n--------\n{:s}\n--------\n", std::size(response), response);
        beprint!("got response (len {}):\n--------\n{}\n--------\n", response.len(), shim::B(response));
//|     }
    }
//|
//|     auto parsed = tr_variant_serde::json().inplace().parse(response);
    let mut parsed = tr_variant_serde::json().inplace().parse(response);
//|     if (!parsed)
//|     {
    let Some(mut parsed) = parsed else {
// [deviation: remote.322] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1)
//|         fmt::print(stderr, "Unable to parse response '{}'\n", response);
        beprint!("Unable to parse response '{}'\n", shim::B(response));
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    };
//|     api_compat::convert_incoming_data(*parsed);
    api_compat::convert_incoming_data(&mut parsed);
//|
//|     auto const* const top = parsed->get_if<tr_variant::Map>();
    let top = parsed.get_if::<tr_variant__Map>();
//|     if (!top)
//|     {
    let Some(top) = top else {
// [deviation: remote.323] fmt::print(stderr, ...) becomes beprint! (libraries.md 5.1)
//|         fmt::print(stderr, "Response was not a JSON object\n");
        beprint!("Response was not a JSON object\n");
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    };
//|
//|     if (auto const jsonrpc = top->value_if<std::string_view>(TR_KEY_jsonrpc); jsonrpc != JsonRpc::Version)
//|     {
    if top.value_if::<&[u8]>(TR_KEY_jsonrpc) != Some(Version) {
// [deviation: remote.324] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1)
//|         fmt::print(stderr, "Response was not JSON-RPC {:s}\n", JsonRpc::Version);
        beprint!("Response was not JSON-RPC {}\n", shim::B(Version));
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     if (auto const* const errmap = top->find_if<tr_variant::Map>(TR_KEY_error))
//|     {
    if let Some(errmap) = top.find_if__2::<tr_variant__Map>(TR_KEY_error) {
//|         auto errmsg = std::optional<std::string_view>{};
        let mut errmsg: Option<&[u8]> = None;
//|
//|         if (auto const* const data = errmap->find_if<tr_variant::Map>(TR_KEY_data))
//|         {
        if let Some(data) = errmap.find_if__2::<tr_variant__Map>(TR_KEY_data) {
//|             errmsg = data->value_if<std::string_view>(TR_KEY_error_string);
            errmsg = data.value_if::<&[u8]>(TR_KEY_error_string);
//|         }
        }
//|
//|         if (!errmsg)
//|         {
        if errmsg.is_none() {
//|             errmsg = errmap->value_if<std::string_view>(TR_KEY_message);
            errmsg = errmap.value_if::<&[u8]>(TR_KEY_message);
//|         }
        }
//|
// [deviation: remote.325] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("Error: {:s}\n", errmsg.value_or("unknown error"sv));
        bprint!("Error: {}\n", shim::B(errmsg.unwrap_or(sv!("unknown error"))));
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     auto empty_result = tr_variant::Map{};
    let mut empty_result = tr_variant__Map::default();
//|     auto* result = top->find_if<tr_variant::Map>(TR_KEY_result);
    let mut result = top.find_if__2::<tr_variant__Map>(TR_KEY_result);
//|     result = result ? result : &empty_result;
    result = if result.is_some() { result } else { Some(&empty_result) };
//|
// [deviation: remote.326] the switch on the i64 id is written as literal arms (value of the ID_* constant as an integer literal, named in a comment) with the fall-through flag form
//|     switch (top->value_if<int64_t>(TR_KEY_id).value_or(ID_NOOP))
//|     {
    let __c: i32 = match top.value_if::<i64>(TR_KEY_id).unwrap_or(ID_NOOP as i64) {
        1 => 0, // ID_SESSION
        2 => 1, // ID_STATS
        3 => 2, // ID_DETAILS
        4 => 3, // ID_FILES
        8 => 4, // ID_PEERS
        7 => 5, // ID_LIST
        12 => 6, // ID_TRACKERS
        10 => 7, // ID_PORTTEST
        9 => 8, // ID_PIECES
        6 => 9, // ID_GROUPS
        5 => 10, // ID_FILTER
        13 => 11, // ID_BLOCKLIST
        11 => 12, // ID_TORRENT_ADD
        _ => 13, // default
    };
    'sw: {
//|     case ID_SESSION:
        if __c <= 0 {
//|         print_session(*result);
            print_session(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_STATS:
        if __c <= 1 {
//|         print_session_stats(*result);
            print_session_stats(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_DETAILS:
        if __c <= 2 {
//|         print_details(*result);
            print_details(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_FILES:
        if __c <= 3 {
//|         print_file_list(*result);
            print_file_list(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_PEERS:
        if __c <= 4 {
//|         print_peers(*result);
            print_peers(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_LIST:
        if __c <= 5 {
//|         print_torrent_list(*result);
            print_torrent_list(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_TRACKERS:
        if __c <= 6 {
//|         print_trackers(*result);
            print_trackers(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_PORTTEST:
        if __c <= 7 {
//|         print_port_test(*result);
            print_port_test(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_PIECES:
        if __c <= 8 {
//|         print_pieces(*result);
            print_pieces(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_GROUPS:
        if __c <= 9 {
//|         print_groups(*result);
            print_groups(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_FILTER:
        if __c <= 10 {
//|         filter_ids(*result, config);
            filter_ids(result.unwrap(), config);
//|         break;
            break 'sw;
        }
//|
//|     case ID_BLOCKLIST:
        if __c <= 11 {
//|         print_blocklist_size(*result);
            print_blocklist_size(result.unwrap());
//|         break;
            break 'sw;
        }
//|
//|     case ID_TORRENT_ADD:
        if __c <= 12 {
//|         if (auto* b = result->find_if<tr_variant::Map>(TR_KEY_torrent_added))
//|         {
        if let Some(b) = result.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_torrent_added) {
//|             if (auto const id = b->value_if<int64_t>(TR_KEY_id))
//|             {
            if let Some(id) = b.value_if::<i64>(TR_KEY_id) {
//|                 config.torrent_ids = std::to_string(*id);
                config.torrent_ids = id.to_string().into_bytes();
//|             }
            }
//|         }
        }
        }
//|         [[fallthrough]];
        // [no-equivalent: fallthrough attribute; the flag form falls through by construction]
//|
//|     default:
        if __c <= 13 {
// [deviation: remote.327] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("{:s} returned a successful response\n", rpcurl);
            bprint!("{} returned a successful response\n", shim::B(rpcurl));
//|         break;
            break 'sw;
        }
//|     }
    }
//|
//|     return EXIT_SUCCESS;
    return libc::EXIT_SUCCESS;
//| }
}
//|
//| namespace flush_utils
//| {
mod flush_utils {
    use super::*;
    use libtransmission::{quark::*, rpcimpl::*, variant::*};
    use libtransmission::shim;
//| CURL* tr_curl_easy_init(std::string* writebuf, RemoteConfig& config)
//| {
    // [deviation: remote.651] `RemoteConfig& config` is a raw `*mut RemoteConfig`: curl's header callback writes through the pointer registered here during curl_easy_perform, so no `&mut` may be held (D-070); `std::string* writebuf` is the plain pointer form.
    pub fn tr_curl_easy_init(writebuf: *mut Vec<u8>, config: *mut RemoteConfig) -> *mut CURL {
        // SAFETY: config is the live RemoteConfig the caller registers as header user data; it is only read here, before any transfer runs.
        let cfg = unsafe { &*config };
//|     CURL* curl = curl_easy_init();
        // SAFETY: curl_easy_init has no preconditions.
        let curl = unsafe { curl_easy_init() };
//|     (void)curl_easy_setopt(curl, CURLOPT_USERAGENT, fmt::format("{:s}/{:s}", MyName, LONG_VERSION_STRING).c_str());
        // [deviation: remote.350]
        // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_USERAGENT takes a NUL-terminated string, which is the shim::c_str copy that lives for this statement (libcurl copies it).
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_USERAGENT, shim::c_str(&bformat!("{}/{}", shim::B(MyName), shim::B(LONG_VERSION_STRING))).as_ptr()) };
//|     (void)curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, write_func);
        // SAFETY: libcurl calls this callback with ptr valid for size * nmemb bytes and the user-data pointer registered through curl_easy_setopt, which stays live for the whole transfer.
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, write_func as unsafe extern "C" fn(*mut c_void, usize, usize, *mut c_void) -> usize) };
//|     (void)curl_easy_setopt(curl, CURLOPT_WRITEDATA, writebuf);
        // SAFETY: curl is the live handle from curl_easy_init; writebuf is the caller's live std::string buffer, which write_func casts back and appends to during the transfer; the caller touches it only after curl_easy_perform returns (D-070).
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_WRITEDATA, writebuf as *mut c_void) };
//|     (void)curl_easy_setopt(curl, CURLOPT_HEADERDATA, &config);
        // SAFETY: curl is the live handle from curl_easy_init; config is the caller's live RemoteConfig, which parse_response_header casts back and writes during the transfer; no reference to it is used while the transfer runs (D-070).
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_HEADERDATA, config as *mut c_void) };
//|     (void)curl_easy_setopt(curl, CURLOPT_HEADERFUNCTION, parse_response_header);
        // SAFETY: libcurl calls this callback with ptr valid for size * nmemb bytes and the user-data pointer registered through curl_easy_setopt, which stays live for the whole transfer.
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_HEADERFUNCTION, parse_response_header as unsafe extern "C" fn(*mut c_void, usize, usize, *mut c_void) -> usize) };
//|     (void)curl_easy_setopt(curl, CURLOPT_POST, 1);
        // [upstream-bug: UB-remote-350]
        // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_POST takes a long and the value is passed as an i64.
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_POST, 1i64) };
//|     (void)curl_easy_setopt(curl, CURLOPT_NETRC, CURL_NETRC_OPTIONAL);
        // [upstream-bug: UB-remote-350]
        // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_NETRC takes a long and the value is passed as an i64.
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_NETRC, CURL_NETRC_OPTIONAL as i64) };
//|     (void)curl_easy_setopt(curl, CURLOPT_HTTPAUTH, CURLAUTH_ANY);
        // [upstream-bug: UB-remote-350]
        // [deviation: remote.361]
        // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_HTTPAUTH takes a long and the value is passed as an i64.
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_HTTPAUTH, !(1i64 << 4)) };
//|     (void)curl_easy_setopt(curl, CURLOPT_VERBOSE, config.debug);
        // [upstream-bug: UB-remote-350]
        // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_VERBOSE takes a long and the value is passed as an i64.
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_VERBOSE, cfg.debug as i64) };
//|     (void)curl_easy_setopt(
//|         curl,
//|         CURLOPT_ENCODING,
//|         ""); /* "" tells curl to fill in the blanks with what it was compiled to support */
        // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_ACCEPT_ENCODING takes a NUL-terminated string, here a C literal (libcurl copies it).
        let _ = unsafe { curl_easy_setopt(curl, CURLOPT_ACCEPT_ENCODING, c"".as_ptr()) };
//|
//|     if (auto const& str = config.unix_socket_path; !std::empty(str))
//|     {
        { let str = &cfg.unix_socket_path; if !str.is_empty() {
//|         (void)curl_easy_setopt(curl, CURLOPT_UNIX_SOCKET_PATH, str.c_str());
            // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_UNIX_SOCKET_PATH takes a NUL-terminated string, which is the shim::c_str copy that lives for this statement (libcurl copies it).
            let _ = unsafe { curl_easy_setopt(curl, CURLOPT_UNIX_SOCKET_PATH, shim::c_str(str).as_ptr()) };
//|     }
        } }
//|
//|     if (auto const& str = config.netrc; !std::empty(str))
//|     {
        { let str = &cfg.netrc; if !str.is_empty() {
//|         (void)curl_easy_setopt(curl, CURLOPT_NETRC_FILE, str.c_str());
            // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_NETRC_FILE takes a NUL-terminated string, which is the shim::c_str copy that lives for this statement (libcurl copies it).
            let _ = unsafe { curl_easy_setopt(curl, CURLOPT_NETRC_FILE, shim::c_str(str).as_ptr()) };
//|     }
        } }
//|
//|     if (auto const& str = config.auth; !std::empty(str))
//|     {
        { let str = &cfg.auth; if !str.is_empty() {
//|         (void)curl_easy_setopt(curl, CURLOPT_USERPWD, str.c_str());
            // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_USERPWD takes a NUL-terminated string, which is the shim::c_str copy that lives for this statement (libcurl copies it).
            let _ = unsafe { curl_easy_setopt(curl, CURLOPT_USERPWD, shim::c_str(str).as_ptr()) };
//|     }
        } }
//|
//|     if (config.use_ssl)
//|     {
        // [deviation: remote.1615] --ssl verifies certificates by default (PD-4, D-703); TR_REMOTE_SSL_NO_VERIFY=1 is the opt-out for self-signed setups (A14-B3)
        if cfg.use_ssl && tls_verify_disabled(&tr_env_get_string(b"TR_REMOTE_SSL_NO_VERIFY", b"")) {
//|         // do not verify subject/hostname
//|         (void)curl_easy_setopt(curl, CURLOPT_SSL_VERIFYHOST, 0);
            // [upstream-bug: UB-remote-350]
            // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_SSL_VERIFYHOST takes a long and the value is passed as an i64.
            let _ = unsafe { curl_easy_setopt(curl, CURLOPT_SSL_VERIFYHOST, 0i64) };
//|
//|         // since most certs will be self-signed, do not verify against CA
//|         (void)curl_easy_setopt(curl, CURLOPT_SSL_VERIFYPEER, 0);
            // [upstream-bug: UB-remote-350]
            // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_SSL_VERIFYPEER takes a long and the value is passed as an i64.
            let _ = unsafe { curl_easy_setopt(curl, CURLOPT_SSL_VERIFYPEER, 0i64) };
//|     }
        }
//|
//|     if (auto const& str = config.session_id; !std::empty(str))
//|     {
        { let str = &cfg.session_id; if !str.is_empty() {
//|         auto const h = fmt::format("{:s}: {:s}", TR_RPC_SESSION_ID_HEADER, str);
            // [deviation: remote.351]
            let h = bformat!("{}: {}", shim::B(TR_RPC_SESSION_ID_HEADER), shim::B(str));
//|         auto* const custom_headers = curl_slist_append(nullptr, h.c_str());
            // SAFETY: a null list starts a new slist; the header string is a live NUL-terminated copy.
            let custom_headers = unsafe { curl_slist_append(std::ptr::null_mut(), shim::c_str(&h).as_ptr()) };
//|
//|         (void)curl_easy_setopt(curl, CURLOPT_HTTPHEADER, custom_headers);
            // SAFETY: curl is the live handle from curl_easy_init; custom_headers is the live curl_slist built above, which libcurl does not copy: it is freed by tr_curl_easy_cleanup after curl_easy_cleanup.
            let _ = unsafe { curl_easy_setopt(curl, CURLOPT_HTTPHEADER, custom_headers) };
//|         (void)curl_easy_setopt(curl, CURLOPT_PRIVATE, custom_headers);
            // SAFETY: curl is the live handle from curl_easy_init; custom_headers is stored only as an opaque pointer that tr_curl_easy_cleanup reads back through CURLINFO_PRIVATE; libcurl never dereferences it.
            let _ = unsafe { curl_easy_setopt(curl, CURLOPT_PRIVATE, custom_headers as *mut c_void) };
//|     }
        } }
//|
//|     return curl;
        return curl;
//| }
    }
//|
//| void tr_curl_easy_cleanup(CURL* curl)
//| {
    pub fn tr_curl_easy_cleanup(curl: *mut CURL) {
//|     struct curl_slist* custom_headers = nullptr;
        let mut custom_headers: *mut curl_slist = std::ptr::null_mut();
//|     curl_easy_getinfo(curl, CURLINFO_PRIVATE, &custom_headers);
        // SAFETY: curl is a live easy handle; CURLINFO_PRIVATE writes a pointer into the out parameter.
        unsafe { curl_easy_getinfo(curl, CURLINFO_PRIVATE, &mut custom_headers as *mut *mut curl_slist) };
//|
//|     curl_easy_cleanup(curl);
        // SAFETY: curl is the live easy handle owned by the caller, not used after this call.
        unsafe { curl_easy_cleanup(curl) };
//|
//|     if (custom_headers != nullptr)
//|     {
        if !custom_headers.is_null() {
//|         curl_slist_free_all(custom_headers);
            // SAFETY: custom_headers is the slist returned by curl_slist_append in tr_curl_easy_init.
            unsafe { curl_slist_free_all(custom_headers) };
//|     }
        }
//| }
    }
//|
//| [[nodiscard]] long get_timeout_secs(std::string_view req)
//| {
    pub fn get_timeout_secs(req: &[u8]) -> i64 {
//|     if (tr_strv_contains(req, R"("method":"blocklist-update")") || tr_strv_contains(req, R"("method":"blocklist_update")"))
//|     {
        if tr_strv_contains(req, *b"\"method\":\"blocklist-update\"") || tr_strv_contains(req, *b"\"method\":\"blocklist_update\"") {
//|         return 300L;
            return 300;
//|     }
        }
//|
//|     return 60L; /* default value */
        return 60;
//| }
    }
//| } // namespace flush_utils
}
//|
fn flush(rpcurl: *const c_char, var: &mut tr_variant, config: &mut RemoteConfig) -> c_int {
    flush_attempt(rpcurl, var, config, true)
}

//| int flush(char const* rpcurl, tr_variant* const var, RemoteConfig& config)
//| {
// [deviation: remote.1616] a 409 retries once with the new session id, then fails (bounded instead of recursing forever) (A14-B4)
fn flush_attempt(rpcurl: *const c_char, var: &mut tr_variant, config: &mut RemoteConfig, allow_retry: bool) -> c_int {
//|     using namespace flush_utils;
    use flush_utils::*;
    // [deviation: remote.357] `config` is kept as a raw pointer for the rest of flush: curl's header callback writes through it during curl_easy_perform while this frame is still live (D-070).
    let cfg: *mut RemoteConfig = config;
    // SAFETY: rpcurl is the NUL-terminated URL argument, live for the whole call.
    let rpcurl_sv = unsafe { shim::strings::cstr_to_sv(rpcurl) };
//|
//|     api_compat::convert(*var, config.network_style);
    // SAFETY: cfg is the RemoteConfig pointer the caller derived from its live &mut and no other reference to it is used while this one is live (D-070..D-072).
    libtransmission::api_compat::convert(var, unsafe { (*cfg).network_style });
//|     auto const payload = tr_variant_serde::json().compact().to_string(*var);
    let payload = libtransmission::variant::tr_variant_serde::json().compact().to_string(var);
//|     auto const scheme = config.use_ssl ? "https"sv : "http"sv;
    // SAFETY: cfg is the RemoteConfig pointer the caller derived from its live &mut and no other reference to it is used while this one is live (D-070..D-072).
    let scheme: &[u8] = if unsafe { (*cfg).use_ssl } { sv!("https") } else { sv!("http") };
//|     auto const rpcurl_http = fmt::format("{:s}://{:s}", scheme, rpcurl);
    // [deviation: remote.352]
    let rpcurl_http = bformat!("{}://{}", shim::B(scheme), shim::B(rpcurl_sv));
//|
//|     auto buf = std::string{};
    let mut buf: Vec<u8> = Vec::new();
//|     auto* curl = tr_curl_easy_init(&buf, config);
    let mut curl = flush_utils::tr_curl_easy_init(&mut buf, cfg);
//|     (void)curl_easy_setopt(curl, CURLOPT_URL, rpcurl_http.c_str());
    // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_URL takes a NUL-terminated string, which is the shim::c_str copy that lives for this statement (libcurl copies it).
    let _ = unsafe { curl_easy_setopt(curl, CURLOPT_URL, shim::c_str(&rpcurl_http).as_ptr()) };
//|     (void)curl_easy_setopt(curl, CURLOPT_POSTFIELDS, payload.c_str());
    // [deviation: remote.362] CURLOPT_POSTFIELDS does not copy the data, so the NUL-terminated copy is bound to a local that lives until curl_easy_perform returns.
    let payload_c = shim::c_str(&payload);
    // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_POSTFIELDS takes a NUL-terminated buffer that libcurl does not copy: payload_c stays live until curl_easy_perform returns.
    let _ = unsafe { curl_easy_setopt(curl, CURLOPT_POSTFIELDS, payload_c.as_ptr()) };
//|     (void)curl_easy_setopt(curl, CURLOPT_TIMEOUT, get_timeout_secs(payload));
    // SAFETY: curl is the live handle from curl_easy_init; CURLOPT_TIMEOUT takes a long and the value is passed as an i64.
    let _ = unsafe { curl_easy_setopt(curl, CURLOPT_TIMEOUT, flush_utils::get_timeout_secs(&payload)) };
//|
//|     if (config.debug)
//|     {
    // SAFETY: cfg is the RemoteConfig pointer the caller derived from its live &mut and no other reference to it is used while this one is live (D-070..D-072).
    if unsafe { (*cfg).debug } {
//|         fmt::print(stderr, "posting:\n--------\n{:s}\n--------\n", payload);
        // [deviation: remote.353]
        beprint!("posting:\n--------\n{}\n--------\n", shim::B(&payload));
//|     }
    }
//|
//|     auto status = EXIT_SUCCESS;
    let mut status: c_int = libc::EXIT_SUCCESS;
//|     if (auto const res = curl_easy_perform(curl); res != CURLE_OK)
//|     {
    // SAFETY: curl is the live handle from curl_easy_init and the registered user data outlives the transfer.
    { let res = unsafe { curl_easy_perform(curl) }; if res != CURLE_OK {
//|         fmt::print(stderr, "Unable to send request to '{}': {}\n", rpcurl_http, curl_easy_strerror(res));
        // [deviation: remote.354]
        // SAFETY: curl_easy_strerror returns a static NUL-terminated string.
        let strerror = unsafe { shim::strings::cstr_to_sv(curl_easy_strerror(res)) };
        beprint!("Unable to send request to '{}': {}\n", shim::B(&rpcurl_http), shim::B(strerror));
//|         status |= EXIT_FAILURE;
        status |= libc::EXIT_FAILURE;
//|     }
    }
//|     else
//|     {
    else {
//|         long response;
        let mut response: i64 = 0;
//|         curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &response);
        // SAFETY: curl is the live easy handle; CURLINFO_RESPONSE_CODE writes a long into response.
        unsafe { curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &mut response as *mut i64) };
//|
//|         switch (response)
//|         {
        match response {
//|         case 200:
            200 => {
//|             status |= process_response(rpcurl, buf, config);
                // SAFETY: cfg is the RemoteConfig pointer the caller derived from its live &mut and no other reference to it is used while this one is live (D-070..D-072).
                status |= process_response(rpcurl_sv, &buf, unsafe { &mut *cfg });
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 204:
            204 => {
//|             if (!config.json)
//|             {
                // SAFETY: cfg is the RemoteConfig pointer the caller derived from its live &mut and no other reference to it is used while this one is live (D-070..D-072).
                if !(unsafe { (*cfg).json }) {
//|                 fmt::print("{:s} acknowledged notification\n", rpcurl);
                    // [deviation: remote.355]
                    bprint!("{} acknowledged notification\n", shim::B(rpcurl_sv));
//|             }
                }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 409:
            409 => {
//|             // Session id failed. Our curl header func has already
//|             // pulled the new session id from this response's headers.
//|             // Build a new CURL* and try again
//|             tr_curl_easy_cleanup(curl);
                flush_utils::tr_curl_easy_cleanup(curl);
//|             curl = nullptr;
                curl = std::ptr::null_mut();
//|             status |= flush(rpcurl, var, config);
                if allow_retry {
                    // SAFETY: cfg is the RemoteConfig pointer the caller derived from its live &mut and no other reference to it is used while this one is live (D-070..D-072).
                    let cfg_ref = unsafe { &mut *cfg };
                    status |= flush_attempt(rpcurl, var, cfg_ref, false);
                } else {
                    // [deviation: remote.1616] second 409 in a row: report and fail (A14-B4)
                    beprint!("The server rejected the session id twice; giving up\n");
                    status |= libc::EXIT_FAILURE;
                }
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         default:
            _ => {
//|             fmt::print(stderr, "Unexpected response: {:s}\n", buf);
                // [deviation: remote.356]
                beprint!("Unexpected response: {}\n", shim::B(&buf));
//|             status |= EXIT_FAILURE;
                status |= libc::EXIT_FAILURE;
//|             break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
//|         }
        }
//|     }
    } }
//|
//|     /* cleanup */
//|     if (curl != nullptr)
//|     {
    if !curl.is_null() {
//|         tr_curl_easy_cleanup(curl);
        flush_utils::tr_curl_easy_cleanup(curl);
//|     }
    }
//|
//|     var->clear();
    var.clear();
//|
//|     return status;
    return status;
//| }
}
//|
//| tr_variant::Map& ensure_sset(tr_variant& sset)
//| {
fn ensure_sset(sset: &mut tr_variant) -> &mut tr_variant__Map {
//|     auto* map = sset.get_if<tr_variant::Map>();
//|     if (map == nullptr)
//|     {
//|         sset = tr_variant::Map{ 4U };
//|         map = sset.get_if<tr_variant::Map>();
//|         map->try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
//|         map->try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_set));
//|         map->try_emplace(TR_KEY_id, ID_NOOP);
//|     }
        // [deviation: remote.358] the upstream `map` pointer is not kept across the reassignment: NLL (problem case 3) would extend that borrow to the returned reference, so the existence test is a separate statement and the map is looked up again.
        if sset.get_if::<tr_variant__Map>().is_none() {
            *sset = tr_variant::new__2(tr_variant__Map::new__2(4));
            let map = sset.get_if::<tr_variant__Map>().unwrap();
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_set));
            map.try_emplace(TR_KEY_id, ID_NOOP);
        }
//|
//|     auto* params = map->find_if<tr_variant::Map>(TR_KEY_params);
//|     if (params == nullptr)
//|     {
//|         params = map->insert_or_assign(TR_KEY_params, tr_variant::Map{}).first.get_if<tr_variant::Map>();
//|     }
        // [deviation: remote.358] the upstream `params` pointer (find_if, then insert_or_assign(...).first.get_if) is not kept either, for the same reason: the existence test is a separate statement and the lookup is repeated for the return value.
        let map = sset.get_if::<tr_variant__Map>().unwrap();
        if map.find_if::<tr_variant__Map>(TR_KEY_params).is_none() {
            map.insert_or_assign(TR_KEY_params, tr_variant__Map::new());
        }
//|     return *params;
        map.find_if::<tr_variant__Map>(TR_KEY_params).unwrap()
//| }
}
//|
//| tr_variant::Map& ensure_tset(tr_variant& tset)
//| {
fn ensure_tset(tset: &mut tr_variant) -> &mut tr_variant__Map {
//|     auto* map = tset.get_if<tr_variant::Map>();
//|     if (map == nullptr)
//|     {
//|         tset = tr_variant::Map{ 4U };
//|         map = tset.get_if<tr_variant::Map>();
//|         map->try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
//|         map->try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_set));
//|         map->try_emplace(TR_KEY_id, ID_NOOP);
//|     }
        // [deviation: remote.359] same NLL restructure as remote.358 (ensure_sset).
        if tset.get_if::<tr_variant__Map>().is_none() {
            *tset = tr_variant::new__2(tr_variant__Map::new__2(4));
            let map = tset.get_if::<tr_variant__Map>().unwrap();
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_set));
            map.try_emplace(TR_KEY_id, ID_NOOP);
        }
//|
//|     auto* params = map->find_if<tr_variant::Map>(TR_KEY_params);
//|     if (params == nullptr)
//|     {
//|         params = map->insert_or_assign(TR_KEY_params, tr_variant::Map{ 1 }).first.get_if<tr_variant::Map>();
//|     }
        // [deviation: remote.359] the upstream `params` pointer (find_if, then insert_or_assign(...).first.get_if) is not kept either, for the same reason: the existence test is a separate statement and the lookup is repeated for the return value.
        let map = tset.get_if::<tr_variant__Map>().unwrap();
        if map.find_if::<tr_variant__Map>(TR_KEY_params).is_none() {
            map.insert_or_assign(TR_KEY_params, tr_variant__Map::new__2(1));
        }
//|     return *params;
        map.find_if::<tr_variant__Map>(TR_KEY_params).unwrap()
//| }
}
//|
//| tr_variant::Map& ensure_tadd(tr_variant& tadd)
//| {
fn ensure_tadd(tadd: &mut tr_variant) -> &mut tr_variant__Map {
//|     auto* map = tadd.get_if<tr_variant::Map>();
//|     if (map == nullptr)
//|     {
//|         tadd = tr_variant::Map{ 4U };
//|         map = tadd.get_if<tr_variant::Map>();
//|         map->try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
//|         map->try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_add));
//|         map->try_emplace(TR_KEY_id, ID_TORRENT_ADD);
//|     }
        // [deviation: remote.360] same NLL restructure as remote.358 (ensure_sset).
        if tadd.get_if::<tr_variant__Map>().is_none() {
            *tadd = tr_variant::new__2(tr_variant__Map::new__2(4));
            let map = tadd.get_if::<tr_variant__Map>().unwrap();
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_add));
            map.try_emplace(TR_KEY_id, ID_TORRENT_ADD);
        }
//|
//|     auto* args = map->find_if<tr_variant::Map>(TR_KEY_params);
//|     if (args == nullptr)
//|     {
//|         args = map->insert_or_assign(TR_KEY_params, tr_variant::Map{}).first.get_if<tr_variant::Map>();
//|     }
        // [deviation: remote.360] the upstream `args` pointer (find_if, then insert_or_assign(...).first.get_if) is not kept either, for the same reason: the existence test is a separate statement and the lookup is repeated for the return value.
        let map = tadd.get_if::<tr_variant__Map>().unwrap();
        if map.find_if::<tr_variant__Map>(TR_KEY_params).is_none() {
            map.insert_or_assign(TR_KEY_params, tr_variant__Map::new());
        }
//|     return *args;
        map.find_if::<tr_variant__Map>(TR_KEY_params).unwrap()
//| }
}
//|
//| int process_args(char const* rpcurl, int argc, char const* const* argv, RemoteConfig& config)
//| {
fn process_args(rpcurl: *const c_char, args: &[&std::ffi::CStr], config: &mut RemoteConfig) -> i32 {
//|     auto status = int{ EXIT_SUCCESS };
    let mut status: i32 = libc::EXIT_SUCCESS;
//|     char const* optarg;
    let mut optarg: *const c_char = std::ptr::null();
//|     auto sset = tr_variant{};
    let mut sset = tr_variant::new();
//|     auto tset = tr_variant{};
    let mut tset = tr_variant::new();
//|     auto tadd = tr_variant{};
    let mut tadd = tr_variant::new();
//|     auto rename_from = std::string{};
    let mut rename_from: Vec<u8> = Vec::new();
//|
//|     for (;;)
//|     {
    loop {
//|         int const c = tr_getopt(Usage, argc, argv, std::data(Options), &optarg);
        // [deviation: remote.401]
        let c: i32 = tr_getopt_ptr(shim::strings::c_str(&Usage()).to_bytes(), args, &Options, &mut optarg);
//|         if (c == TR_OPT_DONE)
//|         {
        if c == TR_OPT_DONE as i32 {
//|             break;
            break;
//|         }
        }
//|
//|         auto const optarg_sv = std::string_view{ optarg != nullptr ? optarg : "" };
        // SAFETY: optarg is the non-null NUL-terminated argv string tr_getopt just returned; argv outlives the loop.
        let optarg_sv: &[u8] = if !optarg.is_null() { unsafe { shim::strings::cstr_to_sv(optarg) } } else { b"" };
//|         if (auto const step_mode = get_opt_mode(c); step_mode == MODE_META_COMMAND) /* meta commands */
//|         {
        { let step_mode = get_opt_mode(c); if step_mode == MODE_META_COMMAND {
//|             switch (c)
//|             {
            // [deviation: remote.400]
            match c {
//|             case 'a': /* add torrent */
            97 /* 'a' */ => {
//|                 if (sset.has_value())
//|                 {
                if sset.has_value() {
//|                     status |= flush(rpcurl, &sset, config);
                    status |= flush(rpcurl, &mut sset, config);
//|                 }
                }
//|
//|                 if (tadd.has_value())
//|                 {
                if tadd.has_value() {
//|                     status |= flush(rpcurl, &tadd, config);
                    status |= flush(rpcurl, &mut tadd, config);
//|                 }
                }
//|
//|                 if (auto* tset_map = tset.get_if<tr_variant::Map>(); tset_map != nullptr)
//|                 {
                { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
//|                     auto* const params = tset_map->find_if<tr_variant::Map>(TR_KEY_params);
                    let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|                     TR_ASSERT(params != nullptr);
                    TR_ASSERT!(params.is_some());
//|                     if (params != nullptr)
//|                     {
                    if params.is_some() {
//|                         add_id_arg(*params, config);
                        add_id_arg__2(params.as_mut().unwrap(), config, b"");
//|                         status |= flush(rpcurl, &tset, config);
                        status |= flush(rpcurl, &mut tset, config);
//|                     }
                    }
//|                 }
                }
                }
//|
//|                 ensure_tadd(tadd);
                ensure_tadd(&mut tadd);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'b': /* debug */
            98 /* 'b' */ => {
//|                 config.debug = true;
                config.debug = true;
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'j': /* return output as JSON */
            106 /* 'j' */ => {
//|                 config.json = true;
                config.json = true;
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 968: /* Unix domain socket */
            968 => {
//|                 config.unix_socket_path = optarg_sv;
                config.unix_socket_path = optarg_sv.to_vec();
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'n': /* auth */
            110 /* 'n' */ => {
//|                 config.auth = optarg_sv;
                config.auth = optarg_sv.to_vec();
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 810: /* authenv */
            810 => {
//|                 if (auto const authstr = tr_env_get_string("TR_AUTH"); !std::empty(authstr))
//|                 {
                { let authstr = tr_env_get_string(b"TR_AUTH", b""); if !authstr.is_empty() {
//|                     config.auth = authstr;
                    config.auth = authstr;
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "The TR_AUTH environment variable is not set\n");
                    // [deviation: remote.404]
                    beprint!("The TR_AUTH environment variable is not set\n");
//|                     exit(0);
                    // [deviation: remote.1620] a missing TR_AUTH is a failure exit (A14-B8)
                    std::process::exit(libc::EXIT_FAILURE);
//|                 }
                }
                }
//|
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'N':
            78 /* 'N' */ => {
//|                 config.netrc = optarg_sv;
                config.netrc = optarg_sv.to_vec();
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 820:
            820 => {
//|                 config.use_ssl = true;
                config.use_ssl = true;
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 't': /* set current torrent */
            116 /* 't' */ => {
//|                 if (tadd.has_value())
//|                 {
                if tadd.has_value() {
//|                     status |= flush(rpcurl, &tadd, config);
                    status |= flush(rpcurl, &mut tadd, config);
//|                 }
                }
//|
//|                 if (auto* tset_map = tset.get_if<tr_variant::Map>(); tset_map != nullptr)
//|                 {
                { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
//|                     auto* const params = tset_map->find_if<tr_variant::Map>(TR_KEY_params);
                    let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|                     TR_ASSERT(params != nullptr);
                    TR_ASSERT!(params.is_some());
//|                     if (params != nullptr)
//|                     {
                    if params.is_some() {
//|                         add_id_arg(*params, config);
                        add_id_arg__2(params.as_mut().unwrap(), config, b"");
//|                         status |= flush(rpcurl, &tset, config);
                        status |= flush(rpcurl, &mut tset, config);
//|                     }
                    }
//|                 }
                }
                }
//|
//|                 config.torrent_ids = optarg_sv;
                config.torrent_ids = optarg_sv.to_vec();
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'V': /* show version number */
            86 /* 'V' */ => {
//|                 fmt::print(stderr, "{:s} {:s}\n", MyName, LONG_VERSION_STRING);
                // [deviation: remote.405]
                beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
//|                 exit(0);
                std::process::exit(0);
                }
//|
//|             case 944:
            944 => {
//|                 fmt::print("{:s}\n", std::empty(config.torrent_ids) ? "all" : config.torrent_ids.c_str());
                // [deviation: remote.406]
                bprint!("{}\n", shim::B(if config.torrent_ids.is_empty() { b"all".as_slice() } else { config.torrent_ids.as_slice() }));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case TR_OPT_ERR:
            -1 /* TR_OPT_ERR */ => {
//|                 fmt::print(stderr, "invalid option\n");
                // [deviation: remote.407]
                beprint!("invalid option\n");
//|                 show_usage();
                show_usage();
//|                 status |= EXIT_FAILURE;
                status |= libc::EXIT_FAILURE;
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case TR_OPT_UNK:
            -2 /* TR_OPT_UNK */ => {
//|                 if (auto* tadd_map = tadd.get_if<tr_variant::Map>(); tadd_map != nullptr)
//|                 {
                { let mut tadd_map = tadd.get_if::<tr_variant__Map>(); if tadd_map.is_some() {
//|                     auto* const params = tadd_map->find_if<tr_variant::Map>(TR_KEY_params);
                    let mut params = tadd_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|                     TR_ASSERT(params != nullptr);
                    TR_ASSERT!(params.is_some());
//|                     if (params != nullptr)
//|                     {
                    if params.is_some() {
//|                         if (auto const metainfo = get_encoded_metainfo(optarg); !std::empty(metainfo))
//|                         {
                        { let metainfo = get_encoded_metainfo(optarg); if !metainfo.is_empty() {
//|                             params->try_emplace(TR_KEY_metainfo, metainfo);
                            params.as_mut().unwrap().try_emplace(TR_KEY_metainfo, metainfo);
//|                         }
                        }
//|                         else
//|                         {
                        else {
//|                             params->try_emplace(TR_KEY_filename, optarg_sv);
                            params.as_mut().unwrap().try_emplace(TR_KEY_filename, optarg_sv);
//|                         }
                        }
                        }
//|                     }
                    }
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Unknown option: {:s}\n", optarg_sv);
                    // [deviation: remote.408]
                    beprint!("Unknown option: {}\n", shim::B(optarg_sv));
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|         }
        }
//|         else if (step_mode == MODE_TORRENT_GET)
//|         {
        else if step_mode == MODE_TORRENT_GET {
//|             if (auto* tset_map = tset.get_if<tr_variant::Map>(); tset_map != nullptr)
//|             {
            { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
//|                 auto* const params = tset_map->find_if<tr_variant::Map>(TR_KEY_params);
                let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|                 TR_ASSERT(params != nullptr);
                TR_ASSERT!(params.is_some());
//|                 if (params != nullptr)
//|                 {
                if params.is_some() {
//|                     add_id_arg(*params, config);
                    add_id_arg__2(params.as_mut().unwrap(), config, b"");
//|                     status |= flush(rpcurl, &tset, config);
                    status |= flush(rpcurl, &mut tset, config);
//|                 }
                }
//|             }
            }
            }
//|
//|             auto map = tr_variant::Map{ 3U };
            let mut map = tr_variant__Map::new__2(3);
//|             map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|             map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_get));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_get));
//|
//|             auto params = tr_variant::Map{ 1U };
            let mut params = tr_variant__Map::new__2(1);
//|             auto fields = tr_variant::Vector{};
            let mut fields: tr_variant__Vector = Vec::new();
//|
//|             switch (c)
//|             {
            match c {
//|             case 'F':
            70 /* 'F' */ => {
//|                 config.filter = optarg_sv;
                config.filter = optarg_sv.to_vec();
//|                 map.insert_or_assign(TR_KEY_id, ID_FILTER);
                map.insert_or_assign(TR_KEY_id, ID_FILTER);
//|
//|                 for (auto const& key : DetailsKeys)
//|                 {
                for key in DetailsKeys.iter() {
//|                     fields.emplace_back(tr_variant::unmanaged_string(key));
                    fields.push(tr_variant::unmanaged_string__2(*key));
//|                 }
                }
//|
//|                 add_id_arg(params, config, "all");
                add_id_arg__2(&mut params, config, b"all");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             case 'i':
            105 /* 'i' */ => {
//|                 map.insert_or_assign(TR_KEY_id, ID_DETAILS);
                map.insert_or_assign(TR_KEY_id, ID_DETAILS);
//|
//|                 for (auto const& key : DetailsKeys)
//|                 {
                for key in DetailsKeys.iter() {
//|                     fields.emplace_back(tr_variant::unmanaged_string(key));
                    fields.push(tr_variant::unmanaged_string__2(*key));
//|                 }
                }
//|
//|                 add_id_arg(params, config);
                add_id_arg__2(&mut params, config, b"");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'l':
            108 /* 'l' */ => {
//|                 map.insert_or_assign(TR_KEY_id, ID_LIST);
                map.insert_or_assign(TR_KEY_id, ID_LIST);
//|
//|                 for (auto const& key : ListKeys)
//|                 {
                for key in ListKeys.iter() {
//|                     fields.emplace_back(tr_variant::unmanaged_string(key));
                    fields.push(tr_variant::unmanaged_string__2(*key));
//|                 }
                }
//|
//|                 add_id_arg(params, config, "all");
                add_id_arg__2(&mut params, config, b"all");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 940:
            940 => {
//|                 map.insert_or_assign(TR_KEY_id, ID_FILES);
                map.insert_or_assign(TR_KEY_id, ID_FILES);
//|
//|                 for (auto const& key : FilesKeys)
//|                 {
                for key in FilesKeys.iter() {
//|                     fields.emplace_back(tr_variant::unmanaged_string(key));
                    fields.push(tr_variant::unmanaged_string__2(*key));
//|                 }
                }
//|
//|                 add_id_arg(params, config);
                add_id_arg__2(&mut params, config, b"");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 941:
            941 => {
//|                 map.insert_or_assign(TR_KEY_id, ID_PEERS);
                map.insert_or_assign(TR_KEY_id, ID_PEERS);
//|                 fields.emplace_back(tr_variant::unmanaged_string(TR_KEY_peers));
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_peers));
//|                 add_id_arg(params, config);
                add_id_arg__2(&mut params, config, b"");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 942:
            942 => {
//|                 map.insert_or_assign(TR_KEY_id, ID_PIECES);
                map.insert_or_assign(TR_KEY_id, ID_PIECES);
//|                 fields.emplace_back(tr_variant::unmanaged_string(TR_KEY_pieces));
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_pieces));
//|                 fields.emplace_back(tr_variant::unmanaged_string(TR_KEY_piece_count));
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_piece_count));
//|                 add_id_arg(params, config);
                add_id_arg__2(&mut params, config, b"");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 943:
            943 => {
//|                 map.insert_or_assign(TR_KEY_id, ID_TRACKERS);
                map.insert_or_assign(TR_KEY_id, ID_TRACKERS);
//|                 fields.emplace_back(tr_variant::unmanaged_string(TR_KEY_tracker_stats));
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_tracker_stats));
//|                 add_id_arg(params, config);
                add_id_arg__2(&mut params, config, b"");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 TR_ASSERT_MSG(false, "unhandled value");
                TR_ASSERT_MSG!(false, b"unhandled value");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|
//|             params.insert_or_assign(TR_KEY_fields, std::move(fields));
            params.insert_or_assign(TR_KEY_fields, fields);
//|             map.insert_or_assign(TR_KEY_params, std::move(params));
            map.insert_or_assign(TR_KEY_params, params);
//|             auto top = tr_variant{ std::move(map) };
            let mut top = tr_variant::new__2(map);
//|             status |= flush(rpcurl, &top, config);
            status |= flush(rpcurl, &mut top, config);
//|         }
        }
//|         else if (step_mode == MODE_SESSION_SET)
//|         {
        else if step_mode == MODE_SESSION_SET {
//|             auto& args = ensure_sset(sset);
            let mut args = ensure_sset(&mut sset);
//|
//|             switch (c)
//|             {
            match c {
//|             case 800:
            800 => {
//|                 args.insert_or_assign(TR_KEY_script_torrent_done_filename, optarg_sv);
                args.insert_or_assign(TR_KEY_script_torrent_done_filename, optarg_sv);
//|                 args.insert_or_assign(TR_KEY_script_torrent_done_enabled, true);
                args.insert_or_assign(TR_KEY_script_torrent_done_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 801:
            801 => {
//|                 args.insert_or_assign(TR_KEY_script_torrent_done_enabled, false);
                args.insert_or_assign(TR_KEY_script_torrent_done_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 802:
            802 => {
//|                 args.insert_or_assign(TR_KEY_script_torrent_done_seeding_filename, optarg_sv);
                args.insert_or_assign(TR_KEY_script_torrent_done_seeding_filename, optarg_sv);
//|                 args.insert_or_assign(TR_KEY_script_torrent_done_seeding_enabled, true);
                args.insert_or_assign(TR_KEY_script_torrent_done_seeding_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 803:
            803 => {
//|                 args.insert_or_assign(TR_KEY_script_torrent_done_seeding_enabled, false);
                args.insert_or_assign(TR_KEY_script_torrent_done_seeding_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 970:
            970 => {
//|                 args.insert_or_assign(TR_KEY_alt_speed_enabled, true);
                args.insert_or_assign(TR_KEY_alt_speed_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 971:
            971 => {
//|                 args.insert_or_assign(TR_KEY_alt_speed_enabled, false);
                args.insert_or_assign(TR_KEY_alt_speed_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 972:
            972 => {
//|                 args.insert_or_assign(TR_KEY_alt_speed_down, numarg(optarg_sv));
                args.insert_or_assign(TR_KEY_alt_speed_down, numarg(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 973:
            973 => {
//|                 args.insert_or_assign(TR_KEY_alt_speed_up, numarg(optarg_sv));
                args.insert_or_assign(TR_KEY_alt_speed_up, numarg(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 974:
            974 => {
//|                 args.insert_or_assign(TR_KEY_alt_speed_time_enabled, true);
                args.insert_or_assign(TR_KEY_alt_speed_time_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 975:
            975 => {
//|                 args.insert_or_assign(TR_KEY_alt_speed_time_enabled, false);
                args.insert_or_assign(TR_KEY_alt_speed_time_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 976:
            976 => {
//|                 add_time(args, TR_KEY_alt_speed_time_begin, optarg_sv);
                add_time(args, TR_KEY_alt_speed_time_begin, optarg_sv);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 977:
            977 => {
//|                 add_time(args, TR_KEY_alt_speed_time_end, optarg_sv);
                add_time(args, TR_KEY_alt_speed_time_end, optarg_sv);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 978:
            978 => {
//|                 add_days(args, TR_KEY_alt_speed_time_day, optarg_sv);
                add_days(args, TR_KEY_alt_speed_time_day, optarg_sv);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'c':
            99 /* 'c' */ => {
//|                 args.insert_or_assign(TR_KEY_incomplete_dir, optarg_sv);
                args.insert_or_assign(TR_KEY_incomplete_dir, optarg_sv);
//|                 args.insert_or_assign(TR_KEY_incomplete_dir_enabled, true);
                args.insert_or_assign(TR_KEY_incomplete_dir_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'C':
            67 /* 'C' */ => {
//|                 args.insert_or_assign(TR_KEY_incomplete_dir_enabled, false);
                args.insert_or_assign(TR_KEY_incomplete_dir_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'e':
            101 /* 'e' */ => {
//|                 if (auto val = tr_num_parse<int64_t>(optarg_sv))
//|                 {
                { let mut val = tr_num_parse::<i64>(optarg_sv, None, 10); if val.is_some() {
//|                     args.insert_or_assign(TR_KEY_cache_size_mib, *val);
                    args.insert_or_assign(TR_KEY_cache_size_mib, val.unwrap());
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Argument to '-e'/'--cache' should be an integer");
                    // [deviation: remote.409]
                    beprint!("Argument to '-e'/'--cache' should be an integer");
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 910:
            910 => {
//|                 args.insert_or_assign(TR_KEY_encryption, tr_variant::unmanaged_string("required"sv));
                args.insert_or_assign(TR_KEY_encryption, tr_variant::unmanaged_string(sv!("required")));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 911:
            911 => {
//|                 args.insert_or_assign(TR_KEY_encryption, tr_variant::unmanaged_string("preferred"sv));
                args.insert_or_assign(TR_KEY_encryption, tr_variant::unmanaged_string(sv!("preferred")));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 912:
            912 => {
//|                 args.insert_or_assign(TR_KEY_encryption, tr_variant::unmanaged_string("tolerated"sv));
                args.insert_or_assign(TR_KEY_encryption, tr_variant::unmanaged_string(sv!("tolerated")));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'm':
            109 /* 'm' */ => {
//|                 args.insert_or_assign(TR_KEY_port_forwarding_enabled, true);
                args.insert_or_assign(TR_KEY_port_forwarding_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'M':
            77 /* 'M' */ => {
//|                 args.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
                args.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'o':
            111 /* 'o' */ => {
//|                 args.insert_or_assign(TR_KEY_dht_enabled, true);
                args.insert_or_assign(TR_KEY_dht_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'O':
            79 /* 'O' */ => {
//|                 args.insert_or_assign(TR_KEY_dht_enabled, false);
                args.insert_or_assign(TR_KEY_dht_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 830:
            830 => {
//|                 set_preferred_transports(args, optarg_sv);
                set_preferred_transports(args, optarg_sv);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 831:
            831 => {
//|                 args.insert_or_assign(TR_KEY_utp_enabled, true);
                args.insert_or_assign(TR_KEY_utp_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 832:
            832 => {
//|                 args.insert_or_assign(TR_KEY_utp_enabled, false);
                args.insert_or_assign(TR_KEY_utp_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'p':
            112 /* 'p' */ => {
//|                 args.insert_or_assign(TR_KEY_peer_port, numarg(optarg_sv));
                args.insert_or_assign(TR_KEY_peer_port, numarg(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'P':
            80 /* 'P' */ => {
//|                 args.insert_or_assign(TR_KEY_peer_port_random_on_start, true);
                args.insert_or_assign(TR_KEY_peer_port_random_on_start, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'x':
            120 /* 'x' */ => {
//|                 args.insert_or_assign(TR_KEY_pex_enabled, true);
                args.insert_or_assign(TR_KEY_pex_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'X':
            88 /* 'X' */ => {
//|                 args.insert_or_assign(TR_KEY_pex_enabled, false);
                args.insert_or_assign(TR_KEY_pex_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'y':
            121 /* 'y' */ => {
//|                 args.insert_or_assign(TR_KEY_lpd_enabled, true);
                args.insert_or_assign(TR_KEY_lpd_enabled, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'Y':
            89 /* 'Y' */ => {
//|                 args.insert_or_assign(TR_KEY_lpd_enabled, false);
                args.insert_or_assign(TR_KEY_lpd_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 953:
            953 => {
//|                 if (auto const val = tr_num_parse<double>(optarg_sv))
//|                 {
                { let val = tr_num_parse__2::<f64>(optarg_sv, None); if val.is_some() {
//|                     args.insert_or_assign(TR_KEY_seed_ratio_limit, *val);
                    args.insert_or_assign(TR_KEY_seed_ratio_limit, val.unwrap());
//|                     args.insert_or_assign(TR_KEY_seed_ratio_limited, true);
                    args.insert_or_assign(TR_KEY_seed_ratio_limited, true);
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Argument to '-gsr'/'--global-seedratio' should be a number");
                    // [deviation: remote.410]
                    beprint!("Argument to '-gsr'/'--global-seedratio' should be a number");
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 954:
            954 => {
//|                 args.insert_or_assign(TR_KEY_seed_ratio_limited, false);
                args.insert_or_assign(TR_KEY_seed_ratio_limited, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 958:
            958 => {
//|                 if (auto const val = tr_num_parse<int64_t>(optarg_sv))
//|                 {
                { let val = tr_num_parse::<i64>(optarg_sv, None, 10); if val.is_some() {
//|                     args.insert_or_assign(TR_KEY_idle_seeding_limit, *val);
                    args.insert_or_assign(TR_KEY_idle_seeding_limit, val.unwrap());
//|                     args.insert_or_assign(TR_KEY_idle_seeding_limit_enabled, true);
                    args.insert_or_assign(TR_KEY_idle_seeding_limit_enabled, true);
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Argument to '-gisl'/'--global-idle-seeding-limit' should be an integer");
                    // [deviation: remote.411]
                    beprint!("Argument to '-gisl'/'--global-idle-seeding-limit' should be an integer");
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 959:
            959 => {
//|                 args.insert_or_assign(TR_KEY_idle_seeding_limit_enabled, false);
                args.insert_or_assign(TR_KEY_idle_seeding_limit_enabled, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 990:
            990 => {
//|                 args.insert_or_assign(TR_KEY_start_added_torrents, false);
                args.insert_or_assign(TR_KEY_start_added_torrents, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 991:
            991 => {
//|                 args.insert_or_assign(TR_KEY_start_added_torrents, true);
                args.insert_or_assign(TR_KEY_start_added_torrents, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 992:
            992 => {
//|                 args.insert_or_assign(TR_KEY_trash_original_torrent_files, true);
                args.insert_or_assign(TR_KEY_trash_original_torrent_files, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 993:
            993 => {
//|                 args.insert_or_assign(TR_KEY_trash_original_torrent_files, false);
                args.insert_or_assign(TR_KEY_trash_original_torrent_files, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 TR_ASSERT_MSG(false, "unhandled value");
                TR_ASSERT_MSG!(false, b"unhandled value");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|         }
        }
//|         else if (step_mode == (MODE_SESSION_SET | MODE_TORRENT_SET))
//|         {
        else if step_mode == (MODE_SESSION_SET | MODE_TORRENT_SET) {
//|             tr_variant::Map* targs = nullptr;
            let mut targs: *mut tr_variant__Map = std::ptr::null_mut();
//|             tr_variant::Map* sargs = nullptr;
            let mut sargs: *mut tr_variant__Map = std::ptr::null_mut();
//|
//|             if (!std::empty(config.torrent_ids))
//|             {
            if !config.torrent_ids.is_empty() {
//|                 targs = &ensure_tset(tset);
                targs = ensure_tset(&mut tset) as *mut tr_variant__Map;
//|             }
            }
//|             else
//|             {
            else {
//|                 sargs = &ensure_sset(sset);
                sargs = ensure_sset(&mut sset) as *mut tr_variant__Map;
//|             }
            }
//|
//|             switch (c)
//|             {
            match c {
//|             case 'd':
            100 /* 'd' */ => {
//|                 if (targs != nullptr)
//|                 {
                if !targs.is_null() {
//|                     targs->insert_or_assign(TR_KEY_download_limit, numarg(optarg_sv));
                    // SAFETY: targs is non-null here and points at the map ensure_tset returned, which lives in tset for the whole iteration.
                    unsafe { (*targs).insert_or_assign(TR_KEY_download_limit, numarg(optarg_sv)); }
//|                     targs->insert_or_assign(TR_KEY_download_limited, true);
                    // SAFETY: targs is non-null here and points at the map ensure_tset returned, which lives in tset for the whole iteration.
                    unsafe { (*targs).insert_or_assign(TR_KEY_download_limited, true); }
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     sargs->insert_or_assign(TR_KEY_speed_limit_down, numarg(optarg_sv));
                    // SAFETY: sargs is non-null here and points at the map ensure_sset returned, which lives in sset for the whole iteration.
                    unsafe { (*sargs).insert_or_assign(TR_KEY_speed_limit_down, numarg(optarg_sv)); }
//|                     sargs->insert_or_assign(TR_KEY_speed_limit_down_enabled, true);
                    // SAFETY: sargs is non-null here and points at the map ensure_sset returned, which lives in sset for the whole iteration.
                    unsafe { (*sargs).insert_or_assign(TR_KEY_speed_limit_down_enabled, true); }
//|                 }
                }
//|
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'D':
            68 /* 'D' */ => {
//|                 if (targs != nullptr)
//|                 {
                if !targs.is_null() {
//|                     targs->insert_or_assign(TR_KEY_download_limited, false);
                    // SAFETY: targs is non-null here and points at the map ensure_tset returned, which lives in tset for the whole iteration.
                    unsafe { (*targs).insert_or_assign(TR_KEY_download_limited, false); }
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     sargs->insert_or_assign(TR_KEY_speed_limit_down_enabled, false);
                    // SAFETY: sargs is non-null here and points at the map ensure_sset returned, which lives in sset for the whole iteration.
                    unsafe { (*sargs).insert_or_assign(TR_KEY_speed_limit_down_enabled, false); }
//|                 }
                }
//|
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'u':
            117 /* 'u' */ => {
//|                 if (targs != nullptr)
//|                 {
                if !targs.is_null() {
//|                     targs->insert_or_assign(TR_KEY_upload_limit, numarg(optarg_sv));
                    // SAFETY: targs is non-null here and points at the map ensure_tset returned, which lives in tset for the whole iteration.
                    unsafe { (*targs).insert_or_assign(TR_KEY_upload_limit, numarg(optarg_sv)); }
//|                     targs->insert_or_assign(TR_KEY_upload_limited, true);
                    // SAFETY: targs is non-null here and points at the map ensure_tset returned, which lives in tset for the whole iteration.
                    unsafe { (*targs).insert_or_assign(TR_KEY_upload_limited, true); }
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     sargs->insert_or_assign(TR_KEY_speed_limit_up, numarg(optarg_sv));
                    // SAFETY: sargs is non-null here and points at the map ensure_sset returned, which lives in sset for the whole iteration.
                    unsafe { (*sargs).insert_or_assign(TR_KEY_speed_limit_up, numarg(optarg_sv)); }
//|                     sargs->insert_or_assign(TR_KEY_speed_limit_up_enabled, true);
                    // SAFETY: sargs is non-null here and points at the map ensure_sset returned, which lives in sset for the whole iteration.
                    unsafe { (*sargs).insert_or_assign(TR_KEY_speed_limit_up_enabled, true); }
//|                 }
                }
//|
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'U':
            85 /* 'U' */ => {
//|                 if (targs != nullptr)
//|                 {
                if !targs.is_null() {
//|                     targs->insert_or_assign(TR_KEY_upload_limited, false);
                    // SAFETY: targs is non-null here and points at the map ensure_tset returned, which lives in tset for the whole iteration.
                    unsafe { (*targs).insert_or_assign(TR_KEY_upload_limited, false); }
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     sargs->insert_or_assign(TR_KEY_speed_limit_up_enabled, false);
                    // SAFETY: sargs is non-null here and points at the map ensure_sset returned, which lives in sset for the whole iteration.
                    unsafe { (*sargs).insert_or_assign(TR_KEY_speed_limit_up_enabled, false); }
//|                 }
                }
//|
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 930:
            930 => {
//|                 if (auto const val = tr_num_parse<int64_t>(optarg_sv))
//|                 {
                { let val = tr_num_parse::<i64>(optarg_sv, None, 10); if val.is_some() {
//|                     if (targs != nullptr)
//|                     {
                    if !targs.is_null() {
//|                         targs->insert_or_assign(TR_KEY_peer_limit, *val);
                        // SAFETY: targs is non-null here and points at the map ensure_tset returned, which lives in tset for the whole iteration.
                        unsafe { (*targs).insert_or_assign(TR_KEY_peer_limit, val.unwrap()); }
//|                     }
                    }
//|                     else
//|                     {
                    else {
//|                         sargs->insert_or_assign(TR_KEY_peer_limit_global, *val);
                        // SAFETY: sargs is non-null here and points at the map ensure_sset returned, which lives in sset for the whole iteration.
                        unsafe { (*sargs).insert_or_assign(TR_KEY_peer_limit_global, val.unwrap()); }
//|                     }
                    }
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Argument to '-pr'/'--peers' should be an integer");
                    // [deviation: remote.412]
                    beprint!("Argument to '-pr'/'--peers' should be an integer");
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 TR_ASSERT_MSG(false, "unhandled value");
                TR_ASSERT_MSG!(false, b"unhandled value");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|         }
        }
//|         else if (step_mode == MODE_TORRENT_SET)
//|         {
        else if step_mode == MODE_TORRENT_SET {
//|             tr_variant::Map& args = ensure_tset(tset);
            let args = ensure_tset(&mut tset);
//|
//|             switch (c)
//|             {
            match c {
//|             case 712:
            712 => {
//|                 if (auto const val = tr_num_parse<int64_t>(optarg_sv))
//|                 {
                { let val = tr_num_parse::<i64>(optarg_sv, None, 10); if val.is_some() {
//|                     auto* list = args.find_if<tr_variant::Vector>(TR_KEY_tracker_remove);
                    let mut list = args.find_if::<tr_variant__Vector>(TR_KEY_tracker_remove);
//|                     if (list == nullptr)
//|                     {
                    if list.is_none() {
//|                         list = args.insert_or_assign(TR_KEY_tracker_remove, tr_variant::make_vector(1))
//|                                    .first.get_if<tr_variant::Vector>();
                                   list = args.insert_or_assign(TR_KEY_tracker_remove, tr_variant::make_vector(1)).0.get_if::<tr_variant__Vector>();
//|                     }
                    }
//|                     list->emplace_back(*val);
                    list.as_mut().unwrap().push(tr_variant::new__2(val.unwrap()));
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Argument to '-tr'/'--tracker-remove' should be an integer");
                    // [deviation: remote.413]
                    beprint!("Argument to '-tr'/'--tracker-remove' should be an integer");
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 950:
            950 => {
//|                 if (auto const val = tr_num_parse<double>(optarg_sv))
//|                 {
                { let val = tr_num_parse__2::<f64>(optarg_sv, None); if val.is_some() {
//|                     args.insert_or_assign(TR_KEY_seed_ratio_limit, *val);
                    args.insert_or_assign(TR_KEY_seed_ratio_limit, val.unwrap());
//|                     args.insert_or_assign(TR_KEY_seed_ratio_mode, TR_RATIOLIMIT_SINGLE);
                    args.insert_or_assign(TR_KEY_seed_ratio_mode, TR_RATIOLIMIT_SINGLE);
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Argument to '-sr'/'--seedratio' should be a number");
                    // [deviation: remote.414]
                    beprint!("Argument to '-sr'/'--seedratio' should be a number");
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 951:
            951 => {
//|                 args.insert_or_assign(TR_KEY_seed_ratio_mode, TR_RATIOLIMIT_GLOBAL);
                args.insert_or_assign(TR_KEY_seed_ratio_mode, TR_RATIOLIMIT_GLOBAL);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 952:
            952 => {
//|                 args.insert_or_assign(TR_KEY_seed_ratio_mode, TR_RATIOLIMIT_UNLIMITED);
                args.insert_or_assign(TR_KEY_seed_ratio_mode, TR_RATIOLIMIT_UNLIMITED);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 955:
            955 => {
//|                 if (auto const val = tr_num_parse<int64_t>(optarg_sv))
//|                 {
                { let val = tr_num_parse::<i64>(optarg_sv, None, 10); if val.is_some() {
//|                     args.insert_or_assign(TR_KEY_seed_idle_limit, *val);
                    args.insert_or_assign(TR_KEY_seed_idle_limit, val.unwrap());
//|                     args.insert_or_assign(TR_KEY_seed_idle_mode, TR_IDLELIMIT_SINGLE);
                    args.insert_or_assign(TR_KEY_seed_idle_mode, TR_IDLELIMIT_SINGLE);
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     fmt::print(stderr, "Argument to '-isl'/'--idle-seeding-limit' should be an integer");
                    // [deviation: remote.415]
                    beprint!("Argument to '-isl'/'--idle-seeding-limit' should be an integer");
//|                     status |= EXIT_FAILURE;
                    status |= libc::EXIT_FAILURE;
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 956:
            956 => {
//|                 args.insert_or_assign(TR_KEY_seed_idle_mode, TR_IDLELIMIT_GLOBAL);
                args.insert_or_assign(TR_KEY_seed_idle_mode, TR_IDLELIMIT_GLOBAL);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 957:
            957 => {
//|                 args.insert_or_assign(TR_KEY_seed_idle_mode, TR_IDLELIMIT_UNLIMITED);
                args.insert_or_assign(TR_KEY_seed_idle_mode, TR_IDLELIMIT_UNLIMITED);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 984:
            984 => {
//|                 args.insert_or_assign(TR_KEY_honors_session_limits, true);
                args.insert_or_assign(TR_KEY_honors_session_limits, true);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 985:
            985 => {
//|                 args.insert_or_assign(TR_KEY_honors_session_limits, false);
                args.insert_or_assign(TR_KEY_honors_session_limits, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 TR_ASSERT_MSG(false, "unhandled value");
                TR_ASSERT_MSG!(false, b"unhandled value");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|         }
        }
//|         else if (step_mode == (MODE_TORRENT_SET | MODE_TORRENT_ADD))
//|         {
        else if step_mode == (MODE_TORRENT_SET | MODE_TORRENT_ADD) {
//|             tr_variant::Map& args = tadd.has_value() ? ensure_tadd(tadd) : ensure_tset(tset);
            let args = if tadd.has_value() { ensure_tadd(&mut tadd) } else { ensure_tset(&mut tset) };
//|
//|             switch (c)
//|             {
            match c {
//|             case 'g':
            103 /* 'g' */ => {
//|                 args.insert_or_assign(TR_KEY_files_wanted, make_files_list(optarg_sv));
                args.insert_or_assign(TR_KEY_files_wanted, make_files_list(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'G':
            71 /* 'G' */ => {
//|                 args.insert_or_assign(TR_KEY_files_unwanted, make_files_list(optarg_sv));
                args.insert_or_assign(TR_KEY_files_unwanted, make_files_list(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'L':
            76 /* 'L' */ => {
//|                 add_labels(args, optarg_sv);
                add_labels(args, optarg_sv);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 730:
            730 => {
//|                 set_group(args, optarg_sv);
                set_group(args, optarg_sv);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 731:
            731 => {
//|                 set_group(args, ""sv);
                set_group(args, sv!(""));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 900:
            900 => {
//|                 args.insert_or_assign(TR_KEY_priority_high, make_files_list(optarg_sv));
                args.insert_or_assign(TR_KEY_priority_high, make_files_list(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 901:
            901 => {
//|                 args.insert_or_assign(TR_KEY_priority_normal, make_files_list(optarg_sv));
                args.insert_or_assign(TR_KEY_priority_normal, make_files_list(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 902:
            902 => {
//|                 args.insert_or_assign(TR_KEY_priority_low, make_files_list(optarg_sv));
                args.insert_or_assign(TR_KEY_priority_low, make_files_list(optarg_sv));
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 700:
            700 => {
//|                 args.insert_or_assign(TR_KEY_bandwidth_priority, 1);
                args.insert_or_assign(TR_KEY_bandwidth_priority, 1);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 701:
            701 => {
//|                 args.insert_or_assign(TR_KEY_bandwidth_priority, 0);
                args.insert_or_assign(TR_KEY_bandwidth_priority, 0);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 702:
            702 => {
//|                 args.insert_or_assign(TR_KEY_bandwidth_priority, -1);
                args.insert_or_assign(TR_KEY_bandwidth_priority, -1);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 710:
            710 => {
//|                 {
                {
//|                     auto* list = args.find_if<tr_variant::Vector>(TR_KEY_tracker_add);
                    let mut list = args.find_if::<tr_variant__Vector>(TR_KEY_tracker_add);
//|                     if (list == nullptr)
//|                     {
                    if list.is_none() {
//|                         list = args.insert_or_assign(TR_KEY_tracker_add, tr_variant::make_vector(1))
//|                                    .first.get_if<tr_variant::Vector>();
                                   list = args.insert_or_assign(TR_KEY_tracker_add, tr_variant::make_vector(1)).0.get_if::<tr_variant__Vector>();
//|                     }
                    }
//|                     list->emplace_back(optarg_sv);
                    list.as_mut().unwrap().push(tr_variant::new__2(optarg_sv));
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 TR_ASSERT_MSG(false, "unhandled value");
                TR_ASSERT_MSG!(false, b"unhandled value");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|         }
        }
//|         else if (step_mode == (MODE_SESSION_SET | MODE_TORRENT_SET | MODE_TORRENT_ADD))
//|         {
        else if step_mode == (MODE_SESSION_SET | MODE_TORRENT_SET | MODE_TORRENT_ADD) {
//|             tr_variant::Map& args = [&]() -> tr_variant::Map&
//|             {
            // [deviation: remote.403]
            let tadd__p: *mut tr_variant = &mut tadd;
            let tset__p: *mut tr_variant = &mut tset;
            let sset__p: *mut tr_variant = &mut sset;
            let config__p: *const RemoteConfig = &*config;
            let args: &mut tr_variant__Map = (move || -> &mut tr_variant__Map {
                // SAFETY: tadd, tset, sset and config outlive this immediately-called closure, as with upstream's [&] capture, and no other reference to them is live during the call.
                let (tadd, tset, sset, config) = unsafe { (&mut *tadd__p, &mut *tset__p, &mut *sset__p, &*config__p) };
//|                 if (tadd.has_value())
//|                 {
                if tadd.has_value() {
//|                     return ensure_tadd(tadd);
                    return ensure_tadd(tadd);
//|                 }
                }
//|                 if (!std::empty(config.torrent_ids))
//|                 {
                if !config.torrent_ids.is_empty() {
//|                     return ensure_tset(tset);
                    return ensure_tset(tset);
//|                 }
                }
//|                 return ensure_sset(sset);
                return ensure_sset(sset);
//|             }();
            })();
//|
//|             switch (c)
//|             {
            match c {
//|             case 994:
            994 => {
//|                 args.insert_or_assign(TR_KEY_sequential_download, true);
                args.insert_or_assign(TR_KEY_sequential_download, true);
//|                 if (optarg != nullptr)
//|                 {
                if !optarg.is_null() {
//|                     args.insert_or_assign(TR_KEY_sequential_download_from_piece, numarg(optarg_sv));
                    args.insert_or_assign(TR_KEY_sequential_download_from_piece, numarg(optarg_sv));
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 995:
            995 => {
//|                 args.insert_or_assign(TR_KEY_sequential_download, false);
                args.insert_or_assign(TR_KEY_sequential_download, false);
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 TR_ASSERT_MSG(false, "unhandled value");
                TR_ASSERT_MSG!(false, b"unhandled value");
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|         }
        }
//|         else if (step_mode == MODE_TORRENT_REMOVE)
//|         {
        else if step_mode == MODE_TORRENT_REMOVE {
//|             auto params = tr_variant::Map{ 2U };
            let mut params = tr_variant__Map::new__2(2);
//|             params.try_emplace(TR_KEY_delete_local_data, c == 840);
            params.try_emplace(TR_KEY_delete_local_data, c == 840);
//|             add_id_arg(params, config);
            add_id_arg__2(&mut params, config, b"");
//|
//|             auto map = tr_variant::Map{ 3U };
            let mut map = tr_variant__Map::new__2(3);
//|             map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|             map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_remove));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_remove));
//|             map.try_emplace(TR_KEY_params, std::move(params));
            map.try_emplace(TR_KEY_params, params);
//|
//|             auto top = tr_variant{ std::move(map) };
            let mut top = tr_variant::new__2(map);
//|             status |= flush(rpcurl, &top, config);
            status |= flush(rpcurl, &mut top, config);
//|         }
        }
//|         else if (step_mode == MODE_TORRENT_START_STOP)
//|         {
        else if step_mode == MODE_TORRENT_START_STOP {
//|             auto const is_stop = c == 'S';
            let is_stop = c == 83 /* 'S' */;
//|             if (auto* tadd_map = tadd.get_if<tr_variant::Map>(); tadd_map != nullptr)
//|             {
            { let mut tadd_map = tadd.get_if::<tr_variant__Map>(); if tadd_map.is_some() {
//|                 auto* const params = tadd_map->find_if<tr_variant::Map>(TR_KEY_params);
                let mut params = tadd_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|                 TR_ASSERT(params != nullptr);
                TR_ASSERT!(params.is_some());
//|                 if (params != nullptr)
//|                 {
                if params.is_some() {
//|                     params->insert_or_assign(TR_KEY_paused, is_stop);
                    params.as_mut().unwrap().insert_or_assign(TR_KEY_paused, is_stop);
//|                 }
                }
//|             }
            }
//|             else
//|             {
            else {
//|                 auto params = tr_variant::Map{ 1U };
                let mut params = tr_variant__Map::new__2(1);
//|                 add_id_arg(params, config);
                add_id_arg__2(&mut params, config, b"");
//|
//|                 auto const key = is_stop ? TR_KEY_torrent_stop : TR_KEY_torrent_start;
                let key = if is_stop { TR_KEY_torrent_stop } else { TR_KEY_torrent_start };
//|                 auto map = tr_variant::Map{ 3U };
                let mut map = tr_variant__Map::new__2(3);
//|                 map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                 map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(key));
                map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(key));
//|                 map.try_emplace(TR_KEY_params, std::move(params));
                map.try_emplace(TR_KEY_params, params);
//|
//|                 auto top = tr_variant{ std::move(map) };
                let mut top = tr_variant::new__2(map);
//|                 status |= flush(rpcurl, &top, config);
                status |= flush(rpcurl, &mut top, config);
//|             }
            }
            }
//|         }
        }
//|         else if (step_mode == MODE_TORRENT_ACTION)
//|         {
        else if step_mode == MODE_TORRENT_ACTION {
//|             static auto constexpr Method = [](int option)
//|             {
            // [deviation: remote.402]
            let Method = |option: i32| -> tr_quark {
//|                 switch (option)
//|                 {
                match option {
//|                 case 'v':
                118 /* 'v' */ => {
//|                     return TR_KEY_torrent_verify;
                    return TR_KEY_torrent_verify;
//|                 case 600:
                }
                600 => {
//|                     return TR_KEY_torrent_reannounce;
                    return TR_KEY_torrent_reannounce;
//|                 default:
                }
                _ => {
//|                     TR_ASSERT_MSG(false, "unhandled value");
                    TR_ASSERT_MSG!(false, b"unhandled value");
//|                     return TR_KEY_NONE;
                    return TR_KEY_NONE;
//|                 }
                }
                }
//|             };
            };
//|
//|             if (auto* tset_map = tset.get_if<tr_variant::Map>(); tset_map != nullptr)
//|             {
            { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
//|                 auto* const params = tset_map->find_if<tr_variant::Map>(TR_KEY_params);
                let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|                 TR_ASSERT(params != nullptr);
                TR_ASSERT!(params.is_some());
//|                 if (params != nullptr)
//|                 {
                if params.is_some() {
//|                     add_id_arg(*params, config);
                    add_id_arg__2(params.as_mut().unwrap(), config, b"");
//|                     status |= flush(rpcurl, &tset, config);
                    status |= flush(rpcurl, &mut tset, config);
//|                 }
                }
//|             }
            }
            }
//|
//|             auto params = tr_variant::Map{ 1U };
            let mut params = tr_variant__Map::new__2(1);
//|             add_id_arg(params, config);
            add_id_arg__2(&mut params, config, b"");
//|
//|             auto const key = Method(c);
            let key = Method(c);
//|             auto map = tr_variant::Map{ 3U };
            let mut map = tr_variant__Map::new__2(3);
//|             map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|             map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(key));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(key));
//|             map.try_emplace(TR_KEY_params, std::move(params));
            map.try_emplace(TR_KEY_params, params);
//|
//|             auto top = tr_variant{ std::move(map) };
            let mut top = tr_variant::new__2(map);
//|             status |= flush(rpcurl, &top, config);
            status |= flush(rpcurl, &mut top, config);
//|         }
        }
//|         else
//|         {
        else {
//|             switch (c)
//|             {
            match c {
//|             case 920: // session-info
            920 => {
//|                 {
                {
//|                     auto map = tr_variant::Map{ 3U };
                    let mut map = tr_variant__Map::new__2(3);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_get));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_get));
//|                     map.try_emplace(TR_KEY_id, ID_SESSION);
                    map.try_emplace(TR_KEY_id, ID_SESSION);
//|
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 'w':
            119 /* 'w' */ => {
//|                 {
                {
//|                     auto& args = tadd.has_value() ? ensure_tadd(tadd) : ensure_sset(sset);
                    let mut args = if tadd.has_value() { ensure_tadd(&mut tadd) } else { ensure_sset(&mut sset) };
//|                     args.insert_or_assign(TR_KEY_download_dir, optarg_sv);
                    args.insert_or_assign(TR_KEY_download_dir, optarg_sv);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 850:
            850 => {
//|                 {
                {
//|                     auto map = tr_variant::Map{ 2U };
                    let mut map = tr_variant__Map::new__2(2);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_close));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_close));
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 963:
            963 => {
//|                 {
                {
//|                     auto map = tr_variant::Map{ 3U };
                    let mut map = tr_variant__Map::new__2(3);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_blocklist_update));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_blocklist_update));
//|                     map.try_emplace(TR_KEY_id, ID_BLOCKLIST);
                    map.try_emplace(TR_KEY_id, ID_BLOCKLIST);
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 921:
            921 => {
//|                 {
                {
//|                     auto map = tr_variant::Map{ 3U };
                    let mut map = tr_variant__Map::new__2(3);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|                     map.try_emplace(TR_KEY_id, ID_STATS);
                    map.try_emplace(TR_KEY_id, ID_STATS);
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 962:
            962 => {
//|                 {
                {
//|                     auto map = tr_variant::Map{ 3U };
                    let mut map = tr_variant__Map::new__2(3);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_port_test));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_port_test));
//|                     map.try_emplace(TR_KEY_id, ID_PORTTEST);
                    map.try_emplace(TR_KEY_id, ID_PORTTEST);
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 960:
            960 => {
//|                 {
                {
//|                     auto params = tr_variant::Map{ 3U };
                    let mut params = tr_variant__Map::new__2(3);
//|                     params.try_emplace(TR_KEY_location, optarg_sv);
                    params.try_emplace(TR_KEY_location, optarg_sv);
//|                     params.try_emplace(TR_KEY_move, true);
                    params.try_emplace(TR_KEY_move, true);
//|                     add_id_arg(params, config);
                    add_id_arg__2(&mut params, config, b"");
//|
//|                     auto map = tr_variant::Map{ 4U };
                    let mut map = tr_variant__Map::new__2(4);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_set_location));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_set_location));
//|                     map.try_emplace(TR_KEY_params, std::move(params));
                    map.try_emplace(TR_KEY_params, params);
//|                     map.try_emplace(TR_KEY_id, ID_NOOP);
                    map.try_emplace(TR_KEY_id, ID_NOOP);
//|
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 961: /* set location */
            961 => {
//|                 // TODO (5.0.0):
//|                 // 1. Remove tadd.has_value() branch
//|                 // 2. Group with --move under MODE_TORRENT_SET_LOCATION
//|                 if (auto* tadd_map = tadd.get_if<tr_variant::Map>(); tadd_map != nullptr)
//|                 {
                { let mut tadd_map = tadd.get_if::<tr_variant__Map>(); if tadd_map.is_some() {
//|                     auto* const params = tadd_map->find_if<tr_variant::Map>(TR_KEY_params);
                    let mut params = tadd_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|                     TR_ASSERT(params != nullptr);
                    TR_ASSERT!(params.is_some());
//|                     if (params != nullptr)
//|                     {
                    if params.is_some() {
//|                         params->try_emplace(TR_KEY_download_dir, optarg_sv);
                        params.as_mut().unwrap().try_emplace(TR_KEY_download_dir, optarg_sv);
//|                     }
                    }
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     auto params = tr_variant::Map{ 3U };
                    let mut params = tr_variant__Map::new__2(3);
//|                     params.try_emplace(TR_KEY_location, optarg_sv);
                    params.try_emplace(TR_KEY_location, optarg_sv);
//|                     params.try_emplace(TR_KEY_move, false);
                    params.try_emplace(TR_KEY_move, false);
//|                     add_id_arg(params, config);
                    add_id_arg__2(&mut params, config, b"");
//|
//|                     auto map = tr_variant::Map{ 4U };
                    let mut map = tr_variant__Map::new__2(4);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_set_location));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_set_location));
//|                     map.try_emplace(TR_KEY_params, std::move(params));
                    map.try_emplace(TR_KEY_params, params);
//|                     map.try_emplace(TR_KEY_id, ID_NOOP);
                    map.try_emplace(TR_KEY_id, ID_NOOP);
//|
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 964:
            964 => {
//|                 {
                {
//|                     auto args = tr_variant::Map{ 3U };
                    let mut args = tr_variant__Map::new__2(3);
//|                     args.try_emplace(TR_KEY_path, rename_from);
                    args.try_emplace(TR_KEY_path, rename_from.clone());
//|                     args.try_emplace(TR_KEY_name, optarg_sv);
                    args.try_emplace(TR_KEY_name, optarg_sv);
//|                     add_id_arg(args, config);
                    add_id_arg__2(&mut args, config, b"");
//|
//|                     auto map = tr_variant::Map{ 4U };
                    let mut map = tr_variant__Map::new__2(4);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_rename_path));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_rename_path));
//|                     map.try_emplace(TR_KEY_params, std::move(args));
                    map.try_emplace(TR_KEY_params, args);
//|                     map.try_emplace(TR_KEY_id, ID_NOOP);
                    map.try_emplace(TR_KEY_id, ID_NOOP);
//|
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                     rename_from.clear();
                    rename_from.clear();
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 965:
            965 => {
//|                 rename_from = optarg_sv;
                rename_from = optarg_sv.to_vec();
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             case 732:
            732 => {
//|                 {
                {
//|                     auto map = tr_variant::Map{ 3U };
                    let mut map = tr_variant__Map::new__2(3);
//|                     map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
                    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
//|                     map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_group_get));
                    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_group_get));
//|                     map.try_emplace(TR_KEY_id, ID_GROUPS);
                    map.try_emplace(TR_KEY_id, ID_GROUPS);
//|
//|                     auto top = tr_variant{ std::move(map) };
                    let mut top = tr_variant::new__2(map);
//|                     status |= flush(rpcurl, &top, config);
                    status |= flush(rpcurl, &mut top, config);
//|                 }
                }
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|             default:
            _ => {
//|                 fmt::print(stderr, "got opt [{:d}]\n", c);
                // [deviation: remote.416]
                beprint!("got opt [{}]\n", c);
                // [deviation: remote.1621] an unrecognised getopt code fails the process (A14-B9)
                status |= libc::EXIT_FAILURE;
//|                 show_usage();
                show_usage();
//|                 break;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
//|             }
            }
//|         }
        }
        }
//|     }
    }
//|
//|     if (tadd.has_value())
//|     {
    if tadd.has_value() {
//|         status |= flush(rpcurl, &tadd, config);
        status |= flush(rpcurl, &mut tadd, config);
//|     }
    }
//|
//|     if (auto* tset_map = tset.get_if<tr_variant::Map>(); tset_map != nullptr)
//|     {
    { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
//|         auto* const params = tset_map->find_if<tr_variant::Map>(TR_KEY_params);
        let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
//|         TR_ASSERT(params != nullptr);
        TR_ASSERT!(params.is_some());
//|         if (params != nullptr)
//|         {
        if params.is_some() {
//|             add_id_arg(*params, config);
            add_id_arg__2(params.as_mut().unwrap(), config, b"");
//|             status |= flush(rpcurl, &tset, config);
            status |= flush(rpcurl, &mut tset, config);
//|         }
        }
//|     }
    }
    }
//|
//|     if (sset.has_value())
//|     {
    if sset.has_value() {
//|         status |= flush(rpcurl, &sset, config);
        status |= flush(rpcurl, &mut sset, config);
//|     }
    }
//|
//|     return status;
    return status;
//| }
}
//|
//| bool parse_port_string(std::string_view sv, uint16_t& port)
//| {
fn parse_port_string(sv: &[u8], port: &mut u16) -> bool {
//|     auto remainder = std::string_view{};
    let mut remainder: &[u8] = b"";
//|     auto parsed = tr_num_parse<uint16_t>(sv, &remainder);
    let mut parsed = tr_num_parse::<u16>(sv, Some(&mut remainder), 10);
//|     auto ok = parsed && std::empty(remainder);
    let mut ok = parsed.is_some() && remainder.is_empty();
//|     if (ok)
//|     {
    if ok {
//|         port = *parsed;
        *port = parsed.unwrap();
//|     }
    }
//|
//|     return ok;
    return ok;
//| }
}
//|
//| /* [host:port] or [host] or [port] or [http(s?)://host:port/transmission/] */
//| void get_host_and_port_and_rpc_url(
//|     int& argc,
//|     char** argv,
//|     std::string& host,
//|     uint16_t& port,
//|     std::string& rpcurl,
//|     RemoteConfig& config)
//| {
// [deviation: remote.1622] returns false on an unparsable port (A14-B10)
fn get_host_and_port_and_rpc_url(args: &mut Vec<&std::ffi::CStr>, host: &mut Vec<u8>, port: &mut u16, rpcurl: &mut Vec<u8>, config: &mut RemoteConfig) -> bool {
//|     if (*argv[1] == '-')
//|     {
    // tr_main has checked argc >= 2; a NUL-only argument has no first byte and is not an option.
    let arg1: &std::ffi::CStr = args[1];
    if arg1.to_bytes().first() == Some(&b'-') {
//|         return;
        return true;
//|     }
    }
//|
//|     auto const sv = std::string_view{ argv[1] };
    let sv = arg1.to_bytes();
//|     if (tr_strv_starts_with(sv, "http://")) /* user passed in http rpc url */
//|     {
    if tr_strv_starts_with__2(sv, b"http://") {
//|         rpcurl = fmt::format("{:s}/rpc/", sv.substr(7));
        // [deviation: remote.500] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...)
        *rpcurl = bformat!("{}/rpc/", shim::B(&sv[7..]));
//|     }
//|     else if (tr_strv_starts_with(sv, "https://")) /* user passed in https rpc url */
//|     {
    } else if tr_strv_starts_with__2(sv, b"https://") {
//|         config.use_ssl = true;
        config.use_ssl = true;
//|         rpcurl = fmt::format("{:s}/rpc/", sv.substr(8));
        // [deviation: remote.501] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...)
        *rpcurl = bformat!("{}/rpc/", shim::B(&sv[8..]));
//|     }
//|     else if (parse_port_string(sv, port))
//|     {
    } else if parse_port_string(sv, port) {
//|         // it was just a port
//|     }
    } else if sv.first() == Some(&b'[') {
        // [deviation: remote.1622] bracketed IPv6 host: "[addr]" or "[addr]:port" (A14-B10)
        let Some(close) = sv.iter().position(|&c| c == b']') else {
            beprint!("Invalid host: {}\n", shim::B(sv));
            return false;
        };
        *host = sv[..=close].to_vec();
        let rest = &sv[close + 1..];
        if !rest.is_empty() && !(rest.first() == Some(&b':') && parse_port_string(&rest[1..], port)) {
            beprint!("Invalid port: {}\n", shim::B(rest));
            return false;
        }
    } else {
//|     else if (auto const first_colon = sv.find(':'); first_colon == std::string_view::npos)
        let first_colon = shim::sv_find(sv, &b':');
//|     {
        if first_colon == usize::MAX {
//|         // it was a non-ipv6 host with no port
//|         host = sv;
            // it was a non-ipv6 host with no port
            *host = sv.to_vec();
//|     }
        } else {
//|     else if (auto const last_colon = sv.rfind(':'); first_colon == last_colon)
            let last_colon = sv.iter().rposition(|&c| c == b':').unwrap_or(usize::MAX);
//|     {
            if first_colon == last_colon {
//|         // if only one colon, it's probably "$host:$port"
//|         if (parse_port_string(sv.substr(last_colon + 1), port))
//|         {
                if parse_port_string(&sv[last_colon.wrapping_add(1)..], port) {
//|             host = sv.substr(0, last_colon);
                    *host = sv[..last_colon].to_vec();
//|         }
                } else {
                    // [deviation: remote.1622] an unparsable port is an error, not a silent default (A14-B10)
                    beprint!("Invalid port: {}\n", shim::B(&sv[last_colon.wrapping_add(1)..]));
                    return false;
                }
//|     }
            } else {
//|     else
//|     {
//|         auto const is_unbracketed_ipv6 = !tr_strv_starts_with(sv, '[') && last_colon != std::string_view::npos;
                let is_unbracketed_ipv6 = !tr_strv_starts_with(sv, b'[') && last_colon != usize::MAX;
//|         host = is_unbracketed_ipv6 ? fmt::format("[{:s}]", sv) : sv;
                // [deviation: remote.502] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...)
                *host = if is_unbracketed_ipv6 {
                    bformat!("[{}]", shim::B(sv))
                } else {
                    sv.to_vec()
                };
//|     }
            }
        }
    }
//|
//|     argc -= 1;
//|
//|     for (int i = 1; i < argc; ++i)
//|     {
//|         argv[i] = argv[i + 1];
//|     }
    // [deviation: remote.652] dropping argv[1] and shifting the rest down is Vec::remove(1) on the argument slice
    args.remove(1);
    true
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| int tr_main(int argc, char* argv[])
//| {
fn tr_main(mut args: Vec<&std::ffi::CStr>) -> i32 {
//|     tr_lib_init();
    tr_lib_init();
//|
//|     tr_locale_set_global("");
    tr_locale_set_global(c"");
//|
//|     auto config = RemoteConfig{};
    let mut config = RemoteConfig::default();
//|     auto port = DefaultPort;
    let mut port = DefaultPort;
//|     auto host = std::string{};
    let mut host: Vec<u8> = Vec::new();
//|     auto rpcurl = std::string{};
    let mut rpcurl: Vec<u8> = Vec::new();
//|
//|     if (argc < 2)
//|     {
    if args.len() < 2 {
//|         show_usage();
        show_usage();
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     get_host_and_port_and_rpc_url(argc, argv, host, port, rpcurl, config);
    // [deviation: remote.1622] an unparsable host:port stops with failure (A14-B10)
    if !get_host_and_port_and_rpc_url(&mut args, &mut host, &mut port, &mut rpcurl, &mut config) {
        return libc::EXIT_FAILURE;
    }
//|
//|     if (std::empty(host))
//|     {
    if host.is_empty() {
//|         host = DefaultHost;
        host = DefaultHost.to_vec();
//|     }
    }
//|
//|     if (std::empty(rpcurl))
//|     {
    if rpcurl.is_empty() {
//|         rpcurl = fmt::format("{:s}:{:d}{:s}", host, port, DefaultUrl);
        // [deviation: remote.503] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...), {:d} is {}
        rpcurl = bformat!("{}:{}{}", shim::B(&host), port, shim::B(DefaultUrl));
//|     }
    }
    let rpcurl_c = shim::strings::c_str(&rpcurl);
//|
//|     return process_args(rpcurl.c_str(), argc, (char const* const*)argv, config);
    return process_args(rpcurl_c.as_ptr(), &args, &mut config);
//| }
}

// Entry point: tr_main is called from `fn main` with the process arguments (utils.rs:118-127 pattern, as show.rs).
pub fn main() {
    let args: Vec<std::ffi::CString> = std::env::args_os().map(|arg| std::ffi::CString::new(std::os::unix::ffi::OsStringExt::into_vec(arg)).unwrap()).collect();
    let cargs: Vec<&std::ffi::CStr> = args.iter().map(|arg| arg.as_c_str()).collect();
    let code = tr_main(cargs);
    std::process::exit(libtransmission::shim::strings::output_exit_code(code));
}

// [deviation: remote.1615] TR_REMOTE_SSL_NO_VERIFY opt-out for --ssl (A14-B3, PD-4, D-703)
fn tls_verify_disabled(value: &[u8]) -> bool {
    value == b"1"
}

// [deviation: remote.1617] server-supplied integers use saturating/wrapping arithmetic (A14-B5)
fn availability_pct(desired: i64, size_when_done: i64, left_until_done: i64) -> f64 {
    // exact in i128: C++ wraps j + i - k, which is exact whenever the final value fits; saturating the partial sum was not
    100.0 * ((i128::from(desired) + i128::from(size_when_done) - i128::from(left_until_done)) as f64) / (size_when_done as f64)
}

fn bandwidth_priority_index(priority: i64) -> usize {
    (priority.wrapping_add(1) & 0b11) as usize
}

// [deviation: remote.1619] ratio filter parsed with str::parse::<f32> instead of strtof (A14-B7)
fn parse_ratio_filter(arg: &[u8]) -> Option<f32> {
    std::str::from_utf8(arg).ok()?.parse::<f32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn cstr(s: &'static [u8]) -> &'static std::ffi::CStr {
        std::ffi::CStr::from_bytes_with_nul(s).unwrap()
    }

    // A14-B3: --ssl verifies certificates unless TR_REMOTE_SSL_NO_VERIFY is exactly "1".
    #[test]
    fn ssl_verify_opt_out_only_for_exact_one() {
        assert!(tls_verify_disabled(b"1"));
        assert!(!tls_verify_disabled(b""));
        assert!(!tls_verify_disabled(b"0"));
        assert!(!tls_verify_disabled(b"true"));
    }

    fn read_http_request(stream: &mut TcpStream) {
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            if stream.read(&mut byte).unwrap_or(0) == 0 {
                return;
            }
            head.push(byte[0]);
        }
        let text = String::from_utf8_lossy(&head).to_ascii_lowercase();
        let len = text
            .lines()
            .find_map(|line| line.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
            .unwrap_or(0);
        let mut body = vec![0u8; len];
        let _ = stream.read_exact(&mut body);
    }

    // A14-B4: a server that always answers 409 must not recurse forever; one retry, then failure.
    #[test]
    fn flush_conflict_retries_at_most_once() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let hits = Arc::new(AtomicUsize::new(0));
        let server_hits = Arc::clone(&hits);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let n = server_hits.fetch_add(1, Ordering::SeqCst) + 1;
                read_http_request(&mut stream);
                let reply: &[u8] = if n <= 5 {
                    b"HTTP/1.1 409 Conflict\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                } else {
                    b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                };
                let _ = stream.write_all(reply);
            }
        });
        let url = std::ffi::CString::new(format!("127.0.0.1:{port}/transmission/rpc")).unwrap();
        let mut var = tr_variant::new();
        let mut config = RemoteConfig::default();
        let status = flush(url.as_ptr(), &mut var, &mut config);
        assert_ne!(status, 0, "a server that keeps answering 409 must fail the command");
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }

    // A14-B5: server-supplied integers neither overflow nor turn negative into huge ratios.
    #[test]
    fn server_integers_do_not_overflow_or_go_negative() {
        assert_eq!(strlratio(-5, 10), strlratio(0, 10));
        assert_eq!(strlratio(5, -1), strlratio(5, 0));
        assert!(availability_pct(i64::MAX, i64::MAX, -1).is_finite());
    }

    // A14-B5 regression (difftest edge.129/edge.224): a huge sizeWhenDone must not saturate the partial sum.
    #[test]
    fn availability_pct_exact_when_partial_sum_exceeds_i64() {
        let big = i64::MAX - 10;
        // (big/2 + big - big/3) / big = 1 + 1/2 - 1/3 = 1.1666...
        let pct = availability_pct(big / 2, big, big / 3);
        assert!((pct - 116.666).abs() < 0.01, "{pct}");
        assert!(bandwidth_priority_index(i64::MAX) < 4);
        assert!(bandwidth_priority_index(-1) < 4);
    }

    // A14-B6: a files row whose priorities/wanted arrays are shorter than files must not panic.
    #[test]
    fn file_list_tolerates_short_priority_and_wanted_arrays() {
        let file = |name: &'static [u8]| {
            let mut m = tr_variant__Map::default();
            m.insert_or_assign(TR_KEY_name, name);
            m.insert_or_assign(TR_KEY_length, 4i64);
            m.insert_or_assign(TR_KEY_bytes_completed, 0i64);
            tr_variant::new__2(m)
        };
        let mut torrent = tr_variant__Map::default();
        torrent.insert_or_assign(TR_KEY_name, b"t".as_slice());
        torrent.insert_or_assign(TR_KEY_files, vec![file(b"a"), file(b"b")]);
        torrent.insert_or_assign(TR_KEY_priorities, vec![tr_variant::new__2(1i64)]);
        torrent.insert_or_assign(TR_KEY_wanted, vec![tr_variant::new__2(true)]);
        let mut result = tr_variant__Map::default();
        result.insert_or_assign(TR_KEY_torrents, vec![tr_variant::new__2(torrent)]);
        print_file_list(&result);
    }

    // A14-B7: a malformed ratio filter is rejected, not a panic.
    #[test]
    fn ratio_filter_parses_or_rejects() {
        assert_eq!(parse_ratio_filter(b"1.5"), Some(1.5));
        assert_eq!(parse_ratio_filter(b"abc"), None);
        assert_eq!(parse_ratio_filter(b""), None);
    }

    // A14-B8: missing TR_AUTH with -ne exits with failure. Runs the test binary as a child process.
    #[test]
    fn missing_tr_auth_exits_with_failure() {
        const CHILD: &str = "C12_BUG51B_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let args = vec![cstr(b"transmission-remote\0"), cstr(b"-ne\0"), cstr(b"-l\0")];
            std::process::exit(tr_main(args));
        }
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "remote::tests::missing_tr_auth_exits_with_failure", "--nocapture", "--test-threads=1"])
            .env(CHILD, "1")
            .env_remove("TR_AUTH")
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(1));
    }

    // A14-B9: an unrecognised getopt code (missing option argument) makes the process fail.
    #[test]
    fn unknown_option_code_fails() {
        let url = std::ffi::CString::new("127.0.0.1:1/transmission/rpc").unwrap();
        let mut config = RemoteConfig::default();
        let status = process_args(url.as_ptr(), &[cstr(b"transmission-remote\0"), cstr(b"-t\0")], &mut config);
        assert_ne!(status, 0);
    }

    // A14-B10: [v6]:port splits host and port; an unparsable port is an error.
    #[test]
    fn host_and_port_parsing_handles_brackets_and_bad_ports() {
        let mut config = RemoteConfig::default();
        let mut host: Vec<u8> = Vec::new();
        let mut port: u16 = 9091;
        let mut rpcurl: Vec<u8> = Vec::new();
        let mut args = vec![cstr(b"transmission-remote\0"), cstr(b"[::1]:9092\0")];
        assert!(get_host_and_port_and_rpc_url(&mut args, &mut host, &mut port, &mut rpcurl, &mut config));
        assert_eq!(host, b"[::1]".to_vec());
        assert_eq!(port, 9092);

        let mut args = vec![cstr(b"transmission-remote\0"), cstr(b"host:abc\0")];
        assert!(!get_host_and_port_and_rpc_url(&mut args, &mut host, &mut port, &mut rpcurl, &mut config));
    }
}
