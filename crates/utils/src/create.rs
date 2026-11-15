use crate::*;
//@ upstream: utils/create.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdio>
// [no-equivalent: #include of C/C++ standard library]
use libc;
// [deviation: create.001] the libc crate has no `stdout` static; C's stdout is declared here (as daemon.251 does for stderr), used by `fflush(stdout)`.
extern "C" {
    #[cfg_attr(target_os = "macos", link_name = "__stdoutp")]
    static stdout: *mut libc::FILE;
}
//| #include <cstdlib> // for strtoul()
// [no-equivalent: #include of C/C++ standard library]
use std::ffi::c_char;
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // for uint32_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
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
//|
//| #include <libtransmission/transmission.h>
use libtransmission::transmission::*;
use libtransmission::shim;
//|
//| #include <libtransmission/announce-list.h>
use libtransmission::announce_list::*;
//| #include <libtransmission/error.h>
use libtransmission::error::*;
//| #include <libtransmission/file.h>
use libtransmission::file::*;
//| #include <libtransmission/log.h>
use libtransmission::log::*;
//| #include <libtransmission/makemeta.h>
use libtransmission::makemeta::*;
//| #include <libtransmission/torrent-files.h>
use libtransmission::torrent_files::*;
//| #include <libtransmission/tr-getopt.h>
use libtransmission::tr_getopt::*;
//| #include <libtransmission/utils.h>
use libtransmission::utils::*;
//| #include <libtransmission/values.h>
use libtransmission::values::*;
//| #include <libtransmission/version.h>
use libtransmission::version::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| char constexpr MyName[] = "transmission-create";
const MyName: &[u8] = b"transmission-create";
//| char constexpr Usage[] = "Usage: transmission-create [options] <file|directory>";
const Usage: &std::ffi::CStr = c"Usage: transmission-create [options] <file|directory>";
//|
//| uint32_t constexpr KiB = 1024;
const KiB: u32 = 1024;
//|
//| using Arg = tr_option::Arg;
type Arg = tr_option__Arg;
//| auto constexpr Options = std::array<tr_option, 10>{ {
const Options: [tr_option; 10] = [
//|     { 'p', "private", "Allow this torrent to only be used with the specified tracker(s)", "p", Arg::None, nullptr },
    tr_option { val: b'p' as i32, longName: c"private".as_ptr(), description: c"Allow this torrent to only be used with the specified tracker(s)".as_ptr(), shortName: c"p".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
//|     { 'r', "source", "Set the source for private trackers", "r", Arg::Required, "<source>" },
    tr_option { val: b'r' as i32, longName: c"source".as_ptr(), description: c"Set the source for private trackers".as_ptr(), shortName: c"r".as_ptr(), arg: Arg::Required, argName: c"<source>".as_ptr() },
//|     { 'o', "outfile", "Save the generated .torrent to this filename", "o", Arg::Required, "<file>" },
    tr_option { val: b'o' as i32, longName: c"outfile".as_ptr(), description: c"Save the generated .torrent to this filename".as_ptr(), shortName: c"o".as_ptr(), arg: Arg::Required, argName: c"<file>".as_ptr() },
//|     { 's', "piecesize", "Set the piece size in KiB, overriding the preferred default", "s", Arg::Required, "<KiB>" },
    tr_option { val: b's' as i32, longName: c"piecesize".as_ptr(), description: c"Set the piece size in KiB, overriding the preferred default".as_ptr(), shortName: c"s".as_ptr(), arg: Arg::Required, argName: c"<KiB>".as_ptr() },
//|     { 'c', "comment", "Add a comment", "c", Arg::Required, "<comment>" },
    tr_option { val: b'c' as i32, longName: c"comment".as_ptr(), description: c"Add a comment".as_ptr(), shortName: c"c".as_ptr(), arg: Arg::Required, argName: c"<comment>".as_ptr() },
//|     { 't', "tracker", "Add a tracker's announce URL", "t", Arg::Required, "<url>" },
    tr_option { val: b't' as i32, longName: c"tracker".as_ptr(), description: c"Add a tracker's announce URL".as_ptr(), shortName: c"t".as_ptr(), arg: Arg::Required, argName: c"<url>".as_ptr() },
//|     { 'w', "webseed", "Add a webseed URL", "w", Arg::Required, "<url>" },
    tr_option { val: b'w' as i32, longName: c"webseed".as_ptr(), description: c"Add a webseed URL".as_ptr(), shortName: c"w".as_ptr(), arg: Arg::Required, argName: c"<url>".as_ptr() },
//|     { 'x', "anonymize", R"(Omit "Creation date" and "Created by" info)", nullptr, Arg::None, nullptr },
    tr_option { val: b'x' as i32, longName: c"anonymize".as_ptr(), description: c"Omit \"Creation date\" and \"Created by\" info".as_ptr(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
//|     { 'V', "version", "Show version number and exit", "V", Arg::None, nullptr },
    tr_option { val: b'V' as i32, longName: c"version".as_ptr(), description: c"Show version number and exit".as_ptr(), shortName: c"V".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
//|     { 0, nullptr, nullptr, nullptr, Arg::None, nullptr },
    tr_option { val: 0, longName: std::ptr::null(), description: std::ptr::null(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
//| } };
];
//| static_assert(Options[std::size(Options) - 2].val != 0);
const _: () = assert!(Options[Options.len() - 2].val != 0);
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| namespace
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| struct app_options
//| {
//|     tr_announce_list trackers;
// [no-equivalent: field; see struct app_options below]
//|     std::vector<std::string> webseeds;
// [no-equivalent: field; see struct app_options below]
//|     std::string outfile;
// [no-equivalent: field; see struct app_options below]
//|     std::string_view comment;
// [no-equivalent: field; see struct app_options below]
//|     std::string_view infile;
// [no-equivalent: field; see struct app_options below]
//|     std::string_view source;
// [no-equivalent: field; see struct app_options below]
//|     uint32_t piece_size = 0;
// [no-equivalent: field; see struct app_options below]
//|     bool anonymize = false;
// [no-equivalent: field; see struct app_options below]
//|     bool is_private = false;
// [no-equivalent: field; see struct app_options below]
//|     bool show_version = false;
// [no-equivalent: field; see struct app_options below]
//| };
// string_view members view argv (process lifetime) or constants: stored as `*const [u8]` (R4.15); the empty view is the default.
const EMPTY_VIEW: *const [u8] = &[] as *const [u8];
pub struct app_options {
    trackers: tr_announce_list,
    webseeds: Vec<Vec<u8>>,
    outfile: Vec<u8>,
    comment: *const [u8],
    infile: *const [u8],
    source: *const [u8],
    piece_size: u32,
    anonymize: bool,
    is_private: bool,
    show_version: bool,
}
impl Default for app_options {
    fn default() -> Self {
        Self {
            trackers: tr_announce_list::default(),
            webseeds: Vec::new(),
            outfile: Vec::new(),
            comment: EMPTY_VIEW,
            infile: EMPTY_VIEW,
            source: EMPTY_VIEW,
            piece_size: 0,
            anonymize: false,
            is_private: false,
            show_version: false,
        }
    }
}
//|
//| int parseCommandLine(app_options& options, int argc, char const* const* argv)
//| {
fn parseCommandLine(options: &mut app_options, argc: i32, argv: *const *const c_char) -> i32 {
//|     int c;
    let mut c: i32;
//|     char const* optarg;
    let mut optarg: *const c_char = std::ptr::null();
//|
//|     while ((c = tr_getopt(Usage, argc, argv, std::data(Options), &optarg)) != TR_OPT_DONE)
//|     {
    // [deviation: create.027] the while condition that assigns c becomes loop with an explicit break (daemon.156 pattern).
    loop {
        // SAFETY: Usage and Options are constants that outlive the call, argv is the caller's argv, and tr_getopt only reads them and stores into optarg a pointer into argv.
        c = unsafe { tr_getopt(Usage.as_ptr(), argc, argv, Options.as_ptr(), &mut optarg) };
        if c == TR_OPT_DONE as i32 {
            break;
        }
//|         switch (c)
//|         {
        match c {
//|         case 'V':
            86 /* 'V' */ => {
//|             options.show_version = true;
                options.show_version = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'p':
            112 /* 'p' */ => {
//|             options.is_private = true;
                options.is_private = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'o':
            111 /* 'o' */ => {
//|             options.outfile = optarg;
                // SAFETY: optarg is NUL-terminated and points into argv, which lives for the whole program.
                options.outfile = unsafe { shim::cstr_to_sv(optarg) }.to_vec();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'c':
            99 /* 'c' */ => {
//|             options.comment = optarg;
                // SAFETY: optarg is NUL-terminated and points into argv, which lives for the whole program.
                options.comment = unsafe { shim::cstr_to_sv(optarg) } as *const [u8];
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 't':
            116 /* 't' */ => {
//|             options.trackers.add(optarg, options.trackers.nextTier());
                // SAFETY: optarg is NUL-terminated and points into argv, which lives for the whole program.
                let tier = options.trackers.nextTier();
                // SAFETY: optarg points into the NUL-terminated argv string returned by tr_getopt; argv outlives tr_main.
                options.trackers.add__2(unsafe { shim::cstr_to_sv(optarg) }, tier);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'w':
            119 /* 'w' */ => {
//|             options.webseeds.emplace_back(optarg);
                // SAFETY: optarg is NUL-terminated and points into argv, which lives for the whole program.
                options.webseeds.push(unsafe { shim::cstr_to_sv(optarg) }.to_vec());
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 's':
            115 /* 's' */ => {
//|             if (optarg != nullptr)
//|             {
                if !optarg.is_null() {
//|                 char* endptr = nullptr;
                    let mut endptr: *mut c_char = std::ptr::null_mut();
//|                 options.piece_size = strtoul(optarg, &endptr, 10) * KiB;
                    // SAFETY: optarg is NUL-terminated; endptr is a valid out-pointer for strtoul.
                    options.piece_size = unsafe { libc::strtoul(optarg, &mut endptr, 10) }.wrapping_mul(KiB as u64) as u32;
//|                 if (endptr != nullptr && *endptr == 'M')
//|                 {
                    // SAFETY: endptr was set by strtoul to a position inside the NUL-terminated optarg string, so it is non-null here and readable.
                    if !endptr.is_null() && unsafe { *endptr } == b'M' as c_char {
//|                     options.piece_size *= KiB;
                        options.piece_size = options.piece_size.wrapping_mul(KiB);
//|                 }
                    }
//|             }
                }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'r':
            114 /* 'r' */ => {
//|             options.source = optarg;
                // SAFETY: optarg is NUL-terminated and points into argv, which lives for the whole program.
                options.source = unsafe { shim::cstr_to_sv(optarg) } as *const [u8];
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case 'x':
            120 /* 'x' */ => {
//|             options.anonymize = true;
                options.anonymize = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_OPT_UNK:
            // guard arm: TR_OPT_UNK is an i8 const, so it cannot be a pattern against the i32 c (show.100).
            _ if c == TR_OPT_UNK as i32 => {
//|             options.infile = optarg;
                // SAFETY: optarg is NUL-terminated and points into argv, which lives for the whole program.
                options.infile = unsafe { shim::cstr_to_sv(optarg) } as *const [u8];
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
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| int tr_main(int argc, char* argv[])
//| {
fn tr_main(argc: i32, argv: *const *const c_char) -> i32 {
//|     tr_locale_set_global("");
    tr_locale_set_global(c"".as_ptr());
//|
//|     tr_logSetLevel(TR_LOG_ERROR);
    tr_logSetLevel(TR_LOG_ERROR);
//|
//|     auto options = app_options{};
    let mut options = app_options::default();
//|     if (parseCommandLine(options, argc, (char const* const*)argv) != 0)
//|     {
    if parseCommandLine(&mut options, argc, argv) != 0 {
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     if (options.show_version)
//|     {
    if options.show_version {
//|         fprintf(stderr, "%s %s\n", MyName, LONG_VERSION_STRING);
        // [deviation: create.002] fprintf(stderr) becomes beprint! (libraries.md 5.1).
        beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
//|         return EXIT_SUCCESS;
        return libc::EXIT_SUCCESS;
//|     }
    }
//|
//|     if (std::empty(options.infile))
//|     {
    if options.infile.is_empty() {
//|         fprintf(stderr, "ERROR: No input file or directory specified.\n");
        // [deviation: create.003] fprintf(stderr) becomes beprint! (libraries.md 5.1).
        beprint!("ERROR: No input file or directory specified.\n");
//|         tr_getopt_usage(MyName, Usage, std::data(Options));
        // SAFETY: MyName and Usage are NUL-terminated constants and Options is a constant that outlive the call.
        unsafe { tr_getopt_usage(shim::strings::c_str(MyName).as_ptr(), Usage.as_ptr(), Options.as_ptr()) };
//|         fprintf(stderr, "\n");
        // [deviation: create.004] fprintf(stderr) becomes beprint! (libraries.md 5.1).
        beprint!("\n");
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     if (std::empty(options.outfile))
//|     {
    if options.outfile.is_empty() {
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         auto const base = tr_sys_path_basename(options.infile, &error);
        // SAFETY: infile is a view of argv, which lives for the whole program.
        let base = tr_sys_path_basename(unsafe { &*options.infile }, Some(&mut error));
//|         if (error)
//|         {
        if error.operator_bool() {
//|             auto const errmsg = fmt::format(
//|                 "Couldn't use '{path}': {error} ({error_code})",
//|                 fmt::arg("path", options.infile),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code()));
            // [deviation: create.005] fmt::format becomes bformat! (libraries.md 5.1).
            let errmsg = bformat!(
                "Couldn't use '{path}': {error} ({error_code})",
                // SAFETY: options.infile points at the NUL-terminated argv string set from optarg; argv outlives tr_main.
                path = shim::B(unsafe { &*options.infile }),
                error = shim::B(error.message()),
                error_code = error.code());
//|             fmt::print(stderr, "{:s}\n", errmsg);
            // [deviation: create.006] fmt::print(stderr) becomes beprint! (libraries.md 5.1).
            beprint!("{}\n", shim::B(&errmsg));
//|             return EXIT_FAILURE;
            return libc::EXIT_FAILURE;
//|         }
        }
//|
//|         auto const cur = tr_sys_dir_get_current(&error);
        let cur = tr_sys_dir_get_current(Some(&mut error));
//|         if (error)
//|         {
        if error.operator_bool() {
//|             auto const errmsg = fmt::format(
//|                 "Couldn't create '{path}': {error} ({error_code})",
//|                 fmt::arg("path", base),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code()));
            // [deviation: create.007] fmt::format becomes bformat! (libraries.md 5.1).
            let errmsg = bformat!(
                "Couldn't create '{path}': {error} ({error_code})",
                path = shim::B(base),
                error = shim::B(error.message()),
                error_code = error.code());
//|             fmt::print(stderr, "{:s}\n", errmsg);
            // [deviation: create.008] fmt::print(stderr) becomes beprint! (libraries.md 5.1).
            beprint!("{}\n", shim::B(&errmsg));
//|             return EXIT_FAILURE;
            return libc::EXIT_FAILURE;
//|         }
        }
//|
//|         options.outfile = fmt::format("{:s}/{:s}.torrent"sv, cur, base);
        // [deviation: create.009] fmt::format becomes bformat! (libraries.md 5.1).
        options.outfile = bformat!("{}/{}.torrent", shim::B(&cur), shim::B(base));
//|     }
    }
//|
//|     if (std::empty(options.trackers))
//|     {
    if options.trackers.empty() {
//|         if (options.is_private)
//|         {
        if options.is_private {
//|             fprintf(stderr, "ERROR: no trackers specified for a private torrent\n");
            // [deviation: create.010] fprintf(stderr) becomes beprint! (libraries.md 5.1).
            beprint!("ERROR: no trackers specified for a private torrent\n");
//|             return EXIT_FAILURE;
            return libc::EXIT_FAILURE;
//|         }
//|         else
//|         {
        } else {
//|             printf("WARNING: no trackers specified\n");
            // [deviation: create.011] printf becomes bprint! (libraries.md 5.1).
            bprint!("WARNING: no trackers specified\n");
//|         }
        }
//|     }
    }
//|
//|     fmt::print("Creating torrent \"{:s}\"\n", options.outfile);
    // [deviation: create.012] fmt::print becomes bprint! (libraries.md 5.1).
    bprint!("Creating torrent \"{}\"\n", shim::B(&options.outfile));
//|
//|     auto builder = tr_metainfo_builder(options.infile);
    // SAFETY: options.infile points at the NUL-terminated argv string set from optarg; argv outlives tr_main.
    let mut builder = tr_metainfo_builder::new(unsafe { &*options.infile });
//|     auto const n_files = builder.file_count();
    let n_files = builder.file_count();
//|     if (n_files == 0U)
//|     {
    if n_files == 0 {
//|         fprintf(stderr, "ERROR: Cannot find specified input file or directory.\n");
        // [deviation: create.013] fprintf(stderr) becomes beprint! (libraries.md 5.1).
        beprint!("ERROR: Cannot find specified input file or directory.\n");
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     for (tr_file_index_t i = 0; i < n_files; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < n_files {
//|         auto const& path = builder.path(i);
        let path = builder.path(i);
//|         if (!tr_torrent_files::is_subpath_sanitized(path, false))
//|         {
        if !tr_torrent_files::is_subpath_sanitized(path, false) {
//|             fmt::print(stderr, "WARNING\n");
            // [deviation: create.014] fmt::print(stderr) becomes beprint! (libraries.md 5.1).
            beprint!("WARNING\n");
//|             fmt::print(stderr, "filename \"{:s}\" may not be portable on all systems.\n", path);
            // [deviation: create.015] fmt::print(stderr) becomes beprint! (libraries.md 5.1).
            beprint!("filename \"{}\" may not be portable on all systems.\n", shim::B(path));
//|             fmt::print(stderr, "consider \"{:s}\" instead.\n", tr_torrent_files::sanitize_subpath(path, false));
            // [deviation: create.016] fmt::print(stderr) becomes beprint! (libraries.md 5.1).
            beprint!("consider \"{}\" instead.\n", shim::B(&tr_torrent_files::sanitize_subpath__2(path, false)));
//|         }
        }
//|     }
        i += 1;
    }
//|
//|     if (options.piece_size != 0 && !builder.set_piece_size(options.piece_size))
//|     {
    if options.piece_size != 0 && !builder.set_piece_size(options.piece_size) {
//|         fmt::print(stderr, "ERROR: piece size must be at least 16 KiB and must be a power of two.\n");
        // [deviation: create.017] fmt::print(stderr) becomes beprint! (libraries.md 5.1).
        beprint!("ERROR: piece size must be at least 16 KiB and must be a power of two.\n");
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     fmt::print(
//|         fmt::runtime(
//|             tr_ngettext("{file_count:L} file, {total_size}\n", "{file_count:L} files, {total_size}\n", builder.file_count())),
//|         fmt::arg("file_count", builder.file_count()),
//|         fmt::arg("total_size", Storage{ builder.total_size(), Storage::Units::Bytes }.to_string()));
    // [deviation: create.018] fmt::print(runtime) becomes bprint! with shim::fmt_runtime; `{file_count:L}` becomes `{file_count}` with shim::fmt_locale_int (libraries.md 5.1, known difference outside the C locale).
    bprint!(
        "{}",
        shim::B(&shim::fmt_runtime(
            tr_ngettext!(
                sv!("{file_count} file, {total_size}\n"),
                sv!("{file_count} files, {total_size}\n"),
                builder.file_count()),
            &[
                ("file_count", &shim::fmt_locale_int(builder.file_count()) as &dyn std::fmt::Display),
                ("total_size", &shim::B(&Storage::new__2(builder.total_size(), StorageUnits::Bytes).to_string__2()) as &dyn std::fmt::Display),
            ])));
//|
//|     fmt::print(
//|         fmt::runtime(tr_ngettext(
//|             "{piece_count:L} piece, {piece_size}\n",
//|             "{piece_count:L} pieces, {piece_size} each\n",
//|             builder.piece_count())),
//|         fmt::arg("piece_count", builder.piece_count()),
//|         fmt::arg("piece_size", Memory{ builder.piece_size(), Memory::Units::Bytes }.to_string()));
    // [deviation: create.019] fmt::print(runtime) becomes bprint! with shim::fmt_runtime; `{piece_count:L}` becomes `{piece_count}` with shim::fmt_locale_int (libraries.md 5.1, known difference outside the C locale).
    bprint!(
        "{}",
        shim::B(&shim::fmt_runtime(
            tr_ngettext!(
                sv!("{piece_count} piece, {piece_size}\n"),
                sv!("{piece_count} pieces, {piece_size} each\n"),
                builder.piece_count()),
            &[
                ("piece_count", &shim::fmt_locale_int(builder.piece_count()) as &dyn std::fmt::Display),
                ("piece_size", &shim::B(&Memory::new__2(builder.piece_size() as u64, MemoryUnits::Bytes).to_string__2()) as &dyn std::fmt::Display),
            ])));
//|
//|     if (!std::empty(options.comment))
//|     {
    if !options.comment.is_empty() {
//|         builder.set_comment(options.comment);
        // SAFETY: comment is a view of argv, which lives for the whole program.
        builder.set_comment(unsafe { &*options.comment });
//|     }
    }
//|
//|     if (!std::empty(options.source))
//|     {
    if !options.source.is_empty() {
//|         builder.set_source(options.source);
        // SAFETY: source is a view of argv, which lives for the whole program.
        builder.set_source(unsafe { &*options.source });
//|     }
    }
//|
//|     builder.set_private(options.is_private);
    builder.set_private(options.is_private);
//|     builder.set_anonymize(options.anonymize);
    builder.set_anonymize(options.anonymize);
//|     builder.set_webseeds(std::move(options.webseeds));
    builder.set_webseeds(std::mem::take(&mut options.webseeds));
//|     builder.set_announce_list(std::move(options.trackers));
    builder.set_announce_list(std::mem::take(&mut options.trackers));
//|
//|     auto future = builder.make_checksums();
    let mut future = builder.make_checksums();
//|     auto last = std::optional<tr_piece_index_t>{};
    let mut last: Option<tr_piece_index_t> = None;
//|     while (future.wait_for(std::chrono::milliseconds(500)) != std::future_status::ready)
//|     {
    // [deviation: create.026] std::future::wait_for(500ms) becomes a poll of the shim AsyncFuture::is_ready in 5 ms steps for up to 500 ms, returning as soon as the future is ready (AsyncFuture has no wait_for).
    loop {
        let start = std::time::Instant::now();
        while !future.is_ready() && start.elapsed() < std::time::Duration::from_millis(500) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if future.is_ready() {
            break;
        }
//|         auto const [current, total] = builder.checksum_status();
        let (current, total) = builder.checksum_status();
//|
//|         if (!last || current != *last)
//|         {
        if last.is_none() || last != Some(current) {
//|             fmt::print("\rPiece {:d}/{:d} ...", current, total);
            // [deviation: create.020] fmt::print becomes bprint! (libraries.md 5.1).
            bprint!("\rPiece {}/{} ...", current, total);
//|             fflush(stdout);
            // SAFETY: stdout is the C runtime's stream, declared above; fflush only flushes it.
            unsafe { libc::fflush(stdout) };
//|             last = current;
            last = Some(current);
//|         }
        }
//|     }
    }
//|
//|     fmt::print(" ");
    // [deviation: create.021] fmt::print becomes bprint! (libraries.md 5.1).
    bprint!(" ");
//|
//|     if (auto error = future.get(); error)
//|     {
    {
    let error = future.get();
    if error.operator_bool() {
//|         fmt::print("ERROR: {:s} {:d}\n", error.message(), error.code());
        // [deviation: create.022] fmt::print becomes bprint! (libraries.md 5.1).
        bprint!("ERROR: {} {}\n", shim::B(error.message()), error.code());
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
    }
//|
//|     if (auto error = tr_error{}; !builder.save(options.outfile, &error))
//|     {
    {
    let mut error = tr_error::new();
    if !builder.save(&options.outfile, Some(&mut error)) {
//|         auto const errmsg = fmt::format(
//|             "Couldn't save '{path}': {error} ({error_code})",
//|             fmt::arg("path", options.outfile),
//|             fmt::arg("error", error.message()),
//|             fmt::arg("error_code", error.code()));
        // [deviation: create.023] fmt::format becomes bformat! (libraries.md 5.1).
        let errmsg = bformat!(
            "Couldn't save '{path}': {error} ({error_code})",
            path = shim::B(&options.outfile),
            error = shim::B(error.message()),
            error_code = error.code());
//|         fmt::print(stderr, "{:s}\n", errmsg);
        // [deviation: create.024] fmt::print(stderr) becomes beprint! (libraries.md 5.1).
        beprint!("{}\n", shim::B(&errmsg));
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
    }
//|
//|     fmt::print("done!\n");
    // [deviation: create.025] fmt::print becomes bprint! (libraries.md 5.1).
    bprint!("done!\n");
//|     return EXIT_SUCCESS;
    return libc::EXIT_SUCCESS;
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
