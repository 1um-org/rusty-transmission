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
    add: *const c_char,
    deleteme: *const c_char,
    replace: [*const c_char; 2],
    source: *const c_char,
    show_version: bool,
}
impl Default for app_options {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            add: std::ptr::null(),
            deleteme: std::ptr::null(),
            replace: [std::ptr::null(), std::ptr::null()],
            source: std::ptr::null(),
            show_version: false,
        }
    }
}
//|
//| using Arg = tr_option::Arg;
type Arg = tr_option__Arg;
//| auto constexpr Options = std::array<tr_option, 6>{ {
const Options: [tr_option; 6] = [
//|     { 'a', "add", "Add a tracker's announce URL", "a", Arg::Required, "<url>" },
    tr_option { val: b'a' as i32, longName: c"add".as_ptr(), description: c"Add a tracker's announce URL".as_ptr(), shortName: c"a".as_ptr(), arg: Arg::Required, argName: c"<url>".as_ptr() },
//|     { 'd', "delete", "Delete a tracker's announce URL", "d", Arg::Required, "<url>" },
    tr_option { val: b'd' as i32, longName: c"delete".as_ptr(), description: c"Delete a tracker's announce URL".as_ptr(), shortName: c"d".as_ptr(), arg: Arg::Required, argName: c"<url>".as_ptr() },
//|     { 'r', "replace", "Search and replace a substring in the announce URLs", "r", Arg::Required, "<old> <new>" },
    tr_option { val: b'r' as i32, longName: c"replace".as_ptr(), description: c"Search and replace a substring in the announce URLs".as_ptr(), shortName: c"r".as_ptr(), arg: Arg::Required, argName: c"<old> <new>".as_ptr() },
//|     { 's', "source", "Set the source", "s", Arg::Required, "<source>" },
    tr_option { val: b's' as i32, longName: c"source".as_ptr(), description: c"Set the source".as_ptr(), shortName: c"s".as_ptr(), arg: Arg::Required, argName: c"<source>".as_ptr() },
//|     { 'V', "version", "Show version number and exit", "V", Arg::None, nullptr },
    tr_option { val: b'V' as i32, longName: c"version".as_ptr(), description: c"Show version number and exit".as_ptr(), shortName: c"V".as_ptr(), arg: Arg::None, argName: std::ptr::null() },
//|     { 0, nullptr, nullptr, nullptr, Arg::None, nullptr },
    tr_option { val: 0, longName: std::ptr::null(), description: std::ptr::null(), shortName: std::ptr::null(), arg: Arg::None, argName: std::ptr::null() },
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
fn parseCommandLine(opts: &mut app_options, argc: i32, argv: *const *const c_char) -> i32 {
//|     int c;
    let mut c: i32;
//|     char const* optarg;
    let mut optarg: *const c_char = std::ptr::null();
//|
//|     while ((c = tr_getopt(Usage, argc, argv, std::data(Options), &optarg)) != TR_OPT_DONE)
//|     {
    loop {
        // SAFETY: Usage and Options are constants that outlive the call; argv comes from tr_main and tr_getopt only reads it.
        c = unsafe { tr_getopt(Usage.as_ptr(), argc, argv, Options.as_ptr(), &mut optarg) };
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
                opts.add = optarg;
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         case 'd':
//|             opts.deleteme = optarg;
//|             break;
            100 /* 'd' */ => {
                opts.deleteme = optarg;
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
                opts.replace[0] = optarg;
                // SAFETY: as above; Usage and Options are constants and argv is only read.
                c = unsafe { tr_getopt(Usage.as_ptr(), argc, argv, Options.as_ptr(), &mut optarg) };

                if c != TR_OPT_UNK as i32 {
                    return 1;
                }

                opts.replace[1] = optarg;
// [no-equivalent: switch break; the match arm ends here]
            }
//|
//|         case 's':
//|             opts.source = optarg;
//|             break;
            115 /* 's' */ => {
                opts.source = optarg;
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
                // SAFETY: optarg is the argv string tr_getopt returned for this call; argv outlives the call.
                opts.files.push(unsafe { shim::cstr_to_sv(optarg) });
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
    let mut announce_list: *mut tr_variant = std::ptr::null_mut();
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
    if tr_variantDictFindList(Some(&mut *metainfo), TR_KEY_announce_list, &mut announce_list) {
//|         tr_variant* tier;
        let mut tier: *mut tr_variant;
//|         int tierIndex = 0;
        let mut tierIndex: i32 = 0;
//|
//|         while ((tier = tr_variantListChild(announce_list, tierIndex)) != nullptr)
//|         {
        while {
            // SAFETY: announce_list is a live child of metainfo, borrowed mutably only here.
            tier = unsafe { tr_variantListChild(Some(&mut *announce_list), tierIndex as usize) };
            !tier.is_null()
        } {
//|             int nodeIndex = 0;
            let mut nodeIndex: i32 = 0;
//|             tr_variant const* node;
            let mut node: *const tr_variant;
//|             while ((node = tr_variantListChild(tier, nodeIndex)) != nullptr)
//|             {
            while {
                // SAFETY: tier is a live child of announce_list; the list is not re-entered during this walk.
                node = unsafe { tr_variantListChild(Some(&mut *tier), nodeIndex as usize) };
                !node.is_null()
            } {
//|                 if (tr_variantGetStrView(node, &sv) && url == sv)
//|                 {
                // SAFETY: node is a live element of the announce-list tier owned by metainfo; no other reference to it exists in this function.
                if unsafe { tr_variantGetStrView(Some(&*node), Some(&mut sv)) } && url == sv {
//|                     fmt::print("\tRemoved '{:s}' from 'announce-list' tier #{:d}\n", sv, tierIndex + 1);
                    // [deviation: edit.251] fmt::print becomes bprint! (libraries.md 5.1)
                    bprint!("\tRemoved '{}' from 'announce-list' tier #{}\n", shim::B(sv), tierIndex + 1);
//|                     tr_variantListRemove(tier, nodeIndex);
                    // SAFETY: tier is a live child of announce_list; removing the node at nodeIndex ends this iteration's use of node.
                    unsafe { tr_variantListRemove(Some(&mut *tier), nodeIndex as usize) };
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
            // SAFETY: tier is a live child of announce_list.
            if unsafe { tr_variantListSize(Some(&*tier)) } == 0 {
//|                 fmt::print("\tNo URLs left in tier #{:d}... removing tier\n", tierIndex + 1);
                // [deviation: edit.252] fmt::print becomes bprint! (libraries.md 5.1)
                bprint!("\tNo URLs left in tier #{}... removing tier\n", tierIndex + 1);
//|                 tr_variantListRemove(announce_list, tierIndex);
                // SAFETY: announce_list is live and borrowed mutably only here.
                unsafe { tr_variantListRemove(Some(&mut *announce_list), tierIndex as usize) };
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
        // SAFETY: announce_list is a live child of metainfo.
        if unsafe { tr_variantListSize(Some(&*announce_list)) } == 0 {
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
    if changed && !tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut sv)) {
//|         tr_variant* const tier = tr_variantListChild(announce_list, 0);
        // [upstream-bug: UB-edit-300]
        // [deviation: edit.270]
        // [p6-fix: UB-edit-300] announce_list may have been erased by the `-d` removal above (use-after-erase upstream), and erasing shifts other entries into its slot: look it up again (null when the key is gone).
        announce_list = std::ptr::null_mut();
        tr_variantDictFindList(Some(&mut *metainfo), TR_KEY_announce_list, &mut announce_list);
        // SAFETY: announce_list is null when metainfo has no `announce-list` key (the translation initialises it to null; upstream edit.cc:104 leaves it uninitialised), and `as_mut()` maps null to None, which tr_variantListChild turns into a null result. Otherwise announce_list was just looked up again in metainfo (p6-fix above), so it is a live child of metainfo even when the `-d` removal erased the announce-list entry (upstream edit.cc:159 reads the erased entry, UB-edit-300).
        let tier: *mut tr_variant = unsafe { tr_variantListChild(announce_list.as_mut(), 0) };
//|         if (tier != nullptr)
//|         {
        if !tier.is_null() {
//|             tr_variant const* const node = tr_variantListChild(tier, 0);
            // SAFETY: tier is a live child of announce_list.
            let node: *const tr_variant = unsafe { tr_variantListChild(Some(&mut *tier), 0) };
//|             if ((node != nullptr) && tr_variantGetStrView(node, &sv))
//|             {
            // SAFETY: node was checked non-null above and points at a live variant owned by metainfo.
            if !node.is_null() && unsafe { tr_variantGetStrView(Some(&*node), Some(&mut sv)) } {
//|                 tr_variantDictAddStr(metainfo, TR_KEY_announce, sv);
                tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_announce, sv);
//|                 fmt::print("\tAdded '{:s}' to announce\n", sv);
                // [deviation: edit.254] fmt::print becomes bprint! (libraries.md 5.1)
                bprint!("\tAdded '{}' to announce\n", shim::B(sv));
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
    let mut announce_list: *mut tr_variant = std::ptr::null_mut();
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
    if tr_variantDictFindList(Some(&mut *metainfo), TR_KEY_announce_list, &mut announce_list) {
//|         tr_variant* tier;
        let mut tier: *mut tr_variant;
//|         int tierCount = 0;
        let mut tierCount: i32 = 0;
//|
//|         while ((tier = tr_variantListChild(announce_list, tierCount)) != nullptr)
//|         {
        while {
            // SAFETY: announce_list is a live child of metainfo, borrowed mutably only here.
            tier = unsafe { tr_variantListChild(Some(&mut *announce_list), tierCount as usize) };
            !tier.is_null()
        } {
//|             tr_variant* node;
            let mut node: *mut tr_variant;
//|             int nodeCount = 0;
            let mut nodeCount: i32 = 0;
//|
//|             while ((node = tr_variantListChild(tier, nodeCount)) != nullptr)
//|             {
            while {
                // SAFETY: tier is a live child of announce_list.
                node = unsafe { tr_variantListChild(Some(&mut *tier), nodeCount as usize) };
                !node.is_null()
            } {
//|                 if (tr_variantGetStrView(node, &sv) && tr_strv_contains(sv, oldval))
//|                 {
                // SAFETY: node is a live element of the announce-list tier owned by metainfo; no other reference to it exists in this function.
                if unsafe { tr_variantGetStrView(Some(&*node), Some(&mut sv)) } && tr_strv_contains(sv, oldval) {
//|                     auto const newstr = replaceSubstr(sv, oldval, newval);
                    let newstr = replaceSubstr(sv, oldval, newval);
//|                     fmt::print("\tReplaced in 'announce-list' tier #{:d}: '{:s}' --> '{:s}'\n", tierCount + 1, sv, newstr);
                    // [deviation: edit.256] fmt::print becomes bprint! (libraries.md 5.1)
                    bprint!("\tReplaced in 'announce-list' tier #{}: '{}' --> '{}'\n", tierCount + 1, shim::B(sv), shim::B(&newstr));
//|                     node->clear();
                    // SAFETY: node is a live child of tier, which is a live child of announce_list; only this node is written.
                    unsafe { (*node).clear() };
//|                     *node = newstr;
                    // SAFETY: as above; node was cleared two lines above (after the comment line).
                    unsafe { <&[u8] as tr_variant__Val>::assign_to(&newstr[..], &mut *node) };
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
fn announce_list_has_url(announce_list: *mut tr_variant, url: &[u8]) -> bool {
//|     int tierCount = 0;
    let mut tierCount: i32 = 0;
//|     tr_variant* tier;
    let mut tier: *mut tr_variant;
//|
//|     while ((tier = tr_variantListChild(announce_list, tierCount)) != nullptr)
//|     {
    while {
        // SAFETY: announce_list is live for the whole call.
        tier = unsafe { tr_variantListChild(Some(&mut *announce_list), tierCount as usize) };
        !tier.is_null()
    } {
//|         int nodeCount = 0;
        let mut nodeCount: i32 = 0;
//|         tr_variant const* node;
        let mut node: *const tr_variant;
//|
//|         while ((node = tr_variantListChild(tier, nodeCount)) != nullptr)
//|         {
        while {
            // SAFETY: tier is a live child of announce_list.
            node = unsafe { tr_variantListChild(Some(&mut *tier), nodeCount as usize) };
            !node.is_null()
        } {
//|             if (auto sv = std::string_view{}; tr_variantGetStrView(node, &sv) && sv == url)
//|             {
            {
                let mut sv: &[u8] = b"";
                // SAFETY: node is a live element of the announce-list tier owned by metainfo; no other reference to it exists in this function.
                if unsafe { tr_variantGetStrView(Some(&*node), Some(&mut sv)) } && sv == url {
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
    let mut announce_list: *mut tr_variant = std::ptr::null_mut();
//|     bool changed = false;
    let mut changed = false;
//|     bool const had_announce = tr_variantDictFindStrView(metainfo, TR_KEY_announce, &announce);
    let had_announce = tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut announce));
//|     bool const had_announce_list = tr_variantDictFindList(metainfo, TR_KEY_announce_list, &announce_list);
    let had_announce_list = tr_variantDictFindList(Some(&mut *metainfo), TR_KEY_announce_list, &mut announce_list);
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
            announce_list = tr_variantDictAddList(Some(&mut *metainfo), TR_KEY_announce_list, 2);
//|
//|             if (had_announce)
//|             {
            if had_announce {
//|                 /* we're moving from an 'announce' to an 'announce-list',
//|                  * so copy the old announce URL to the list */
                /* we're moving from an 'announce' to an 'announce-list',
                 * so copy the old announce URL to the list */
//|                 tr_variant* tier = tr_variantListAddList(announce_list, 1);
                // SAFETY: announce_list points at the live announce-list variant inside metainfo; no other reference to it exists here.
                let tier: *mut tr_variant = tr_variantListAddList(Some(unsafe { &mut *announce_list }), 1);
//|                 tr_variantListAddStr(tier, announce);
                // SAFETY: tier was just returned by tr_variantListAddList and points at a live variant owned by announce_list.
                tr_variantListAddStr(Some(unsafe { &mut *tier }), announce);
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
        if !announce_list_has_url(announce_list, url) {
//|             tr_variant* tier = tr_variantListAddList(announce_list, 1);
            // SAFETY: announce_list points at the live announce-list variant inside metainfo; no other reference to it exists here.
            let tier: *mut tr_variant = tr_variantListAddList(Some(unsafe { &mut *announce_list }), 1);
//|             tr_variantListAddStr(tier, url);
            // SAFETY: tier was just returned by tr_variantListAddList and points at a live variant owned by announce_list.
            tr_variantListAddStr(Some(unsafe { &mut *tier }), url);
//|             fmt::print("\tAdded '{:s}' to 'announce-list' tier #{:d}\n", url, tr_variantListSize(announce_list));
            // [deviation: edit.258] fmt::print becomes bprint! (libraries.md 5.1)
            // SAFETY: announce_list points at the live announce-list variant inside metainfo; it is only read here.
            bprint!("\tAdded '{}' to 'announce-list' tier #{}\n", shim::B(url), tr_variantListSize(Some(unsafe { &*announce_list })));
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
fn tr_main(argc: i32, argv: *const *const c_char) -> i32 {
//|     tr_locale_set_global("");
    tr_locale_set_global(c"".as_ptr());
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
    if parseCommandLine(&mut options, argc, argv) != 0 {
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
        tr_getopt_usage(shim::strings::c_str(MyName).as_ptr(), Usage.as_ptr(), Options.as_ptr());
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
    if options.add.is_null() && options.deleteme.is_null() && options.replace[0].is_null() && options.source.is_null() {
//|         fmt::print(stderr, "ERROR: Must specify -a, -d, -r or -s\n");
        // [deviation: edit.263] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("ERROR: Must specify -a, -d, -r or -s\n");
//|         tr_getopt_usage(MyName, Usage, std::data(Options));
        tr_getopt_usage(shim::strings::c_str(MyName).as_ptr(), Usage.as_ptr(), Options.as_ptr());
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
        if !options.deleteme.is_null() {
//|             changed |= removeURL(&top, options.deleteme);
            // SAFETY: deleteme points into argv, which lives for the whole call.
            changed |= removeURL(&mut top, unsafe { shim::cstr_to_sv(options.deleteme) });
//|         }
        }
//|
//|         if (options.add != nullptr)
//|         {
        if !options.add.is_null() {
//|             changed = addURL(&top, options.add);
            // [upstream-bug: UB-edit-301] `changed =` overwrites the `changed |=` result of removeURL/replaceURL above; fixed in P6 (p6-fix line below).
            // [deviation: edit.271]
            // [p6-fix: UB-edit-301] `|=` keeps the removeURL/replaceURL result (upstream assigns).
            // SAFETY: add points into argv, which lives for the whole call.
            changed |= addURL(&mut top, unsafe { shim::cstr_to_sv(options.add) });
//|         }
        }
//|
//|         if (options.replace[0] != nullptr && options.replace[1] != nullptr)
//|         {
        if !options.replace[0].is_null() && !options.replace[1].is_null() {
//|             changed |= replaceURL(&top, options.replace[0], options.replace[1]);
            // SAFETY: replace points into argv, which lives for the whole call.
            changed |= replaceURL(&mut top, unsafe { shim::cstr_to_sv(options.replace[0]) }, unsafe { shim::cstr_to_sv(options.replace[1]) });
//|         }
        }
//|
//|         if (options.source != nullptr)
//|         {
        if !options.source.is_null() {
//|             changed = setSource(&top, options.source);
            // [upstream-bug: UB-edit-301] `changed =` overwrites the earlier result (as for addURL above); fixed in P6 (p6-fix line below).
            // [deviation: edit.272]
            // [p6-fix: UB-edit-301] `|=` keeps the earlier result (upstream assigns).
            // SAFETY: source points into argv, which lives for the whole call.
            changed |= setSource(&mut top, unsafe { shim::cstr_to_sv(options.source) });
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
    let mut argv: Vec<*const c_char> = args.iter().map(|arg| arg.as_ptr()).collect();
    argv.push(std::ptr::null());
    let code = tr_main(args.len() as i32, argv.as_ptr());
    std::process::exit(code);
}
