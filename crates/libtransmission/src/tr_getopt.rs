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
// [no-equivalent: #include of C++ standard library]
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
    let arg_name: *const c_char = if !opt.argName.is_null() { opt.argName } else { c"<args>".as_ptr() };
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
            // SAFETY: arg_name is the argName of the option table, or the literal default; both are NUL-terminated.
            return bformat!("[{}]", B(unsafe { cstr_to_sv(arg_name) }));
        }
//|     default: // tr_option::Arg::Required
        _ => {
//|         return arg_name;
            // SAFETY: arg_name is NUL-terminated (see above), as upstream assumes.
            return unsafe { cstr_to_sv(arg_name) }.to_vec();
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
        // [gap: stl remove_suffix]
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
    // SAFETY: longName, when non-null, is a NUL-terminated option name; the empty literal is NUL-terminated.
    let long_name: &[u8] = unsafe { cstr_to_sv(if !opt.longName.is_null() { opt.longName } else { c"".as_ptr() }) };
//|     auto const short_name = std::string_view{ opt->shortName != nullptr ? opt->shortName : "" };
    // SAFETY: shortName, when non-null, is a NUL-terminated option name; the empty literal is NUL-terminated.
    let short_name: &[u8] = unsafe { cstr_to_sv(if !opt.shortName.is_null() { opt.shortName } else { c"".as_ptr() }) };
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
    // SAFETY: description is a NUL-terminated string in the option table, as upstream assumes.
    let mut description: &[u8] = unsafe { cstr_to_sv(opt.description) };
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
    // [gap: stl std::string(count, ch)]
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
        // SAFETY: longName is non-null (checked above) and NUL-terminated.
        *long_width = std::cmp::max(*long_width, unsafe { libc::strlen(o.longName) });
//|     }
    }
//|
//|     if (o->shortName != nullptr)
//|     {
    if !o.shortName.is_null() {
//|         short_width = std::max(short_width, strlen(o->shortName));
        // SAFETY: shortName is non-null (checked above) and NUL-terminated.
        *short_width = std::cmp::max(*short_width, unsafe { libc::strlen(o.shortName) });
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
fn findOption(opts: *const tr_option, str: *const c_char, setme_arg: Option<&mut *const c_char>) -> *const tr_option {
//|     size_t matchlen = 0;
    let mut matchlen: usize = 0;
//|     char const* arg = nullptr;
    let mut arg: *const c_char = std::ptr::null();
//|     tr_option const* match = nullptr;
    let mut r#match: *const tr_option = std::ptr::null();
//|
//|     /* find the longest matching option */
//|     for (tr_option const* o = opts; o->val != 0; ++o)
//|     {
    { let mut o: *const tr_option = opts;
        // SAFETY: o walks the option table up to its val == 0 sentinel, as upstream does.
        while unsafe { (*o).val != 0 } {
//|         size_t len = o->longName != nullptr ? strlen(o->longName) : 0;
            // SAFETY: o is a valid table entry; longName, when non-null, is a NUL-terminated option name.
            let mut len: usize = if unsafe { !(*o).longName.is_null() } { unsafe { libc::strlen((*o).longName) } } else { 0 };
//|
//|         if (matchlen < len && str[0] == '-' && str[1] == '-' && strncmp(str + 2, o->longName, len) == 0 &&
//|             (str[len + 2] == '\0' || (o->has_arg() && str[len + 2] == '=')))
//|         {
            // SAFETY: str is a NUL-terminated argument and every index below stops at its NUL, as in upstream; o is a valid table entry.
            if matchlen < len && unsafe { *str.add(0) == b'-' as c_char && *str.add(1) == b'-' as c_char && libc::strncmp(str.add(2), (*o).longName, len) == 0 && (*str.add(len.wrapping_add(2)) == 0 || ((*o).has_arg() && *str.add(len.wrapping_add(2)) == b'=' as c_char)) } {
//|             matchlen = len;
                matchlen = len;
//|             match = o;
                r#match = o;
//|             arg = str[len + 2] == '=' ? str + len + 3 : nullptr;
                // SAFETY: the index is within the NUL-terminated argument, as above.
                arg = if unsafe { *str.add(len.wrapping_add(2)) == b'=' as c_char } { unsafe { str.add(len.wrapping_add(3)) } } else { std::ptr::null() };
//|         }
            }
//|
//|         len = o->shortName != nullptr ? strlen(o->shortName) : 0;
        // SAFETY: o is a valid table entry; shortName, when non-null, is a NUL-terminated option name.
        len = if unsafe { !(*o).shortName.is_null() } { unsafe { libc::strlen((*o).shortName) } } else { 0 };
//|
//|         if (matchlen < len && str[0] == '-' && strncmp(str + 1, o->shortName, len) == 0 &&
//|             (str[len + 1] == '\0' || o->has_arg()))
//|         {
            // SAFETY: str is a NUL-terminated argument and every index below stops at its NUL, as in upstream; o is a valid table entry.
            if matchlen < len && unsafe { *str.add(0) == b'-' as c_char && libc::strncmp(str.add(1), (*o).shortName, len) == 0 && (*str.add(len.wrapping_add(1)) == 0 || (*o).has_arg()) } {
//|             matchlen = len;
                matchlen = len;
//|             match = o;
                r#match = o;
//|
//|             switch (str[len + 1])
//|             {
                // SAFETY: the index is within the NUL-terminated argument, as above.
                match (unsafe { *str.add(len.wrapping_add(1)) }) as u8 {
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
                        // SAFETY: the index is within the NUL-terminated argument, as above.
                        arg = unsafe { str.add(len.wrapping_add(2)) };
//|                 break;
                        // [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|             default:
                    _ => {
//|                 arg = str + len + 1;
                        // SAFETY: the index is within the NUL-terminated argument, as above.
                        arg = unsafe { str.add(len.wrapping_add(1)) };
//|                 break;
                        // [no-equivalent: trailing break; the match arm ends the case]
                    }
//|             }
                }
//|         }
            }
//|     }
        // SAFETY: o stays within the sentinel-terminated option table.
        o = unsafe { o.add(1) };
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
    { let mut o: *const tr_option = opts;
        // SAFETY: o walks the option table up to its val == 0 sentinel, as upstream does.
        while unsafe { (*o).val != 0 } {
//|         maxWidth(o, long_width, short_width, arg_width);
            // SAFETY: o is a valid table entry (checked by the loop condition).
            maxWidth(unsafe { &*o }, &mut long_width, &mut short_width, &mut arg_width);
//|     }
        // SAFETY: o stays within the sentinel-terminated option table.
        o = unsafe { o.add(1) };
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
    // SAFETY: description is a NUL-terminated format string and app_name a NUL-terminated string, as upstream requires.
    unsafe { libc::printf(description, app_name) };
//|     printf("\n\nOptions:\n");
    // SAFETY: the literal is NUL-terminated.
    unsafe { libc::printf(c"\n\nOptions:\n".as_ptr()) };
//|     getopts_usage_line(&help, long_width, short_width, arg_width);
    getopts_usage_line(&help, long_width, short_width, arg_width);
//|
//|     for (tr_option const* o = opts; o->val != 0; ++o)
//|     {
    { let mut o: *const tr_option = opts;
        // SAFETY: o walks the option table up to its val == 0 sentinel, as upstream does.
        while unsafe { (*o).val != 0 } {
//|         getopts_usage_line(o, long_width, short_width, arg_width);
            // SAFETY: o is a valid table entry (checked by the loop condition).
            getopts_usage_line(unsafe { &*o }, long_width, short_width, arg_width);
//|     }
            // SAFETY: o stays within the sentinel-terminated option table.
            o = unsafe { o.add(1) };
        } }
//| }
}
//|
//| int tr_getopt(char const* usage, int argc, char const* const* argv, tr_option const* opts, char const** setme_optarg)
//| {
pub fn tr_getopt(usage: *const c_char, argc: i32, argv: *const *const c_char, opts: *const tr_option, setme_optarg: &mut *const c_char) -> i32 {
//|     char const* arg = nullptr;
    let mut arg: *const c_char = std::ptr::null();
//|     tr_option const* o = nullptr;
    let mut o: *const tr_option = std::ptr::null();
//|
//|     *setme_optarg = nullptr;
    // SAFETY: setme_optarg is the caller's output slot, as upstream requires.
    unsafe { *setme_optarg = std::ptr::null() };
//|
//|     /* handle the builtin 'help' option */
//|     for (int i = 1; i < argc; ++i)
//|     {
    { let mut i: i32 = 1;
        while i < argc {
//|         if (strcmp(argv[i], "-h") == 0 || strcmp(argv[i], "--help") == 0)
//|         {
            // SAFETY: argv holds argc entries, i < argc, and every entry is NUL-terminated.
            if unsafe { libc::strcmp(*argv.add(i as usize), c"-h".as_ptr()) == 0 || libc::strcmp(*argv.add(i as usize), c"--help".as_ptr()) == 0 } {
//|             tr_getopt_usage(argv[0], usage, opts);
                // SAFETY: argv[0] exists because argc > i >= 1.
                tr_getopt_usage(unsafe { *argv.add(0) }, usage, opts);
//|             exit(0);
                // SAFETY: exit() never returns, as upstream.
                unsafe { libc::exit(0) };
//|         }
            }
//|     }
            i += 1;
        } }
//|
//|     /* out of options? */
//|     if (argc == 1 || tr_optind >= argc)
//|     {
    // SAFETY: tr_optind is the process-wide option index, as upstream uses it.
    if argc == 1 || unsafe { *tr_optind.get() } >= argc {
//|         return TR_OPT_DONE;
        return TR_OPT_DONE as i32;
//|     }
    }
//|
//|     o = findOption(opts, argv[tr_optind], &arg);
    // SAFETY: tr_optind is below argc here, so it indexes argv; the option table is valid.
    o = findOption(opts, unsafe { *argv.add(*tr_optind.get() as usize) }, Some(&mut arg));
//|
//|     if (o == nullptr)
//|     {
    if o.is_null() {
//|         /* let the user know we got an unknown option... */
//|         *setme_optarg = argv[tr_optind++];
        // SAFETY: tr_optind indexes argv (below argc, as upstream), and setme_optarg is the caller's output slot.
        unsafe {
            let __old = *tr_optind.get();
            *tr_optind.get() += 1;
            *setme_optarg = *argv.add(__old as usize);
        }
//|         return TR_OPT_UNK;
        return TR_OPT_UNK as i32;
//|     }
    }
//|
//|     if (!o->has_arg())
//|     {
    // SAFETY: o is a valid table entry (non-null, checked above).
    if !unsafe { (*o).has_arg() } {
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
        // SAFETY: tr_optind is the process-wide option index.
        unsafe { *tr_optind.get() += 1 };
//|         return o->val;
        // SAFETY: o is a valid table entry.
        return unsafe { (*o).val };
//|     }
    }
//|
//|     ++tr_optind;
    // SAFETY: tr_optind is the process-wide option index.
    unsafe { *tr_optind.get() += 1 };
//|
//|     /* option allows an argument, and it was embedded in this string */
//|     if (arg != nullptr)
//|     {
    if !arg.is_null() {
//|         *setme_optarg = arg;
        // SAFETY: setme_optarg is the caller's output slot, as upstream requires.
        unsafe { *setme_optarg = arg };
//|         return o->val;
        // SAFETY: o is a valid table entry.
        return unsafe { (*o).val };
//|     }
    }
//|
//|     if (tr_optind >= argc || findOption(opts, argv[tr_optind], nullptr) != nullptr)
//|     {
    // SAFETY: tr_optind is the process-wide option index; argv is indexed only when tr_optind < argc, and o and opts are valid.
    if unsafe { *tr_optind.get() >= argc || !findOption(opts, *argv.add(*tr_optind.get() as usize), None).is_null() } {
//|         /* throw an error if the option needed an argument but didn't get one */
//|         if (o->arg == tr_option::Arg::Required)
//|         {
        if unsafe { (*o).arg } == tr_option__Arg::Required {
//|             return TR_OPT_ERR;
            return TR_OPT_ERR as i32;
//|         }
        }
//|
//|         return o->val;
        // SAFETY: o is a valid table entry.
        return unsafe { (*o).val };
//|     }
    }
//|
//|     *setme_optarg = argv[tr_optind++];
    // SAFETY: tr_optind indexes argv (below argc, as upstream), and setme_optarg is the caller's output slot.
    unsafe {
        let __old = *tr_optind.get();
        *tr_optind.get() += 1;
        *setme_optarg = *argv.add(__old as usize);
    }
//|     return o->val;
    // SAFETY: o is a valid table entry.
    return unsafe { (*o).val };
//| }
}
