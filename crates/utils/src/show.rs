use crate::*;
use std::ffi::{c_char, c_int};
//@ upstream: utils/show.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <condition_variable>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C/C++ standard library]
use libc;
// [deviation: show.251] the libc crate has no `stdout` static; C's stdout is declared here (as create.001 does), used by `fflush(stdout)` and `fputc`.
extern "C" {
    #[cfg_attr(target_os = "macos", link_name = "__stdoutp")]
    static stdout: *mut libc::FILE;
}
//| #include <cstdio>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdlib>
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // std::back_inserter
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/chrono.h>
// [no-equivalent: replaced library fmt]
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use libtransmission::shim::*;
use libtransmission::shim;
//|
//| #include <libtransmission/transmission.h>
use libtransmission::transmission::*;
//|
//| #include <libtransmission/error.h>
use libtransmission::error::*;
//| #include <libtransmission/log.h>
use libtransmission::log::*;
//| #include <libtransmission/quark.h>
use libtransmission::quark::*;
//| #include <libtransmission/torrent-metainfo.h>
use libtransmission::torrent_metainfo::*;
//| #include <libtransmission/tr-getopt.h>
use libtransmission::tr_getopt::*;
//| #include <libtransmission/tr-strbuf.h>
use libtransmission::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use libtransmission::utils::*;
//| #include <libtransmission/values.h>
use libtransmission::values::*;
//| #include <libtransmission/variant.h>
use libtransmission::variant::*;
//| #include <libtransmission/version.h>
use libtransmission::version::*;
//| #include <libtransmission/web.h>
use libtransmission::web::*;
//| #include <libtransmission/web-utils.h>
use libtransmission::web_utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| auto constexpr TimeoutSecs = std::chrono::seconds{ 30 };
const TimeoutSecs: shim::seconds = shim::seconds(30);
//|
//| char constexpr MyName[] = "transmission-show";
const MyName: &[u8] = b"transmission-show";
//| char constexpr Usage[] = "Usage: transmission-show [options] <torrent-file>";
const Usage: &std::ffi::CStr = c"Usage: transmission-show [options] <torrent-file>";
//|
//| using Arg = tr_option::Arg;
type Arg = tr_option__Arg;
//| auto constexpr Options = std::array<tr_option, 14>{ {
//|     { 'd', "header", "Show only header section", "d", Arg::None, nullptr },
//|     { 'i', "info", "Show only info section", "i", Arg::None, nullptr },
//|     { 't', "trackers", "Show only trackers section", "t", Arg::None, nullptr },
//|     { 'f', "files", "Show only file list", "f", Arg::None, nullptr },
//|     { 'D', "no-header", "Do not show header section", "D", Arg::None, nullptr },
//|     { 'I', "no-info", "Do not show info section", "I", Arg::None, nullptr },
//|     { 'T', "no-trackers", "Do not show trackers section", "T", Arg::None, nullptr },
//|     { 'F', "no-files", "Do not show files section", "F", Arg::None, nullptr },
//|     { 'b', "bytes", "Show file sizes in bytes", "b", Arg::None, nullptr },
//|     { 'm', "magnet", "Give a magnet link for the specified torrent", "m", Arg::None, nullptr },
//|     { 's', "scrape", "Ask the torrent's trackers how many peers are in the torrent's swarm", "s", Arg::None, nullptr },
//|     { 'u', "unsorted", "Do not sort files by name", "u", Arg::None, nullptr },
//|     { 'V', "version", "Show version number and exit", "V", Arg::None, nullptr },
//|     { 0, nullptr, nullptr, nullptr, Arg::None, nullptr },
//| } };
const Options: [tr_option; 14] = [
    tr_option { val: b'd' as i32, longName: c"header".as_ptr(), description: c"Show only header section".as_ptr(), shortName: c"d".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'i' as i32, longName: c"info".as_ptr(), description: c"Show only info section".as_ptr(), shortName: c"i".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b't' as i32, longName: c"trackers".as_ptr(), description: c"Show only trackers section".as_ptr(), shortName: c"t".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'f' as i32, longName: c"files".as_ptr(), description: c"Show only file list".as_ptr(), shortName: c"f".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'D' as i32, longName: c"no-header".as_ptr(), description: c"Do not show header section".as_ptr(), shortName: c"D".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'I' as i32, longName: c"no-info".as_ptr(), description: c"Do not show info section".as_ptr(), shortName: c"I".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'T' as i32, longName: c"no-trackers".as_ptr(), description: c"Do not show trackers section".as_ptr(), shortName: c"T".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'F' as i32, longName: c"no-files".as_ptr(), description: c"Do not show files section".as_ptr(), shortName: c"F".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'b' as i32, longName: c"bytes".as_ptr(), description: c"Show file sizes in bytes".as_ptr(), shortName: c"b".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'm' as i32, longName: c"magnet".as_ptr(), description: c"Give a magnet link for the specified torrent".as_ptr(), shortName: c"m".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b's' as i32, longName: c"scrape".as_ptr(), description: c"Ask the torrent's trackers how many peers are in the torrent's swarm".as_ptr(), shortName: c"s".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'u' as i32, longName: c"unsorted".as_ptr(), description: c"Do not sort files by name".as_ptr(), shortName: c"u".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: b'V' as i32, longName: c"version".as_ptr(), description: c"Show version number and exit".as_ptr(), shortName: c"V".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
    tr_option { val: 0, longName: std::ptr::null(), description: std::ptr::null(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
];
//| static_assert(Options[std::size(Options) - 2].val != 0);
const _: () = assert!(Options[Options.len() - 2].val != 0);
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| struct app_opts
//| {
//|     std::string_view filename;
// [no-equivalent: field; see struct app_opts below]
//|     bool scrape = false;
// [no-equivalent: field; see struct app_opts below]
//|     bool show_magnet = false;
// [no-equivalent: field; see struct app_opts below]
//|     bool show_version = false;
// [no-equivalent: field; see struct app_opts below]
//|     bool unsorted = false;
// [no-equivalent: field; see struct app_opts below]
//|     bool print_header = true;
// [no-equivalent: field; see struct app_opts below]
//|     bool print_info = true;
// [no-equivalent: field; see struct app_opts below]
//|     bool print_trackers = true;
// [no-equivalent: field; see struct app_opts below]
//|     bool print_files = true;
// [no-equivalent: field; see struct app_opts below]
//|     bool show_bytesize = false;
// [no-equivalent: field; see struct app_opts below]
//| };
#[derive(Clone, Copy)]
struct app_opts {
    filename: *const [u8],
    scrape: bool,
    show_magnet: bool,
    show_version: bool,
    unsorted: bool,
    print_header: bool,
    print_info: bool,
    print_trackers: bool,
    print_files: bool,
    show_bytesize: bool,
}
impl Default for app_opts {
    fn default() -> Self {
        Self {
            filename: &[] as &[u8] as *const [u8],
            scrape: false,
            show_magnet: false,
            show_version: false,
            unsorted: false,
            print_header: true,
            print_info: true,
            print_trackers: true,
            print_files: true,
            show_bytesize: false,
        }
    }
}
//|
//| int parseCommandLine(app_opts& opts, int argc, char const* const* argv)
//| {
fn parseCommandLine(opts: &mut app_opts, argc: i32, argv: *const *const c_char) -> i32 {
//|     int c;
    let mut c: i32;
//|     char const* optarg;
    let mut optarg: *const c_char = std::ptr::null();
//|
//|     while ((c = tr_getopt(Usage, argc, argv, std::data(Options), &optarg)) != TR_OPT_DONE)
//|     {
    while { c = tr_getopt(Usage.as_ptr(), argc, argv, Options.as_ptr(), &mut optarg); c != TR_OPT_DONE as i32 } {
//|         switch (c)
//|         {
        // [deviation: show.100] char case labels become their integer code points (i32 match); TR_OPT_UNK is a guard arm since it is an i8 constant.
        match c {
//|         case 'b':
            98 /* 'b' */ => {
//|             opts.show_bytesize = true;
                opts.show_bytesize = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'f':
            102 /* 'f' */ => {
//|             opts.print_header = false;
                opts.print_header = false;
//|             opts.print_info = false;
                opts.print_info = false;
//|             opts.print_trackers = false;
                opts.print_trackers = false;
//|             opts.print_files = true;
                opts.print_files = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'd':
            100 /* 'd' */ => {
//|             opts.print_header = true;
                opts.print_header = true;
//|             opts.print_info = false;
                opts.print_info = false;
//|             opts.print_trackers = false;
                opts.print_trackers = false;
//|             opts.print_files = false;
                opts.print_files = false;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'i':
            105 /* 'i' */ => {
//|             opts.print_header = false;
                opts.print_header = false;
//|             opts.print_info = true;
                opts.print_info = true;
//|             opts.print_trackers = false;
                opts.print_trackers = false;
//|             opts.print_files = false;
                opts.print_files = false;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 't':
            116 /* 't' */ => {
//|             opts.print_header = false;
                opts.print_header = false;
//|             opts.print_info = false;
                opts.print_info = false;
//|             opts.print_trackers = true;
                opts.print_trackers = true;
//|             opts.print_files = false;
                opts.print_files = false;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'D':
            68 /* 'D' */ => {
//|             opts.print_header = false;
                opts.print_header = false;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'I':
            73 /* 'I' */ => {
//|             opts.print_info = false;
                opts.print_info = false;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'T':
            84 /* 'T' */ => {
//|             opts.print_trackers = false;
                opts.print_trackers = false;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'F':
            70 /* 'F' */ => {
//|             opts.print_files = false;
                opts.print_files = false;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'm':
            109 /* 'm' */ => {
//|             opts.show_magnet = true;
                opts.show_magnet = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 's':
            115 /* 's' */ => {
//|             opts.scrape = true;
                opts.scrape = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'u':
            117 /* 'u' */ => {
//|             opts.unsorted = true;
                opts.unsorted = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'V':
            86 /* 'V' */ => {
//|             opts.show_version = true;
                opts.show_version = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_OPT_UNK:
            _ if c == TR_OPT_UNK as i32 => {
//|             opts.filename = optarg;
                // SAFETY: optarg is the NUL-terminated argument tr_getopt set, which points into argv and lives for the caller's call.
                opts.filename = unsafe { cstr_to_sv(optarg) } as *const [u8];
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         default:
            _ => {
//|             return 1;
                return 1;
            }
//|         }
        }
//|     }
    }
//|
//|     return 0;
    return 0;
//| }
}
//|
//| [[nodiscard]] auto toString(time_t now)
//| {
#[must_use]
fn toString(now: i64) -> Vec<u8> {
//|     return now == 0 ? "Unknown" : fmt::format("{:%a %b %d %T %Y}", *std::localtime(&now));
    // [deviation: show.101] fmt chrono spec `{:%a %b %d %T %Y}` on `*std::localtime(&now)` becomes shim::fmt_strftime (libc strftime, C locale); the output bytes are the same.
    return if now == 0 { b"Unknown".to_vec() } else { shim::fmt_strftime("%a %b %d %T %Y", now) };
//| }
}
//|
//| bool compareSecondField(std::string_view l, std::string_view r)
//| {
fn compareSecondField(l: &[u8], r: &[u8]) -> bool {
//|     auto const lpos = l.find(' ');
    let lpos = shim::sv_find(l, &b' ');
//|     if (lpos == std::string_view::npos)
//|     {
    if lpos == usize::MAX {
//|         return false;
        return false;
//|     }
    }
//|
//|     auto const rpos = r.find(' ');
    let rpos = shim::sv_find(r, &b' ');
//|     if (rpos == std::string_view::npos)
//|     {
    if rpos == usize::MAX {
//|         return true;
        return true;
//|     }
    }
//|
//|     return l.substr(lpos) <= r.substr(rpos);
    return l[lpos..] <= r[rpos..];
//| }
}
//|
//| void showInfo(app_opts const& opts, tr_torrent_metainfo const& metainfo)
//| {
fn showInfo(opts: &app_opts, metainfo: &tr_torrent_metainfo) {
//|     /**
//|     ***  General Info
//|     **/
//|     if (opts.print_info)
//|     {
    if opts.print_info {
// [deviation: show.150] fmt::print without arguments becomes bprint! (libraries.md 5.1)
//|         fmt::print("GENERAL\n\n");
        bprint!("GENERAL\n\n");
// [deviation: show.151] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("  Name: {:s}\n", metainfo.name());
        bprint!("  Name: {}\n", shim::B(metainfo.base.name()));
//|         if (metainfo.has_v1_metadata())
//|         {
        if metainfo.has_v1_metadata() {
// [deviation: show.152] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Hash v1: {:s}\n", metainfo.info_hash_string());
            bprint!("  Hash v1: {}\n", shim::B(metainfo.base.info_hash_string().sv()));
//|         }
        }
//|         if (metainfo.has_v2_metadata())
//|         {
        if metainfo.has_v2_metadata() {
// [deviation: show.153] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Hash v2: {:s}\n", metainfo.info_hash2_string());
            bprint!("  Hash v2: {}\n", shim::B(metainfo.base.info_hash2_string().sv()));
//|         }
        }
// [deviation: show.154] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("  Created by: {:s}\n", std::empty(metainfo.creator()) ? "Unknown" : metainfo.creator());
        bprint!("  Created by: {}\n", shim::B(if metainfo.creator().is_empty() { &b"Unknown"[..] } else { &metainfo.creator()[..] }));
// [deviation: show.155] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("  Created on: {:s}\n\n", toString(metainfo.date_created()));
        bprint!("  Created on: {}\n\n", shim::B(&toString(*metainfo.date_created())));
//|
//|         if (!std::empty(metainfo.comment()))
//|         {
        if !metainfo.comment().is_empty() {
// [deviation: show.156] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Comment: {:s}\n", metainfo.comment());
            bprint!("  Comment: {}\n", shim::B(metainfo.comment()));
//|         }
        }
//|
//|         if (!std::empty(metainfo.source()))
//|         {
        if !metainfo.source().is_empty() {
// [deviation: show.157] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  Source: {:s}\n", metainfo.source());
            bprint!("  Source: {}\n", shim::B(metainfo.source()));
//|         }
        }
//|
// [deviation: show.158] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("  Piece Count: {:d}\n", metainfo.piece_count());
        bprint!("  Piece Count: {}\n", metainfo.piece_count());
// [deviation: show.159] fmt::print becomes bprint! over shim::B; the Memory value prints through to_string__2 (libraries.md 5.1)
//|         fmt::print("  Piece Size: {:s}\n", Memory{ metainfo.piece_size(), Memory::Units::Bytes }.to_string());
        bprint!("  Piece Size: {}\n", shim::B(&Memory::new__2(metainfo.piece_size() as u64, MemoryUnits::Bytes).to_string__2()));
// [deviation: show.160] fmt::print becomes bprint! over shim::B; the Storage value prints through to_string__2 (libraries.md 5.1)
//|         fmt::print("  Total Size: {:s}\n", Storage{ metainfo.total_size(), Storage::Units::Bytes }.to_string());
        bprint!("  Total Size: {}\n", shim::B(&Storage::new__2(metainfo.total_size(), StorageUnits::Bytes).to_string__2()));
// [deviation: show.161] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("  Privacy: {:s}\n", metainfo.is_private() ? "Private torrent" : "Public torrent");
        bprint!("  Privacy: {}\n", shim::B(if metainfo.is_private() { &b"Private torrent"[..] } else { &b"Public torrent"[..] }));
//|     }
    }
//|
//|     /**
//|     ***  Trackers
//|     **/
//|
//|     if (opts.print_trackers)
//|     {
    if opts.print_trackers {
// [deviation: show.162] fmt::print becomes bprint! (libraries.md 5.1)
//|         fmt::print("\nTRACKERS\n");
        bprint!("\nTRACKERS\n");
//|         auto current_tier = std::optional<tr_tracker_tier_t>{};
        let mut current_tier: Option<tr_tracker_tier_t> = None;
//|         auto print_tier = size_t{ 1 };
        let mut print_tier: usize = 1;
//|         for (auto const& tracker : metainfo.announce_list())
//|         {
        for tracker in metainfo.base.announce_list__2().iter() {
//|             if (!current_tier || current_tier != tracker.tier)
//|             {
            if current_tier.is_none() || current_tier != Some(tracker.tier) {
//|                 current_tier = tracker.tier;
                current_tier = Some(tracker.tier);
// [deviation: show.163] fmt::print becomes bprint! (libraries.md 5.1)
//|                 fmt::print("\n  Tier #{:d}\n", print_tier);
                bprint!("\n  Tier #{}\n", print_tier);
//|                 ++print_tier;
                print_tier += 1;
//|             }
            }
//|
// [deviation: show.164] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("  {:s}\n", tracker.announce.sv());
            bprint!("  {}\n", shim::B(tracker.announce.sv()));
//|         }
        }
//|
//|         /**
//|         ***
//|         **/
//|
//|         if (auto const n_webseeds = metainfo.webseed_count(); n_webseeds > 0)
//|         {
        // the init-statement `if` is block form (control-types.md item 11)
        { let n_webseeds = metainfo.base.webseed_count(); if n_webseeds > 0 {
//|             fmt::print("\nWEBSEEDS\n\n");
// [deviation: show.165] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\nWEBSEEDS\n\n");
//|
//|             for (size_t i = 0; i < n_webseeds; ++i)
//|             {
            let mut i: usize = 0; while i < n_webseeds {
// [deviation: show.166] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|                 fmt::print("  {:s}\n", metainfo.webseed(i));
                bprint!("  {}\n", shim::B(metainfo.base.webseed(i)));
//|             }
                i += 1; }
//|         }
        } }
//|     }
    }
//|
//|     /**
//|     ***  Files
//|     **/
//|
//|     if (opts.print_files)
//|     {
    if opts.print_files {
//|         if (!opts.show_bytesize)
//|         {
        if !opts.show_bytesize {
// [deviation: show.167] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("\nFILES\n\n");
            bprint!("\nFILES\n\n");
//|         }
        }
//|
//|         auto filenames = std::vector<std::string>{};
        let mut filenames: Vec<Vec<u8>> = Vec::new();
//|         for (tr_file_index_t i = 0, n = metainfo.file_count(); i < n; ++i)
//|         {
        { let n = metainfo.file_count(); let mut i: tr_file_index_t = 0; while i < n {
//|             std::string filename;
            let mut filename: Vec<u8>;
//|             if (opts.show_bytesize)
//|             {
            if opts.show_bytesize {
//|                 filename = std::to_string(metainfo.file_size(i));
                filename = metainfo.file_size(i).to_string().into_bytes();
//|                 filename += " ";
                filename.extend_from_slice(b" ");
//|                 filename += metainfo.file_subpath(i);
                filename.extend_from_slice(metainfo.file_subpath(i));
//|             }
            }
//|             else
//|             {
            else {
//|                 filename = "  ";
                filename = b"  ".to_vec();
//|                 filename += metainfo.file_subpath(i);
                filename.extend_from_slice(metainfo.file_subpath(i));
//|                 filename += " (";
                filename.extend_from_slice(b" (");
//|                 filename += Storage{ metainfo.file_size(i), Storage::Units::Bytes }.to_string();
                filename.extend_from_slice(&Storage::new__2(metainfo.file_size(i), StorageUnits::Bytes).to_string__2());
//|                 filename += ')';
                filename.push(b')');
//|             }
            }
//|             filenames.emplace_back(filename);
            filenames.push(filename);
//|         }
            i += 1; } }
//|
//|         if (!opts.unsorted)
//|         {
        if !opts.unsorted {
//|             if (opts.show_bytesize)
//|             {
            if opts.show_bytesize {
// [deviation: show.183] std::sort with compareSecondField: Rust sort_unstable_by with a Less/Greater/Equal comparator built from the bool predicate; see UB-show-300 (ties make the comparator non-total)
// [upstream-bug: UB-show-300]
//|                 std::sort(std::begin(filenames), std::end(filenames), compareSecondField);
                filenames.sort_unstable_by(|l, r| if compareSecondField(l, r) { std::cmp::Ordering::Less } else if compareSecondField(r, l) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal });
//|             }
            }
//|             else
//|             {
            else {
//|                 std::sort(std::begin(filenames), std::end(filenames));
                filenames.sort_unstable();
//|             }
            }
//|         }
        }
//|
//|         for (auto const& filename : filenames)
//|         {
        for filename in filenames.iter() {
// [deviation: show.168] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("{:s}\n", filename);
            bprint!("{}\n", shim::B(filename));
//|         }
        }
//|     }
    }
//| }
}
//|
//| void doScrape(tr_torrent_metainfo const& metainfo)
//| {
fn doScrape(metainfo: &tr_torrent_metainfo) {
//|     class Mediator final : public tr_web::Mediator
//|     {
    // impl at the class head; the struct is emitted at class end (R4.2)
    impl tr_web__Mediator for Mediator {
//|         [[nodiscard]] time_t now() const override
//|         {
        fn now(&self) -> i64 {
// [deviation: show.189] time(nullptr) becomes shim::time_now() (the time source tr_web's own Mediator uses)
//|             return time(nullptr);
            return shim::time_now();
//|         }
        }
//|     };
    }
    struct Mediator;
//|
//|     auto mediator = Mediator{};
    let mut mediator = Mediator;
//|     auto web = tr_web::create(mediator);
    // [deviation: show.186] upstream dereferences the unique_ptr without a check; unwrap() panics on a null tr_web instead
    let mut web = tr_web::create(&mut mediator).unwrap();
//|
//|     for (auto const& tracker : metainfo.announce_list())
//|     {
    for tracker in metainfo.base.announce_list__2().iter() {
//|         if (std::empty(tracker.scrape))
//|         {
        if tracker.scrape.sv().is_empty() {
//|             continue;
            continue;
//|         }
        }
//|
//|         // build the full scrape URL
        // build the full scrape URL
//|         auto scrape_url = tr_urlbuf{ tracker.scrape.sv() };
        let mut scrape_url = tr_urlbuf::new__2((tracker.scrape.sv(),));
//|         auto delimiter = tr_strv_contains(scrape_url, '?') ? '&' : '?';
        let delimiter: u8 = if tr_strv_contains(scrape_url.sv(), b'?') { b'&' } else { b'?' };
//|         scrape_url.append(delimiter, "info_hash=");
        scrape_url.append(&delimiter);
        scrape_url.append__2(b"info_hash=");
//|         tr_urlPercentEncode(std::back_inserter(scrape_url), metainfo.info_hash());
        // SAFETY: scrape_url is a live local String; the back inserter only appends to it for the duration of the call.
        unsafe { tr_urlPercentEncode__2(shim::back_inserter(&mut scrape_url), metainfo.base.info_hash()) };
// [deviation: show.169] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("{:s} ... ", scrape_url);
        bprint!("{} ... ", shim::B(scrape_url.sv()));
//|         fflush(stdout);
        // SAFETY: stdout is the C standard output stream, valid for the life of the process.
        unsafe { libc::fflush(stdout) };
//|
//|         // execute the http scrape
        // execute the http scrape
//|         auto response = tr_web::FetchResponse{};
        let mut response = tr_web__FetchResponse::new();
//|         auto response_mutex = std::mutex{};
        let response_mutex = std::sync::Mutex::new(());
//|         auto response_cv = std::condition_variable{};
        let response_cv = std::sync::Condvar::new();
//|         auto lock = std::unique_lock(response_mutex);
        let mut lock = response_mutex.lock().unwrap();
        // SAFETY: response and response_cv live until the wait below returns; the fetch callback runs on the web thread and only writes through these pointers while this thread waits (D-070..D-072 raw-pointer form)
        let response_ptr: *mut tr_web__FetchResponse = &mut response;
        let cv_ptr: *const std::sync::Condvar = &response_cv;
//|         web->fetch(
//|             { scrape_url,
//|               [&response, &response_cv](tr_web::FetchResponse const& resp)
//|               {
        let done_func: tr_web__FetchDoneFunc = Box::new(move |resp: &tr_web__FetchResponse| {
//|                   response = resp;
            // SAFETY: response_ptr points at the response string of tr_main, which blocks on the condition variable until this callback has stored the response.
            unsafe { *response_ptr = resp.clone(); }
//|                   response_cv.notify_one();
            // SAFETY: cv_ptr points at the condition variable of tr_main, which outlives the callback because tr_main waits on it.
            unsafe { (*cv_ptr).notify_one(); }
//|               },
        });
//|               nullptr,
//|               TimeoutSecs });
// [deviation: show.185] the fetch options are built with tr_web__FetchOptions::new and the callback is a boxed closure over raw pointers (D-070..D-072); the C++ aggregate passes nullptr user data
        let options = tr_web__FetchOptions::new(scrape_url.sv(), done_func, std::ptr::null_mut(), TimeoutSecs);
        web.fetch(options);
//|         response_cv.wait(lock);
        lock = response_cv.wait(lock).unwrap();
//|
//|         // check the response code
        // check the response code
//|         if (auto const code = response.status; code != 200 /*HTTP OK*/)
//|         {
        { let code = response.status; if code != 200 {
// [deviation: show.170] fmt::print becomes bprint! over shim::B; tr_webGetResponseStr returns a C string (libraries.md 5.1)
//|             fmt::print("error: unexpected response {:d} '{:s}'\n", code, tr_webGetResponseStr(code));
            // SAFETY: tr_webGetResponseStr returns a pointer to a NUL-terminated static string.
            bprint!("error: unexpected response {} '{}'\n", code, shim::B(unsafe { std::ffi::CStr::from_ptr(tr_webGetResponseStr(code)) }.to_bytes()));
//|             continue;
            continue;
//|         }
        } }
//|
//|         // print it out
        // print it out
//|         auto otop = tr_variant_serde::benc().inplace().parse(response.body);
        let otop = tr_variant_serde::benc().inplace().parse__2(&response.body);
//|         if (!!otop)
//|         {
        // [upstream-bug: UB-utils-003]
        if otop.is_some() {
// [deviation: show.171] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("error parsing scrape response\n");
            bprint!("error parsing scrape response\n");
//|             continue;
            continue;
//|         }
        }
//|         auto& top = *otop;
        // [deviation: show.187] `*otop` on an empty optional is undefined behaviour upstream; here unwrap() panics instead
        let mut top = otop.unwrap();
//|
//|         bool matched = false;
        let mut matched = false;
//|         if (tr_variant* files = nullptr; tr_variantDictFindDict(&top, TR_KEY_files, &files))
//|         {
        { let mut files: *mut tr_variant = std::ptr::null_mut(); if tr_variantDictFindDict(Some(&mut top), TR_KEY_files, &mut files) {
//|             size_t child_pos = 0;
            let mut child_pos: usize = 0;
//|             tr_quark key;
            let mut key: tr_quark = 0;
//|             tr_variant* val;
            let mut val: *mut tr_variant = std::ptr::null_mut();
//|
//|             auto hashsv = std::string_view{ reinterpret_cast<char const*>(std::data(metainfo.info_hash())),
//|                                             std::size(metainfo.info_hash()) };
            let hashsv: &[u8] = &metainfo.base.info_hash()[..];
//|
//|             while (tr_variantDictChild(files, child_pos, &key, &val))
//|             {
            // SAFETY: files points at a live variant inside the parsed response owned by top; it is only read here.
            while tr_variantDictChild(unsafe { files.as_mut() }, child_pos, &mut key, &mut val) {
//|                 if (hashsv == tr_quark_get_string_view(key))
//|                 {
                if hashsv == tr_quark_get_string_view(key) {
//|                     auto i = int64_t{};
                    let mut i: i64 = 0;
//|                     auto const seeders = tr_variantDictFindInt(val, TR_KEY_complete, &i) ? int(i) : -1;
                    // SAFETY: val was set by tr_variantDictChild to a live variant inside the parsed response owned by top.
                    let seeders: i32 = if tr_variantDictFindInt(unsafe { val.as_mut() }, TR_KEY_complete, Some(&mut i)) { i as i32 } else { -1 };
//|                     auto const leechers = tr_variantDictFindInt(val, TR_KEY_incomplete, &i) ? int(i) : -1;
                    // SAFETY: val was set by tr_variantDictChild to a live variant inside the parsed response owned by top.
                    let leechers: i32 = if tr_variantDictFindInt(unsafe { val.as_mut() }, TR_KEY_incomplete, Some(&mut i)) { i as i32 } else { -1 };
// [deviation: show.172] fmt::print becomes bprint! (libraries.md 5.1)
//|                     fmt::print("{:d} seeders, {:d} leechers\n", seeders, leechers);
                    bprint!("{} seeders, {} leechers\n", seeders, leechers);
//|                     matched = true;
                    matched = true;
//|                 }
                }
//|
//|                 ++child_pos;
                child_pos += 1;
//|             }
            }
//|         }
        } }
//|
//|         if (!matched)
//|         {
        if !matched {
// [deviation: show.173] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("no match\n");
            bprint!("no match\n");
//|         }
        }
//|     }
    }
//| }
}
//|
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| int tr_main(int argc, char* argv[])
//| {
fn tr_main(argc: i32, argv: *const *const c_char) -> i32 {
//|     tr_lib_init();
    tr_lib_init();
//|
//|     tr_locale_set_global("");
    tr_locale_set_global(b"\0".as_ptr() as *const c_char);
//|
//|     tr_logSetQueueEnabled(false);
    tr_logSetQueueEnabled(false);
//|     tr_logSetLevel(TR_LOG_ERROR);
    tr_logSetLevel(TR_LOG_ERROR);
//|
//|     auto opts = app_opts{};
    let mut opts = app_opts::default();
//|     if (parseCommandLine(opts, argc, (char const* const*)argv) != 0)
//|     {
    if parseCommandLine(&mut opts, argc, argv) != 0 {
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     if (opts.show_version)
//|     {
    if opts.show_version {
// [deviation: show.174] fprintf(stderr) becomes beprint! over shim::B (libraries.md 5.1)
//|         fmt::print(stderr, "{:s} {:s}\n", MyName, LONG_VERSION_STRING);
        beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
//|         return EXIT_SUCCESS;
        return libc::EXIT_SUCCESS;
//|     }
    }
//|
//|     /* make sure the user specified a filename */
    // make sure the user specified a filename
//|     if (std::empty(opts.filename))
//|     {
    if opts.filename.is_empty() {
// [deviation: show.175] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
//|         fmt::print(stderr, "ERROR: No torrent file specified.\n");
        beprint!("ERROR: No torrent file specified.\n");
//|         tr_getopt_usage(MyName, Usage, std::data(Options));
        tr_getopt_usage(shim::strings::c_str(MyName).as_ptr(), Usage.as_ptr(), Options.as_ptr());
// [deviation: show.176] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
//|         fmt::print(stderr, "\n");
        beprint!("\n");
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     /* try to parse the torrent file */
    // try to parse the torrent file
//|     auto metainfo = tr_torrent_metainfo{};
    let mut metainfo = tr_torrent_metainfo::new();
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto const parsed = metainfo.parse_torrent_file(opts.filename, nullptr, &error);
    // SAFETY: opts.filename points at the NUL-terminated argv string set from optarg in parseCommandLine; argv outlives tr_main.
    let parsed = metainfo.parse_torrent_file(unsafe { &*opts.filename }, None, Some(&mut error));
//|     if (error)
//|     {
    if error.code() != 0 {
// [deviation: show.177] fmt::print(stderr) becomes beprint! over shim::B (libraries.md 5.1)
//|         fmt::print(stderr, "Error parsing torrent file '{:s}': {:s} ({:d})\n", opts.filename, error.message(), error.code());
        // SAFETY: opts.filename points at the NUL-terminated argv string set from optarg in parseCommandLine; argv outlives tr_main.
        beprint!("Error parsing torrent file '{}': {} ({})\n", shim::B(unsafe { &*opts.filename }), shim::B(error.message()), error.code());
//|     }
    }
//|     if (!parsed)
//|     {
    if !parsed {
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     if (opts.show_magnet)
//|     {
    if opts.show_magnet {
// [deviation: show.178] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|         fmt::print("{:s}", metainfo.magnet());
        bprint!("{}", shim::B(&metainfo.base.magnet()));
//|     }
    }
//|     else
//|     {
    else {
//|         if (opts.print_header)
//|         {
        if opts.print_header {
// [deviation: show.179] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("Name: {:s}\n", metainfo.name());
            bprint!("Name: {}\n", shim::B(metainfo.base.name()));
// [deviation: show.180] fmt::print becomes bprint! over shim::B (libraries.md 5.1)
//|             fmt::print("File: {:s}\n", opts.filename);
            // SAFETY: opts.filename points at the NUL-terminated argv string set from optarg in parseCommandLine; argv outlives tr_main.
            bprint!("File: {}\n", shim::B(unsafe { &*opts.filename }));
// [deviation: show.181] fmt::print becomes bprint! (libraries.md 5.1)
//|             fmt::print("\n");
            bprint!("\n");
//|             fflush(stdout);
            // SAFETY: stdout is the C standard output stream, valid for the life of the process.
            unsafe { libc::fflush(stdout) };
//|         }
        }
//|
//|         if (opts.scrape)
//|         {
        if opts.scrape {
//|             doScrape(metainfo);
            doScrape(&metainfo);
//|         }
        }
//|         else
//|         {
        else {
//|             showInfo(opts, metainfo);
            showInfo(&opts, &metainfo);
//|         }
        }
//|     }
    }
//|
//|     /* cleanup */
    // cleanup
//|     putc('\n', stdout);
    // [deviation: show.184] putc macro becomes libc::fputc on stdout (same stream)
    // SAFETY: stdout is the C standard output stream, valid for the life of the process.
    unsafe { libc::fputc(b'\n' as i32, stdout) };
//|     return EXIT_SUCCESS;
    return libc::EXIT_SUCCESS;
//| }
}

// Entry point: tr_main is called from `fn main` with the process arguments (utils.rs:118-127 pattern, as daemon.rs).
pub fn main() {
    let args: Vec<std::ffi::CString> = std::env::args_os().map(|arg| std::ffi::CString::new(std::os::unix::ffi::OsStringExt::into_vec(arg)).unwrap()).collect();
    let mut argv: Vec<*const c_char> = args.iter().map(|arg| arg.as_ptr()).collect();
    argv.push(std::ptr::null());
    let code = tr_main(args.len() as i32, argv.as_ptr());
    std::process::exit(code);
}
