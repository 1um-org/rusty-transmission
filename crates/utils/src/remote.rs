use crate::*;
use std::ffi::{c_char, c_int, c_void};
//@ rewritten-from: utils/remote.cc
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C/C++ standard library]
use libc;
// [no-equivalent: #include of C/C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C/C++ standard library]
// [no-equivalent: #include of C/C++ standard library]
// [no-equivalent: #include of C/C++ standard library]
// [no-equivalent: #include of C/C++ standard library]
// [no-equivalent: #include of C/C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeSet;
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
use curl::easy::{Auth, Easy2, Handler, InfoType, List, NetRc, WriteError};
// [no-equivalent: #include of a C++ library; formatting is done by bformat!/bprint!/beprint! (libraries.md)]
use libtransmission::shim;
// [no-equivalent: #include of a C++ library; formatting is done by bformat!/bprint!/beprint! (libraries.md)]
use libtransmission::transmission::*;
use libtransmission::api_compat::*;
use libtransmission::api_compat;
use libtransmission::crypto_utils::*;
use libtransmission::file::*;
use libtransmission::quark::*;
use libtransmission::rpcimpl::*;
use libtransmission::tr_assert::*;
use libtransmission::tr_getopt::*;
use libtransmission::utils::*;
use libtransmission::values::*;
use libtransmission::variant::*;
use libtransmission::version::*;
// [no-equivalent: using-directive]
// [no-equivalent: namespace alias; api_compat items are imported above]
// [no-equivalent: using-directive]
// [no-equivalent: anonymous namespace; items are private]
// [no-equivalent: anonymous namespace; items are private]
// RS-15: the values of the TR_* constants that the response printers switch on, as typed constants usable in match arms.
const TR_IDLELIMIT_GLOBAL_I64: i64 = TR_IDLELIMIT_GLOBAL.0 as i64;
const TR_IDLELIMIT_SINGLE_I64: i64 = TR_IDLELIMIT_SINGLE.0 as i64;
const TR_IDLELIMIT_UNLIMITED_I64: i64 = TR_IDLELIMIT_UNLIMITED.0 as i64;
const TR_OPT_ERR_C: c_int = TR_OPT_ERR as c_int;
const TR_OPT_UNK_C: c_int = TR_OPT_UNK as c_int;
const TR_RATIOLIMIT_GLOBAL_I64: i64 = TR_RATIOLIMIT_GLOBAL.0 as i64;
const TR_RATIOLIMIT_SINGLE_I64: i64 = TR_RATIOLIMIT_SINGLE.0 as i64;
const TR_RATIOLIMIT_UNLIMITED_I64: i64 = TR_RATIOLIMIT_UNLIMITED.0 as i64;
const TR_STAT_LOCAL_ERROR_I64: i64 = TR_STAT_LOCAL_ERROR.0 as i64;
const TR_STAT_TRACKER_ERROR_I64: i64 = TR_STAT_TRACKER_ERROR.0 as i64;
const TR_STAT_TRACKER_WARNING_I64: i64 = TR_STAT_TRACKER_WARNING.0 as i64;
const TR_TRACKER_ACTIVE_I64: i64 = TR_TRACKER_ACTIVE.0 as i64;
const TR_TRACKER_INACTIVE_I64: i64 = TR_TRACKER_INACTIVE.0 as i64;
const TR_TRACKER_QUEUED_I64: i64 = TR_TRACKER_QUEUED.0 as i64;
const TR_TRACKER_WAITING_I64: i64 = TR_TRACKER_WAITING.0 as i64;
const DefaultPort: u16 = TrDefaultRpcPort as u16;
const DefaultHost: &[u8] = b"localhost";
const DefaultUrl: &[u8] = b"/transmission/rpc/";
const MyName: &[u8] = b"transmission-remote";
// [deviation: remote.1623] BUG-44 (A12-B7): the most values a range argument (ids, file indices, days) may expand to
const RangeMax: usize = 1 << 20;
// [deviation: remote.002] LONG_VERSION_STRING is a runtime byte slice, so the usage text is built by concatenation in a function.
fn Usage() -> Vec<u8> {
    [
        b"transmission-remote ".as_slice(),
        LONG_VERSION_STRING,
        b"\nA fast and easy BitTorrent client\nhttps://transmissionbt.com/\n\nUsage: transmission-remote [host] [options]\n       transmission-remote [port] [options]\n       transmission-remote [host:port] [options]\n       transmission-remote [http(s?)://host:port/transmission/] [options]\n\nSee the man page for detailed explanations and many examples.".as_slice(),
    ]
    .concat()
}
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
// [no-equivalent: field; see struct RemoteConfig below]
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
fn eta_to_string(eta: i64) -> Vec<u8> {
    if eta < 0 {
        return b"Unknown".to_vec();
    }
    if eta < 60 {
        // [deviation: remote.008] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} sec", eta);
    }
    if eta < (60 * 60) {
        // [deviation: remote.009] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} min", eta / 60);
    }
    if eta < (60 * 60 * 24) {
        // [deviation: remote.010] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} hrs", eta / (60 * 60));
    }
    if eta < (60 * 60 * 24 * 30) {
        // [deviation: remote.011] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} days", eta / (60 * 60 * 24));
    }
    if eta < (60 * 60 * 24 * 30 * 12) {
        // [deviation: remote.012] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} months", eta / (60 * 60 * 24 * 30));
    }
    if eta < (60 * 60 * 24 * 365 * 1000) {
        // [deviation: remote.013] fmt::format becomes bformat! (libraries.md 5.1)
        return bformat!("{} years", eta / (60 * 60 * 24 * 365));
    }
    return b"\xE2\x88\x9E".to_vec();
}
fn tr_strltime(mut seconds: i64) -> Vec<u8> {
    if seconds < 0 {
        seconds = 0;
    }
    let total_seconds = seconds;
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;
    seconds = (seconds % 3600) % 60;
    let mut tmpstr: Vec<u8> = Vec::new();
    // [deviation: remote.014] fmt::format becomes bformat! (libraries.md 5.1)
    let hstr = bformat!("{} {}", hours, shim::B(tr_ngettext!(&b"hour"[..], &b"hours"[..], hours)));
    // [deviation: remote.015] fmt::format becomes bformat! (libraries.md 5.1)
    let mstr = bformat!("{} {}", minutes, shim::B(tr_ngettext!(&b"minute"[..], &b"minutes"[..], minutes)));
    // [deviation: remote.016] fmt::format becomes bformat! (libraries.md 5.1)
    let sstr = bformat!("{} {}", seconds, shim::B(tr_ngettext!(&b"seconds"[..], &b"seconds"[..], seconds)));
    if days > 0 {
        // [deviation: remote.017] fmt::format becomes bformat! (libraries.md 5.1)
        let dstr = bformat!("{} {}", days, shim::B(tr_ngettext!(&b"day"[..], &b"days"[..], days)));
        // [deviation: remote.018] fmt::format becomes bformat! (libraries.md 5.1)
        tmpstr = if days >= 4 || hours == 0 { dstr } else { bformat!("{}, {}", shim::B(&dstr), shim::B(&hstr)) };
    }
    else if hours > 0 {
        // [deviation: remote.019] fmt::format becomes bformat! (libraries.md 5.1)
        tmpstr = if hours >= 4 || minutes == 0 { hstr } else { bformat!("{}, {}", shim::B(&hstr), shim::B(&mstr)) };
    }
    else if minutes > 0 {
        // [deviation: remote.020] fmt::format becomes bformat! (libraries.md 5.1)
        tmpstr = if minutes >= 4 || seconds == 0 { mstr } else { bformat!("{}, {}", shim::B(&mstr), shim::B(&sstr)) };
    }
    else {
        tmpstr = sstr;
    }
    // [deviation: remote.021] fmt::format becomes bformat! (libraries.md 5.1)
    let totstr = bformat!(
        "{} {}",
        total_seconds,
        shim::B(tr_ngettext!(&b"seconds"[..], &b"seconds"[..], total_seconds))
    );
    // [deviation: remote.022] fmt::format becomes bformat! (libraries.md 5.1)
    return bformat!("{} ({})", shim::B(&tmpstr), shim::B(&totstr));
}
fn strlpercent(x: f64) -> Vec<u8> {
    return tr_strpercent(x);
}
fn strlratio2(ratio: f64) -> Vec<u8> {
    return tr_strratio(ratio, b"None", b"Inf");
}
fn strlratio(numerator: i64, denominator: i64) -> Vec<u8> {
    // [deviation: remote.1617] server-supplied negatives are clamped to 0 before the unsigned ratio (A14-B5)
    return strlratio2(tr_getRatio(numerator.max(0) as u64, denominator.max(0) as u64));
}
fn strlsize(bytes: i64) -> Vec<u8> {
    if bytes < 0 {
        return b"Unknown".to_vec();
    }
    if bytes == 0 {
        return b"None".to_vec();
    }
    return Storage::new__2(bytes as u64, StorageUnits::Bytes).to_string__2();
}
// [no-equivalent: anonymous enum; enumerators are module-level consts]
const ID_NOOP: c_int = 0;
const ID_SESSION: c_int = 1;
const ID_STATS: c_int = 2;
const ID_DETAILS: c_int = 3;
const ID_FILES: c_int = 4;
const ID_FILTER: c_int = 5;
const ID_GROUPS: c_int = 6;
const ID_LIST: c_int = 7;
const ID_PEERS: c_int = 8;
const ID_PIECES: c_int = 9;
const ID_PORTTEST: c_int = 10;
const ID_TORRENT_ADD: c_int = 11;
const ID_TRACKERS: c_int = 12;
const ID_BLOCKLIST: c_int = 13;
type Arg = tr_option__Arg;
const Options: [tr_option; 106] = [
    tr_option { val: b'a' as i32, longName: b"add", description: b"Add torrent files by filename or URL", shortName: b"a", arg: Arg::None, argName: b"" },
    tr_option { val: 970, longName: b"alt-speed", description: b"Use the alternate Limits", shortName: b"as", arg: Arg::None, argName: b"" },
    tr_option { val: 971, longName: b"no-alt-speed", description: b"Don't use the alternate Limits", shortName: b"AS", arg: Arg::None, argName: b"" },
    tr_option { val: 972, longName: b"alt-speed-downlimit", description: b"max alternate download speed (in kB/s)", shortName: b"asd", arg: Arg::Required, argName: b"<speed>" },
    tr_option { val: 973, longName: b"alt-speed-uplimit", description: b"max alternate upload speed (in kB/s)", shortName: b"asu", arg: Arg::Required, argName: b"<speed>" },
    tr_option { val: 974, longName: b"alt-speed-scheduler", description: b"Use the scheduled on/off times", shortName: b"asc", arg: Arg::None, argName: b"" },
    tr_option { val: 975, longName: b"no-alt-speed-scheduler", description: b"Don't use the scheduled on/off times", shortName: b"ASC", arg: Arg::None, argName: b"" },
    tr_option { val: 976, longName: b"alt-speed-time-begin", description: b"Time to start using the alt speed limits (in hhmm)", shortName: b"", arg: Arg::Required, argName: b"<time>" },
    tr_option { val: 977, longName: b"alt-speed-time-end", description: b"Time to stop using the alt speed limits (in hhmm)", shortName: b"", arg: Arg::Required, argName: b"<time>" },
    tr_option { val: 978, longName: b"alt-speed-days", description: b"Numbers for any/all days of the week - eg. \"1-7\"", shortName: b"", arg: Arg::Required, argName: b"<days>" },
    tr_option { val: 963, longName: b"blocklist-update", description: b"Blocklist update", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'c' as i32, longName: b"incomplete-dir", description: b"Where to store new torrents until they're complete", shortName: b"c", arg: Arg::Required, argName: b"<dir>" },
    tr_option { val: b'C' as i32, longName: b"no-incomplete-dir", description: b"Don't store incomplete torrents in a different location", shortName: b"C", arg: Arg::None, argName: b"" },
    tr_option { val: b'b' as i32, longName: b"debug", description: b"Print debugging information", shortName: b"b", arg: Arg::None, argName: b"" },
    tr_option { val: 730, longName: b"bandwidth-group", description: b"Set the current torrents' bandwidth group", shortName: b"bwg", arg: Arg::Required, argName: b"<group>" },
    tr_option { val: 731, longName: b"no-bandwidth-group", description: b"Reset the current torrents' bandwidth group", shortName: b"nwg", arg: Arg::None, argName: b"" },
    tr_option { val: 732, longName: b"list-groups", description: b"Show bandwidth groups with their parameters", shortName: b"lg", arg: Arg::None, argName: b"" },
    tr_option { val: b'd' as i32, longName: b"downlimit", description: b"Set the max download speed in kB/s for the current torrent(s) or globally", shortName: b"d", arg: Arg::Required, argName: b"<speed>" },
    tr_option { val: b'D' as i32, longName: b"no-downlimit", description: b"Disable max download speed for the current torrent(s) or globally", shortName: b"D", arg: Arg::None, argName: b"" },
    tr_option { val: b'e' as i32, longName: b"cache", description: b"Set the maximum size of the session's memory cache (in MiB)", shortName: b"e", arg: Arg::Required, argName: b"<size>" },
    tr_option { val: 910, longName: b"encryption-required", description: b"Encrypt all peer connections", shortName: b"er", arg: Arg::None, argName: b"" },
    tr_option { val: 911, longName: b"encryption-preferred", description: b"Prefer encrypted peer connections", shortName: b"ep", arg: Arg::None, argName: b"" },
    tr_option { val: 912, longName: b"encryption-tolerated", description: b"Prefer unencrypted peer connections", shortName: b"et", arg: Arg::None, argName: b"" },
    tr_option { val: 850, longName: b"exit", description: b"Tell the transmission session to shut down", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 940, longName: b"files", description: b"List the current torrent(s)' files", shortName: b"f", arg: Arg::None, argName: b"" },
    tr_option { val: b'F' as i32, longName: b"filter", description: b"Filter the current torrent(s)", shortName: b"F", arg: Arg::Required, argName: b"criterion" },
    tr_option { val: b'g' as i32, longName: b"get", description: b"Mark files for download", shortName: b"g", arg: Arg::Required, argName: b"<files>" },
    tr_option { val: b'G' as i32, longName: b"no-get", description: b"Mark files for not downloading", shortName: b"G", arg: Arg::Required, argName: b"<files>" },
    tr_option { val: b'i' as i32, longName: b"info", description: b"Show the current torrent(s)' details", shortName: b"i", arg: Arg::None, argName: b"" },
    tr_option { val: 944, longName: b"print-ids", description: b"Print the current torrent(s)' ids", shortName: b"ids", arg: Arg::None, argName: b"" },
    tr_option { val: 940, longName: b"info-files", description: b"List the current torrent(s)' files", shortName: b"if", arg: Arg::None, argName: b"" },
    tr_option { val: 941, longName: b"info-peers", description: b"List the current torrent(s)' peers", shortName: b"ip", arg: Arg::None, argName: b"" },
    tr_option { val: 942, longName: b"info-pieces", description: b"List the current torrent(s)' pieces", shortName: b"ic", arg: Arg::None, argName: b"" },
    tr_option { val: 943, longName: b"info-trackers", description: b"List the current torrent(s)' trackers", shortName: b"it", arg: Arg::None, argName: b"" },
    tr_option { val: b'j' as i32, longName: b"json", description: b"Return RPC response as a JSON string if the request was not a notification", shortName: b"j", arg: Arg::None, argName: b"" },
    tr_option { val: 920, longName: b"session-info", description: b"Show the session's details", shortName: b"si", arg: Arg::None, argName: b"" },
    tr_option { val: 921, longName: b"session-stats", description: b"Show the session's statistics", shortName: b"st", arg: Arg::None, argName: b"" },
    tr_option { val: b'l' as i32, longName: b"list", description: b"List all torrents", shortName: b"l", arg: Arg::None, argName: b"" },
    tr_option { val: b'L' as i32, longName: b"labels", description: b"Set the current torrents' labels", shortName: b"L", arg: Arg::Required, argName: b"<label[,label...]>" },
    tr_option { val: 960, longName: b"move", description: b"Move current torrent's data to a new folder", shortName: b"", arg: Arg::Required, argName: b"<path>" },
    tr_option { val: 968, longName: b"unix-socket", description: b"Use a Unix domain socket", shortName: b"", arg: Arg::Required, argName: b"<path>" },
    tr_option { val: 961, longName: b"find", description: b"Tell Transmission where to find a torrent's data", shortName: b"", arg: Arg::Required, argName: b"<path>" },
    tr_option { val: 964, longName: b"rename", description: b"Rename torrents root folder or a file", shortName: b"", arg: Arg::Required, argName: b"<name>" },
    tr_option { val: 965, longName: b"path", description: b"Provide path for rename functions", shortName: b"", arg: Arg::Required, argName: b"<path>" },
    tr_option { val: b'm' as i32, longName: b"portmap", description: b"Enable portmapping via NAT-PMP or UPnP", shortName: b"m", arg: Arg::None, argName: b"" },
    tr_option { val: b'M' as i32, longName: b"no-portmap", description: b"Disable portmapping", shortName: b"M", arg: Arg::None, argName: b"" },
    tr_option { val: b'n' as i32, longName: b"auth", description: b"Set username and password", shortName: b"n", arg: Arg::Required, argName: b"<user:pw>" },
    tr_option { val: 810, longName: b"authenv", description: b"Set authentication info from the TR_AUTH environment variable (user:pw)", shortName: b"ne", arg: Arg::None, argName: b"" },
    tr_option { val: b'N' as i32, longName: b"netrc", description: b"Set authentication info from a .netrc file", shortName: b"N", arg: Arg::Required, argName: b"<file>" },
    tr_option { val: 820, longName: b"ssl", description: b"Use SSL when talking to daemon", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'o' as i32, longName: b"dht", description: b"Enable distributed hash tables (DHT)", shortName: b"o", arg: Arg::None, argName: b"" },
    tr_option { val: b'O' as i32, longName: b"no-dht", description: b"Disable distributed hash tables (DHT)", shortName: b"O", arg: Arg::None, argName: b"" },
    tr_option { val: b'p' as i32, longName: b"port", description: b"Port for incoming peers (Default: 51413)", shortName: b"p", arg: Arg::Required, argName: b"<port>" },
    tr_option { val: 962, longName: b"port-test", description: b"Port testing", shortName: b"pt", arg: Arg::None, argName: b"" },
    tr_option { val: b'P' as i32, longName: b"random-port", description: b"Random port for incoming peers", shortName: b"P", arg: Arg::None, argName: b"" },
    tr_option { val: 900, longName: b"priority-high", description: b"Try to download these file(s) first", shortName: b"ph", arg: Arg::Required, argName: b"<files>" },
    tr_option { val: 901, longName: b"priority-normal", description: b"Try to download these file(s) normally", shortName: b"pn", arg: Arg::Required, argName: b"<files>" },
    tr_option { val: 902, longName: b"priority-low", description: b"Try to download these file(s) last", shortName: b"pl", arg: Arg::Required, argName: b"<files>" },
    tr_option { val: 700, longName: b"bandwidth-high", description: b"Give this torrent first chance at available bandwidth", shortName: b"Bh", arg: Arg::None, argName: b"" },
    tr_option { val: 701, longName: b"bandwidth-normal", description: b"Give this torrent bandwidth left over by high priority torrents", shortName: b"Bn", arg: Arg::None, argName: b"" },
    tr_option { val: 702, longName: b"bandwidth-low", description: b"Give this torrent bandwidth left over by high and normal priority torrents", shortName: b"Bl", arg: Arg::None, argName: b"" },
    tr_option { val: 600, longName: b"reannounce", description: b"Reannounce the current torrent(s)", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'r' as i32, longName: b"remove", description: b"Remove the current torrent(s)", shortName: b"r", arg: Arg::None, argName: b"" },
    tr_option { val: 930, longName: b"peers", description: b"Set the maximum number of peers for the current torrent(s) or globally", shortName: b"pr", arg: Arg::Required, argName: b"<max>" },
    tr_option { val: 840, longName: b"remove-and-delete", description: b"Remove the current torrent(s) and delete local data", shortName: b"rad", arg: Arg::None, argName: b"" },
    tr_option { val: 800, longName: b"torrent-done-script", description: b"A script to run when a torrent finishes downloading", shortName: b"", arg: Arg::Required, argName: b"<file>" },
    tr_option { val: 801, longName: b"no-torrent-done-script", description: b"Don't run the done-downloading script", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 802, longName: b"torrent-done-seeding-script", description: b"A script to run when a torrent finishes seeding", shortName: b"", arg: Arg::Required, argName: b"<file>" },
    tr_option { val: 803, longName: b"no-torrent-done-seeding-script", description: b"Don't run the done-seeding script", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 950, longName: b"seedratio", description: b"Let the current torrent(s) seed until a specific ratio", shortName: b"sr", arg: Arg::Required, argName: b"ratio" },
    tr_option { val: 951, longName: b"seedratio-default", description: b"Let the current torrent(s) use the global seedratio settings", shortName: b"srd", arg: Arg::None, argName: b"" },
    tr_option { val: 952, longName: b"no-seedratio", description: b"Let the current torrent(s) seed regardless of ratio", shortName: b"SR", arg: Arg::None, argName: b"" },
    tr_option { val: 953, longName: b"global-seedratio", description: b"All torrents, unless overridden by a per-torrent setting, should seed until a specific ratio", shortName: b"gsr", arg: Arg::Required, argName: b"ratio" },
    tr_option { val: 954, longName: b"no-global-seedratio", description: b"All torrents, unless overridden by a per-torrent setting, should seed regardless of ratio", shortName: b"GSR", arg: Arg::None, argName: b"" },
    tr_option { val: 955, longName: b"idle-seeding-limit", description: b"Let the current torrent(s) seed until a specific amount idle time", shortName: b"isl", arg: Arg::Required, argName: b"<minutes>" },
    tr_option { val: 956, longName: b"default-idle-seeding-limit", description: b"Let the current torrent(s) use the default idle seeding settings", shortName: b"isld", arg: Arg::None, argName: b"" },
    tr_option { val: 957, longName: b"no-idle-seeding-limit", description: b"Let the current torrent(s) seed regardless of idle time", shortName: b"ISL", arg: Arg::None, argName: b"" },
    tr_option { val: 958, longName: b"global-idle-seeding-limit", description: b"All torrents, unless overridden by a per-torrent setting, should seed until a specific amount of idle time", shortName: b"gisl", arg: Arg::Required, argName: b"<minutes>" },
    tr_option { val: 959, longName: b"no-global-idle-seeding-limit", description: b"All torrents, unless overridden by a per-torrent setting, should seed regardless of idle time", shortName: b"GISL", arg: Arg::None, argName: b"" },
    tr_option { val: 710, longName: b"tracker-add", description: b"Add a tracker to a torrent", shortName: b"td", arg: Arg::Required, argName: b"<tracker>" },
    tr_option { val: 712, longName: b"tracker-remove", description: b"Remove a tracker from a torrent", shortName: b"tr", arg: Arg::Required, argName: b"<trackerId>" },
    tr_option { val: b's' as i32, longName: b"start", description: b"Start the current torrent(s)", shortName: b"s", arg: Arg::None, argName: b"" },
    tr_option { val: b'S' as i32, longName: b"stop", description: b"Stop the current torrent(s)", shortName: b"S", arg: Arg::None, argName: b"" },
    tr_option { val: b't' as i32, longName: b"torrent", description: b"Set the current torrent(s)", shortName: b"t", arg: Arg::Required, argName: b"<torrent>" },
    tr_option { val: 990, longName: b"start-paused", description: b"Start added torrents paused", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 991, longName: b"no-start-paused", description: b"Start added torrents unpaused", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 992, longName: b"trash-torrent", description: b"Delete torrents after adding", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 993, longName: b"no-trash-torrent", description: b"Do not delete torrents after adding", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 994, longName: b"sequential-download", description: b"Download the torrent sequentially, starting from <piece> or 0", shortName: b"seq", arg: Arg::Optional, argName: b"<piece>" },
    tr_option { val: 995, longName: b"no-sequential-download", description: b"Download the torrent normally", shortName: b"SEQ", arg: Arg::None, argName: b"" },
    tr_option { val: 984, longName: b"honor-session", description: b"Make the current torrent(s) honor the session limits", shortName: b"hl", arg: Arg::None, argName: b"" },
    tr_option { val: 985, longName: b"no-honor-session", description: b"Make the current torrent(s) not honor the session limits", shortName: b"HL", arg: Arg::None, argName: b"" },
    tr_option { val: b'u' as i32, longName: b"uplimit", description: b"Set the max upload speed in kB/s for the current torrent(s) or globally", shortName: b"u", arg: Arg::Required, argName: b"<speed>" },
    tr_option { val: b'U' as i32, longName: b"no-uplimit", description: b"Disable max upload speed for the current torrent(s) or globally", shortName: b"U", arg: Arg::None, argName: b"" },
    tr_option { val: 830, longName: b"preferred-transports", description: b"Comma-separated list specifying preference of transport protocols", shortName: b"", arg: Arg::Required, argName: b"<protocol(s)>" },
    tr_option { val: 831, longName: b"utp", description: b"*DEPRECATED* Enable \xc2\xb5TP for peer connections", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: 832, longName: b"no-utp", description: b"*DEPRECATED* Disable \xc2\xb5TP for peer connections", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'v' as i32, longName: b"verify", description: b"Verify the current torrent(s)", shortName: b"v", arg: Arg::None, argName: b"" },
    tr_option { val: b'V' as i32, longName: b"version", description: b"Show version number and exit", shortName: b"V", arg: Arg::None, argName: b"" },
    tr_option { val: b'w' as i32, longName: b"download-dir", description: b"When used in conjunction with --add, set the new torrent's download folder. Otherwise, set the default download folder", shortName: b"w", arg: Arg::Required, argName: b"<path>" },
    tr_option { val: b'x' as i32, longName: b"pex", description: b"Enable peer exchange (PEX)", shortName: b"x", arg: Arg::None, argName: b"" },
    tr_option { val: b'X' as i32, longName: b"no-pex", description: b"Disable peer exchange (PEX)", shortName: b"X", arg: Arg::None, argName: b"" },
    tr_option { val: b'y' as i32, longName: b"lpd", description: b"Enable local peer discovery (LPD)", shortName: b"y", arg: Arg::None, argName: b"" },
    tr_option { val: b'Y' as i32, longName: b"no-lpd", description: b"Disable local peer discovery (LPD)", shortName: b"Y", arg: Arg::None, argName: b"" },
    tr_option { val: 941, longName: b"peer-info", description: b"List the current torrent(s)' peers", shortName: b"pi", arg: Arg::None, argName: b"" },
    tr_option { val: 0, longName: b"", description: b"", shortName: b"", arg: Arg::None, argName: b"" },
];
const _: () = assert!(Options[Options.len().wrapping_sub(2)].val != 0);
// [no-equivalent: anonymous namespace; items are private]
// [no-equivalent: anonymous namespace; items are private]
// [no-equivalent: anonymous namespace; items are private]
fn show_usage() {
    tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), shim::strings::c_str(&Usage()).to_bytes(), &Options);
}
// RS-15: `numarg` reports a bad number as an error value; `numarg_or_exit` is the C++ behaviour at the call sites.
struct NotANumber;
fn numarg(arg: &[u8]) -> Result<i64, NotANumber> {
    let mut remainder: &[u8] = b"";
    match tr_num_parse::<i64>(arg, Some(&mut remainder), 10) {
        Some(num) if remainder.is_empty() => Ok(num),
        _ => Err(NotANumber),
    }
}
fn numarg_or_exit(arg: &[u8]) -> i64 {
    let Ok(num) = numarg(arg) else {
        // [deviation: remote.050] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("Not a number: '{}'\n", shim::B(arg));
        show_usage();
        // [deviation: remote.051] exit(EXIT_FAILURE) becomes std::process::exit(libc::EXIT_FAILURE), as in show.rs
        std::process::exit(libc::EXIT_FAILURE);
    };
    return num;
}
// [no-equivalent: anonymous enum; enumerators are module-level consts]
const MODE_META_COMMAND: c_int = 0;
const MODE_TORRENT_ACTION: c_int = 1 << 0;
const MODE_TORRENT_ADD: c_int = 1 << 1;
const MODE_TORRENT_GET: c_int = 1 << 2;
const MODE_TORRENT_REMOVE: c_int = 1 << 3;
const MODE_TORRENT_SET: c_int = 1 << 4;
const MODE_TORRENT_START_STOP: c_int = 1 << 5;
const MODE_SESSION_SET: c_int = 1 << 6;
fn yes_no(b: bool) -> &'static [u8] {
    if b { b"Yes" } else { b"No" }
}
fn enabled(b: bool) -> &'static [u8] {
    if b { b"Enabled" } else { b"Disabled" }
}
// --- RW-24: session-set / torrent-set options (one table instead of five match blocks) ---
// Which map a set option writes to; a row with `side: None` applies to any side (both the torrent and the add map).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Session,
    Torrent,
    Add,
}
// How the option's argument becomes the value of its key.
#[derive(Clone, Copy)]
enum ValueKind {
    Flag(bool),
    Int(i64),
    Lit(&'static [u8]),
    Num,
    Text,
    Parse(&'static [u8]),
    Real(&'static [u8]),
    Files,
    Labels,
    Group,
    NoGroup,
    Time,
    Days,
    Transports,
    ListAdd,
    ListRemove(&'static [u8]),
    Sequential,
}
struct SetOpt {
    opt: c_int,
    mode: c_int,
    side: Option<Side>,
    key: tr_quark,
    kind: ValueKind,
    // a second key written after the first succeeded (the matching `-enabled`/`-limited`/`-mode` key)
    also: Option<(tr_quark, ValueKind)>,
}
const fn so(opt: c_int, mode: c_int, key: tr_quark, kind: ValueKind) -> SetOpt {
    SetOpt { opt, mode, side: None, key, kind, also: None }
}
const fn so_also(opt: c_int, mode: c_int, key: tr_quark, kind: ValueKind, also: (tr_quark, ValueKind)) -> SetOpt {
    SetOpt { opt, mode, side: None, key, kind, also: Some(also) }
}
const fn so_side(opt: c_int, side: Side, key: tr_quark, kind: ValueKind, also: Option<(tr_quark, ValueKind)>) -> SetOpt {
    SetOpt { opt, mode: MODE_SESSION_SET | MODE_TORRENT_SET, side: Some(side), key, kind, also }
}
const SESS: c_int = MODE_SESSION_SET;
const TORR: c_int = MODE_TORRENT_SET;
const TADD: c_int = MODE_TORRENT_SET | MODE_TORRENT_ADD;
const ALL3: c_int = MODE_SESSION_SET | MODE_TORRENT_SET | MODE_TORRENT_ADD;
use ValueKind::{Days, Files, Flag, Int, Lit, ListAdd, ListRemove, Num, Parse, Real, Sequential, Text, Time, Transports};
const SET_OPTS: &[SetOpt] = &[
    so_also(800, SESS, TR_KEY_script_torrent_done_filename, Text, (TR_KEY_script_torrent_done_enabled, Flag(true))),
    so(801, SESS, TR_KEY_script_torrent_done_enabled, Flag(false)),
    so_also(802, SESS, TR_KEY_script_torrent_done_seeding_filename, Text, (TR_KEY_script_torrent_done_seeding_enabled, Flag(true))),
    so(803, SESS, TR_KEY_script_torrent_done_seeding_enabled, Flag(false)),
    so(970, SESS, TR_KEY_alt_speed_enabled, Flag(true)),
    so(971, SESS, TR_KEY_alt_speed_enabled, Flag(false)),
    so(972, SESS, TR_KEY_alt_speed_down, Num),
    so(973, SESS, TR_KEY_alt_speed_up, Num),
    so(974, SESS, TR_KEY_alt_speed_time_enabled, Flag(true)),
    so(975, SESS, TR_KEY_alt_speed_time_enabled, Flag(false)),
    so(976, SESS, TR_KEY_alt_speed_time_begin, Time),
    so(977, SESS, TR_KEY_alt_speed_time_end, Time),
    so(978, SESS, TR_KEY_alt_speed_time_day, Days),
    so_also(99, SESS, TR_KEY_incomplete_dir, Text, (TR_KEY_incomplete_dir_enabled, Flag(true))),
    so(67, SESS, TR_KEY_incomplete_dir_enabled, Flag(false)),
    so(101, SESS, TR_KEY_cache_size_mib, Parse(b"Argument to '-e'/'--cache' should be an integer")), // [deviation: remote.409]
    so(910, SESS, TR_KEY_encryption, Lit(b"required")),
    so(911, SESS, TR_KEY_encryption, Lit(b"preferred")),
    so(912, SESS, TR_KEY_encryption, Lit(b"tolerated")),
    so(109, SESS, TR_KEY_port_forwarding_enabled, Flag(true)),
    so(77, SESS, TR_KEY_port_forwarding_enabled, Flag(false)),
    so(111, SESS, TR_KEY_dht_enabled, Flag(true)),
    so(79, SESS, TR_KEY_dht_enabled, Flag(false)),
    so(830, SESS, TR_KEY_NONE, Transports),
    so(831, SESS, TR_KEY_utp_enabled, Flag(true)),
    so(832, SESS, TR_KEY_utp_enabled, Flag(false)),
    so(112, SESS, TR_KEY_peer_port, Num),
    so(80, SESS, TR_KEY_peer_port_random_on_start, Flag(true)),
    so(120, SESS, TR_KEY_pex_enabled, Flag(true)),
    so(88, SESS, TR_KEY_pex_enabled, Flag(false)),
    so(121, SESS, TR_KEY_lpd_enabled, Flag(true)),
    so(89, SESS, TR_KEY_lpd_enabled, Flag(false)),
    so_also(953, SESS, TR_KEY_seed_ratio_limit, Real(b"Argument to '-gsr'/'--global-seedratio' should be a number"), (TR_KEY_seed_ratio_limited, Flag(true))), // [deviation: remote.410]
    so(954, SESS, TR_KEY_seed_ratio_limited, Flag(false)),
    so_also(958, SESS, TR_KEY_idle_seeding_limit, Parse(b"Argument to '-gisl'/'--global-idle-seeding-limit' should be an integer"), (TR_KEY_idle_seeding_limit_enabled, Flag(true))), // [deviation: remote.411]
    so(959, SESS, TR_KEY_idle_seeding_limit_enabled, Flag(false)),
    so(990, SESS, TR_KEY_start_added_torrents, Flag(false)),
    so(991, SESS, TR_KEY_start_added_torrents, Flag(true)),
    so(992, SESS, TR_KEY_trash_original_torrent_files, Flag(true)),
    so(993, SESS, TR_KEY_trash_original_torrent_files, Flag(false)),
    // -d -D -u -U -pr: torrent-set when -t was given, session-set otherwise
    so_side(100, Side::Torrent, TR_KEY_download_limit, Num, Some((TR_KEY_download_limited, Flag(true)))),
    so_side(100, Side::Session, TR_KEY_speed_limit_down, Num, Some((TR_KEY_speed_limit_down_enabled, Flag(true)))),
    so_side(68, Side::Torrent, TR_KEY_download_limited, Flag(false), None),
    so_side(68, Side::Session, TR_KEY_speed_limit_down_enabled, Flag(false), None),
    so_side(117, Side::Torrent, TR_KEY_upload_limit, Num, Some((TR_KEY_upload_limited, Flag(true)))),
    so_side(117, Side::Session, TR_KEY_speed_limit_up, Num, Some((TR_KEY_speed_limit_up_enabled, Flag(true)))),
    so_side(85, Side::Torrent, TR_KEY_upload_limited, Flag(false), None),
    so_side(85, Side::Session, TR_KEY_speed_limit_up_enabled, Flag(false), None),
    so_side(930, Side::Torrent, TR_KEY_peer_limit, Parse(b"Argument to '-pr'/'--peers' should be an integer"), None), // [deviation: remote.412]
    so_side(930, Side::Session, TR_KEY_peer_limit_global, Parse(b"Argument to '-pr'/'--peers' should be an integer"), None),
    so(712, TORR, TR_KEY_tracker_remove, ListRemove(b"Argument to '-tr'/'--tracker-remove' should be an integer")), // [deviation: remote.413]
    so_also(950, TORR, TR_KEY_seed_ratio_limit, Real(b"Argument to '-sr'/'--seedratio' should be a number"), (TR_KEY_seed_ratio_mode, Int(1))), // [deviation: remote.414]
    so(951, TORR, TR_KEY_seed_ratio_mode, Int(0)),
    so(952, TORR, TR_KEY_seed_ratio_mode, Int(2)),
    so_also(955, TORR, TR_KEY_seed_idle_limit, Parse(b"Argument to '-isl'/'--idle-seeding-limit' should be an integer"), (TR_KEY_seed_idle_mode, Int(1))), // [deviation: remote.415]
    so(956, TORR, TR_KEY_seed_idle_mode, Int(0)),
    so(957, TORR, TR_KEY_seed_idle_mode, Int(2)),
    so(984, TORR, TR_KEY_honors_session_limits, Flag(true)),
    so(985, TORR, TR_KEY_honors_session_limits, Flag(false)),
    so(103, TADD, TR_KEY_files_wanted, Files),
    so(71, TADD, TR_KEY_files_unwanted, Files),
    so(76, TADD, TR_KEY_NONE, ValueKind::Labels),
    so(730, TADD, TR_KEY_NONE, ValueKind::Group),
    so(731, TADD, TR_KEY_NONE, ValueKind::NoGroup),
    so(900, TADD, TR_KEY_priority_high, Files),
    so(901, TADD, TR_KEY_priority_normal, Files),
    so(902, TADD, TR_KEY_priority_low, Files),
    so(700, TADD, TR_KEY_bandwidth_priority, Int(1)),
    so(701, TADD, TR_KEY_bandwidth_priority, Int(0)),
    so(702, TADD, TR_KEY_bandwidth_priority, Int(-1)),
    so(710, TADD, TR_KEY_tracker_add, ListAdd),
    so(994, ALL3, TR_KEY_sequential_download, Sequential),
    so(995, ALL3, TR_KEY_sequential_download, Flag(false)),
];
fn write_value(args: &mut tr_variant__Map, key: tr_quark, kind: ValueKind, optarg: Option<&[u8]>, status: &mut i32) -> bool {
    let arg = optarg.unwrap_or(b"");
    match kind {
        ValueKind::Flag(b) => { args.insert_or_assign(key, b); }
        ValueKind::Int(n) => { args.insert_or_assign(key, n); }
        ValueKind::Lit(s) => { args.insert_or_assign(key, tr_variant::unmanaged_string(s)); }
        ValueKind::Num => { args.insert_or_assign(key, numarg_or_exit(arg)); }
        ValueKind::Text => { args.insert_or_assign(key, arg); }
        ValueKind::Parse(msg) | ValueKind::ListRemove(msg) => {
            let Some(val) = tr_num_parse::<i64>(arg, None, 10) else {
                shim::strings::c_stderr_write(msg);
                *status |= libc::EXIT_FAILURE;
                return false;
            };
            if matches!(kind, ValueKind::Parse(_)) {
                args.insert_or_assign(key, val);
            } else {
                list_push(args, key, tr_variant::new__2(val));
            }
        }
        ValueKind::Real(msg) => {
            let Some(val) = tr_num_parse__2::<f64>(arg, None) else {
                shim::strings::c_stderr_write(msg);
                *status |= libc::EXIT_FAILURE;
                return false;
            };
            args.insert_or_assign(key, val);
        }
        ValueKind::Files => { args.insert_or_assign(key, make_files_list(arg)); }
        ValueKind::Labels => add_labels(args, arg),
        ValueKind::Group => set_group(args, arg),
        ValueKind::NoGroup => set_group(args, b""),
        ValueKind::Time => add_time(args, key, arg),
        ValueKind::Days => add_days(args, key, arg),
        ValueKind::Transports => set_preferred_transports(args, arg),
        ValueKind::ListAdd => list_push(args, key, tr_variant::new__2(arg)),
        ValueKind::Sequential => {
            args.insert_or_assign(key, true);
            if optarg.is_some() {
                args.insert_or_assign(TR_KEY_sequential_download_from_piece, numarg_or_exit(arg));
            }
        }
    }
    true
}
// push onto the vector at `key`, creating it first
fn list_push(args: &mut tr_variant__Map, key: tr_quark, value: tr_variant) {
    let mut list = args.find_if::<tr_variant__Vector>(key);
    if list.is_none() {
        list = args.insert_or_assign(key, tr_variant::make_vector(1)).0.get_if::<tr_variant__Vector>();
    }
    list.as_mut().unwrap().push(value);
}
fn set_opt_mode(opt: c_int) -> Option<c_int> {
    SET_OPTS.iter().find(|r| r.opt == opt).map(|r| r.mode)
}
// Apply one session-set/torrent-set option: pick the map by mode (as the five blocks it replaces did), then the table row.
fn apply_set_opt(c: c_int, mode: c_int, optarg: Option<&[u8]>, sset: &mut tr_variant, tset: &mut tr_variant, tadd: &mut tr_variant, config: &RemoteConfig, status: &mut i32) {
    let side = if mode & MODE_TORRENT_ADD != 0 && tadd.has_value() {
        Side::Add
    } else if mode & MODE_TORRENT_SET != 0 && (mode & MODE_SESSION_SET == 0 || !config.torrent_ids.is_empty()) {
        Side::Torrent
    } else {
        Side::Session
    };
    let args = match side {
        Side::Add => ensure_tadd(tadd),
        Side::Torrent => ensure_tset(tset),
        Side::Session => ensure_sset(sset),
    };
    let Some(row) = SET_OPTS.iter().find(|r| r.opt == c && r.side.map_or(true, |s| s == side)) else {
        TR_ASSERT_MSG!(false, b"unhandled value");
        return;
    };
    if write_value(args, row.key, row.kind, optarg, status) {
        if let Some((key, kind)) = row.also {
            write_value(args, key, kind, optarg, status);
        }
    }
}
fn get_opt_mode(val: c_int) -> c_int {
    match val {
        // [deviation: remote.052] TR_OPT_ERR and TR_OPT_UNK are i8 constants; the c_int switch uses the named c_int constants TR_OPT_*_C as patterns (RS-15; never guard arms)
        TR_OPT_ERR_C
        | TR_OPT_UNK_C
        | 97 /* 'a' */
        | 98 /* 'b' */
        | 110 /* 'n' */
        | 968
        | 106 /* 'j' */
        | 810
        | 78 /* 'N' */
        | 820
        | 116 /* 't' */
        | 86 /* 'V' */
        | 944
        => return MODE_META_COMMAND,
        105 /* 'i' */
        | 108 /* 'l' */
        | 940
        | 941
        | 942
        | 943
        | 70 /* 'F' */
        => return MODE_TORRENT_GET,
        114 /* 'r' */
        | 840
        => return MODE_TORRENT_REMOVE,
        115 /* 's' */
        | 83 /* 'S' */
        => return MODE_TORRENT_START_STOP,
        118 /* 'v' */
        | 600
        => return MODE_TORRENT_ACTION,
        119 /* 'w' */
        | 850
        | 732
        | 920
        | 921
        | 960
        | 961
        | 962
        | 963
        | 964
        | 965
        => return -1,
        _ => {
            if let Some(mode) = set_opt_mode(val) {
                return mode;
            }
            // [deviation: remote.053] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
            beprint!("unrecognized argument {}\n", val);
            TR_ASSERT_MSG!(false, b"unrecognized argument");
            return -2;
        }
    }
}
fn get_encoded_metainfo(filename: Option<&std::ffi::CStr>) -> Vec<u8> {
    let Some(filename) = filename else { return Vec::new() };
    {
        let mut contents: Vec<u8> = Vec::new();
        if tr_sys_path_exists(filename.as_ptr(), None) && tr_file_read(filename.to_bytes(), &mut contents, None) {
            return tr_base64_encode(&contents);
        }
    }
    return Vec::new();
}
fn rpc_parse_list_str(str: &[u8]) -> tr_variant {
    // [deviation: remote.1623] BUG-44 (A12-B7): capped expansion; a malformed list is reported and sent as a string
    let values = tr_num_parse_range(str, RangeMax);
    let n_values = values.len();
    if n_values == 0 {
        beprint!("Invalid range: '{}'\n", shim::B(str));
        return tr_variant::new__2(str);
    }
    if n_values == 1 {
        return tr_variant::new__2(values[0]);
    }
    let mut num_vec: tr_variant__Vector = Vec::new();
    num_vec.resize_with(n_values, tr_variant::new);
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
    return tr_variant::new__2(num_vec);
}
fn add_id_arg<'a>(params: &mut tr_variant__Map, mut id_str: &'a [u8], fallback: &'a [u8]) {
    if id_str.is_empty() {
        id_str = fallback;
    }
    if id_str.is_empty() {
        // [deviation: remote.054] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("No torrent specified!  Please use the -t option first.\n");
        id_str = sv!("-1"); // no torrent will have this ID, so will act as a no-op
    }
    const IdActive: &[u8] = sv!("active");
    const IdAll: &[u8] = sv!("all");
    if IdActive == id_str {
        params.insert_or_assign(TR_KEY_ids, tr_variant::unmanaged_string__2(TR_KEY_recently_active));
    }
    else if IdAll != id_str {
        let is_list = shim::sv_find_first_of(id_str, b",-") != usize::MAX;
        let mut is_num = true;
        for &ch in id_str {
            // ch is a u8: is_ascii_digit is false for bytes >= 0x80, as isdigit in the C locale.
            is_num = is_num && ch.is_ascii_digit();
        }
        if is_num || is_list {
            params.insert_or_assign(TR_KEY_ids, rpc_parse_list_str(id_str));
        }
        else {
            params.insert_or_assign(TR_KEY_ids, id_str); /* it's a torrent sha hash */
        }
    }
}
fn add_id_arg__2(args: &mut tr_variant__Map, config: &RemoteConfig, fallback: &[u8]) {
    return add_id_arg(args, &config.torrent_ids, fallback);
}
fn add_time(args: &mut tr_variant__Map, key: tr_quark, arg: &[u8]) {
    if arg.len() == 4 {
        let hour = tr_num_parse::<i32>(&arg[0..2], None, 10).unwrap_or(-1);
        let min = tr_num_parse::<i32>(&arg[2..4], None, 10).unwrap_or(-1);
        if 0 <= hour && hour < 24 && 0 <= min && min < 60 {
            args.insert_or_assign(key, min + hour * 60);
            return;
        }
    }
    // [deviation: remote.055] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
    beprint!("Please specify the time of day in 'hhmm' format.\n");
}
fn add_days(args: &mut tr_variant__Map, key: tr_quark, arg: &[u8]) {
    let mut days: i32 = 0;
    if !arg.is_empty() {
        // [deviation: remote.1623] BUG-44 (A12-B7): capped expansion; a malformed list gives no days (the message below)
        for day in tr_num_parse_range(arg, RangeMax).iter_mut() {
            if *day < 0 || *day > 7 {
                continue;
            }
            if *day == 7 {
                *day = 0;
            }
            days |= 1 << *day;
        }
    }
    if days != 0 {
        args.insert_or_assign(key, days);
    }
    else {
        // [deviation: remote.056] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("Please specify the days of the week in '1-3,4,7' format.\n");
    }
}
fn add_labels(args: &mut tr_variant__Map, mut comma_delimited_labels: &[u8]) {
    // [deviation: remote.057] the get-or-insert of the labels vector is split into an insert-if-absent and a lookup (borrow checker: the first lookup's borrow cannot outlive the insert)
    if args.find_if::<tr_variant__Vector>(TR_KEY_labels).is_none() {
        args.insert_or_assign(TR_KEY_labels, tr_variant::make_vector(10));
    }
    let mut labels = args.find_if::<tr_variant__Vector>(TR_KEY_labels).unwrap();
    let mut label: &[u8] = b"";
    while tr_strv_sep__4(&mut comma_delimited_labels, &mut label, b',') {
        labels.push(tr_variant::new__2(label));
    }
}
fn set_group(args: &mut tr_variant__Map, group: &[u8]) {
    // [deviation: remote.653] copies: unmanaged_string() takes only static data (VARIANT-B2)
    args.insert_or_assign(TR_KEY_group, tr_variant::new__2(group));
}
fn set_preferred_transports(args: &mut tr_variant__Map, mut comma_delimited_protocols: &[u8]) {
    // [deviation: remote.058] the get-or-insert of the preferred_transports vector is split into an insert-if-absent and a lookup (borrow checker, as remote.057)
    if args.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports).is_none() {
        args.insert_or_assign(TR_KEY_preferred_transports, tr_variant::make_vector(10));
    }
    let mut preferred_protocols = args.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports).unwrap();
    let mut protocol: &[u8] = b"";
    while tr_strv_sep__4(&mut comma_delimited_protocols, &mut protocol, b',') {
        preferred_protocols.push(tr_variant::new__2(protocol));
    }
}
fn make_files_list(mut str_in: &[u8]) -> tr_variant__Vector {
    if str_in.is_empty() {
        // [deviation: remote.059] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("No files specified!\n");
        str_in = sv!("-1"); // no file will have this index, so should be a no-op
    }
    let mut files: tr_variant__Vector = Vec::new();
    if str_in != sv!("all") {
        files.reserve(100);
        // [deviation: remote.1623] BUG-44 (A12-B7): capped expansion; a malformed list is reported and selects no file
        let indices = tr_num_parse_range(str_in, RangeMax);
        if indices.is_empty() {
            beprint!("Invalid range: '{}'\n", shim::B(str_in));
        }
        for idx in indices {
            files.push(tr_variant::new__2(idx));
        }
    }
    return files;
}
const FilesKeys: [tr_quark; 4] = [
    TR_KEY_files,
    TR_KEY_name,
    TR_KEY_priorities,
    TR_KEY_wanted,
];
const _: () = assert!(FilesKeys[FilesKeys.len().wrapping_sub(1)] != TR_KEY_NONE);
const DetailsKeys: [tr_quark; 57] = [
    TR_KEY_activity_date,
    TR_KEY_added_date,
    TR_KEY_bandwidth_priority,
    TR_KEY_comment,
    TR_KEY_corrupt_ever,
    TR_KEY_creator,
    TR_KEY_date_created,
    TR_KEY_desired_available,
    TR_KEY_done_date,
    TR_KEY_download_dir,
    TR_KEY_downloaded_ever,
    TR_KEY_download_limit,
    TR_KEY_download_limited,
    TR_KEY_error,
    TR_KEY_error_string,
    TR_KEY_eta,
    TR_KEY_group,
    TR_KEY_hash_string,
    TR_KEY_have_unchecked,
    TR_KEY_have_valid,
    TR_KEY_honors_session_limits,
    TR_KEY_id,
    TR_KEY_is_finished,
    TR_KEY_is_private,
    TR_KEY_labels,
    TR_KEY_left_until_done,
    TR_KEY_magnet_link,
    TR_KEY_name,
    TR_KEY_peers_connected,
    TR_KEY_peers_getting_from_us,
    TR_KEY_peers_sending_to_us,
    TR_KEY_peer_limit,
    TR_KEY_percent_done,
    TR_KEY_piece_count,
    TR_KEY_piece_size,
    TR_KEY_rate_download,
    TR_KEY_rate_upload,
    TR_KEY_recheck_progress,
    TR_KEY_seconds_downloading,
    TR_KEY_seconds_seeding,
    TR_KEY_seed_idle_mode,
    TR_KEY_seed_idle_limit,
    TR_KEY_seed_ratio_mode,
    TR_KEY_seed_ratio_limit,
    TR_KEY_sequential_download,
    TR_KEY_sequential_download_from_piece,
    TR_KEY_size_when_done,
    TR_KEY_source,
    TR_KEY_start_date,
    TR_KEY_status,
    TR_KEY_total_size,
    TR_KEY_uploaded_ever,
    TR_KEY_upload_limit,
    TR_KEY_upload_limited,
    TR_KEY_upload_ratio,
    TR_KEY_webseeds,
    TR_KEY_webseeds_sending_to_us,
];
const _: () = assert!(DetailsKeys[DetailsKeys.len().wrapping_sub(1)] != TR_KEY_NONE);
const ListKeys: [tr_quark; 15] = [
    TR_KEY_added_date,
    TR_KEY_error,
    TR_KEY_error_string,
    TR_KEY_eta,
    TR_KEY_id,
    TR_KEY_is_finished,
    TR_KEY_left_until_done,
    TR_KEY_name,
    TR_KEY_peers_getting_from_us,
    TR_KEY_peers_sending_to_us,
    TR_KEY_rate_download,
    TR_KEY_rate_upload,
    TR_KEY_size_when_done,
    TR_KEY_status,
    TR_KEY_upload_ratio,
];
const _: () = assert!(ListKeys[ListKeys.len().wrapping_sub(1)] != TR_KEY_NONE);
// [deviation: remote.651] the curl crate's Handler::write hands the received bytes as a slice and the buffer as `&mut`, so no pointers or user data are passed (RW-24).
fn write_func(ptr: &[u8], vbuf: &mut Vec<u8>) -> usize {
    let n_bytes = ptr.len();
    vbuf.extend_from_slice(ptr);
    return n_bytes;
}
mod header_utils {
    use super::*;
    pub fn parse_header(line: &[u8]) -> Option<(&[u8], &[u8])> {
        const Delimiter: &[u8] = sv!(": ");
        let pos = shim::sv_find(line, Delimiter);
        if pos != usize::MAX {
            let name = tr_strv_strip(&line[..pos]);
            let value = tr_strv_strip(&line[pos.wrapping_add(Delimiter.len())..]);
            return Some((name, value));
        }
        return None;
    }
    pub fn warn_if_unsupported_rpc_version(semver: &[u8]) {
        const ExpectedMajor: i32 = TrRpcVersionSemverMajor;
        let dot = shim::sv_find(semver, &b'.');
        let major_str = &semver[..std::cmp::min(dot, semver.len())];
        let major = tr_num_parse::<i32>(major_str, None, 10);
        if major.is_some_and(|m| m > ExpectedMajor) {
            // [deviation: remote.101] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1); {:s} is B(...)
            beprint!("Warning: Server RPC version is {}, which may be incompatible with our version {}.\n", shim::B(semver), shim::B(TrRpcVersionSemver.as_bytes()));
        }
    }
}
// [deviation: remote.651] the curl crate's Handler::header hands the header line as a slice; the session id and network style live in a HeaderState owned by the handler and are copied back into RemoteConfig after the transfer (RW-24).
fn parse_response_header(ptr: &[u8], config: &mut HeaderState) -> usize {
    use header_utils::*;
    static session_id_header: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(|| tr_strlower(TR_RPC_SESSION_ID_HEADER));
    static rpc_version_header: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(|| tr_strlower(TR_RPC_RPC_VERSION_HEADER));
    let line = ptr;
    if let Some(parsed) = parse_header(line) {
        let (key, val) = parsed;
        let key_lower = tr_strlower(key);
        if key_lower == *session_id_header {
            config.session_id = val.to_vec();
        } else if key_lower == *rpc_version_header {
            config.network_style = api_compat::Style::Tr5;
            warn_if_unsupported_rpc_version(val);
        }
    }
    return line.len();
}
/// What the response header callback writes: the C++ callback wrote `config.session_id` and `config.network_style` through a pointer during the transfer.
struct HeaderState {
    session_id: Vec<u8>,
    network_style: Style,
}
/// The curl handler for one request: body buffer, header state, and libcurl's default `-V` trace output.
struct Collector {
    buf: Vec<u8>,
    headers: HeaderState,
}
impl Handler for Collector {
    fn write(&mut self, data: &[u8]) -> Result<usize, WriteError> {
        Ok(write_func(data, &mut self.buf))
    }
    fn header(&mut self, data: &[u8]) -> bool {
        parse_response_header(data, &mut self.headers);
        true
    }
    // libcurl's own default trace (CURLOPT_VERBOSE without a debug function): text, header in and header out, no body data.
    // [deviation: remote.1627] -V trace goes through Collector::debug (replaces the libcurl default trace).
    fn debug(&mut self, kind: InfoType, data: &[u8]) {
        use std::io::Write;
        let prefix: &[u8] = match kind {
            InfoType::Text => b"* ",
            InfoType::HeaderIn => b"< ",
            InfoType::HeaderOut => b"> ",
            _ => return,
        };
        let mut err = std::io::stderr().lock();
        let _ = err.write_all(prefix);
        let _ = err.write_all(data);
    }
}
fn get_status_string(t: &tr_variant__Map) -> Vec<u8> {
    let status = t.value_if::<i64>(TR_KEY_status);
    if status.is_none() {
        return b"".to_vec();
    }
    let status = status.unwrap();
    // [deviation: remote.105] switch on the int64 status: it is converted to tr_torrent_activity; values outside u8 take the default arm (u8::MAX is no status)
    match tr_torrent_activity(u8::try_from(status).unwrap_or(u8::MAX)) {
        TR_STATUS_DOWNLOAD_WAIT | TR_STATUS_SEED_WAIT => {
            return b"Queued".to_vec();
        }
        TR_STATUS_STOPPED => {
            if t.value_if::<bool>(TR_KEY_is_finished).unwrap_or(false) {
                return b"Finished".to_vec();
            }
            return b"Stopped".to_vec();
        }
        TR_STATUS_CHECK_WAIT => {
            if let Some(percent) = t.value_if::<f64>(TR_KEY_recheck_progress) {
                // [deviation: remote.102] fmt::format becomes bformat! (libraries.md 5.1); `{:.0f}` becomes `{:.0}` (same output for the floored value)
                return bformat!("Will Verify ({:.0}%)", (percent * 100.0).floor());
            }
            return b"Will Verify".to_vec();
        }
        TR_STATUS_CHECK => {
            if let Some(percent) = t.value_if::<f64>(TR_KEY_recheck_progress) {
                // [deviation: remote.103] fmt::format becomes bformat! (libraries.md 5.1); `{:.0f}` becomes `{:.0}` (same output for the floored value)
                return bformat!("Verifying ({:.0}%)", (percent * 100.0).floor());
            }
            return b"Verifying".to_vec();
        }
        TR_STATUS_DOWNLOAD | TR_STATUS_SEED => {
            let from_us = t.value_if::<i64>(TR_KEY_peers_getting_from_us).unwrap_or(0);
            let to_us = t.value_if::<i64>(TR_KEY_peers_sending_to_us).unwrap_or(0);
            if from_us != 0 && to_us != 0 {
                return b"Up & Down".to_vec();
            } else if to_us != 0 {
                return b"Downloading".to_vec();
            } else if from_us == 0 {
                return b"Idle".to_vec();
            }
        let mut left_until_done = t.value_if::<i64>(TR_KEY_left_until_done).unwrap_or(0);
        if left_until_done > 0 {
            return b"Uploading".to_vec();
        }
        return b"Seeding".to_vec();
        }
        _ => {
            return b"Unknown".to_vec();
        }
    }
}
const BandwidthPriorityNames: [&[u8]; 4] = [
    sv!("Low"),
    sv!("Normal"),
    sv!("High"),
    sv!("Invalid"),
];
const _: () = assert!(!BandwidthPriorityNames[BandwidthPriorityNames.len().wrapping_sub(1)].is_empty());
fn format_date<'a, const N: usize>(buf: &'a mut [u8; N], now: i64) -> &'a [u8] {
    let mut begin = buf.as_mut_ptr();
    // [deviation: remote.104] fmt chrono spec `{:%a %b %d %T %Y}` on *std::localtime(&now) becomes shim::fmt_strftime (C strftime, C locale) passed to shim::format_to_n as text; same bytes, truncated to N by format_to_n
    // [upstream-bug: UB-remote-100]
    // SAFETY: begin points at the N bytes of buf, which stay writable for the whole call; format_to_n writes at most N bytes. (The null dereference of std::localtime is the upstream bug above: shim::fmt_strftime uses localtime_r and never dereferences a null.)
    let mut end = unsafe { shim::format_to_n(begin, N, format_args!("{}", shim::B(&shim::fmt_strftime("%a %b %d %T %Y", now)))) }.out;
    // SAFETY: end lies in buf after begin (format_to_n advanced it by at most N), so end - begin bytes of buf are initialised and live for 'a.
    return unsafe { shim::slice_from_raw_parts(begin as *const u8, end.offset_from(begin) as usize) };
}
fn print_details(result: &tr_variant__Map) {
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
    let Some(torrents) = torrents else {
        return;
    };
    for t_var in torrents.iter() {
        let mut t = t_var.get_if__2::<tr_variant__Map>();
        let Some(t) = t else {
            continue;
        };
        let mut buf: [u8; 512] = [0; 512];
// [deviation: remote.150] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("NAME\n");
        if let Some(i) = t.value_if::<i64>(TR_KEY_id) {
// [deviation: remote.151] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Id: {}\n", i);
        }
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_name) {
// [deviation: remote.152] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Name: {}\n", shim::B(sv));
        }
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_hash_string) {
// [deviation: remote.153] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Hash: {}\n", shim::B(sv));
        }
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_magnet_link) {
// [deviation: remote.154] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Magnet: {}\n", shim::B(sv));
        }
        if let Some(l) = t.find_if__2::<tr_variant__Vector>(TR_KEY_labels) {
// [deviation: remote.155] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Labels: ");
            { let mut it: usize = 0; let mut begin: usize = 0; let mut end: usize = l.len();
            while it != end {
                if let Some(sv) = l[it].value_if__2::<&[u8]>() {
// [deviation: remote.156] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                    bprint!("{}{}", shim::B(if it != begin { &b", "[..] } else { &b""[..] }), shim::B(sv));
                }
            it = it.wrapping_add(1); } }
// [deviation: remote.157] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\n");
        }
        let mut sv = t.value_if::<&[u8]>(TR_KEY_group).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.158] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Bandwidth group: {}\n", shim::B(sv));
        }
// [deviation: remote.159] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\n");
// [deviation: remote.160] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("TRANSFER\n");
// [deviation: remote.161] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  State: {}\n", shim::B(&get_status_string(t)));
        if let Some(sv) = t.value_if::<&[u8]>(TR_KEY_download_dir) {
// [deviation: remote.162] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Location: {}\n", shim::B(sv));
        }
        if let Some(b) = t.value_if::<bool>(TR_KEY_sequential_download) {
// [deviation: remote.163] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Sequential Download: {}\n", shim::B(yes_no(b)));
            if let Some(i) = t.value_if::<i64>(TR_KEY_sequential_download_from_piece) {
// [deviation: remote.164] fmt::print becomes bprint! (libraries.md 5.1)
                bprint!("  Sequential Download from piece: {}\n", i);
            }
        }
        if let Some(d) = t.value_if::<f64>(TR_KEY_percent_done) {
// [deviation: remote.165] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Percent Done: {}%\n", shim::B(&strlpercent(100.0 * d)));
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_eta) {
// [deviation: remote.166] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  ETA: {}\n", shim::B(&tr_strltime(i)));
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_rate_download) {
// [deviation: remote.167] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
            bprint!("  Download Speed: {}\n", shim::B(&Speed::new__3(i, SpeedUnits::Byps).to_string__2()));
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_rate_upload) {
// [deviation: remote.168] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
            bprint!("  Upload Speed: {}\n", shim::B(&Speed::new__3(i, SpeedUnits::Byps).to_string__2()));
        }
        if let (Some(i), Some(j)) = (t.value_if::<i64>(TR_KEY_have_unchecked), t.value_if::<i64>(TR_KEY_have_valid)) {
// [deviation: remote.169] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            // [deviation: remote.1617] server integers use saturating arithmetic (A14-B5)
            bprint!("  Have: {} ({} verified)\n", shim::B(&strlsize(i.saturating_add(j))), shim::B(&strlsize(j)));
        }
        if let Some(oi) = t.value_if::<i64>(TR_KEY_size_when_done) {
            let i = oi;
            if i < 1 {
// [deviation: remote.170] fmt::print becomes bprint! (libraries.md 5.1)
                bprint!("  Availability: None\n");
            }
            else if let (Some(j), Some(k)) = (t.value_if::<i64>(TR_KEY_desired_available), t.value_if::<i64>(TR_KEY_left_until_done)) {
// [deviation: remote.171] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                // [deviation: remote.1617] saturating availability arithmetic (A14-B5)
                bprint!("  Availability: {}%\n", shim::B(&strlpercent(availability_pct(j, i, k))));
            }
            if let Some(j) = t.value_if::<i64>(TR_KEY_total_size) {
// [deviation: remote.172] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Total size: {} ({} wanted)\n", shim::B(&strlsize(j)), shim::B(&strlsize(i)));
            }
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_downloaded_ever) {
            let mut corrupt = t.value_if::<i64>(TR_KEY_corrupt_ever).unwrap_or(0);
            if corrupt != 0 {
// [deviation: remote.173] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Downloaded: {} (+{} discarded after failed checksum)\n", shim::B(&strlsize(i)), shim::B(&strlsize(corrupt)));
            }
            else {
// [deviation: remote.174] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Downloaded: {}\n", shim::B(&strlsize(i)));
            }
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_uploaded_ever) {
// [deviation: remote.175] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Uploaded: {}\n", shim::B(&strlsize(i)));
            if let Some(j) = t.value_if::<i64>(TR_KEY_size_when_done) {
// [deviation: remote.176] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Ratio: {}\n", shim::B(&strlratio(i, j)));
            }
        }
        let i = t.value_if::<i64>(TR_KEY_error).unwrap_or(0);
        if i != 0 {
            let sv = t.value_if::<&[u8]>(TR_KEY_error_string).unwrap_or(sv!(""));
            if !sv.is_empty() {
// [deviation: remote.1317] switch on TR_STAT_* constants becomes arms over named i64 constants derived from them (RS-15; show.100 form)
                match i {
                    TR_STAT_TRACKER_WARNING_I64 => {
// [deviation: remote.177] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                        bprint!("  Tracker gave a warning: {}\n", shim::B(sv));
// [no-equivalent: trailing break; the match arm ends the case]
                    }
                    TR_STAT_TRACKER_ERROR_I64 => {
// [deviation: remote.178] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                        bprint!("  Tracker gave an error: {}\n", shim::B(sv));
// [no-equivalent: trailing break; the match arm ends the case]
                    }
                    TR_STAT_LOCAL_ERROR_I64 => {
// [deviation: remote.179] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                        bprint!("  Error: {}\n", shim::B(sv));
// [no-equivalent: trailing break; the match arm ends the case]
                    }
                    _ => {} /* no error */
// [no-equivalent: trailing break; the match arm ends the case]
                }
            }
        }
        if let (Some(i), Some(j), Some(k)) = (t.value_if::<i64>(TR_KEY_peers_connected), t.value_if::<i64>(TR_KEY_peers_getting_from_us), t.value_if::<i64>(TR_KEY_peers_sending_to_us)) {
// [deviation: remote.180] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Peers: connected to {}, uploading to {}, downloading from {}\n", i, j, k);
        }
        if let Some(l) = t.find_if__2::<tr_variant__Vector>(TR_KEY_webseeds) {
            let n = l.len();
            if n > 0 {
                if let Some(i) = t.value_if::<i64>(TR_KEY_webseeds_sending_to_us) {
// [deviation: remote.181] fmt::print becomes bprint! (libraries.md 5.1)
                    bprint!("  Web Seeds: downloading from {} of {} web seeds\n", i, n);
                }
            }
        }
// [deviation: remote.182] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\n");
// [deviation: remote.183] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("HISTORY\n");
        let i = t.value_if::<i64>(TR_KEY_added_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.184] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Date added:       {}\n", shim::B(format_date(&mut buf, i)));
        }
        let i = t.value_if::<i64>(TR_KEY_done_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.185] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Date finished:    {}\n", shim::B(format_date(&mut buf, i)));
        }
        let i = t.value_if::<i64>(TR_KEY_start_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.186] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Date started:     {}\n", shim::B(format_date(&mut buf, i)));
        }
        let i = t.value_if::<i64>(TR_KEY_activity_date).unwrap_or(0);
        if i != 0 {
// [deviation: remote.187] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Latest activity:  {}\n", shim::B(format_date(&mut buf, i)));
        }
        let i = t.value_if::<i64>(TR_KEY_seconds_downloading).unwrap_or(0);
        if i > 0 {
// [deviation: remote.188] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Downloading Time: {}\n", shim::B(&tr_strltime(i)));
        }
        let i = t.value_if::<i64>(TR_KEY_seconds_seeding).unwrap_or(0);
        if i > 0 {
// [deviation: remote.189] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Seeding Time:     {}\n", shim::B(&tr_strltime(i)));
        }
// [deviation: remote.190] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\n");
// [deviation: remote.191] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("ORIGINS\n");
        let i = t.value_if::<i64>(TR_KEY_date_created).unwrap_or(0);
        if i != 0 {
// [deviation: remote.192] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Date created: {}\n", shim::B(format_date(&mut buf, i)));
        }
        if let Some(b) = t.value_if::<bool>(TR_KEY_is_private) {
// [deviation: remote.193] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Public torrent: {}\n", shim::B(yes_no(!b)));
        }
        let sv = t.value_if::<&[u8]>(TR_KEY_comment).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.194] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Comment: {}\n", shim::B(sv));
        }
        let sv = t.value_if::<&[u8]>(TR_KEY_creator).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.195] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Creator: {}\n", shim::B(sv));
        }
        let sv = t.value_if::<&[u8]>(TR_KEY_source).unwrap_or(sv!(""));
        if !sv.is_empty() {
// [deviation: remote.196] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Source: {}\n", shim::B(sv));
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_piece_count) {
// [deviation: remote.197] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Piece Count: {}\n", i);
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_piece_size) {
// [deviation: remote.198] fmt::print becomes bprint! over shim::B; the Memory value prints through to_string__2 (libraries.md 5.1)
            bprint!("  Piece Size: {}\n", shim::B(&Memory::new__3(i, MemoryUnits::Bytes).to_string__2()));
        }
// [deviation: remote.199] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\n");
// [deviation: remote.1300] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("LIMITS & BANDWIDTH\n");
        if let Some(b) = t.value_if::<bool>(TR_KEY_download_limited) {
            if let Some(i) = t.value_if::<i64>(TR_KEY_download_limit) {
// [deviation: remote.1301] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Download Limit: ");
                if b {
// [deviation: remote.1302] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
                    bprint!("{}\n", shim::B(&Speed::new__3(i, SpeedUnits::KByps).to_string__2()));
                }
                else {
// [deviation: remote.1303] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                    bprint!("Unlimited\n");
                }
            }
        }
        if let Some(b) = t.value_if::<bool>(TR_KEY_upload_limited) {
            if let Some(i) = t.value_if::<i64>(TR_KEY_upload_limit) {
// [deviation: remote.1304] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Upload Limit: ");
                if b {
// [deviation: remote.1305] fmt::print becomes bprint! over shim::B; the Speed value prints through to_string__2 (libraries.md 5.1)
                    bprint!("{}\n", shim::B(&Speed::new__3(i, SpeedUnits::KByps).to_string__2()));
                }
                else {
// [deviation: remote.1306] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                    bprint!("Unlimited\n");
                }
            }
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_seed_ratio_mode) {
// [deviation: remote.1318] switch on TR_RATIOLIMIT_* constants becomes arms over named i64 constants derived from them (RS-15; show.100 form)
            match i {
                TR_RATIOLIMIT_GLOBAL_I64 => {
// [deviation: remote.1307] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                    bprint!("  Ratio Limit: Default\n");
// [no-equivalent: trailing break; the match arm ends the case]
                }
                TR_RATIOLIMIT_SINGLE_I64 => {
                    if let Some(d) = t.value_if::<f64>(TR_KEY_seed_ratio_limit) {
// [deviation: remote.1308] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                        bprint!("  Ratio Limit: {}\n", shim::B(&strlratio2(d)));
                    }
// [no-equivalent: trailing break; the match arm ends the case]
                }
                TR_RATIOLIMIT_UNLIMITED_I64 => {
// [deviation: remote.1309] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                    bprint!("  Ratio Limit: Unlimited\n");
// [no-equivalent: trailing break; the match arm ends the case]
                }
                _ => {}
// [no-equivalent: trailing break; the match arm ends the case]
            }
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_seed_idle_mode) {
// [deviation: remote.1319] switch on TR_IDLELIMIT_* constants becomes arms over named i64 constants derived from them (RS-15; show.100 form)
            match i {
                TR_IDLELIMIT_GLOBAL_I64 => {
// [deviation: remote.1310] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                    bprint!("  Idle Limit: Default\n");
// [no-equivalent: trailing break; the match arm ends the case]
                }
                TR_IDLELIMIT_SINGLE_I64 => {
                    if let Some(j) = t.value_if::<i64>(TR_KEY_seed_idle_limit) {
// [deviation: remote.1311] fmt::print becomes bprint! (libraries.md 5.1)
                        bprint!("  Idle Limit: {} minutes\n", j);
                    }
// [no-equivalent: trailing break; the match arm ends the case]
                }
                TR_IDLELIMIT_UNLIMITED_I64 => {
// [deviation: remote.1312] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                    bprint!("  Idle Limit: Unlimited\n");
// [no-equivalent: trailing break; the match arm ends the case]
                }
                _ => {}
// [no-equivalent: trailing break; the match arm ends the case]
            }
        }
        if let Some(b) = t.value_if::<bool>(TR_KEY_honors_session_limits) {
// [deviation: remote.1313] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Honors Session Limits: {}\n", shim::B(yes_no(b)));
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_peer_limit) {
// [deviation: remote.1314] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Peer limit: {}\n", i);
        }
        if let Some(i) = t.value_if::<i64>(TR_KEY_bandwidth_priority) {
// [deviation: remote.1315] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            // [deviation: remote.1617] wrapping index into the 4 names (A14-B5)
            bprint!("  Bandwidth Priority: {}\n", shim::B(BandwidthPriorityNames[bandwidth_priority_index(i)]));
        }
// [deviation: remote.1316] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\n");
    }
}
fn print_file_list(result: &tr_variant__Map) {
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
    if torrents.is_none() {
        return;
    }
    let torrents = torrents.unwrap();
    for t_var in torrents.iter() {
        let t = t_var.get_if__2::<tr_variant__Map>();
        if t.is_none() {
            continue;
        }
        let t = t.unwrap();
        let files = t.find_if__2::<tr_variant__Vector>(TR_KEY_files);
        let priorities = t.find_if__2::<tr_variant__Vector>(TR_KEY_priorities);
        let wanteds = t.find_if__2::<tr_variant__Vector>(TR_KEY_wanted);
        let mut name = t.value_if::<&[u8]>(TR_KEY_name);
        if name.is_none() || files.is_none() || priorities.is_none() || wanteds.is_none() {
            continue;
        }
        let (name, files, priorities, wanteds) = (name.unwrap(), files.unwrap(), priorities.unwrap(), wanteds.unwrap());
        let n = files.len();
        // [deviation: remote.200] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("{} ({} files):\n", shim::B(name), n);
        // [deviation: remote.201] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("{:>3}  {:>5} {:>8} {:>3} {:>9}  {}\n", "#", "Done", "Priority", "Get", "Size", "Name");
        {
            let mut i: usize = 0;
            while i < n {
                'cont: {
                let file = files[i].get_if__2::<tr_variant__Map>();
                if file.is_none() {
                    break 'cont;
                }
                let file = file.unwrap();
                let have = file.value_if::<i64>(TR_KEY_bytes_completed);
                let length = file.value_if::<i64>(TR_KEY_length);
                // [deviation: remote.1618] short priorities/wanted arrays: a missing entry skips the row instead of panicking (A14-B6)
            let priority = priorities.get(i).and_then(|p| p.value_if__2::<i64>());
                let wanted = wanteds.get(i).and_then(|w| w.value_if__2::<bool>());
                let filename = file.value_if::<&[u8]>(TR_KEY_name);
                if length.is_none() || filename.is_none() || have.is_none() || priority.is_none() || wanted.is_none() {
                    break 'cont;
                }
                let (length, filename, have, priority, wanted) =
                    (length.unwrap(), filename.unwrap(), have.unwrap(), priority.unwrap(), wanted.unwrap());
                let Pristr = |p: i64| -> &'static [u8] {
                    const PriLow: i64 = TR_PRI_LOW.0 as i64;
                    const PriHigh: i64 = TR_PRI_HIGH.0 as i64;
                    match p {
                        PriLow => return sv!("Low"),
                        PriHigh => return sv!("High"),
                        _ => return sv!("Normal"),
                    }
                };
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
                }
                i = i.wrapping_add(1);
            }
        }
    }
}
fn print_peers_impl(peers: &tr_variant__Vector) {
    // [deviation: remote.203] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("{:<40}  {:<12}  {:<5} {:>8}  {:>8}  {}\n", "Address", "Flags", "Done", "Down", "Up", "Client");
    for peer_var in peers.iter() {
        let peer = peer_var.get_if__2::<tr_variant__Map>();
        if peer.is_none() {
            continue;
        }
        let peer = peer.unwrap();
        let address = peer.value_if::<&[u8]>(TR_KEY_address);
        let client = peer.value_if::<&[u8]>(TR_KEY_client_name);
        let flagstr = peer.value_if::<&[u8]>(TR_KEY_flag_str);
        let progress = peer.value_if::<f64>(TR_KEY_progress);
        let rate_to_client = peer.value_if::<i64>(TR_KEY_rate_to_client);
        let rate_to_peer = peer.value_if::<i64>(TR_KEY_rate_to_peer);
        if address.is_some() && client.is_some() && progress.is_some() && flagstr.is_some() && rate_to_client.is_some() && rate_to_peer.is_some() {
            let (address, client, progress, flagstr, rate_to_client, rate_to_peer) = (
                address.unwrap(),
                client.unwrap(),
                progress.unwrap(),
                flagstr.unwrap(),
                rate_to_client.unwrap(),
                rate_to_peer.unwrap(),
            );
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
        }
    }
}
fn print_peers(result: &tr_variant__Map) {
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
    if torrents.is_none() {
        return;
    }
    let torrents = torrents.unwrap();
    {
        let mut end = torrents.len();
        let mut it: usize = 0;
        while it != end {
            'cont: {
                let t = torrents[it].get_if__2::<tr_variant__Map>();
                if t.is_none() {
                    break 'cont;
                }
                let t = t.unwrap();
                { let mut peers = t.find_if__2::<tr_variant__Vector>(TR_KEY_peers);
                if peers.is_some() {
                    let peers = peers.unwrap();
                    print_peers_impl(peers);
                    if it.wrapping_add(1) < end {
                        // [deviation: remote.205] fmt::print becomes bprint! (libraries.md 5.1)
                        bprint!("\n");
                    }
                } }
            }
            it = it.wrapping_add(1);
        }
    }
}
fn print_pieces_impl(raw: &[u8], piece_count: usize) {
    let str = tr_base64_decode(raw);
    // [deviation: remote.206] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("  ");
    let mut piece: usize = 0;
    const col_width: usize = 0b111111; // 64 - 1
    for &ch in str.iter() {
        { let mut bit: i32 = 0;
            while piece < piece_count && bit < 8 {
                // [deviation: remote.207] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("{}", shim::B(&[if ((ch as i32) & (1 << (7 - bit))) != 0 { b'1' } else { b'0' }]));
            bit += 1;
            piece = piece.wrapping_add(1);
            } }
        // [deviation: remote.208] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!(" ");
        if (piece & col_width) == 0 {
            // [deviation: remote.209] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\n  ");
        }
    }
    // [deviation: remote.210] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("\n");
}
fn print_pieces(result: &tr_variant__Map) {
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
    if torrents.is_none() {
        return;
    }
    let torrents = torrents.unwrap();
    {
        let mut end = torrents.len();
        let mut it: usize = 0;
        while it != end {
            'cont: {
                let t = torrents[it].get_if__2::<tr_variant__Map>();
                if t.is_none() {
                    break 'cont;
                }
                let t = t.unwrap();
                let piece_count = t.value_if::<i64>(TR_KEY_piece_count);
                let pieces = t.value_if::<&[u8]>(TR_KEY_pieces);
                if piece_count.is_none() || pieces.is_none() {
                    break 'cont;
                }
                let (piece_count, pieces) = (piece_count.unwrap(), pieces.unwrap());
                TR_ASSERT!(piece_count >= 0);
                print_pieces_impl(pieces, piece_count as usize);
                if it.wrapping_add(1) < end {
                    // [deviation: remote.211] fmt::print becomes bprint! (libraries.md 5.1)
                    bprint!("\n");
                }
            }
            it = it.wrapping_add(1);
        }
    }
}
fn print_port_test(result: &tr_variant__Map) {
    { let mut is_open = result.value_if::<bool>(TR_KEY_port_is_open);
    if is_open.is_some() {
        let is_open = is_open.unwrap();
        // [deviation: remote.212] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("Port is open: {}\n", if is_open { "Yes" } else { "No" });
    } }
}
fn print_torrent_list(result: &tr_variant__Map) {
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
    if torrents.is_none() {
        return;
    }
    let torrents = torrents.unwrap();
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
    let mut tptrs: Vec<&tr_variant__Map> = Vec::new();
    tptrs.reserve(torrents.len());
    for t_var in torrents.iter() {
        { let mut t = t_var.get_if__2::<tr_variant__Map>();
        if t.is_some() && t.unwrap().value_if::<i64>(TR_KEY_id).is_some() {
            tptrs.push(t.unwrap());
        } }
    }
    tptrs.sort_unstable_by(|f, s| {
        const Min: i64 = i64::MIN;
        let f_time = f.value_if::<i64>(TR_KEY_added_date).unwrap_or(Min);
        let s_time = s.value_if::<i64>(TR_KEY_added_date).unwrap_or(Min);
        return f_time.cmp(&s_time);
    });
    let mut total_size: i64 = 0;
    let mut total_up: i64 = 0;
    let mut total_down: i64 = 0;
    for t in tptrs.iter() {
        let mut o_tor_id = t.value_if::<i64>(TR_KEY_id);
        let mut o_eta = t.value_if::<i64>(TR_KEY_eta);
        let mut o_status = t.value_if::<i64>(TR_KEY_status);
        let mut o_up = t.value_if::<i64>(TR_KEY_rate_upload);
        let mut o_down = t.value_if::<i64>(TR_KEY_rate_download);
        let mut o_size_when_done = t.value_if::<i64>(TR_KEY_size_when_done);
        let mut o_left_until_done = t.value_if::<i64>(TR_KEY_left_until_done);
        let mut o_ratio = t.value_if::<f64>(TR_KEY_upload_ratio);
        let mut o_name = t.value_if::<&[u8]>(TR_KEY_name);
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
            continue;
        }
        let eta = o_eta.unwrap();
        let up = o_up.unwrap();
        let down = o_down.unwrap();
        let size_when_done = o_size_when_done.unwrap();
        let left_until_done = o_left_until_done.unwrap();
        let eta_str: Vec<u8> = if left_until_done != 0 || eta != -1 { eta_to_string(eta) } else { b"Done".to_vec() };
        let error_mark: u8 = if t.value_if::<i64>(TR_KEY_error).unwrap_or(0) != 0 { b'*' } else { b' ' };
        let done_str: Vec<u8> = if size_when_done != 0 {
            let mut s = strlpercent(100.0 * ((size_when_done - left_until_done) as f64) / (size_when_done as f64));
            s.push(b'%');
            s
        } else {
            b"n/a".to_vec()
        };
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
        total_up += up;
        total_down += down;
        total_size += size_when_done - left_until_done;
    }
    // [deviation: remote.215] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
    bprint!(
        "Sum:            {:>9}             {:8.1}  {:8.1}\n",
        shim::B(&strlsize(total_size)),
        Speed::new__3(total_up, SpeedUnits::Byps).count(SpeedUnits::KByps),
        Speed::new__3(total_down, SpeedUnits::Byps).count(SpeedUnits::KByps)
    );
}
fn print_trackers_impl(tracker_stats: &tr_variant__Vector) {
    for t_var in tracker_stats.iter() {
        let t = t_var.get_if__2::<tr_variant__Map>();
        let Some(t) = t else {
            continue;
        };
        let announce_state = t.value_if::<i64>(TR_KEY_announce_state);
        let download_count = t.value_if::<i64>(TR_KEY_download_count);
        let has_announced = t.value_if::<bool>(TR_KEY_has_announced);
        let has_scraped = t.value_if::<bool>(TR_KEY_has_scraped);
        let host = t.value_if::<&[u8]>(TR_KEY_host);
        let is_backup = t.value_if::<bool>(TR_KEY_is_backup);
        let last_announce_peer_count = t.value_if::<i64>(TR_KEY_last_announce_peer_count);
        let last_announce_result = t.value_if::<&[u8]>(TR_KEY_last_announce_result);
        let last_announce_start_time = t.value_if::<i64>(TR_KEY_last_announce_start_time);
        let last_announce_time = t.value_if::<i64>(TR_KEY_last_announce_time);
        let last_scrape_result = t.value_if::<&[u8]>(TR_KEY_last_scrape_result);
        let last_scrape_start_time = t.value_if::<i64>(TR_KEY_last_scrape_start_time);
        let last_scrape_succeeded = t.value_if::<bool>(TR_KEY_last_scrape_succeeded);
        let last_scrape_time = t.value_if::<i64>(TR_KEY_last_scrape_time);
        let last_scrape_timed_out = t.value_if::<bool>(TR_KEY_last_scrape_timed_out);
        let leecher_count = t.value_if::<i64>(TR_KEY_leecher_count);
        let next_announce_time = t.value_if::<i64>(TR_KEY_next_announce_time);
        let next_scrape_time = t.value_if::<i64>(TR_KEY_next_scrape_time);
        let scrape_state = t.value_if::<i64>(TR_KEY_scrape_state);
        let seeder_count = t.value_if::<i64>(TR_KEY_seeder_count);
        let tier = t.value_if::<i64>(TR_KEY_tier);
        let tracker_id = t.value_if::<i64>(TR_KEY_id);
        let last_announce_succeeded = t.value_if::<bool>(TR_KEY_last_announce_succeeded);
        let last_announce_timed_out = t.value_if::<bool>(TR_KEY_last_announce_timed_out);
        let (Some(download_count), Some(has_announced), Some(has_scraped), Some(host), Some(tracker_id), Some(is_backup), Some(announce_state), Some(scrape_state), Some(last_announce_peer_count), Some(last_announce_result), Some(last_announce_start_time), Some(last_announce_succeeded), Some(last_announce_time), Some(last_announce_timed_out), Some(last_scrape_result), Some(last_scrape_start_time), Some(last_scrape_succeeded), Some(last_scrape_time), Some(last_scrape_timed_out), Some(leecher_count), Some(next_announce_time), Some(next_scrape_time), Some(seeder_count), Some(tier)) = (download_count, has_announced, has_scraped, host, tracker_id, is_backup, announce_state, scrape_state, last_announce_peer_count, last_announce_result, last_announce_start_time, last_announce_succeeded, last_announce_time, last_announce_timed_out, last_scrape_result, last_scrape_start_time, last_scrape_succeeded, last_scrape_time, last_scrape_timed_out, leecher_count, next_announce_time, next_scrape_time, seeder_count, tier) else {
            continue;
        };
        let now: i64 = shim::time_now();
// [deviation: remote.251] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("\n");
// [deviation: remote.252] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Tracker {}: {}\n", tracker_id, shim::B(host));
        if is_backup {
// [deviation: remote.253] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Backup on tier {}\n", tier);
            continue;
        }
// [deviation: remote.254] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  Active in tier {}\n", tier);
        if has_announced && announce_state != TR_TRACKER_INACTIVE.0 as i64 {
            let timestr = tr_strltime(now - last_announce_time);
            if last_announce_succeeded {
// [deviation: remote.255] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Got a list of {} peers {} ago\n", last_announce_peer_count, shim::B(&timestr));
            }
            else if last_announce_timed_out {
// [deviation: remote.256] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Peer list request timed out; will retry\n");
            }
            else {
// [deviation: remote.257] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Got an error '{}' {} ago\n", shim::B(last_announce_result), shim::B(&timestr));
            }
        }
// [deviation: remote.258] switch on TR_TRACKER_* constants becomes arms over named i64 constants derived from them (RS-15; show.100 form)
        match announce_state {
            TR_TRACKER_INACTIVE_I64 => {
// [deviation: remote.259] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  No updates scheduled\n");
// [no-equivalent: trailing break; the match arm ends the case]
            }
            TR_TRACKER_WAITING_I64 => {
// [deviation: remote.260] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for more peers in {}\n", shim::B(&tr_strltime(next_announce_time - now)));
// [no-equivalent: trailing break; the match arm ends the case]
            }
            TR_TRACKER_QUEUED_I64 => {
// [deviation: remote.261] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Queued to ask for more peers\n");
// [no-equivalent: trailing break; the match arm ends the case]
            }
            TR_TRACKER_ACTIVE_I64 => {
// [deviation: remote.262] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for more peers now... {}\n", shim::B(&tr_strltime(now - last_announce_start_time)));
// [no-equivalent: trailing break; the match arm ends the case]
            }
            _ => {}
// [no-equivalent: trailing break; the match arm ends the case]
        }
        if has_scraped {
            let timestr = tr_strltime(now - last_scrape_time);
            if last_scrape_succeeded {
// [deviation: remote.263] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Tracker had {} seeders and {} leechers {} ago\n", seeder_count, leecher_count, shim::B(&timestr));
            }
            else if last_scrape_timed_out {
// [deviation: remote.264] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Tracker scrape timed out; will retry\n");
            }
            else {
// [deviation: remote.265] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Got a scrape error '{}' {} ago\n", shim::B(last_scrape_result), shim::B(&timestr));
            }
        }
// [deviation: remote.266] switch on TR_TRACKER_* constants becomes arms over named i64 constants derived from them (RS-15; show.100 form)
        match scrape_state {
            TR_TRACKER_WAITING_I64 => {
// [deviation: remote.267] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for peer counts in {}\n", shim::B(&tr_strltime(next_scrape_time - now)));
// [no-equivalent: trailing break; the match arm ends the case]
            }
            TR_TRACKER_QUEUED_I64 => {
// [deviation: remote.268] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("  Queued to ask for peer counts\n");
// [no-equivalent: trailing break; the match arm ends the case]
            }
            TR_TRACKER_ACTIVE_I64 => {
// [deviation: remote.269] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
                bprint!("  Asking for peer counts now... {}\n", shim::B(&tr_strltime(now - last_scrape_start_time)));
// [no-equivalent: trailing break; the match arm ends the case]
            }
            _ => {}
// [no-equivalent: trailing break; the match arm ends the case]
        }
    }
}
fn print_trackers(result: &tr_variant__Map) {
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
    let Some(torrents) = torrents else {
        return;
    };
    {
        let mut end = torrents.len();
        let mut it: usize = 0;
        while it != end {
            'cont: {
        let t = torrents[it].get_if__2::<tr_variant__Map>();
        let Some(t) = t else {
            break 'cont;
        };
        if let Some(tracker_stats) = t.find_if__2::<tr_variant__Vector>(TR_KEY_tracker_stats) {
            print_trackers_impl(tracker_stats);
            if it.wrapping_add(1) < end {
// [deviation: remote.270] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("\n");
            }
        }
            }
            it = it.wrapping_add(1);
        }
    }
}
fn print_session(result: &tr_variant__Map) {
// [deviation: remote.271] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("VERSION\n");
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_version) {
// [deviation: remote.272] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Daemon version: {}\n", shim::B(sv));
    }
    if let Some(i) = result.value_if::<i64>(TR_KEY_rpc_version) {
// [deviation: remote.273] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  RPC version: {}\n", i);
    }
    if let Some(i) = result.value_if::<i64>(TR_KEY_rpc_version_minimum) {
// [deviation: remote.274] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  RPC minimum version: {}\n", i);
    }
// [deviation: remote.275] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("\n");
// [deviation: remote.276] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("CONFIG\n");
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_config_dir) {
// [deviation: remote.277] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Configuration directory: {}\n", shim::B(sv));
    }
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_download_dir) {
// [deviation: remote.278] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Download directory: {}\n", shim::B(sv));
    }
    if let Some(i) = result.value_if::<i64>(TR_KEY_peer_port) {
// [deviation: remote.279] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  Listen port: {}\n", i);
    }
    if let Some(b) = result.value_if::<bool>(TR_KEY_port_forwarding_enabled) {
// [deviation: remote.280] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Port forwarding enabled: {}\n", shim::B(yes_no(b)));
    }
    if let Some(b) = result.value_if::<bool>(TR_KEY_utp_enabled) {
// [deviation: remote.281] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  µTP enabled: {}\n", shim::B(yes_no(b)));
    }
    if let Some(b) = result.value_if::<bool>(TR_KEY_dht_enabled) {
// [deviation: remote.282] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Distributed hash table enabled: {}\n", shim::B(yes_no(b)));
    }
    if let Some(b) = result.value_if::<bool>(TR_KEY_lpd_enabled) {
// [deviation: remote.283] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Local peer discovery enabled: {}\n", shim::B(yes_no(b)));
    }
    if let Some(b) = result.value_if::<bool>(TR_KEY_pex_enabled) {
// [deviation: remote.284] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Peer exchange allowed: {}\n", shim::B(yes_no(b)));
    }
    if let Some(sv) = result.value_if::<&[u8]>(TR_KEY_encryption) {
// [deviation: remote.285] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Encryption: {}\n", shim::B(sv));
    }
    if let Some(i) = result.value_if::<i64>(TR_KEY_cache_size_mib) {
// [deviation: remote.286] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Maximum memory cache size: {}\n", shim::B(&Memory::new__3(i, MemoryUnits::MBytes).to_string__2()));
    }
    if let Some(b) = result.value_if::<bool>(TR_KEY_sequential_download) {
// [deviation: remote.287] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Sequential download: {}\n", shim::B(yes_no(b)));
    }
    let alt_enabled = result.value_if::<bool>(TR_KEY_alt_speed_enabled);
    let alt_time_enabled = result.value_if::<bool>(TR_KEY_alt_speed_time_enabled);
    let up_enabled = result.value_if::<bool>(TR_KEY_speed_limit_up_enabled);
    let down_enabled = result.value_if::<bool>(TR_KEY_speed_limit_down_enabled);
    let speed_ratio_limited = result.value_if::<bool>(TR_KEY_seed_ratio_limited);
    let idle_seeding_limited = result.value_if::<bool>(TR_KEY_idle_seeding_limit_enabled);
    let alt_down = result.value_if::<i64>(TR_KEY_alt_speed_down);
    let alt_up = result.value_if::<i64>(TR_KEY_alt_speed_up);
    let alt_begin = result.value_if::<i64>(TR_KEY_alt_speed_time_begin);
    let alt_end = result.value_if::<i64>(TR_KEY_alt_speed_time_end);
    let alt_day = result.value_if::<i64>(TR_KEY_alt_speed_time_day);
    let up_limit = result.value_if::<i64>(TR_KEY_speed_limit_up);
    let down_limit = result.value_if::<i64>(TR_KEY_speed_limit_down);
    let peer_limit = result.value_if::<i64>(TR_KEY_peer_limit_global);
    let idle_seeding_limit = result.value_if::<i64>(TR_KEY_idle_seeding_limit);
    let seed_ratio_limit = result.value_if::<f64>(TR_KEY_seed_ratio_limit);
    if alt_down.is_some() && alt_enabled.is_some() && alt_begin.is_some() && alt_time_enabled.is_some() && alt_end.is_some() && alt_day.is_some() && alt_up.is_some() && peer_limit.is_some() && down_limit.is_some() && down_enabled.is_some() && up_limit.is_some() && up_enabled.is_some() && seed_ratio_limit.is_some() && speed_ratio_limited.is_some() && idle_seeding_limited.is_some() && idle_seeding_limit.is_some() {
        let (alt_down, alt_enabled, alt_begin, alt_time_enabled, alt_end, alt_day, alt_up, peer_limit, down_limit, down_enabled, up_limit, up_enabled, seed_ratio_limit, speed_ratio_limited, idle_seeding_limited, idle_seeding_limit) = (alt_down.unwrap(), alt_enabled.unwrap(), alt_begin.unwrap(), alt_time_enabled.unwrap(), alt_end.unwrap(), alt_day.unwrap(), alt_up.unwrap(), peer_limit.unwrap(), down_limit.unwrap(), down_enabled.unwrap(), up_limit.unwrap(), up_enabled.unwrap(), seed_ratio_limit.unwrap(), speed_ratio_limited.unwrap(), idle_seeding_limited.unwrap(), idle_seeding_limit.unwrap());
// [deviation: remote.288] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("\n");
// [deviation: remote.289] fmt::print without arguments becomes bprint! (libraries.md 5.1)
        bprint!("LIMITS\n");
// [deviation: remote.290] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("  Peer limit: {}\n", peer_limit);
// [deviation: remote.291] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Default seed ratio limit: {}\n", shim::B(&if speed_ratio_limited { strlratio2(seed_ratio_limit) } else { b"Unlimited".to_vec() }));
// [deviation: remote.292] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!(
            "  Default idle seeding time limit: {}\n",
            shim::B(&if idle_seeding_limited { [idle_seeding_limit.to_string().into_bytes(), b" minutes".to_vec()].concat() } else { b"Unlimited".to_vec() }));
        let mut effective_up_limit: Vec<u8> = Vec::new();
        if alt_enabled {
            effective_up_limit = Speed::new__3(alt_up, SpeedUnits::KByps).to_string__2();
        }
        else if up_enabled {
            effective_up_limit = Speed::new__3(up_limit, SpeedUnits::KByps).to_string__2();
        }
        else {
            effective_up_limit = b"Unlimited".to_vec();
        }
// [deviation: remote.293] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!(
            "  Upload speed limit: {} ({} limit: {}; {} turtle limit: {})\n",
            shim::B(&effective_up_limit),
            shim::B(enabled(up_enabled)),
            shim::B(&Speed::new__3(up_limit, SpeedUnits::KByps).to_string__2()),
            shim::B(enabled(alt_enabled)),
            shim::B(&Speed::new__3(alt_up, SpeedUnits::KByps).to_string__2()));
        let mut effective_down_limit: Vec<u8> = Vec::new();
        if alt_enabled {
            effective_down_limit = Speed::new__3(alt_down, SpeedUnits::KByps).to_string__2();
        }
        else if down_enabled {
            effective_down_limit = Speed::new__3(down_limit, SpeedUnits::KByps).to_string__2();
        }
        else {
            effective_down_limit = b"Unlimited".to_vec();
        }
// [deviation: remote.294] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!(
            "  Download speed limit: {} ({} limit: {}; {} turtle limit: {})\n",
            shim::B(&effective_down_limit),
            shim::B(enabled(down_enabled)),
            shim::B(&Speed::new__3(down_limit, SpeedUnits::KByps).to_string__2()),
            shim::B(enabled(alt_enabled)),
            shim::B(&Speed::new__3(alt_down, SpeedUnits::KByps).to_string__2()));
        if alt_time_enabled {
// [deviation: remote.295] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!(
                "  Turtle schedule: {:02}:{:02} - {:02}:{:02}  ",
                alt_begin / 60,
                alt_begin % 60,
                alt_end / 60,
                alt_end % 60);
// [deviation: remote.296] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
            if (alt_day & TR_SCHED_SUN.0 as i64) != 0 {
// [deviation: remote.297] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Sun ");
            }
// [deviation: remote.298] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
            if (alt_day & TR_SCHED_MON.0 as i64) != 0 {
// [deviation: remote.299] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Mon ");
            }
// [deviation: remote.1600] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
            if (alt_day & TR_SCHED_TUES.0 as i64) != 0 {
// [deviation: remote.1601] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Tue ");
            }
// [deviation: remote.1602] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
            if (alt_day & TR_SCHED_WED.0 as i64) != 0 {
// [deviation: remote.1603] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Wed ");
            }
// [deviation: remote.1604] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
            if (alt_day & TR_SCHED_THURS.0 as i64) != 0 {
// [deviation: remote.1605] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Thu ");
            }
// [deviation: remote.1606] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
            if (alt_day & TR_SCHED_FRI.0 as i64) != 0 {
// [deviation: remote.1607] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Fri ");
            }
// [deviation: remote.1608] TR_SCHED_* is a tr_sched_day newtype; its bit is tested through .0 as i64 against the i64 day mask (compile)
            if (alt_day & TR_SCHED_SAT.0 as i64) != 0 {
// [deviation: remote.1609] fmt::print without arguments becomes bprint! (libraries.md 5.1)
                bprint!("Sat ");
            }
// [deviation: remote.1610] fmt::print without arguments becomes bprint! (libraries.md 5.1)
            bprint!("\n");
        }
    }
// [deviation: remote.1611] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("\n");
// [deviation: remote.1612] fmt::print without arguments becomes bprint! (libraries.md 5.1)
    bprint!("MISC\n");
    if let Some(b) = result.value_if::<bool>(TR_KEY_start_added_torrents) {
// [deviation: remote.1613] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Autostart added torrents: {}\n", shim::B(yes_no(b)));
    }
    if let Some(b) = result.value_if::<bool>(TR_KEY_trash_original_torrent_files) {
// [deviation: remote.1614] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("  Delete automatically added torrents: {}\n", shim::B(yes_no(b)));
    }
}
fn print_session_stats(result: &tr_variant__Map) {
    if let Some(stats) = result.find_if__2::<tr_variant__Map>(TR_KEY_current_stats) {
        let up = stats.value_if::<i64>(TR_KEY_uploaded_bytes);
        let down = stats.value_if::<i64>(TR_KEY_downloaded_bytes);
        let secs = stats.value_if::<i64>(TR_KEY_seconds_active);
        if let (Some(up), Some(down), Some(secs)) = (up, down, secs) {
// [deviation: remote.300] fmt::print without arguments becomes bprint! (libraries.md 5.1)
            bprint!("\nCURRENT SESSION\n");
// [deviation: remote.301] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Uploaded:   {}\n", shim::B(&strlsize(up)));
// [deviation: remote.302] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Downloaded: {}\n", shim::B(&strlsize(down)));
// [deviation: remote.303] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Ratio:      {}\n", shim::B(&strlratio(up, down)));
// [deviation: remote.304] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Duration:   {}\n", shim::B(&tr_strltime(secs)));
        }
    }
    if let Some(stats) = result.find_if__2::<tr_variant__Map>(TR_KEY_cumulative_stats) {
        let up = stats.value_if::<i64>(TR_KEY_uploaded_bytes);
        let down = stats.value_if::<i64>(TR_KEY_downloaded_bytes);
        let secs = stats.value_if::<i64>(TR_KEY_seconds_active);
        let sessions = stats.value_if::<i64>(TR_KEY_session_count);
        if let (Some(up), Some(down), Some(secs), Some(sessions)) = (up, down, secs, sessions) {
// [deviation: remote.305] fmt::print without arguments becomes bprint! (libraries.md 5.1)
            bprint!("\nTOTAL\n");
// [deviation: remote.306] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("  Started {} times\n", sessions);
// [deviation: remote.307] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Uploaded:   {}\n", shim::B(&strlsize(up)));
// [deviation: remote.308] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Downloaded: {}\n", shim::B(&strlsize(down)));
// [deviation: remote.309] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Ratio:      {}\n", shim::B(&strlratio(up, down)));
// [deviation: remote.310] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("  Duration:   {}\n", shim::B(&tr_strltime(secs)));
        }
    }
}
fn print_groups(result: &tr_variant__Map) {
    let groups = result.find_if__2::<tr_variant__Vector>(TR_KEY_group);
    let Some(groups) = groups else {
        return;
    };
    for group_var in groups.iter() {
        let group = group_var.get_if__2::<tr_variant__Map>();
        let Some(group) = group else {
            continue;
        };
        let name = group.value_if::<&[u8]>(TR_KEY_name);
        let up_enabled = group.value_if::<bool>(TR_KEY_speed_limit_up_enabled);
        let down_enabled = group.value_if::<bool>(TR_KEY_speed_limit_down_enabled);
        let up_limit = group.value_if::<i64>(TR_KEY_speed_limit_up);
        let down_limit = group.value_if::<i64>(TR_KEY_speed_limit_down);
        let honors = group.value_if::<bool>(TR_KEY_honors_session_limits);
        if let (Some(name), Some(down_limit), Some(down_enabled), Some(up_limit), Some(up_enabled), Some(honors)) = (name, down_limit, down_enabled, up_limit, up_enabled, honors) {
// [deviation: remote.311] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("{}: ", shim::B(name));
// [deviation: remote.312] fmt::print becomes bprint! over shim::B; the Speed values print through to_string__2 (libraries.md 5.1)
            bprint!(
                "Upload speed limit: {}, Download speed limit: {}, {} session bandwidth limits\n",
                shim::B(&if up_enabled { Speed::new__3(up_limit, SpeedUnits::KByps).to_string__2() } else { b"unlimited".to_vec() }),
                shim::B(&if down_enabled { Speed::new__3(down_limit, SpeedUnits::KByps).to_string__2() } else { b"unlimited".to_vec() }),
                shim::B(if honors { &b"honors"[..] } else { &b"does not honor"[..] }));
        }
    }
}
fn filter_ids(result: &tr_variant__Map, config: &mut RemoteConfig) {
    let torrents = result.find_if__2::<tr_variant__Vector>(TR_KEY_torrents);
    let Some(torrents) = torrents else {
        return;
    };
    let mut ids: BTreeSet<i64> = BTreeSet::new();
    let mut pos: usize = 0;
    let mut negate = false;
    let mut arg: &[u8] = b"";
// [deviation: remote.317] std::string operator[] at size() yields NUL; the filter byte is read with get() and a 0 default
    if config.filter.get(pos) == Some(&b'~') {
        pos = pos.wrapping_add(1);
        negate = true;
    }
    if config.filter.len() > pos.wrapping_add(1) && config.filter[pos.wrapping_add(1)] == b':' {
        arg = &config.filter[pos.wrapping_add(2)..];
    }
    for t_var in torrents.iter() {
        let t = t_var.get_if__2::<tr_variant__Map>();
        let Some(t) = t else {
            continue;
        };
        let tor_id = t.value_if::<i64>(TR_KEY_id).unwrap_or(-1);
        if tor_id < 0 {
            continue;
        }
        let mut include = negate;
        let status = get_status_string(t);
// [deviation: remote.317] std::string operator[] at size() yields NUL; the filter byte is read with get() and a 0 default
        match config.filter.get(pos).copied().unwrap_or(0) {
            b'i' => { // Status = Idle
                if status == b"Idle" {
                    include = !include;
                }
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            b'd' => { // Downloading (Status is Downloading or Up&Down)
                if shim::sv_find(&status, b"Down") != usize::MAX {
                    include = !include;
                }
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            b'u' => { // Uploading (Status is Uploading, Up&Down or Seeding
                if shim::sv_find(&status, b"Up") != usize::MAX || status == b"Seeding" {
                    include = !include;
                }
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            b'l' => { // label
                if let Some(l) = t.find_if__2::<tr_variant__Vector>(TR_KEY_labels) {
                    for label_var in l.iter() {
                        if let Some(sv) = label_var.value_if__2::<&[u8]>().filter(|sv| *sv == arg) {
                            include = !include;
                            break;
                        }
                    }
                }
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            b'n' => { // Torrent name substring
            let Some(name) = t.value_if::<&[u8]>(TR_KEY_name) else {
                continue;
            };
            if shim::sv_find(name, arg) != usize::MAX {
                include = !include;
            }
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            b'r' => { // Minimal ratio
            let Some(ratio) = t.value_if::<f64>(TR_KEY_upload_ratio) else {
                continue;
            };
            // [deviation: remote.1619] malformed ratio filter is reported and exits 1 instead of panicking (A14-B7)
            let Some(stof_value) = parse_ratio_filter(arg) else {
                beprint!("Invalid ratio filter\n");
                std::process::exit(libc::EXIT_FAILURE);
            };
            if ratio >= f64::from(stof_value) {
                include = !include;
            }
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            b'w' => { // Not all torrent wanted
            let mut total_size = t.value_if::<i64>(TR_KEY_total_size).unwrap_or(-1);
            if total_size < 0 {
                continue;
            }
            let mut size_when_done = t.value_if::<i64>(TR_KEY_size_when_done).unwrap_or(-1);
            if size_when_done < 0 {
                continue;
            }
            if total_size > size_when_done {
                include = !include;
            }
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            _ => {}
            // [no-equivalent: trailing break; the match arm ends the case]
        }
        if include {
            ids.insert(tor_id);
        }
    }
    let mut res = &mut config.torrent_ids;
    res.clear();
    for i in ids.iter() {
        res.extend_from_slice(&[i.to_string().into_bytes(), b",".to_vec()].concat());
    }
    if res.is_empty() {
        *res = b",".to_vec(); // no selected torrents
    }
}
fn print_blocklist_size(result: &tr_variant__Map) {
    if let Some(i) = result.value_if::<i64>(TR_KEY_blocklist_size) {
// [deviation: remote.318] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("Blocklist size: {}\n", i);
    }
}
// [deviation: remote.319] char const* rpcurl becomes &[u8] (the caller holds the URL as a byte string; it prints without the NUL)
fn process_response(rpcurl: &[u8], response: &[u8], config: &mut RemoteConfig) -> c_int {
    if config.json {
// [deviation: remote.320] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("{}\n", shim::B(response));
        return libc::EXIT_SUCCESS;
    }
    if config.debug {
// [deviation: remote.321] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1)
        beprint!("got response (len {}):\n--------\n{}\n--------\n", response.len(), shim::B(response));
    }
    let mut parsed = tr_variant_serde::json().inplace().parse(response);
    let Some(mut parsed) = parsed else {
// [deviation: remote.322] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1)
        beprint!("Unable to parse response '{}'\n", shim::B(response));
        return libc::EXIT_FAILURE;
    };
    api_compat::convert_incoming_data(&mut parsed);
    let top = parsed.get_if::<tr_variant__Map>();
    let Some(top) = top else {
// [deviation: remote.323] fmt::print(stderr, ...) becomes beprint! (libraries.md 5.1)
        beprint!("Response was not a JSON object\n");
        return libc::EXIT_FAILURE;
    };
    if top.value_if::<&[u8]>(TR_KEY_jsonrpc) != Some(Version) {
// [deviation: remote.324] fmt::print(stderr, ...) becomes beprint! over shim::B (libraries.md 5.1)
        beprint!("Response was not JSON-RPC {}\n", shim::B(Version));
        return libc::EXIT_FAILURE;
    }
    if let Some(errmap) = top.find_if__2::<tr_variant__Map>(TR_KEY_error) {
        let mut errmsg: Option<&[u8]> = None;
        if let Some(data) = errmap.find_if__2::<tr_variant__Map>(TR_KEY_data) {
            errmsg = data.value_if::<&[u8]>(TR_KEY_error_string);
        }
        if errmsg.is_none() {
            errmsg = errmap.value_if::<&[u8]>(TR_KEY_message);
        }
// [deviation: remote.325] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
        bprint!("Error: {}\n", shim::B(errmsg.unwrap_or(sv!("unknown error"))));
        return libc::EXIT_FAILURE;
    }
    let mut empty_result = tr_variant__Map::default();
    let mut result = top.find_if__2::<tr_variant__Map>(TR_KEY_result);
    result = if result.is_some() { result } else { Some(&empty_result) };
// [deviation: remote.326] the switch on the i64 id is written as literal arms (value of the ID_* constant as an integer literal, named in a comment) with the fall-through flag form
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
        if __c <= 0 {
            print_session(result.unwrap());
            break 'sw;
        }
        if __c <= 1 {
            print_session_stats(result.unwrap());
            break 'sw;
        }
        if __c <= 2 {
            print_details(result.unwrap());
            break 'sw;
        }
        if __c <= 3 {
            print_file_list(result.unwrap());
            break 'sw;
        }
        if __c <= 4 {
            print_peers(result.unwrap());
            break 'sw;
        }
        if __c <= 5 {
            print_torrent_list(result.unwrap());
            break 'sw;
        }
        if __c <= 6 {
            print_trackers(result.unwrap());
            break 'sw;
        }
        if __c <= 7 {
            print_port_test(result.unwrap());
            break 'sw;
        }
        if __c <= 8 {
            print_pieces(result.unwrap());
            break 'sw;
        }
        if __c <= 9 {
            print_groups(result.unwrap());
            break 'sw;
        }
        if __c <= 10 {
            filter_ids(result.unwrap(), config);
            break 'sw;
        }
        if __c <= 11 {
            print_blocklist_size(result.unwrap());
            break 'sw;
        }
        if __c <= 12 {
        if let Some(b) = result.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_torrent_added) {
            if let Some(id) = b.value_if::<i64>(TR_KEY_id) {
                config.torrent_ids = id.to_string().into_bytes();
            }
        }
        }
        // [no-equivalent: fallthrough attribute; the flag form falls through by construction]
        if __c <= 13 {
// [deviation: remote.327] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
            bprint!("{} returned a successful response\n", shim::B(rpcurl));
            break 'sw;
        }
    }
    return libc::EXIT_SUCCESS;
}
mod flush_utils {
    use super::*;
    // A string option byte-exact (the crate's setters take `&str`, which would turn a non-UTF-8 byte into U+FFFD); the bytes up to the first NUL, as C++ `c_str()` handed libcurl.
    pub fn set_bytes_opt<H>(e: &Easy2<H>, opt: curl_sys::CURLoption, value: &[u8]) {
        let end = value.iter().position(|&b| b == 0).unwrap_or(value.len());
        let c = std::ffi::CString::new(&value[..end]).unwrap_or_default();
        // SAFETY: e.raw() is a live easy handle; `opt` is a string option (URL, USERAGENT, USERPWD, NETRC_FILE) that takes a NUL-terminated string, which libcurl copies before returning.
        let _ = unsafe { curl_sys::curl_easy_setopt(e.raw(), opt, c.as_ptr()) };
    }
    use libtransmission::{quark::*, rpcimpl::*, variant::*};
    use libtransmission::shim;
    // [deviation: remote.651] `RemoteConfig& config` is read-only here (the header callback keeps its own HeaderState), and `std::string* writebuf` is the handler's own buffer: the handle is a curl crate `Easy2<Collector>` that frees itself and its header list on drop (RW-24).
    pub fn tr_curl_easy_init(config: &RemoteConfig) -> Easy2<Collector> {
        let cfg = config;
        // [deviation: remote.1626] the handle is created with Easy2::new (replaces curl_easy_init).
        let mut curl = Easy2::new(Collector { buf: Vec::new(), headers: HeaderState { session_id: cfg.session_id.clone(), network_style: cfg.network_style } });
        // [deviation: remote.350]
        set_bytes_opt(&curl, curl_sys::CURLOPT_USERAGENT, &bformat!("{}/{}", shim::B(MyName), shim::B(LONG_VERSION_STRING)));
        // [no-equivalent: Collector::write is the write function]
        // [no-equivalent: Collector::buf is the write data]
        // [no-equivalent: Collector::headers is the header data]
        // [no-equivalent: Collector::header is the header function]
        // [upstream-bug: UB-remote-350]
        let _ = curl.post(true);
        // [upstream-bug: UB-remote-350]
        let _ = curl.netrc(NetRc::Optional);
        // [upstream-bug: UB-remote-350]
        let _ = curl.http_auth(Auth::new().auto(true));
        // [upstream-bug: UB-remote-350]
        let _ = curl.verbose(cfg.debug);
        let _ = curl.accept_encoding("");
        { let str = &cfg.unix_socket_path; if !str.is_empty() {
            let _ = curl.unix_socket_path(Some(std::path::Path::new(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(str))));
        } }
        { let str = &cfg.netrc; if !str.is_empty() {
            // The curl crate has no CURLOPT_NETRC_FILE setter: set_bytes_opt.
            set_bytes_opt(&curl, curl_sys::CURLOPT_NETRC_FILE, str);
        } }
        { let str = &cfg.auth; if !str.is_empty() {
            // CURLOPT_USERPWD verbatim ("user:password"; libcurl splits it at the first ':').
            set_bytes_opt(&curl, curl_sys::CURLOPT_USERPWD, str);
        } }
        // [deviation: remote.1615] --ssl verifies certificates by default (PD-4, D-703); TR_REMOTE_SSL_NO_VERIFY=1 is the opt-out for self-signed setups (A14-B3)
        if cfg.use_ssl && tls_verify_disabled(&tr_env_get_string(b"TR_REMOTE_SSL_NO_VERIFY", b"")) {
            // [upstream-bug: UB-remote-350]
            let _ = curl.ssl_verify_host(false);
            // [upstream-bug: UB-remote-350]
            let _ = curl.ssl_verify_peer(false);
        }
        { let str = &cfg.session_id; if !str.is_empty() {
            // [deviation: remote.351]
            let h = bformat!("{}: {}", shim::B(TR_RPC_SESSION_ID_HEADER), shim::B(str));
            let mut custom_headers = List::new();
            // [deviation: remote.1624] the session-id header is added through List::append, which copies the string.
            let _ = custom_headers.append(&String::from_utf8_lossy(&h));
            let _ = curl.http_headers(custom_headers);
            // [no-equivalent: the curl crate owns the header list and frees it with the handle]
        } }
        return curl;
    }
    pub fn get_timeout_secs(req: &[u8]) -> u64 {
        if tr_strv_contains(req, *b"\"method\":\"blocklist-update\"") || tr_strv_contains(req, *b"\"method\":\"blocklist_update\"") {
            return 300;
        }
        return 60;
    }
}
// One JSON-RPC request `{jsonrpc, method[, params][, id]}`, sent with `flush`.
fn send_request(rpcurl: &[u8], config: &mut RemoteConfig, method: tr_quark, params: Option<tr_variant__Map>, id: Option<c_int>) -> c_int {
    let mut map = tr_variant__Map::new__2(4);
    map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
    map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(method));
    if let Some(params) = params {
        map.try_emplace(TR_KEY_params, params);
    }
    if let Some(id) = id {
        map.try_emplace(TR_KEY_id, id);
    }
    let mut top = tr_variant::new__2(map);
    flush(rpcurl, &mut top, config)
}
// A 409 hands back a new session id: send once more with it, then give up (bounded; A14-B4).
// [deviation: remote.1616] a 409 retries once with the new session id, then fails (bounded instead of recursing forever) (A14-B4)
fn flush(rpcurl: &[u8], var: &mut tr_variant, config: &mut RemoteConfig) -> c_int {
    let mut status: c_int = libc::EXIT_SUCCESS;
    for attempt in 0..2 {
        let (attempt_status, session_rejected) = flush_once(rpcurl, var, config);
        status |= attempt_status;
        if !session_rejected {
            break;
        }
        if attempt == 1 {
            // [deviation: remote.1616] second 409 in a row: report and fail (A14-B4)
            beprint!("The server rejected the session id twice; giving up\n");
            status |= libc::EXIT_FAILURE;
        }
    }
    var.clear();
    status
}

// One POST; the bool is true when the server answered 409 (session id rejected, `config.session_id` now holds the new one).
fn flush_once(rpcurl: &[u8], var: &mut tr_variant, config: &mut RemoteConfig) -> (c_int, bool) {
    use flush_utils::*;
    // [deviation: remote.357] the header callback no longer writes through `config` during the transfer (its HeaderState is copied back after curl_easy_perform), so `config` stays a plain `&mut` (RW-24).
    libtransmission::api_compat::convert(var, config.network_style);
    let payload = libtransmission::variant::tr_variant_serde::json().compact().to_string(var);
    let scheme: &[u8] = if config.use_ssl { sv!("https") } else { sv!("http") };
    // [deviation: remote.352]
    let rpcurl_http = bformat!("{}://{}", shim::B(scheme), shim::B(rpcurl));
    let mut easy = flush_utils::tr_curl_easy_init(config);
    set_bytes_opt(&easy, curl_sys::CURLOPT_URL, &rpcurl_http);
    // [deviation: remote.362] post_fields_copy hands libcurl its own copy of the payload (with the size set), so no buffer has to outlive curl_easy_perform.
    let _ = easy.post_fields_copy(&payload);
    // [deviation: remote.1625] the request timeout (TIMEOUT_MS) is set through Easy2::timeout with a Duration.
    let _ = easy.timeout(std::time::Duration::from_secs(flush_utils::get_timeout_secs(&payload)));
    if config.debug {
        // [deviation: remote.353]
        beprint!("posting:\n--------\n{}\n--------\n", shim::B(&payload));
    }
    let mut status: c_int = libc::EXIT_SUCCESS;
    let mut session_rejected = false;
    let res = easy.perform();
    // what the header callback saw (session id, RPC version) is copied back before anything below reads `config`
    config.session_id = easy.get_ref().headers.session_id.clone();
    config.network_style = easy.get_ref().headers.network_style;
    let buf = std::mem::take(&mut easy.get_mut().buf);
    match res {
        Err(res) => {
            // [deviation: remote.354]
            let strerror = res.description();
            beprint!("Unable to send request to '{}': {}\n", shim::B(&rpcurl_http), strerror);
            status |= libc::EXIT_FAILURE;
        }
        Ok(()) => match easy.response_code().unwrap_or(0) {
            200 => status |= process_response(rpcurl, &buf, config),
            204 => {
                if !config.json {
                    // [deviation: remote.355]
                    bprint!("{} acknowledged notification\n", shim::B(rpcurl));
                }
            }
            409 => session_rejected = true,
            _ => {
                // [deviation: remote.356]
                beprint!("Unexpected response: {}\n", shim::B(&buf));
                status |= libc::EXIT_FAILURE;
            }
        },
    }
    // the handle (and its header list) is dropped here, before any retry
    (status, session_rejected)
}
fn ensure_sset(sset: &mut tr_variant) -> &mut tr_variant__Map {
        // [deviation: remote.358] the upstream `map` pointer is not kept across the reassignment: NLL (problem case 3) would extend that borrow to the returned reference, so the existence test is a separate statement and the map is looked up again.
        if sset.get_if::<tr_variant__Map>().is_none() {
            *sset = tr_variant::new__2(tr_variant__Map::new__2(4));
            let map = sset.get_if::<tr_variant__Map>().unwrap();
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_set));
            map.try_emplace(TR_KEY_id, ID_NOOP);
        }
        // [deviation: remote.358] the upstream `params` pointer (find_if, then insert_or_assign(...).first.get_if) is not kept either, for the same reason: the existence test is a separate statement and the lookup is repeated for the return value.
        let map = sset.get_if::<tr_variant__Map>().unwrap();
        if map.find_if::<tr_variant__Map>(TR_KEY_params).is_none() {
            map.insert_or_assign(TR_KEY_params, tr_variant__Map::new());
        }
        map.find_if::<tr_variant__Map>(TR_KEY_params).unwrap()
}
fn ensure_tset(tset: &mut tr_variant) -> &mut tr_variant__Map {
        // [deviation: remote.359] same NLL restructure as remote.358 (ensure_sset).
        if tset.get_if::<tr_variant__Map>().is_none() {
            *tset = tr_variant::new__2(tr_variant__Map::new__2(4));
            let map = tset.get_if::<tr_variant__Map>().unwrap();
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_set));
            map.try_emplace(TR_KEY_id, ID_NOOP);
        }
        // [deviation: remote.359] the upstream `params` pointer (find_if, then insert_or_assign(...).first.get_if) is not kept either, for the same reason: the existence test is a separate statement and the lookup is repeated for the return value.
        let map = tset.get_if::<tr_variant__Map>().unwrap();
        if map.find_if::<tr_variant__Map>(TR_KEY_params).is_none() {
            map.insert_or_assign(TR_KEY_params, tr_variant__Map::new__2(1));
        }
        map.find_if::<tr_variant__Map>(TR_KEY_params).unwrap()
}
fn ensure_tadd(tadd: &mut tr_variant) -> &mut tr_variant__Map {
        // [deviation: remote.360] same NLL restructure as remote.358 (ensure_sset).
        if tadd.get_if::<tr_variant__Map>().is_none() {
            *tadd = tr_variant::new__2(tr_variant__Map::new__2(4));
            let map = tadd.get_if::<tr_variant__Map>().unwrap();
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_add));
            map.try_emplace(TR_KEY_id, ID_TORRENT_ADD);
        }
        // [deviation: remote.360] the upstream `args` pointer (find_if, then insert_or_assign(...).first.get_if) is not kept either, for the same reason: the existence test is a separate statement and the lookup is repeated for the return value.
        let map = tadd.get_if::<tr_variant__Map>().unwrap();
        if map.find_if::<tr_variant__Map>(TR_KEY_params).is_none() {
            map.insert_or_assign(TR_KEY_params, tr_variant__Map::new());
        }
        map.find_if::<tr_variant__Map>(TR_KEY_params).unwrap()
}
fn process_args(rpcurl: &[u8], args: &[&std::ffi::CStr], config: &mut RemoteConfig) -> i32 {
    let mut status: i32 = libc::EXIT_SUCCESS;
    let mut optarg: Option<&std::ffi::CStr> = None;
    let mut sset = tr_variant::new();
    let mut tset = tr_variant::new();
    let mut tadd = tr_variant::new();
    let mut rename_from: Vec<u8> = Vec::new();
    loop {
        // [deviation: remote.401]
        let c: i32 = tr_getopt(shim::strings::c_str(&Usage()).to_bytes(), args, &Options, &mut optarg);
        if c == TR_OPT_DONE as i32 {
            break;
        }
        let optarg_sv: &[u8] = optarg.map_or(&b""[..], |a| a.to_bytes());
        { let step_mode = get_opt_mode(c); if step_mode == MODE_META_COMMAND {
            // [deviation: remote.400]
            match c {
            97 /* 'a' */ => {
                if sset.has_value() {
                    status |= flush(rpcurl, &mut sset, config);
                }
                if tadd.has_value() {
                    status |= flush(rpcurl, &mut tadd, config);
                }
                { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
                    let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
                    TR_ASSERT!(params.is_some());
                    if params.is_some() {
                        add_id_arg__2(params.as_mut().unwrap(), config, b"");
                        status |= flush(rpcurl, &mut tset, config);
                    }
                }
                }
                ensure_tadd(&mut tadd);
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            98 /* 'b' */ => {
                config.debug = true;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            106 /* 'j' */ => {
                config.json = true;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            968 => {
                config.unix_socket_path = optarg_sv.to_vec();
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            110 /* 'n' */ => {
                config.auth = optarg_sv.to_vec();
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            810 => {
                { let authstr = tr_env_get_string(b"TR_AUTH", b""); if !authstr.is_empty() {
                    config.auth = authstr;
                }
                else {
                    // [deviation: remote.404]
                    beprint!("The TR_AUTH environment variable is not set\n");
                    // [deviation: remote.1620] a missing TR_AUTH is a failure exit (A14-B8)
                    std::process::exit(libc::EXIT_FAILURE);
                }
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            78 /* 'N' */ => {
                config.netrc = optarg_sv.to_vec();
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            820 => {
                config.use_ssl = true;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            116 /* 't' */ => {
                if tadd.has_value() {
                    status |= flush(rpcurl, &mut tadd, config);
                }
                { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
                    let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
                    TR_ASSERT!(params.is_some());
                    if params.is_some() {
                        add_id_arg__2(params.as_mut().unwrap(), config, b"");
                        status |= flush(rpcurl, &mut tset, config);
                    }
                }
                }
                config.torrent_ids = optarg_sv.to_vec();
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            86 /* 'V' */ => {
                // [deviation: remote.405]
                beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
                std::process::exit(0);
                }
            944 => {
                // [deviation: remote.406]
                bprint!("{}\n", shim::B(if config.torrent_ids.is_empty() { b"all".as_slice() } else { config.torrent_ids.as_slice() }));
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            TR_OPT_ERR_C => {
                // [deviation: remote.407]
                beprint!("invalid option\n");
                show_usage();
                status |= libc::EXIT_FAILURE;
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            TR_OPT_UNK_C => {
                { let mut tadd_map = tadd.get_if::<tr_variant__Map>(); if tadd_map.is_some() {
                    let mut params = tadd_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
                    TR_ASSERT!(params.is_some());
                    if params.is_some() {
                        { let metainfo = get_encoded_metainfo(optarg); if !metainfo.is_empty() {
                            params.as_mut().unwrap().try_emplace(TR_KEY_metainfo, metainfo);
                        }
                        else {
                            params.as_mut().unwrap().try_emplace(TR_KEY_filename, optarg_sv);
                        }
                        }
                    }
                }
                else {
                    // [deviation: remote.408]
                    beprint!("Unknown option: {}\n", shim::B(optarg_sv));
                    status |= libc::EXIT_FAILURE;
                }
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            _ => {
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            }
        }
        else if step_mode == MODE_TORRENT_GET {
            { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
                let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
                TR_ASSERT!(params.is_some());
                if params.is_some() {
                    add_id_arg__2(params.as_mut().unwrap(), config, b"");
                    status |= flush(rpcurl, &mut tset, config);
                }
            }
            }
            let mut map = tr_variant__Map::new__2(3);
            map.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(Version));
            map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_get));
            let mut params = tr_variant__Map::new__2(1);
            let mut fields: tr_variant__Vector = Vec::new();
            match c {
            70 /* 'F' */ => {
                config.filter = optarg_sv.to_vec();
                map.insert_or_assign(TR_KEY_id, ID_FILTER);
                for key in DetailsKeys.iter() {
                    fields.push(tr_variant::unmanaged_string__2(*key));
                }
                add_id_arg__2(&mut params, config, b"all");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            105 /* 'i' */ => {
                map.insert_or_assign(TR_KEY_id, ID_DETAILS);
                for key in DetailsKeys.iter() {
                    fields.push(tr_variant::unmanaged_string__2(*key));
                }
                add_id_arg__2(&mut params, config, b"");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            108 /* 'l' */ => {
                map.insert_or_assign(TR_KEY_id, ID_LIST);
                for key in ListKeys.iter() {
                    fields.push(tr_variant::unmanaged_string__2(*key));
                }
                add_id_arg__2(&mut params, config, b"all");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            940 => {
                map.insert_or_assign(TR_KEY_id, ID_FILES);
                for key in FilesKeys.iter() {
                    fields.push(tr_variant::unmanaged_string__2(*key));
                }
                add_id_arg__2(&mut params, config, b"");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            941 => {
                map.insert_or_assign(TR_KEY_id, ID_PEERS);
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_peers));
                add_id_arg__2(&mut params, config, b"");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            942 => {
                map.insert_or_assign(TR_KEY_id, ID_PIECES);
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_pieces));
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_piece_count));
                add_id_arg__2(&mut params, config, b"");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            943 => {
                map.insert_or_assign(TR_KEY_id, ID_TRACKERS);
                fields.push(tr_variant::unmanaged_string__2(TR_KEY_tracker_stats));
                add_id_arg__2(&mut params, config, b"");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            _ => {
                TR_ASSERT_MSG!(false, b"unhandled value");
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            }
            params.insert_or_assign(TR_KEY_fields, fields);
            map.insert_or_assign(TR_KEY_params, params);
            let mut top = tr_variant::new__2(map);
            status |= flush(rpcurl, &mut top, config);
        }
        else if step_mode > 0 && step_mode & (MODE_SESSION_SET | MODE_TORRENT_SET) != 0 {
            apply_set_opt(c, step_mode, optarg.map(|a| a.to_bytes()), &mut sset, &mut tset, &mut tadd, config, &mut status);
        }
        else if step_mode == MODE_TORRENT_REMOVE {
            let mut params = tr_variant__Map::new__2(2);
            params.try_emplace(TR_KEY_delete_local_data, c == 840);
            add_id_arg__2(&mut params, config, b"");
            status |= send_request(rpcurl, config, TR_KEY_torrent_remove, Some(params), None);
        }
        else if step_mode == MODE_TORRENT_START_STOP {
            let is_stop = c == 83 /* 'S' */;
            { let mut tadd_map = tadd.get_if::<tr_variant__Map>(); if tadd_map.is_some() {
                let mut params = tadd_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
                TR_ASSERT!(params.is_some());
                if params.is_some() {
                    params.as_mut().unwrap().insert_or_assign(TR_KEY_paused, is_stop);
                }
            }
            else {
                let mut params = tr_variant__Map::new__2(1);
                add_id_arg__2(&mut params, config, b"");
                let key = if is_stop { TR_KEY_torrent_stop } else { TR_KEY_torrent_start };
                status |= send_request(rpcurl, config, key, Some(params), None);
            }
            }
        }
        else if step_mode == MODE_TORRENT_ACTION {
            // [deviation: remote.402]
            let Method = |option: i32| -> tr_quark {
                match option {
                118 /* 'v' */ => {
                    return TR_KEY_torrent_verify;
                }
                600 => {
                    return TR_KEY_torrent_reannounce;
                }
                _ => {
                    TR_ASSERT_MSG!(false, b"unhandled value");
                    return TR_KEY_NONE;
                }
                }
            };
            { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
                let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
                TR_ASSERT!(params.is_some());
                if params.is_some() {
                    add_id_arg__2(params.as_mut().unwrap(), config, b"");
                    status |= flush(rpcurl, &mut tset, config);
                }
            }
            }
            let mut params = tr_variant__Map::new__2(1);
            add_id_arg__2(&mut params, config, b"");
            let key = Method(c);
            status |= send_request(rpcurl, config, key, Some(params), None);
        }
        else {
            match c {
            920 => {
                {
                    status |= send_request(rpcurl, config, TR_KEY_session_get, None, Some(ID_SESSION));
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            119 /* 'w' */ => {
                {
                    let mut args = if tadd.has_value() { ensure_tadd(&mut tadd) } else { ensure_sset(&mut sset) };
                    args.insert_or_assign(TR_KEY_download_dir, optarg_sv);
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            850 => {
                {
                    status |= send_request(rpcurl, config, TR_KEY_session_close, None, None);
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            963 => {
                {
                    status |= send_request(rpcurl, config, TR_KEY_blocklist_update, None, Some(ID_BLOCKLIST));
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            921 => {
                {
                    status |= send_request(rpcurl, config, TR_KEY_session_stats, None, Some(ID_STATS));
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            962 => {
                {
                    status |= send_request(rpcurl, config, TR_KEY_port_test, None, Some(ID_PORTTEST));
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            960 => {
                {
                    let mut params = tr_variant__Map::new__2(3);
                    params.try_emplace(TR_KEY_location, optarg_sv);
                    params.try_emplace(TR_KEY_move, true);
                    add_id_arg__2(&mut params, config, b"");
                    status |= send_request(rpcurl, config, TR_KEY_torrent_set_location, Some(params), Some(ID_NOOP));
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            961 => {
                { let mut tadd_map = tadd.get_if::<tr_variant__Map>(); if tadd_map.is_some() {
                    let mut params = tadd_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
                    TR_ASSERT!(params.is_some());
                    if params.is_some() {
                        params.as_mut().unwrap().try_emplace(TR_KEY_download_dir, optarg_sv);
                    }
                }
                else {
                    let mut params = tr_variant__Map::new__2(3);
                    params.try_emplace(TR_KEY_location, optarg_sv);
                    params.try_emplace(TR_KEY_move, false);
                    add_id_arg__2(&mut params, config, b"");
                    status |= send_request(rpcurl, config, TR_KEY_torrent_set_location, Some(params), Some(ID_NOOP));
                }
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            964 => {
                {
                    let mut args = tr_variant__Map::new__2(3);
                    args.try_emplace(TR_KEY_path, rename_from.clone());
                    args.try_emplace(TR_KEY_name, optarg_sv);
                    add_id_arg__2(&mut args, config, b"");
                    status |= send_request(rpcurl, config, TR_KEY_torrent_rename_path, Some(args), Some(ID_NOOP));
                    rename_from.clear();
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            965 => {
                rename_from = optarg_sv.to_vec();
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            732 => {
                {
                    status |= send_request(rpcurl, config, TR_KEY_group_get, None, Some(ID_GROUPS));
                }
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            _ => {
                // [deviation: remote.416]
                beprint!("got opt [{}]\n", c);
                // [deviation: remote.1621] an unrecognised getopt code fails the process (A14-B9)
                status |= libc::EXIT_FAILURE;
                show_usage();
                // [no-equivalent: trailing break; the match arm ends the case]
                }
            }
        }
        }
    }
    if tadd.has_value() {
        status |= flush(rpcurl, &mut tadd, config);
    }
    { let mut tset_map = tset.get_if::<tr_variant__Map>(); if tset_map.is_some() {
        let mut params = tset_map.as_mut().unwrap().find_if::<tr_variant__Map>(TR_KEY_params);
        TR_ASSERT!(params.is_some());
        if params.is_some() {
            add_id_arg__2(params.as_mut().unwrap(), config, b"");
            status |= flush(rpcurl, &mut tset, config);
        }
    }
    }
    if sset.has_value() {
        status |= flush(rpcurl, &mut sset, config);
    }
    return status;
}
fn parse_port_string(sv: &[u8], port: &mut u16) -> bool {
    let mut remainder: &[u8] = b"";
    let mut parsed = tr_num_parse::<u16>(sv, Some(&mut remainder), 10);
    let mut ok = parsed.is_some() && remainder.is_empty();
    if ok {
        *port = parsed.unwrap();
    }
    return ok;
}
// [deviation: remote.1622] returns false on an unparsable port (A14-B10)
fn get_host_and_port_and_rpc_url(args: &mut Vec<&std::ffi::CStr>, host: &mut Vec<u8>, port: &mut u16, rpcurl: &mut Vec<u8>, config: &mut RemoteConfig) -> bool {
    // tr_main has checked argc >= 2; a NUL-only argument has no first byte and is not an option.
    let arg1: &std::ffi::CStr = args[1];
    if arg1.to_bytes().first() == Some(&b'-') {
        return true;
    }
    let sv = arg1.to_bytes();
    if tr_strv_starts_with__2(sv, b"http://") {
        // [deviation: remote.500] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...)
        *rpcurl = bformat!("{}/rpc/", shim::B(&sv[7..]));
    } else if tr_strv_starts_with__2(sv, b"https://") {
        config.use_ssl = true;
        // [deviation: remote.501] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...)
        *rpcurl = bformat!("{}/rpc/", shim::B(&sv[8..]));
    } else if parse_port_string(sv, port) {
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
        let first_colon = shim::sv_find(sv, &b':');
        if first_colon == usize::MAX {
            // it was a non-ipv6 host with no port
            *host = sv.to_vec();
        } else {
            let last_colon = sv.iter().rposition(|&c| c == b':').unwrap_or(usize::MAX);
            if first_colon == last_colon {
                if parse_port_string(&sv[last_colon.wrapping_add(1)..], port) {
                    *host = sv[..last_colon].to_vec();
                } else {
                    // [deviation: remote.1622] an unparsable port is an error, not a silent default (A14-B10)
                    beprint!("Invalid port: {}\n", shim::B(&sv[last_colon.wrapping_add(1)..]));
                    return false;
                }
            } else {
                let is_unbracketed_ipv6 = !tr_strv_starts_with(sv, b'[') && last_colon != usize::MAX;
                // [deviation: remote.502] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...)
                *host = if is_unbracketed_ipv6 {
                    bformat!("[{}]", shim::B(sv))
                } else {
                    sv.to_vec()
                };
            }
        }
    }
    // [deviation: remote.652] dropping argv[1] and shifting the rest down is Vec::remove(1) on the argument slice
    args.remove(1);
    true
}
// [no-equivalent: anonymous namespace; items are private]
fn tr_main(mut args: Vec<&std::ffi::CStr>) -> i32 {
    tr_lib_init();
    tr_locale_set_global(c"");
    let mut config = RemoteConfig::default();
    let mut port = DefaultPort;
    let mut host: Vec<u8> = Vec::new();
    let mut rpcurl: Vec<u8> = Vec::new();
    if args.len() < 2 {
        show_usage();
        return libc::EXIT_FAILURE;
    }
    // [deviation: remote.1622] an unparsable host:port stops with failure (A14-B10)
    if !get_host_and_port_and_rpc_url(&mut args, &mut host, &mut port, &mut rpcurl, &mut config) {
        return libc::EXIT_FAILURE;
    }
    if host.is_empty() {
        host = DefaultHost.to_vec();
    }
    if rpcurl.is_empty() {
        // [deviation: remote.503] fmt::format becomes bformat! (libraries.md 5.1); {:s} is B(...), {:d} is {}
        rpcurl = bformat!("{}:{}{}", shim::B(&host), port, shim::B(DefaultUrl));
    }
    return process_args(&rpcurl, &args, &mut config);
}

// Entry point: tr_main is called from `fn main` with the process arguments (utils.rs:118-127 pattern, as show.rs).
pub fn main() -> std::process::ExitCode {
    crate::run_main(|args| tr_main(args.to_vec()))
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
        let url = format!("127.0.0.1:{port}/transmission/rpc");
        let mut var = tr_variant::new();
        let mut config = RemoteConfig::default();
        let status = flush(url.as_bytes(), &mut var, &mut config);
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
        let url = "127.0.0.1:1/transmission/rpc";
        let mut config = RemoteConfig::default();
        let status = process_args(url.as_bytes(), &[cstr(b"transmission-remote\0"), cstr(b"-t\0")], &mut config);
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
