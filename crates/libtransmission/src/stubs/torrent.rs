// FORWARD-STUB (D-022): libtransmission/torrent.h, torrent.cc; replaced by the translation in wave 5
use crate::bitfield::*;
use crate::error::*;
use crate::session::*;
use crate::torrent_ctor::*;
use crate::torrent_magnet::*;
use crate::torrent_metainfo::*;
// [deviation: torrent.001]
use crate::block_info::*;
use crate::file_piece_map::*;
use crate::interned_string::*;
use crate::torrent_files::*;
use crate::torrent_metainfo::*;
use crate::tr_macros::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::ffi::{c_char, c_void};

// [deviation: torrent.006]
// tr_torrent::labels_t and tr_torrent::VerifyDoneCallback (torrent.h, 5c): the aliases torrent_ctor.rs names.
pub type tr_torrent__labels_t = Vec<tr_interned_string>;
// [deviation: torrent.006]
pub type tr_torrent__VerifyDoneCallback = Option<Box<dyn FnMut(*mut tr_torrent)>>;

pub struct tr_torrent {
    pub session: *mut tr_session,
    // [deviation: torrent.005]
    pub(crate) metadata_download_: Option<Box<crate::torrent_magnet::tr_metadata_download>>,
    // D-022 forward-stub members for peer-mgr.cc (wave 4, 4f); the W5 torrent translation replaces them.
    // [deviation: peer_mgr.653]
    pub swarm: *mut crate::peer_mgr::tr_swarm,
    pub done_: crate::observable::SimpleObservable<(*mut tr_torrent, bool)>,
    pub got_bad_piece_: crate::observable::SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub piece_completed_: crate::observable::SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub doomed_: crate::observable::SimpleObservable<(*mut tr_torrent,)>,
    pub got_metainfo_: crate::observable::SimpleObservable<(*mut tr_torrent,)>,
    pub started_: crate::observable::SimpleObservable<(*mut tr_torrent,)>,
    pub stopped_: crate::observable::SimpleObservable<(*mut tr_torrent,)>,
    pub swarm_is_all_upload_only_: crate::observable::SimpleObservable<(*mut tr_torrent,)>,
    pub files_wanted_changed_: crate::observable::SimpleObservable<(
        *mut tr_torrent,
        *const tr_file_index_t,
        tr_file_index_t,
        bool,
    )>,
    pub priority_changed_: crate::observable::SimpleObservable<(
        *mut tr_torrent,
        *const tr_file_index_t,
        tr_file_index_t,
        tr_priority_t,
    )>,
    pub sequential_download_changed_: crate::observable::SimpleObservable<(*mut tr_torrent, bool)>,
    pub sequential_download_from_piece_changed_:
        crate::observable::SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub bytes_downloaded_: CumulativeCount,
    pub bytes_uploaded_: CumulativeCount,
    // [deviation: torrent.008]
    pub bytes_corrupt_: CumulativeCount,
    // D-022 forward-stub members for announcer (wave 4, 4g); the W5 torrent translation replaces them.
    // [deviation: announcer.500]
    pub torrent_announcer: *mut crate::announcer::tr_torrent_announcer,
}

// D-022 forward stub: torrent.h `CumulativeCount` (a u64 counter with `+=`).
// [deviation: peer_mgr.653]
#[derive(Default)]
pub struct CumulativeCount(pub u64);

impl CumulativeCount {
    pub fn operator_add_assign(&mut self, _n: u64) {
        unimplemented!("forward stub: CumulativeCount::operator_add_assign")
    }

    // [deviation: torrent.008]
    pub fn ever(&self) -> u64 {
        unimplemented!("forward stub: CumulativeCount::ever")
    }

    // [deviation: torrent.008]
    pub fn set_prev(&mut self, _prev: u64) {
        unimplemented!("forward stub: CumulativeCount::set_prev")
    }
}

// D-022 forward stub: torrent.cc `tr_isTorrent` (declared in torrent.h).
pub fn tr_isTorrent(tor: *const tr_torrent) -> bool {
    unimplemented!("forward stub: tr_isTorrent")
}

// D-022 forward-stub members of tr_torrent used by peer-mgr.cc (wave 4, 4f).
impl tr_torrent {
    // [deviation: peer_mgr.601]
    // SAFETY: `this` is a raw pointer to the live torrent (not a reference); the guard must not outlive the torrent, as upstream (D-081, D-097(c))
    pub unsafe fn unique_lock(_this: *const tr_torrent) -> crate::shim::RecursiveRawGuard {
        unimplemented!("forward stub: tr_torrent::unique_lock")
    }
    // [deviation: peer_mgr.653]
    pub fn webseed_count(&self) -> usize {
        unimplemented!("forward stub: tr_torrent::webseed_count")
    }
    pub fn webseed(&self, _i: usize) -> &[u8] {
        unimplemented!("forward stub: tr_torrent::webseed")
    }
    pub fn stop_if_seed_limit_reached(&mut self) {
        unimplemented!("forward stub: tr_torrent::stop_if_seed_limit_reached")
    }
    pub fn started_recently(&self, _now: i64) -> bool {
        unimplemented!("forward stub: tr_torrent::started_recently")
    }
    pub fn set_date_active(&mut self, _t: i64) {
        unimplemented!("forward stub: tr_torrent::set_date_active")
    }
    pub fn sequential_download_from_piece(&self) -> tr_piece_index_t {
        unimplemented!("forward stub: tr_torrent::sequential_download_from_piece")
    }
    pub fn piece_size(&self, _piece: tr_piece_index_t) -> u32 {
        unimplemented!("forward stub: tr_torrent::piece_size")
    }
    pub fn piece_priority(&self, _piece: tr_piece_index_t) -> tr_priority_t {
        unimplemented!("forward stub: tr_torrent::piece_priority")
    }
    pub fn peer_limit(&self) -> u16 {
        unimplemented!("forward stub: tr_torrent::peer_limit")
    }
    pub fn peer_id(&self) -> &tr_peer_id_t {
        unimplemented!("forward stub: tr_torrent::peer_id")
    }
    pub fn on_block_received(&mut self, _block: tr_block_index_t) {
        unimplemented!("forward stub: tr_torrent::on_block_received")
    }
    pub fn left_until_done(&self) -> u64 {
        unimplemented!("forward stub: tr_torrent::left_until_done")
    }
    pub fn is_stopping(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_stopping")
    }
    pub fn is_sequential_download(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_sequential_download")
    }
    pub fn is_seed(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_seed")
    }
    pub fn has_blocks(&self, _span: tr_block_span_t) -> bool {
        unimplemented!("forward stub: tr_torrent::has_blocks")
    }
    pub fn get_priority(&self) -> tr_priority_t {
        unimplemented!("forward stub: tr_torrent::get_priority")
    }
    pub fn do_idle_work(&mut self) {
        unimplemented!("forward stub: tr_torrent::do_idle_work")
    }
    pub fn count_missing_bytes_in_piece(&self, _piece: tr_piece_index_t) -> u32 {
        unimplemented!("forward stub: tr_torrent::count_missing_bytes_in_piece")
    }
    pub fn client_can_upload(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::client_can_upload")
    }
    pub fn block_count(&self) -> u32 {
        unimplemented!("forward stub: tr_torrent::block_count")
    }
}

pub fn tr_torrentNew(
    ctor: Option<&mut tr_ctor>,
    setme_duplicate: Option<&mut *mut tr_torrent>,
) -> *mut tr_torrent {
    unimplemented!("forward stub: tr_torrentNew")
}
pub fn tr_torrentVerify(torrent: *mut tr_torrent) {
    unimplemented!("forward stub: tr_torrentVerify")
}

pub fn tr_torrentGetPriority(tor: *const tr_torrent) -> tr_priority_t {
    unimplemented!("forward stub: tr_torrentGetPriority")
}

pub fn tr_torrentSetPriority(tor: *mut tr_torrent, priority: tr_priority_t) {
    unimplemented!("forward stub: tr_torrentSetPriority")
}

pub fn tr_torrentStartNow(tor: *mut tr_torrent) {
    unimplemented!("forward stub: tr_torrentStartNow")
}

pub fn tr_torrentGetQueuePosition(tor: *const tr_torrent) -> usize {
    unimplemented!("forward stub: tr_torrentGetQueuePosition")
}

pub fn tr_torrentSetQueuePosition(tor: *mut tr_torrent, queue_position: usize) {
    unimplemented!("forward stub: tr_torrentSetQueuePosition")
}

pub fn tr_torrentsQueueMoveTop(torrents: &mut *mut tr_torrent, torrent_count: usize) {
    unimplemented!("forward stub: tr_torrentsQueueMoveTop")
}

pub fn tr_torrentsQueueMoveUp(torrents: &mut *mut tr_torrent, torrent_count: usize) {
    unimplemented!("forward stub: tr_torrentsQueueMoveUp")
}

pub fn tr_torrentsQueueMoveDown(torrents: &mut *mut tr_torrent, torrent_count: usize) {
    unimplemented!("forward stub: tr_torrentsQueueMoveDown")
}

pub fn tr_torrentsQueueMoveBottom(torrents: &mut *mut tr_torrent, torrent_count: usize) {
    unimplemented!("forward stub: tr_torrentsQueueMoveBottom")
}

pub fn tr_torrentRemove(
    torrent: *mut tr_torrent,
    delete_flag: bool,
    delete_func: tr_fileFunc,
    delete_user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_torrentRemove")
}

pub fn tr_torrentStart(torrent: *mut tr_torrent) {
    unimplemented!("forward stub: tr_torrentStart")
}

pub fn tr_torrentStop(torrent: *mut tr_torrent) {
    unimplemented!("forward stub: tr_torrentStop")
}

pub fn tr_torrentRenamePath(
    tor: *mut tr_torrent,
    oldpath: *const c_char,
    newname: *const c_char,
    callback: tr_torrent_rename_done_func,
    callback_user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_torrentRenamePath")
}

pub fn tr_torrentSetLocation(
    torrent: *mut tr_torrent,
    location: *const c_char,
    move_from_old_path: bool,
    setme_state: *mut i32,
) {
    unimplemented!("forward stub: tr_torrentSetLocation")
}

pub fn tr_torrentGetBytesLeftToAllocate(torrent: *const tr_torrent) -> u64 {
    unimplemented!("forward stub: tr_torrentGetBytesLeftToAllocate")
}

pub fn tr_torrentId(torrent: *const tr_torrent) -> tr_torrent_id_t {
    unimplemented!("forward stub: tr_torrentId")
}

pub fn tr_torrentFindFromId(session: *mut tr_session, id: tr_torrent_id_t) -> *mut tr_torrent {
    unimplemented!("forward stub: tr_torrentFindFromId")
}

pub fn tr_torrentFindFromMetainfo(
    session: *mut tr_session,
    metainfo: *const tr_torrent_metainfo,
) -> *mut tr_torrent {
    unimplemented!("forward stub: tr_torrentFindFromMetainfo")
}

pub fn tr_torrentFindFromMagnetLink(
    session: *mut tr_session,
    link: *const c_char,
) -> *mut tr_torrent {
    unimplemented!("forward stub: tr_torrentFindFromMagnetLink")
}

pub fn tr_torrentSetMetainfoFromFile(
    torrent: *mut tr_torrent,
    metainfo: *const tr_torrent_metainfo,
    filename: *const c_char,
) -> bool {
    unimplemented!("forward stub: tr_torrentSetMetainfoFromFile")
}

pub fn tr_torrentName(tor: *const tr_torrent) -> *const c_char {
    unimplemented!("forward stub: tr_torrentName")
}

pub fn tr_torrentFindFile(tor: *const tr_torrent, file_num: tr_file_index_t) -> Vec<u8> {
    unimplemented!("forward stub: tr_torrentFindFile")
}

pub fn tr_torrentFindFileToBuf(
    tor: *const tr_torrent,
    file_num: tr_file_index_t,
    buf: *mut u8,
    buflen: usize,
) -> usize {
    unimplemented!("forward stub: tr_torrentFindFileToBuf")
}

pub fn tr_torrentGetSpeedLimit_KBps(tor: *const tr_torrent, dir: tr_direction) -> usize {
    unimplemented!("forward stub: tr_torrentGetSpeedLimit_KBps")
}

pub fn tr_torrentSetSpeedLimit_KBps(tor: *mut tr_torrent, dir: tr_direction, limit_kbyps: usize) {
    unimplemented!("forward stub: tr_torrentSetSpeedLimit_KBps")
}

pub fn tr_torrentUsesSpeedLimit(tor: *const tr_torrent, dir: tr_direction) -> bool {
    unimplemented!("forward stub: tr_torrentUsesSpeedLimit")
}

pub fn tr_torrentUseSpeedLimit(tor: *mut tr_torrent, dir: tr_direction, enabled: bool) {
    unimplemented!("forward stub: tr_torrentUseSpeedLimit")
}

pub fn tr_torrentUsesSessionLimits(tor: *const tr_torrent) -> bool {
    unimplemented!("forward stub: tr_torrentUsesSessionLimits")
}

pub fn tr_torrentUseSessionLimits(tor: *mut tr_torrent, enabled: bool) {
    unimplemented!("forward stub: tr_torrentUseSessionLimits")
}

pub fn tr_torrentGetRatioMode(tor: *const tr_torrent) -> tr_ratiolimit {
    unimplemented!("forward stub: tr_torrentGetRatioMode")
}

pub fn tr_torrentSetRatioMode(tor: *mut tr_torrent, mode: tr_ratiolimit) {
    unimplemented!("forward stub: tr_torrentSetRatioMode")
}

pub fn tr_torrentGetRatioLimit(tor: *const tr_torrent) -> f64 {
    unimplemented!("forward stub: tr_torrentGetRatioLimit")
}

pub fn tr_torrentSetRatioLimit(tor: *mut tr_torrent, desired_ratio: f64) {
    unimplemented!("forward stub: tr_torrentSetRatioLimit")
}

pub fn tr_torrentGetSeedRatio(tor: *const tr_torrent, ratio: *mut f64) -> bool {
    unimplemented!("forward stub: tr_torrentGetSeedRatio")
}

pub fn tr_torrentGetIdleMode(tor: *const tr_torrent) -> tr_idlelimit {
    unimplemented!("forward stub: tr_torrentGetIdleMode")
}

pub fn tr_torrentSetIdleMode(tor: *mut tr_torrent, mode: tr_idlelimit) {
    unimplemented!("forward stub: tr_torrentSetIdleMode")
}

pub fn tr_torrentGetIdleLimit(tor: *const tr_torrent) -> u16 {
    unimplemented!("forward stub: tr_torrentGetIdleLimit")
}

pub fn tr_torrentSetIdleLimit(tor: *mut tr_torrent, idle_minutes: u16) {
    unimplemented!("forward stub: tr_torrentSetIdleLimit")
}

pub fn tr_torrentGetPeerLimit(tor: *const tr_torrent) -> u16 {
    unimplemented!("forward stub: tr_torrentGetPeerLimit")
}

pub fn tr_torrentSetPeerLimit(tor: *mut tr_torrent, max_connected_peers: u16) {
    unimplemented!("forward stub: tr_torrentSetPeerLimit")
}

pub fn tr_torrentSetFilePriorities(
    torrent: *mut tr_torrent,
    files: *const tr_file_index_t,
    file_count: tr_file_index_t,
    priority: tr_priority_t,
) {
    unimplemented!("forward stub: tr_torrentSetFilePriorities")
}

pub fn tr_torrentSetFileDLs(
    torrent: *mut tr_torrent,
    files: *const tr_file_index_t,
    n_files: tr_file_index_t,
    wanted: bool,
) {
    unimplemented!("forward stub: tr_torrentSetFileDLs")
}

pub fn tr_torrentGetDownloadDir(torrent: *const tr_torrent) -> *const c_char {
    unimplemented!("forward stub: tr_torrentGetDownloadDir")
}

pub fn tr_torrentSetDownloadDir(torrent: *mut tr_torrent, path: *const c_char) {
    unimplemented!("forward stub: tr_torrentSetDownloadDir")
}

pub fn tr_torrentGetCurrentDir(tor: *const tr_torrent) -> *const c_char {
    unimplemented!("forward stub: tr_torrentGetCurrentDir")
}

pub fn tr_torrentGetTrackerList(tor: *const tr_torrent) -> Vec<u8> {
    unimplemented!("forward stub: tr_torrentGetTrackerList")
}

pub fn tr_torrentGetTrackerListToBuf(tor: *const tr_torrent, buf: *mut u8, buflen: usize) -> usize {
    unimplemented!("forward stub: tr_torrentGetTrackerListToBuf")
}

pub fn tr_torrentSetTrackerList(tor: *mut tr_torrent, text: *const c_char) -> bool {
    unimplemented!("forward stub: tr_torrentSetTrackerList")
}

pub fn tr_torrentManualUpdate(torrent: *mut tr_torrent) {
    unimplemented!("forward stub: tr_torrentManualUpdate")
}

pub fn tr_torrentCanManualUpdate(torrent: *const tr_torrent) -> bool {
    unimplemented!("forward stub: tr_torrentCanManualUpdate")
}

pub fn tr_torrentPeers(torrent: *const tr_torrent, peer_count: *mut usize) -> *mut tr_peer_stat {
    unimplemented!("forward stub: tr_torrentPeers")
}

pub fn tr_torrentPeersFree(peer_stats: *mut tr_peer_stat, peer_count: usize) {
    unimplemented!("forward stub: tr_torrentPeersFree")
}

pub fn tr_torrentTracker(torrent: *const tr_torrent, i: usize) -> tr_tracker_view {
    unimplemented!("forward stub: tr_torrentTracker")
}

pub fn tr_torrentTrackerCount(torrent: *const tr_torrent) -> usize {
    unimplemented!("forward stub: tr_torrentTrackerCount")
}

pub fn tr_torrentFile(torrent: *const tr_torrent, file: tr_file_index_t) -> tr_file_view {
    unimplemented!("forward stub: tr_torrentFile")
}

pub fn tr_torrentFileCount(torrent: *const tr_torrent) -> usize {
    unimplemented!("forward stub: tr_torrentFileCount")
}

pub fn tr_torrentWebseed(torrent: *const tr_torrent, nth: usize) -> tr_webseed_view {
    unimplemented!("forward stub: tr_torrentWebseed")
}

pub fn tr_torrentWebseedCount(torrent: *const tr_torrent) -> usize {
    unimplemented!("forward stub: tr_torrentWebseedCount")
}

pub fn tr_torrentView(tor: *const tr_torrent) -> tr_torrent_view {
    unimplemented!("forward stub: tr_torrentView")
}

pub fn tr_torrentFilename(tor: *const tr_torrent) -> Vec<u8> {
    unimplemented!("forward stub: tr_torrentFilename")
}

pub fn tr_torrentFilenameToBuf(tor: *const tr_torrent, buf: *mut u8, buflen: usize) -> usize {
    unimplemented!("forward stub: tr_torrentFilenameToBuf")
}

pub fn tr_torrentAvailability(torrent: *const tr_torrent, tab: *mut i8, size: i32) {
    unimplemented!("forward stub: tr_torrentAvailability")
}

pub fn tr_torrentAmountFinished(torrent: *const tr_torrent, tab: *mut f32, n_tabs: i32) {
    unimplemented!("forward stub: tr_torrentAmountFinished")
}

pub fn tr_torrentHasMetadata(tor: *const tr_torrent) -> bool {
    unimplemented!("forward stub: tr_torrentHasMetadata")
}

pub fn tr_torrentStat(torrent: *mut tr_torrent) -> *const tr_stat {
    unimplemented!("forward stub: tr_torrentStat")
}

// [deviation: torrent.001]
// Forward members of tr_torrent (torrent.h, wave 5) used by the LC modules (cache, inout). Never called in W3 (no LC test).
pub struct tr_torrent_error {
    _opaque: [u8; 0],
}

impl tr_torrent_error {
    pub fn error_type(&self) -> tr_stat_errtype {
        unimplemented!("forward stub: tr_torrent::ErrorInfo::error_type")
    }
    pub fn set_local_error(&mut self, errmsg: &[u8]) {
        unimplemented!("forward stub: tr_torrent::ErrorInfo::set_local_error")
    }
}

impl tr_torrent {
    pub fn id(&self) -> tr_torrent_id_t {
        unimplemented!("forward stub: tr_torrent::id")
    }
    pub fn name(&self) -> &[u8] {
        unimplemented!("forward stub: tr_torrent::name")
    }
    pub fn block_loc(&self, block: tr_block_index_t) -> tr_block_info__Location {
        unimplemented!("forward stub: tr_torrent::block_loc")
    }
    pub fn block_span_for_file(&self, file: tr_file_index_t) -> tr_block_span_t {
        unimplemented!("forward stub: tr_torrent::block_span_for_file")
    }
    pub fn block_span_for_piece(&self, piece: tr_piece_index_t) -> tr_block_span_t {
        unimplemented!("forward stub: tr_torrent::block_span_for_piece")
    }
    pub fn block_info(&self) -> &tr_block_info {
        unimplemented!("forward stub: tr_torrent::block_info")
    }
    pub fn block_size(&self, block: tr_block_index_t) -> u32 {
        unimplemented!("forward stub: tr_torrent::block_size")
    }
    pub fn piece_size__2(&self, piece: tr_piece_index_t) -> u32 {
        unimplemented!("forward stub: tr_torrent::piece_size")
    }
    pub fn piece_count(&self) -> tr_piece_index_t {
        unimplemented!("forward stub: tr_torrent::piece_count")
    }
    pub fn piece_hash(&self, piece: tr_piece_index_t) -> &tr_sha1_digest_t {
        unimplemented!("forward stub: tr_torrent::piece_hash")
    }
    pub fn file_count(&self) -> tr_file_index_t {
        unimplemented!("forward stub: tr_torrent::file_count")
    }
    pub fn file_size(&self, file: tr_file_index_t) -> u64 {
        unimplemented!("forward stub: tr_torrent::file_size")
    }
    pub fn file_is_wanted(&self, file: tr_file_index_t) -> bool {
        unimplemented!("forward stub: tr_torrent::file_is_wanted")
    }
    pub fn file_offset(&self, loc: tr_block_info__Location) -> tr_file_piece_map__file_offset_t {
        unimplemented!("forward stub: tr_torrent::file_offset")
    }
    pub fn file_subpath(&self, file: tr_file_index_t) -> tr_interned_string {
        unimplemented!("forward stub: tr_torrent::file_subpath")
    }
    pub fn find_file(&self, file: tr_file_index_t) -> Option<tr_torrent_files__FoundFile> {
        unimplemented!("forward stub: tr_torrent::find_file")
    }
    pub fn current_dir(&self) -> tr_interned_string {
        unimplemented!("forward stub: tr_torrent::current_dir")
    }
    pub fn error(&mut self) -> &mut tr_torrent_error {
        unimplemented!("forward stub: tr_torrent::error")
    }
}

// [deviation: torrent.003]
impl tr_torrent {
    pub fn info_hash(&self) -> &tr_sha1_digest_t {
        unimplemented!("forward stub: tr_torrent::info_hash")
    }
    pub fn piece_is_wanted(&self, piece: tr_piece_index_t) -> bool {
        unimplemented!("forward stub: tr_torrent::piece_is_wanted")
    }
    pub fn obfuscated_hash_equals(&self, test: &tr_sha1_digest_t) -> bool {
        unimplemented!("forward stub: tr_torrent::obfuscated_hash_equals")
    }
}

// [deviation: torrent.004]
impl tr_torrent {
    pub fn bandwidth(&mut self) -> &mut crate::bandwidth::tr_bandwidth {
        unimplemented!("forward stub: tr_torrent::bandwidth")
    }
    pub fn bandwidth__2(&self) -> &crate::bandwidth::tr_bandwidth {
        unimplemented!("forward stub: tr_torrent::bandwidth (const)")
    }
    pub fn is_running(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_running")
    }
    pub fn is_done(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_done")
    }
    pub fn has_block(&self, block: tr_block_index_t) -> bool {
        unimplemented!("forward stub: tr_torrent::has_block")
    }
    pub fn byte_loc(&self, byte: u64) -> tr_block_info__Location {
        unimplemented!("forward stub: tr_torrent::byte_loc")
    }
}

// [deviation: torrent.002]
// tr_logAddErrorTor (torrent.h:1449), the torrent-named log macro, for the LC modules.
#[macro_export]
macro_rules! tr_logAddErrorTor {
    ($tor:expr, $($args:tt)*) => {
        $crate::tr_logAddError!($($args)*, ($tor).name())
    };
}

// [deviation: torrent.005]
// Forward members of tr_torrent used by torrent-magnet (torrent.h / torrent.cc, wave 5); compile-time only.
impl tr_torrent {
    pub fn has_metainfo(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::has_metainfo")
    }
    pub fn info_dict_size(&self) -> u64 {
        unimplemented!("forward stub: tr_torrent::info_dict_size")
    }
    pub fn info_dict_offset(&self) -> u64 {
        unimplemented!("forward stub: tr_torrent::info_dict_offset")
    }
    pub fn torrent_file(&self) -> Vec<u8> {
        unimplemented!("forward stub: tr_torrent::torrent_file")
    }
    pub fn magnet_file(&self) -> Vec<u8> {
        unimplemented!("forward stub: tr_torrent::magnet_file")
    }
    pub fn magnet(&self) -> Vec<u8> {
        unimplemented!("forward stub: tr_torrent::magnet")
    }
    pub fn metainfo(&self) -> &tr_torrent_metainfo {
        unimplemented!("forward stub: tr_torrent::metainfo")
    }
    pub fn set_metainfo(&mut self, metainfo: tr_torrent_metainfo) {
        unimplemented!("forward stub: tr_torrent::set_metainfo")
    }
}

// [deviation: torrent.005]
// torrent.h macros (torrent.h:1449 family), the torrent-named log macros used by torrent-magnet.
#[macro_export]
macro_rules! tr_logAddDebugTor {
    ($tor:expr, $($args:tt)*) => {
        $crate::tr_logAddDebug!($($args)*, ($tor).name())
    };
}

// [deviation: torrent.005]
#[macro_export]
macro_rules! tr_logAddWarnTor {
    ($tor:expr, $($args:tt)*) => {
        $crate::tr_logAddWarn!($($args)*, ($tor).name())
    };
}

// [deviation: peer_msgs.403]
#[macro_export]
macro_rules! tr_logAddTraceTor {
    ($tor:expr, $($args:tt)*) => {
        $crate::tr_logAddTrace!($($args)*, ($tor).name())
    };
}

// [deviation: peer_msgs.403]
// tr_torrent members used by peer_msgs.rs (4d): torrent.h:220-246, 551, 633, 671-686, peer_common/completion/block_info
// inherited members (tr_torrent_metainfo, tr_completion) are not reachable from this stub's tr_torrent; forward stubs until the torrent translation (W5).
impl tr_torrent {
    pub fn client_can_download(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::client_can_download")
    }

    pub fn is_public(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_public")
    }

    pub fn allows_pex(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::allows_pex")
    }

    pub fn is_private(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_private")
    }

    pub fn uses_session_limits(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::uses_session_limits")
    }

    pub fn uses_speed_limit(&self, _dir: tr_direction) -> bool {
        unimplemented!("forward stub: tr_torrent::uses_speed_limit")
    }

    pub fn speed_limit(
        &self,
        _dir: tr_direction,
    ) -> crate::session_alt_speeds::tr_session_alt_speeds__Speed {
        unimplemented!("forward stub: tr_torrent::speed_limit")
    }

    pub fn has_piece(&self, _piece: tr_piece_index_t) -> bool {
        unimplemented!("forward stub: tr_torrent::has_piece")
    }

    pub fn has_all(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::has_all")
    }

    pub fn has_none(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::has_none")
    }

    pub fn create_piece_bitfield(&self) -> Vec<u8> {
        unimplemented!("forward stub: tr_torrent::create_piece_bitfield")
    }

    pub fn ensure_piece_is_checked(&mut self, _piece: tr_piece_index_t) -> bool {
        unimplemented!("forward stub: tr_torrent::ensure_piece_is_checked")
    }

    pub fn piece_loc(
        &self,
        _piece: tr_piece_index_t,
        _offset: u32,
        _length: u32,
    ) -> tr_block_info__Location {
        unimplemented!("forward stub: tr_torrent::piece_loc")
    }

    pub fn block_last_loc(&self, _block: tr_block_index_t) -> tr_block_info__Location {
        unimplemented!("forward stub: tr_torrent::block_last_loc")
    }

    pub fn total_size(&self) -> u64 {
        unimplemented!("forward stub: tr_torrent::total_size")
    }
}

// D-022 forward-stub members for announcer (wave 4, 4g); the W5 torrent translation replaces them.
// [deviation: announcer.500]
impl tr_torrent {
    pub fn announce_list(&self) -> &crate::announce_list::tr_announce_list {
        unimplemented!("forward stub: tr_torrent::announce_list")
    }

    pub fn announce_key(&self) -> u32 {
        unimplemented!("forward stub: tr_torrent::announce_key")
    }

    pub fn is_partial_seed(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::is_partial_seed")
    }

    pub fn has_total(&self) -> u64 {
        unimplemented!("forward stub: tr_torrent::has_total")
    }
}

// [deviation: torrent.007]
impl tr_torrent {
    pub fn set_file_priorities(
        &mut self,
        _files: *const tr_file_index_t,
        _n_files: tr_file_index_t,
        _priority: tr_priority_t,
    ) {
        unimplemented!("forward stub: tr_torrent::set_file_priorities")
    }

    pub fn init_files_wanted(
        &mut self,
        _files: *const tr_file_index_t,
        _n_files: usize,
        _wanted: bool,
    ) {
        unimplemented!("forward stub: tr_torrent::init_files_wanted")
    }
}

// [deviation: torrent.008]
// D-022 forward-stub members of tr_torrent used by resume.cc (wave 5, 5b); the W5 torrent translation (5c) replaces them.
impl tr_torrent {
    pub fn labels(&self) -> &tr_torrent__labels_t {
        unimplemented!("forward stub: tr_torrent::labels")
    }
    pub fn set_labels(&mut self, _new_labels: &tr_torrent__labels_t) {
        unimplemented!("forward stub: tr_torrent::set_labels")
    }
    pub fn bandwidth_group(&self) -> &tr_interned_string {
        unimplemented!("forward stub: tr_torrent::bandwidth_group")
    }
    pub fn set_bandwidth_group(&mut self, _group_name: &[u8]) {
        unimplemented!("forward stub: tr_torrent::set_bandwidth_group")
    }
    pub fn set_name(&mut self, _name: &[u8]) {
        unimplemented!("forward stub: tr_torrent::set_name")
    }
    pub fn set_file_subpath(&mut self, _file: tr_file_index_t, _subpath: &[u8]) {
        unimplemented!("forward stub: tr_torrent::set_file_subpath")
    }
    pub fn set_file_priority(&mut self, _file: tr_file_index_t, _priority: tr_priority_t) {
        unimplemented!("forward stub: tr_torrent::set_file_priority")
    }
    pub fn info_hash_string(&self) -> &crate::crypto_utils::tr_sha1_string {
        unimplemented!("forward stub: tr_torrent::info_hash_string")
    }
    pub fn resume_file(&self) -> Vec<u8> {
        unimplemented!("forward stub: tr_torrent::resume_file")
    }
    pub fn piece_span_for_file(&self, _file: tr_file_index_t) -> tr_file_piece_map__piece_span_t {
        unimplemented!("forward stub: tr_torrent::piece_span_for_file")
    }
    pub fn download_dir(&self) -> tr_interned_string {
        unimplemented!("forward stub: tr_torrent::download_dir")
    }
    pub fn incomplete_dir(&self) -> tr_interned_string {
        unimplemented!("forward stub: tr_torrent::incomplete_dir")
    }
    pub fn set_speed_limit(&mut self, _dir: tr_direction, _limit: crate::values::Speed) {
        unimplemented!("forward stub: tr_torrent::set_speed_limit")
    }
    pub fn use_speed_limit(&mut self, _dir: tr_direction, _do_use: bool) {
        unimplemented!("forward stub: tr_torrent::use_speed_limit")
    }
    pub fn set_peer_limit(&mut self, _val: u16) {
        unimplemented!("forward stub: tr_torrent::set_peer_limit")
    }
    pub fn set_sequential_download(&mut self, _is_sequential: bool) {
        unimplemented!("forward stub: tr_torrent::set_sequential_download")
    }
    pub fn set_sequential_download_from_piece(&mut self, _piece: tr_piece_index_t) -> bool {
        unimplemented!("forward stub: tr_torrent::set_sequential_download_from_piece")
    }
    pub fn seed_ratio(&self) -> f32 {
        unimplemented!("forward stub: tr_torrent::seed_ratio")
    }
    pub fn set_seed_ratio(&mut self, _desired_ratio: f64) {
        unimplemented!("forward stub: tr_torrent::set_seed_ratio")
    }
    pub fn seed_ratio_mode(&self) -> tr_ratiolimit {
        unimplemented!("forward stub: tr_torrent::seed_ratio_mode")
    }
    pub fn set_seed_ratio_mode(&mut self, _mode: tr_ratiolimit) {
        unimplemented!("forward stub: tr_torrent::set_seed_ratio_mode")
    }
    pub fn idle_limit_minutes(&self) -> u16 {
        unimplemented!("forward stub: tr_torrent::idle_limit_minutes")
    }
    pub fn set_idle_limit_minutes(&mut self, _idle_minutes: u16) {
        unimplemented!("forward stub: tr_torrent::set_idle_limit_minutes")
    }
    pub fn idle_limit_mode(&self) -> tr_idlelimit {
        unimplemented!("forward stub: tr_torrent::idle_limit_mode")
    }
    pub fn set_idle_limit_mode(&mut self, _mode: tr_idlelimit) {
        unimplemented!("forward stub: tr_torrent::set_idle_limit_mode")
    }
}

// [deviation: torrent.009]
// D-022 stub of torrent.h `tr_torrent::ResumeHelper` (the resume.cc helper; 5c replaces it).
pub struct tr_torrent__ResumeHelper {
    _opaque: [u8; 0],
}

impl tr_torrent__ResumeHelper {
    pub fn load_checked_pieces(&mut self, _checked: &tr_bitfield, _mtimes: *const i64) {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::load_checked_pieces")
    }
    pub fn load_blocks(&mut self, _blocks: tr_bitfield) {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::load_blocks")
    }
    pub fn load_date_added(&mut self, _when: i64) {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::load_date_added")
    }
    pub fn load_date_done(&mut self, _when: i64) {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::load_date_done")
    }
    pub fn load_download_dir(&mut self, _dir: &[u8]) {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::load_download_dir")
    }
    pub fn load_incomplete_dir(&mut self, _dir: &[u8]) {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::load_incomplete_dir")
    }
    pub fn load_seconds_downloading_before_current_start(&mut self, _when: i64) {
        unimplemented!(
            "forward stub: tr_torrent::ResumeHelper::load_seconds_downloading_before_current_start"
        )
    }
    pub fn load_seconds_seeding_before_current_start(&mut self, _when: i64) {
        unimplemented!(
            "forward stub: tr_torrent::ResumeHelper::load_seconds_seeding_before_current_start"
        )
    }
    pub fn load_start_when_stable(&mut self, _val: bool) {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::load_start_when_stable")
    }
    pub fn blocks(&self) -> &tr_bitfield {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::blocks")
    }
    pub fn checked_pieces(&self) -> &tr_bitfield {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::checked_pieces")
    }
    pub fn file_mtimes(&self) -> &Vec<i64> {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::file_mtimes")
    }
    pub fn date_active(&self) -> i64 {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::date_active")
    }
    pub fn date_added(&self) -> i64 {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::date_added")
    }
    pub fn date_done(&self) -> i64 {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::date_done")
    }
    pub fn seconds_downloading(&self, _now: i64) -> i64 {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::seconds_downloading")
    }
    pub fn seconds_seeding(&self, _now: i64) -> i64 {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::seconds_seeding")
    }
    pub fn start_when_stable(&self) -> bool {
        unimplemented!("forward stub: tr_torrent::ResumeHelper::start_when_stable")
    }
}
