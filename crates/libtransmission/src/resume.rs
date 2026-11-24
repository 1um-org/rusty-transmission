use crate::*;
//@ rewritten-from: libtransmission/resume.h
use crate::transmission::*;
use crate::torrent::*;
use crate::file_piece_map::*;
use crate::interned_string::*;

/// The fields of a .resume file that `load` can fill in, one bit each.
pub type fields_t = u64;
pub const Downloaded: fields_t = 1 << 0;
pub const Uploaded: fields_t = 1 << 1;
pub const Corrupt: fields_t = 1 << 2;
pub const Peers: fields_t = 1 << 3;
pub const Progress: fields_t = 1 << 4;
pub const Dnd: fields_t = 1 << 5;
pub const FilePriorities: fields_t = 1 << 6;
pub const BandwidthPriority: fields_t = 1 << 7;
pub const Speedlimit: fields_t = 1 << 8;
pub const Run: fields_t = 1 << 9;
pub const DownloadDir: fields_t = 1 << 10;
pub const IncompleteDir: fields_t = 1 << 11;
pub const MaxPeers: fields_t = 1 << 12;
pub const AddedDate: fields_t = 1 << 13;
pub const DoneDate: fields_t = 1 << 14;
pub const ActivityDate: fields_t = 1 << 15;
pub const Ratiolimit: fields_t = 1 << 16;
pub const Idlelimit: fields_t = 1 << 17;
pub const TimeSeeding: fields_t = 1 << 18;
pub const TimeDownloading: fields_t = 1 << 19;
pub const Filenames: fields_t = 1 << 20;
pub const Name: fields_t = 1 << 21;
pub const Labels: fields_t = 1 << 22;
pub const Group: fields_t = 1 << 23;
pub const SequentialDownload: fields_t = 1 << 24;
pub const SequentialDownloadFromPiece: fields_t = 1 << 25;
pub const All: fields_t = !0;

//@ rewritten-from: libtransmission/resume.cc
// RW-16 (A56): load/save rewritten. The 1:1 translation is `git show 9f9a6ba0:crates/libtransmission/src/resume.rs`.
// The .resume file format is unchanged.
use crate::shim::*;
use crate::api_compat::*;
use crate::bitfield::*;
use crate::error::*;
use crate::file::*;
use crate::log::*;
use crate::net::*;
use crate::peer_mgr::*;
use crate::quark::*;
use crate::session::*;
use crate::torrent_ctor::*;
use crate::torrent_metainfo::*;
use crate::tr_assert::*;
use crate::utils::*;
use crate::variant::*;
use crate::values::*;

const MaxRememberedPeers: u32 = 200;

// ---

/// How a saved per-file list's entries line up with a torrent's files.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FileListAlignment {
    /// one entry per file, in file order
    ByIndex,
    /// one entry per nonempty file, in file order
    SkipEmptyFiles,
    /// no reading pairs the entries up with the files
    Unusable,
}

impl FileListAlignment {
    fn of(tor: &tr_torrent, n_list: usize) -> Self {
        let n_files = tor.file_count();
        if n_list == n_files {
            return Self::ByIndex;
        }
        // Resume files written before zero-length files were part of a torrent's file list are short by exactly
        // those files, so each entry after an omitted one sits at a lower position in the list than its file
        // index. Skipping the zero-length files while walking the list realigns them.
        let n_empty_files = (0..n_files).filter(|&i| tor.file_size(i) == 0).count();
        if n_list.wrapping_add(n_empty_files) == n_files {
            return Self::SkipEmptyFiles;
        }
        // A list of any other length can't be paired up with the files, so none of it can be applied: a partial
        // mapping would give file indices other files' settings.
        Self::Unusable
    }

    /// Whether a list with this alignment has an entry for this file. Zero-length files have none in a list
    /// that was written without them.
    fn has_entry(self, tor: &tr_torrent, file_index: tr_file_index_t) -> bool {
        self != Self::SkipEmptyFiles || tor.file_size(file_index) != 0
    }
}

/// The shared prelude of the per-file lists: one slot per file of the torrent, holding that file's saved entry
/// (None where the list has none for it), or None when the list cannot be lined up with the files.
fn aligned_entries<'a>(tor: &tr_torrent, list: &'a [tr_variant]) -> Option<Vec<Option<&'a tr_variant>>> {
    let alignment = FileListAlignment::of(tor, list.len());
    if alignment == FileListAlignment::Unusable {
        return None;
    }
    let mut next = list.iter();
    Some((0..tor.file_count()).map(|i| if alignment.has_entry(tor, i) { next.next() } else { None }).collect())
}

/// The per-file list under `key`, lined up with the torrent's files (see `aligned_entries`).
fn load_file_list<'a>(map: &'a tr_variant__Map, key: tr_quark, tor: &tr_torrent) -> Option<Vec<Option<&'a tr_variant>>> {
    aligned_entries(tor, map.find_if__2::<tr_variant__Vector>(key)?)
}

/// One list entry per file, written under `key`.
fn save_file_list(map: &mut tr_variant__Map, key: tr_quark, tor: &tr_torrent, entry: impl Fn(tr_file_index_t) -> tr_variant) {
    let list: tr_variant__Vector = (0..tor.file_count()).map(entry).collect();
    map.insert_or_assign(key, list);
}

fn get_int<T: TryFrom<i64>>(map: &tr_variant__Map, key: tr_quark) -> Option<T> {
    map.value_if::<i64>(key).and_then(|v| T::try_from(v).ok())
}

// ---

/// A bandwidth priority that is one of the valid ones.
struct ValidPriority(i8);

impl TryFrom<i64> for ValidPriority {
    type Error = ();
    fn try_from(v: i64) -> Result<Self, ()> {
        i8::try_from(v).ok().filter(|p| crate::bandwidth::tr_isPriority(tr_priority_t(*p))).map(ValidPriority).ok_or(())
    }
}

/// The scalar fields of a .resume file being loaded. `field` is the one place where a key is looked up, its value
/// range-checked (a value that does not fit `T` is skipped, never wrapped), applied, and its flag recorded.
struct Loader<'a, 'h, 't> {
    map: &'a tr_variant__Map,
    h: &'h mut tr_torrent__ResumeHelper<'t>,
    want: fields_t,
    got: fields_t,
}

impl<'a> Loader<'a, '_, '_> {
    fn field<V: tr_variant__ValueIf<'a>, T: TryFrom<V>>(
        &mut self,
        flag: fields_t,
        key: tr_quark,
        apply: impl FnOnce(&mut tr_torrent__ResumeHelper, T),
    ) {
        if (self.want & flag) == 0 {
            return;
        }
        if let Some(v) = self.map.value_if::<V>(key).and_then(|v| T::try_from(v).ok()) {
            apply(self.h, v);
            self.got |= flag;
        }
    }

    /// A group of fields that is loaded by `f`, which says which flag(s) it loaded.
    fn group(&mut self, flag: fields_t, f: impl FnOnce(&tr_variant__Map, &mut tr_torrent__ResumeHelper) -> fields_t) {
        if (self.want & flag) != 0 {
            self.got |= f(self.map, self.h);
        }
    }
}

// ---

fn save_peers(map: &mut tr_variant__Map, tor: &tr_torrent) {
    let pex = tr_peerMgrGetPeers(tor, TR_AF_INET.0, TR_PEERS_INTERESTING, MaxRememberedPeers as usize);
    if !pex.is_empty() {
        map.insert_or_assign(TR_KEY_peers2, tr_pex::to_variant__2(&pex));
    }
    let pex = tr_peerMgrGetPeers(tor, TR_AF_INET6.0, TR_PEERS_INTERESTING, MaxRememberedPeers as usize);
    if !pex.is_empty() {
        map.insert_or_assign(TR_KEY_peers2_6, tr_pex::to_variant__2(&pex));
    }
}

fn add_peers(tor: &mut tr_torrent, l: &tr_variant__Vector) -> usize {
    let n_pex = std::cmp::min(l.len(), MaxRememberedPeers as usize);
    let pex = tr_pex::from_variant(&l[..n_pex]);
    return tor.add_pex(TR_PEER_FROM_RESUME, &pex);
}

fn load_peers(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let mut ret: fields_t = 0;
    if let Some(l) = map.find_if__2::<tr_variant__Vector>(TR_KEY_peers2) {
        let num_added = add_peers(tor, l);
        // [deviation: resume.100]
        tr_logAddTraceTor!(tor, bformat!("Loaded {} IPv4 peers from resume file", num_added));
        ret = Peers;
    }
    if let Some(l) = map.find_if__2::<tr_variant__Vector>(TR_KEY_peers2_6) {
        let num_added = add_peers(tor, l);
        // [deviation: resume.101]
        tr_logAddTraceTor!(tor, bformat!("Loaded {} IPv6 peers from resume file", num_added));
        ret = Peers;
    }
    ret
}

fn save_labels(map: &mut tr_variant__Map, tor: &tr_torrent) {
    // [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
    let list: tr_variant__Vector = tor.labels().iter().map(|label| tr_variant::new__2(label.sv())).collect();
    map.insert_or_assign(TR_KEY_labels, list);
}

fn load_labels(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let Some(list) = map.find_if__2::<tr_variant__Vector>(TR_KEY_labels) else {
        return 0;
    };
    let labels: tr_torrent__labels_t = list
        .iter()
        .filter_map(|var| var.value_if__2::<&[u8]>())
        .filter(|sv| !sv.is_empty())
        .map(tr_interned_string::new__3)
        .collect();
    tor.set_labels(&labels);
    Labels
}

fn load_dnd(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    if map.find_if__2::<tr_variant__Vector>(TR_KEY_dnd).is_none() {
        tr_logAddDebugTor!(tor, b"Couldn't load DND flags.".to_vec());
        return 0;
    }
    let Some(entries) = load_file_list(map, TR_KEY_dnd, tor) else {
        return 0;
    };
    // a file with no entry, or an entry that is not a bool, is wanted
    let (unwanted, wanted): (Vec<tr_file_index_t>, Vec<tr_file_index_t>) =
        (0..entries.len()).partition(|&i| entries[i].and_then(|e| e.value_if__2::<bool>()).unwrap_or(false));
    // SAFETY: the pointer and length are those of the `unwanted` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe { tor.init_files_wanted(unwanted.as_ptr(), unwanted.len(), false) };
    // SAFETY: the pointer and length are those of the `wanted` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe { tor.init_files_wanted(wanted.as_ptr(), wanted.len(), true) };
    Dnd
}

impl tr_variant__Val for tr_priority_t {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}

fn load_file_priorities(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let Some(entries) = load_file_list(map, TR_KEY_priority, tor) else {
        return 0;
    };
    for (i, entry) in entries.iter().enumerate() {
        // [deviation: resume.502]
        if let Some(priority) = entry.and_then(|e| e.value_if__2::<i64>()).and_then(|v| i8::try_from(v).ok()) {
            tor.set_file_priority(i, tr_priority_t(priority));
        }
    }
    FilePriorities
}

fn save_single_speed_limit(tor: &tr_torrent, dir: tr_direction) -> tr_variant__Map {
    let mut map = tr_variant__Map::new__2(3);
    map.try_emplace(TR_KEY_speed_Bps, tor.speed_limit(dir).base_quantity());
    map.try_emplace(TR_KEY_use_global_speed_limit, tor.uses_session_limits());
    map.try_emplace(TR_KEY_use_speed_limit, tor.uses_speed_limit(dir));
    map
}

impl tr_variant__Val for tr_ratiolimit {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}

impl tr_variant__Val for tr_idlelimit {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}

fn load_single_speed_limit(map: &tr_variant__Map, dir: tr_direction, tor: &mut tr_torrent) {
    if let Some(i) = map.value_if::<i64>(TR_KEY_speed_Bps) {
        tor.set_speed_limit(dir, Speed::new__3(i, SpeedUnits::Byps));
    } else if let Some(i) = map.value_if::<i64>(TR_KEY_speed) {
        tor.set_speed_limit(dir, Speed::new__3(i, SpeedUnits::KByps));
    }
    if let Some(b) = map.value_if::<bool>(TR_KEY_use_speed_limit) {
        tor.use_speed_limit(dir, b);
    }
    if let Some(b) = map.value_if::<bool>(TR_KEY_use_global_speed_limit) {
        tr_torrentUseSessionLimits(tor, b);
    }
}

fn load_speed_limits(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let mut ret: fields_t = 0;
    if let Some(child) = map.find_if__2::<tr_variant__Map>(TR_KEY_speed_limit_up) {
        load_single_speed_limit(child, TR_UP, tor);
        ret = Speedlimit;
    }
    if let Some(child) = map.find_if__2::<tr_variant__Map>(TR_KEY_speed_limit_down) {
        load_single_speed_limit(child, TR_DOWN, tor);
        ret = Speedlimit;
    }
    ret
}

fn load_ratio_limits(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let Some(d) = map.find_if__2::<tr_variant__Map>(TR_KEY_ratio_limit) else {
        return 0;
    };
    if let Some(dratio) = d.value_if::<f64>(TR_KEY_ratio_limit) {
        tor.set_seed_ratio(dratio);
    }
    // [deviation: resume.502]
    if let Some(i) = get_int::<u8>(d, TR_KEY_ratio_mode) {
        tor.set_seed_ratio_mode(tr_ratiolimit(i));
    }
    Ratiolimit
}

fn load_idle_limits(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let Some(d) = map.find_if__2::<tr_variant__Map>(TR_KEY_idle_limit) else {
        return 0;
    };
    // [deviation: resume.502]
    if let Some(imin) = get_int::<u16>(d, TR_KEY_idle_limit) {
        tor.set_idle_limit_minutes(imin);
    }
    // [deviation: resume.502]
    if let Some(i) = get_int::<u8>(d, TR_KEY_idle_mode) {
        tor.set_idle_limit_mode(tr_idlelimit(i));
    }
    Idlelimit
}

fn load_name(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let Some(o_name) = map.value_if::<&[u8]>(TR_KEY_name) else {
        return 0;
    };
    let name = tr_strv_strip(o_name);
    if name.is_empty() {
        return 0;
    }
    tor.set_name(name);
    Name
}

fn load_filenames(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    let Some(entries) = load_file_list(map, TR_KEY_files, tor) else {
        return 0;
    };
    // an unusable (missing or empty) entry keeps the torrent's own name for the file
    let subpaths: Vec<Vec<u8>> = (0..entries.len())
        .map(|i| match entries[i].and_then(|e| e.value_if__2::<&[u8]>()) {
            Some(sv) if !sv.is_empty() => sv.to_vec(),
            _ => tor.file_subpath(i).to_vec(),
        })
        .collect();
    let mut sorted = subpaths.clone();
    sorted.sort_unstable();
    // [gap: stl adjacent_find]
    if let Some(w) = sorted.windows(2).find(|w| w[0] == w[1]) {
        // [deviation: resume.150]
        tr_logAddWarnTor!(tor, bformat!("Not using the filenames saved for this torrent: they give '{}' to more than one file. Using the filenames from the torrent instead; the saved ones are in '{}' until it is written over.", B(&w[0]), B(&tor.resume_file())));
        return 0;
    }
    for (i, subpath) in subpaths.iter().enumerate() {
        if subpath != tor.file_subpath(i) {
            tor.set_file_subpath(i, subpath);
        }
    }
    Filenames
}

fn bitfield_to_raw(b: &tr_bitfield) -> tr_variant {
    if b.has_none() || b.empty() {
        return tr_variant::unmanaged_string(sv!("none"));
    }
    if b.has_all() {
        return tr_variant::unmanaged_string(sv!("all"));
    }
    tr_variant::make_raw__2(&b.raw())
}

fn raw_to_bitfield(bitfield: &mut tr_bitfield, raw: &[u8]) {
    if raw.is_empty() || raw == sv!("none") {
        bitfield.set_has_none();
    } else if raw == sv!("all") {
        bitfield.set_has_all();
    } else {
bitfield.set_raw_slice(raw);
    }
}

/// The checked time of a file from a legacy per-file `time_checked` list: a base time, then one offset per piece.
fn legacy_time_checked(ll: &tr_variant__Vector, piece_span: tr_file_piece_map__piece_span_t) -> i64 {
    // [upstream-bug: UB-resume-150]
    // [deviation: resume.501]
    // [p6-fix: UB-resume-150] an empty list has no base element: base 0
    let base = ll.first().and_then(|v| v.value_if__2::<i64>()).unwrap_or(0);
    let tr_file_piece_map__piece_span_t { begin: piece_begin, end: piece_end } = piece_span;
    let n_ll = ll.len();
    let n_pieces = piece_end.wrapping_sub(piece_begin);
    let mut time_checked = i64::MAX;
    let mut i: tr_piece_index_t = 1;
    while time_checked > 0 && i <= n_pieces && (i as usize) < n_ll {
        let offset = ll[i as usize].value_if__2::<i64>().unwrap_or(0);
        time_checked = std::cmp::min(time_checked, if offset != 0 { base.checked_add(offset).unwrap_or(0) } else { 0 }); // [deviation: resume.503]
        i = i.wrapping_add(1);
    }
    // [deviation: resume.503] pieces without a list entry are unchecked (an entry-less base-only or short list must not cover them)
    if n_pieces > 1 && (n_pieces as usize) >= n_ll {
        time_checked = 0;
    }
    time_checked
}

fn save_progress(map: &mut tr_variant__Map, helper: &tr_torrent__ResumeHelper) {
    let mut prog = tr_variant__Map::new__2(3);
    let mtimes: tr_variant__Vector = helper.file_mtimes().iter().map(|m| tr_variant::new__2(*m)).collect();
    prog.try_emplace(TR_KEY_mtimes, mtimes);
    prog.try_emplace(TR_KEY_pieces, bitfield_to_raw(helper.checked_pieces()));
    prog.try_emplace(TR_KEY_blocks, bitfield_to_raw(&helper.blocks())); // [p6-fix: completion-state]
    map.insert_or_assign(TR_KEY_progress, prog);
}

/// The per-file checked times of the `progress` dict: `mtimes`, or else the legacy `time_checked` lists.
fn load_mtimes(prog: &tr_variant__Map, tor: &tr_torrent) -> Vec<i64> {
    let n_files = tor.file_count();
    let mut mtimes: Vec<i64> = Vec::with_capacity(n_files);
    if let Some(l) = prog.find_if__2::<tr_variant__Vector>(TR_KEY_mtimes) {
        // the list ends at its first entry that is not a number
        mtimes.extend(l.iter().map_while(|var| var.value_if__2::<i64>()));
    }
    if let Some(l) = prog.find_if__2::<tr_variant__Vector>(TR_KEY_time_checked) {
        for (fi, b) in l.iter().enumerate().take(n_files) {
            let time_checked = match b.value_if__2::<i64>() {
                Some(t) => t,
                None => b.get_if__2::<tr_variant__Vector>().map_or(0, |ll| legacy_time_checked(ll, tor.piece_span_for_file(fi))),
            };
            mtimes.push(time_checked);
        }
    }
    let alignment = FileListAlignment::of(tor, mtimes.len());
    if alignment == FileListAlignment::SkipEmptyFiles {
        let mut next = mtimes.iter().copied();
        mtimes = (0..n_files).map(|i| if alignment.has_entry(tor, i) { next.next().unwrap_or(0) } else { 0 }).collect();
    }
    mtimes
}

fn load_progress(map: &tr_variant__Map, helper: &mut tr_torrent__ResumeHelper) -> fields_t {
    let Some(prog) = map.find_if__2::<tr_variant__Map>(TR_KEY_progress) else {
        return 0;
    };
    let n_files = helper.tor().file_count();
    let mut checked = tr_bitfield::new(helper.tor().piece_count() as usize);
    let mut mtimes = load_mtimes(prog, helper.tor());
    if let Some(sv) = prog.value_if::<&[u8]>(TR_KEY_pieces) {
        raw_to_bitfield(&mut checked, sv);
    }
    if mtimes.len() != n_files {
        // [deviation: resume.151]
        tr_logAddDebugTor!(helper.tor_mut(), bformat!("Couldn't load mtimes: expected {} got {}", mtimes.len(), n_files));
        mtimes.resize(n_files, Default::default());
    }
    helper.load_checked_pieces(&checked, &mtimes);

    let block_count = helper.tor().block_count() as usize;
    let mut blocks = tr_bitfield::new(block_count);
    // [deviation: resume.504] a progress blob must be (block_count + 7) / 8 bytes, else it is not trusted
    let blob_bytes: usize = block_count.div_ceil(8);
    let mut err: Option<&'static [u8]> = None;
    let b = prog.find__2(TR_KEY_blocks);
    if b != prog.end__2() {
        if let Some(s) = prog.entry_at(b).1.value_if__2::<&[u8]>() {
            // [deviation: resume.504]
            if s != &b"none"[..] && s != &b"all"[..] && s.len() != blob_bytes {
                err = Some(b"Invalid length for 'blocks'");
            } else {
                raw_to_bitfield(&mut blocks, s);
            }
        } else {
            err = Some(b"Invalid value for 'blocks'");
        }
    } else {
        let raw = prog.value_if::<&[u8]>(TR_KEY_bitfield);
        if raw.is_some() {
            // [deviation: resume.504]
            if raw.unwrap().len() != blob_bytes {
                err = Some(b"Invalid length for 'bitfield'");
            } else {
            blocks.set_raw_slice(raw.unwrap());
            }
        } else {
            err = Some(b"Couldn't find 'blocks' or 'bitfield'");
        }
    }
    if let Some(err_sv) = err {
        // [deviation: resume.152]
        tr_logAddDebugTor!(helper.tor_mut(), bformat!("Torrent needs to be verified - {}", B(err_sv)));
    } else {
        helper.load_blocks(blocks);
    }
    Progress
}

/// Read the torrent's .resume file and apply the fields in `fields_to_load` that it has; returns the fields loaded.
fn load_from_file(helper: &mut tr_torrent__ResumeHelper, fields_to_load: fields_t) -> fields_t {
    // SAFETY: the helper's torrent is live for the load (moved unsafe: the callee became `unsafe fn`, RS-18)
    TR_ASSERT!(unsafe { tr_isTorrent_ptr(helper.tor_mut()) });
    {
        let t = helper.tor_mut();
        tr_torrent_metainfo::migrate_file(t.session_ref().resumeDir(), t.name(), t.info_hash_string().sv(), sv!(".resume"));
    }
    let filename = helper.tor_mut().resume_file();
    let mut benc: Vec<u8> = Vec::new();
    if !tr_sys_path_exists__2(&filename, None) || !tr_file_read(&filename, &mut benc, None) {
        return 0;
    }
    let mut serde = tr_variant_serde::benc();
    let mut otop = serde.inplace().parse(&benc);
    if otop.is_none() {
        // [deviation: resume.200]
        tr_logAddDebugTor!(helper.tor_mut(), bformat!("Couldn't read '{}': {}", shim::B(&filename), shim::B(serde.error_.message())));
        return 0;
    }
    convert_incoming_data(otop.as_mut().unwrap());
    let Some(map) = otop.as_mut().unwrap().get_if::<tr_variant__Map>() else {
        // [deviation: resume.201]
        tr_logAddDebugTor!(helper.tor_mut(), bformat!("Resume file '{}' does not contain a benc dict", shim::B(&filename)));
        return 0;
    };
    let map: &tr_variant__Map = map;
    // [deviation: resume.202]
    tr_logAddDebugTor!(helper.tor_mut(), bformat!("Read resume file '{}'", shim::B(&filename)));

    // loading the progress also takes the directories, as they are what the progress is relative to
    let mut want = fields_to_load;
    if (want & Progress) != 0 {
        want |= DownloadDir | IncompleteDir;
    }
    let mut ld = Loader { map, h: helper, want, got: 0 };
    // [deviation: resume.502]
    ld.field::<i64, u64>(Corrupt, TR_KEY_corrupt, |h, v| h.tor_mut().bytes_corrupt_.set_prev(v));
    ld.field::<&[u8], NonEmpty>(DownloadDir, TR_KEY_destination, |h, v| h.load_download_dir(v.0));
    ld.field::<&[u8], NonEmpty>(IncompleteDir, TR_KEY_incomplete_dir, |h, v| h.load_incomplete_dir(v.0));
    // [deviation: resume.502]
    ld.field::<i64, u64>(Downloaded, TR_KEY_downloaded, |h, v| h.tor_mut().bytes_downloaded_.set_prev(v));
    // [deviation: resume.502]
    ld.field::<i64, u64>(Uploaded, TR_KEY_uploaded, |h, v| h.tor_mut().bytes_uploaded_.set_prev(v));
    // [deviation: resume.502]
    ld.field::<i64, u16>(MaxPeers, TR_KEY_max_peers, |h, v| h.tor_mut().set_peer_limit(v));
    ld.field::<bool, bool>(Run, TR_KEY_paused, |h, paused| h.load_start_when_stable(!paused));
    ld.field::<i64, i64>(AddedDate, TR_KEY_added_date, |h, v| h.load_date_added(v));
    ld.field::<i64, i64>(DoneDate, TR_KEY_done_date, |h, v| h.load_date_done(v));
    ld.field::<i64, i64>(ActivityDate, TR_KEY_activity_date, |h, v| h.tor_mut().set_date_active(v));
    ld.field::<i64, i64>(TimeSeeding, TR_KEY_seeding_time_seconds, |h, v| h.load_seconds_seeding_before_current_start(v));
    ld.field::<i64, i64>(TimeDownloading, TR_KEY_downloading_time_seconds, |h, v| h.load_seconds_downloading_before_current_start(v));
    // [deviation: resume.502]
    ld.field::<i64, ValidPriority>(BandwidthPriority, TR_KEY_bandwidth_priority, |h, p| tr_torrentSetPriority(h.tor_mut(), tr_priority_t(p.0)));
    ld.field::<bool, bool>(SequentialDownload, TR_KEY_sequential_download, |h, v| h.tor_mut().set_sequential_download(v));
    // [deviation: resume.502]
    ld.field::<i64, u32>(SequentialDownloadFromPiece, TR_KEY_sequential_download_from_piece, |h, v| {
        h.tor_mut().set_sequential_download_from_piece(v);
    });
    ld.group(Peers, |m, h| load_peers(m, h.tor_mut()));
    ld.group(Filenames, |m, h| load_filenames(m, h.tor_mut()));
    ld.group(Progress, |m, h| load_progress(m, h));
    if !ld.h.tor().is_done() {
        ld.group(FilePriorities, |m, h| load_file_priorities(m, h.tor_mut()));
    }
    ld.group(Dnd, |m, h| load_dnd(m, h.tor_mut()));
    ld.group(Speedlimit, |m, h| load_speed_limits(m, h.tor_mut()));
    ld.group(Ratiolimit, |m, h| load_ratio_limits(m, h.tor_mut()));
    ld.group(Idlelimit, |m, h| load_idle_limits(m, h.tor_mut()));
    ld.group(Name, |m, h| load_name(m, h.tor_mut()));
    ld.group(Labels, |m, h| load_labels(m, h.tor_mut()));
    ld.group(Group, |m, h| load_group(m, h.tor_mut()));
    ld.got
}

/// A non-empty byte string.
struct NonEmpty<'a>(&'a [u8]);

impl<'a> TryFrom<&'a [u8]> for NonEmpty<'a> {
    type Error = ();
    fn try_from(v: &'a [u8]) -> Result<Self, ()> {
        if v.is_empty() { Err(()) } else { Ok(NonEmpty(v)) }
    }
}

fn load_group(map: &tr_variant__Map, tor: &mut tr_torrent) -> fields_t {
    match map.value_if::<&[u8]>(TR_KEY_group) {
        Some(sv) if !sv.is_empty() => {
            tor.set_bandwidth_group(sv);
            Group
        }
        _ => 0,
    }
}

/// The fields the ctor decides (mode TR_FORCE: it wins over the file, TR_FALLBACK: only if the file lacks them).
fn set_from_ctor(helper: &mut tr_torrent__ResumeHelper, fields: fields_t, ctor: &tr_ctor, mode: tr_ctorMode) -> fields_t {
    let mut ret: fields_t = 0;
    if (fields & Run) != 0 {
        if let Some(val) = ctor.paused(mode) {
            helper.load_start_when_stable(!val);
            ret |= Run;
        }
    }
    if (fields & MaxPeers) != 0 {
        if let Some(val) = ctor.peer_limit(mode) {
            helper.tor_mut().set_peer_limit(val);
            ret |= MaxPeers;
        }
    }
    if (fields & DownloadDir) != 0 {
        let val = ctor.download_dir(mode);
        if !val.is_empty() {
            helper.load_download_dir(val);
            ret |= DownloadDir;
        }
    }
    if (fields & SequentialDownload) != 0 {
        if let Some(val) = *ctor.sequential_download(mode) {
            helper.tor_mut().set_sequential_download(val);
            ret |= SequentialDownload;
        }
    }
    if (fields & SequentialDownloadFromPiece) != 0 {
        if let Some(val) = *ctor.sequential_download_from_piece(mode) {
            helper.tor_mut().set_sequential_download_from_piece(val);
            ret |= SequentialDownloadFromPiece;
        }
    }
    ret
}

pub fn load(helper: &mut tr_torrent__ResumeHelper, mut fields_to_load: fields_t, ctor: &tr_ctor) -> fields_t {
    // SAFETY: the helper's torrent is live for the load (moved unsafe: the callee became `unsafe fn`, RS-18)
    TR_ASSERT!(unsafe { tr_isTorrent_ptr(helper.tor()) });
    let mut ret = set_from_ctor(helper, fields_to_load, ctor, TR_FORCE);
    fields_to_load &= !ret;
    ret |= load_from_file(helper, fields_to_load);
    fields_to_load &= !ret;
    ret |= set_from_ctor(helper, fields_to_load, ctor, TR_FALLBACK);
    ret
}

pub fn save(helper: &mut tr_torrent__ResumeHelper) {
    // SAFETY: the helper's torrent is live for the save (moved unsafe: the callee became `unsafe fn`, RS-18)
    if !unsafe { tr_isTorrent_ptr(helper.tor()) } {
        return;
    }
    let mut map = tr_variant__Map::new__2(50); // arbitrary "big enough" number
    let now = tr_time();
    let tor = helper.tor();
    map.try_emplace(TR_KEY_seeding_time_seconds, helper.seconds_seeding(now));
    map.try_emplace(TR_KEY_downloading_time_seconds, helper.seconds_downloading(now));
    map.try_emplace(TR_KEY_activity_date, helper.date_active());
    map.try_emplace(TR_KEY_added_date, helper.date_added());
    map.try_emplace(TR_KEY_corrupt, tor.bytes_corrupt_.ever());
    map.try_emplace(TR_KEY_done_date, helper.date_done());
    // [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
    map.try_emplace(TR_KEY_destination, tr_variant::new__2(tor.download_dir().sv()));
    if !tor.incomplete_dir().empty() {
        // [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
        map.try_emplace(TR_KEY_incomplete_dir, tr_variant::new__2(tor.incomplete_dir().sv()));
    }
    map.try_emplace(TR_KEY_downloaded, tor.bytes_downloaded_.ever());
    map.try_emplace(TR_KEY_uploaded, tor.bytes_uploaded_.ever());
    map.try_emplace(TR_KEY_max_peers, tor.peer_limit());
    map.try_emplace(TR_KEY_bandwidth_priority, tor.get_priority().0);
    map.try_emplace(TR_KEY_paused, !helper.start_when_stable());
    map.try_emplace(TR_KEY_sequential_download, tor.is_sequential_download());
    map.try_emplace(TR_KEY_sequential_download_from_piece, tor.sequential_download_from_piece());
    save_peers(&mut map, tor);

    if tor.has_metainfo() {
        save_file_list(&mut map, TR_KEY_priority, tor, |i| tr_variant::new__2(tr_torrentFile(tor, i).priority));
        save_file_list(&mut map, TR_KEY_dnd, tor, |i| tr_variant::new__2(!tr_torrentFile(tor, i).wanted));
        save_progress(&mut map, helper);
    }

    map.insert_or_assign(TR_KEY_speed_limit_down, save_single_speed_limit(tor, TR_DOWN));
    map.insert_or_assign(TR_KEY_speed_limit_up, save_single_speed_limit(tor, TR_UP));
    let mut d = tr_variant__Map::new__2(2);
    d.try_emplace(TR_KEY_ratio_limit, tor.seed_ratio() as f64);
    d.try_emplace(TR_KEY_ratio_mode, tor.seed_ratio_mode());
    map.insert_or_assign(TR_KEY_ratio_limit, d);
    let mut d = tr_variant__Map::new__2(2);
    d.try_emplace(TR_KEY_idle_limit, tor.idle_limit_minutes());
    d.try_emplace(TR_KEY_idle_mode, tor.idle_limit_mode());
    map.insert_or_assign(TR_KEY_idle_limit, d);
    // [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
    save_file_list(&mut map, TR_KEY_files, tor, |i| tr_variant::new__2(tor.file_subpath(i)));
    // [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
    map.insert_or_assign(TR_KEY_name, tr_variant::new__2(tor.name()));
    save_labels(&mut map, tor);
    // [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
    map.insert_or_assign(TR_KEY_group, tr_variant::new__2(tor.bandwidth_group().sv()));

    let mut out = tr_variant::new__2(map);
    convert_outgoing_data(&mut out);
    let mut serde = tr_variant_serde::benc();
    if !serde.to_file(&out, &helper.tor().resume_file()) {
        // [deviation: resume.203]
        helper.tor_mut().error().set_local_error(&bformat!("Unable to save resume file: {}", shim::B(serde.error_.message())));
    }
}

/// BUG-55c (A07-B9): `load` and `save` take references, so a raw (possibly dangling or null) torrent pointer cannot reach them.
///
/// ```compile_fail,E0308
/// use libtransmission::{resume, torrent::*, torrent_ctor::tr_ctor};
/// fn f(tor: *mut tr_torrent, ctor: &tr_ctor) {
///     resume::load(tor, resume::All, ctor);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use libtransmission::{resume, torrent::*};
/// fn f(tor: *mut tr_torrent) {
///     resume::save(tor);
/// }
/// ```
///
/// The reference form compiles:
///
/// ```no_run
/// use libtransmission::{resume, torrent::*, torrent_ctor::tr_ctor};
/// fn f(h: &mut tr_torrent__ResumeHelper, ctor: &tr_ctor) {
///     resume::load(h, resume::All, ctor);
///     resume::save(h);
/// }
/// ```
#[allow(dead_code)]
const BUG55C_RESUME_API_DOC: () = ();
