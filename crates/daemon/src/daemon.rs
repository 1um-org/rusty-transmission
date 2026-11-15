use crate::*;
use std::ffi::{c_char, c_int};
//@ upstream: daemon/daemon.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdio>
// [no-equivalent: #include of C/C++ standard library]
use libc;
// [deviation: daemon.251] the libc crate has no `stderr` static; C's stderr is declared here.
extern "C" {
    #[cfg_attr(target_os = "macos", link_name = "__stderrp")]
    static stderr: *mut libc::FILE;
}
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef HAVE_SYS_SIGNALFD_H
// [no-equivalent: preprocessor directive]
//| #include <unistd.h>
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/variant.h>
use libtransmission::variant::*;
//| #include <libtransmission/quark.h>
use libtransmission::quark::*;
//|
//| struct event_base;
// [no-equivalent: forward declaration]
//| struct tr_error;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
// The three forward-declared types are imported from the modules that define them (libtransmission and tr_libevent_sys).
use tr_libevent_sys::*;
use libtransmission::error::*;
use libtransmission::session::*;
//|
//| class tr_daemon
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_daemon() = default;
impl Default for tr_daemon {
    fn default() -> Self {
        Self {
            sigfd_: -1,
            seen_hup_: false,
            config_dir_: Vec::new(),
            settings_: tr_variant::default(),
            my_session_: std::ptr::null_mut(),
            log_file_name_: std::ptr::null(),
            ev_base_: std::ptr::null_mut(),
            log_stream_: std::ptr::null_mut(),
        }
    }
}
//|
//|     ~tr_daemon()
//|     {
impl Drop for tr_daemon {
    fn drop(&mut self) {
//| #ifdef HAVE_SYS_SIGNALFD_H
// [no-equivalent: preprocessor directive]
//|         if (sigfd_ != -1)
//|         {
        if self.sigfd_ != -1 {
//|             close(sigfd_);
            // SAFETY: sigfd_ is the signalfd descriptor opened by setup_signals and is closed only here.
            unsafe { libc::close(self.sigfd_); }
//|         }
        }
//| #endif /* signalfd API */
// [no-equivalent: preprocessor directive]
//|     }
    }
}
//|
//|     bool spawn(bool foreground, int* exit_code, tr_error& error);
// [no-equivalent: declaration; definition in source section]
//|     bool init(int argc, char const* const argv[], bool* foreground, int* ret);
// [no-equivalent: declaration; definition in source section]
//|     void handle_error(tr_error const&) const;
// [no-equivalent: declaration; definition in source section]
//|     int start(bool foreground);
// [no-equivalent: declaration; definition in source section]
//|     void periodic_update();
// [no-equivalent: declaration; definition in source section]
//|     void reconfigure();
// [no-equivalent: declaration; definition in source section]
//|     void stop();
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//| #ifdef HAVE_SYS_SIGNALFD_H
// [no-equivalent: preprocessor directive]
//|     int sigfd_ = -1;
// [no-equivalent: field; see struct tr_daemon below]
//| #endif /* signalfd API */
// [no-equivalent: preprocessor directive]
//|     bool seen_hup_ = false;
// [no-equivalent: field; see struct tr_daemon below]
//|     std::string config_dir_;
// [no-equivalent: field; see struct tr_daemon below]
//|     tr_variant settings_ = {};
// [no-equivalent: field; see struct tr_daemon below]
//|     tr_session* my_session_ = nullptr;
// [no-equivalent: field; see struct tr_daemon below]
//|     char const* log_file_name_ = nullptr;
// [no-equivalent: field; see struct tr_daemon below]
//|     struct event_base* ev_base_ = nullptr;
// [no-equivalent: field; see struct tr_daemon below]
//|     FILE* log_stream_ = nullptr;
// [no-equivalent: field; see struct tr_daemon below]
//|
//|     bool parse_args(int argc, char const* const* argv, bool* dump_settings, bool* foreground, int* exit_code);
// [no-equivalent: declaration; definition in source section]
//|     bool reopen_log_file(char const* filename);
// [no-equivalent: declaration; definition in source section]
//|     bool setup_signals(struct event*& sig_ev);
// [no-equivalent: declaration; definition in source section]
//|     void cleanup_signals(struct event* sig_ev) const;
// [no-equivalent: declaration; definition in source section]
//|     void report_status();
// [no-equivalent: declaration; definition in source section]
//| };
pub struct tr_daemon {
    pub(crate) sigfd_: c_int,
    seen_hup_: bool,
    config_dir_: Vec<u8>,
    settings_: tr_variant,
    my_session_: *mut tr_session,
    log_file_name_: *const c_char,
    pub(crate) ev_base_: *mut event_base,
    log_stream_: *mut libc::FILE,
}
use crate::*;
use std::ffi::{c_short, c_void};
//@ upstream: daemon/daemon.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdio> /* printf */
// [no-equivalent: #include of C/C++ standard library]
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> /* std::back_inserter */
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef HAVE_SYSLOG
// [no-equivalent-block: inactive configuration (HAVE_SYSLOG)]
//| #include <syslog.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <process.h> /* getpid */
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/time.h> /* timeval */
// [no-equivalent: already imported]
//| #include <unistd.h> /* getpid */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
// [no-equivalent: already imported]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use libtransmission::shim::*;
use libtransmission::shim;
//|
//| #include <libtransmission/transmission.h>
use libtransmission::transmission::*;
use libtransmission::platform::*;
use libtransmission::torrent::*;
use libtransmission::torrent_ctor::*;
//|
//| #include <libtransmission/error.h>
// [no-equivalent: already imported]
//| #include <libtransmission/file.h>
use libtransmission::file::*;
//| #include <libtransmission/log.h>
use libtransmission::log::*;
//| #include <libtransmission/quark.h>
// [no-equivalent: already imported]
//| #include <libtransmission/timer-ev.h>
use libtransmission::timer_ev::*;
//| #include <libtransmission/tr-getopt.h>
use libtransmission::tr_getopt::*;
//| #include <libtransmission/tr-strbuf.h>
use libtransmission::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use libtransmission::utils::*;
//| #include <libtransmission/variant.h>
// [no-equivalent: already imported]
//| #include <libtransmission/version.h>
use libtransmission::version::*;
//| #include <libtransmission/watchdir.h>
use libtransmission::watchdir::*;
//|
//| #include "daemon.h"
// [no-equivalent: header of this module is in the same file]
//|
//| struct tr_ctor;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//|
//| #ifdef WITH_SYSTEMD
// [no-equivalent-block: inactive configuration (WITH_SYSTEMD)]
//|
//| #include <cinttypes>
//| #include <ctime>
//|
//| #include <systemd/sd-daemon.h>
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//| // no-op
//| #define sd_notify(status, str)
// [no-equivalent: preprocessor directive]
//| #define sd_notifyf(status, fmt, ...)
// [no-equivalent: preprocessor directive]
// [deviation: daemon.109]
macro_rules! sd_notify { ($($t:tt)*) => {}; }
macro_rules! sd_notifyf { ($($t:tt)*) => {}; }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using libtransmission::Watchdir;
// [no-equivalent: using-declaration; Watchdir names come from watchdir::* above]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| char constexpr MyName[] = "transmission-daemon";
const MyName: &[u8] = b"transmission-daemon";
//| char constexpr Usage[] = "Transmission " LONG_VERSION_STRING
//|                          "  https://transmissionbt.com/\n"
//|                          "A fast and easy BitTorrent client\n"
//|                          "\n"
//|                          "transmission-daemon is a headless Transmission session that can be\n"
//|                          "controlled via transmission-qt, transmission-remote, or its web interface.\n"
//|                          "\n"
//|                          "Usage: transmission-daemon [options]";
// [deviation: daemon.108] LONG_VERSION_STRING expanded to its reference-build value "4.1.4 (0)" (version.rs)
const Usage: &std::ffi::CStr = c"Transmission 4.1.4 (0)  https://transmissionbt.com/\nA fast and easy BitTorrent client\n\ntransmission-daemon is a headless Transmission session that can be\ncontrolled via transmission-qt, transmission-remote, or its web interface.\n\nUsage: transmission-daemon [options]";
//|
//| using Arg = tr_option::Arg;
type Arg = tr_option__Arg;
//| auto constexpr Options = std::array<tr_option, 48>{ {
//|     { 'a', "allowed", "Allowed IP addresses. (Default: " TR_DEFAULT_RPC_WHITELIST ")", "a", Arg::Required, "<list>" },
//|     { 'b', "blocklist", "Enable peer blocklists", "b", Arg::None, nullptr },
//|     { 'B', "no-blocklist", "Disable peer blocklists", "B", Arg::None, nullptr },
//|     { 'c', "watch-dir", "Where to watch for new torrent files", "c", Arg::Required, "<directory>" },
//|     { 'C', "no-watch-dir", "Disable the watch-dir", "C", Arg::None, nullptr },
//|     { 941, "incomplete-dir", "Where to store new torrents until they're complete", nullptr, Arg::Required, "<directory>" },
//|     { 942, "no-incomplete-dir", "Don't store incomplete torrents in a different location", nullptr, Arg::None, nullptr },
//|     { 'd', "dump-settings", "Dump the settings and exit", "d", Arg::None, nullptr },
//|     { 943, "default-trackers", "Trackers for public torrents to use automatically", nullptr, Arg::Required, "<list>" },
//|     { 'e', "logfile", "Dump the log messages to this filename", "e", Arg::Required, "<filename>" },
//|     { 'f', "foreground", "Run in the foreground instead of daemonizing", "f", Arg::None, nullptr },
//|     { 'g', "config-dir", "Where to look for configuration files", "g", Arg::Required, "<path>" },
//|     { 'p', "port", "RPC port (Default: " TR_DEFAULT_RPC_PORT_STR ")", "p", Arg::Required, "<port>" },
//|     { 't', "auth", "Require authentication", "t", Arg::None, nullptr },
//|     { 'T', "no-auth", "Don't require authentication", "T", Arg::None, nullptr },
//|     { 'u', "username", "Set username for authentication", "u", Arg::Required, "<username>" },
//|     { 'v', "password", "Set password for authentication", "v", Arg::Required, "<password>" },
//|     { 'V', "version", "Show version number and exit", "V", Arg::None, nullptr },
//|     { 810,
//|       "log-level",
//|       "Must be 'critical', 'error', 'warn', 'info', 'debug', or 'trace'.",
//|       nullptr,
//|       Arg::Required,
//|       "<level>" },
//|     { 811, "log-error", "Deprecated. Use --log-level=error", nullptr, Arg::None, nullptr },
//|     { 812, "log-info", "Deprecated. Use --log-level=info", nullptr, Arg::None, nullptr },
//|     { 813, "log-debug", "Deprecated. Use --log-level=debug", nullptr, Arg::None, nullptr },
//|     { 'w', "download-dir", "Where to save downloaded data", "w", Arg::Required, "<path>" },
//|     { 800, "paused", "Pause all torrents on startup", nullptr, Arg::None, nullptr },
//|     { 'o', "dht", "Enable distributed hash tables (DHT)", "o", Arg::None, nullptr },
//|     { 'O', "no-dht", "Disable distributed hash tables (DHT)", "O", Arg::None, nullptr },
//|     { 'y', "lpd", "Enable local peer discovery (LPD)", "y", Arg::None, nullptr },
//|     { 'Y', "no-lpd", "Disable local peer discovery (LPD)", "Y", Arg::None, nullptr },
//|     { 830,
//|       "preferred-transports",
//|       "Comma-separated list specifying preference of transport protocols",
//|       nullptr,
//|       Arg::Required,
//|       "<protocol(s)>" },
//|     { 831, "utp", "*DEPRECATED* Enable µTP for peer connections", nullptr, Arg::None, nullptr },
//|     { 832, "no-utp", "*DEPRECATED* Disable µTP for peer connections", nullptr, Arg::None, nullptr },
//|     { 'P', "peerport", "Port for incoming peers (Default: " TR_DEFAULT_PEER_PORT_STR ")", "P", Arg::Required, "<port>" },
//|     { 'm', "portmap", "Enable portmapping via NAT-PMP or UPnP", "m", Arg::None, nullptr },
//|     { 'M', "no-portmap", "Disable portmapping", "M", Arg::None, nullptr },
//|     { 'L',
//|       "peerlimit-global",
//|       "Maximum overall number of peers (Default: " TR_DEFAULT_PEER_LIMIT_GLOBAL_STR ")",
//|       "L",
//|       Arg::Required,
//|       "<limit>" },
//|     { 'l',
//|       "peerlimit-torrent",
//|       "Maximum number of peers per torrent (Default: " TR_DEFAULT_PEER_LIMIT_TORRENT_STR ")",
//|       "l",
//|       Arg::Required,
//|       "<limit>" },
//|     { 910, "encryption-required", "Encrypt all peer connections", "er", Arg::None, nullptr },
//|     { 911, "encryption-preferred", "Prefer encrypted peer connections", "ep", Arg::None, nullptr },
//|     { 912, "encryption-tolerated", "Prefer unencrypted peer connections", "et", Arg::None, nullptr },
//|     { 'i', "bind-address-ipv4", "Where to listen for peer connections", "i", Arg::Required, "<ipv4 addr>" },
//|     { 'I', "bind-address-ipv6", "Where to listen for peer connections", "I", Arg::Required, "<ipv6 addr>" },
//|     { 'r', "rpc-bind-address", "Where to listen for RPC connections", "r", Arg::Required, "<ip addr>" },
//|     { 953,
//|       "global-seedratio",
//|       "All torrents, unless overridden by a per-torrent setting, should seed until a specific ratio",
//|       "gsr",
//|       Arg::Required,
//|       "ratio" },
//|     { 954,
//|       "no-global-seedratio",
//|       "All torrents, unless overridden by a per-torrent setting, should seed regardless of ratio",
//|       "GSR",
//|       Arg::None,
//|       nullptr },
//|     { 994, "sequential-download", "Enable sequential download by default", "seq", Arg::None, nullptr },
//|     { 995, "no-sequential-download", "Disable sequential download by default", "SEQ", Arg::None, nullptr },
//|     { 'x', "pid-file", "Enable PID file", "x", Arg::Required, "<pid-file>" },
//|     { 0, nullptr, nullptr, nullptr, Arg::None, nullptr },
//| } };
// [deviation: daemon.108] the TR_DEFAULT_* and LONG_VERSION_STRING macro pieces of the description strings are expanded to their reference-build values (transmission.rs, version.rs)
const Options: [tr_option; 48] = [
    tr_option { val: b'a' as i32, longName: c"allowed".as_ptr(), description: c"Allowed IP addresses. (Default: 127.0.0.1,::1)".as_ptr(), shortName: c"a".as_ptr(), arg: Arg::Required, argName: c"<list>".as_ptr() },
    tr_option { val: b'b' as i32, longName: c"blocklist".as_ptr(), description: c"Enable peer blocklists".as_ptr(), shortName: c"b".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'B' as i32, longName: c"no-blocklist".as_ptr(), description: c"Disable peer blocklists".as_ptr(), shortName: c"B".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'c' as i32, longName: c"watch-dir".as_ptr(), description: c"Where to watch for new torrent files".as_ptr(), shortName: c"c".as_ptr(), arg: Arg::Required, argName: c"<directory>".as_ptr() },
    tr_option { val: b'C' as i32, longName: c"no-watch-dir".as_ptr(), description: c"Disable the watch-dir".as_ptr(), shortName: c"C".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 941, longName: c"incomplete-dir".as_ptr(), description: c"Where to store new torrents until they're complete".as_ptr(), shortName: std::ptr::null(), arg: Arg::Required, argName: c"<directory>".as_ptr() },
    tr_option { val: 942, longName: c"no-incomplete-dir".as_ptr(), description: c"Don't store incomplete torrents in a different location".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'd' as i32, longName: c"dump-settings".as_ptr(), description: c"Dump the settings and exit".as_ptr(), shortName: c"d".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 943, longName: c"default-trackers".as_ptr(), description: c"Trackers for public torrents to use automatically".as_ptr(), shortName: std::ptr::null(), arg: Arg::Required, argName: c"<list>".as_ptr() },
    tr_option { val: b'e' as i32, longName: c"logfile".as_ptr(), description: c"Dump the log messages to this filename".as_ptr(), shortName: c"e".as_ptr(), arg: Arg::Required, argName: c"<filename>".as_ptr() },
    tr_option { val: b'f' as i32, longName: c"foreground".as_ptr(), description: c"Run in the foreground instead of daemonizing".as_ptr(), shortName: c"f".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'g' as i32, longName: c"config-dir".as_ptr(), description: c"Where to look for configuration files".as_ptr(), shortName: c"g".as_ptr(), arg: Arg::Required, argName: c"<path>".as_ptr() },
    tr_option { val: b'p' as i32, longName: c"port".as_ptr(), description: c"RPC port (Default: 9091)".as_ptr(), shortName: c"p".as_ptr(), arg: Arg::Required, argName: c"<port>".as_ptr() },
    tr_option { val: b't' as i32, longName: c"auth".as_ptr(), description: c"Require authentication".as_ptr(), shortName: c"t".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'T' as i32, longName: c"no-auth".as_ptr(), description: c"Don't require authentication".as_ptr(), shortName: c"T".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'u' as i32, longName: c"username".as_ptr(), description: c"Set username for authentication".as_ptr(), shortName: c"u".as_ptr(), arg: Arg::Required, argName: c"<username>".as_ptr() },
    tr_option { val: b'v' as i32, longName: c"password".as_ptr(), description: c"Set password for authentication".as_ptr(), shortName: c"v".as_ptr(), arg: Arg::Required, argName: c"<password>".as_ptr() },
    tr_option { val: b'V' as i32, longName: c"version".as_ptr(), description: c"Show version number and exit".as_ptr(), shortName: c"V".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 810, longName: c"log-level".as_ptr(), description: c"Must be 'critical', 'error', 'warn', 'info', 'debug', or 'trace'.".as_ptr(), shortName: std::ptr::null(), arg: Arg::Required, argName: c"<level>".as_ptr() },
    tr_option { val: 811, longName: c"log-error".as_ptr(), description: c"Deprecated. Use --log-level=error".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 812, longName: c"log-info".as_ptr(), description: c"Deprecated. Use --log-level=info".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 813, longName: c"log-debug".as_ptr(), description: c"Deprecated. Use --log-level=debug".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'w' as i32, longName: c"download-dir".as_ptr(), description: c"Where to save downloaded data".as_ptr(), shortName: c"w".as_ptr(), arg: Arg::Required, argName: c"<path>".as_ptr() },
    tr_option { val: 800, longName: c"paused".as_ptr(), description: c"Pause all torrents on startup".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'o' as i32, longName: c"dht".as_ptr(), description: c"Enable distributed hash tables (DHT)".as_ptr(), shortName: c"o".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'O' as i32, longName: c"no-dht".as_ptr(), description: c"Disable distributed hash tables (DHT)".as_ptr(), shortName: c"O".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'y' as i32, longName: c"lpd".as_ptr(), description: c"Enable local peer discovery (LPD)".as_ptr(), shortName: c"y".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'Y' as i32, longName: c"no-lpd".as_ptr(), description: c"Disable local peer discovery (LPD)".as_ptr(), shortName: c"Y".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 830, longName: c"preferred-transports".as_ptr(), description: c"Comma-separated list specifying preference of transport protocols".as_ptr(), shortName: std::ptr::null(), arg: Arg::Required, argName: c"<protocol(s)>".as_ptr() },
    tr_option { val: 831, longName: c"utp".as_ptr(), description: c"*DEPRECATED* Enable µTP for peer connections".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 832, longName: c"no-utp".as_ptr(), description: c"*DEPRECATED* Disable µTP for peer connections".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'P' as i32, longName: c"peerport".as_ptr(), description: c"Port for incoming peers (Default: 51413)".as_ptr(), shortName: c"P".as_ptr(), arg: Arg::Required, argName: c"<port>".as_ptr() },
    tr_option { val: b'm' as i32, longName: c"portmap".as_ptr(), description: c"Enable portmapping via NAT-PMP or UPnP".as_ptr(), shortName: c"m".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'M' as i32, longName: c"no-portmap".as_ptr(), description: c"Disable portmapping".as_ptr(), shortName: c"M".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'L' as i32, longName: c"peerlimit-global".as_ptr(), description: c"Maximum overall number of peers (Default: 200)".as_ptr(), shortName: c"L".as_ptr(), arg: Arg::Required, argName: c"<limit>".as_ptr() },
    tr_option { val: b'l' as i32, longName: c"peerlimit-torrent".as_ptr(), description: c"Maximum number of peers per torrent (Default: 50)".as_ptr(), shortName: c"l".as_ptr(), arg: Arg::Required, argName: c"<limit>".as_ptr() },
    tr_option { val: 910, longName: c"encryption-required".as_ptr(), description: c"Encrypt all peer connections".as_ptr(), shortName: c"er".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 911, longName: c"encryption-preferred".as_ptr(), description: c"Prefer encrypted peer connections".as_ptr(), shortName: c"ep".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 912, longName: c"encryption-tolerated".as_ptr(), description: c"Prefer unencrypted peer connections".as_ptr(), shortName: c"et".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'i' as i32, longName: c"bind-address-ipv4".as_ptr(), description: c"Where to listen for peer connections".as_ptr(), shortName: c"i".as_ptr(), arg: Arg::Required, argName: c"<ipv4 addr>".as_ptr() },
    tr_option { val: b'I' as i32, longName: c"bind-address-ipv6".as_ptr(), description: c"Where to listen for peer connections".as_ptr(), shortName: c"I".as_ptr(), arg: Arg::Required, argName: c"<ipv6 addr>".as_ptr() },
    tr_option { val: b'r' as i32, longName: c"rpc-bind-address".as_ptr(), description: c"Where to listen for RPC connections".as_ptr(), shortName: c"r".as_ptr(), arg: Arg::Required, argName: c"<ip addr>".as_ptr() },
    tr_option { val: 953, longName: c"global-seedratio".as_ptr(), description: c"All torrents, unless overridden by a per-torrent setting, should seed until a specific ratio".as_ptr(), shortName: c"gsr".as_ptr(), arg: Arg::Required, argName: c"ratio".as_ptr() },
    tr_option { val: 954, longName: c"no-global-seedratio".as_ptr(), description: c"All torrents, unless overridden by a per-torrent setting, should seed regardless of ratio".as_ptr(), shortName: c"GSR".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 994, longName: c"sequential-download".as_ptr(), description: c"Enable sequential download by default".as_ptr(), shortName: c"seq".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 995, longName: c"no-sequential-download".as_ptr(), description: c"Disable sequential download by default".as_ptr(), shortName: c"SEQ".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'x' as i32, longName: c"pid-file".as_ptr(), description: c"Enable PID file".as_ptr(), shortName: c"x".as_ptr(), arg: Arg::Required, argName: c"<pid-file>".as_ptr() },
    tr_option { val: 0, longName: std::ptr::null(), description: std::ptr::null(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
];
//| static_assert(Options[std::size(Options) - 2].val != 0);
const _: () = assert!(Options[Options.len() - 2].val != 0);
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| [[nodiscard]] std::string getConfigDir(int argc, char const* const* argv)
//| {
fn getConfigDir(argc: i32, argv: *const *const c_char) -> Vec<u8> {
//|     int c;
    let mut c: i32;
//|     char const* optstr;
    let mut optstr: *const c_char = std::ptr::null();
//|     int const ind = tr_optind;
    // SAFETY: tr_optind is the process-wide option index, as upstream reads it.
    let ind: i32 = unsafe { *tr_optind.get() };
//|
//|     while ((c = tr_getopt(Usage, argc, argv, std::data(Options), &optstr)) != TR_OPT_DONE)
//|     {
    // SAFETY: optstr and argv outlive the call; Usage is a const `&CStr` (:284) and Options is a const (:369) whose `Options.as_ptr()` is constant-promoted, so both pointers stay valid, and tr_getopt only reads them.
    while { c = unsafe { tr_getopt(Usage.as_ptr(), argc, argv, Options.as_ptr(), &mut optstr) }; c != TR_OPT_DONE as i32 } {
//|         if (c == 'g')
//|         {
        if c == b'g' as i32 {
//|             return optstr;
            // SAFETY: tr_getopt stored in optstr a pointer into argv, which lives for the whole call.
            return unsafe { shim::cstr_to_sv(optstr) }.to_vec();
//|         }
        }
//|     }
    }
//|
//|     tr_optind = ind;
    // SAFETY: tr_optind is the process-wide option index, as upstream writes it.
    unsafe { *tr_optind.get() = ind; }
//|
//|     return tr_getDefaultConfigDir(MyName);
    return tr_getDefaultConfigDir(MyName);
//| }
}
//|
//| auto onFileAdded(tr_session* session, std::string_view dirname, std::string_view basename)
//| {
fn onFileAdded(session: *mut tr_session, dirname: &[u8], basename: &[u8]) -> Watchdir__Action {
//|     auto const lowercase = tr_strlower(basename);
    let lowercase = tr_strlower(basename);
//|     auto const is_torrent = tr_strv_ends_with(lowercase, ".torrent"sv);
    let is_torrent = tr_strv_ends_with(&lowercase, sv!(".torrent"));
//|     auto const is_magnet = tr_strv_ends_with(lowercase, ".magnet"sv);
    let is_magnet = tr_strv_ends_with(&lowercase, sv!(".magnet"));
//|
//|     if (!is_torrent && !is_magnet)
//|     {
    if !is_torrent && !is_magnet {
//|         return Watchdir::Action::Done;
        return Watchdir__Action::Done;
//|     }
    }
//|
//|     auto const filename = tr_pathbuf{ dirname, '/', basename };
    let filename = tr_pathbuf::new__2((&dirname, &b'/', &basename));
//|     tr_ctor* const ctor = tr_ctorNew(session);
    let ctor: *mut tr_ctor = tr_ctorNew(session);
//|
//|     bool retry = false;
    let mut retry = false;
//|
//|     if (is_torrent)
//|     {
    if is_torrent {
//|         if (!tr_ctorSetMetainfoFromFile(ctor, filename, nullptr))
//|         {
    // SAFETY: ctor is the live tr_ctor from tr_ctorNew above; it is freed only at the end of this function.
    if !tr_ctorSetMetainfoFromFile(unsafe { &mut *ctor }, filename.operator_auto() as *const c_char, None) {
//|             retry = true;
        retry = true;
//|         }
    }
//|     }
//|     else // is_magnet
//|     {
    } else {
//|         auto content = std::vector<char>{};
        let mut content: Vec<u8> = Vec::new();
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         if (!tr_file_read(filename, content, &error))
//|         {
        if !tr_file_read(filename.sv(), &mut content, Some(&mut error)) {
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", basename),
//|                     fmt::arg("error", error.message()),
//|                     fmt::arg("error_code", error.code())));
        // [deviation: daemon.100]
        tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't read '{path}': {error} ({error_code})"), &[("path", &shim::B(basename) as &dyn std::fmt::Display), ("error", &shim::B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]));
//|             retry = true;
            retry = true;
//|         }
//|         else
//|         {
        } else {
//|             content.push_back('\0'); // zero-terminated string
            content.push(0);
//|             auto const* data = std::data(content);
            let data: *const c_char = content.as_ptr() as *const c_char;
//|             if (!tr_ctorSetMetainfoFromMagnetLink(ctor, data, nullptr))
//|             {
            // SAFETY: ctor is the live tr_ctor from tr_ctorNew above; it is freed only at the end of this function.
            if !tr_ctorSetMetainfoFromMagnetLink(unsafe { &mut *ctor }, data, None) {
//|                 retry = true;
                retry = true;
//|             }
            }
//|         }
        }
//|     }
    }
//|
//|     if (retry)
//|     {
    if retry {
//|         tr_ctorFree(ctor);
        tr_ctorFree(ctor);
//|         return Watchdir::Action::Retry;
        return Watchdir__Action::Retry;
//|     }
    }
//|
//|     if (tr_torrentNew(ctor, nullptr) == nullptr)
//|     {
    // SAFETY: ctor is the live tr_ctor from tr_ctorNew above; it is freed only at the end of this function.
    if tr_torrentNew(Some(unsafe { &mut *ctor }), None).is_null() {
//|         tr_logAddError(fmt::format(fmt::runtime(_("Couldn't add torrent file '{path}'")), fmt::arg("path", basename)));
        // [deviation: daemon.101]
        tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't add torrent file '{path}'"), &[("path", &shim::B(basename) as &dyn std::fmt::Display)]));
//|     }
//|     else
//|     {
    } else {
//|         bool trash = false;
        let mut trash = false;
//|         bool const test = tr_ctorGetDeleteSource(ctor, &trash);
        // SAFETY: ctor is the live tr_ctor from tr_ctorNew above; it is freed only at the end of this function.
        let test = tr_ctorGetDeleteSource(Some(unsafe { &*ctor }), Some(&mut trash));
//|
//|         if (test && trash)
//|         {
        if test && trash {
//|             tr_logAddInfo(fmt::format(fmt::runtime(_("Removing torrent file '{path}'")), fmt::arg("path", basename)));
            // [deviation: daemon.102]
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Removing torrent file '{path}'"), &[("path", &shim::B(basename) as &dyn std::fmt::Display)]));
//|
//|             if (auto error = tr_error{}; !tr_sys_path_remove(filename, &error))
//|             {
            let mut error = tr_error::new();
            if !tr_sys_path_remove(filename.operator_auto() as *const c_char, Some(&mut error)) {
//|                 tr_logAddError(
//|                     fmt::format(
//|                         fmt::runtime(_("Couldn't remove '{path}': {error} ({error_code})")),
//|                         fmt::arg("path", basename),
//|                         fmt::arg("error", error.message()),
//|                         fmt::arg("error_code", error.code())));
                // [deviation: daemon.103]
                tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't remove '{path}': {error} ({error_code})"), &[("path", &shim::B(basename) as &dyn std::fmt::Display), ("error", &shim::B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]));
//|             }
            }
//|         }
//|         else
//|         {
        } else {
//|             tr_sys_path_rename(filename, tr_pathbuf{ filename, ".added"sv });
            tr_sys_path_rename(filename.operator_auto() as *const c_char, tr_pathbuf::new__2((&filename, &sv!(".added"))).operator_auto() as *const c_char, None);
//|         }
        }
//|     }
    }
//|
//|     tr_ctorFree(ctor);
    tr_ctorFree(ctor);
//|     return Watchdir::Action::Done;
    return Watchdir__Action::Done;
//| }
}
//|
//| [[nodiscard]] constexpr char const* levelName(tr_log_level level)
//| {
fn levelName(level: tr_log_level) -> &'static [u8] {
//|     switch (level)
//|     {
    match level {
//|     case TR_LOG_CRITICAL:
    TR_LOG_CRITICAL => {
//|         return "CRT";
        return b"CRT";
    }
//|     case TR_LOG_ERROR:
    TR_LOG_ERROR => {
//|         return "ERR";
        return b"ERR";
    }
//|     case TR_LOG_WARN:
    TR_LOG_WARN => {
//|         return "WRN";
        return b"WRN";
    }
//|     case TR_LOG_DEBUG:
    TR_LOG_DEBUG => {
//|         return "dbg";
        return b"dbg";
    }
//|     case TR_LOG_TRACE:
    TR_LOG_TRACE => {
//|         return "trc";
        return b"trc";
    }
//|     default:
    _ => {
//|         return "inf";
        return b"inf";
    }
//|     }
    }
//| }
}
//|
//| void printMessage(
//|     FILE* ostream,
//|     std::chrono::system_clock::time_point now,
//|     tr_log_level level,
//|     std::string_view name,
//|     std::string_view message,
//|     std::string_view filename,
//|     long line)
//| {
fn printMessage(ostream: *mut libc::FILE, now: time_point<system_clock>, level: tr_log_level, name: &[u8], message: &[u8], filename: &[u8], line: i64) {
//|     auto out = tr_strbuf<char, 2048U>{};
    // [deviation: daemon.104] tr_strbuf<char, 2048> replaced by a Vec<u8> (same bytes; the inline capacity is not reproduced)
    let mut out: Vec<u8> = Vec::new();
//|
//|     if (std::empty(name))
//|     {
    if name.is_empty() {
//|         fmt::format_to(std::back_inserter(out), "{:s} ({:s}:{:d})", message, filename, line);
        // [deviation: daemon.105]
        bwrite!(out, "{} ({}:{})", shim::B(message), shim::B(filename), line);
//|     }
//|     else
//|     {
    } else {
//|         fmt::format_to(std::back_inserter(out), "{:s} {:s} ({:s}:{:d})", name, message, filename, line);
        // [deviation: daemon.106]
        bwrite!(out, "{} {} ({}:{})", shim::B(name), shim::B(message), shim::B(filename), line);
//|     }
    }
//|
//|     if (ostream != nullptr)
//|     {
    if !ostream.is_null() {
//|         auto buf = std::array<char, 64>{};
        let mut buf = [0u8; 64];
//|         auto const timestr = tr_logGetTimeStr(now, std::data(buf), std::size(buf));
        // SAFETY: buf is a live 64-byte buffer; the returned view points into buf and is used only while buf is alive.
        let timestr: &[u8] = unsafe { &*tr_logGetTimeStr(now, buf.as_mut_ptr() as *mut c_char, buf.len()) };
//|         fmt::print(ostream, "[{:s}] {:s} {:s}\n", timestr, levelName(level), out.c_str());
        // [deviation: daemon.107] fmt::print to a FILE* replaced by bformat! and fwrite (libraries.md 5.1)
        let text = bformat!("[{}] {} {}\n", shim::B(timestr), shim::B(levelName(level)), shim::B(&out));
        // SAFETY: ostream is the live FILE* given by the caller; text is a live buffer of text.len() bytes.
        unsafe { libc::fwrite(text.as_ptr() as *const c_void, 1, text.len(), ostream); }
//|     }
    }
//|
//| #ifdef HAVE_SYSLOG
//|
//|     else /* daemon... write to syslog */
//|     {
//|         int priority;
//|
//|         /* figure out the syslog priority */
//|         switch (level)
//|         {
//|         case TR_LOG_CRITICAL:
//|             priority = LOG_CRIT;
//|             break;
//|
//|         case TR_LOG_ERROR:
//|             priority = LOG_ERR;
//|             break;
//|
//|         case TR_LOG_WARN:
//|             priority = LOG_WARNING;
//|             break;
//|
//|         case TR_LOG_INFO:
//|             priority = LOG_INFO;
//|             break;
//|
//|         default:
//|             priority = LOG_DEBUG;
//|             break;
//|         }
//|
//|         syslog(priority, "%s", out.c_str());
//|     }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| void printMessage(
//|     FILE* ostream,
//|     tr_log_level level,
//|     std::string_view name,
//|     std::string_view message,
//|     std::string_view filename,
//|     long line)
//| {
fn printMessage__2(ostream: *mut libc::FILE, level: tr_log_level, name: &[u8], message: &[u8], filename: &[u8], line: i64) {
//|     printMessage(ostream, std::chrono::system_clock::now(), level, name, message, filename, line);
    printMessage(ostream, system_clock::now(), level, name, message, filename, line);
//| }
}
//|
//| void pumpLogMessages(FILE* log_stream)
//| {
fn pumpLogMessages(log_stream: *mut libc::FILE) {
//|     tr_log_message* list = tr_logGetQueue();
    let list: *mut tr_log_message = tr_logGetQueue();
//|
//|     for (tr_log_message const* l = list; l != nullptr; l = l->next)
//|     {
    let mut l: *const tr_log_message = list;
    while !l.is_null() {
//|         printMessage(log_stream, l->when, l->level, l->name, l->message, l->file, l->line);
    // SAFETY: l is a live node of the queue returned by tr_logGetQueue; the queue is freed only after this loop.
    let lr = unsafe { &*l };
    printMessage(log_stream, lr.when, lr.level, &lr.name, &lr.message, lr.file, lr.line);
//|     }
    // SAFETY: l is a non-null node of the live tr_log_message list returned by tr_logGetQueue above.
    l = unsafe { (*l).next as *const tr_log_message };
    }
//|
//|     // two reasons to not flush stderr:
//|     // 1. it's usually redundant, since stderr flushes itself
//|     // 2. when running as a systemd unit, it's redirected to a socket
//|     if (log_stream != stderr)
//|     {
    // [deviation: daemon.251] stderr is the extern static declared at the top of this file.
    // SAFETY: stderr is the C runtime stream, valid for the whole process.
    if log_stream != unsafe { stderr } {
//|         fflush(log_stream);
        // SAFETY: log_stream is the live FILE* given by the caller.
        unsafe { libc::fflush(log_stream); }
//|     }
    }
//|
//|     tr_logFreeQueue(list);
    tr_logFreeQueue(list);
//| }
}
//|
//| void periodic_update(evutil_socket_t /*fd*/, short /*what*/, void* arg)
//| {
// SAFETY: libevent calls this with the arg registered in start(), a live tr_daemon.
unsafe extern "C" fn periodic_update(_fd: shim::sys::evutil_socket_t, _what: c_short, arg: *mut c_void) {
//|     static_cast<tr_daemon*>(arg)->periodic_update();
    // SAFETY: arg is the live tr_daemon given to event_new(); it outlives the event, and periodic_update takes the raw receiver so no reference into the struct is live across the call.
    unsafe { tr_daemon::periodic_update(arg as *mut tr_daemon); }
//| }
}
//|
//| tr_rpc_callback_status on_rpc_callback(tr_session* /*session*/, tr_rpc_callback_type type, tr_torrent* /*tor*/, void* arg)
//| {
fn on_rpc_callback(_session: *mut tr_session, r#type: tr_rpc_callback_type, _tor: *mut tr_torrent, arg: *mut c_void) -> tr_rpc_callback_status {
//|     if (type == TR_RPC_SESSION_CLOSE)
//|     {
    if r#type == TR_RPC_SESSION_CLOSE {
//|         static_cast<tr_daemon*>(arg)->stop();
        // SAFETY: arg is the live tr_daemon given as RPC user data; the callback re-enters the daemon from inside the event loop that start() runs, so stop takes the raw receiver and no reference into the struct is live across the call (D-070..D-072, D-081).
        unsafe { tr_daemon::stop(arg as *mut tr_daemon); }
//|     }
    }
//|     return TR_RPC_OK;
    return TR_RPC_OK;
//| }
}
//|
//| tr_variant load_settings(char const* config_dir)
//| {
fn load_settings(config_dir: &[u8]) -> tr_variant {
//|     auto app_defaults_map = tr_variant::Map{ 6U };
    let mut app_defaults_map = tr_variant__Map::new__2(6);
//|     app_defaults_map.try_emplace(TR_KEY_watch_dir, tr_variant::unmanaged_string(""sv));
    app_defaults_map.try_emplace(TR_KEY_watch_dir, tr_variant::unmanaged_string(sv!("")));
//|     app_defaults_map.try_emplace(TR_KEY_watch_dir_enabled, false);
    app_defaults_map.try_emplace(TR_KEY_watch_dir_enabled, false);
//|     app_defaults_map.try_emplace(TR_KEY_watch_dir_force_generic, false);
    app_defaults_map.try_emplace(TR_KEY_watch_dir_force_generic, false);
//|     app_defaults_map.try_emplace(TR_KEY_rpc_enabled, true);
    app_defaults_map.try_emplace(TR_KEY_rpc_enabled, true);
//|     app_defaults_map.try_emplace(TR_KEY_start_paused, false);
    app_defaults_map.try_emplace(TR_KEY_start_paused, false);
//|     app_defaults_map.try_emplace(TR_KEY_pidfile, tr_variant::unmanaged_string(""sv));
    app_defaults_map.try_emplace(TR_KEY_pidfile, tr_variant::unmanaged_string(sv!("")));
//|     auto const app_defaults = tr_variant{ std::move(app_defaults_map) };
    let app_defaults = tr_variant::new__2(app_defaults_map);
//|     return tr_sessionLoadSettings(config_dir, &app_defaults);
    return tr_sessionLoadSettings(config_dir, Some(&app_defaults));
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| bool tr_daemon::reopen_log_file(char const* filename)
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); reopen_log_file is reached from parse_args and reconfigure, so no reference into the struct is held by this function across any call.
    unsafe fn reopen_log_file(this: *mut tr_daemon, filename: *const c_char) -> bool {
//|     auto* const old_stream = log_stream_;
    // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
    let old_stream: *mut libc::FILE = unsafe { (*this).log_stream_ };
//|
//|     auto* new_stream = std::fopen(filename, "a");
    // SAFETY: filename is the NUL-terminated path the caller passed, valid for this call; "a" is a literal.
    let new_stream: *mut libc::FILE = unsafe { libc::fopen(filename, c"a".as_ptr()) };
//|     if (new_stream == nullptr)
//|     {
    if new_stream.is_null() {
//|         auto const err = errno;
        let err = shim::errno();
//|         auto const errmsg = fmt::format(
//|             "Couldn't open '{path}': {error} ({error_code})",
//|             fmt::arg("path", filename),
//|             fmt::arg("error", tr_strerror(err)),
//|             fmt::arg("error_code", err));
        // [deviation: daemon.150] fmt::format with named arguments becomes shim::fmt_runtime with the same named fields (libraries.md §5.1); message bytes identical.
        // SAFETY: filename is a NUL-terminated path valid for this call.
        let path_sv = unsafe { shim::cstr_to_sv(filename) };
        // SAFETY: tr_strerror returns a NUL-terminated message that stays valid for this call.
        let error_sv = unsafe { shim::cstr_to_sv(tr_strerror(err)) };
        let errmsg = shim::fmt_runtime(__!(b"Couldn't open '{path}': {error} ({error_code})"), &[("path", &shim::B(path_sv) as &dyn std::fmt::Display), ("error", &shim::B(error_sv) as &dyn std::fmt::Display), ("error_code", &err as &dyn std::fmt::Display)]);
//|         fmt::print(stderr, "{:s}\n", errmsg);
        // [deviation: daemon.150] fmt::print(stderr) becomes beprint! (libraries.md §5.1).
        beprint!("{}\n", shim::B(&errmsg));
//|         return false;
        return false;
//|     }
    }
//|
//|     log_stream_ = new_stream;
    // SAFETY: this is the live tr_daemon the caller passed; the write is a short place expression.
    unsafe { (*this).log_stream_ = new_stream; }
//|
//|     if (old_stream != nullptr && old_stream != stderr)
//|     {
    // [deviation: daemon.251] stderr is the extern static declared at the top of this file.
    // SAFETY: stderr is the C stdio global; reading its pointer value is always valid.
    if !old_stream.is_null() && old_stream != unsafe { stderr } {
//|         fclose(old_stream);
        // SAFETY: old_stream was opened by an earlier reopen_log_file call and is not used after this close.
        unsafe { libc::fclose(old_stream) };
//|     }
    }
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| void tr_daemon::report_status()
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); reached from the periodic timer callback.
    unsafe fn report_status(this: *mut tr_daemon) {
//|     double const up = tr_sessionGetRawSpeed_KBps(my_session_, TR_UP);
    // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
    let up: f64 = tr_sessionGetRawSpeed_KBps(unsafe { (*this).my_session_ }, TR_UP);
//|     double const dn = tr_sessionGetRawSpeed_KBps(my_session_, TR_DOWN);
    // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
    let dn: f64 = tr_sessionGetRawSpeed_KBps(unsafe { (*this).my_session_ }, TR_DOWN);
//|
//|     if (up > 0 || dn > 0)
//|     {
    if up > 0.0 || dn > 0.0 {
//|         sd_notifyf(0, "STATUS=Uploading %.2f KBps, Downloading %.2f KBps.\n", up, dn);
// [no-equivalent: sd_notifyf expands to nothing without WITH_SYSTEMD (daemon.cc:64)]
//|     }
//|     else
//|     {
    } else {
//|         sd_notify(0, "STATUS=Idle.\n");
// [no-equivalent: sd_notify expands to nothing without WITH_SYSTEMD (daemon.cc:63)]
//|     }
    }
//| }
    }
}
//|
//| void tr_daemon::periodic_update()
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); called from the libevent timer callback inside start()'s event loop.
    pub unsafe fn periodic_update(this: *mut tr_daemon) {
//|     pumpLogMessages(log_stream_);
    // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
    pumpLogMessages(unsafe { (*this).log_stream_ });
//|     report_status();
    // SAFETY: this is the live tr_daemon the caller passed and no reference into it is held here.
    unsafe { tr_daemon::report_status(this); }
//| }
    }
}
//|
//| namespace
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| void set_preferred_transports(tr_variant::Map& settings, std::string_view comma_delimited_protocols)
//| {
fn set_preferred_transports(settings: &mut tr_variant__Map, mut comma_delimited_protocols: &[u8]) {
//|     auto preferred_protocols = tr_variant::Vector{};
    let mut preferred_protocols = tr_variant__Vector::new();
//|     preferred_protocols.reserve(2U);
    preferred_protocols.reserve(2);
//|
//|     auto protocol = std::string_view{};
    let mut protocol: &[u8] = b"";
//|     while (tr_strv_sep(&comma_delimited_protocols, &protocol, ','))
//|     {
    while tr_strv_sep__4(&mut comma_delimited_protocols, &mut protocol, b',') {
//|         preferred_protocols.emplace_back(protocol);
        preferred_protocols.push(tr_variant::new__2(protocol));
//|     }
    }
//|
//|     settings.insert_or_assign(TR_KEY_preferred_transports, std::move(preferred_protocols));
    settings.insert_or_assign(TR_KEY_preferred_transports, preferred_protocols);
//| }
}
//|
//| // TODO(tearfur): remove everything in this helper namespace and the corresponding args in 5.0.0
//| namespace utp_arg_helpers
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| auto constexpr UtpVal = "utp"sv;
const UtpVal: &[u8] = b"utp";
//|
//| void utp(tr_variant::Map& settings)
//| {
fn utp(settings: &mut tr_variant__Map) {
//|     if (auto const pt = settings.value_if<std::string_view>(TR_KEY_preferred_transports); pt && pt != UtpVal)
//|     {
    let pt = settings.value_if::<&[u8]>(TR_KEY_preferred_transports);
    if pt.is_some() && pt != Some(UtpVal) {
//|         settings.erase(TR_KEY_preferred_transports);
        settings.erase(TR_KEY_preferred_transports);
//|     }
    }
//|
//|     if (auto* const pt = settings.find_if<tr_variant::Vector>(TR_KEY_preferred_transports))
//|     {
    if let Some(pt) = settings.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports) {
//|         if (std::none_of(
//|                 std::begin(*pt),
//|                 std::end(*pt),
//|                 [](tr_variant const& e) { return e.value_if<std::string_view>() == UtpVal; }))
//|         {
        // [deviation: daemon.152] std::none_of becomes !iter().any(...) with the same predicate.
        if !pt.iter().any(|e| e.value_if__2::<&[u8]>() == Some(UtpVal)) {
//|             pt->emplace(std::begin(*pt), tr_variant::unmanaged_string(UtpVal));
            // [deviation: daemon.154] emplace at begin becomes insert(0, ...).
            pt.insert(0, tr_variant::unmanaged_string(UtpVal));
//|         }
        }
//|     }
//|     else
//|     {
    } else {
//|         settings.insert_or_assign(TR_KEY_utp_enabled, true);
        settings.insert_or_assign(TR_KEY_utp_enabled, true);
//|     }
    }
//| }
}
//|
//| void no_utp(tr_variant::Map& settings)
//| {
fn no_utp(settings: &mut tr_variant__Map) {
//|     if (auto const pt = settings.value_if<std::string_view>(TR_KEY_preferred_transports); pt == UtpVal)
//|     {
    let pt = settings.value_if::<&[u8]>(TR_KEY_preferred_transports);
    if pt == Some(UtpVal) {
//|         settings.erase(TR_KEY_preferred_transports);
        settings.erase(TR_KEY_preferred_transports);
//|     }
    }
//|
//|     if (auto* const pt = settings.find_if<tr_variant::Vector>(TR_KEY_preferred_transports))
//|     {
    if let Some(pt) = settings.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports) {
//|         auto const remove_it = std::remove_if(
//|             std::begin(*pt),
//|             std::end(*pt),
//|             [](tr_variant const& e) { return e.value_if<std::string_view>() == UtpVal; });
//|         pt->erase(remove_it, std::end(*pt));
        // [deviation: daemon.153] std::remove_if followed by erase(remove_it, end) becomes Vec::retain with the same predicate.
        pt.retain(|e| e.value_if__2::<&[u8]>() != Some(UtpVal));
//|     }
//|     else
//|     {
    } else {
//|         settings.insert_or_assign(TR_KEY_utp_enabled, false);
        settings.insert_or_assign(TR_KEY_utp_enabled, false);
//|     }
    }
//| }
}
//| } // namespace utp_arg_helpers
// [no-equivalent: namespace flattened]
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| bool tr_daemon::parse_args(int argc, char const* const* argv, bool* dump_settings, bool* foreground, int* exit_code)
//| {
impl tr_daemon {
    fn parse_args(&mut self, argc: i32, argv: *const *const c_char, dump_settings: &mut bool, foreground: &mut bool, exit_code: &mut i32) -> bool {
//|     int c;
    let mut c: i32;
//|     char const* optstr;
    let mut optstr: *const c_char = std::ptr::null();
//|
//|     *dump_settings = false;
    *dump_settings = false;
//|     *foreground = false;
    *foreground = false;
//|
//|     auto* const map = settings_.get_if<tr_variant::Map>();
    if self.settings_.get_if::<tr_variant__Map>().is_none() {
        return false;
    }
//|     if (map == nullptr)
//|     {
// [no-equivalent: null check folded into the match on the previous line]
//|         return false;
// [no-equivalent: null check folded into the match on the previous line]
//|     }
// [no-equivalent: null check folded into the match on the previous line]
//|
//|     tr_optind = 1;
    // SAFETY: option parsing runs on this thread only and holds no other reference to tr_optind.
    unsafe { *tr_optind.get() = 1; }
//|
//|     while ((c = tr_getopt(Usage, argc, argv, std::data(Options), &optstr)) != TR_OPT_DONE)
//|     {
    loop {
        c = tr_getopt(Usage.as_ptr(), argc, argv, Options.as_ptr(), &mut optstr);
        if c == TR_OPT_DONE as i32 {
            break;
        }
        // [deviation: daemon.156] the while condition that assigns c becomes loop with an explicit break.
        // The map is re-derived from self.settings_ on every iteration: case 'e' calls reopen_log_file, which takes the raw receiver, so no reference into the struct is kept across it.
        let map = match self.settings_.get_if::<tr_variant__Map>() { Some(m) => m, None => return false };
//|         switch (c)
//|         {
        // [deviation: daemon.155] char case labels become their integer code points (i32 match); TR_OPT_UNK is a guard arm since it is an i8 constant.
        match c {
//|         case 'a':
            97 /* 'a' */ => {
//|             map->insert_or_assign(TR_KEY_rpc_whitelist, optstr);
                map.insert_or_assign(TR_KEY_rpc_whitelist, optstr);
//|             map->insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
                map.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'b':
            98 /* 'b' */ => {
//|             map->insert_or_assign(TR_KEY_blocklist_enabled, true);
                map.insert_or_assign(TR_KEY_blocklist_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'B':
            66 /* 'B' */ => {
//|             map->insert_or_assign(TR_KEY_blocklist_enabled, false);
                map.insert_or_assign(TR_KEY_blocklist_enabled, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'c':
            99 /* 'c' */ => {
//|             map->insert_or_assign(TR_KEY_watch_dir, optstr);
                map.insert_or_assign(TR_KEY_watch_dir, optstr);
//|             map->insert_or_assign(TR_KEY_watch_dir_enabled, true);
                map.insert_or_assign(TR_KEY_watch_dir_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'C':
            67 /* 'C' */ => {
//|             map->insert_or_assign(TR_KEY_watch_dir_enabled, false);
                map.insert_or_assign(TR_KEY_watch_dir_enabled, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 941:
            941 => {
//|             map->insert_or_assign(TR_KEY_incomplete_dir, optstr);
                map.insert_or_assign(TR_KEY_incomplete_dir, optstr);
//|             map->insert_or_assign(TR_KEY_incomplete_dir_enabled, true);
                map.insert_or_assign(TR_KEY_incomplete_dir_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 942:
            942 => {
//|             map->insert_or_assign(TR_KEY_incomplete_dir_enabled, false);
                map.insert_or_assign(TR_KEY_incomplete_dir_enabled, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 943:
            943 => {
//|             map->insert_or_assign(TR_KEY_default_trackers, optstr);
                map.insert_or_assign(TR_KEY_default_trackers, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 994:
            994 => {
//|             map->insert_or_assign(TR_KEY_sequential_download, true);
                map.insert_or_assign(TR_KEY_sequential_download, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 995:
            995 => {
//|             map->insert_or_assign(TR_KEY_sequential_download, false);
                map.insert_or_assign(TR_KEY_sequential_download, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'd':
            100 /* 'd' */ => {
//|             *dump_settings = true;
                *dump_settings = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'e':
            101 /* 'e' */ => {
//|             if (reopen_log_file(optstr))
//|             {
                // SAFETY: self is the live tr_daemon (the unique borrow is reborrowed as the raw receiver); map is not used after this call in this arm and is re-derived at the top of the next iteration.
                if unsafe { tr_daemon::reopen_log_file(self, optstr) } {
//|                 log_file_name_ = optstr;
                    self.log_file_name_ = optstr;
//|             }
                }
//|
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'f':
            102 /* 'f' */ => {
//|             *foreground = true;
                *foreground = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'g': /* handled above */
            103 /* 'g' */ => {
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'V': /* version */
            86 /* 'V' */ => {
//|             fprintf(stderr, "%s %s\n", MyName, LONG_VERSION_STRING);
                // [deviation: daemon.159] fprintf(stderr) becomes beprint! (libraries.md §5.1).
                beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
//|             *exit_code = 0;
                *exit_code = 0;
//|             return false;
                return false;
            }
//|
//|         case 'o':
            111 /* 'o' */ => {
//|             map->insert_or_assign(TR_KEY_dht_enabled, true);
                map.insert_or_assign(TR_KEY_dht_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'O':
            79 /* 'O' */ => {
//|             map->insert_or_assign(TR_KEY_dht_enabled, false);
                map.insert_or_assign(TR_KEY_dht_enabled, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'p':
            112 /* 'p' */ => {
//|             if (auto const rpc_port = tr_num_parse<uint16_t>(optstr); rpc_port)
//|             {
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                if let Some(rpc_port) = tr_num_parse::<u16>(unsafe { shim::cstr_to_sv(optstr) }, None, 10) {
//|                 map->insert_or_assign(TR_KEY_rpc_port, *rpc_port);
                    map.insert_or_assign(TR_KEY_rpc_port, rpc_port);
//|             }
                }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 't':
            116 /* 't' */ => {
//|             map->insert_or_assign(TR_KEY_rpc_authentication_required, true);
                map.insert_or_assign(TR_KEY_rpc_authentication_required, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'T':
            84 /* 'T' */ => {
//|             map->insert_or_assign(TR_KEY_rpc_authentication_required, false);
                map.insert_or_assign(TR_KEY_rpc_authentication_required, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'u':
            117 /* 'u' */ => {
//|             map->insert_or_assign(TR_KEY_rpc_username, optstr);
                map.insert_or_assign(TR_KEY_rpc_username, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'v':
            118 /* 'v' */ => {
//|             map->insert_or_assign(TR_KEY_rpc_password, optstr);
                map.insert_or_assign(TR_KEY_rpc_password, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'w':
            119 /* 'w' */ => {
//|             map->insert_or_assign(TR_KEY_download_dir, optstr);
                map.insert_or_assign(TR_KEY_download_dir, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'P':
            80 /* 'P' */ => {
//|             if (auto const peer_port = tr_num_parse<uint16_t>(optstr); peer_port)
//|             {
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                if let Some(peer_port) = tr_num_parse::<u16>(unsafe { shim::cstr_to_sv(optstr) }, None, 10) {
//|                 map->insert_or_assign(TR_KEY_peer_port, *peer_port);
                    map.insert_or_assign(TR_KEY_peer_port, peer_port);
//|             }
                }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'm':
            109 /* 'm' */ => {
//|             map->insert_or_assign(TR_KEY_port_forwarding_enabled, true);
                map.insert_or_assign(TR_KEY_port_forwarding_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'M':
            77 /* 'M' */ => {
//|             map->insert_or_assign(TR_KEY_port_forwarding_enabled, false);
                map.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'L':
            76 /* 'L' */ => {
//|             if (auto const peer_limit_global = tr_num_parse<int64_t>(optstr); peer_limit_global && *peer_limit_global >= 0)
//|             {
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                if let Some(peer_limit_global) = tr_num_parse::<i64>(unsafe { shim::cstr_to_sv(optstr) }, None, 10).filter(|v| *v >= 0) {
//|                 map->insert_or_assign(TR_KEY_peer_limit_global, *peer_limit_global);
                    map.insert_or_assign(TR_KEY_peer_limit_global, peer_limit_global);
//|             }
                }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'l':
            108 /* 'l' */ => {
//|             if (auto const peer_limit_tor = tr_num_parse<int64_t>(optstr); peer_limit_tor && *peer_limit_tor >= 0)
//|             {
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                if let Some(peer_limit_tor) = tr_num_parse::<i64>(unsafe { shim::cstr_to_sv(optstr) }, None, 10).filter(|v| *v >= 0) {
//|                 map->insert_or_assign(TR_KEY_peer_limit_per_torrent, *peer_limit_tor);
                    map.insert_or_assign(TR_KEY_peer_limit_per_torrent, peer_limit_tor);
//|             }
                }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 800:
            800 => {
//|             map->insert_or_assign(TR_KEY_start_paused, true);
                map.insert_or_assign(TR_KEY_start_paused, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 910:
            910 => {
//|             map->insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_REQUIRED);
                map.insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_REQUIRED);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 911:
            911 => {
//|             map->insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_PREFERRED);
                map.insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_PREFERRED);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 912:
            912 => {
//|             map->insert_or_assign(TR_KEY_encryption, TR_CLEAR_PREFERRED);
                map.insert_or_assign(TR_KEY_encryption, TR_CLEAR_PREFERRED);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'i':
            105 /* 'i' */ => {
//|             map->insert_or_assign(TR_KEY_bind_address_ipv4, optstr);
                map.insert_or_assign(TR_KEY_bind_address_ipv4, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'I':
            73 /* 'I' */ => {
//|             map->insert_or_assign(TR_KEY_bind_address_ipv6, optstr);
                map.insert_or_assign(TR_KEY_bind_address_ipv6, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'r':
            114 /* 'r' */ => {
//|             map->insert_or_assign(TR_KEY_rpc_bind_address, optstr);
                map.insert_or_assign(TR_KEY_rpc_bind_address, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 953:
            953 => {
//|             if (auto const ratio_limit = tr_num_parse<double>(optstr); ratio_limit)
//|             {
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                if let Some(ratio_limit) = tr_num_parse__2::<f64>(unsafe { shim::cstr_to_sv(optstr) }, None) {
//|                 map->insert_or_assign(TR_KEY_ratio_limit, *ratio_limit);
                    map.insert_or_assign(TR_KEY_ratio_limit, ratio_limit);
//|             }
                }
//|             map->insert_or_assign(TR_KEY_ratio_limit_enabled, true);
                map.insert_or_assign(TR_KEY_ratio_limit_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 954:
            954 => {
//|             map->insert_or_assign(TR_KEY_ratio_limit_enabled, false);
                map.insert_or_assign(TR_KEY_ratio_limit_enabled, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'x':
            120 /* 'x' */ => {
//|             map->insert_or_assign(TR_KEY_pidfile, optstr);
                map.insert_or_assign(TR_KEY_pidfile, optstr);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'y':
            121 /* 'y' */ => {
//|             map->insert_or_assign(TR_KEY_lpd_enabled, true);
                map.insert_or_assign(TR_KEY_lpd_enabled, true);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'Y':
            89 /* 'Y' */ => {
//|             map->insert_or_assign(TR_KEY_lpd_enabled, false);
                map.insert_or_assign(TR_KEY_lpd_enabled, false);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 810:
            810 => {
//|             if (auto const level = tr_logGetLevelFromKey(optstr); level)
//|             {
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                if let Some(level) = tr_logGetLevelFromKey(unsafe { shim::cstr_to_sv(optstr) }) {
//|                 map->insert_or_assign(TR_KEY_message_level, *level);
                    // [deviation: daemon.158] tr_log_level has no tr_variant__Val impl; its integer value is stored as i64.
                    map.insert_or_assign(TR_KEY_message_level, level.0 as i64);
//|             }
                }
//|             else
//|             {
                else {
//|                 std::cerr << fmt::format(fmt::runtime(_("Couldn't parse log level '{level}'")), fmt::arg("level", optstr))
//|                           << std::endl;
                    // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                    let level_sv = unsafe { shim::cstr_to_sv(optstr) };
                    // [deviation: daemon.157] std::cerr output with fmt::runtime becomes beprint! over shim::fmt_runtime (libraries.md §5.1).
                    beprint!("{}\n", shim::B(&shim::fmt_runtime(__!(b"Couldn't parse log level '{level}'"), &[("level", &shim::B(level_sv) as &dyn std::fmt::Display)])));
//|             }
                }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 811:
            811 => {
//|             std::cerr << "WARN: --log-error is deprecated. Use --log-level=error" << std::endl;
                // [deviation: daemon.159] std::cerr output becomes beprint! (libraries.md §5.1).
                beprint!("WARN: --log-error is deprecated. Use --log-level=error\n");
//|             map->insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR);
                map.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 812:
            812 => {
//|             std::cerr << "WARN: --log-info is deprecated. Use --log-level=info" << std::endl;
                // [deviation: daemon.159] std::cerr output becomes beprint! (libraries.md §5.1).
                beprint!("WARN: --log-info is deprecated. Use --log-level=info\n");
//|             map->insert_or_assign(TR_KEY_message_level, TR_LOG_INFO);
                map.insert_or_assign(TR_KEY_message_level, TR_LOG_INFO.0 as i64);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 813:
            813 => {
//|             std::cerr << "WARN: --log-debug is deprecated. Use --log-level=debug" << std::endl;
                // [deviation: daemon.159] std::cerr output becomes beprint! (libraries.md §5.1).
                beprint!("WARN: --log-debug is deprecated. Use --log-level=debug\n");
//|             map->insert_or_assign(TR_KEY_message_level, TR_LOG_DEBUG);
                map.insert_or_assign(TR_KEY_message_level, TR_LOG_DEBUG.0 as i64);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 830:
            830 => {
//|             set_preferred_transports(*map, optstr);
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                let protocols_sv = unsafe { shim::cstr_to_sv(optstr) };
                set_preferred_transports(map, protocols_sv);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 831:
            831 => {
//|             utp_arg_helpers::utp(*map);
                utp(map);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 832:
            832 => {
//|             utp_arg_helpers::no_utp(*map);
                no_utp(map);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_OPT_UNK:
            c if c == TR_OPT_UNK as i32 => {
//|             fprintf(stderr, "Unexpected argument: %s \n", optstr);
                // SAFETY: optstr is the NUL-terminated argument tr_getopt returned, valid for this call.
                let unexpected_sv = unsafe { shim::cstr_to_sv(optstr) };
                // [deviation: daemon.159] fprintf(stderr) becomes beprint! (libraries.md §5.1).
                beprint!("Unexpected argument: {} \n", shim::B(unexpected_sv));
//|             tr_getopt_usage(MyName, Usage, std::data(Options));
                tr_getopt_usage(shim::strings::c_str(MyName).as_ptr(), Usage.as_ptr(), Options.as_ptr());
//|             *exit_code = 1;
                *exit_code = 1;
//|             return false;
                return false;
//|
//|         default:
            }
            _ => {
//|             tr_getopt_usage(MyName, Usage, std::data(Options));
                tr_getopt_usage(shim::strings::c_str(MyName).as_ptr(), Usage.as_ptr(), Options.as_ptr());
//|             *exit_code = 0;
                *exit_code = 0;
//|             return false;
                return false;
//|         }
            }
        }
//|     }
    }
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| void tr_daemon::reconfigure()
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); reconfigure is entered from the signal handler and from start() while the event loop runs.
    pub unsafe fn reconfigure(this: *mut tr_daemon) {
//|     if (my_session_ == nullptr)
//|     {
    // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
    if unsafe { (*this).my_session_.is_null() } {
//|         tr_logAddInfo(_("Deferring reload until session is fully started."));
        tr_logAddInfo!(__!(b"Deferring reload until session is fully started.").to_vec());
//|         seen_hup_ = true;
        // SAFETY: this is the live tr_daemon the caller passed; the write is a short place expression.
        unsafe { (*this).seen_hup_ = true; }
//|     }
//|     else
//|     {
    } else {
//| #ifdef WITH_SYSTEMD
// [no-equivalent-block: inactive configuration (WITH_SYSTEMD)]
//|         auto ts = timespec{};
//|         if (clock_gettime(CLOCK_MONOTONIC, &ts) < 0)
//|         {
//|             auto error = tr_error{};
//|             error.set_from_errno(errno);
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Failed to reload: Failed to get current monotonic time: {errmsg} ({errno})")),
//|                     fmt::arg("errmsg", error.message()),
//|                     fmt::arg("errno", error.code())));
//|             return;
//|         }
//|
//|         sd_notifyf(
//|             0,
//|             "STATUS=Reloading...\nRELOADING=1\nMONOTONIC_USEC=%" PRIu64 "\n",
//|             static_cast<uint64_t>(ts.tv_sec) * 1000000U + static_cast<uint64_t>(ts.tv_nsec) / 1000U);
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|         char const* configDir;
        let configDir: *const c_char;
//|
//|         /* reopen the logfile to allow for log rotation */
//|         if (log_file_name_ != nullptr)
//|         {
        // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
        if unsafe { !(*this).log_file_name_.is_null() } {
//|             reopen_log_file(log_file_name_);
            // SAFETY: this is the live tr_daemon the caller passed; the raw receiver is passed on and no reference into the struct is held.
            unsafe { tr_daemon::reopen_log_file(this, (*this).log_file_name_); }
//|         }
        }
//|
//|         configDir = tr_sessionGetConfigDir(my_session_);
        // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
        configDir = tr_sessionGetConfigDir(unsafe { (*this).my_session_ });
//|         tr_logAddInfo(fmt::format(fmt::runtime(_("Reloading settings from '{path}'")), fmt::arg("path", configDir)));
        // SAFETY: configDir is the NUL-terminated config directory owned by the session, valid for this call.
        let config_dir_sv = unsafe { shim::cstr_to_sv(configDir) };
        // [deviation: daemon.160] fmt::format(fmt::runtime(...)) with a named argument becomes shim::fmt_runtime (libraries.md §5.1).
        tr_logAddInfo!(shim::fmt_runtime(__!(b"Reloading settings from '{path}'"), &[("path", &shim::B(config_dir_sv) as &dyn std::fmt::Display)]));
//|
//|         tr_sessionSet(my_session_, load_settings(configDir));
        // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
        tr_sessionSet(unsafe { (*this).my_session_ }, &load_settings(config_dir_sv));
//|         tr_sessionReloadBlocklists(my_session_);
        // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
        tr_sessionReloadBlocklists(unsafe { (*this).my_session_ });
//|
//|         sd_notify(0, "STATUS=Reload complete.\nREADY=1\n");
// [no-equivalent: sd_notify expands to nothing without WITH_SYSTEMD (daemon.cc:63)]
//|     }
    }
//| }
    }
}
//|
//| void tr_daemon::stop()
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); stop is entered from the RPC callback and the signal handler inside start()'s event loop.
    pub unsafe fn stop(this: *mut tr_daemon) {
//|     event_base_loopexit(ev_base_, nullptr);
        // SAFETY: this is the live tr_daemon the caller passed, ev_base_ is the live event base the daemon created in start(), and a null timeout is allowed.
        unsafe { event_base_loopexit((*this).ev_base_, std::ptr::null()); }
//| }
    }
}
//|
//| int tr_daemon::start([[maybe_unused]] bool foreground)
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); it outlives start(), which runs the event loop that re-enters it through the timer, RPC and signal callbacks.
    pub unsafe fn start(this: *mut tr_daemon, foreground: bool) -> i32 {
        // D-070..D-072 raw form: the libevent loop, the RPC callback and the signal handlers re-enter this object through raw pointers, so no reference into the struct is held across a call that takes the receiver; every field access below is a short place expression through `this`, and config_dir_ and settings_ are re-derived at each use.
        // [deviation: daemon.200] declarations hoisted above the labelled block for goto CLEANUP
        let mut sig_ev: *mut event;
        let mut pidfile_created: bool;
        let mut sz_pid_filename: Vec<u8>;
        let mut watchdir: Option<Box<dyn libtransmission::watchdir::Watchdir>>;
        let mut status_ev: *mut event;
        'CLEANUP: {
//|     sd_notifyf(0, "MAINPID=%d\n", (int)getpid());
// [no-equivalent: macro expands to nothing; WITH_SYSTEMD=OFF stub]
//|
//|     /* setup event state */
//|     ev_base_ = event_base_new();
        // SAFETY: this is the live tr_daemon that start() was called on, and ev_base_ is the event base created in start().
        unsafe { (*this).ev_base_ = event_base_new(); }
//|
//|     event* sig_ev = nullptr;
        sig_ev = std::ptr::null_mut();
//|     if (ev_base_ == nullptr || !setup_signals(sig_ev))
        // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
        if unsafe { (*this).ev_base_.is_null() || !tr_daemon::setup_signals(this, &mut sig_ev) } {
//|     {
//|         auto const error_code = errno;
            let error_code = libtransmission::shim::errno();
//|         auto const errmsg = fmt::format(
//|             fmt::runtime(_("Couldn't initialize daemon: {error} ({error_code})")),
//|             fmt::arg("error", tr_strerror(error_code)),
//|             fmt::arg("error_code", error_code));
// [deviation: daemon.201]
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            let errmsg = libtransmission::shim::fmt_runtime(__!(b"Couldn't initialize daemon: {error} ({error_code})"), &[("error", &libtransmission::shim::B(unsafe { libtransmission::shim::cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]);
//|         printMessage(log_stream_, TR_LOG_ERROR, MyName, errmsg, __FILE__, __LINE__);
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            printMessage__2(unsafe { (*this).log_stream_ }, TR_LOG_ERROR, MyName, &errmsg, file!().as_bytes(), line!() as i64);
//|         cleanup_signals(sig_ev);
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            unsafe { tr_daemon::cleanup_signals(this, sig_ev) };
//|         return 1;
            return 1;
//|     }
        }
//|
//|     /* start the session */
//|
//|     // If the lock is held by another instance, we should wait for it.
//|     // The kernel drops the lock unconditionally when the other instance exits,
//|     // so never get stuck waiting on a dead process' lock.
//|     static auto constexpr LockPatience = std::chrono::seconds{ 15 };
        const LockPatience: libtransmission::shim::seconds = libtransmission::shim::seconds(15);
//|     static auto constexpr LockRetryInterval = std::chrono::seconds{ 1 };
        const LockRetryInterval: libtransmission::shim::seconds = libtransmission::shim::seconds(1);
//|
//|     if (auto const deadline = std::chrono::steady_clock::now() + LockPatience; tr_configDirIsContended(config_dir_))
//|     {
        {
        let deadline = libtransmission::shim::steady_clock::now() + LockPatience;
        // SAFETY: this is the live tr_daemon the caller passed; config_dir_ is borrowed only for this call.
        if libtransmission::config_dir_lock::tr_configDirIsContended(unsafe { &(*this).config_dir_ }) {
//|         // printMessage rather than the log, which is not routed anywhere this early.
//|         // A start that pauses for fifteen seconds has to say why while it happens.
//|         printMessage(
//|             log_stream_,
//|             TR_LOG_INFO,
//|             MyName,
//|             fmt::format(fmt::runtime(_("Waiting for another process to release '{path}'")), fmt::arg("path", config_dir_)),
//|             __FILE__,
//|             __LINE__);
// [deviation: daemon.202]
            // SAFETY: this is the live tr_daemon the caller passed; log_stream_ and config_dir_ are read as short place expressions.
            printMessage__2(unsafe { (*this).log_stream_ }, TR_LOG_INFO, MyName, &libtransmission::shim::fmt_runtime(__!(b"Waiting for another process to release '{path}'"), &[("path", &libtransmission::shim::B(unsafe { &(*this).config_dir_ }) as &dyn std::fmt::Display)]), file!().as_bytes(), line!() as i64);
//|
//|         do
//|         {
            loop {
//|             std::this_thread::sleep_for(LockRetryInterval);
                libtransmission::shim::sleep_for(LockRetryInterval);
//|         } while (tr_configDirIsContended(config_dir_) && std::chrono::steady_clock::now() < deadline);
                // SAFETY: this is the live tr_daemon the caller passed; config_dir_ is borrowed only for this call.
                if !(libtransmission::config_dir_lock::tr_configDirIsContended(unsafe { &(*this).config_dir_ }) && libtransmission::shim::steady_clock::now() < deadline) {
                    break;
                }
            }
//|     }
        }
        }
//|
//|     auto* session = tr_sessionInit(config_dir_, true, settings_);
        // SAFETY: this is the live tr_daemon the caller passed; config_dir_ and settings_ are borrowed only for this call.
        let session = tr_sessionInit(unsafe { &(*this).config_dir_ }, true, unsafe { &(*this).settings_ });
//|     tr_logAddInfo(fmt::format(fmt::runtime(_("Loading settings from '{path}'")), fmt::arg("path", config_dir_)));
// [deviation: daemon.203]
        // SAFETY: this is the live tr_daemon the caller passed; config_dir_ is borrowed only for this call.
        tr_logAddInfo!(libtransmission::shim::fmt_runtime(__!(b"Loading settings from '{path}'"), &[("path", &libtransmission::shim::B(unsafe { &(*this).config_dir_ }) as &dyn std::fmt::Display)]));
//|
//|     // The session's own lock is the one that decides. Each probe above released the lock
//|     // it took to ask, so a free answer only ever described that moment.
//|     if (tr_sessionConfigDirIsContended(session))
//|     {
        if tr_sessionConfigDirIsContended(session) {
//|         auto const errmsg = fmt::format(
//|             fmt::runtime(_("Another process is already using '{path}'.")),
//|             fmt::arg("path", config_dir_));
// [deviation: daemon.204]
            // SAFETY: this is the live tr_daemon the caller passed; config_dir_ is borrowed only for this call.
            let errmsg = libtransmission::shim::fmt_runtime(__!(b"Another process is already using '{path}'."), &[("path", &libtransmission::shim::B(unsafe { &(*this).config_dir_ }) as &dyn std::fmt::Display)]);
//|         printMessage(log_stream_, TR_LOG_ERROR, MyName, errmsg, __FILE__, __LINE__);
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            printMessage__2(unsafe { (*this).log_stream_ }, TR_LOG_ERROR, MyName, &errmsg, file!().as_bytes(), line!() as i64);
//|         tr_sessionClose(session, 1);
            tr_sessionClose(session, 1);
//|         cleanup_signals(sig_ev);
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            unsafe { tr_daemon::cleanup_signals(this, sig_ev) };
//|         return 1;
            return 1;
//|     }
        }
//|
//|     tr_sessionSetRPCCallback(session, on_rpc_callback, this);
        tr_sessionSetRPCCallback(session, Some(on_rpc_callback), this as *mut std::ffi::c_void);
//|
//|     tr_sessionSaveSettings(session, config_dir_.c_str(), settings_);
        // SAFETY: session/my_session_ is the live tr_session created in start(), freed only by tr_sessionClose below; ctor is the live tr_ctor from tr_ctorNew.
        // SAFETY: session is the live tr_session returned by tr_sessionInit above; this is the live tr_daemon the caller passed, and config_dir_ and settings_ are borrowed only for this call.
        tr_sessionSaveSettings(unsafe { &*session }, libtransmission::shim::strings::c_str(unsafe { &(*this).config_dir_ }).as_ptr(), unsafe { &(*this).settings_ });
//|
//|     auto const* const settings_map = settings_.get_if<tr_variant::Map>();
        // SAFETY: this is the live tr_daemon the caller passed; settings_ is borrowed only for this check, and the map is re-derived at each later use.
        let settings_map = unsafe { (*this).settings_.get_if__2::<tr_variant__Map>() };
//|     if (settings_map == nullptr)
        if settings_map.is_none() {
//|     {
//|         static auto constexpr Errmsg = "Unreachable code, please file a bug report"sv;
            const Errmsg: &[u8] = b"Unreachable code, please file a bug report";
//|         printMessage(log_stream_, TR_LOG_ERROR, MyName, Errmsg, __FILE__, __LINE__);
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            printMessage__2(unsafe { (*this).log_stream_ }, TR_LOG_ERROR, MyName, Errmsg, file!().as_bytes(), line!() as i64);
//|         return 1;
            return 1;
//|     }
        }
//|
//|     auto const sz_pid_filename = std::string{ settings_map->value_if<std::string_view>(TR_KEY_pidfile).value_or(""sv) };
        // SAFETY: this is the live tr_daemon the caller passed; settings_ is borrowed only for this statement.
        sz_pid_filename = unsafe { (*this).settings_.get_if__2::<tr_variant__Map>().unwrap() }.value_if::<&[u8]>(TR_KEY_pidfile).unwrap_or(b"").to_vec();
//|     auto pidfile_created = false;
        pidfile_created = false;
//|     if (!std::empty(sz_pid_filename))
//|     {
        if !sz_pid_filename.is_empty() {
//|         auto error = tr_error{};
            let mut error = tr_error::new();
//|         tr_sys_file_t fp = tr_sys_file_open(
//|             sz_pid_filename.c_str(),
//|             TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE | TR_SYS_FILE_TRUNCATE,
//|             0666,
//|             &error);
            let fp: tr_sys_file_t = tr_sys_file_open(libtransmission::shim::strings::c_str(&sz_pid_filename).as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o666, Some(&mut error));
//|
//|         if (fp != TR_BAD_SYS_FILE)
//|         {
            if fp != TR_BAD_SYS_FILE {
//|             auto const out = std::to_string(getpid());
                // SAFETY: getpid has no preconditions.
                let out = unsafe { libc::getpid() }.to_string();
//|             tr_sys_file_write(fp, std::data(out), std::size(out), nullptr);
                tr_sys_file_write(fp, out.as_ptr() as *const std::ffi::c_void, out.len() as u64, None, None);
//|             tr_sys_file_close(fp);
                tr_sys_file_close(fp, None);
//|             tr_logAddInfo(fmt::format(fmt::runtime(_("Saved pidfile '{path}'")), fmt::arg("path", sz_pid_filename)));
// [deviation: daemon.205]
                tr_logAddInfo!(libtransmission::shim::fmt_runtime(__!(b"Saved pidfile '{path}'"), &[("path", &libtransmission::shim::B(&sz_pid_filename) as &dyn std::fmt::Display)]));
//|             pidfile_created = true;
                pidfile_created = true;
//|         }
//|         else
//|         {
            } else {
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't save '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", sz_pid_filename),
//|                     fmt::arg("error", error.message()),
//|                     fmt::arg("error_code", error.code())));
// [deviation: daemon.206]
                tr_logAddError!(libtransmission::shim::fmt_runtime(__!(b"Couldn't save '{path}': {error} ({error_code})"), &[("path", &libtransmission::shim::B(&sz_pid_filename) as &dyn std::fmt::Display), ("error", &libtransmission::shim::B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]));
//|         }
            }
//|     }
        }
//|
//|     if (settings_map->value_if<bool>(TR_KEY_rpc_authentication_required).value_or(false))
//|     {
        // SAFETY: this is the live tr_daemon the caller passed; settings_ is borrowed only for this condition.
        if unsafe { (*this).settings_.get_if__2::<tr_variant__Map>().unwrap() }.value_if::<bool>(TR_KEY_rpc_authentication_required).unwrap_or(false) {
//|         tr_logAddInfo(_("Requiring authentication"));
            tr_logAddInfo!(__!(b"Requiring authentication").to_vec());
//|     }
        }
//|
//|     my_session_ = session;
        // SAFETY: this is the live tr_daemon the caller passed; the write is a short place expression, and session is the live tr_session returned by tr_sessionInit.
        unsafe { (*this).my_session_ = session; }
//|
//|     /* If we got a SIGHUP during startup, process that now. */
//|     if (seen_hup_)
//|     {
        // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
        if unsafe { (*this).seen_hup_ } {
//|         reconfigure();
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            unsafe { tr_daemon::reconfigure(this) };
//|     }
        }
//|
//|     /* maybe add a watchdir */
//|     auto watchdir = std::unique_ptr<Watchdir>{};
        watchdir = None;
//|     if (settings_map->value_if<bool>(TR_KEY_watch_dir_enabled).value_or(false))
//|     {
        // SAFETY: this is the live tr_daemon the caller passed; settings_ is borrowed only for this condition.
        if unsafe { (*this).settings_.get_if__2::<tr_variant__Map>().unwrap() }.value_if::<bool>(TR_KEY_watch_dir_enabled).unwrap_or(false) {
//|         auto const force_generic = settings_map->value_if<bool>(TR_KEY_watch_dir_force_generic).value_or(false);
            // SAFETY: this is the live tr_daemon the caller passed; settings_ is borrowed only for this statement.
            let force_generic = unsafe { (*this).settings_.get_if__2::<tr_variant__Map>().unwrap() }.value_if::<bool>(TR_KEY_watch_dir_force_generic).unwrap_or(false);
//|
//|         if (auto dir = settings_map->value_if<std::string_view>(TR_KEY_watch_dir).value_or(""sv); !std::empty(dir))
//|         {
            {
            // SAFETY: this is the live tr_daemon the caller passed; dir borrows settings_, which no call in this block mutates.
            let dir = unsafe { (*this).settings_.get_if__2::<tr_variant__Map>().unwrap() }.value_if::<&[u8]>(TR_KEY_watch_dir).unwrap_or(b"");
            if !dir.is_empty() {
//|             tr_logAddInfo(fmt::format(fmt::runtime(_("Watching '{path}' for new torrent files")), fmt::arg("path", dir)));
// [deviation: daemon.207]
                tr_logAddInfo!(libtransmission::shim::fmt_runtime(__!(b"Watching '{path}' for new torrent files"), &[("path", &libtransmission::shim::B(dir) as &dyn std::fmt::Display)]));
//|
//|             auto handler = [session](std::string_view dirname, std::string_view basename)
//|             {
                let handler: libtransmission::watchdir::Watchdir__Callback = Box::new(move |dirname: &[u8], basename: &[u8]| {
//|                 return onFileAdded(session, dirname, basename);
                    return onFileAdded(session, dirname, basename);
//|             };
                });
//|
//|             auto timer_maker = libtransmission::EvTimerMaker{ ev_base_ };
                // SAFETY: this is the live tr_daemon that start() was called on, and ev_base_ is the event base created in start().
                let mut timer_maker = libtransmission::timer_ev::EvTimerMaker::new(unsafe { (*this).ev_base_ });
//|             watchdir = force_generic ? Watchdir::create_generic(dir, handler, timer_maker) :
//|                                        Watchdir::create(dir, handler, timer_maker, ev_base_);
                // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
                watchdir = if force_generic { <dyn libtransmission::watchdir::Watchdir>::create_generic(dir, handler, &mut timer_maker, <dyn libtransmission::watchdir::Watchdir>::generic_rescan_interval() /* default argument of Watchdir::create_generic (watchdir.h:60) */) } else { <dyn libtransmission::watchdir::Watchdir>::create(dir, handler, &mut timer_maker, unsafe { (*this).ev_base_ }) };
//|         }
            }
            }
//|     }
        }
//|
//|     /* load the torrents */
//|     {
        {
//|         tr_ctor* ctor = tr_ctorNew(my_session_);
            // SAFETY: session/my_session_ is the live tr_session created in start(), freed only by tr_sessionClose below; ctor is the live tr_ctor from tr_ctorNew.
            let ctor = libtransmission::torrent_ctor::tr_ctorNew(unsafe { (*this).my_session_ });
//|
//|         if (settings_map->value_if<bool>(TR_KEY_start_paused).value_or(false))
//|         {
            // SAFETY: this is the live tr_daemon the caller passed; settings_ is borrowed only for this condition.
            if unsafe { (*this).settings_.get_if__2::<tr_variant__Map>().unwrap() }.value_if::<bool>(TR_KEY_start_paused).unwrap_or(false) {
//|             tr_ctorSetPaused(ctor, TR_FORCE, true);
                // SAFETY: session/my_session_ is the live tr_session created in start(), freed only by tr_sessionClose below; ctor is the live tr_ctor from tr_ctorNew.
                libtransmission::torrent_ctor::tr_ctorSetPaused(unsafe { &mut *ctor }, libtransmission::transmission::TR_FORCE, true);
//|         }
            }
//|
//|         tr_sessionLoadTorrents(my_session_, ctor);
            // SAFETY: session/my_session_ is the live tr_session created in start(), freed only by tr_sessionClose below; ctor is the live tr_ctor from tr_ctorNew.
            tr_sessionLoadTorrents(unsafe { (*this).my_session_ }, ctor);
//|         tr_ctorFree(ctor);
            libtransmission::torrent_ctor::tr_ctorFree(ctor);
//|     }
        }
//|
//| #ifdef HAVE_SYSLOG
// [no-equivalent-block: inactive configuration (HAVE_SYSLOG)]
//|
//|     if (!foreground)
//|     {
//|         openlog(MyName, LOG_CONS | LOG_PID, LOG_DAEMON);
//|     }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     /* Create new timer event to report daemon status */
//|     event* status_ev;
        status_ev = std::ptr::null_mut();
//|     {
        {
//|         constexpr auto one_sec = timeval{ 1, 0 }; // 1 second
            let one_sec = libc::timeval { tv_sec: 1, tv_usec: 0 }; // 1 second
//|         status_ev = event_new(ev_base_, -1, EV_PERSIST, &::periodic_update, this);
            // SAFETY: this is the live tr_daemon the caller passed and ev_base_ is the live event base created in start(); periodic_update is a valid libevent callback and `this` outlives the event.
            status_ev = unsafe { event_new((*this).ev_base_, -1, EV_PERSIST as i16, Some(periodic_update), this as *mut std::ffi::c_void) };
//|
//|         if (status_ev == nullptr)
//|         {
            if status_ev.is_null() {
//|             auto const error_code = errno;
                let error_code = libtransmission::shim::errno();
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't create event: {error} ({error_code})")),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
// [deviation: daemon.208]
                // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
                tr_logAddError!(libtransmission::shim::fmt_runtime(__!(b"Couldn't create event: {error} ({error_code})"), &[("error", &libtransmission::shim::B(unsafe { libtransmission::shim::cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|             goto CLEANUP;
                break 'CLEANUP;
//|         }
            }
//|
//|         if (event_add(status_ev, &one_sec) == -1)
//|         {
            // SAFETY: status_ev was created by event_new on ev_base_ and is still live; one_sec outlives the call.
            if unsafe { event_add(status_ev, &one_sec as *const libc::timeval as *const _) } == -1 {
//|             auto const error_code = errno;
                let error_code = libtransmission::shim::errno();
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't add event: {error} ({error_code})")),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
// [deviation: daemon.209]
                // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
                tr_logAddError!(libtransmission::shim::fmt_runtime(__!(b"Couldn't add event: {error} ({error_code})"), &[("error", &libtransmission::shim::B(unsafe { libtransmission::shim::cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|             goto CLEANUP;
                break 'CLEANUP;
//|         }
            }
//|     }
        }
//|
//|     sd_notify(0, "READY=1\n");
// [no-equivalent: macro expands to nothing; WITH_SYSTEMD=OFF stub]
//|
//|     /* Run daemon event loop */
//|     if (event_base_dispatch(ev_base_) == -1)
//|     {
        // SAFETY: this is the live tr_daemon that start() was called on, and ev_base_ is the event base created in start().
        if unsafe { event_base_dispatch((*this).ev_base_) } == -1 {
//|         auto const error_code = errno;
            let error_code = libtransmission::shim::errno();
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't launch daemon event loop: {error} ({error_code})")),
//|                 fmt::arg("error", tr_strerror(error_code)),
//|                 fmt::arg("error_code", error_code)));
// [deviation: daemon.210]
            // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
            tr_logAddError!(libtransmission::shim::fmt_runtime(__!(b"Couldn't launch daemon event loop: {error} ({error_code})"), &[("error", &libtransmission::shim::B(unsafe { libtransmission::shim::cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|         goto CLEANUP;
            break 'CLEANUP;
//|     }
        }
//|
//| CLEANUP:
// [no-equivalent: goto label; the labelled block 'CLEANUP closes on the next line]
        }
//|     sd_notify(0, "STATUS=Closing transmission session...\n");
// [no-equivalent: macro expands to nothing; WITH_SYSTEMD=OFF stub]
//|     printf("Closing transmission session...");
        // SAFETY: printf is called with a NUL-terminated literal that has no format directives.
        unsafe { libc::printf(c"Closing transmission session...".as_ptr()) };
//|
//|     watchdir.reset();
        watchdir = None;
//|
//|     if (status_ev != nullptr)
//|     {
        if !status_ev.is_null() {
//|         event_del(status_ev);
            // SAFETY: status_ev was created by event_new on the live ev_base_ above and is deleted and freed only here.
            unsafe { event_del(status_ev) };
//|         event_free(status_ev);
            // SAFETY: status_ev was created by event_new on the live ev_base_ above and is deleted and freed only here.
            unsafe { event_free(status_ev) };
//|     }
        }
//|
//|     cleanup_signals(sig_ev);
        // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
        unsafe { tr_daemon::cleanup_signals(this, sig_ev) };
//|
//|     event_base_free(ev_base_);
        // SAFETY: this is the live tr_daemon that start() was called on, and ev_base_ is the event base created in start().
        unsafe { event_base_free((*this).ev_base_) };
//|
//|     tr_sessionSaveSettings(my_session_, config_dir_.c_str(), settings_);
        // SAFETY: my_session_ is still the live tr_session (closed only by tr_sessionClose below), and this is the live tr_daemon the caller passed; config_dir_ and settings_ are borrowed only for this call.
        tr_sessionSaveSettings(unsafe { &*(*this).my_session_ }, libtransmission::shim::strings::c_str(unsafe { &(*this).config_dir_ }).as_ptr(), unsafe { &(*this).settings_ });
//|     tr_sessionClose(my_session_);
        // SAFETY: my_session_ is the live tr_session created in start(); this is its last use, and tr_sessionClose frees it.
        tr_sessionClose(unsafe { (*this).my_session_ }, 15); // default argument of tr_sessionClose (transmission.h:258)
//|     pumpLogMessages(log_stream_);
        // SAFETY: this is the tr_daemon that start() was called on; it outlives start() and this access is not concurrent with another borrow of the same field.
        pumpLogMessages(unsafe { (*this).log_stream_ });
//|     printf(" done.\n");
        // SAFETY: printf is called with a NUL-terminated literal that has no format directives.
        unsafe { libc::printf(c" done.\n".as_ptr()) };
//|
//|     /* shutdown */
//| #ifdef HAVE_SYSLOG
// [no-equivalent-block: inactive configuration (HAVE_SYSLOG)]
//|
//|     if (!foreground)
//|     {
//|         syslog(LOG_INFO, "%s", "Closing session");
//|         closelog();
//|     }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     /* cleanup */
//|     if (pidfile_created)
//|     {
        if pidfile_created {
//|         tr_sys_path_remove(sz_pid_filename);
            tr_sys_path_remove(libtransmission::shim::strings::c_str(&sz_pid_filename).as_ptr(), None);
//|     }
        }
//|
//|     sd_notify(0, "STATUS=\n");
// [no-equivalent: macro expands to nothing; WITH_SYSTEMD=OFF stub]
//|
//|     return 0;
        return 0;
//| }
    }
}
//|
//| bool tr_daemon::init(int argc, char const* const argv[], bool* foreground, int* ret)
//| {
impl tr_daemon {
    pub fn init(&mut self, argc: i32, argv: *const *const c_char, foreground: &mut bool, ret: &mut i32) -> bool {
//|     config_dir_ = getConfigDir(argc, argv);
        self.config_dir_ = getConfigDir(argc, argv);
//|
//|     /* load settings from defaults + config file */
//|     settings_ = load_settings(config_dir_.c_str());
        self.settings_ = load_settings(&self.config_dir_);
//|
//|     bool dumpSettings;
// [deviation: daemon.213]
        let mut dump_settings = false; // C++ leaves it indeterminate; parse_args writes it
//|
//|     *ret = 0;
        *ret = 0;
//|
//|     /* overwrite settings from the command line */
//|     if (!parse_args(argc, argv, &dumpSettings, foreground, ret))
//|     {
        if !self.parse_args(argc, argv, &mut dump_settings, foreground, ret) {
//|         return false;
            return false;
//|     }
        }
//|
//|     if (*foreground && log_stream_ == nullptr)
//|     {
        if *foreground && self.log_stream_.is_null() {
//|         log_stream_ = stderr;
            // [deviation: daemon.251] stderr is the extern static declared at the top of this file.
            // SAFETY: stderr is the C runtime stream, valid for the whole process.
            self.log_stream_ = unsafe { stderr };
//|     }
        }
//|
//|     if (dumpSettings)
//|     {
        if dump_settings {
//|         fmt::print("{:s}\n", tr_variant_serde::json().to_string(settings_));
// [deviation: daemon.211]
            bprint!("{}\n", libtransmission::shim::B(&tr_variant_serde::json().to_string(&self.settings_)));
//|         return false;
            return false;
//|     }
        }
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| void tr_daemon::handle_error(tr_error const& error) const
//| {
impl tr_daemon {
    pub fn handle_error(&self, error: &tr_error) {
//|     auto const errmsg = fmt::format("Couldn't daemonize: {:s} ({:d})", error.message(), error.code());
// [deviation: daemon.212]
        let errmsg = bformat!("Couldn't daemonize: {} ({})", libtransmission::shim::B(error.message()), error.code());
//|     printMessage(log_stream_, TR_LOG_ERROR, MyName, errmsg, __FILE__, __LINE__);
        printMessage__2(self.log_stream_, TR_LOG_ERROR, MyName, &errmsg, file!().as_bytes(), line!() as i64);
//| }
    }
}
//|
//| int tr_main(int argc, char* argv[])
//| {
fn tr_main(argc: i32, argv: *const *const c_char) -> i32 {
//|     tr_lib_init();
    tr_lib_init();
//|
//|     tr_locale_set_global("");
    tr_locale_set_global(c"".as_ptr());
//|
//|     auto foreground = bool{};
    let mut foreground = false;
//|     auto ret = int{};
    let mut ret: i32 = 0;
//|     auto daemon = tr_daemon{};
    let mut daemon = tr_daemon::default();
    // D-070..D-072, D-081: the raw pointer is derived once here and is the only way `daemon` is reached until it is dropped, because spawn and start run the event loop that re-enters the daemon through raw pointers.
    let this: *mut tr_daemon = &mut daemon;
//|     if (!daemon.init(argc, argv, &foreground, &ret))
//|     {
    // SAFETY: this points to the local `daemon`, which is live and not otherwise borrowed; init's unique reborrow is short-lived.
    if !unsafe { (*this).init(argc, argv, &mut foreground, &mut ret) } {
//|         return ret;
        return ret;
//|     }
    }
//|
//|     if (auto error = tr_error{}; !daemon.spawn(foreground, &ret, error))
//|     {
    {
    let mut error = tr_error::new();
    // SAFETY: this points to the local `daemon`, which is live and not otherwise borrowed; spawn takes the raw receiver.
    if !unsafe { tr_daemon::spawn(this, foreground, &mut ret, &mut error) } {
//|         daemon.handle_error(error);
        // SAFETY: this points to the live local `daemon`; handle_error's shared reborrow is short-lived.
        unsafe { (*this).handle_error(&error) };
//|     }
    }
    }
//|     return ret;
    return ret;
//| }
}
// Entry point: tr_main (C++ `int tr_main(argc, argv)`, utils.rs:118-127 pattern) is called from `fn main` with the process arguments.
pub fn main() {
    let args: Vec<std::ffi::CString> = std::env::args_os().map(|arg| std::ffi::CString::new(std::os::unix::ffi::OsStringExt::into_vec(arg)).unwrap()).collect();
    let mut argv: Vec<*const c_char> = args.iter().map(|arg| arg.as_ptr()).collect();
    argv.push(std::ptr::null());
    let code = tr_main(args.len() as i32, argv.as_ptr());
    std::process::exit(code);
}
