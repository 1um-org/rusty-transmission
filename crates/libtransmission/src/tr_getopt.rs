use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/tr-getopt.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//|
//| /**
//|  * @addtogroup utils Utilities
//|  * @{
//|  */
//|
//| /** @brief Similar to optind, this is the current index into argv */
//| extern int tr_optind;
// [no-equivalent: declaration; definition in source section]
//|
//| struct tr_option
//| {
//|     enum class Arg : uint8_t
//|     {
//|         None,
//|         Optional,
//|         Required
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_option__Arg(pub u8);
impl tr_option__Arg {
    pub const None: tr_option__Arg = tr_option__Arg(0);
    pub const Optional: tr_option__Arg = tr_option__Arg(tr_option__Arg::None.0 + 1);
    pub const Required: tr_option__Arg = tr_option__Arg(tr_option__Arg::Optional.0 + 1);
}
//|
//|     [[nodiscard]] constexpr bool has_arg() const noexcept
//|     {
impl tr_option {
    pub fn has_arg(&self) -> bool {
//|         return arg >= Arg::Optional;
        return self.arg >= tr_option__Arg::Optional;
//|     }
    }
}
//|
//|     int val; /* the value to return from tr_getopt() */
// [no-equivalent: field; see struct tr_option below]
//|     char const* longName; /* --long-form */
// [no-equivalent: field; see struct tr_option below]
//|     char const* description; /* option's description for tr_getopt_usage() */
// [no-equivalent: field; see struct tr_option below]
//|     char const* shortName; /* short form */
// [no-equivalent: field; see struct tr_option below]
//|     Arg arg; /* See enum class Arg */
// [no-equivalent: field; see struct tr_option below]
//|     char const* argName; /* argument's description for tr_getopt_usage() */
// [no-equivalent: field; see struct tr_option below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_option {
    pub val: i32,
    pub longName: *const c_char,
    pub description: *const c_char,
    pub shortName: *const c_char,
    pub arg: tr_option__Arg,
    pub argName: *const c_char,
}
// Not pub: these helpers are called only with pointers that come from the public tr_getopt / tr_getopt_usage contract (NUL-terminated strings,
// a val == 0 terminated table, an argv of argc entries); the invariant is documented at each helper, not enforced by the type (review U1-3).
// P6 U1: safe views over the C-style inputs (option table, argv, C strings). Each helper holds the one `unsafe` that states the
// invariant upstream relies on; the rest of the module works on slices, `&tr_option` and `&[u8]`.
fn opt_sv(p: *const c_char) -> &'static [u8] {
    // SAFETY: p is null (read as "") or a NUL-terminated string of the option table or of argv that outlives the call, as upstream assumes.
    return unsafe { cstr_to_sv(p) };
}
fn opt_table<'a>(opts: *const tr_option) -> &'a [tr_option] {
    if opts.is_null() {
        return &[];
    }
    let mut n: usize = 0;
    // SAFETY: opts is the caller's option table, terminated by an entry with val == 0 as upstream requires; every entry up to the sentinel is valid and the table outlives the call.
    return unsafe {
        while (*opts.add(n)).val != 0 {
            n = n.wrapping_add(1);
        }
        std::slice::from_raw_parts(opts, n)
    };
}
fn argv_slice<'a>(argv: *const *const c_char, argc: i32) -> &'a [*const c_char] {
    if argv.is_null() || argc <= 0 {
        return &[];
    }
    // SAFETY: argv holds argc entries (the C main contract), valid for the duration of the call.
    return unsafe { std::slice::from_raw_parts(argv, argc as usize) };
}
fn c_printf(format: *const c_char, arg: *const c_char) {
    // SAFETY: format is a NUL-terminated format string and arg a NUL-terminated string (or unused by format), as upstream requires.
    unsafe { libc::printf(format, arg) };
}
fn optind_get() -> i32 {
    // SAFETY: tr_optind is the process-wide option index; option parsing runs on one thread and holds no other reference to it, as upstream.
    return unsafe { *tr_optind.get() };
}
fn optind_set(v: i32) {
    // SAFETY: as optind_get.
    unsafe { *tr_optind.get() = v };
}
//|
//| enum : int8_t
//| {
//|     /* all options have been processed */
//|     TR_OPT_DONE = 0,
//|     /* a syntax error was detected, such as a missing
//|      * argument for an option that requires one */
//|     TR_OPT_ERR = -1,
//|     /* an unknown option was reached */
//|     TR_OPT_UNK = -2
//| };
pub const TR_OPT_DONE: i8 = 0;
pub const TR_OPT_ERR: i8 = -1;
pub const TR_OPT_UNK: i8 = -2;
//|
//| /**
//|  * @brief similar to `getopt()`
//|  * @return `TR_GETOPT_DONE`, `TR_GETOPT_ERR`, `TR_GETOPT_UNK`, or the matching `tr_option`'s `val` field
//|  */
//| int tr_getopt(char const* usage, int argc, char const* const* argv, tr_option const* opts, char const** setme_optarg);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @brief prints the `Usage` help section to stdout */
//| void tr_getopt_usage(char const* app_name, char const* description, tr_option const* opts);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @} */

//@ upstream: libtransmission/tr-getopt.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdio>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cstdlib> /* exit() */
// [no-equivalent: already imported]
//| #include <cstring>
// [no-equivalent: already imported]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/tr-getopt.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| int tr_optind = 1;
pub static tr_optind: shim::Global<i32> = shim::Global::new(|| 1);
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| [[nodiscard]] std::string getArgName(tr_option const* opt)
//| {
fn getArgName(opt: &tr_option) -> Vec<u8> {
//|     auto const* const arg_name = opt->argName != nullptr ? opt->argName : "<args>";
    let arg_name: &[u8] = if !opt.argName.is_null() { opt_sv(opt.argName) } else { b"<args>" };
//|     switch (opt->arg)
//|     {
    match opt.arg {
//|     case tr_option::Arg::None:
        tr_option__Arg::None => {
//|         return ""s;
            return b"".to_vec();
        }
//|     case tr_option::Arg::Optional:
        tr_option__Arg::Optional => {
//|         return fmt::format("[{}]", arg_name);
            // [deviation: tr_getopt.001]
            return bformat!("[{}]", B(arg_name));
        }
//|     default: // tr_option::Arg::Required
        _ => {
//|         return arg_name;
            return arg_name.to_vec();
        }
//|     }
    }
//| }
}
//|
//| [[nodiscard]] constexpr size_t get_next_line_len(std::string_view description, size_t maxlen)
//| {
fn get_next_line_len(mut description: &[u8], maxlen: usize) -> usize {
//|     auto len = std::size(description);
    let mut len: usize = description.len();
//|     if (len > maxlen)
//|     {
    if len > maxlen {
//|         description.remove_suffix(len - maxlen);
        description = &description[..description.len().wrapping_sub(len.wrapping_sub(maxlen))];
//|         auto const pos = description.rfind(' ');
        let pos: usize = description.iter().rposition(|c| *c == b' ').unwrap_or(usize::MAX);
//|         len = pos != std::string_view::npos ? pos : maxlen;
        len = if pos != usize::MAX { pos } else { maxlen };
//|     }
    }
//|     return len;
    return len;
//| }
}
//|
//| void getopts_usage_line(tr_option const* const opt, size_t long_width, size_t short_width, size_t arg_width)
//| {
fn getopts_usage_line(opt: &tr_option, long_width: usize, short_width: usize, arg_width: usize) {
//|     auto const long_name = std::string_view{ opt->longName != nullptr ? opt->longName : "" };
    let long_name: &[u8] = opt_sv(opt.longName);
//|     auto const short_name = std::string_view{ opt->shortName != nullptr ? opt->shortName : "" };
    let short_name: &[u8] = opt_sv(opt.shortName);
//|     auto const arg = getArgName(opt);
    let arg = getArgName(opt);
//|
//|     fmt::print(
//|         " {:s}{:<{}s} {:s}{:<{}s} {:<{}s} ",
//|         std::empty(short_name) ? " "sv : "-"sv,
//|         short_name,
//|         short_width,
//|         std::empty(long_name) ? "  "sv : "--"sv,
//|         long_name,
//|         long_width,
//|         arg,
//|         arg_width);
    // [deviation: tr_getopt.002]
    bprint!(
        " {}{:<sw$} {}{:<lw$} {:<aw$} ",
        B(if short_name.is_empty() { sv!(" ") } else { sv!("-") }),
        B(short_name),
        B(if long_name.is_empty() { sv!("  ") } else { sv!("--") }),
        B(long_name),
        B(&arg),
        sw = short_width,
        lw = long_width,
        aw = arg_width
    );
//|
//|     auto const d_indent = short_width + long_width + arg_width + 7U;
    let d_indent: usize = short_width.wrapping_add(long_width).wrapping_add(arg_width).wrapping_add(7);
//|     auto const d_width = 80U - d_indent;
    let d_width: usize = 80usize.wrapping_sub(d_indent);
//|
//|     auto description = std::string_view{ opt->description };
    let mut description: &[u8] = opt_sv(opt.description);
//|     auto len = get_next_line_len(description, d_width);
    let mut len: usize = get_next_line_len(description, d_width);
//|     fmt::print("{:s}\n", description.substr(0, len));
    // [deviation: tr_getopt.003]
    bprint!("{}\n", B(&description[0..len]));
//|     description.remove_prefix(len);
    description = &description[len..];
//|     description = tr_strv_strip(description);
    description = tr_strv_strip(description);
//|
//|     auto const indent = std::string(d_indent, ' ');
    let indent: Vec<u8> = vec![b' '; d_indent];
//|     while ((len = get_next_line_len(description, d_width)) != 0)
//|     {
    { while { len = get_next_line_len(description, d_width); len != 0 } {
//|         fmt::print("{:s}{:s}\n", indent, description.substr(0, len));
        // [deviation: tr_getopt.004]
        bprint!("{}{}\n", B(&indent), B(&description[0..len]));
//|         description.remove_prefix(len);
        description = &description[len..];
//|         description = tr_strv_strip(description);
        description = tr_strv_strip(description);
//|     }
    } }
//| }
}
//|
//| void maxWidth(struct tr_option const* o, size_t& long_width, size_t& short_width, size_t& arg_width)
//| {
fn maxWidth(o: &tr_option, long_width: &mut usize, short_width: &mut usize, arg_width: &mut usize) {
//|     if (o->longName != nullptr)
//|     {
    if !o.longName.is_null() {
//|         long_width = std::max(long_width, strlen(o->longName));
        *long_width = std::cmp::max(*long_width, opt_sv(o.longName).len());
//|     }
    }
//|
//|     if (o->shortName != nullptr)
//|     {
    if !o.shortName.is_null() {
//|         short_width = std::max(short_width, strlen(o->shortName));
        *short_width = std::cmp::max(*short_width, opt_sv(o.shortName).len());
//|     }
    }
//|
//|     if (auto const arg = getArgName(o); !std::empty(arg))
//|     {
    { let arg = getArgName(o); if !arg.is_empty() {
//|         arg_width = std::max(arg_width, std::size(arg));
        *arg_width = std::cmp::max(*arg_width, arg.len());
//|     }
    } }
//| }
}
//|
//| tr_option const* findOption(tr_option const* opts, char const* str, char const** setme_arg)
//| {
fn findOption<'a>(opts: &'a [tr_option], str: *const c_char, setme_arg: Option<&mut *const c_char>) -> Option<&'a tr_option> {
    // P6 U1: str is read as a byte slice (strlen once); at() reads str[i] and yields the NUL at and past the end, as the C reads stop there.
    let sv: &[u8] = opt_sv(str);
    let at = |i: usize| -> u8 { sv.get(i).copied().unwrap_or(0) };
//|     size_t matchlen = 0;
    let mut matchlen: usize = 0;
//|     char const* arg = nullptr;
    let mut arg: *const c_char = std::ptr::null();
//|     tr_option const* match = nullptr;
    let mut r#match: Option<&tr_option> = None;
//|
//|     /* find the longest matching option */
//|     for (tr_option const* o = opts; o->val != 0; ++o)
//|     {
    { for o in opts {
//|         size_t len = o->longName != nullptr ? strlen(o->longName) : 0;
            let long_name: &[u8] = opt_sv(o.longName);
            let mut len: usize = long_name.len();
//|
//|         if (matchlen < len && str[0] == '-' && str[1] == '-' && strncmp(str + 2, o->longName, len) == 0 &&
//|             (str[len + 2] == '\0' || (o->has_arg() && str[len + 2] == '=')))
//|         {
            // strncmp(str + 2, longName, len) == 0 is the slice comparison below (longName has exactly len bytes and no NUL).
            if matchlen < len && at(0) == b'-' && at(1) == b'-' && sv.get(2..len.wrapping_add(2)) == Some(long_name) && (at(len.wrapping_add(2)) == 0 || (o.has_arg() && at(len.wrapping_add(2)) == b'=')) {
//|             matchlen = len;
                matchlen = len;
//|             match = o;
                r#match = Some(o);
//|             arg = str[len + 2] == '=' ? str + len + 3 : nullptr;
                // The offset is within the NUL-terminated argument (str[len + 2] is '=' here), so the pointer stays in bounds.
                arg = if at(len.wrapping_add(2)) == b'=' { str.wrapping_add(len.wrapping_add(3)) } else { std::ptr::null() };
//|         }
            }
//|
//|         len = o->shortName != nullptr ? strlen(o->shortName) : 0;
        let short_name: &[u8] = opt_sv(o.shortName);
        len = short_name.len();
//|
//|         if (matchlen < len && str[0] == '-' && strncmp(str + 1, o->shortName, len) == 0 &&
//|             (str[len + 1] == '\0' || o->has_arg()))
//|         {
            // strncmp(str + 1, shortName, len) == 0 is the slice comparison below (shortName has exactly len bytes and no NUL).
            if matchlen < len && at(0) == b'-' && sv.get(1..len.wrapping_add(1)) == Some(short_name) && (at(len.wrapping_add(1)) == 0 || o.has_arg()) {
//|             matchlen = len;
                matchlen = len;
//|             match = o;
                r#match = Some(o);
//|
//|             switch (str[len + 1])
//|             {
                match at(len.wrapping_add(1)) {
//|             case '\0':
                    b'\0' => {
//|                 arg = nullptr;
                        arg = std::ptr::null();
//|                 break;
                        // [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|             case '=':
                    b'=' => {
//|                 arg = str + len + 2;
                        // The offset is within the NUL-terminated argument (str[len + 1] is '=').
                        arg = str.wrapping_add(len.wrapping_add(2));
//|                 break;
                        // [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|             default:
                    _ => {
//|                 arg = str + len + 1;
                        // The offset is within the NUL-terminated argument (str[len + 1] is a character before the NUL).
                        arg = str.wrapping_add(len.wrapping_add(1));
//|                 break;
                        // [no-equivalent: trailing break; the match arm ends the case]
                    }
//|             }
                }
//|         }
            }
//|     }
    } }
//|
//|     if (setme_arg != nullptr)
//|     {
    if let Some(setme_arg) = setme_arg {
//|         *setme_arg = arg;
        *setme_arg = arg;
//|     }
    }
//|
//|     return match;
    return r#match;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_getopt_usage(char const* app_name, char const* description, struct tr_option const* opts)
//| {
pub fn tr_getopt_usage(app_name: *const c_char, mut description: *const c_char, opts: *const tr_option) {
//|     auto long_width = size_t{ 0 };
    let mut long_width: usize = 0;
//|     auto short_width = size_t{ 0 };
    let mut short_width: usize = 0;
//|     auto arg_width = size_t{ 0 };
    let mut arg_width: usize = 0;
//|
//|     for (tr_option const* o = opts; o->val != 0; ++o)
//|     {
    { for o in opt_table(opts) {
//|         maxWidth(o, long_width, short_width, arg_width);
            maxWidth(o, &mut long_width, &mut short_width, &mut arg_width);
//|     }
    } }
//|
//|     auto const help = tr_option{ -1, "help", "Display this help page and exit", "h", tr_option::Arg::None, nullptr };
    let help = tr_option { val: -1, longName: c"help".as_ptr(), description: c"Display this help page and exit".as_ptr(), shortName: c"h".as_ptr(), arg: tr_option__Arg::None, argName: std::ptr::null() };
//|     maxWidth(&help, long_width, short_width, arg_width);
    maxWidth(&help, &mut long_width, &mut short_width, &mut arg_width);
//|
//|     if (description == nullptr)
//|     {
    if description.is_null() {
//|         description = "Usage: %s [options]";
        description = c"Usage: %s [options]".as_ptr();
//|     }
    }
//|
//|     printf(description, app_name);
    c_printf(description, app_name);
//|     printf("\n\nOptions:\n");
    c_printf(c"\n\nOptions:\n".as_ptr(), std::ptr::null());
//|     getopts_usage_line(&help, long_width, short_width, arg_width);
    getopts_usage_line(&help, long_width, short_width, arg_width);
//|
//|     for (tr_option const* o = opts; o->val != 0; ++o)
//|     {
    { for o in opt_table(opts) {
//|         getopts_usage_line(o, long_width, short_width, arg_width);
            getopts_usage_line(o, long_width, short_width, arg_width);
//|     }
        } }
//| }
}
//|
//| int tr_getopt(char const* usage, int argc, char const* const* argv, tr_option const* opts, char const** setme_optarg)
//| {
pub fn tr_getopt(usage: *const c_char, argc: i32, argv: *const *const c_char, opts: *const tr_option, setme_optarg: &mut *const c_char) -> i32 {
    // P6 U1: argv and the option table are read through slices (see the helpers above).
    let args: &[*const c_char] = argv_slice(argv, argc);
    let table: &[tr_option] = opt_table(opts);
//|     char const* arg = nullptr;
    let mut arg: *const c_char = std::ptr::null();
//|     tr_option const* o = nullptr;
    let mut o: Option<&tr_option> = None;
//|
//|     *setme_optarg = nullptr;
    *setme_optarg = std::ptr::null();
    // P6 U1 (review U1-2): a null argv (or one that cannot hold argc entries) is read as "no arguments" instead of panicking on args[i].
    if args.len() < argc.max(0) as usize {
        return TR_OPT_DONE as i32;
    }
//|
//|     /* handle the builtin 'help' option */
//|     for (int i = 1; i < argc; ++i)
//|     {
    { let mut i: i32 = 1;
        while i < argc {
//|         if (strcmp(argv[i], "-h") == 0 || strcmp(argv[i], "--help") == 0)
//|         {
            // strcmp(...) == 0 is equality of the two NUL-terminated strings; i < argc, so args[i] exists.
            if opt_sv(args[i as usize]) == b"-h" || opt_sv(args[i as usize]) == b"--help" {
//|             tr_getopt_usage(argv[0], usage, opts);
                // argv[0] exists because argc > i >= 1.
                tr_getopt_usage(args[0], usage, opts);
//|             exit(0);
                // std::process::exit calls libc exit(), as upstream (and also flushes Rust's stdout).
                std::process::exit(0);
//|         }
            }
//|     }
            i += 1;
        } }
//|
//|     /* out of options? */
//|     if (argc == 1 || tr_optind >= argc)
//|     {
    if argc == 1 || optind_get() >= argc {
//|         return TR_OPT_DONE;
        return TR_OPT_DONE as i32;
//|     }
    }
//|
//|     o = findOption(opts, argv[tr_optind], &arg);
    // tr_optind is below argc here, so it indexes argv.
    o = findOption(table, args[optind_get() as usize], Some(&mut arg));
//|
//|     if (o == nullptr)
//|     {
    let Some(o) = o else {
//|         /* let the user know we got an unknown option... */
//|         *setme_optarg = argv[tr_optind++];
        // tr_optind indexes argv (below argc, as upstream).
        let __arg = {
            let __old = optind_get();
            optind_set(__old + 1);
            args[__old as usize]
        };
        *setme_optarg = __arg;
//|         return TR_OPT_UNK;
        return TR_OPT_UNK as i32;
//|     }
    };
//|
//|     if (!o->has_arg())
//|     {
    if !o.has_arg() {
//|         /* no argument needed for this option, so we're done */
//|         if (arg != nullptr)
//|         {
        if !arg.is_null() {
//|             return TR_OPT_ERR;
            return TR_OPT_ERR as i32;
//|         }
        }
//|
//|         ++tr_optind;
        optind_set(optind_get() + 1);
//|         return o->val;
        return o.val;
//|     }
    }
//|
//|     ++tr_optind;
    optind_set(optind_get() + 1);
//|
//|     /* option allows an argument, and it was embedded in this string */
//|     if (arg != nullptr)
//|     {
    if !arg.is_null() {
//|         *setme_optarg = arg;
        *setme_optarg = arg;
//|         return o->val;
        return o.val;
//|     }
    }
//|
//|     if (tr_optind >= argc || findOption(opts, argv[tr_optind], nullptr) != nullptr)
//|     {
    // argv is indexed only when tr_optind < argc (the || short-circuits).
    if optind_get() >= argc || findOption(table, args[optind_get() as usize], None).is_some() {
//|         /* throw an error if the option needed an argument but didn't get one */
//|         if (o->arg == tr_option::Arg::Required)
//|         {
        if o.arg == tr_option__Arg::Required {
//|             return TR_OPT_ERR;
            return TR_OPT_ERR as i32;
//|         }
        }
//|
//|         return o->val;
        return o.val;
//|     }
    }
//|
//|     *setme_optarg = argv[tr_optind++];
    // tr_optind indexes argv (below argc, as upstream).
    let __arg = {
        let __old = optind_get();
        optind_set(__old + 1);
        args[__old as usize]
    };
    *setme_optarg = __arg;
//|     return o->val;
    return o.val;
//| }
}
