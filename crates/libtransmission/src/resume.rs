use crate::*;
//@ upstream: libtransmission/resume.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C/C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
use crate::file_piece_map::*;
use crate::interned_string::*;
//|
//| namespace tr_resume
//| {
// [no-equivalent: namespace flattened]
//|
//| using fields_t = uint64_t;
pub type fields_t = u64;
//|
//| auto inline constexpr Downloaded = fields_t{ 1 << 0 };
pub const Downloaded: fields_t = 1 << 0;
//| auto inline constexpr Uploaded = fields_t{ 1 << 1 };
pub const Uploaded: fields_t = 1 << 1;
//| auto inline constexpr Corrupt = fields_t{ 1 << 2 };
pub const Corrupt: fields_t = 1 << 2;
//| auto inline constexpr Peers = fields_t{ 1 << 3 };
pub const Peers: fields_t = 1 << 3;
//| auto inline constexpr Progress = fields_t{ 1 << 4 };
pub const Progress: fields_t = 1 << 4;
//| auto inline constexpr Dnd = fields_t{ 1 << 5 };
pub const Dnd: fields_t = 1 << 5;
//| auto inline constexpr FilePriorities = fields_t{ 1 << 6 };
pub const FilePriorities: fields_t = 1 << 6;
//| auto inline constexpr BandwidthPriority = fields_t{ 1 << 7 };
pub const BandwidthPriority: fields_t = 1 << 7;
//| auto inline constexpr Speedlimit = fields_t{ 1 << 8 };
pub const Speedlimit: fields_t = 1 << 8;
//| auto inline constexpr Run = fields_t{ 1 << 9 };
pub const Run: fields_t = 1 << 9;
//| auto inline constexpr DownloadDir = fields_t{ 1 << 10 };
pub const DownloadDir: fields_t = 1 << 10;
//| auto inline constexpr IncompleteDir = fields_t{ 1 << 11 };
pub const IncompleteDir: fields_t = 1 << 11;
//| auto inline constexpr MaxPeers = fields_t{ 1 << 12 };
pub const MaxPeers: fields_t = 1 << 12;
//| auto inline constexpr AddedDate = fields_t{ 1 << 13 };
pub const AddedDate: fields_t = 1 << 13;
//| auto inline constexpr DoneDate = fields_t{ 1 << 14 };
pub const DoneDate: fields_t = 1 << 14;
//| auto inline constexpr ActivityDate = fields_t{ 1 << 15 };
pub const ActivityDate: fields_t = 1 << 15;
//| auto inline constexpr Ratiolimit = fields_t{ 1 << 16 };
pub const Ratiolimit: fields_t = 1 << 16;
//| auto inline constexpr Idlelimit = fields_t{ 1 << 17 };
pub const Idlelimit: fields_t = 1 << 17;
//| auto inline constexpr TimeSeeding = fields_t{ 1 << 18 };
pub const TimeSeeding: fields_t = 1 << 18;
//| auto inline constexpr TimeDownloading = fields_t{ 1 << 19 };
pub const TimeDownloading: fields_t = 1 << 19;
//| auto inline constexpr Filenames = fields_t{ 1 << 20 };
pub const Filenames: fields_t = 1 << 20;
//| auto inline constexpr Name = fields_t{ 1 << 21 };
pub const Name: fields_t = 1 << 21;
//| auto inline constexpr Labels = fields_t{ 1 << 22 };
pub const Labels: fields_t = 1 << 22;
//| auto inline constexpr Group = fields_t{ 1 << 23 };
pub const Group: fields_t = 1 << 23;
//| auto inline constexpr SequentialDownload = fields_t{ 1 << 24 };
pub const SequentialDownload: fields_t = 1 << 24;
//| auto inline constexpr SequentialDownloadFromPiece = fields_t{ 1 << 25 };
pub const SequentialDownloadFromPiece: fields_t = 1 << 25;
//|
//| auto inline constexpr All = ~fields_t{ 0 };
pub const All: fields_t = !0;
//|
//| fields_t load(tr_torrent* tor, tr_torrent::ResumeHelper& helper, fields_t fields_to_load, tr_ctor const& ctor);
// [no-equivalent: declaration; definition in source section]
//|
//| void save(tr_torrent* tor, tr_torrent::ResumeHelper const& helper);
// [no-equivalent: declaration; definition in source section]
//|
//| } // namespace tr_resume
// [no-equivalent: namespace flattened]
//@ upstream: libtransmission/resume.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::min, std::adjacent_find, std::sort
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring>
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <limits>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/api-compat.h"
use crate::api_compat::*;
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/peer-mgr.h" /* pex */
use crate::peer_mgr::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/resume.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/torrent-ctor.h"
use crate::torrent_ctor::*;
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
//| #include "libtransmission/torrent.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
use crate::values::*;
//|
//| namespace tr_resume
//| {
// [no-equivalent: namespace flattened]
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| constexpr auto MaxRememberedPeers = 200U;
const MaxRememberedPeers: u32 = 200;
//|
//| // ---
//|
//| // How a saved per-file list's entries line up with a torrent's files.
//| enum class FileListAlignment : uint8_t
//| {
//|     ByIndex, // one entry per file, in file order
impl FileListAlignment {
    pub const ByIndex: FileListAlignment = FileListAlignment(0);
}
//|     SkipEmptyFiles, // one entry per nonempty file, in file order
impl FileListAlignment {
    pub const SkipEmptyFiles: FileListAlignment = FileListAlignment(FileListAlignment::ByIndex.0 + 1);
}
//|     Unusable, // no reading pairs the entries up with the files
impl FileListAlignment {
    pub const Unusable: FileListAlignment = FileListAlignment(FileListAlignment::SkipEmptyFiles.0 + 1);
}
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
struct FileListAlignment(pub u8);
//|
//| [[nodiscard]] FileListAlignment file_list_alignment(tr_torrent const* const tor, size_t const n_list)
//| {
fn file_list_alignment(tor: &tr_torrent, n_list: usize) -> FileListAlignment {
//|     auto const n_files = tor->file_count();
let n_files = tor.file_count();
//|
//|     if (n_list == n_files)
//|     {
if n_list == n_files {
//|         return FileListAlignment::ByIndex;
return FileListAlignment::ByIndex;
//|     }
}
//|
//|     // Resume files written before zero-length files were part of a torrent's
//|     // file list are short by exactly those files, so each entry after an
//|     // omitted one sits at a lower position in the list than its file index.
//|     // Skipping the zero-length files while walking the list realigns them.
//|     auto n_empty_files = size_t{};
let mut n_empty_files: usize = 0;
//|     for (tr_file_index_t i = 0; i < n_files; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; while i < n_files {
//|         if (tor->file_size(i) == 0U)
//|         {
if tor.file_size(i) == 0 {
//|             ++n_empty_files;
n_empty_files = n_empty_files.wrapping_add(1);
//|         }
}
//|     }
i = i.wrapping_add(1); } }
//|
//|     if (n_list + n_empty_files == n_files)
//|     {
if n_list.wrapping_add(n_empty_files) == n_files {
//|         return FileListAlignment::SkipEmptyFiles;
return FileListAlignment::SkipEmptyFiles;
//|     }
}
//|
//|     // A list of any other length can't be paired up with the files, so none
//|     // of it can be applied: a partial mapping would give file indices other
//|     // files' settings.
//|     return FileListAlignment::Unusable;
return FileListAlignment::Unusable;
//| }
}
//|
//| // Whether a list with this alignment has an entry for this file. Zero-length
//| // files have none in a list that was written without them.
//| [[nodiscard]] bool file_has_list_entry(
//|     tr_torrent const* const tor,
//|     FileListAlignment const alignment,
//|     tr_file_index_t const file_index)
//| {
fn file_has_list_entry(tor: &tr_torrent, alignment: FileListAlignment, file_index: tr_file_index_t) -> bool {
//|     return alignment != FileListAlignment::SkipEmptyFiles || tor->file_size(file_index) != 0U;
return alignment != FileListAlignment::SkipEmptyFiles || tor.file_size(file_index) != 0;
//| }
}
//|
//| // ---
//|
//| void save_peers(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_peers(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     if (auto const pex = tr_peerMgrGetPeers(tor, TR_AF_INET, TR_PEERS_INTERESTING, MaxRememberedPeers); !std::empty(pex))
//|     {
{ let pex = tr_peerMgrGetPeers(&*tor, TR_AF_INET.0, TR_PEERS_INTERESTING, MaxRememberedPeers as usize);
if !pex.is_empty() {
//|         map.insert_or_assign(TR_KEY_peers2, tr_pex::to_variant(std::data(pex), std::size(pex)));
map.insert_or_assign(TR_KEY_peers2, tr_pex::to_variant__2(&pex));
//|     }
} }
//|
//|     if (auto const pex = tr_peerMgrGetPeers(tor, TR_AF_INET6, TR_PEERS_INTERESTING, MaxRememberedPeers); !std::empty(pex))
//|     {
{ let pex = tr_peerMgrGetPeers(&*tor, TR_AF_INET6.0, TR_PEERS_INTERESTING, MaxRememberedPeers as usize);
if !pex.is_empty() {
//|         map.insert_or_assign(TR_KEY_peers2_6, tr_pex::to_variant(std::data(pex), std::size(pex)));
map.insert_or_assign(TR_KEY_peers2_6, tr_pex::to_variant__2(&pex));
//|     }
} }
//| }
}
//|
//| size_t add_peers(tr_torrent* tor, tr_variant::Vector const& l)
//| {
fn add_peers(tor: *mut tr_torrent, l: &tr_variant__Vector) -> usize {
//|     auto const n_pex = std::min(std::size(l), size_t{ MaxRememberedPeers });
let n_pex = std::cmp::min(l.len(), MaxRememberedPeers as usize);
//|     auto const pex = tr_pex::from_variant(std::data(l), n_pex);
let pex = tr_pex::from_variant(&l[..n_pex]);
//|     return tr_peerMgrAddPex(tor, TR_PEER_FROM_RESUME, std::data(pex), std::size(pex));
// SAFETY: tor is the live torrent being loaded, and the slice is the whole of pex (BUG-55b).
return unsafe { tr_peerMgrAddPex(tor, TR_PEER_FROM_RESUME, &pex) };
//| }
}
//|
//| auto load_peers(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_peers(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto ret = tr_resume::fields_t{};
let mut ret: fields_t = 0;
//|
//|     if (auto const* l = map.find_if<tr_variant::Vector>(TR_KEY_peers2); l != nullptr)
//|     {
{ let l = map.find_if__2::<tr_variant__Vector>(TR_KEY_peers2);
if l.is_some() {
//|         auto const num_added = add_peers(tor, *l);
let num_added = add_peers(tor, l.unwrap());
//|         tr_logAddTraceTor(tor, fmt::format("Loaded {} IPv4 peers from resume file", num_added));
// [deviation: resume.100]
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this statement.
unsafe { tr_logAddTraceTor!(*tor, bformat!("Loaded {} IPv4 peers from resume file", num_added)); }
//|         ret = tr_resume::Peers;
ret = Peers;
//|     }
} }
//|
//|     if (auto const* l = map.find_if<tr_variant::Vector>(TR_KEY_peers2_6))
//|     {
{ let l = map.find_if__2::<tr_variant__Vector>(TR_KEY_peers2_6);
if l.is_some() {
//|         auto const num_added = add_peers(tor, *l);
let num_added = add_peers(tor, l.unwrap());
//|         tr_logAddTraceTor(tor, fmt::format("Loaded {} IPv6 peers from resume file", num_added));
// [deviation: resume.101]
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this statement.
unsafe { tr_logAddTraceTor!(*tor, bformat!("Loaded {} IPv6 peers from resume file", num_added)); }
//|         ret = tr_resume::Peers;
ret = Peers;
//|     }
} }
//|
//|     return ret;
return ret;
//| }
}
//|
//| // ---
//|
//| void save_labels(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_labels(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     auto const& labels = tor->labels();
let labels = tor.labels();
//|     auto list = tr_variant::Vector{};
let mut list: tr_variant__Vector = Vec::new();
//|     list.reserve(std::size(labels));
list.reserve(labels.len());
//|     for (auto const& label : labels)
//|     {
for label in labels.iter() {
//|         list.emplace_back(tr_variant::unmanaged_string(label.sv()));
// [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
list.push(tr_variant::new__2(label.sv()));
//|     }
}
//|     map.insert_or_assign(TR_KEY_labels, std::move(list));
map.insert_or_assign(TR_KEY_labels, list);
//| }
}
//|
//| tr_resume::fields_t load_labels(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_labels(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto const* const list = map.find_if<tr_variant::Vector>(TR_KEY_labels);
let list = map.find_if__2::<tr_variant__Vector>(TR_KEY_labels);
//|     if (list == nullptr)
//|     {
if list.is_none() {
//|         return {};
return 0;
//|     }
}
//|
//|     auto labels = tr_torrent::labels_t{};
let mut labels: tr_torrent__labels_t = Vec::new();
//|     labels.reserve(std::size(*list));
labels.reserve(list.unwrap().len());
//|     for (auto const& var : *list)
//|     {
for var in list.unwrap().iter() {
//|         if (auto sv = var.value_if<std::string_view>(); sv && !std::empty(*sv))
//|         {
{ let sv = var.value_if__2::<&[u8]>(); if sv.is_some() && !sv.unwrap().is_empty() {
//|             labels.emplace_back(*sv);
labels.push(tr_interned_string::new__3(sv.unwrap()));
//|         }
} }
//|     }
}
//|
//|     tor->set_labels(labels);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_labels(&labels) };
//|     return tr_resume::Labels;
return Labels;
//| }
}
//|
//| // ---
//|
//| void save_group(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_group(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     map.insert_or_assign(TR_KEY_group, tr_variant::unmanaged_string(tor->bandwidth_group()));
// [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
map.insert_or_assign(TR_KEY_group, tr_variant::new__2(tor.bandwidth_group().sv()));
//| }
}
//|
//| tr_resume::fields_t load_group(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_group(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     if (auto const sv = map.value_if<std::string_view>(TR_KEY_group); sv && !std::empty(*sv))
//|     {
{ let sv = map.value_if::<&[u8]>(TR_KEY_group); if sv.is_some() && !sv.unwrap().is_empty() {
//|         tor->set_bandwidth_group(*sv);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_bandwidth_group(sv.unwrap()) };
//|         return tr_resume::Group;
return Group;
//|     }
} }
//|
//|     return {};
return 0;
//| }
}
//|
//| // ---
//|
//| void save_dnd(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_dnd(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     auto const n = tor->file_count();
let n = tor.file_count();
//|     auto list = tr_variant::Vector{};
let mut list: tr_variant__Vector = Vec::new();
//|     list.reserve(n);
list.reserve(n);
//|     for (tr_file_index_t i = 0; i < n; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; while i < n {
//|         list.emplace_back(!tr_torrentFile(tor, i).wanted);
list.push(tr_variant::new__2(!tr_torrentFile(tor, i).wanted));
//|     }
i = i.wrapping_add(1); } }
//|     map.insert_or_assign(TR_KEY_dnd, std::move(list));
map.insert_or_assign(TR_KEY_dnd, list);
//| }
}
//|
//| tr_resume::fields_t load_dnd(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_dnd(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto const* const list = map.find_if<tr_variant::Vector>(TR_KEY_dnd);
let list = map.find_if__2::<tr_variant__Vector>(TR_KEY_dnd);
//|     if (list == nullptr)
//|     {
if list.is_none() {
//|         tr_logAddDebugTor(tor, "Couldn't load DND flags.");
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this statement.
unsafe { tr_logAddDebugTor!(*tor, b"Couldn't load DND flags.".to_vec()); }
//|         return {};
return 0;
//|     }
}
//|
//|     auto const n = tor->file_count();
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
let n = unsafe { (*tor).file_count() };
//|     auto const n_list = std::size(*list);
let n_list = list.unwrap().len();
//|     auto const alignment = file_list_alignment(tor, n_list);
// SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
let alignment = file_list_alignment(unsafe { &*tor }, n_list);
//|
//|     if (alignment == FileListAlignment::Unusable)
//|     {
if alignment == FileListAlignment::Unusable {
//|         return {};
return 0;
//|     }
}
//|
//|     auto wanted = std::vector<tr_file_index_t>{};
let mut wanted: Vec<tr_file_index_t> = Vec::new();
//|     auto unwanted = std::vector<tr_file_index_t>{};
let mut unwanted: Vec<tr_file_index_t> = Vec::new();
//|     wanted.reserve(n);
wanted.reserve(n);
//|     unwanted.reserve(n);
unwanted.reserve(n);
//|
//|     for (tr_file_index_t i = 0, pos = 0; i < n; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; let mut pos: tr_file_index_t = 0; while i < n {
//|         // A file with no entry is wanted: it is zero-length, so there is no
//|         // download to opt out of, and that is what a fresh torrent gives it.
//|         auto dnd = false;
let mut dnd = false;
//|         if (file_has_list_entry(tor, alignment, i))
//|         {
// SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
if file_has_list_entry(unsafe { &*tor }, alignment, i) {
//|             dnd = (*list)[pos++].value_if<bool>().value_or(false);
dnd = { let __pos = pos; pos = pos.wrapping_add(1); list.unwrap()[__pos].value_if__2::<bool>().unwrap_or(false) };
//|         }
}
//|
//|         (dnd ? unwanted : wanted).push_back(i);
if dnd { unwanted.push(i); } else { wanted.push(i); }
//|     }
i = i.wrapping_add(1); } }
//|
//|     tor->init_files_wanted(std::data(unwanted), std::size(unwanted), false);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).init_files_wanted(unwanted.as_ptr(), unwanted.len(), false) };
//|     tor->init_files_wanted(std::data(wanted), std::size(wanted), true);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).init_files_wanted(wanted.as_ptr(), wanted.len(), true) };
//|
//|     return tr_resume::Dnd;
return Dnd;
//| }
}
//|
//| // ---
//|
impl tr_variant__Val for tr_priority_t {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//| void save_file_priorities(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_file_priorities(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     auto const n = tor->file_count();
let n = tor.file_count();
//|     auto list = tr_variant::Vector{};
let mut list: tr_variant__Vector = Vec::new();
//|     list.reserve(n);
list.reserve(n);
//|     for (tr_file_index_t i = 0; i < n; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; while i < n {
//|         list.emplace_back(tr_torrentFile(tor, i).priority);
list.push(tr_variant::new__2(tr_torrentFile(tor, i).priority));
//|     }
i = i.wrapping_add(1); } }
//|     map.insert_or_assign(TR_KEY_priority, std::move(list));
map.insert_or_assign(TR_KEY_priority, list);
//| }
}
//|
//| tr_resume::fields_t load_file_priorities(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_file_priorities(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto const* const list = map.find_if<tr_variant::Vector>(TR_KEY_priority);
let list = map.find_if__2::<tr_variant__Vector>(TR_KEY_priority);
//|     if (list == nullptr)
//|     {
if list.is_none() {
//|         return {};
return 0;
//|     }
}
//|
//|     auto const n = tor->file_count();
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
let n = unsafe { (*tor).file_count() };
//|     auto const n_list = std::size(*list);
let n_list = list.unwrap().len();
//|     auto const alignment = file_list_alignment(tor, n_list);
// SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
let alignment = file_list_alignment(unsafe { &*tor }, n_list);
//|
//|     if (alignment == FileListAlignment::Unusable)
//|     {
if alignment == FileListAlignment::Unusable {
//|         return {};
return 0;
//|     }
}
//|
//|     // A file with no entry keeps the priority a fresh torrent gives it.
//|     for (tr_file_index_t i = 0, pos = 0; i < n; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; let mut pos: tr_file_index_t = 0; while i < n { 'cont: {
//|         if (!file_has_list_entry(tor, alignment, i))
//|         {
// SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
if !file_has_list_entry(unsafe { &*tor }, alignment, i) {
//|             continue;
break 'cont;
//|         }
}
//|
//|         if (auto const priority = (*list)[pos++].value_if<int64_t>(); priority)
//|         {
{ let priority = { let __pos = pos; pos = pos.wrapping_add(1); list.unwrap()[__pos].value_if__2::<i64>().and_then(|v| i8::try_from(v).ok()) }; if priority.is_some() { // [deviation: resume.502]
//|             tor->set_file_priority(i, static_cast<tr_priority_t>(*priority));
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_file_priority(i, tr_priority_t(priority.unwrap())) };
//|         }
} }
//|     }
} i = i.wrapping_add(1); } }
//|
//|     return tr_resume::FilePriorities;
return FilePriorities;
//| }
}
//|
//| // ---
//|
//| tr_variant::Map save_single_speed_limit(tr_torrent const* tor, tr_direction dir)
//| {
fn save_single_speed_limit(tor: &tr_torrent, dir: tr_direction) -> tr_variant__Map {
//|     auto map = tr_variant::Map{ 3 };
let mut map = tr_variant__Map::new__2(3);
//|     map.try_emplace(TR_KEY_speed_Bps, tor->speed_limit(dir).base_quantity());
map.try_emplace(TR_KEY_speed_Bps, tor.speed_limit(dir).base_quantity());
//|     map.try_emplace(TR_KEY_use_global_speed_limit, tor->uses_session_limits());
map.try_emplace(TR_KEY_use_global_speed_limit, tor.uses_session_limits());
//|     map.try_emplace(TR_KEY_use_speed_limit, tor->uses_speed_limit(dir));
map.try_emplace(TR_KEY_use_speed_limit, tor.uses_speed_limit(dir));
//|     return map;
return map;
//| }
}
//|
//| void save_speed_limits(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_speed_limits(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     map.insert_or_assign(TR_KEY_speed_limit_down, save_single_speed_limit(tor, TR_DOWN));
map.insert_or_assign(TR_KEY_speed_limit_down, save_single_speed_limit(tor, TR_DOWN));
//|     map.insert_or_assign(TR_KEY_speed_limit_up, save_single_speed_limit(tor, TR_UP));
map.insert_or_assign(TR_KEY_speed_limit_up, save_single_speed_limit(tor, TR_UP));
//| }
}
//|
impl tr_variant__Val for tr_ratiolimit {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//| void save_ratio_limits(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_ratio_limits(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     auto d = tr_variant::Map{ 2 };
let mut d = tr_variant__Map::new__2(2);
//|     d.try_emplace(TR_KEY_ratio_limit, tor->seed_ratio());
d.try_emplace(TR_KEY_ratio_limit, tor.seed_ratio() as f64);
//|     d.try_emplace(TR_KEY_ratio_mode, tor->seed_ratio_mode());
d.try_emplace(TR_KEY_ratio_mode, tor.seed_ratio_mode());
//|     map.insert_or_assign(TR_KEY_ratio_limit, std::move(d));
map.insert_or_assign(TR_KEY_ratio_limit, d);
//| }
}
//|
impl tr_variant__Val for tr_idlelimit {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//| void save_idle_limits(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_idle_limits(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     auto d = tr_variant::Map{ 2 };
let mut d = tr_variant__Map::new__2(2);
//|     d.try_emplace(TR_KEY_idle_limit, tor->idle_limit_minutes());
d.try_emplace(TR_KEY_idle_limit, tor.idle_limit_minutes());
//|     d.try_emplace(TR_KEY_idle_mode, tor->idle_limit_mode());
d.try_emplace(TR_KEY_idle_mode, tor.idle_limit_mode());
//|     map.insert_or_assign(TR_KEY_idle_limit, std::move(d));
map.insert_or_assign(TR_KEY_idle_limit, d);
//| }
}
//|
//| void load_single_speed_limit(tr_variant::Map const& map, tr_direction dir, tr_torrent* tor)
//| {
fn load_single_speed_limit(map: &tr_variant__Map, dir: tr_direction, tor: *mut tr_torrent) {
//|     if (auto const i = map.value_if<int64_t>(TR_KEY_speed_Bps))
//|     {
{ let i = map.value_if::<i64>(TR_KEY_speed_Bps); if i.is_some() {
//|         tor->set_speed_limit(dir, Speed{ *i, Speed::Units::Byps });
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_speed_limit(dir, Speed::new__3(i.unwrap(), SpeedUnits::Byps)) };
//|     }
}
//|     else if (auto const i2 = map.value_if<int64_t>(TR_KEY_speed); i2)
//|     {
else { let i2 = map.value_if::<i64>(TR_KEY_speed); if i2.is_some() {
//|         tor->set_speed_limit(dir, Speed{ *i2, Speed::Units::KByps });
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_speed_limit(dir, Speed::new__3(i2.unwrap(), SpeedUnits::KByps)) };
//|     }
} } }
//|
//|     if (auto const b = map.value_if<bool>(TR_KEY_use_speed_limit))
//|     {
{ let b = map.value_if::<bool>(TR_KEY_use_speed_limit); if b.is_some() {
//|         tor->use_speed_limit(dir, *b);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).use_speed_limit(dir, b.unwrap()) };
//|     }
} }
//|
//|     if (auto const b = map.value_if<bool>(TR_KEY_use_global_speed_limit))
//|     {
{ let b = map.value_if::<bool>(TR_KEY_use_global_speed_limit); if b.is_some() {
//|         tr_torrentUseSessionLimits(tor, *b);
tr_torrentUseSessionLimits(torrent_from_ptr_mut(tor), b.unwrap());
//|     }
} }
//| }
}
//|
//| auto load_speed_limits(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_speed_limits(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto ret = tr_resume::fields_t{};
let mut ret: fields_t = 0;
//|
//|     if (auto const* child = map.find_if<tr_variant::Map>(TR_KEY_speed_limit_up))
//|     {
{ let child = map.find_if__2::<tr_variant__Map>(TR_KEY_speed_limit_up); if child.is_some() {
//|         load_single_speed_limit(*child, TR_UP, tor);
load_single_speed_limit(child.unwrap(), TR_UP, tor);
//|         ret = tr_resume::Speedlimit;
ret = Speedlimit;
//|     }
} }
//|
//|     if (auto const* child = map.find_if<tr_variant::Map>(TR_KEY_speed_limit_down))
//|     {
{ let child = map.find_if__2::<tr_variant__Map>(TR_KEY_speed_limit_down); if child.is_some() {
//|         load_single_speed_limit(*child, TR_DOWN, tor);
load_single_speed_limit(child.unwrap(), TR_DOWN, tor);
//|         ret = tr_resume::Speedlimit;
ret = Speedlimit;
//|     }
} }
//|
//|     return ret;
return ret;
//| }
}
//|
//| tr_resume::fields_t load_ratio_limits(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_ratio_limits(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto const* const d = map.find_if<tr_variant::Map>(TR_KEY_ratio_limit);
let d = map.find_if__2::<tr_variant__Map>(TR_KEY_ratio_limit);
//|     if (d == nullptr)
//|     {
if d.is_none() {
//|         return {};
return 0;
//|     }
}
//|
//|     if (auto const dratio = d->value_if<double>(TR_KEY_ratio_limit))
//|     {
{ let dratio = d.unwrap().value_if::<f64>(TR_KEY_ratio_limit); if dratio.is_some() {
//|         tor->set_seed_ratio(*dratio);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_seed_ratio(dratio.unwrap()) };
//|     }
} }
//|
//|     if (auto const i = d->value_if<int64_t>(TR_KEY_ratio_mode))
//|     {
{ let i = d.unwrap().value_if::<i64>(TR_KEY_ratio_mode).and_then(|v| u8::try_from(v).ok()); if i.is_some() { // [deviation: resume.502]
//|         tor->set_seed_ratio_mode(static_cast<tr_ratiolimit>(*i));
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_seed_ratio_mode(tr_ratiolimit(i.unwrap())) };
//|     }
} }
//|
//|     return tr_resume::Ratiolimit;
return Ratiolimit;
//| }
}
//|
//| tr_resume::fields_t load_idle_limits(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_idle_limits(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto const* const d = map.find_if<tr_variant::Map>(TR_KEY_idle_limit);
let d = map.find_if__2::<tr_variant__Map>(TR_KEY_idle_limit);
//|     if (d == nullptr)
//|     {
if d.is_none() {
//|         return {};
return 0;
//|     }
}
//|
//|     if (auto const imin = d->value_if<int64_t>(TR_KEY_idle_limit))
//|     {
{ let imin = d.unwrap().value_if::<i64>(TR_KEY_idle_limit).and_then(|v| u16::try_from(v).ok()); if imin.is_some() { // [deviation: resume.502]
//|         tor->set_idle_limit_minutes(*imin);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_idle_limit_minutes(imin.unwrap()) };
//|     }
} }
//|
//|     if (auto const i = d->value_if<int64_t>(TR_KEY_idle_mode))
//|     {
{ let i = d.unwrap().value_if::<i64>(TR_KEY_idle_mode).and_then(|v| u8::try_from(v).ok()); if i.is_some() { // [deviation: resume.502]
//|         tor->set_idle_limit_mode(static_cast<tr_idlelimit>(*i));
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_idle_limit_mode(tr_idlelimit(i.unwrap())) };
//|     }
} }
//|
//|     return tr_resume::Idlelimit;
return Idlelimit;
//| }
}
//|
//| // ---
//|
//| void save_name(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_name(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     map.insert_or_assign(TR_KEY_name, tr_variant::unmanaged_string(tor->name()));
// [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
map.insert_or_assign(TR_KEY_name, tr_variant::new__2(tor.name().as_slice()));
//| }
}
//|
//| tr_resume::fields_t load_name(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_name(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto const o_name = map.value_if<std::string_view>(TR_KEY_name);
let o_name = map.value_if::<&[u8]>(TR_KEY_name);
//|     if (!o_name)
//|     {
if o_name.is_none() {
//|         return {};
return 0;
//|     }
}
//|
//|     auto const& name = tr_strv_strip(*o_name);
let name = tr_strv_strip(o_name.unwrap());
//|     if (std::empty(name))
//|     {
if name.is_empty() {
//|         return {};
return 0;
//|     }
}
//|
//|     tor->set_name(name);
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
unsafe { (*tor).set_name(name) };
//|
//|     return tr_resume::Name;
return Name;
//| }
}
//|
//| // ---
//|
//| void save_filenames(tr_variant::Map& map, tr_torrent const* tor)
//| {
fn save_filenames(map: &mut tr_variant__Map, tor: &tr_torrent) {
//|     auto const n = tor->file_count();
let n = tor.file_count();
//|     auto list = tr_variant::Vector{};
let mut list = tr_variant__Vector::new();
//|     list.reserve(n);
list.reserve(n);
//|     for (tr_file_index_t i = 0; i < n; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; while i < n {
//|         list.emplace_back(tr_variant::unmanaged_string(tor->file_subpath(i)));
// [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
list.push(tr_variant::new__2(tor.file_subpath(i).as_slice()));
//|     }
i = i.wrapping_add(1); } }
//|     map.insert_or_assign(TR_KEY_files, std::move(list));
map.insert_or_assign(TR_KEY_files, list);
//| }
}
//|
//| tr_resume::fields_t load_filenames(tr_variant::Map const& map, tr_torrent* tor)
//| {
fn load_filenames(map: &tr_variant__Map, tor: *mut tr_torrent) -> fields_t {
//|     auto const* const list = map.find_if<tr_variant::Vector>(TR_KEY_files);
let list = map.find_if__2::<tr_variant__Vector>(TR_KEY_files);
//|     if (list == nullptr)
//|     {
if list.is_none() {
//|         return {};
return 0;
//|     }
}
//|
//|     auto const n_files = tor->file_count();
// SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
let n_files = unsafe { (*tor).file_count() };
//|     auto const n_list = std::size(*list);
let n_list = list.unwrap().len();
//|     auto const alignment = file_list_alignment(tor, n_list);
// SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
let alignment = file_list_alignment(unsafe { &*tor }, n_list);
//|
//|     if (alignment == FileListAlignment::Unusable)
//|     {
if alignment == FileListAlignment::Unusable {
//|         return {};
return 0;
//|     }
}
//|
//|     // The pathname each file would end up with. The mapping is built in full
//|     // before any of it is applied, since a duplicate can turn up at any
//|     // position and the entries before it would already be on their files.
//|     auto subpaths = std::vector<std::string_view>{};
let mut subpaths: Vec<*const [u8]> = Vec::new();
//|     subpaths.reserve(n_files);
subpaths.reserve(n_files);
//|     for (tr_file_index_t i = 0, pos = 0; i < n_files; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; let mut pos: tr_file_index_t = 0; while i < n_files {
//|         // A file with no entry, or whose entry isn't a usable pathname,
//|         // keeps the pathname its metainfo gave it.
//|         auto subpath = std::string_view{ tor->file_subpath(i) };
    // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
let mut subpath: *const [u8] = unsafe { (*tor).file_subpath(i) }.as_slice();
//|
//|         if (file_has_list_entry(tor, alignment, i))
//|         {
    // SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
if file_has_list_entry(unsafe { &*tor }, alignment, i) {
//|             if (auto const sv = (*list)[pos++].value_if<std::string_view>(); sv && !std::empty(*sv))
//|             {
        { let sv = { let __pos = pos; pos = pos.wrapping_add(1); list.unwrap()[__pos].value_if__2::<&[u8]>() }; if sv.is_some() && !sv.unwrap().is_empty() {
//|                 subpath = *sv;
            subpath = sv.unwrap() as *const [u8];
//|             }
        } }
//|         }
}
//|
//|         subpaths.push_back(subpath);
subpaths.push(subpath);
//|     }
i = i.wrapping_add(1); } }
//|
//|     // Two files sharing a pathname share one file on disk, but the open-file
//|     // cache keys on file index, so each gets its own descriptor and they
//|     // write over each other. A torrent's own file list can't name a file
//|     // twice, so a duplicate is the saved list's, and the rest of that list is
//|     // no more trustworthy than the part that collided.
//|     auto sorted = subpaths;
let mut sorted = subpaths.clone();
//|     std::sort(std::begin(sorted), std::end(sorted));
// SAFETY: every entry of sorted points at a list entry or a metainfo subpath that outlives this call.
sorted.sort_unstable_by(|a, b| unsafe { (&**a).cmp(&**b) });
//|     if (auto const dupe = std::adjacent_find(std::begin(sorted), std::end(sorted)); dupe != std::end(sorted))
//|     {
{
    // [gap: stl adjacent_find]
    // SAFETY: every entry of sorted points at a list entry or a metainfo subpath that outlives this call.
let dupe: usize = sorted.windows(2).position(|w| unsafe { (&*w[0]) == (&*w[1]) }).unwrap_or(sorted.len());
if dupe != sorted.len() {
//|         tr_logAddWarnTor(
//|             tor,
//|             fmt::format(
//|                 "Not using the filenames saved for this torrent: they give '{:s}' to more than one file. "
//|                 "Using the filenames from the torrent instead; the saved ones are in '{:s}' until it is written over.",
//|                 *dupe,
//|                 tor->resume_file()));
        // SAFETY: sorted[dupe] points at a list entry or a metainfo subpath that outlives this call.
        let dupe_sv: &[u8] = unsafe { &*sorted[dupe] };
        // [deviation: resume.150]
        // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this statement.
        unsafe { tr_logAddWarnTor!(*tor, bformat!("Not using the filenames saved for this torrent: they give '{}' to more than one file. Using the filenames from the torrent instead; the saved ones are in '{}' until it is written over.", B(dupe_sv), B(&(*tor).resume_file()))); }
//|         return {};
        return 0;
//|     }
}
}
//|
//|     for (tr_file_index_t i = 0; i < n_files; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; while i < n_files {
//|         if (auto const subpath = subpaths[i]; subpath != tor->file_subpath(i))
//|         {
{
        // SAFETY: subpaths[i] points at a list entry or a metainfo subpath that outlives this call.
        let subpath: &[u8] = unsafe { &*subpaths[i] };
        // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
        if subpath != unsafe { (*tor).file_subpath(i) } {
//|             tor->set_file_subpath(i, subpath);
            // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
            unsafe { (*tor).set_file_subpath(i, subpath) };
//|         }
        } }
//|     }
i = i.wrapping_add(1); } }
//|
//|     return tr_resume::Filenames;
return Filenames;
//| }
}
//|
//| // ---
//|
//| tr_variant bitfield_to_raw(tr_bitfield const& b)
//| {
fn bitfield_to_raw(b: &tr_bitfield) -> tr_variant {
//|     if (b.has_none() || std::empty(b))
//|     {
if b.has_none() || b.empty() {
//|         return tr_variant::unmanaged_string("none"sv);
return tr_variant::unmanaged_string(sv!("none"));
//|     }
}
//|
//|     if (b.has_all())
//|     {
if b.has_all() {
//|         return tr_variant::unmanaged_string("all"sv);
return tr_variant::unmanaged_string(sv!("all"));
//|     }
}
//|
//|     return tr_variant::make_raw(b.raw());
return tr_variant::make_raw__2(&b.raw());
//| }
}
//|
//| void raw_to_bitfield(tr_bitfield& bitfield, std::string_view const raw)
//| {
fn raw_to_bitfield(bitfield: &mut tr_bitfield, raw: &[u8]) {
//|     if (std::empty(raw) || raw == "none"sv)
//|     {
if raw.is_empty() || raw == sv!("none") {
//|         bitfield.set_has_none();
bitfield.set_has_none();
//|     }
}
//|     else if (raw == "all"sv)
//|     {
else if raw == sv!("all") {
//|         bitfield.set_has_all();
bitfield.set_has_all();
//|     }
}
//|     else
//|     {
else {
//|         bitfield.set_raw(reinterpret_cast<uint8_t const*>(std::data(raw)), std::size(raw));
bitfield.set_raw(raw.as_ptr(), raw.len());
//|     }
}
//| }
}
//|
//| void save_progress(tr_variant::Map& map, tr_torrent::ResumeHelper const& helper)
//| {
fn save_progress(map: &mut tr_variant__Map, helper: &tr_torrent__ResumeHelper) {
//|     auto prog = tr_variant::Map{ 3 };
let mut prog = tr_variant__Map::new__2(3);
//|
//|     // add the mtimes
//|     auto const& mtimes = helper.file_mtimes();
let mtimes = helper.file_mtimes();
//|     auto const n = std::size(mtimes);
let n = mtimes.len();
//|     auto l = tr_variant::Vector{};
let mut l = tr_variant__Vector::new();
//|     l.reserve(n);
l.reserve(n);
//|     for (auto const& mtime : mtimes)
//|     {
for mtime in mtimes.iter() {
//|         l.emplace_back(mtime);
l.push(tr_variant::new__2(*mtime));
//|     }
}
//|     prog.try_emplace(TR_KEY_mtimes, std::move(l));
prog.try_emplace(TR_KEY_mtimes, l);
//|
//|     // add the 'checked pieces' bitfield
//|     prog.try_emplace(TR_KEY_pieces, bitfield_to_raw(helper.checked_pieces()));
prog.try_emplace(TR_KEY_pieces, bitfield_to_raw(helper.checked_pieces()));
//|
//|     // add the blocks bitfield
//|     prog.try_emplace(TR_KEY_blocks, bitfield_to_raw(helper.blocks()));
prog.try_emplace(TR_KEY_blocks, bitfield_to_raw(&helper.blocks())); // [p6-fix: completion-state]
//|
//|     map.insert_or_assign(TR_KEY_progress, std::move(prog));
map.insert_or_assign(TR_KEY_progress, prog);
//| }
}
//|
//| /*
//|  * Transmission has iterated through a few strategies here, so the
//|  * code has some added complexity to support older approaches.
//|  *
//|  * Current approach: 'progress' is a dict with two entries:
//|  * - 'pieces' a bitfield for whether each piece has been checked.
//|  * - 'mtimes', an array of per-file timestamps
//|  * On startup, 'pieces' is loaded. Then we check to see if the disk
//|  * mtimes differ from the 'mtimes' list. Changed files have their
//|  * pieces cleared from the bitset.
//|  *
//|  * Second approach (2.20 - 3.00): the 'progress' dict had a
//|  * 'time_checked' entry which was a list with file_count items.
//|  * Each item was either a list of per-piece timestamps, or a
//|  * single timestamp if either all or none of the pieces had been
//|  * tested more recently than the file's mtime.
//|  *
//|  * First approach (pre-2.20) had an "mtimes" list identical to
//|  * the current approach, but not the 'pieces' bitfield.
//|  */
//| tr_resume::fields_t load_progress(tr_variant::Map const& map, tr_torrent* tor, tr_torrent::ResumeHelper& helper)
//| {
fn load_progress(map: &tr_variant__Map, tor: *mut tr_torrent, helper: &mut tr_torrent__ResumeHelper) -> fields_t {
//|     auto const* const prog = map.find_if<tr_variant::Map>(TR_KEY_progress);
    let prog = map.find_if__2::<tr_variant__Map>(TR_KEY_progress);
//|     if (prog == nullptr)
//|     {
    if prog.is_none() {
//|         return {};
        return 0;
//|     }
    }
//|
//|     /// CHECKED PIECES
//|
//|     auto checked = tr_bitfield{ tor->piece_count() };
    // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
    let mut checked = tr_bitfield::new(unsafe { (*tor).piece_count() } as usize);
//|     auto mtimes = std::vector<time_t>{};
    let mut mtimes: Vec<i64> = Vec::new();
//|     auto const n_files = tor->file_count();
    // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
    let n_files = unsafe { (*tor).file_count() };
//|     mtimes.reserve(n_files);
    mtimes.reserve(n_files);
//|
//|     // try to load mtimes
//|     if (auto const* l = prog->find_if<tr_variant::Vector>(TR_KEY_mtimes); l != nullptr)
//|     {
    { let l = prog.unwrap().find_if__2::<tr_variant__Vector>(TR_KEY_mtimes); if l.is_some() {
//|         for (auto const& var : *l)
//|         {
        for var in l.unwrap().iter() {
//|             auto const t = var.value_if<int64_t>();
            let t = var.value_if__2::<i64>();
//|             if (!t)
//|             {
            if t.is_none() {
//|                 break;
                break;
//|             }
            }
//|
//|             mtimes.push_back(*t);
            mtimes.push(t.unwrap());
//|         }
        }
//|     }
    } }
//|
//|     // try to load the piece-checked bitfield
//|     if (auto const sv = prog->value_if<std::string_view>(TR_KEY_pieces); sv)
//|     {
    { let sv = prog.unwrap().value_if::<&[u8]>(TR_KEY_pieces); if sv.is_some() {
//|         raw_to_bitfield(checked, *sv);
        raw_to_bitfield(&mut checked, sv.unwrap());
//|     }
    } }
//|
//|     // maybe it's a .resume file from [2.20 - 3.00] with the per-piece mtimes
//|     if (auto const* l = prog->find_if<tr_variant::Vector>(TR_KEY_time_checked); l != nullptr)
//|     {
    { let l = prog.unwrap().find_if__2::<tr_variant__Vector>(TR_KEY_time_checked); if l.is_some() {
//|         for (tr_file_index_t fi = 0, n_l = std::min(n_files, std::size(*l)); fi < n_l; ++fi)
//|         {
        { let mut fi: tr_file_index_t = 0; let n_l = std::cmp::min(n_files, l.unwrap().len()); while fi < n_l {
//|             auto const& b = (*l)[fi];
            let b = &l.unwrap()[fi];
//|             auto time_checked = time_t{};
            let mut time_checked: i64 = 0;
//|
//|             if (auto const t = b.value_if<int64_t>(); t)
//|             {
            { let t = b.value_if__2::<i64>(); if t.is_some() {
//|                 time_checked = static_cast<time_t>(*t);
                time_checked = t.unwrap();
//|             }
            } else {
//|             else if (auto const* ll = b.get_if<tr_variant::Vector>(); ll != nullptr)
//|             {
                let ll = b.get_if__2::<tr_variant__Vector>(); if ll.is_some() {
//|                 // The first element (idx 0) stores a base value for all piece timestamps,
//|                 // which would be the value of the smallest piece timestamp minus 1.
//|                 //
//|                 // The rest of the elements are the timestamp of each piece, stored as
//|                 // an offset to the base value.
//|                 // i.e. idx 1 <-> piece 0, idx 2 <-> piece 1, ...
//|                 //      timestamp of piece n = idx 0 + idx n+1
//|                 //
//|                 // Pieces that haven't been checked will have a timestamp offset of 0.
//|                 // They can be differentiated from the oldest checked piece(s) since the
//|                 // offset for any checked pieces will be at least 1.
//|
//|                 auto const base = (*ll)[0].value_if<int64_t>().value_or(0);
                // [upstream-bug: UB-resume-150]
                // [deviation: resume.501]
                // [p6-fix: UB-resume-150] an empty list has no base element: base 0
                let base = ll.unwrap().first().and_then(|v| v.value_if__2::<i64>()).unwrap_or(0);
//|
//|                 auto const [piece_begin, piece_end] = tor->piece_span_for_file(fi);
                // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
                let tr_file_piece_map__piece_span_t { begin: piece_begin, end: piece_end } = unsafe { (*tor).piece_span_for_file(fi) };
//|                 auto const n_ll = std::size(*ll);
                let n_ll = ll.unwrap().len();
//|                 auto const n_pieces = piece_end - piece_begin;
                let n_pieces = piece_end.wrapping_sub(piece_begin);
//|                 time_checked = std::numeric_limits<time_t>::max();
                time_checked = i64::MAX;
//|                 for (tr_piece_index_t i = 1; time_checked > time_t{} && i <= n_pieces && i < n_ll; ++i)
//|                 {
                { let mut i: tr_piece_index_t = 1; while time_checked > 0 && i <= n_pieces && (i as usize) < n_ll {
//|                     auto const offset = (*ll)[i].value_if<int64_t>().value_or(0);
                    let offset = ll.unwrap()[i as usize].value_if__2::<i64>().unwrap_or(0);
//|                     time_checked = std::min(time_checked, offset != 0 ? static_cast<time_t>(base + offset) : time_t{});
                    time_checked = std::cmp::min(time_checked, if offset != 0 { base.checked_add(offset).unwrap_or(0) } else { 0 }); // [deviation: resume.503]
//|                 }
                    i = i.wrapping_add(1); } }
                // [deviation: resume.503] pieces without a list entry are unchecked (an entry-less base-only or short list must not cover them)
                if n_pieces > 1 && (n_pieces as usize) >= n_ll {
                    time_checked = 0;
                }
//|             }
                } } }
//|
//|             mtimes.push_back(time_checked);
            mtimes.push(time_checked);
//|         }
            fi = fi.wrapping_add(1); } }
//|     }
    } }
//|
//|     // A file whose mtime we take from the entry saved for some other file
//|     // has its pieces dropped from the checked set, so a legacy-length list
//|     // costs a rehash of everything after its first zero-length file unless
//|     // its entries are moved back to their own files first.
//|     if (auto const alignment = file_list_alignment(tor, std::size(mtimes)); alignment == FileListAlignment::SkipEmptyFiles)
//|     {
    // SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
    { let alignment = file_list_alignment(unsafe { &*tor }, mtimes.len()); if alignment == FileListAlignment::SkipEmptyFiles {
//|         // Zero-length files get 0, marking their pieces untested: their
//|         // entries are the ones the saved list left out.
//|         auto aligned = std::vector<time_t>(n_files, time_t{});
        let mut aligned: Vec<i64> = vec![0; n_files];
//|         for (tr_file_index_t i = 0, pos = 0; i < n_files; ++i)
//|         {
        { let mut i: tr_file_index_t = 0; let mut pos: tr_file_index_t = 0; while i < n_files {
//|             if (file_has_list_entry(tor, alignment, i))
//|             {
            // SAFETY: tor is the live torrent the caller passed; the shared reborrow ends with this read-only call.
            if file_has_list_entry(unsafe { &*tor }, alignment, i) {
//|                 aligned[i] = mtimes[pos++];
                aligned[i] = mtimes[pos]; pos = pos.wrapping_add(1);
//|             }
            }
//|         }
            i = i.wrapping_add(1); } }
//|         mtimes = std::move(aligned);
        mtimes = aligned;
//|     }
    } }
//|
//|     if (std::size(mtimes) != n_files)
//|     {
    if mtimes.len() != n_files {
//|         tr_logAddDebugTor(tor, fmt::format("Couldn't load mtimes: expected {} got {}", std::size(mtimes), n_files));
        // [deviation: resume.151]
        // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this statement.
        unsafe { tr_logAddDebugTor!(*tor, bformat!("Couldn't load mtimes: expected {} got {}", mtimes.len(), n_files)); }
//|         // if resizing grows the vector, we'll get 0 mtimes for the
//|         // new items which is exactly what we want since the pieces
//|         // in an unknown state should be treated as untested
//|         mtimes.resize(n_files);
        mtimes.resize(n_files, Default::default());
//|     }
    }
//|
//|     helper.load_checked_pieces(checked, std::data(mtimes));
    helper.load_checked_pieces(&checked, &mtimes);
//|
//|     /// COMPLETION
//|
//|     auto blocks = tr_bitfield{ tor->block_count() };
    // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this call.
    let block_count = unsafe { (*tor).block_count() } as usize;
    let mut blocks = tr_bitfield::new(block_count);
    // [deviation: resume.504] a progress blob must be (block_count + 7) / 8 bytes, else it is not trusted
    let blob_bytes: usize = block_count.div_ceil(8);
//|     char const* err = nullptr;
    let mut err: *const std::ffi::c_char = std::ptr::null();
//|     if (auto const b = prog->find(TR_KEY_blocks); b != std::end(*prog))
//|     {
    { let b = prog.unwrap().find__2(TR_KEY_blocks); if b != prog.unwrap().end__2() {
//|         if (auto const sv = b->second.value_if<std::string_view>(); sv)
//|         {
        { let sv = prog.unwrap().entry_at(b).1.value_if__2::<&[u8]>(); if sv.is_some() {
//|             raw_to_bitfield(blocks, *sv);
            let s = sv.unwrap();
            // [deviation: resume.504]
            if s != &b"none"[..] && s != &b"all"[..] && s.len() != blob_bytes {
                err = c"Invalid length for 'blocks'".as_ptr();
            } else {
                raw_to_bitfield(&mut blocks, s);
            }
//|         }
        } else {
//|         else
//|         {
//|             err = "Invalid value for 'blocks'";
            err = c"Invalid value for 'blocks'".as_ptr();
//|         }
        } }
//|     }
    } else { let raw = prog.unwrap().value_if::<&[u8]>(TR_KEY_bitfield); if raw.is_some() {
//|     else if (auto const raw = prog->value_if<std::string_view>(TR_KEY_bitfield); raw)
//|     {
//|         blocks.set_raw(reinterpret_cast<uint8_t const*>(std::data(*raw)), std::size(*raw));
        // [deviation: resume.504]
        if raw.unwrap().len() != blob_bytes {
            err = c"Invalid length for 'bitfield'".as_ptr();
        } else {
            blocks.set_raw(raw.unwrap().as_ptr(), raw.unwrap().len());
        }
//|     }
    } else {
//|     else
//|     {
//|         err = "Couldn't find 'blocks' or 'bitfield'";
        err = c"Couldn't find 'blocks' or 'bitfield'".as_ptr();
//|     }
    } } }
//|
//|     if (err != nullptr)
//|     {
    if !err.is_null() {
//|         tr_logAddDebugTor(tor, fmt::format("Torrent needs to be verified - {}", err));
        // SAFETY: err holds the address of a NUL-terminated literal set above.
        let err_sv: &[u8] = unsafe { shim::cstr_to_sv(err) };
        // [deviation: resume.152]
        // SAFETY: tor is the live torrent the caller passed; no reference to it is held across this statement.
        unsafe { tr_logAddDebugTor!(*tor, bformat!("Torrent needs to be verified - {}", B(err_sv))); }
//|     }
    }
//|     else
//|     {
    else {
//|         helper.load_blocks(blocks);
        helper.load_blocks(blocks);
//|     }
    }
//|
//|     return tr_resume::Progress;
    return Progress;
//| }
}
//|
//| // ---
//|
//| tr_resume::fields_t load_from_file(tr_torrent* tor, tr_torrent::ResumeHelper& helper, tr_resume::fields_t fields_to_load)
//| {
fn load_from_file(tor: *mut tr_torrent, helper: &mut tr_torrent__ResumeHelper, fields_to_load: fields_t) -> fields_t {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|
//|     tr_torrent_metainfo::migrate_file(tor->session->resumeDir(), tor->name(), tor->info_hash_string(), ".resume"sv);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { tr_torrent_metainfo::migrate_file((*(*tor).session).resumeDir(), (*tor).name(), (*tor).info_hash_string().operator_string_view(), sv!(".resume")) };
//|
//|     auto const filename = tor->resume_file();
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
let filename = unsafe { (*tor).resume_file() };
//|     auto benc = std::vector<char>{};
let mut benc: Vec<u8> = Vec::new();
//|     if (!tr_sys_path_exists(filename) || !tr_file_read(filename, benc))
//|     {
if !tr_sys_path_exists__2(&filename, None) || !tr_file_read(&filename, &mut benc, None) {
//|         return {};
return 0;
//|     }
}
//|
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     auto otop = serde.inplace().parse(benc);
let mut otop = serde.inplace().parse(&benc);
//|     if (!otop)
//|     {
if otop.is_none() {
//|         tr_logAddDebugTor(tor, fmt::format("Couldn't read '{}': {}", filename, serde.error_.message()));
// [deviation: resume.200]
// SAFETY: tor is the live torrent the caller passed and tor_ref is used only by the log call below.
let tor_ref = unsafe { &*tor };
tr_logAddDebugTor!(tor_ref, bformat!("Couldn't read '{}': {}", shim::B(&filename), shim::B(serde.error_.message())));
//|         return {};
return 0;
//|     }
}
//|
//|     libtransmission::api_compat::convert_incoming_data(*otop);
convert_incoming_data(otop.as_mut().unwrap());
//|     auto const* const p_map = otop->get_if<tr_variant::Map>();
let p_map = otop.as_mut().unwrap().get_if::<tr_variant__Map>();
//|     if (p_map == nullptr)
//|     {
if p_map.is_none() {
//|         tr_logAddDebugTor(tor, fmt::format("Resume file '{}' does not contain a benc dict", filename));
// [deviation: resume.201]
// SAFETY: tor is the live torrent the caller passed and tor_ref is used only by the log call below.
let tor_ref = unsafe { &*tor };
tr_logAddDebugTor!(tor_ref, bformat!("Resume file '{}' does not contain a benc dict", shim::B(&filename)));
//|         return {};
return 0;
//|     }
}
//|     auto const& map = *p_map;
let map: &tr_variant__Map = p_map.unwrap();
//|
//|     tr_logAddDebugTor(tor, fmt::format("Read resume file '{}'", filename));
// [deviation: resume.202]
// SAFETY: tor is the live torrent the caller passed and tor_ref is used only by the log call below.
let tor_ref = unsafe { &*tor };
tr_logAddDebugTor!(tor_ref, bformat!("Read resume file '{}'", shim::B(&filename)));
//|     auto fields_loaded = tr_resume::fields_t{};
let mut fields_loaded: fields_t = 0;
//|
//|     if ((fields_to_load & tr_resume::Corrupt) != 0)
//|     {
if (fields_to_load & Corrupt) != 0 {
//|         if (auto i = map.value_if<int64_t>(TR_KEY_corrupt); i)
//|         {
{ let i = map.value_if::<i64>(TR_KEY_corrupt).and_then(|v| u64::try_from(v).ok()); if i.is_some() { // [deviation: resume.502]
//|             tor->bytes_corrupt_.set_prev(*i);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).bytes_corrupt_.set_prev(i.unwrap()) };
//|             fields_loaded |= tr_resume::Corrupt;
fields_loaded |= Corrupt;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & (tr_resume::Progress | tr_resume::DownloadDir)) != 0)
//|     {
if (fields_to_load & (Progress | DownloadDir)) != 0 {
//|         if (auto sv = map.value_if<std::string_view>(TR_KEY_destination); sv && !std::empty(*sv))
//|         {
{ let sv = map.value_if::<&[u8]>(TR_KEY_destination); if sv.is_some() && !sv.unwrap().is_empty() {
//|             helper.load_download_dir(*sv);
helper.load_download_dir(sv.unwrap());
//|             fields_loaded |= tr_resume::DownloadDir;
fields_loaded |= DownloadDir;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & (tr_resume::Progress | tr_resume::IncompleteDir)) != 0)
//|     {
if (fields_to_load & (Progress | IncompleteDir)) != 0 {
//|         if (auto sv = map.value_if<std::string_view>(TR_KEY_incomplete_dir); sv && !std::empty(*sv))
//|         {
{ let sv = map.value_if::<&[u8]>(TR_KEY_incomplete_dir); if sv.is_some() && !sv.unwrap().is_empty() {
//|             helper.load_incomplete_dir(*sv);
helper.load_incomplete_dir(sv.unwrap());
//|             fields_loaded |= tr_resume::IncompleteDir;
fields_loaded |= IncompleteDir;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Downloaded) != 0)
//|     {
if (fields_to_load & Downloaded) != 0 {
//|         if (auto i = map.value_if<int64_t>(TR_KEY_downloaded); i)
//|         {
{ let i = map.value_if::<i64>(TR_KEY_downloaded).and_then(|v| u64::try_from(v).ok()); if i.is_some() { // [deviation: resume.502]
//|             tor->bytes_downloaded_.set_prev(*i);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).bytes_downloaded_.set_prev(i.unwrap()) };
//|             fields_loaded |= tr_resume::Downloaded;
fields_loaded |= Downloaded;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Uploaded) != 0)
//|     {
if (fields_to_load & Uploaded) != 0 {
//|         if (auto i = map.value_if<int64_t>(TR_KEY_uploaded); i)
//|         {
{ let i = map.value_if::<i64>(TR_KEY_uploaded).and_then(|v| u64::try_from(v).ok()); if i.is_some() { // [deviation: resume.502]
//|             tor->bytes_uploaded_.set_prev(*i);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).bytes_uploaded_.set_prev(i.unwrap()) };
//|             fields_loaded |= tr_resume::Uploaded;
fields_loaded |= Uploaded;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::MaxPeers) != 0)
//|     {
if (fields_to_load & MaxPeers) != 0 {
//|         if (auto const i = map.value_if<int64_t>(TR_KEY_max_peers))
//|         {
{ let i = map.value_if::<i64>(TR_KEY_max_peers).and_then(|v| u16::try_from(v).ok()); if i.is_some() { // [deviation: resume.502]
//|             tor->set_peer_limit(static_cast<uint16_t>(*i));
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).set_peer_limit(i.unwrap()) };
//|             fields_loaded |= tr_resume::MaxPeers;
fields_loaded |= MaxPeers;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Run) != 0)
//|     {
if (fields_to_load & Run) != 0 {
//|         if (auto b = map.value_if<bool>(TR_KEY_paused); b)
//|         {
{ let b = map.value_if::<bool>(TR_KEY_paused); if b.is_some() {
//|             helper.load_start_when_stable(!*b);
helper.load_start_when_stable(!b.unwrap());
//|             fields_loaded |= tr_resume::Run;
fields_loaded |= Run;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::AddedDate) != 0)
//|     {
if (fields_to_load & AddedDate) != 0 {
//|         if (auto const i = map.value_if<int64_t>(TR_KEY_added_date))
//|         {
{ let i = map.value_if::<i64>(TR_KEY_added_date); if i.is_some() {
//|             helper.load_date_added(static_cast<time_t>(*i));
helper.load_date_added(i.unwrap());
//|             fields_loaded |= tr_resume::AddedDate;
fields_loaded |= AddedDate;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::DoneDate) != 0)
//|     {
if (fields_to_load & DoneDate) != 0 {
//|         if (auto const i = map.value_if<int64_t>(TR_KEY_done_date))
//|         {
{ let i = map.value_if::<i64>(TR_KEY_done_date); if i.is_some() {
//|             helper.load_date_done(static_cast<time_t>(*i));
helper.load_date_done(i.unwrap());
//|             fields_loaded |= tr_resume::DoneDate;
fields_loaded |= DoneDate;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::ActivityDate) != 0)
//|     {
if (fields_to_load & ActivityDate) != 0 {
//|         if (auto const i = map.value_if<int64_t>(TR_KEY_activity_date))
//|         {
{ let i = map.value_if::<i64>(TR_KEY_activity_date); if i.is_some() {
//|             tor->set_date_active(*i);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).set_date_active(i.unwrap()) };
//|             fields_loaded |= tr_resume::ActivityDate;
fields_loaded |= ActivityDate;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::TimeSeeding) != 0)
//|     {
if (fields_to_load & TimeSeeding) != 0 {
//|         if (auto const i = map.value_if<int64_t>(TR_KEY_seeding_time_seconds))
//|         {
{ let i = map.value_if::<i64>(TR_KEY_seeding_time_seconds); if i.is_some() {
//|             helper.load_seconds_seeding_before_current_start(*i);
helper.load_seconds_seeding_before_current_start(i.unwrap());
//|             fields_loaded |= tr_resume::TimeSeeding;
fields_loaded |= TimeSeeding;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::TimeDownloading) != 0)
//|     {
if (fields_to_load & TimeDownloading) != 0 {
//|         if (auto const i = map.value_if<int64_t>(TR_KEY_downloading_time_seconds))
//|         {
{ let i = map.value_if::<i64>(TR_KEY_downloading_time_seconds); if i.is_some() {
//|             helper.load_seconds_downloading_before_current_start(*i);
helper.load_seconds_downloading_before_current_start(i.unwrap());
//|             fields_loaded |= tr_resume::TimeDownloading;
fields_loaded |= TimeDownloading;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::BandwidthPriority) != 0)
//|     {
if (fields_to_load & BandwidthPriority) != 0 {
//|         if (auto const i = map.value_if<int64_t>(TR_KEY_bandwidth_priority); i && tr_isPriority(static_cast<tr_priority_t>(*i)))
//|         {
{ let i = map.value_if::<i64>(TR_KEY_bandwidth_priority).and_then(|v| i8::try_from(v).ok()); if i.is_some() && crate::bandwidth::tr_isPriority(tr_priority_t(i.unwrap())) { // [deviation: resume.502]
//|             tr_torrentSetPriority(tor, static_cast<tr_priority_t>(*i));
tr_torrentSetPriority(torrent_from_ptr_mut(tor), tr_priority_t(i.unwrap()));
//|             fields_loaded |= tr_resume::BandwidthPriority;
fields_loaded |= BandwidthPriority;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::SequentialDownload) != 0)
//|     {
if (fields_to_load & SequentialDownload) != 0 {
//|         if (auto b = map.value_if<bool>(TR_KEY_sequential_download); b)
//|         {
{ let b = map.value_if::<bool>(TR_KEY_sequential_download); if b.is_some() {
//|             tor->set_sequential_download(*b);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).set_sequential_download(b.unwrap()) };
//|             fields_loaded |= tr_resume::SequentialDownload;
fields_loaded |= SequentialDownload;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::SequentialDownloadFromPiece) != 0)
//|     {
if (fields_to_load & SequentialDownloadFromPiece) != 0 {
//|         if (auto i = map.value_if<int64_t>(TR_KEY_sequential_download_from_piece); i)
//|         {
{ let i = map.value_if::<i64>(TR_KEY_sequential_download_from_piece).and_then(|v| u32::try_from(v).ok()); if i.is_some() { // [deviation: resume.502]
//|             tor->set_sequential_download_from_piece(*i);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).set_sequential_download_from_piece(i.unwrap()) };
//|             fields_loaded |= tr_resume::SequentialDownloadFromPiece;
fields_loaded |= SequentialDownloadFromPiece;
//|         }
} }
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Peers) != 0)
//|     {
if (fields_to_load & Peers) != 0 {
//|         fields_loaded |= load_peers(map, tor);
fields_loaded |= load_peers(map, tor);
//|     }
}
//|
//|     // Note: load_filenames() must come before load_progress()
//|     // so that load_progress() -> helper.load_checked_pieces() -> tor_.find_file()
//|     // will know where to look
//|     if ((fields_to_load & tr_resume::Filenames) != 0)
//|     {
if (fields_to_load & Filenames) != 0 {
//|         fields_loaded |= load_filenames(map, tor);
fields_loaded |= load_filenames(map, tor);
//|     }
}
//|
//|     // Note: load_progress() should come before load_file_priorities()
//|     // so that we can skip loading priorities iff the torrent is a
//|     // seed or a partial seed.
//|     if ((fields_to_load & tr_resume::Progress) != 0)
//|     {
if (fields_to_load & Progress) != 0 {
//|         fields_loaded |= load_progress(map, tor, helper);
fields_loaded |= load_progress(map, tor, helper);
//|     }
}
//|
//|     if (!tor->is_done() && (fields_to_load & tr_resume::FilePriorities) != 0)
//|     {
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
if !unsafe { (*tor).is_done() } && (fields_to_load & FilePriorities) != 0 {
//|         fields_loaded |= load_file_priorities(map, tor);
fields_loaded |= load_file_priorities(map, tor);
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Dnd) != 0)
//|     {
if (fields_to_load & Dnd) != 0 {
//|         fields_loaded |= load_dnd(map, tor);
fields_loaded |= load_dnd(map, tor);
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Speedlimit) != 0)
//|     {
if (fields_to_load & Speedlimit) != 0 {
//|         fields_loaded |= load_speed_limits(map, tor);
fields_loaded |= load_speed_limits(map, tor);
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Ratiolimit) != 0)
//|     {
if (fields_to_load & Ratiolimit) != 0 {
//|         fields_loaded |= load_ratio_limits(map, tor);
fields_loaded |= load_ratio_limits(map, tor);
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Idlelimit) != 0)
//|     {
if (fields_to_load & Idlelimit) != 0 {
//|         fields_loaded |= load_idle_limits(map, tor);
fields_loaded |= load_idle_limits(map, tor);
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Name) != 0)
//|     {
if (fields_to_load & Name) != 0 {
//|         fields_loaded |= load_name(map, tor);
fields_loaded |= load_name(map, tor);
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Labels) != 0)
//|     {
if (fields_to_load & Labels) != 0 {
//|         fields_loaded |= load_labels(map, tor);
fields_loaded |= load_labels(map, tor);
//|     }
}
//|
//|     if ((fields_to_load & tr_resume::Group) != 0)
//|     {
if (fields_to_load & Group) != 0 {
//|         fields_loaded |= load_group(map, tor);
fields_loaded |= load_group(map, tor);
//|     }
}
//|
//|     return fields_loaded;
return fields_loaded;
//| }
}
//|
//| auto set_from_ctor(
//|     tr_torrent* tor,
//|     tr_torrent::ResumeHelper& helper,
//|     tr_resume::fields_t const fields,
//|     tr_ctor const& ctor,
//|     tr_ctorMode const mode)
//| {
fn set_from_ctor(tor: *mut tr_torrent, helper: &mut tr_torrent__ResumeHelper, fields: fields_t, ctor: &tr_ctor, mode: tr_ctorMode) -> fields_t {
//|     auto ret = tr_resume::fields_t{};
let mut ret: fields_t = 0;
//|
//|     if ((fields & tr_resume::Run) != 0)
//|     {
if (fields & Run) != 0 {
//|         if (auto const val = ctor.paused(mode); val)
//|         {
{ let val = ctor.paused(mode); if val.is_some() {
//|             helper.load_start_when_stable(!*val);
helper.load_start_when_stable(!val.unwrap());
//|             ret |= tr_resume::Run;
ret |= Run;
//|         }
} }
//|     }
}
//|
//|     if ((fields & tr_resume::MaxPeers) != 0)
//|     {
if (fields & MaxPeers) != 0 {
//|         if (auto const val = ctor.peer_limit(mode); val)
//|         {
{ let val = ctor.peer_limit(mode); if val.is_some() {
//|             tor->set_peer_limit(*val);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).set_peer_limit(val.unwrap()) };
//|             ret |= tr_resume::MaxPeers;
ret |= MaxPeers;
//|         }
} }
//|     }
}
//|
//|     if ((fields & tr_resume::DownloadDir) != 0)
//|     {
if (fields & DownloadDir) != 0 {
//|         if (auto const& val = ctor.download_dir(mode); !std::empty(val))
//|         {
{ let val = ctor.download_dir(mode); if !val.is_empty() {
//|             helper.load_download_dir(val);
helper.load_download_dir(val);
//|             ret |= tr_resume::DownloadDir;
ret |= DownloadDir;
//|         }
} }
//|     }
}
//|
//|     if ((fields & tr_resume::SequentialDownload) != 0)
//|     {
if (fields & SequentialDownload) != 0 {
//|         if (auto const& val = ctor.sequential_download(mode); val)
//|         {
{ let val = ctor.sequential_download(mode); if val.is_some() {
//|             tor->set_sequential_download(*val);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).set_sequential_download(val.unwrap()) };
//|             ret |= tr_resume::SequentialDownload;
ret |= SequentialDownload;
//|         }
} }
//|     }
}
//|
//|     if ((fields & tr_resume::SequentialDownloadFromPiece) != 0)
//|     {
if (fields & SequentialDownloadFromPiece) != 0 {
//|         if (auto const& val = ctor.sequential_download_from_piece(mode); val)
//|         {
{ let val = ctor.sequential_download_from_piece(mode); if val.is_some() {
//|             tor->set_sequential_download_from_piece(*val);
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).set_sequential_download_from_piece(val.unwrap()) };
//|             ret |= tr_resume::SequentialDownloadFromPiece;
ret |= SequentialDownloadFromPiece;
//|         }
} }
//|     }
}
//|
//|     return ret;
return ret;
//| }
}
//|
//| auto use_mandatory_fields(
//|     tr_torrent* const tor,
//|     tr_torrent::ResumeHelper& helper,
//|     tr_resume::fields_t const fields,
//|     tr_ctor const& ctor)
//| {
fn use_mandatory_fields(tor: *mut tr_torrent, helper: &mut tr_torrent__ResumeHelper, fields: fields_t, ctor: &tr_ctor) -> fields_t {
//|     return set_from_ctor(tor, helper, fields, ctor, TR_FORCE);
return set_from_ctor(tor, helper, fields, ctor, TR_FORCE);
//| }
}
//|
//| auto use_fallback_fields(
//|     tr_torrent* const tor,
//|     tr_torrent::ResumeHelper& helper,
//|     tr_resume::fields_t const fields,
//|     tr_ctor const& ctor)
//| {
fn use_fallback_fields(tor: *mut tr_torrent, helper: &mut tr_torrent__ResumeHelper, fields: fields_t, ctor: &tr_ctor) -> fields_t {
//|     return set_from_ctor(tor, helper, fields, ctor, TR_FALLBACK);
return set_from_ctor(tor, helper, fields, ctor, TR_FALLBACK);
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| fields_t load(tr_torrent* tor, tr_torrent::ResumeHelper& helper, fields_t fields_to_load, tr_ctor const& ctor)
//| {
pub fn load(tor_ref: &mut tr_torrent, helper: &mut tr_torrent__ResumeHelper, mut fields_to_load: fields_t, ctor: &tr_ctor) -> fields_t {
let tor: *mut tr_torrent = tor_ref;
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|
//|     auto ret = fields_t{};
let mut ret: fields_t = 0;
//|
//|     ret |= use_mandatory_fields(tor, helper, fields_to_load, ctor);
ret |= use_mandatory_fields(tor, helper, fields_to_load, ctor);
//|     fields_to_load &= ~ret;
fields_to_load &= !ret;
//|     ret |= load_from_file(tor, helper, fields_to_load);
ret |= load_from_file(tor, helper, fields_to_load);
//|     fields_to_load &= ~ret;
fields_to_load &= !ret;
//|     ret |= use_fallback_fields(tor, helper, fields_to_load, ctor);
ret |= use_fallback_fields(tor, helper, fields_to_load, ctor);
//|
//|     return ret;
return ret;
//| }
}
//|
//| void save(tr_torrent* const tor, tr_torrent::ResumeHelper const& helper)
//| {
pub fn save(tor_ref: &tr_torrent, helper: &tr_torrent__ResumeHelper) {
// save() only reads the torrent: the const-to-mut cast gives the internal raw-pointer helpers their parameter type
let tor: *mut tr_torrent = std::ptr::from_ref(tor_ref).cast_mut();
//|     if (!tr_isTorrent(tor))
//|     {
if !tr_isTorrent_ptr(tor) {
//|         return;
return;
//|     }
}
//|
//|     auto map = tr_variant::Map{ 50 }; // arbitrary "big enough" number
let mut map = tr_variant__Map::new__2(50);
//|     auto const now = tr_time();
let now = tr_time();
//|     map.try_emplace(TR_KEY_seeding_time_seconds, helper.seconds_seeding(now));
map.try_emplace(TR_KEY_seeding_time_seconds, helper.seconds_seeding(now));
//|     map.try_emplace(TR_KEY_downloading_time_seconds, helper.seconds_downloading(now));
map.try_emplace(TR_KEY_downloading_time_seconds, helper.seconds_downloading(now));
//|     map.try_emplace(TR_KEY_activity_date, helper.date_active());
map.try_emplace(TR_KEY_activity_date, helper.date_active());
//|     map.try_emplace(TR_KEY_added_date, helper.date_added());
map.try_emplace(TR_KEY_added_date, helper.date_added());
//|     map.try_emplace(TR_KEY_corrupt, tor->bytes_corrupt_.ever());
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_corrupt, unsafe { (*tor).bytes_corrupt_.ever() });
//|     map.try_emplace(TR_KEY_done_date, helper.date_done());
map.try_emplace(TR_KEY_done_date, helper.date_done());
//|     map.try_emplace(TR_KEY_destination, tr_variant::unmanaged_string(tor->download_dir().sv()));
// [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_destination, tr_variant::new__2(unsafe { (*tor).download_dir() }.sv()));
//|
//|     if (!std::empty(tor->incomplete_dir()))
//|     {
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
if !(unsafe { (*tor).incomplete_dir() }).empty() {
//|         map.try_emplace(TR_KEY_incomplete_dir, tr_variant::unmanaged_string(tor->incomplete_dir().sv()));
// [deviation: resume.505] copies: unmanaged_string() takes only static data (VARIANT-B2)
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_incomplete_dir, tr_variant::new__2(unsafe { (*tor).incomplete_dir() }.sv()));
//|     }
}
//|
//|     map.try_emplace(TR_KEY_downloaded, tor->bytes_downloaded_.ever());
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_downloaded, unsafe { (*tor).bytes_downloaded_.ever() });
//|     map.try_emplace(TR_KEY_uploaded, tor->bytes_uploaded_.ever());
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_uploaded, unsafe { (*tor).bytes_uploaded_.ever() });
//|     map.try_emplace(TR_KEY_max_peers, tor->peer_limit());
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_max_peers, unsafe { (*tor).peer_limit() });
//|     map.try_emplace(TR_KEY_bandwidth_priority, tor->get_priority());
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_bandwidth_priority, (unsafe { (*tor).get_priority() }).0);
//|     map.try_emplace(TR_KEY_paused, !helper.start_when_stable());
map.try_emplace(TR_KEY_paused, !helper.start_when_stable());
//|     map.try_emplace(TR_KEY_sequential_download, tor->is_sequential_download());
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_sequential_download, unsafe { (*tor).is_sequential_download() });
//|     map.try_emplace(TR_KEY_sequential_download_from_piece, tor->sequential_download_from_piece());
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
map.try_emplace(TR_KEY_sequential_download_from_piece, unsafe { (*tor).sequential_download_from_piece() });
//|     save_peers(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_peers(&mut map, unsafe { &*tor });
//|
//|     if (tor->has_metainfo())
//|     {
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
if unsafe { (*tor).has_metainfo() } {
//|         save_file_priorities(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_file_priorities(&mut map, unsafe { &*tor });
//|         save_dnd(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_dnd(&mut map, unsafe { &*tor });
//|         save_progress(map, helper);
save_progress(&mut map, helper);
//|     }
}
//|
//|     save_speed_limits(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_speed_limits(&mut map, unsafe { &*tor });
//|     save_ratio_limits(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_ratio_limits(&mut map, unsafe { &*tor });
//|     save_idle_limits(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_idle_limits(&mut map, unsafe { &*tor });
//|     save_filenames(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_filenames(&mut map, unsafe { &*tor });
//|     save_name(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_name(&mut map, unsafe { &*tor });
//|     save_labels(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_labels(&mut map, unsafe { &*tor });
//|     save_group(map, tor);
// SAFETY: tor is the live torrent the caller passed; the shared reference lives only for this call.
save_group(&mut map, unsafe { &*tor });
//|
//|     auto out = tr_variant{ std::move(map) };
let mut out = tr_variant::new__2(map);
//|     libtransmission::api_compat::convert_outgoing_data(out);
convert_outgoing_data(&mut out);
//|     auto serde = tr_variant_serde::benc();
let mut serde = tr_variant_serde::benc();
//|     if (!serde.to_file(out, tor->resume_file()))
//|     {
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
if !serde.to_file(&out, &unsafe { (*tor).resume_file() }) {
//|         tor->error().set_local_error(fmt::format("Unable to save resume file: {:s}", serde.error_.message()));
// [deviation: resume.203]
// SAFETY: tor is the live torrent the caller passed and no reference to it outlives this statement.
unsafe { (*tor).error().set_local_error(&bformat!("Unable to save resume file: {}", shim::B(serde.error_.message()))); }
//|     }
}
//| }
}
//|
//| } // namespace tr_resume
// [no-equivalent: namespace flattened]

/// BUG-55c (A07-B9): `load` and `save` take references, so a raw (possibly dangling or null) torrent pointer cannot reach them.
///
/// ```compile_fail,E0308
/// use libtransmission::{resume, torrent::*, torrent_ctor::tr_ctor};
/// fn f(tor: *mut tr_torrent, h: &mut tr_torrent__ResumeHelper, ctor: &tr_ctor) {
///     resume::load(tor, h, resume::All, ctor);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use libtransmission::{resume, torrent::*};
/// fn f(tor: *mut tr_torrent, h: &tr_torrent__ResumeHelper) {
///     resume::save(tor, h);
/// }
/// ```
///
/// The reference form compiles:
///
/// ```no_run
/// use libtransmission::{resume, torrent::*, torrent_ctor::tr_ctor};
/// fn f(tor: &mut tr_torrent, h: &mut tr_torrent__ResumeHelper, ctor: &tr_ctor) {
///     resume::load(tor, h, resume::All, ctor);
///     resume::save(tor, h);
/// }
/// ```
#[allow(dead_code)]
const BUG55C_RESUME_API_DOC: () = ();
