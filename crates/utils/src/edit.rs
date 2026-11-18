use crate::*;
use std::ffi::{c_char, c_int};
//@ rewritten-from: utils/edit.cc
use libtransmission::error::*;
use libtransmission::log::*;
use libtransmission::quark::*;
use libtransmission::tr_getopt::*;
use libtransmission::utils::*;
use libtransmission::variant::*;
use libtransmission::version::*;
use libtransmission::shim;
const MyName: &[u8] = b"transmission-edit";
const Usage: &std::ffi::CStr = c"Usage: transmission-edit [options] torrent-file(s)";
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
type Arg = tr_option__Arg;
const Options: [tr_option; 6] = [
    tr_option { val: b'a' as i32, longName: b"add", description: b"Add a tracker's announce URL", shortName: b"a", arg: Arg::Required, argName: b"<url>" },
    tr_option { val: b'd' as i32, longName: b"delete", description: b"Delete a tracker's announce URL", shortName: b"d", arg: Arg::Required, argName: b"<url>" },
    tr_option { val: b'r' as i32, longName: b"replace", description: b"Search and replace a substring in the announce URLs", shortName: b"r", arg: Arg::Required, argName: b"<old> <new>" },
    tr_option { val: b's' as i32, longName: b"source", description: b"Set the source", shortName: b"s", arg: Arg::Required, argName: b"<source>" },
    tr_option { val: b'V' as i32, longName: b"version", description: b"Show version number and exit", shortName: b"V", arg: Arg::None, argName: b"" },
    tr_option { val: 0, longName: b"", description: b"", shortName: b"", arg: Arg::None, argName: b"" },
];
const _: () = assert!(Options[Options.len() - 2].val != 0);

/// What `getopt` returned, typed (the codes are tr_getopt's: the option's `val`, TR_OPT_DONE, TR_OPT_UNK, or an error).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Opt {
    Add,
    Delete,
    Replace,
    Source,
    Version,
    Done,
    /// A non-option argument (a torrent file, or the second argument of -r).
    Positional,
    /// An unknown option or a missing argument.
    Error,
}

impl Opt {
    fn from_code(c: i32) -> Opt {
        match u8::try_from(c) {
            Ok(b'a') => Opt::Add,
            Ok(b'd') => Opt::Delete,
            Ok(b'r') => Opt::Replace,
            Ok(b's') => Opt::Source,
            Ok(b'V') => Opt::Version,
            _ if c == TR_OPT_DONE as i32 => Opt::Done,
            _ if c == TR_OPT_UNK as i32 => Opt::Positional,
            _ => Opt::Error,
        }
    }
}

fn next_opt(args: &[&std::ffi::CStr], optarg: &mut *const c_char) -> Opt {
    Opt::from_code(getopt(args, optarg))
}

fn parseCommandLine(opts: &mut app_options, args: &[&std::ffi::CStr]) -> i32 {
    let mut optarg: *const c_char = std::ptr::null();
    loop {
        match next_opt(args, &mut optarg) {
            Opt::Done => return 0,
            Opt::Add => opts.add = optarg_sv(optarg),
            Opt::Delete => opts.deleteme = optarg_sv(optarg),
            Opt::Replace => {
                opts.replace[0] = optarg_sv(optarg);
                if next_opt(args, &mut optarg) != Opt::Positional {
                    return 1;
                }
                opts.replace[1] = optarg_sv(optarg);
                // [deviation: edit.301] A14-B1: an empty `-r` needle is rejected (replaceSubstr looped forever and grew without bound)
                if opts.replace[0].is_some_and(|needle| needle.is_empty()) {
                    beprint!("ERROR: -r needs a non-empty string to replace.\n");
                    return 1;
                }
            }
            Opt::Source => opts.source = optarg_sv(optarg),
            Opt::Version => opts.show_version = true,
            Opt::Positional => opts.files.push(optarg_sv(optarg).unwrap_or(b"")),
            Opt::Error => return 1,
        }
    }
}

/// What `for_each_tracker` should do with the tracker URL it just showed to the visitor.
enum Action {
    Keep,
    /// Overwrite the URL with these bytes.
    Replace(Vec<u8>),
    /// Remove the URL (an `announce-list` node is dropped, `announce` is erased).
    Remove,
}

/// Walks the tracker URLs of `metainfo`: first `announce` (visitor gets tier 0), then every node of every `announce-list`
/// tier (tiers are numbered from 1, as printed; the number is the tier's position at the moment of the visit, so it
/// shifts down after a tier was pruned). Non-string nodes are skipped. The visitor prints its own messages.
/// With `prune_empty`, a tier left without URLs is removed ("No URLs left in tier #N... removing tier") and so is an
/// `announce-list` left without tiers ("No tiers left... removing announce-list"), also when they were empty before.
/// Returns whether any visit answered Replace or Remove.
fn for_each_tracker(metainfo: &mut tr_variant, prune_empty: bool, mut visit: impl FnMut(usize, &[u8]) -> Action) -> bool {
    let mut changed = false;

    let action = {
        let mut sv: &[u8] = b"";
        if tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut sv)) { visit(0, sv) } else { Action::Keep }
    };
    match action {
        Action::Keep => {}
        Action::Replace(newstr) => {
            tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_announce, &newstr);
            changed = true;
        }
        Action::Remove => {
            tr_variantDictRemove(Some(&mut *metainfo), TR_KEY_announce);
            changed = true;
        }
    }

    let Some(announce_list) = dict_find_list(&mut *metainfo, TR_KEY_announce_list) else {
        return changed;
    };
    let mut tier_index = 0;
    while let Some(tier) = list_child(&mut *announce_list, tier_index) {
        let mut node_index = 0;
        while let Some(node) = list_child(&mut *tier, node_index) {
            // a fresh view per look-up: a string view borrows the variant it came from (BUG-31)
            let action = {
                let mut sv: &[u8] = b"";
                if tr_variantGetStrView(Some(&*node), Some(&mut sv)) { visit(tier_index + 1, sv) } else { Action::Keep }
            };
            match action {
                Action::Keep => node_index += 1,
                Action::Replace(newstr) => {
                    node.clear();
                    <&[u8] as tr_variant__Val>::assign_to(&newstr[..], &mut *node);
                    changed = true;
                    node_index += 1;
                }
                Action::Remove => {
                    tr_variantListRemove(Some(&mut *tier), node_index);
                    changed = true;
                }
            }
        }
        if prune_empty && tr_variantListSize(Some(&*tier)) == 0 {
            // [deviation: edit.252] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tNo URLs left in tier #{}... removing tier\n", tier_index + 1);
            tr_variantListRemove(Some(&mut *announce_list), tier_index);
        } else {
            tier_index += 1;
        }
    }
    if prune_empty && tr_variantListSize(Some(&*announce_list)) == 0 {
        // [deviation: edit.253] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\tNo tiers left... removing announce-list\n");
        tr_variantDictRemove(Some(&mut *metainfo), TR_KEY_announce_list);
    }
    changed
}

fn removeURL(metainfo: &mut tr_variant, url: &[u8]) -> bool {
    let changed = for_each_tracker(metainfo, true, |tier, sv| {
        if sv != url {
            return Action::Keep;
        }
        if tier == 0 {
            // [deviation: edit.004] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tRemoved '{}' from 'announce'\n", shim::B(sv));
        } else {
            // [deviation: edit.251] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tRemoved '{}' from 'announce-list' tier #{}\n", shim::B(sv), tier);
        }
        Action::Remove
    });

    /* if we removed the "announce" field and there's still another track left,
     * use it as the "announce" field */
    // a fresh view per look-up: a string view borrows the variant it came from (BUG-31)
    let mut sv: &[u8] = b"";
    if changed && !tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut sv)) {
        // [upstream-bug: UB-edit-300]
        // [deviation: edit.270]
        // [p6-fix: UB-edit-300] announce_list may have been erased by the `-d` removal above (use-after-erase upstream), and erasing shifts other entries into its slot: look it up again (null when the key is gone).
        // The look-up yields None when metainfo has no `announce-list` key (upstream edit.cc:104 leaves announce_list uninitialised); otherwise it is a live child of metainfo even when the `-d` removal erased the announce-list entry (upstream edit.cc:159 reads the erased entry, UB-edit-300).
        let tier = dict_find_list(&mut *metainfo, TR_KEY_announce_list).and_then(|announce_list| list_child(announce_list, 0));
        if let Some(tier) = tier {
            let node = list_child(tier, 0);
            let mut sv: &[u8] = b"";
            if node.is_some_and(|node| tr_variantGetStrView(Some(&*node), Some(&mut sv))) {
                // copy the view: it borrows metainfo, which the next line changes (BUG-31)
                let sv = sv.to_vec();
                tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_announce, &sv);
                // [deviation: edit.254] fmt::print becomes bprint! (libraries.md 5.1)
                bprint!("\tAdded '{}' to announce\n", shim::B(&sv));
            }
        }
    }
    changed
}

fn replaceSubstr(mut str: &[u8], oldval: &[u8], newval: &[u8]) -> Vec<u8> {
    // [deviation: edit.301] A14-B1: an empty needle matches at every position and never advances: return the input unchanged
    if oldval.is_empty() {
        return str.to_vec();
    }
    let mut ret: Vec<u8> = Vec::new();
    while !str.is_empty() {
        let pos = shim::sv_find(str, oldval);
        ret.extend_from_slice(&str[..std::cmp::min(pos, str.len())]);
        if pos == shim::SV_NPOS {
            break;
        }
        ret.extend_from_slice(newval);
        str = &str[pos + oldval.len()..];
    }
    ret
}

fn replaceURL(metainfo: &mut tr_variant, oldval: &[u8], newval: &[u8]) -> bool {
    for_each_tracker(metainfo, false, |tier, sv| {
        if !tr_strv_contains(sv, oldval) {
            return Action::Keep;
        }
        let newstr = replaceSubstr(sv, oldval, newval);
        if tier == 0 {
            // [deviation: edit.255] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tReplaced in 'announce': '{}' --> '{}'\n", shim::B(sv), shim::B(&newstr));
        } else {
            // [deviation: edit.256] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tReplaced in 'announce-list' tier #{}: '{}' --> '{}'\n", tier, shim::B(sv), shim::B(&newstr));
        }
        Action::Replace(newstr)
    })
}

/// Whether `url` is a node of some `announce-list` tier (the `announce` field does not count).
fn announce_list_has_url(metainfo: &mut tr_variant, url: &[u8]) -> bool {
    let mut found = false;
    for_each_tracker(metainfo, false, |tier, sv| {
        found |= tier != 0 && sv == url;
        Action::Keep
    });
    found
}

fn addURL(metainfo: &mut tr_variant, url: &[u8]) -> bool {
    let mut changed = false;
    let mut announce: &[u8] = b"";
    let had_announce = tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_announce, Some(&mut announce));
    // copy the view: it borrows metainfo, which is changed below before announce is read (BUG-31)
    let announce = announce.to_vec();
    let had_announce_list = dict_find_list(&mut *metainfo, TR_KEY_announce_list).is_some();

    if !had_announce && !had_announce_list {
        /* this new tracker is the only one, so add it to "announce"... */
        // [deviation: edit.257] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\tAdded '{}' in 'announce'\n", shim::B(url));
        tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_announce, url);
        changed = true;
    } else {
        if !had_announce_list {
            let announce_list = dict_add_list(&mut *metainfo, TR_KEY_announce_list, 2);
            if had_announce {
                /* we're moving from an 'announce' to an 'announce-list',
                 * so copy the old announce URL to the list */
                let tier = announce_list.and_then(|announce_list| list_add_list(announce_list, 1));
                tr_variantListAddStr(tier, &announce);
                changed = true;
            }
        }

        /* If the user-specified URL isn't in the announce list yet, add it */
        if !announce_list_has_url(metainfo, url) {
            let mut announce_list = dict_find_list(&mut *metainfo, TR_KEY_announce_list);
            let tier = announce_list.as_deref_mut().and_then(|announce_list| list_add_list(announce_list, 1));
            tr_variantListAddStr(tier, url);
            // [deviation: edit.258] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tAdded '{}' to 'announce-list' tier #{}\n", shim::B(url), tr_variantListSize(announce_list.as_deref()));
            changed = true;
        }
    }
    changed
}

fn setSource(metainfo: &mut tr_variant, source_value: &[u8]) -> bool {
    let mut current_source: &[u8] = b"";
    let had_source = tr_variantDictFindStrView(Some(&mut *metainfo), TR_KEY_source, Some(&mut current_source));
    let mut changed = false;
    if !had_source {
        // [deviation: edit.259] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("\tAdded '{}' as source\n", shim::B(source_value));
        tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_source, source_value);
        changed = true;
    }
    else if current_source != source_value {
        // [deviation: edit.002] current_source.data() prints the whole view; the view is printed as its bytes (same output for a NUL-free value).
        bprint!("\tUpdated source: '{}' -> '{}'\n", shim::B(current_source), shim::B(source_value));
        tr_variantDictAddStr(Some(&mut *metainfo), TR_KEY_source, source_value);
        changed = true;
    }
    return changed;
}
fn tr_main(args: &[&std::ffi::CStr]) -> i32 {
    tr_locale_set_global(c"");
    let mut changedCount: i32 = 0;
    tr_logSetLevel(TR_LOG_ERROR);
    let mut options = app_options::default();
    if parseCommandLine(&mut options, args) != 0 {
        return libc::EXIT_FAILURE;
    }
    if options.show_version {
        // [deviation: edit.260] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
        return libc::EXIT_SUCCESS;
    }
    if options.files.is_empty() {
        // [deviation: edit.261] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("ERROR: No torrent files specified.\n");
        tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), Usage.to_bytes(), &Options);
        // [deviation: edit.262] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("\n");
        return libc::EXIT_FAILURE;
    }
    if options.add.is_none() && options.deleteme.is_none() && options.replace[0].is_none() && options.source.is_none() {
        // [deviation: edit.263] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("ERROR: Must specify -a, -d, -r or -s\n");
        tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), Usage.to_bytes(), &Options);
        // [deviation: edit.264] fmt::print(stderr) becomes beprint! (libraries.md 5.1)
        beprint!("\n");
        return libc::EXIT_FAILURE;
    }
    let mut serde = tr_variant_serde::benc();
    for &filename in options.files.iter() {
        let mut changed = false;
        // [deviation: edit.265] fmt::print becomes bprint! (libraries.md 5.1)
        bprint!("{}\n", shim::B(filename));
        let otop = serde.parse_file(filename);
        if otop.is_none() {
            // [deviation: edit.266] fmt::print becomes bprint! (libraries.md 5.1)
            bprint!("\tError reading file: {}\n", shim::B(serde.error_.message()));
            continue;
        }
        let mut top = otop.unwrap();
        if let Some(deleteme) = options.deleteme {
            changed |= removeURL(&mut top, deleteme);
        }
        if let Some(add) = options.add {
            // [upstream-bug: UB-edit-301] `changed =` overwrites the `changed |=` result of removeURL/replaceURL above; fixed in P6 (p6-fix line below).
            // [deviation: edit.271]
            // [p6-fix: UB-edit-301] `|=` keeps the removeURL/replaceURL result (upstream assigns).
            changed |= addURL(&mut top, add);
        }
        if let [Some(oldval), Some(newval)] = options.replace {
            changed |= replaceURL(&mut top, oldval, newval);
        }
        if let Some(source) = options.source {
            // [upstream-bug: UB-edit-301] `changed =` overwrites the earlier result (as for addURL above); fixed in P6 (p6-fix line below).
            // [deviation: edit.272]
            // [p6-fix: UB-edit-301] `|=` keeps the earlier result (upstream assigns).
            changed |= setSource(&mut top, source);
        }
        if changed {
            changedCount += 1;
            serde.to_file(&top, filename);
        }
    }
    // [deviation: edit.267] fmt::print becomes bprint! (libraries.md 5.1)
    bprint!("Changed {} files\n", changedCount);
    return libc::EXIT_SUCCESS;
}
// Entry point: tr_main is called from `fn main` with the process arguments (daemon.rs precedent).
pub fn main() {
    let args: Vec<std::ffi::CString> = std::env::args_os().map(|arg| std::ffi::CString::new(std::os::unix::ffi::OsStringExt::into_vec(arg)).unwrap()).collect();
    let cargs: Vec<&std::ffi::CStr> = args.iter().map(|arg| arg.as_c_str()).collect();
    let code = tr_main(&cargs);
    std::process::exit(libtransmission::shim::strings::output_exit_code(code));
}
