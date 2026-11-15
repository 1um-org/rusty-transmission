// FORWARD-STUB (D-022): libtransmission/session.h, session.cc; replaced by the translation in wave 5
// [deviation: session.001]
use crate::cache::*;
use crate::error::*;
// [deviation: session.001]
use crate::net::*;
use crate::open_files::*;
use crate::torrent::*;
use crate::torrent_ctor::*;
use crate::torrent_magnet::*;
use crate::torrent_metainfo::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::ffi::{c_char, c_void};

// session.h:12 `#define TR_NAME "Transmission"` (RULEBOOK 1.3 item 15)
pub const TR_NAME: &[u8] = b"Transmission";

pub struct tr_session {
    // D-022 forward-stub member for peer-mgr.cc (wave 4, 4f)
    // [deviation: peer_mgr.654]
    pub top_bandwidth_: crate::bandwidth::tr_bandwidth,
    // D-022 forward-stub members for announcer (wave 4, 4g); the W5 session translation replaces them.
    // [deviation: announcer.501]
    pub announcer_: Option<Box<dyn crate::announcer::tr_announcer>>,
    // [deviation: session.001]
    pub cache: Option<Box<crate::cache::Cache>>,
    // [deviation: session.002]
    pub utp_context: *mut tr_libutp_sys::utp_context,
    // [deviation: session.002]
    pub utp_timer: Option<Box<dyn crate::timer::Timer>>,
    // [deviation: session.002]
    pub udp_core_: Option<Box<tr_session__tr_udp_core>>,
    // [deviation: session.007]
    pub dht_: Option<Box<dyn crate::tr_dht::tr_dht>>,
    // [deviation: session.007]
    pub announcer_udp_: Option<Box<dyn crate::announcer::tr_announcer_udp>>,
    // [deviation: session.004]
    pub session_mutex_: crate::shim::RecursiveMutex,
}

// [deviation: session.002]
// [deviation: session.006]
// tr_session::tr_udp_core (session.h:388): the declaration only, until session.h is translated (5d). Its members
// (new, Drop, sendto) are the translation in tr_udp.rs (5a). The fields are session.h:388's, in declaration order.
pub struct tr_session__tr_udp_core {
    pub udp_port_: tr_port,
    pub session_: *mut tr_session,
    pub udp4_socket_: tr_socket_t,
    pub udp6_socket_: tr_socket_t,
    pub udp4_event_: crate::utils_ev::evhelpers::event_unique_ptr,
    pub udp6_event_: crate::utils_ev::evhelpers::event_unique_ptr,
}

impl tr_session {
    pub fn am_in_session_thread(&self) -> bool {
        unimplemented!("forward stub: tr_session::am_in_session_thread")
    }
    pub fn allowsTCP(&self) -> bool {
        unimplemented!("forward stub: tr_session::allowsTCP")
    }
    // [deviation: session.002]
    pub fn allowsUTP(&self) -> bool {
        unimplemented!("forward stub: tr_session::allowsUTP")
    }
    // [deviation: session.002]
    pub fn addIncoming(&mut self, incoming: (tr_socket_address, *mut tr_libutp_sys::utp_socket)) {
        unimplemented!("forward stub: tr_session::addIncoming")
    }
    // [deviation: session.002]
    pub fn timerMaker(&mut self) -> &mut dyn crate::timer::TimerMaker {
        unimplemented!("forward stub: tr_session::timerMaker")
    }
    pub fn bind_address(&self, r#type: tr_address_type) -> tr_address {
        unimplemented!("forward stub: tr_session::bind_address")
    }
}

// [deviation: session.003]
impl tr_session {
    // [deviation: session.004]
    // SAFETY: `this` is a raw pointer to the live session (not a reference); the guard must not outlive the session, as upstream (D-081)
    pub unsafe fn unique_lock(this: *const tr_session) -> crate::shim::RecursiveRawGuard {
        // SAFETY: `this` is live (function note); `addr_of!` through the raw pointer keeps the caller's pointer provenance, so a later `&mut tr_session` reborrow from the same raw pointer does not invalidate the mutex pointer, and the guard holds no borrow of the session (D-080, D-081)
        unsafe { crate::shim::RecursiveRawGuard::new(std::ptr::addr_of!((*this).session_mutex_)) }
    }
    pub fn preferred_transports(&self) -> &Vec<crate::peer_io::tr_preferred_transport> {
        unimplemented!("forward stub: tr_session::preferred_transports")
    }
    pub fn event_base(&mut self) -> *mut tr_libevent_sys::event_base {
        unimplemented!("forward stub: tr_session::event_base")
    }
    pub fn run_in_session_thread<
        Func: 'static,
        Args: crate::session_thread::tr_session_thread__Args<Func> + 'static,
    >(
        &mut self,
        func: Func,
        args: Args,
    ) {
        unimplemented!("forward stub: tr_session::run_in_session_thread")
    }
    pub fn fetch(&self, options: crate::web::tr_web__FetchOptions) {
        unimplemented!("forward stub: tr_session::fetch")
    }
}

// web.h:184 `void tr_sessionFetch(struct tr_session*, tr_web::FetchOptions&&)`, defined session.cc:369 (W5)
pub fn tr_sessionFetch(session: *mut tr_session, options: crate::web::tr_web__FetchOptions) {
    unimplemented!("forward stub: tr_sessionFetch")
}

pub fn tr_sessionInit(
    config_dir: &[u8],
    message_queueing_enabled: bool,
    settings: &tr_variant,
) -> *mut tr_session {
    unimplemented!("forward stub: tr_sessionInit")
}
pub fn tr_sessionClose(session: Option<&mut tr_session>, timeout_secs: usize) {
    unimplemented!("forward stub: tr_sessionClose")
}
pub fn tr_sessionGetDownloadDir(session: &tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetDownloadDir")
}
pub fn tr_sessionGetIncompleteDir(session: &tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetIncompleteDir")
}
pub fn tr_sessionIsIncompleteDirEnabled(session: &tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsIncompleteDirEnabled")
}

pub fn tr_sessionLock(session: *const tr_session) -> std::sync::MutexGuard<'static, ()> {
    unimplemented!("forward stub: tr_sessionLock")
}

pub fn tr_sessionGetDefaultSettings() -> tr_variant {
    unimplemented!("forward stub: tr_sessionGetDefaultSettings")
}

pub fn tr_sessionGetSettings(session: *const tr_session) -> tr_variant {
    unimplemented!("forward stub: tr_sessionGetSettings")
}

pub fn tr_sessionLoadSettings(config_dir: &[u8], app_defaults: *const tr_variant) -> tr_variant {
    unimplemented!("forward stub: tr_sessionLoadSettings")
}

pub fn tr_sessionSaveSettings(
    session: *mut tr_session,
    config_dir: *const c_char,
    client_settings: *const tr_variant,
) {
    unimplemented!("forward stub: tr_sessionSaveSettings")
}

pub fn tr_sessionSet(session: *mut tr_session, settings: *const tr_variant) {
    unimplemented!("forward stub: tr_sessionSet")
}

pub fn tr_sessionReloadBlocklists(session: *mut tr_session) {
    unimplemented!("forward stub: tr_sessionReloadBlocklists")
}

pub fn tr_sessionGetConfigDir(session: *const tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetConfigDir")
}

pub fn tr_sessionConfigDirIsContended(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionConfigDirIsContended")
}

pub fn tr_sessionSetDownloadDir(session: *mut tr_session, download_dir: *const c_char) {
    unimplemented!("forward stub: tr_sessionSetDownloadDir")
}

pub fn tr_sessionSetIncompleteDir(session: *mut tr_session, dir: *const c_char) {
    unimplemented!("forward stub: tr_sessionSetIncompleteDir")
}

pub fn tr_sessionSetIncompleteDirEnabled(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetIncompleteDirEnabled")
}

pub fn tr_sessionIsIncompleteFileNamingEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsIncompleteFileNamingEnabled")
}

pub fn tr_sessionSetIncompleteFileNamingEnabled(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetIncompleteFileNamingEnabled")
}

pub fn tr_sessionIsRPCEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsRPCEnabled")
}

pub fn tr_sessionSetRPCEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetRPCEnabled")
}

pub fn tr_sessionGetRPCPort(session: *const tr_session) -> u16 {
    unimplemented!("forward stub: tr_sessionGetRPCPort")
}

pub fn tr_sessionSetRPCPort(session: *mut tr_session, port: u16) {
    unimplemented!("forward stub: tr_sessionSetRPCPort")
}

pub fn tr_sessionGetRPCWhitelist(session: *const tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetRPCWhitelist")
}

pub fn tr_sessionSetRPCWhitelist(session: *mut tr_session, whitelist: *const c_char) {
    unimplemented!("forward stub: tr_sessionSetRPCWhitelist")
}

pub fn tr_sessionGetRPCWhitelistEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionGetRPCWhitelistEnabled")
}

pub fn tr_sessionSetRPCWhitelistEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetRPCWhitelistEnabled")
}

pub fn tr_sessionGetRPCPassword(session: *const tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetRPCPassword")
}

pub fn tr_sessionSetRPCPassword(session: *mut tr_session, password: *const c_char) {
    unimplemented!("forward stub: tr_sessionSetRPCPassword")
}

pub fn tr_sessionGetRPCUsername(session: *const tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetRPCUsername")
}

pub fn tr_sessionSetRPCUsername(session: *mut tr_session, username: *const c_char) {
    unimplemented!("forward stub: tr_sessionSetRPCUsername")
}

pub fn tr_sessionIsRPCPasswordEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsRPCPasswordEnabled")
}

pub fn tr_sessionSetRPCPasswordEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetRPCPasswordEnabled")
}

pub fn tr_sessionSetDefaultTrackers(session: *mut tr_session, trackers: *const c_char) {
    unimplemented!("forward stub: tr_sessionSetDefaultTrackers")
}

pub fn tr_sessionSetRPCCallback(
    session: *mut tr_session,
    func: tr_rpc_func,
    user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_sessionSetRPCCallback")
}

pub fn tr_sessionGetStats(session: *const tr_session) -> tr_session_stats {
    unimplemented!("forward stub: tr_sessionGetStats")
}

pub fn tr_sessionGetCumulativeStats(session: *const tr_session) -> tr_session_stats {
    unimplemented!("forward stub: tr_sessionGetCumulativeStats")
}

pub fn tr_sessionClearStats(session: *mut tr_session) {
    unimplemented!("forward stub: tr_sessionClearStats")
}

pub fn tr_sessionIsPexEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsPexEnabled")
}

pub fn tr_sessionSetPexEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetPexEnabled")
}

pub fn tr_sessionIsDHTEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsDHTEnabled")
}

pub fn tr_sessionSetDHTEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetDHTEnabled")
}

pub fn tr_sessionIsUTPEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsUTPEnabled")
}

pub fn tr_sessionSetUTPEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetUTPEnabled")
}

pub fn tr_sessionIsLPDEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsLPDEnabled")
}

pub fn tr_sessionSetLPDEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetLPDEnabled")
}

pub fn tr_sessionGetCacheLimit_MB(session: *const tr_session) -> usize {
    unimplemented!("forward stub: tr_sessionGetCacheLimit_MB")
}

pub fn tr_sessionSetCacheLimit_MB(session: *mut tr_session, mbytes: usize) {
    unimplemented!("forward stub: tr_sessionSetCacheLimit_MB")
}

pub fn tr_sessionGetEncryption(session: *const tr_session) -> tr_encryption_mode {
    unimplemented!("forward stub: tr_sessionGetEncryption")
}

pub fn tr_sessionSetEncryption(session: *mut tr_session, mode: tr_encryption_mode) {
    unimplemented!("forward stub: tr_sessionSetEncryption")
}

pub fn tr_sessionIsPortForwardingEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsPortForwardingEnabled")
}

pub fn tr_sessionSetPortForwardingEnabled(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetPortForwardingEnabled")
}

pub fn tr_sessionGetPeerPort(session: *const tr_session) -> u16 {
    unimplemented!("forward stub: tr_sessionGetPeerPort")
}

pub fn tr_sessionSetPeerPort(session: *mut tr_session, port: u16) {
    unimplemented!("forward stub: tr_sessionSetPeerPort")
}

pub fn tr_sessionSetPeerPortRandom(session: *mut tr_session) -> u16 {
    unimplemented!("forward stub: tr_sessionSetPeerPortRandom")
}

pub fn tr_sessionGetPeerPortRandomOnStart(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionGetPeerPortRandomOnStart")
}

pub fn tr_sessionSetPeerPortRandomOnStart(session: *mut tr_session, random: bool) {
    unimplemented!("forward stub: tr_sessionSetPeerPortRandomOnStart")
}

pub fn tr_sessionGetPortForwarding(session: *const tr_session) -> tr_port_forwarding_state {
    unimplemented!("forward stub: tr_sessionGetPortForwarding")
}

pub fn tr_sessionGetSpeedLimit_KBps(session: *const tr_session, dir: tr_direction) -> usize {
    unimplemented!("forward stub: tr_sessionGetSpeedLimit_KBps")
}

pub fn tr_sessionSetSpeedLimit_KBps(
    session: *mut tr_session,
    dir: tr_direction,
    limit_kbyps: usize,
) {
    unimplemented!("forward stub: tr_sessionSetSpeedLimit_KBps")
}

pub fn tr_sessionIsSpeedLimited(session: *const tr_session, dir: tr_direction) -> bool {
    unimplemented!("forward stub: tr_sessionIsSpeedLimited")
}

pub fn tr_sessionLimitSpeed(session: *mut tr_session, dir: tr_direction, limited: bool) {
    unimplemented!("forward stub: tr_sessionLimitSpeed")
}

pub fn tr_sessionGetAltSpeed_KBps(session: *const tr_session, dir: tr_direction) -> usize {
    unimplemented!("forward stub: tr_sessionGetAltSpeed_KBps")
}

pub fn tr_sessionSetAltSpeed_KBps(session: *mut tr_session, dir: tr_direction, limit_kbyps: usize) {
    unimplemented!("forward stub: tr_sessionSetAltSpeed_KBps")
}

pub fn tr_sessionUsesAltSpeed(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionUsesAltSpeed")
}

pub fn tr_sessionUseAltSpeed(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionUseAltSpeed")
}

pub fn tr_sessionUsesAltSpeedTime(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionUsesAltSpeedTime")
}

pub fn tr_sessionUseAltSpeedTime(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionUseAltSpeedTime")
}

pub fn tr_sessionGetAltSpeedBegin(session: *const tr_session) -> usize {
    unimplemented!("forward stub: tr_sessionGetAltSpeedBegin")
}

pub fn tr_sessionSetAltSpeedBegin(session: *mut tr_session, minutes_since_midnight: usize) {
    unimplemented!("forward stub: tr_sessionSetAltSpeedBegin")
}

pub fn tr_sessionGetAltSpeedEnd(session: *const tr_session) -> usize {
    unimplemented!("forward stub: tr_sessionGetAltSpeedEnd")
}

pub fn tr_sessionSetAltSpeedEnd(session: *mut tr_session, minutes_since_midnight: usize) {
    unimplemented!("forward stub: tr_sessionSetAltSpeedEnd")
}

pub fn tr_sessionGetAltSpeedDay(session: *const tr_session) -> tr_sched_day {
    unimplemented!("forward stub: tr_sessionGetAltSpeedDay")
}

pub fn tr_sessionSetAltSpeedDay(session: *mut tr_session, day: tr_sched_day) {
    unimplemented!("forward stub: tr_sessionSetAltSpeedDay")
}

pub fn tr_sessionSetAltSpeedFunc(
    session: *mut tr_session,
    func: tr_altSpeedFunc,
    user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_sessionSetAltSpeedFunc")
}

pub fn tr_sessionGetRawSpeed_KBps(session: *const tr_session, dir: tr_direction) -> f64 {
    unimplemented!("forward stub: tr_sessionGetRawSpeed_KBps")
}

pub fn tr_sessionIsRatioLimited(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsRatioLimited")
}

pub fn tr_sessionSetRatioLimited(session: *mut tr_session, is_limited: bool) {
    unimplemented!("forward stub: tr_sessionSetRatioLimited")
}

pub fn tr_sessionGetRatioLimit(session: *const tr_session) -> f64 {
    unimplemented!("forward stub: tr_sessionGetRatioLimit")
}

pub fn tr_sessionSetRatioLimit(session: *mut tr_session, desired_ratio: f64) {
    unimplemented!("forward stub: tr_sessionSetRatioLimit")
}

pub fn tr_sessionIsIdleLimited(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsIdleLimited")
}

pub fn tr_sessionSetIdleLimited(session: *mut tr_session, is_limited: bool) {
    unimplemented!("forward stub: tr_sessionSetIdleLimited")
}

pub fn tr_sessionGetIdleLimit(session: *const tr_session) -> u16 {
    unimplemented!("forward stub: tr_sessionGetIdleLimit")
}

pub fn tr_sessionSetIdleLimit(session: *mut tr_session, idle_minutes: u16) {
    unimplemented!("forward stub: tr_sessionSetIdleLimit")
}

pub fn tr_sessionGetPeerLimit(session: *const tr_session) -> u16 {
    unimplemented!("forward stub: tr_sessionGetPeerLimit")
}

pub fn tr_sessionSetPeerLimit(session: *mut tr_session, max_global_peers: u16) {
    unimplemented!("forward stub: tr_sessionSetPeerLimit")
}

pub fn tr_sessionGetPeerLimitPerTorrent(session: *const tr_session) -> u16 {
    unimplemented!("forward stub: tr_sessionGetPeerLimitPerTorrent")
}

pub fn tr_sessionSetPeerLimitPerTorrent(session: *mut tr_session, max_peers: u16) {
    unimplemented!("forward stub: tr_sessionSetPeerLimitPerTorrent")
}

pub fn tr_sessionGetPaused(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionGetPaused")
}

pub fn tr_sessionSetPaused(session: *mut tr_session, is_paused: bool) {
    unimplemented!("forward stub: tr_sessionSetPaused")
}

pub fn tr_sessionSetDeleteSource(session: *mut tr_session, delete_source: bool) {
    unimplemented!("forward stub: tr_sessionSetDeleteSource")
}

pub fn tr_sessionGetAntiBruteForceThreshold(session: *const tr_session) -> i32 {
    unimplemented!("forward stub: tr_sessionGetAntiBruteForceThreshold")
}

pub fn tr_sessionSetAntiBruteForceThreshold(session: *mut tr_session, max_bad_requests: i32) {
    unimplemented!("forward stub: tr_sessionSetAntiBruteForceThreshold")
}

pub fn tr_sessionGetAntiBruteForceEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionGetAntiBruteForceEnabled")
}

pub fn tr_sessionSetAntiBruteForceEnabled(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetAntiBruteForceEnabled")
}

pub fn tr_sessionGetQueueSize(session: *const tr_session, dir: tr_direction) -> usize {
    unimplemented!("forward stub: tr_sessionGetQueueSize")
}

pub fn tr_sessionSetQueueSize(
    session: *mut tr_session,
    dir: tr_direction,
    max_simultaneous_torrents: usize,
) {
    unimplemented!("forward stub: tr_sessionSetQueueSize")
}

pub fn tr_sessionGetQueueEnabled(session: *const tr_session, dir: tr_direction) -> bool {
    unimplemented!("forward stub: tr_sessionGetQueueEnabled")
}

pub fn tr_sessionSetQueueEnabled(
    session: *mut tr_session,
    dir: tr_direction,
    do_limit_simultaneous_torrents: bool,
) {
    unimplemented!("forward stub: tr_sessionSetQueueEnabled")
}

pub fn tr_sessionGetQueueStalledMinutes(session: *const tr_session) -> usize {
    unimplemented!("forward stub: tr_sessionGetQueueStalledMinutes")
}

pub fn tr_sessionSetQueueStalledMinutes(session: *mut tr_session, minutes: i32) {
    unimplemented!("forward stub: tr_sessionSetQueueStalledMinutes")
}

pub fn tr_sessionGetQueueStalledEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionGetQueueStalledEnabled")
}

pub fn tr_sessionSetQueueStalledEnabled(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetQueueStalledEnabled")
}

pub fn tr_sessionSetQueueStartCallback(
    session: *mut tr_session,
    cb_1: Box<dyn Fn()>,
    user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_sessionSetQueueStartCallback")
}

pub fn tr_sessionSetCompleteVerifyEnabled(session: *mut tr_session, enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetCompleteVerifyEnabled")
}

pub fn tr_sessionLoadTorrents(session: *mut tr_session, ctor: *mut tr_ctor) -> usize {
    unimplemented!("forward stub: tr_sessionLoadTorrents")
}

pub fn tr_sessionGetAllTorrents(
    session: *mut tr_session,
    buf: &mut *mut tr_torrent,
    buflen: usize,
) -> usize {
    unimplemented!("forward stub: tr_sessionGetAllTorrents")
}

pub fn tr_sessionGetScript(session: *const tr_session, type_: TrScript) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetScript")
}

pub fn tr_sessionSetScript(
    session: *mut tr_session,
    type_: TrScript,
    script_filename: *const c_char,
) {
    unimplemented!("forward stub: tr_sessionSetScript")
}

pub fn tr_sessionIsScriptEnabled(session: *const tr_session, type_: TrScript) -> bool {
    unimplemented!("forward stub: tr_sessionIsScriptEnabled")
}

pub fn tr_sessionSetScriptEnabled(session: *mut tr_session, type_: TrScript, enabled: bool) {
    unimplemented!("forward stub: tr_sessionSetScriptEnabled")
}

pub fn tr_blocklistSetContent(session: *mut tr_session, content_filename: *const c_char) -> usize {
    unimplemented!("forward stub: tr_blocklistSetContent")
}

pub fn tr_blocklistGetRuleCount(session: *const tr_session) -> usize {
    unimplemented!("forward stub: tr_blocklistGetRuleCount")
}

pub fn tr_blocklistExists(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_blocklistExists")
}

pub fn tr_blocklistIsEnabled(session: *const tr_session) -> bool {
    unimplemented!("forward stub: tr_blocklistIsEnabled")
}

pub fn tr_blocklistSetEnabled(session: *mut tr_session, is_enabled: bool) {
    unimplemented!("forward stub: tr_blocklistSetEnabled")
}

pub fn tr_blocklistGetURL(session: *const tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_blocklistGetURL")
}

pub fn tr_blocklistSetURL(session: *mut tr_session, url: *const c_char) {
    unimplemented!("forward stub: tr_blocklistSetURL")
}

pub fn tr_sessionSetCompletenessCallback(
    session: *mut tr_session,
    callback: tr_torrent_completeness_func,
    user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_sessionSetCompletenessCallback")
}

pub fn tr_sessionSetMetadataCallback(
    session: *mut tr_session,
    callback: tr_session_metadata_func,
    user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_sessionSetMetadataCallback")
}

pub fn tr_sessionSetRatioLimitHitCallback(
    session: *mut tr_session,
    callback: tr_session_ratio_limit_hit_func,
    user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_sessionSetRatioLimitHitCallback")
}

pub fn tr_sessionSetIdleLimitHitCallback(
    session: *mut tr_session,
    callback: tr_session_idle_limit_hit_func,
    user_data: *mut c_void,
) {
    unimplemented!("forward stub: tr_sessionSetIdleLimitHitCallback")
}

// [deviation: session.001]
// Forward members of tr_session (session.h, wave 5) used by the LC modules (inout, cache, peer_socket). Never called in W3.
impl tr_session {
    pub fn preallocationMode(&self) -> tr_open_files__Preallocation {
        unimplemented!("forward stub: tr_session::preallocationMode")
    }
    pub fn isIncompleteFileNamingEnabled(&self) -> bool {
        unimplemented!("forward stub: tr_session::isIncompleteFileNamingEnabled")
    }
    pub fn add_file_created(&mut self) {
        unimplemented!("forward stub: tr_session::add_file_created")
    }
    pub fn openFiles(&mut self) -> &mut tr_open_files {
        unimplemented!("forward stub: tr_session::openFiles")
    }
    pub fn setSocketDiffServ(&self, sock: tr_socket_t, address_type: tr_address_type) {
        unimplemented!("forward stub: tr_session::setSocketDiffServ")
    }
    pub fn peerCongestionAlgorithm(&self) -> &[u8] {
        unimplemented!("forward stub: tr_session::peerCongestionAlgorithm")
    }
    pub fn peerLimit(&self) -> u16 {
        unimplemented!("forward stub: tr_session::peerLimit")
    }
}

// [deviation: session.005]
// Forward members of tr_session used by torrent-magnet (session.h / session.cc, wave 5); compile-time only.
impl tr_session {
    // [deviation: session.009]
    pub fn torrents(&mut self) -> &mut crate::torrents::tr_torrents {
        unimplemented!("forward stub: tr_session::torrents")
    }
}

// [deviation: session.005]
impl tr_session {
    // SAFETY: `this` is a raw pointer to the live session (not a reference), as upstream queue_session_thread requires (D-081)
    pub unsafe fn queue_session_thread<F: FnOnce() + 'static>(this: *mut tr_session, func: F) {
        unimplemented!("forward stub: tr_session::queue_session_thread")
    }
}

// [deviation: peer_msgs.405]
// tr_session members used by peer_msgs.rs (4d): session.h:790, 942, 954, 989, 1036, 1112, 1152, 1195; forward stubs until the session translation.
impl tr_session {
    pub fn allowsDHT(&self) -> bool {
        unimplemented!("forward stub: tr_session::allowsDHT")
    }

    pub fn udpPort(&self) -> tr_port {
        unimplemented!("forward stub: tr_session::udpPort")
    }

    pub fn reqq(&self) -> usize {
        unimplemented!("forward stub: tr_session::reqq")
    }

    pub fn encryptionMode(&self) -> tr_encryption_mode {
        unimplemented!("forward stub: tr_session::encryptionMode")
    }

    pub fn global_address(&self, _type: tr_address_type) -> Option<tr_address> {
        unimplemented!("forward stub: tr_session::global_address")
    }

    pub fn advertisedPeerPort(&self) -> tr_port {
        unimplemented!("forward stub: tr_session::advertisedPeerPort")
    }

    pub fn active_speed_limit(
        &self,
        _dir: tr_direction,
    ) -> Option<crate::session_alt_speeds::tr_session_alt_speeds__Speed> {
        unimplemented!("forward stub: tr_session::active_speed_limit")
    }

    pub fn maybe_add_dht_node(&mut self, _addr: &tr_address, _port: tr_port) {
        unimplemented!("forward stub: tr_session::maybe_add_dht_node")
    }
}

// D-022 forward-stub members of tr_session used by peer-mgr.cc (wave 4, 4f); the W5 session translation replaces them.
impl tr_session {
    // [deviation: peer_mgr.654]
    pub fn uploadSlotsPerTorrent(&self) -> usize {
        unimplemented!("forward stub: tr_session::uploadSlotsPerTorrent")
    }
    pub fn blocklist(&mut self) -> &mut crate::blocklist::Blocklists {
        unimplemented!("forward stub: tr_session::blocklist")
    }
    pub fn add_uploaded(&self, _n: u32) {
        unimplemented!("forward stub: tr_session::add_uploaded")
    }
    pub fn add_downloaded(&self, _n: u32) {
        unimplemented!("forward stub: tr_session::add_downloaded")
    }
}

// D-022 forward-stub members for announcer (wave 4, 4g); the W5 session translation replaces them.
// [deviation: announcer.501]
impl tr_session {
    pub fn defaultTrackers(&self) -> &crate::announce_list::tr_announce_list {
        unimplemented!("forward stub: tr_session::defaultTrackers")
    }

    pub fn shouldScrapePausedTorrents(&self) -> bool {
        unimplemented!("forward stub: tr_session::shouldScrapePausedTorrents")
    }

    pub fn set_global_address(&mut self, _addr: &crate::net::tr_address) -> bool {
        unimplemented!("forward stub: tr_session::set_global_address")
    }

    // [deviation: session.007]
    pub fn downloadDir(&self) -> &Vec<u8> {
        unimplemented!("forward stub: tr_session::downloadDir")
    }

    // [deviation: session.007]
    pub fn shouldPauseAddedTorrents(&self) -> bool {
        unimplemented!("forward stub: tr_session::shouldPauseAddedTorrents")
    }

    // [deviation: session.007]
    pub fn peerLimitPerTorrent(&self) -> usize {
        unimplemented!("forward stub: tr_session::peerLimitPerTorrent")
    }

    // [deviation: session.007]
    pub fn shouldDeleteSource(&self) -> bool {
        unimplemented!("forward stub: tr_session::shouldDeleteSource")
    }

    // [deviation: session.007]
    pub fn useAnnounceIP(&self) -> bool {
        unimplemented!("forward stub: tr_session::useAnnounceIP")
    }

    // [deviation: session.007]
    pub fn announceIP(&self) -> &Vec<u8> {
        unimplemented!("forward stub: tr_session::announceIP")
    }

    // [deviation: session.007]
    pub fn has_ip_protocol(&self, _ip_protocol: crate::net::tr_address_type) -> bool {
        unimplemented!("forward stub: tr_session::has_ip_protocol")
    }

    // [deviation: session.007]
    pub fn source_address(
        &self,
        _ip_protocol: crate::net::tr_address_type,
    ) -> Option<crate::net::tr_address> {
        unimplemented!("forward stub: tr_session::source_address")
    }
}

// [deviation: session.008]
// D-022 forward-stub member of tr_session used by resume.cc (session.h:658, `resumeDir()`); 5d replaces it.
impl tr_session {
    pub fn resumeDir(&self) -> &Vec<u8> {
        unimplemented!("forward stub: tr_session::resumeDir")
    }
}

// [deviation: session.009]
// D-022 forward-stub members of tr_session used by torrent.rs (wave 5, 5c); the W5 session translation (5d) replaces them.
impl tr_session {
    pub fn addTorrent(&mut self, _tor: *mut tr_torrent) {
        unimplemented!("forward stub: tr_session::addTorrent")
    }
    pub fn allowsLPD(&self) -> bool {
        unimplemented!("forward stub: tr_session::allowsLPD")
    }
    pub fn allows_pex(&self) -> bool {
        unimplemented!("forward stub: tr_session::allows_pex")
    }
    pub fn close_torrent_file(&mut self, _tor: &tr_torrent, _file_num: tr_file_index_t) {
        unimplemented!("forward stub: tr_session::close_torrent_file")
    }
    pub fn close_torrent_files(&mut self, _tor_id: tr_torrent_id_t) {
        unimplemented!("forward stub: tr_session::close_torrent_files")
    }
    pub fn count_queue_free_slots(&self, _dir: tr_direction) -> usize {
        unimplemented!("forward stub: tr_session::count_queue_free_slots")
    }
    pub fn desiredRatio(&self) -> f64 {
        unimplemented!("forward stub: tr_session::desiredRatio")
    }
    pub fn flush_torrent_files(&self, _tor_id: tr_torrent_id_t) {
        unimplemented!("forward stub: tr_session::flush_torrent_files")
    }
    pub fn getBandwidthGroup(&mut self, _name: &[u8]) -> &mut crate::bandwidth::tr_bandwidth {
        unimplemented!("forward stub: tr_session::getBandwidthGroup")
    }
    pub fn idleLimitMinutes(&self) -> usize {
        unimplemented!("forward stub: tr_session::idleLimitMinutes")
    }
    pub fn incompleteDir(&self) -> &Vec<u8> {
        unimplemented!("forward stub: tr_session::incompleteDir")
    }
    pub fn isClosing(&self) -> bool {
        unimplemented!("forward stub: tr_session::isClosing")
    }
    pub fn isIdleLimited(&self) -> bool {
        unimplemented!("forward stub: tr_session::isIdleLimited")
    }
    pub fn isRatioLimited(&self) -> bool {
        unimplemented!("forward stub: tr_session::isRatioLimited")
    }
    pub fn mayWriteConfigDir(&self) -> bool {
        unimplemented!("forward stub: tr_session::mayWriteConfigDir")
    }
    pub fn onIdleLimitHit(&mut self, _tor: *mut tr_torrent) {
        unimplemented!("forward stub: tr_session::onIdleLimitHit")
    }
    pub fn onMetadataCompleted(&mut self, _tor: *mut tr_torrent) {
        unimplemented!("forward stub: tr_session::onMetadataCompleted")
    }
    pub fn onRatioLimitHit(&mut self, _tor: *mut tr_torrent) {
        unimplemented!("forward stub: tr_session::onRatioLimitHit")
    }
    pub fn onTorrentCompletenessChanged(
        &mut self,
        _tor: *mut tr_torrent,
        _completeness: tr_completeness,
        _was_running: bool,
    ) {
        unimplemented!("forward stub: tr_session::onTorrentCompletenessChanged")
    }
    pub fn queueEnabled(&self, _dir: tr_direction) -> bool {
        unimplemented!("forward stub: tr_session::queueEnabled")
    }
    pub fn queueStalledEnabled(&self) -> bool {
        unimplemented!("forward stub: tr_session::queueStalledEnabled")
    }
    pub fn queueStalledMinutes(&self) -> i32 {
        unimplemented!("forward stub: tr_session::queueStalledMinutes")
    }
    pub fn script(&self, _i: TrScript) -> &Vec<u8> {
        unimplemented!("forward stub: tr_session::script")
    }
    pub fn sequential_download(&self) -> bool {
        unimplemented!("forward stub: tr_session::sequential_download")
    }
    pub fn shouldFullyVerifyAddedTorrents(&self) -> bool {
        unimplemented!("forward stub: tr_session::shouldFullyVerifyAddedTorrents")
    }
    pub fn shouldFullyVerifyCompleteTorrents(&self) -> bool {
        unimplemented!("forward stub: tr_session::shouldFullyVerifyCompleteTorrents")
    }
    pub fn speed_limit(&self, _dir: tr_direction) -> crate::values::Speed {
        unimplemented!("forward stub: tr_session::speed_limit")
    }
    pub fn torrentDir(&self) -> &Vec<u8> {
        unimplemented!("forward stub: tr_session::torrentDir")
    }
    pub fn torrent_queue(&mut self) -> &mut crate::torrent_queue::tr_torrent_queue {
        unimplemented!("forward stub: tr_session::torrent_queue")
    }
    pub fn verify_add(&mut self, _tor: *mut tr_torrent) {
        unimplemented!("forward stub: tr_session::verify_add")
    }
    pub fn verify_remove(&mut self, _tor: *const tr_torrent) {
        unimplemented!("forward stub: tr_session::verify_remove")
    }
}

// [deviation: session.009]
// session.h:73 / session.cc:185: `tr_peerIdInit`, used by the `tr_torrent` constructor (peer_id_); real body, so session-less torrents can be built; 5d replaces it.
pub fn tr_peerIdInit() -> crate::tr_macros::tr_peer_id_t {
    let mut peer_id: crate::tr_macros::tr_peer_id_t = [0; 20];
    let prefix = crate::version::PEERID_PREFIX;
    peer_id[..prefix.len()].copy_from_slice(prefix);
    let pool = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut it = prefix.len();
    let end = peer_id.len();
    // SAFETY: the pointer and length describe the tail of peer_id
    crate::crypto_utils::tr_rand_buffer(
        // SAFETY: the pointer and length describe the tail of peer_id
        unsafe { peer_id.as_mut_ptr().add(it) } as *mut c_void,
        end - it,
    );
    let mut total = 0usize;
    while it + 1 < end {
        let val = peer_id[it] as usize % pool.len();
        total += val;
        peer_id[it] = pool[val];
        it += 1;
    }
    let val = if total % pool.len() != 0 {
        pool.len() - (total % pool.len())
    } else {
        0
    };
    peer_id[it] = pool[val];
    peer_id
}
