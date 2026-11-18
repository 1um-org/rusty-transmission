use crate::*;
use std::ffi::{c_char, c_int};
//@ upstream: utils/edit.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdio> // stderr
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdlib> // EXIT_FAILURE
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: #include of a C++ library; formatting is done by bprint!/beprint! (libraries.md)]
//|
//| #include <libtransmission/error.h>
use libtransmission::error::*;
//| #include <libtransmission/log.h>
use libtransmission::log::*;
//| #include <libtransmission/quark.h>
use libtransmission::quark::*;
//| #include <libtransmission/tr-getopt.h>
use libtransmission::tr_getopt::*;
//| #include <libtransmission/utils.h>
use libtransmission::utils::*;
//| #include <libtransmission/variant.h>
use libtransmission::variant::*;
//| #include <libtransmission/version.h>
use libtransmission::version::*;
use libtransmission::shim;
//|
//| namespace
// [no-equivalent: anonymous namespace; its items are module-private]
//| {
// [no-equivalent: anonymous namespace; its items are module-private]
//| char constexpr MyName[] = "transmission-edit";
const MyName: &[u8] = b"transmission-edit";
//| char constexpr Usage[] = "Usage: transmission-edit [options] torrent-file(s)";
const Usage: &std::ffi::CStr = c"Usage: transmission-edit [options] torrent-file(s)";
//|
//| struct app_options
//| {
// [no-equivalent: struct app_options; fields are declared below]
//|     std::vector<std::string_view> files;
//|     char const* add = nullptr;
//|     char const* deleteme = nullptr;
//|     std::array<char const*, 2> replace;
//|     char const* source = nullptr;
//|     bool show_version = false;
// [no-equivalent: field; see struct app_options below]
//| };
pub struct app_options {
    files: Vec<&'static [u8]>,
    // [deviation: edit.300]
    add: Option<&'static [u8]>,
    deleteme: Option<&'static [u8]>,
    replace: [Option<&'static [u8]>; 2],
    source: Option<&'static [u8]>,
    show_version: bool,
}
impl Default for app_options {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            add: None,
            deleteme: None,
            replace: [None, None],
            source: None,
            show_version: false,
        }
    }
}

// [deviation: edit.300]
/// The argument string tr_getopt returned (None for null).
fn optarg_sv(optarg: *const c_char) -> Option<&'static [u8]> {
    if optarg.is_null() {
        return None;
    }
    // SAFETY: optarg is non-null and is a NUL-terminated string inside argv, which tr_main's caller keeps alive until the process exits (the 'static of app_options.files rests on the same fact).
    Some(unsafe { shim::cstr_to_sv(optarg) })
}

// [deviation: edit.300]
/// tr_getopt with this program's Usage and Options.
fn getopt(args: &[&std::ffi::CStr], optarg: &mut *const c_char) -> i32 {
    tr_getopt_ptr(Usage.to_bytes(), args, &Options, optarg)
}

// [deviation: edit.300]
/// Borrows the variant that `find` (one of the tr_variant list/dict calls, which return a pointer) yields for `parent`; None for null.
fn child_of<'a>(parent: &'a mut tr_variant, find: impl FnOnce(&mut tr_variant) -> *mut tr_variant) -> Option<&'a mut tr_variant> {
    let child = find(&mut *parent);
    // SAFETY: a non-null result points at a variant owned by `parent` (an element of its list or a value of its dictionary), so it stays valid and unaliased while `parent` stays mutably borrowed (the returned borrow has the same lifetime).
    unsafe { child.as_mut() }
}

// [deviation: edit.300]
/// tr_variantListChild as an Option (None when there is no child at `pos`).
fn list_child(var: &mut tr_variant, pos: usize) -> Option<&mut tr_variant> {
    child_of(var, |v| tr_variantListChild(Some(v), pos))
}

// [deviation: edit.300]
/// tr_variantDictFindList as an Option (None when absent or not a list).
fn dict_find_list(var: &mut tr_variant, key: tr_quark) -> Option<&mut tr_variant> {
    child_of(var, |v| {
        let mut list: *mut tr_variant = std::ptr::null_mut();
        if tr_variantDictFindList(Some(v), key, &mut list) { list } else { std::ptr::null_mut() }
    })
}

// [deviation: edit.300]
/// tr_variantDictAddList as an Option (None when `var` is not a dictionary).
fn dict_add_list(var: &mut tr_variant, key: tr_quark, n_reserve: usize) -> Option<&mut tr_variant> {
    child_of(var, |v| tr_variantDictAddList(Some(v), key, n_reserve))
}

// [deviation: edit.300]
/// tr_variantListAddList as an Option (None when `var` is not a list).
fn list_add_list(var: &mut tr_variant, n_reserve: usize) -> Option<&mut tr_variant> {
    child_of(var, |v| tr_variantListAddList(Some(v), n_reserve))
}
//|
//| using Arg = tr_option::Arg;
type Arg = tr_option__Arg;
//| auto constexpr Options = std::array<tr_option, 6>{ {
const Options: [tr_option; 6] = [
//|     { 'a', "add", "Add a tracker's announce URL", "a", Arg::Required, "<url>" },
    tr_option { val: b'a' as i32, longName: b"add", description: b"Add a tracker's announce URL", shortName: b"a", arg: Arg::Required, argName: b"<url>" },
//|     { 'd', "delete", "Delete a tracker's announce URL", "d", Arg::Required, "<url>" },
    tr_option { val: b'd' as i32, longName: b"delete", description: b"Delete a tracker's announce URL", shortName: b"d", arg: Arg::Required, argName: b"<url>" },
//|     { 'r', "replace", "Search and replace a substring in the announce URLs", "r", Arg::Required, "<old> <new>" },
    tr_option { val: b'r' as i32, longName: b"replace", description: b"Search and replace a substring in the announce URLs", shortName: b"r", arg: Arg::Required, argName: b"<old> <new>" },
//|     { 's', "source", "Set the source", "s", Arg::Required, "<source>" },
    tr_option { val: b's' as i32, longName: b"source", description: b"Set the source", shortName: b"s", arg: Arg::Required, argName: b"<source>" },
//|     { 'V', "version", "Show version number and exit", "V", Arg::None, nullptr },
    tr_option { val: b'V' as i32, longName: b"version", description: b"Show version number and exit", shortName: b"V", arg: Arg::None, argName: b"" },
//|     { 0, nullptr, nullptr, nullptr, Arg::None, nullptr },
    tr_option { val: 0, longName: b"", description: b"", shortName: b"", arg: Arg::None, argName: b"" },
//| } };
];
//| static_assert(Options[std::size(Options) - 2].val != 0);
const _: () = assert!(Options[Options.len() - 2].val != 0);
//| } // namespace
// [no-equivalent: end of anonymous namespace]
//|
//| namespace
// [no-equivalent: anonymous namespace; its items are module-private]
//| {
// [no-equivalent: anonymous namespace; its items are module-private]
//| int parseCommandLine(app_options& opts, int argc, char const* const* argv)
//| {
fn parseCommandLine(opts: &mut app_options, args: &[&std::ffi::CStr]) -> i32 {
//|     int c;
    let mut c: i32;
//|     char const* optarg;
    let mut optarg: *const c_char = std::ptr::null();
//|
//|     while ((c = tr_getopt(Usage, argc, argv, std::data(Options), &optarg)) != TR_OPT_DONE)
//|     {
    loop {
        c = getopt(args, &mut optarg);
        // [deviation: edit.001] the while condition that assigns c becomes loop with an explicit break (see daemon.156).
        if c == TR_OPT_DONE as i32 {
            break;
        }
//|         switch (c)
//|         {
        match c {
//|         case 'a':
//|             opts.add = optarg;
//|             break;
            97 /* 'a' */ => {
                opts.add = optarg_sv(optarg);
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         case 'd':
//|             opts.deleteme = optarg;
//|             break;
            100 /* 'd' */ => {
                opts.deleteme = optarg_sv(optarg);
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         case 'r':
//|             opts.replace[0] = optarg;
//|             c = tr_getopt(Usage, argc, argv, std::data(Options), &optarg);
//|
//|             if (c != TR_OPT_UNK)
//|             {
//|                 return 1;
//|             }
//|
//|             opts.replace[1] = optarg;
//|             break;
            114 /* 'r' */ => {
                opts.replace[0] = optarg_sv(optarg);
                c = getopt(args, &mut optarg);

                if c != TR_OPT_UNK as i32 {
                    return 1;
                }

                opts.replace[1] = optarg_sv(optarg);
                // [deviation: edit.301] A14-B1: an empty `-r` needle is rejected (replaceSubstr looped forever and grew without bound)
                if opts.replace[0].is_some_and(|needle| needle.is_empty()) {
                    beprint!("ERROR: -r needs a non-empty string to replace.\n");
                    return 1;
                }
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         case 's':
//|             opts.source = optarg;
//|             break;
            115 /* 's' */ => {
                opts.source = optarg_sv(optarg);
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         case 'V':
//|             opts.show_version = true;
//|             break;
            86 /* 'V' */ => {
                opts.show_version = true;
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         case TR_OPT_UNK:
//|             opts.files.push_back(optarg);
//|             break;
            // guard arm: TR_OPT_UNK is an i8 const, so it cannot be a pattern against the i32 c (show.100).
            _ if c == TR_OPT_UNK as i32 => {
                opts.files.push(optarg_sv(optarg).unwrap_or(b""));
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         default:
//|             return 1;
//|         }
            _ => {
                return 1;
            }
        }
//|     }
    }
//|
//|     return 0;
    return 0;
//| }
}
//|
//| bool removeURL(tr_variant* metainfo, std::string_view url)
//| {
fn removeURL(metainfo: &mut tr_variant, url: &[u8]) -> bool {
//|     auto sv = std::string_view{};
    let mut sv: &[u8] = b"";
//|     tr_variant* announce_list;
    // [no-equivalent: announce_list is bound by the if-let below and looked up again after the removal]
//|     bool changed = false;
    let mut changed = false;
//|
//|     if (tr_variantDictFindStrView(metainfo, TR_KEY_announce, &sv) && url == sv)
//|     {
    if tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut sv)) && url == sv {
//|         fmt::print("\tRemoved '{:s}' from 'announce'\n", sv);
        // [deviation: edit.004] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\tRemoved '{}' from 'announce'\n", shim::B(sv));
//|         tr_variantDictRemove(metainfo, TR_KEY_announce);
        tr_variantDictRemove(Some(&mut *metainfo), TR_KEY_announce);
//|         changed = true;
        changed = true;
//|     }
    }
//|
//|     if (tr_variantDictFindList(metainfo, TR_KEY_announce_list, &announce_list))
//|     {
    if let Some(announce_list) = dict_find_list(&mut *metainfo, TR_KEY_announce_list) {
//|         tr_variant* tier;
        // [no-equivalent: tier is bound by the while-let below]
//|         int tierIndex = 0;
        let mut tierIndex: i32 = 0;
//|
//|         while ((tier = tr_variantListChild(announce_list, tierIndex)) != nullptr)
//|         {
        while let Some(tier) = list_child(&mut *announce_list, tierIndex as usize) {
//|             int nodeIndex = 0;
            let mut nodeIndex: i32 = 0;
//|             tr_variant const* node;
            // [no-equivalent: node is bound by the while-let below]
//|             while ((node = tr_variantListChild(tier, nodeIndex)) != nullptr)
//|             {
            while let Some(node) = list_child(&mut *tier, nodeIndex as usize) {
//|                 if (tr_variantGetStrView(node, &sv) && url == sv)
//|                 {
                // a fresh view per look-up: a string view borrows the variant it came from (BUG-31)
                let mut sv: &[u8] = b"";
                if tr_variantGetStrView(Some(&*node), Some(&mut sv)) && url == sv {
//|                     fmt::print("\tRemoved '{:s}' from 'announce-list' tier #{:d}\n", sv, tierIndex + 1);
                    // [deviation: edit.251] fmt::print becomes bprint! (libraries.md 5.1)
                    bprint!("\tRemoved '{}' from 'announce-list' tier #{}\n", shim::B(sv), tierIndex + 1);
//|                     tr_variantListRemove(tier, nodeIndex);
                    tr_variantListRemove(Some(&mut *tier), nodeIndex as usize);
//|                     changed = true;
                    changed = true;
//|                 }
                }
//|                 else
//|                 {
                else {
//|                     ++nodeIndex;
                    nodeIndex += 1;
//|                 }
                }
//|             }
            }
//|
//|             if (tr_variantListSize(tier) == 0)
//|             {
            if tr_variantListSize(Some(&*tier)) == 0 {
//|                 fmt::print("\tNo URLs left in tier #{:d}... removing tier\n", tierIndex + 1);
                // [deviation: edit.252] fmt::print becomes bprint! (libraries.md 5.1)
                bprint!("\tNo URLs left in tier #{}... removing tier\n", tierIndex + 1);
//|                 tr_variantListRemove(announce_list, tierIndex);
                tr_variantListRemove(Some(&mut *announce_list), tierIndex as usize);
//|             }
            }
//|             else
//|             {
            else {
//|                 ++tierIndex;
                tierIndex += 1;
//|             }
            }
//|         }
        }
//|
//|         if (tr_variantListSize(announce_list) == 0)
//|         {
        if tr_variantListSize(Some(&*announce_list)) == 0 {
//|             fmt::print("\tNo tiers left... removing announce-list\n");
            // [deviation: edit.253] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tNo tiers left... removing announce-list\n");
//|             tr_variantDictRemove(metainfo, TR_KEY_announce_list);
            tr_variantDictRemove(Some(&mut *metainfo), TR_KEY_announce_list);
//|         }
        }
//|     }
    }
//|
//|     /* if we removed the "announce" field and there's still another track left,
//|      * use it as the "announce" field */
    /* if we removed the "announce" field and there's still another track left,
     * use it as the "announce" field */
//|     if (changed && !tr_variantDictFindStrView(metainfo, TR_KEY_announce, &sv))
//|     {
    // a fresh view per look-up: a string view borrows the variant it came from (BUG-31)
    let mut sv: &[u8] = b"";
    if changed && !tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut sv)) {
//|         tr_variant* const tier = tr_variantListChild(announce_list, 0);
        // [upstream-bug: UB-edit-300]
        // [deviation: edit.270]
        // [p6-fix: UB-edit-300] announce_list may have been erased by the `-d` removal above (use-after-erase upstream), and erasing shifts other entries into its slot: look it up again (null when the key is gone).
        // The look-up yields None when metainfo has no `announce-list` key (upstream edit.cc:104 leaves announce_list uninitialised); otherwise it is a live child of metainfo even when the `-d` removal erased the announce-list entry (upstream edit.cc:159 reads the erased entry, UB-edit-300).
        let tier = dict_find_list(&mut *metainfo, TR_KEY_announce_list).and_then(|announce_list| list_child(announce_list, 0));
//|         if (tier != nullptr)
//|         {
        if let Some(tier) = tier {
//|             tr_variant const* const node = tr_variantListChild(tier, 0);
            let node = list_child(tier, 0);
            let mut sv: &[u8] = b"";
//|             if ((node != nullptr) && tr_variantGetStrView(node, &sv))
//|             {
            if node.is_some_and(|node| tr_variantGetStrView(Some(&*node), Some(&mut sv))) {
                // copy the view: it borrows metainfo, which the next line changes (BUG-31)
                let sv = sv.to_vec();
//|                 tr_variantDictAddStr(metainfo, TR_KEY_announce, sv);
                tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_announce, &sv);
//|                 fmt::print("\tAdded '{:s}' to announce\n", sv);
                // [deviation: edit.254] fmt::print becomes bprint! (libraries.md 5.1)
                bprint!("\tAdded '{}' to announce\n", shim::B(&sv));
//|             }
            }
//|         }
        }
//|     }
    }
//|
//|     return changed;
    return changed;
//| }
}
//|
//| [[nodiscard]] auto replaceSubstr(std::string_view str, std::string_view oldval, std::string_view newval)
//| {
// [no-equivalent: [[nodiscard]] attribute; the return value is used by replaceURL]
fn replaceSubstr(mut str: &[u8], oldval: &[u8], newval: &[u8]) -> Vec<u8> {
    // [deviation: edit.301] A14-B1: an empty needle matches at every position and never advances: return the input unchanged
    if oldval.is_empty() {
        return str.to_vec();
    }
//|     auto ret = std::string{};
    let mut ret: Vec<u8> = Vec::new();
//|
//|     while (!std::empty(str))
//|     {
    while !str.is_empty() {
//|         auto const pos = str.find(oldval);
        let pos = shim::sv_find(str, oldval);
//|         ret += str.substr(0, pos);
        ret.extend_from_slice(&str[..std::cmp::min(pos, str.len())]);
//|         if (pos == std::string_view::npos)
//|         {
        if pos == shim::SV_NPOS {
//|             break;
            break;
//|         }
        }
//|         ret += newval;
        ret.extend_from_slice(newval);
//|         str.remove_prefix(pos + std::size(oldval));
        str = &str[pos + oldval.len()..];
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| bool replaceURL(tr_variant* metainfo, std::string_view oldval, std::string_view newval)
//| {
fn replaceURL(metainfo: &mut tr_variant, oldval: &[u8], newval: &[u8]) -> bool {
//|     auto sv = std::string_view{};
    let mut sv: &[u8] = b"";
//|     tr_variant* announce_list;
    // [no-equivalent: announce_list is bound by the if-let below]
//|     bool changed = false;
    let mut changed = false;
//|
//|     if (tr_variantDictFindStrView(metainfo, TR_KEY_announce, &sv) && tr_strv_contains(sv, oldval))
//|     {
    if tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut sv)) && tr_strv_contains(sv, oldval) {
//|         auto const newstr = replaceSubstr(sv, oldval, newval);
        let newstr = replaceSubstr(sv, oldval, newval);
//|         fmt::print("\tReplaced in 'announce': '{:s}' --> '{:s}'\n", sv, newstr);
        // [deviation: edit.255] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\tReplaced in 'announce': '{}' --> '{}'\n", shim::B(sv), shim::B(&newstr));
//|         tr_variantDictAddStr(metainfo, TR_KEY_announce, newstr);
        tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_announce, &newstr);
//|         changed = true;
        changed = true;
//|     }
    }
//|
//|     if (tr_variantDictFindList(metainfo, TR_KEY_announce_list, &announce_list))
//|     {
    if let Some(announce_list) = dict_find_list(&mut *metainfo, TR_KEY_announce_list) {
//|         tr_variant* tier;
        // [no-equivalent: tier is bound by the while-let below]
//|         int tierCount = 0;
        let mut tierCount: i32 = 0;
//|
//|         while ((tier = tr_variantListChild(announce_list, tierCount)) != nullptr)
//|         {
        while let Some(tier) = list_child(&mut *announce_list, tierCount as usize) {
//|             tr_variant* node;
            // [no-equivalent: node is bound by the while-let below]
//|             int nodeCount = 0;
            let mut nodeCount: i32 = 0;
//|
//|             while ((node = tr_variantListChild(tier, nodeCount)) != nullptr)
//|             {
            while let Some(node) = list_child(&mut *tier, nodeCount as usize) {
//|                 if (tr_variantGetStrView(node, &sv) && tr_strv_contains(sv, oldval))
//|                 {
                // a fresh view per look-up: a string view borrows the variant it came from (BUG-31)
                let mut sv: &[u8] = b"";
                if tr_variantGetStrView(Some(&*node), Some(&mut sv)) && tr_strv_contains(sv, oldval) {
//|                     auto const newstr = replaceSubstr(sv, oldval, newval);
                    let newstr = replaceSubstr(sv, oldval, newval);
//|                     fmt::print("\tReplaced in 'announce-list' tier #{:d}: '{:s}' --> '{:s}'\n", tierCount + 1, sv, newstr);
                    // [deviation: edit.256] fmt::print becomes bprint! (libraries.md 5.1)
                    bprint!("\tReplaced in 'announce-list' tier #{}: '{}' --> '{}'\n", tierCount + 1, shim::B(sv), shim::B(&newstr));
//|                     node->clear();
                    node.clear();
//|                     *node = newstr;
                    <&[u8] as tr_variant__Val>::assign_to(&newstr[..], &mut *node);
//|                     changed = true;
                    changed = true;
//|                 }
                }
//|
//|                 ++nodeCount;
                nodeCount += 1;
//|             }
            }
//|
//|             ++tierCount;
            tierCount += 1;
//|         }
        }
//|     }
    }
//|
//|     return changed;
    return changed;
//| }
}
//|
//| [[nodiscard]] bool announce_list_has_url(tr_variant* announce_list, char const* url)
//| {
fn announce_list_has_url(announce_list: Option<&mut tr_variant>, url: &[u8]) -> bool {
    // [deviation: edit.300] a null announce_list has no children (tr_variantListChild(nullptr, ...) is nullptr), so nothing is found
    let Some(announce_list) = announce_list else {
        return false;
    };
//|     int tierCount = 0;
    let mut tierCount: i32 = 0;
//|     tr_variant* tier;
    // [no-equivalent: tier is bound by the while-let below]
//|
//|     while ((tier = tr_variantListChild(announce_list, tierCount)) != nullptr)
//|     {
    while let Some(tier) = list_child(&mut *announce_list, tierCount as usize) {
//|         int nodeCount = 0;
        let mut nodeCount: i32 = 0;
//|         tr_variant const* node;
        // [no-equivalent: node is bound by the while-let below]
//|
//|         while ((node = tr_variantListChild(tier, nodeCount)) != nullptr)
//|         {
        while let Some(node) = list_child(&mut *tier, nodeCount as usize) {
//|             if (auto sv = std::string_view{}; tr_variantGetStrView(node, &sv) && sv == url)
//|             {
            {
                let mut sv: &[u8] = b"";
                if tr_variantGetStrView(Some(&*node), Some(&mut sv)) && sv == url {
//|                 return true;
                    return true;
//|             }
                }
            }
//|
//|             ++nodeCount;
            nodeCount += 1;
//|         }
        }
//|
//|         ++tierCount;
        tierCount += 1;
//|     }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool addURL(tr_variant* metainfo, char const* url)
//| {
fn addURL(metainfo: &mut tr_variant, url: &[u8]) -> bool {
//|     auto announce = std::string_view{};
    let mut announce: &[u8] = b"";
//|     tr_variant* announce_list = nullptr;
    let mut announce_list: Option<&mut tr_variant>;
//|     bool changed = false;
    let mut changed = false;
//|     bool const had_announce = tr_variantDictFindStrView(metainfo, TR_KEY_announce, &announce);
    let had_announce = tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut announce));
    // copy the view: it borrows metainfo, which is changed below before announce is read (BUG-31)
    let announce = announce.to_vec();
//|     bool const had_announce_list = tr_variantDictFindList(metainfo, TR_KEY_announce_list, &announce_list);
    announce_list = dict_find_list(&mut *metainfo, TR_KEY_announce_list);
    let had_announce_list = announce_list.is_some();
//|
//|     if (!had_announce && !had_announce_list)
//|     {
    if !had_announce && !had_announce_list {
//|         /* this new tracker is the only one, so add it to "announce"... */
        /* this new tracker is the only one, so add it to "announce"... */
//|         fmt::print("\tAdded '{:s}' in 'announce'\n", url);
        // [deviation: edit.257] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\tAdded '{}' in 'announce'\n", shim::B(url));
//|         tr_variantDictAddStr(metainfo, TR_KEY_announce, url);
        tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_announce, url);
//|         changed = true;
        changed = true;
//|     }
    }
//|     else
//|     {
    else {
//|         if (!had_announce_list)
//|         {
        if !had_announce_list {
//|             announce_list = tr_variantDictAddList(metainfo, TR_KEY_announce_list, 2);
            announce_list = dict_add_list(&mut *metainfo, TR_KEY_announce_list, 2);
//|
//|             if (had_announce)
//|             {
            if had_announce {
//|                 /* we're moving from an 'announce' to an 'announce-list',
//|                  * so copy the old announce URL to the list */
                /* we're moving from an 'announce' to an 'announce-list',
                 * so copy the old announce URL to the list */
//|                 tr_variant* tier = tr_variantListAddList(announce_list, 1);
                let tier = announce_list.as_deref_mut().and_then(|announce_list| list_add_list(announce_list, 1));
//|                 tr_variantListAddStr(tier, announce);
                tr_variantListAddStr(tier, &announce);
//|                 changed = true;
                changed = true;
//|             }
            }
//|         }
        }
//|
//|         /* If the user-specified URL isn't in the announce list yet, add it */
        /* If the user-specified URL isn't in the announce list yet, add it */
//|         if (!announce_list_has_url(announce_list, url))
//|         {
        if !announce_list_has_url(announce_list.as_deref_mut(), url) {
//|             tr_variant* tier = tr_variantListAddList(announce_list, 1);
            let tier = announce_list.as_deref_mut().and_then(|announce_list| list_add_list(announce_list, 1));
//|             tr_variantListAddStr(tier, url);
            tr_variantListAddStr(tier, url);
//|             fmt::print("\tAdded '{:s}' to 'announce-list' tier #{:d}\n", url, tr_variantListSize(announce_list));
            // [deviation: edit.258] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tAdded '{}' to 'announce-list' tier #{}\n", shim::B(url), tr_variantListSize(announce_list.as_deref()));
//|             changed = true;
            changed = true;
//|         }
        }
//|     }
    }
//|
//|     return changed;
    return changed;
//| }
}
//|
//| bool setSource(tr_variant* metainfo, char const* source_value)
//| {
fn setSource(metainfo: &mut tr_variant, source_value: &[u8]) -> bool {
//|     auto current_source = std::string_view{};
    let mut current_source: &[u8] = b"";
//|     bool const had_source = tr_variantDictFindStrView(metainfo, TR_KEY_source, &current_source);
    let had_source = tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_source, Some(&mut current_source));
//|     bool changed = false;
    let mut changed = false;
//|
//|     if (!had_source)
//|     {
    if !had_source {
//|         fmt::print("\tAdded '{:s}' as source\n", source_value);
        // [deviation: edit.259] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\tAdded '{}' as source\n", shim::B(source_value));
//|         tr_variantDictAddStr(metainfo, TR_KEY_source, source_value);
        tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_source, source_value);
//|         changed = true;
        changed = true;
//|     }
    }
//|     else if (current_source.compare(source_value) != 0)
//|     {
    else if current_source != source_value {
//|         fmt::print("\tUpdated source: '{:s}' -> '{:s}'\n", current_source.data(), source_value);
        // [deviation: edit.002] current_source.data() prints the whole view; the view is printed as its bytes (same output for a NUL-free value).
        bprint!("\tUpdated source: '{}' -> '{}'\n", shim::B(current_source), shim::B(source_value));
//|         tr_variantDictAddStr(metainfo, TR_KEY_source, source_value);
        tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_source, source_value);
//|         changed = true;
        changed = true;
//|     }
    }
//|
//|     return changed;
    return changed;
//| }
}
//| } // namespace
// [no-equivalent: end of anonymous namespace]
//|
//| int tr_main(int argc, char* argv[])
//| {
fn tr_main(args: &[&std::ffi::CStr]) -> i32 {
//|     tr_locale_set_global("");
    tr_locale_set_global(c"");
//|
//|     int changedCount = 0;
    let mut changedCount: i32 = 0;
//|
//|     tr_logSetLevel(TR_LOG_ERROR);
    tr_logSetLevel(TR_LOG_ERROR);
//|
//|     auto options = app_options{};
    let mut options = app_options::default();
//|     if (parseCommandLine(options, argc, (char const* const*)argv) != 0)
//|     {
    if parseCommandLine(&mut options, args) != 0 {
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     if (options.show_version)
//|     {
    if options.show_version {
//|         fmt::print(stderr, "{:s} {:s}\n", MyName, LONG_VERSION_STRING);
        // [deviation: edit.260] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
//|         return EXIT_SUCCESS;
        return libc::EXIT_SUCCESS;
//|     }
    }
//|
//|     if (std::empty(options.files))
//|     {
    if options.files.is_empty() {
//|         fmt::print(stderr, "ERROR: No torrent files specified.\n");
        // [deviation: edit.261] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("ERROR: No torrent files specified.\n");
//|         tr_getopt_usage(MyName, Usage, std::data(Options));
        tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), Usage.to_bytes(), &Options);
//|         fmt::print(stderr, "\n");
        // [deviation: edit.262] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("\n");
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     if (options.add == nullptr && options.deleteme == nullptr && options.replace[0] == nullptr && options.source == nullptr)
//|     {
    if options.add.is_none() && options.deleteme.is_none() && options.replace[0].is_none() && options.source.is_none() {
//|         fmt::print(stderr, "ERROR: Must specify -a, -d, -r or -s\n");
        // [deviation: edit.263] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("ERROR: Must specify -a, -d, -r or -s\n");
//|         tr_getopt_usage(MyName, Usage, std::data(Options));
        tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), Usage.to_bytes(), &Options);
//|         fmt::print(stderr, "\n");
        // [deviation: edit.264] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("\n");
//|         return EXIT_FAILURE;
        return libc::EXIT_FAILURE;
//|     }
    }
//|
//|     auto serde = tr_variant_serde::benc();
    let mut serde = tr_variant_serde::benc();
//|     for (auto const& filename : options.files)
//|     {
    for &filename in options.files.iter() {
//|         bool changed = false;
        let mut changed = false;
//|
//|         fmt::print("{:s}\n", filename);
        // [deviation: edit.265] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("{}\n", shim::B(filename));
//|
//|         auto otop = serde.parse_file(filename);
        let otop = serde.parse_file(filename);
//|         if (!otop)
//|         {
        if otop.is_none() {
//|             fmt::print("\tError reading file: {:s}\n", serde.error_.message());
            // [deviation: edit.266] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tError reading file: {}\n", shim::B(serde.error_.message()));
//|             continue;
            continue;
//|         }
        }
//|         auto& top = *otop;
        let mut top = otop.unwrap();
//|
//|         if (options.deleteme != nullptr)
//|         {
        if let Some(deleteme) = options.deleteme {
//|             changed |= removeURL(&top, options.deleteme);
            changed |= removeURL(&mut top, deleteme);
//|         }
        }
//|
//|         if (options.add != nullptr)
//|         {
        if let Some(add) = options.add {
//|             changed = addURL(&top, options.add);
            // [upstream-bug: UB-edit-301] `changed =` overwrites the `changed |=` result of removeURL/replaceURL above; fixed in P6 (p6-fix line below).
            // [deviation: edit.271]
            // [p6-fix: UB-edit-301] `|=` keeps the removeURL/replaceURL result (upstream assigns).
            changed |= addURL(&mut top, add);
//|         }
        }
//|
//|         if (options.replace[0] != nullptr && options.replace[1] != nullptr)
//|         {
        if let [Some(oldval), Some(newval)] = options.replace {
//|             changed |= replaceURL(&top, options.replace[0], options.replace[1]);
            changed |= replaceURL(&mut top, oldval, newval);
//|         }
        }
//|
//|         if (options.source != nullptr)
//|         {
        if let Some(source) = options.source {
//|             changed = setSource(&top, options.source);
            // [upstream-bug: UB-edit-301] `changed =` overwrites the earlier result (as for addURL above); fixed in P6 (p6-fix line below).
            // [deviation: edit.272]
            // [p6-fix: UB-edit-301] `|=` keeps the earlier result (upstream assigns).
            changed |= setSource(&mut top, source);
//|         }
        }
//|
//|         if (changed)
//|         {
        if changed {
//|             ++changedCount;
            changedCount += 1;
//|             serde.to_file(top, filename);
            serde.to_file(&top, filename);
//|         }
        }
//|     }
    }
//|
//|     fmt::print("Changed {:d} files\n", changedCount);
    // [deviation: edit.267] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("Changed {} files\n", changedCount);
//|
//|     return EXIT_SUCCESS;
    return libc::EXIT_SUCCESS;
//| }
}
// Entry point: tr_main is called from `fn main` with the process arguments (daemon.rs precedent).
pub fn main() {
    let args: Vec<std::ffi::CString> = std::env::args_os().map(|arg| std::ffi::CString::new(std::os::unix::ffi::OsStringExt::into_vec(arg)).unwrap()).collect();
    let cargs: Vec<&std::ffi::CStr> = args.iter().map(|arg| arg.as_c_str()).collect();
    let code = tr_main(&cargs);
    std::process::exit(libtransmission::shim::strings::output_exit_code(code));
}
