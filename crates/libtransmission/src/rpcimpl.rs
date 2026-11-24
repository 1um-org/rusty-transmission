use crate::*;
//@ rewritten-from: libtransmission/rpcimpl.h
#[macro_export]
macro_rules! RPC_VERSION_VARS {
    ($major:tt, $minor:tt, $patch:tt) => {
// [deviation: rpcimpl.001]
        pub const TrRpcVersionSemver: &str = concat!(stringify!($major), ".", stringify!($minor), ".", stringify!($patch));
        pub const TrRpcVersionSemverMajor: i32 = $major;
    };
}
RPC_VERSION_VARS!(6, 0, 1);
pub const Version: &[u8] = b"2.0";
pub mod Error {
pub use super::Error__2::*;
pub const PARSE_ERROR: Code = Code(-32700);
pub const INVALID_REQUEST: Code = Code(-32600);
pub const METHOD_NOT_FOUND: Code = Code(-32601);
pub const INVALID_PARAMS: Code = Code(-32602);
pub const INTERNAL_ERROR: Code = Code(-32603);
pub const SUCCESS: Code = Code(0);
pub const SET_ANNOUNCE_LIST: Code = Code(SUCCESS.0 + 1);
pub const INVALID_TRACKER_LIST: Code = Code(SET_ANNOUNCE_LIST.0 + 1);
pub const PATH_NOT_ABSOLUTE: Code = Code(INVALID_TRACKER_LIST.0 + 1);
pub const UNRECOGNIZED_INFO: Code = Code(PATH_NOT_ABSOLUTE.0 + 1);
pub const SYSTEM_ERROR: Code = Code(UNRECOGNIZED_INFO.0 + 1);
pub const FILE_IDX_OOR: Code = Code(SYSTEM_ERROR.0 + 1);
pub const PIECE_IDX_OOR: Code = Code(FILE_IDX_OOR.0 + 1);
pub const HTTP_ERROR: Code = Code(PIECE_IDX_OOR.0 + 1);
pub const CORRUPT_TORRENT: Code = Code(HTTP_ERROR.0 + 1);
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Code(pub i16);
}
pub type tr_rpc_response_func = Box<dyn FnMut(*mut tr_session, tr_variant) + Send>;
//@ rewritten-from: libtransmission/rpcimpl.cc
// Rewrite RW-22 (docs/audit/PLAN-units-rewrites.md, D-8420): handler layer. Sync handlers return `Result<Map, RpcError>`,
// async handlers own their `Pending` reply, numeric arguments go through `arg::<T>`, torrent-set parses into
// `TorrentSetArgs` first, one table lists the torrent-get keys. The `//|` line mapping of rpcimpl.cc/.h is dropped
// (last 1:1 state: port 781c5593). The deviation markers are kept.
use crate::api_compat::*;
use crate::quark::*;
use crate::session::*;
use crate::shim;
use crate::torrent::*;
use crate::torrents::*;
use crate::transmission::*;
use crate::utils::*;
use crate::variant::*;
use std::ffi::{c_char, c_void};
use std::collections::{BTreeMap, BTreeSet};
use crate::shim::seconds;
use crate::values::*;
use crate::announcer::*;
use crate::crypto_utils::*;
use crate::error::*;
use crate::file::*;
use crate::file_capacity::*;
use crate::file_posix::*;
use crate::interned_string::*;
use crate::net::*;
use crate::peer_mgr::*;
use crate::bandwidth::*;
use crate::torrent_ctor::*;
use crate::tr_strbuf::*;
use crate::version::*;
use crate::web::*;
use crate::web_utils::*;
pub mod Error__2 {
use super::*;
pub fn to_string(code: Error::Code) -> &'static [u8] {
    match code {
        Error::PARSE_ERROR => b"Parse error",
        Error::INVALID_REQUEST => b"Invalid Request",
        Error::METHOD_NOT_FOUND => b"Method not found",
        Error::INVALID_PARAMS => b"Invalid params",
        Error::INTERNAL_ERROR => b"Internal error",
        Error::SUCCESS => b"success",
        Error::SET_ANNOUNCE_LIST => b"error setting announce list",
        Error::INVALID_TRACKER_LIST => b"Invalid tracker list",
        Error::PATH_NOT_ABSOLUTE => b"path is not absolute",
        Error::UNRECOGNIZED_INFO => b"unrecognized info",
        Error::SYSTEM_ERROR => b"system error",
        Error::FILE_IDX_OOR => b"file index out of range",
        Error::PIECE_IDX_OOR => b"piece index out of range",
        Error::HTTP_ERROR => b"HTTP error from backend service",
        Error::CORRUPT_TORRENT => b"invalid or corrupt torrent file",
        _ => b"",
    }
}
// [deviation: rpcimpl.100]
pub fn build_data(error_string: &[u8], result: tr_variant__Map) -> tr_variant__Map {
    let mut ret = tr_variant__Map::new__2(2);
    if !error_string.is_empty() {
        ret.try_emplace(TR_KEY_error_string, error_string);
    }
    if !result.empty() {
        ret.try_emplace(TR_KEY_result, result);
    }
    ret
}
// [deviation: rpcimpl.100]
pub fn build(code: Error::Code, data: tr_variant__Map) -> tr_variant__Map {
    let mut ret = tr_variant__Map::new__2(3);
    ret.try_emplace(TR_KEY_code, code);
    ret.try_emplace(TR_KEY_message, tr_variant::unmanaged_string(to_string(code)));
    if !data.empty() {
        ret.try_emplace(TR_KEY_data, data);
    }
    ret
}
}
// (the `tr_variant__Val for Error::Code` glue lives in api_compat.rs; not repeated here)
fn is_valid_id(val: &tr_variant) -> bool {
    let index = val.index();
    match index {
        i if i == tr_variant::StringIndex.0 as usize
            || i == tr_variant::StringViewIndex.0 as usize
            || i == tr_variant::IntIndex.0 as usize
            || i == tr_variant::DoubleIndex.0 as usize
            || i == tr_variant::NullIndex.0 as usize => true,
        _ => false,
    }
}
fn build_response(code: Error::Code, mut id: tr_variant, body: tr_variant__Map, is_jsonrpc: bool) -> tr_variant__Map {
    if is_jsonrpc && !is_valid_id(&id) {
        TR_ASSERT!(false);
        id = tr_variant::new__2(shim::nullptr_t);
    }
    let mut ret = tr_variant__Map::new__2(3);
    ret.try_emplace(TR_KEY_jsonrpc, Version);
    if code == Error::SUCCESS {
        ret.try_emplace(TR_KEY_result, body);
    } else {
        ret.try_emplace(TR_KEY_error, Error__2::build(code, body));
    }
    ret.try_emplace(TR_KEY_id, id);
    ret
}
const RecentlyActiveSeconds: i64 = 60;
const RpcVersion: i64 = 19;
const RpcVersionMin: i64 = 14;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum TrFormat {
    #[default]
    Object,
    Table,
}
/// Upper bound on the decompressed blocklist (256 MiB). Real lists are a few MiB, so this leaves a wide margin while bounding what a hostile gzip stream can make us allocate.
const BLOCKLIST_MAX_DECOMPRESSED_SIZE: usize = 256 * 1024 * 1024;
// [deviation: rpcimpl.255] decompression extracted from onBlocklistFetched into a module-level helper so it can be unit-tested (BUG-20 GR)
pub fn blocklist_decompress(body: &[u8]) -> Result<Vec<u8>, ()> {
    use std::io::Read;
    // single-member gzip (like libdeflate_gzip_decompress); take(CAP + 1) bounds what a hostile stream can make us allocate
    let mut content: Vec<u8> = Vec::new();
    // [deviation: rpcimpl.506]
    let result = flate2::read::GzDecoder::new(body).take(BLOCKLIST_MAX_DECOMPRESSED_SIZE as u64 + 1).read_to_end(&mut content);
    match result {
        Ok(_) => {
            if content.len() > BLOCKLIST_MAX_DECOMPRESSED_SIZE {
                // gzip bomb above the cap
                return Err(());
            }
            Ok(content)
        }
        Err(_) => {
            // couldn't decompress it; maybe we downloaded an uncompressed file
            if body.len() > BLOCKLIST_MAX_DECOMPRESSED_SIZE {
                return Err(());
            }
            Ok(body.to_vec())
        }
    }
}
// A failed handler (RW-22): the JSON-RPC code, the message (sent as `error.data.error_string`, or as the legacy
// `result` string; empty = none) and the result map the handler had built before it failed (upstream sends it as
// `error.data.result`; free-space and torrent-get without usable fields (its `removed` list) fill it).
pub struct RpcError {
    pub code: Error::Code,
    pub message: Vec<u8>,
    pub data: tr_variant__Map,
}

impl RpcError {
    pub fn new(code: Error::Code, message: impl Into<Vec<u8>>) -> Self {
        Self { code, message: message.into(), data: tr_variant__Map::new() }
    }

    // a code without a message (the response then carries only the code's own text)
    pub fn code(code: Error::Code) -> Self {
        Self::new(code, Vec::new())
    }
}

impl std::fmt::Debug for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RpcError({}, {:?})", self.code.0, String::from_utf8_lossy(&self.message))
    }
}

// What a synchronous handler returns: the result map, or the error.
pub type RpcResult = Result<tr_variant__Map, RpcError>;

// The reply owed to one request (upstream tr_rpc_idle_data). An async handler owns it (`Box<Pending>`) and answers it
// exactly once, through `tr_rpc_idle_done` or `Pending::reply`.
// [deviation: rpcimpl.101]
pub(crate) struct Pending { // [deviation: rpcimpl.256] pub(crate) so the BUG-20 GR test can drive onBlocklistFetched
    pub id: tr_variant,
    pub session: SessionPtr,
    pub args_out: tr_variant__Map,
    pub callback: tr_rpc_response_func,
    pub is_jsonrpc: bool,
}
// the upstream name, kept for the BUG-20 GR test in rpc_test.rs
pub(crate) type tr_rpc_idle_data = Pending;

impl Pending {
    // answers with a handler's result: the map is the result, an error keeps the map it built (`data`)
    fn reply(mut self: Box<Self>, result: RpcResult) {
        match result {
            Ok(map) => {
                self.args_out = map;
                tr_rpc_idle_done(self, Error::SUCCESS, &[]);
            }
            Err(e) => {
                self.args_out = e.data;
                tr_rpc_idle_done(self, e.code, &e.message);
            }
        }
    }
}
// [deviation: rpcimpl.103]
fn tr_rpc_idle_done(data: Box<Pending>, code: Error::Code, errmsg: &[u8]) {
    // the idle record is owned: it is taken over here and freed at the end (upstream delete)
    let mut data = data;
    if !data.is_jsonrpc || data.id.has_value() {
        let is_success = code == Error::SUCCESS;
        let mut response = tr_variant::new__2(build_response(
            code,
            std::mem::take(&mut data.id),
            if is_success {
                std::mem::take(&mut data.args_out)
            } else {
                Error__2::build_data(errmsg, std::mem::take(&mut data.args_out))
            },
            data.is_jsonrpc,
        ));
        if !data.is_jsonrpc {
            crate::api_compat::convert(&mut response, crate::api_compat::Style::Tr4);
        }
        (data.callback)(data.session.get(), response);
    } else {
        // notification
        (data.callback)(data.session.get(), tr_variant::default());
    }
}
// [deviation: rpcimpl.503] BUG-19 (A05-B3, X-DEBUG-ASSERTS): upstream narrows every numeric RPC argument with a cast
// (`static_cast<uint16_t>`, `size_t`, `tr_priority_t`, ...). Here an out-of-range value is an INVALID_PARAMS error that
// names the key, and nothing is applied.
fn arg_out_of_range(key: tr_quark, val: i64) -> RpcError {
    let mut msg = tr_quark_get_string_view(key).to_vec();
    msg.extend_from_slice(format!(": value {val} is out of range").as_bytes());
    RpcError::new(Error::INVALID_PARAMS, msg)
}

// `T::try_from(val)`, or the INVALID_PARAMS error naming `key` (RW-22: the one numeric-argument path).
fn arg<T: TryFrom<i64>>(val: i64, key: tr_quark) -> Result<T, RpcError> {
    T::try_from(val).map_err(|_| arg_out_of_range(key, val))
}

// `arg::<T>` with an extra range rule (`ok`): the value converts and satisfies it, or the same error.
fn arg_if<T: TryFrom<i64> + Copy>(val: i64, key: tr_quark, ok: impl Fn(T) -> bool) -> Result<T, RpcError> {
    match T::try_from(val) {
        Ok(v) if ok(v) => Ok(v),
        _ => Err(arg_out_of_range(key, val)),
    }
}

// tr_isPriority: LOW (-1), NORMAL (0) or HIGH (1)
fn arg_priority(val: i64, key: tr_quark) -> Result<tr_priority_t, RpcError> {
    arg_if::<i8>(val, key, |p| tr_isPriority(tr_priority_t(p))).map(tr_priority_t)
}

// idle-limit and ratio-limit modes: 0 (global), 1 (single) or 2 (unlimited)
fn arg_mode(val: i64, key: tr_quark) -> Result<u8, RpcError> {
    arg_if::<u8>(val, key, |m| m <= 2)
}

// a strictly positive i32 (the setters assert `> 0`)
fn arg_positive_i32(val: i64, key: tr_quark) -> Result<i32, RpcError> {
    arg_if::<i32>(val, key, |v| v > 0)
}

// BUG-13: `torrent_mut`/`torrent_ref` turn a torrent pointer handed out by `getTorrents` or a session lookup into the reference the torrent C-API takes.
// The request handlers run on the session thread, which owns the torrents; each reference lives for one call and none is held across the
// `rpcNotify`/`emit_pending_signals` calls that take the raw pointer.
// UNS-18: the session C-API setters below take a raw session pointer (session.rs keeps their signature). The only unsafe is in
// this macro; RW-19 S6: the pointer is the raw session the setter closure was given (no `&mut tr_session` is formed, so none is
// protected across a setter that re-enters the session through a stored pointer), and the callee does not re-enter the RPC layer.
// For the `session_accessors` setter closures only (reached from sessionSet on the session thread). Each argument is evaluated into a
// local before the one `unsafe` block (the `@call` arm), so no argument expression is expanded inside it (arms for 0, 1 and 2 arguments).
macro_rules! sess_set {
    (@call $f:path, $tgt:ident $(, $a:ident)*) => {
        // SAFETY: the pointer is the live session of the RPC call (no reference to it is live while the setter runs), and the caller is on the session thread because this macro is used only inside the `session_accessors` closures reached from sessionSet (session.rs `# Safety`; BUG-55a, SESSION-B2)
        unsafe { $f($tgt $(, $a)*) }
    };
    ($f:path, $tgt:expr) => {{
        let tgt: *mut tr_session = $tgt;
        sess_set!(@call $f, tgt)
    }};
    ($f:path, $tgt:expr, $a:expr) => {{
        let tgt: *mut tr_session = $tgt;
        let a0 = $a;
        sess_set!(@call $f, tgt, a0)
    }};
    ($f:path, $tgt:expr, $a:expr, $b:expr) => {{
        let tgt: *mut tr_session = $tgt;
        let a0 = $a;
        let a1 = $b;
        sess_set!(@call $f, tgt, a0, a1)
    }};
}
// UNS-18: shared-reference bridge for the handlers' raw session pointer, as `torrent_ref` is for torrents. The reference lives for one
// expression; it is never held across `rpcNotify`, which may re-enter the session through the raw pointer.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
fn session_ref<'a>(session: *mut tr_session) -> &'a tr_session {
    // SAFETY: session is the live session of the RPC call; the caller keeps no `&mut tr_session` alive meanwhile. Shared reference only: callers are on the session thread (rpc_server.rs) or, in tests, the test thread (rpc_test.rs:46), where the session thread's unlocked reads run concurrently; that reader is OPEN under RW-19d / BUG-103.
    unsafe { &*session }
}
// As `session_ref`, for the handlers' accessors that take `&mut self` (no re-entrant call runs while the reference lives).
#[allow(clippy::not_unsafe_ptr_arg_deref)]
fn session_mut<'a>(session: *mut tr_session) -> &'a mut tr_session {
    // SAFETY: session is the live session of the RPC call; no other reference held by this code is live for the expression and `rpcNotify` is never called meanwhile. Every caller runs inside `tr_rpc_request_exec`, which holds the session lock (`unique_lock`) for the whole call, and the web mediator's `clamp` (the curl thread's session read) takes the same lock first, so this `&mut` cannot overlap that read. Only the lock is claimed here: callers are not all on the session thread (tests call `tr_rpc_request_exec__2` from the test thread), and the session thread's own unlocked work is a separate concurrent reader, as upstream; for those test-thread callers that reader is OPEN (RW-19d / BUG-103: unlocked session-thread reads), so only the lock is guaranteed here.
    unsafe { &mut *session }
}
use crate::torrent::{torrent_from_ptr, torrent_from_ptr_mut};
// RS-18 (C115): `torrent_from_ptr_mut` became `unsafe fn`; its uses in this file go through this private bridge (the unsafe moved here, 1 block).
fn torrent_mut<'a>(tor: *mut tr_torrent) -> &'a mut tr_torrent {
    // SAFETY: `tor` is a live torrent of the RPC call's session (the handlers got it from the session table); the `&mut` lives for one expression, no other reference to the torrent is live meanwhile and none is held across a re-entrant call.
    unsafe { torrent_from_ptr_mut(tor) }
}
// RS-18 (C115): `torrent_from_ptr` became `unsafe fn`; its 12 safe-looking uses in this file go through this private bridge (the unsafe moved here, 1 block), as `session_ref` is for sessions.
fn torrent_ref<'a>(tor: *const tr_torrent) -> &'a tr_torrent {
    // SAFETY: `tor` is a live torrent of the RPC call's session (the handlers got it from the session table); shared reference for one expression, never held across a re-entrant call.
    unsafe { torrent_from_ptr(tor) }
}

fn getTorrents(session: *mut tr_session, args: &tr_variant__Map) -> Vec<*mut tr_torrent> {
    let mut torrents_vec: Vec<*mut tr_torrent> = Vec::new();
    let torrents = session_ref(session).torrents__2();
    torrents_vec.reserve(torrents.size());
    let mut add_torrent_from_var = |var: &tr_variant| {
        let mut tor: *mut tr_torrent = std::ptr::null_mut();
        if let Some(val) = var.value_if__2::<i64>() {
            // [deviation: rpcimpl.503] an id outside the i32 range matches no torrent (upstream wraps it onto a real id)
            if let Ok(id) = tr_torrent_id_t::try_from(val) {
                tor = torrents.get(id);
            }
        }
        if let Some(val) = var.value_if__2::<&[u8]>() {
            if val == tr_quark_get_string_view(TR_KEY_recently_active) {
                let cutoff = tr_time() - RecentlyActiveSeconds;
                let recent = torrents.get_matching(Box::new(move |walk: *const tr_torrent| torrent_ref(walk).has_changed_since(cutoff)));
                torrents_vec.extend(recent);
            } else {
                tor = torrents.get__4(val);
            }
        }
        if !tor.is_null() {
            torrents_vec.push(tor);
        }
    };
    let ids_iter = args.find__2(TR_KEY_ids);
    if ids_iter != args.end__2() {
        let ids_var = &args.entry_at(ids_iter).1;
        if let Some(ids_vec) = ids_var.get_if__2::<tr_variant__Vector>() {
            ids_vec.iter().for_each(&mut add_torrent_from_var);
        } else {
            add_torrent_from_var(ids_var);
        }
    } else {
        // all of them
        torrents_vec = torrents.get_all();
    }
    torrents_vec
}
// [deviation: rpcimpl.509] BUG-86c: the walkers below turn the `getTorrents` list into ids and look each id up at the start of its turn;
// an id that no longer resolves (a repeated id or an id+hash alias whose first turn removed the torrent, or a torrent an rpc callback removed)
// is skipped (upstream keeps the raw pointers and reads the freed torrent). No dedupe: a live repeated id is handled twice, as upstream.
fn getTorrentIds(session: *mut tr_session, args: &tr_variant__Map) -> Vec<tr_torrent_id_t> {
    ids_of(&getTorrents(session, args))
}
fn ids_of(torrents: &[*mut tr_torrent]) -> Vec<tr_torrent_id_t> {
    torrents.iter().map(|&t| torrent_ref(t).id()).collect()
}
// RW-19b S8 review F1 (D-10407): the session table's own pointer (root provenance), not a `&mut` reborrow of it, so a stop
// run inline by a callee (which reborrows the table pointer) and the `alive()` lookups leave the returned pointer valid.
// [deviation: rpcimpl.511]
fn find_live_torrent(session: *mut tr_session, id: tr_torrent_id_t) -> Option<*mut tr_torrent> {
    let p = session_ref(session).torrents__2().get(id);
    (!p.is_null()).then_some(p)
}
fn notifyBatchQueueChange(session: *mut tr_session, ids: &[tr_torrent_id_t]) {
    for &id in ids {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
    }
    // SAFETY: session is the live session of this call; rpcNotify takes the raw receiver (no `&mut tr_session` is live across it)
    unsafe { tr_session::rpcNotify(session, TR_RPC_SESSION_QUEUE_POSITIONS_CHANGED, std::ptr::null_mut()) };
}
// RS-06a: the four queue-move handlers differ only in the move function.
fn queue_move(session: *mut tr_session, args_in: &tr_variant__Map, move_fn: fn(&[*mut tr_torrent])) -> RpcResult {
    let torrents = getTorrents(session, args_in);
    move_fn(&torrents);
    notifyBatchQueueChange(session, &ids_of(&torrents));
    Ok(tr_variant__Map::new())
}
fn queueMoveTop(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    queue_move(session, args_in, tr_torrentsQueueMoveTop)
}
fn queueMoveUp(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    queue_move(session, args_in, tr_torrentsQueueMoveUp)
}
fn queueMoveDown(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    queue_move(session, args_in, tr_torrentsQueueMoveDown)
}
fn queueMoveBottom(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    queue_move(session, args_in, tr_torrentsQueueMoveBottom)
}
// RS-06a: torrent-start and torrent-start-now differ only in the start function (RW-19b S7d: `start_now` picks it; both
// entries are `unsafe fn(*mut tr_torrent)`, so no fn pointer).
fn start_torrents(session: *mut tr_session, args_in: &tr_variant__Map, start_now: bool) -> RpcResult {
    let mut torrents = getTorrents(session, args_in);
    torrents.sort_unstable_by(|a, b| {
        if tr_torrent::CompareQueuePosition.operator_call(*a, *b) { std::cmp::Ordering::Less }
        else if tr_torrent::CompareQueuePosition.operator_call(*b, *a) { std::cmp::Ordering::Greater }
        else { std::cmp::Ordering::Equal }
    });
    for id in ids_of(&torrents) {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        if !torrent_ref(tor).is_running() {
            // SAFETY: tor was just found live by id on this (session) thread and no reference to it is live; the start may
            // free it (a completeness callback, BUG-86), so it is only looked up again by id below
            unsafe {
                if start_now {
                    tr_torrentStartNow(tor)
                } else {
                    tr_torrentStart(tor)
                }
            };
            // [deviation: rpcimpl.510] BUG-92: the start may have freed the torrent: look it up again, no STARTED notify when it is gone
            let Some(tor) = find_live_torrent(session, id) else {
                continue;
            };
            // SAFETY: session is the live session of this call; rpcNotify takes the raw receiver (no `&mut tr_session` is live across it)
            unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_STARTED, tor) };
        }
    }
    Ok(tr_variant__Map::new())
}
fn torrentStart(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    start_torrents(session, args_in, false)
}
fn torrentStartNow(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    start_torrents(session, args_in, true)
}
fn torrentStop(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    for id in getTorrentIds(session, args_in) {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        if torrent_ref(tor).activity() != TR_STATUS_STOPPED {
            torrent_mut(tor).stop_soon();
            // SAFETY: session is the live session of this call; rpcNotify takes the raw receiver (no `&mut tr_session` is live across it)
            unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_STOPPED, tor) };
        }
    }
    Ok(tr_variant__Map::new())
}
fn torrentRemove(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    let delete_flag = args_in.value_if::<bool>(TR_KEY_delete_local_data).unwrap_or(false);
    let r#type = if delete_flag { TR_RPC_TORRENT_TRASHING } else { TR_RPC_TORRENT_REMOVING };
    for id in getTorrentIds(session, args_in) {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
        let status = unsafe { tr_session::rpcNotify(session, r#type, tor) };
        if (status.0 & TR_RPC_NOREMOVE.0) == 0 {
            // the notification callback may have removed the torrent itself (BUG-86c)
            if let Some(tor) = find_live_torrent(session, id) {
                // SAFETY: tor was just found live by id on this (session) thread and no reference to it is live; the
                // removal may free it, and nothing reads it afterwards
                unsafe { tr_torrentRemove(tor, delete_flag, None, std::ptr::null_mut()) };
            }
        }
    }
    Ok(tr_variant__Map::new())
}
fn torrentReannounce(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    for id in getTorrentIds(session, args_in) {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        if tr_torrentCanManualUpdate(torrent_ref(tor)) {
            tr_torrentManualUpdate(torrent_mut(tor));
            // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
            unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
        }
    }
    Ok(tr_variant__Map::new())
}
fn torrentVerify(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    for id in getTorrentIds(session, args_in) {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        // RW-19 S6: by id (no `&mut tr_torrent` live across the inline verify)
        tr_torrent::verify_by_id(session, id);
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
    }
    Ok(tr_variant__Map::new())
}
mod make_torrent_field_helpers {
    use super::*;
pub fn make_file_wanted_vec(tor: &tr_torrent) -> tr_variant {
let n_files = tor.file_count();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_files);
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
vec.push(tr_variant::new__2(tr_torrentFile(tor, idx).wanted));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_labels_vec(tor: &tr_torrent) -> tr_variant {
let labels = tor.labels();
let n_labels = labels.len();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_labels);
for label in labels.iter() {
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
vec.push(tr_variant::new__2(label.sv()));
}
return tr_variant::new__2(vec);
}
pub fn make_file_priorities_vec(tor: &tr_torrent) -> tr_variant {
let n_files = tor.file_count();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_files);
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
vec.push(tr_variant::new__2(tr_torrentFile(tor, idx).priority));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_file_stats_vec(tor: &tr_torrent) -> tr_variant {
let n_files = tor.file_count();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_files);
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
let file = tr_torrentFile(tor, idx);
let mut stats_map = tr_variant__Map::new__2(3);
stats_map.try_emplace(TR_KEY_bytes_completed, file.have);
stats_map.try_emplace(TR_KEY_priority, file.priority);
stats_map.try_emplace(TR_KEY_wanted, file.wanted);
vec.push(tr_variant::new__2(stats_map));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_bytes_completed_vec(tor: &tr_torrent) -> tr_variant {
let n_files = tor.file_count();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_files);
tr_logAddDebug!(b"Running bytes completed".to_vec());
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
vec.push(tr_variant::new__2(tr_torrentFile(tor, idx).have));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_file_vec(tor: &tr_torrent) -> tr_variant {
let n_files = tor.file_count();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_files);
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
let file = tr_torrentFile(tor, idx);
let mut file_map = tr_variant__Map::new__2(5);
file_map.try_emplace(TR_KEY_begin_piece, file.beginPiece);
file_map.try_emplace(TR_KEY_bytes_completed, file.have);
file_map.try_emplace(TR_KEY_end_piece, file.endPiece);
file_map.try_emplace(TR_KEY_length, file.length);
file_map.try_emplace(TR_KEY_name, file.name);
vec.push(tr_variant::new__2(file_map));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_webseed_vec(tor: &tr_torrent) -> tr_variant {
let n_webseeds = tor.webseed_count();
let mut vec: tr_variant__Vector = Vec::new();
{ let mut idx: usize = 0; while idx != n_webseeds {
vec.push(tr_variant::new__2(tor.webseed(idx).to_vec()));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_tracker_vec(tor: &tr_torrent) -> tr_variant {
let trackers = tor.announce_list();
let n_trackers = trackers.size();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_trackers);
for tracker in trackers.iter() {
let mut tracker_map = tr_variant__Map::new__2(5);
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
tracker_map.try_emplace(TR_KEY_announce, tr_variant::new__2(tracker.announce.sv()));
tracker_map.try_emplace(TR_KEY_id, tracker.id);
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
tracker_map.try_emplace(TR_KEY_scrape, tr_variant::new__2(tracker.scrape.sv()));
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
tracker_map.try_emplace(TR_KEY_sitename, tr_variant::new__2(tracker.announce_parsed.sitename));
tracker_map.try_emplace(TR_KEY_tier, tracker.tier);
vec.push(tr_variant::new__2(tracker_map));
}
return tr_variant::new__2(vec);
}
impl tr_variant__Val for tr_tracker_state {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
pub fn make_tracker_stats_vec(tor: &tr_torrent) -> tr_variant {
let n_trackers = tr_torrentTrackerCount(tor);
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_trackers);
{ let mut idx: usize = 0; while idx != n_trackers {
let tracker = tr_torrentTracker(tor, idx);
let mut stats_map = tr_variant__Map::new__2(28);
stats_map.try_emplace(TR_KEY_announce, tracker.announce);
stats_map.try_emplace(TR_KEY_announce_state, tracker.announceState);
stats_map.try_emplace(TR_KEY_download_count, tracker.downloadCount.unwrap_or(-1));
stats_map.try_emplace(TR_KEY_downloader_count, tracker.downloader_count.unwrap_or(-1));
stats_map.try_emplace(TR_KEY_has_announced, tracker.hasAnnounced);
stats_map.try_emplace(TR_KEY_has_scraped, tracker.hasScraped);
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_host, tracker.host_and_port.as_ptr() as *const std::ffi::c_char);
stats_map.try_emplace(TR_KEY_id, tracker.id);
stats_map.try_emplace(TR_KEY_is_backup, tracker.isBackup);
stats_map.try_emplace(TR_KEY_last_announce_peer_count, tracker.lastAnnouncePeerCount);
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_last_announce_result, tracker.lastAnnounceResult.as_ptr() as *const std::ffi::c_char);
stats_map.try_emplace(TR_KEY_last_announce_start_time, tracker.lastAnnounceStartTime);
stats_map.try_emplace(TR_KEY_last_announce_succeeded, tracker.lastAnnounceSucceeded);
stats_map.try_emplace(TR_KEY_last_announce_time, tracker.lastAnnounceTime);
stats_map.try_emplace(TR_KEY_last_announce_timed_out, tracker.lastAnnounceTimedOut);
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_last_scrape_result, tracker.lastScrapeResult.as_ptr() as *const std::ffi::c_char);
stats_map.try_emplace(TR_KEY_last_scrape_start_time, tracker.lastScrapeStartTime);
stats_map.try_emplace(TR_KEY_last_scrape_succeeded, tracker.lastScrapeSucceeded);
stats_map.try_emplace(TR_KEY_last_scrape_time, tracker.lastScrapeTime);
stats_map.try_emplace(TR_KEY_last_scrape_timed_out, tracker.lastScrapeTimedOut);
stats_map.try_emplace(TR_KEY_leecher_count, tracker.leecherCount.unwrap_or(-1));
stats_map.try_emplace(TR_KEY_next_announce_time, tracker.nextAnnounceTime);
stats_map.try_emplace(TR_KEY_next_scrape_time, tracker.nextScrapeTime);
stats_map.try_emplace(TR_KEY_scrape, tracker.scrape);
stats_map.try_emplace(TR_KEY_scrape_state, tracker.scrapeState);
stats_map.try_emplace(TR_KEY_seeder_count, tracker.seederCount.unwrap_or(-1));
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_sitename, tracker.sitename.as_ptr() as *const std::ffi::c_char);
stats_map.try_emplace(TR_KEY_tier, tracker.tier);
vec.push(tr_variant::new__2(stats_map));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_peer_vec(tor: &tr_torrent) -> tr_variant {
let peers = tr_torrentPeers(tor);
// BUG-13: `n_peers` is the length of the returned slice.
let n_peers: usize = peers.len();
let mut peers_vec: tr_variant__Vector = Vec::new();
peers_vec.reserve(n_peers);
{ let mut idx: usize = 0; while idx != n_peers {
let peer = &peers[idx];

let mut peer_map = tr_variant__Map::new__2(19);
// [deviation: rpcimpl.151]
peer_map.try_emplace(TR_KEY_address, peer.addr.as_ptr() as *const std::ffi::c_char);
peer_map.try_emplace(TR_KEY_client_is_choked, peer.clientIsChoked);
peer_map.try_emplace(TR_KEY_client_is_interested, peer.clientIsInterested);
peer_map.try_emplace(TR_KEY_client_name, peer.client);
peer_map.try_emplace(TR_KEY_peer_id, tr_base64_encode(&peer.peer_id));
// [deviation: rpcimpl.151]
peer_map.try_emplace(TR_KEY_flag_str, peer.flagStr.as_ptr() as *const std::ffi::c_char);
peer_map.try_emplace(TR_KEY_is_downloading_from, peer.isDownloadingFrom);
peer_map.try_emplace(TR_KEY_is_encrypted, peer.isEncrypted);
peer_map.try_emplace(TR_KEY_is_incoming, peer.isIncoming);
peer_map.try_emplace(TR_KEY_is_utp, peer.isUTP);
peer_map.try_emplace(TR_KEY_is_uploading_to, peer.isUploadingTo);
peer_map.try_emplace(TR_KEY_peer_is_choked, peer.peerIsChoked);
peer_map.try_emplace(TR_KEY_peer_is_interested, peer.peerIsInterested);
peer_map.try_emplace(TR_KEY_port, peer.port);
// [deviation: rpcimpl.150]
peer_map.try_emplace(TR_KEY_progress, peer.progress as f64);
peer_map.try_emplace(TR_KEY_rate_to_client, Speed::new__3(peer.rateToClient_KBps, SpeedUnits::KByps).base_quantity());
peer_map.try_emplace(TR_KEY_rate_to_peer, Speed::new__3(peer.rateToPeer_KBps, SpeedUnits::KByps).base_quantity());
peer_map.try_emplace(TR_KEY_bytes_to_peer, peer.bytes_to_peer);
peer_map.try_emplace(TR_KEY_bytes_to_client, peer.bytes_to_client);
peers_vec.push(tr_variant::new__2(peer_map));
idx += 1; } }
tr_torrentPeersFree(peers);
return tr_variant::new__2(peers_vec);
}
pub fn make_peer_counts_map(st: &tr_stat) -> tr_variant {
let from = &st.peersFrom;
let mut peer_counts_map = tr_variant__Map::new__2(7);
peer_counts_map.try_emplace(TR_KEY_from_cache, from[TR_PEER_FROM_RESUME.0 as usize]);
peer_counts_map.try_emplace(TR_KEY_from_dht, from[TR_PEER_FROM_DHT.0 as usize]);
peer_counts_map.try_emplace(TR_KEY_from_incoming, from[TR_PEER_FROM_INCOMING.0 as usize]);
peer_counts_map.try_emplace(TR_KEY_from_lpd, from[TR_PEER_FROM_LPD.0 as usize]);
peer_counts_map.try_emplace(TR_KEY_from_ltep, from[TR_PEER_FROM_LTEP.0 as usize]);
peer_counts_map.try_emplace(TR_KEY_from_pex, from[TR_PEER_FROM_PEX.0 as usize]);
peer_counts_map.try_emplace(TR_KEY_from_tracker, from[TR_PEER_FROM_TRACKER.0 as usize]);
return tr_variant::new__2(peer_counts_map);
}
pub fn make_piece_availability_vec(tor: &tr_torrent) -> tr_variant {
let n_pieces = tor.piece_count();
let mut vec: tr_variant__Vector = Vec::new();
vec.reserve(n_pieces as usize);
{ let mut idx: tr_piece_index_t = 0; while idx != n_pieces {
vec.push(tr_variant::new__2(tr_peerMgrPieceAvailability(tor, idx)));
idx += 1; } }
return tr_variant::new__2(vec);
}
pub fn make_piece_bitfield(tor: &tr_torrent) -> tr_variant {
if tor.has_metainfo() {
let bytes = tor.create_piece_bitfield();
return tr_variant::new__2(tr_base64_encode(&bytes));
}
return tr_variant::unmanaged_string(b"");
}
}
// RW-22: a key is supported when it has a row in TORRENT_FIELDS (the one torrent-get key table, below)
fn isSupportedTorrentGetField(key: tr_quark) -> bool {
    TORRENT_FIELDS.contains_key(&key)
}
impl tr_variant__Val for tr_stat_errtype {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
impl tr_variant__Val for tr_torrent_activity {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
type TorrentField = fn(&tr_torrent, &tr_stat) -> tr_variant;

// rows `TR_KEY_x => value expression,` over the torrent `$tor` and its stat record `$st`
macro_rules! torrent_fields {
    (|$tor:ident, $st:ident| $($key:ident => $e:expr,)*) => {
        BTreeMap::from([$(($key, (|$tor: &tr_torrent, $st: &tr_stat| -> tr_variant { $e }) as TorrentField),)*])
    };
}

// RW-22: the one table of torrent-get keys and their values; a key without a row is not supported.
static TORRENT_FIELDS: std::sync::LazyLock<BTreeMap<tr_quark, TorrentField>> = std::sync::LazyLock::new(|| {
    use make_torrent_field_helpers::*;
    torrent_fields! { |tor, st|
        TR_KEY_activity_date => tr_variant::new__2(st.activityDate),
        TR_KEY_added_date => tr_variant::new__2(st.addedDate),
        TR_KEY_availability => make_piece_availability_vec(tor),
        TR_KEY_bandwidth_priority => tr_variant::new__2(tor.get_priority()),
        TR_KEY_bytes_completed => make_bytes_completed_vec(tor),
        TR_KEY_comment => tr_variant::new__2(tor.comment()),
        TR_KEY_corrupt_ever => tr_variant::new__2(st.corruptEver),
        TR_KEY_creator => tr_variant::new__2(tor.creator()),
        TR_KEY_date_created => tr_variant::new__2(tor.date_created()),
        TR_KEY_desired_available => tr_variant::new__2(st.desiredAvailable),
        TR_KEY_done_date => tr_variant::new__2(st.doneDate),
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_download_dir => tr_variant::new__2(tor.download_dir().sv()),
        TR_KEY_download_limit => tr_variant::new__2(tr_torrentGetSpeedLimit_KBps(tor, TR_DOWN)),
        TR_KEY_download_limited => tr_variant::new__2(tor.uses_speed_limit(TR_DOWN)),
        TR_KEY_downloaded_ever => tr_variant::new__2(st.downloadedEver),
        TR_KEY_edit_date => tr_variant::new__2(st.editDate),
        TR_KEY_error => tr_variant::new__2(st.error),
        TR_KEY_error_string => tr_variant::new__2(st.errorString),
        TR_KEY_eta => tr_variant::new__2(st.eta),
        TR_KEY_eta_idle => tr_variant::new__2(st.etaIdle),
        TR_KEY_file_count => tr_variant::new__2(tor.file_count()),
        TR_KEY_file_stats => make_file_stats_vec(tor),
        TR_KEY_files => make_file_vec(tor),
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_group => tr_variant::new__2(tor.bandwidth_group().sv()),
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_hash_string => tr_variant::new__2(tor.info_hash_string().sv()),
        TR_KEY_have_unchecked => tr_variant::new__2(st.haveUnchecked),
        TR_KEY_have_valid => tr_variant::new__2(st.haveValid),
        TR_KEY_honors_session_limits => tr_variant::new__2(tor.uses_session_limits()),
        TR_KEY_id => tr_variant::new__2(st.id),
        TR_KEY_is_finished => tr_variant::new__2(st.finished),
        TR_KEY_is_private => tr_variant::new__2(tor.is_private()),
        TR_KEY_is_stalled => tr_variant::new__2(st.isStalled),
        TR_KEY_labels => make_labels_vec(tor),
        TR_KEY_left_until_done => tr_variant::new__2(st.leftUntilDone),
        TR_KEY_magnet_link => tr_variant::new__2(tor.magnet()),
        TR_KEY_manual_announce_time => tr_variant::new__2(tr_announcerNextManualAnnounce(tor).unwrap_or(-1)),
        TR_KEY_max_connected_peers => tr_variant::new__2(tor.peer_limit()),
        TR_KEY_metadata_percent_complete => tr_variant::new__2(st.metadataPercentComplete as f64), // [deviation: rpcimpl.200]
        TR_KEY_name => tr_variant::new__2(tor.name()),
        TR_KEY_peer_limit => tr_variant::new__2(tor.peer_limit()),
        TR_KEY_peers => make_peer_vec(tor),
        TR_KEY_peers_connected => tr_variant::new__2(st.peersConnected),
        TR_KEY_peers_from => make_peer_counts_map(st),
        TR_KEY_peers_getting_from_us => tr_variant::new__2(st.peersGettingFromUs),
        TR_KEY_peers_sending_to_us => tr_variant::new__2(st.peersSendingToUs),
        TR_KEY_percent_complete => tr_variant::new__2(st.percentComplete as f64), // [deviation: rpcimpl.200]
        TR_KEY_percent_done => tr_variant::new__2(st.percentDone as f64), // [deviation: rpcimpl.200]
        TR_KEY_piece_count => tr_variant::new__2(tor.piece_count()),
        TR_KEY_piece_size => tr_variant::new__2(tor.piece_size()),
        TR_KEY_pieces => make_piece_bitfield(tor),
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_primary_mime_type => tr_variant::new__2(tor.primary_mime_type()),
        TR_KEY_priorities => make_file_priorities_vec(tor),
        TR_KEY_queue_position => tr_variant::new__2(st.queuePosition),
        TR_KEY_rate_download => tr_variant::new__2(Speed::new__3(st.pieceDownloadSpeed_KBps as f64, SpeedUnits::KByps).base_quantity()), // [deviation: rpcimpl.200]
        TR_KEY_rate_upload => tr_variant::new__2(Speed::new__3(st.pieceUploadSpeed_KBps as f64, SpeedUnits::KByps).base_quantity()), // [deviation: rpcimpl.200]
        TR_KEY_recheck_progress => tr_variant::new__2(st.recheckProgress as f64), // [deviation: rpcimpl.200]
        TR_KEY_seconds_downloading => tr_variant::new__2(st.secondsDownloading),
        TR_KEY_seconds_seeding => tr_variant::new__2(st.secondsSeeding),
        TR_KEY_seed_idle_limit => tr_variant::new__2(tor.idle_limit_minutes()),
        TR_KEY_seed_idle_mode => tr_variant::new__2(tor.idle_limit_mode()),
        TR_KEY_seed_ratio_limit => tr_variant::new__2(tor.seed_ratio() as f64), // [deviation: rpcimpl.200]
        TR_KEY_seed_ratio_mode => tr_variant::new__2(tor.seed_ratio_mode()),
        TR_KEY_sequential_download => tr_variant::new__2(tor.is_sequential_download()),
        TR_KEY_sequential_download_from_piece => tr_variant::new__2(tor.sequential_download_from_piece()),
        TR_KEY_size_when_done => tr_variant::new__2(st.sizeWhenDone),
        TR_KEY_source => tr_variant::new__2(tor.source()),
        TR_KEY_start_date => tr_variant::new__2(st.startDate),
        TR_KEY_status => tr_variant::new__2(st.activity),
        TR_KEY_torrent_file => tr_variant::new__2(tor.torrent_file()),
        TR_KEY_total_size => tr_variant::new__2(tor.total_size()),
        TR_KEY_tracker_list => tr_variant::new__2(tor.announce_list().to_string()),
        TR_KEY_tracker_stats => make_tracker_stats_vec(tor),
        TR_KEY_trackers => make_tracker_vec(tor),
        TR_KEY_upload_limit => tr_variant::new__2(tr_torrentGetSpeedLimit_KBps(tor, TR_UP)),
        TR_KEY_upload_limited => tr_variant::new__2(tor.uses_speed_limit(TR_UP)),
        TR_KEY_upload_ratio => tr_variant::new__2(st.ratio as f64), // [deviation: rpcimpl.200]
        TR_KEY_uploaded_ever => tr_variant::new__2(st.uploadedEver),
        TR_KEY_wanted => make_file_wanted_vec(tor),
        TR_KEY_webseeds => make_webseed_vec(tor),
        TR_KEY_webseeds_sending_to_us => tr_variant::new__2(st.webseedsSendingToUs),
    }
});

pub fn make_torrent_field(tor: &tr_torrent, st: &tr_stat, key: tr_quark) -> tr_variant {
    TR_ASSERT!(isSupportedTorrentGetField(key));
    TORRENT_FIELDS.get(&key).map_or_else(tr_variant::new, |field| field(tor, st))
}
fn make_torrent_info_map(tor_ref: &tr_torrent, fields: &[tr_quark]) -> tr_variant {
    let field_count = fields.len();
    // UNS-18: the stat record is built by value (`tr_torrentStat` returned a pointer to the copy it keeps in `stats_`).
    let st: tr_stat = tor_ref.stats();
    let mut info_map = tr_variant__Map::new__2(field_count);
    for &field in fields {
        info_map.try_emplace(field, make_torrent_field(tor_ref, &st, field));
    }
    tr_variant::new__2(info_map)
}
fn make_torrent_info_vec(tor_ref: &tr_torrent, fields: &[tr_quark]) -> tr_variant {
    let field_count = fields.len();
    // UNS-18: the stat record is built by value (`tr_torrentStat` returned a pointer to the copy it keeps in `stats_`).
    let st: tr_stat = tor_ref.stats();
    // (d) R5f-2 11: reserve pair kept as Vec::new + reserve
    let mut info_vec: tr_variant__Vector = Vec::new();
    info_vec.reserve(field_count);
    for &field in fields {
        info_vec.push(make_torrent_field(tor_ref, &st, field));
    }
    tr_variant::new__2(info_vec)
}
fn make_torrent_info(tor: &tr_torrent, format: TrFormat, fields: &[tr_quark]) -> tr_variant {
    if format == TrFormat::Table {
        make_torrent_info_vec(tor, fields)
    } else {
        make_torrent_info_map(tor, fields)
    }
}
fn torrentGet(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    let mut args_out = tr_variant__Map::new();
    let torrents = getTorrents(session, args_in);
    let mut torrents_vec: tr_variant__Vector = Vec::new();
    let format = if args_in.value_if::<&[u8]>(TR_KEY_format).unwrap_or(&b"object"[..]) == &b"table"[..] {
        TrFormat::Table
    } else {
        TrFormat::Object
    };
    if args_in.value_if::<&[u8]>(TR_KEY_ids) == Some(tr_quark_get_string_view(TR_KEY_recently_active)) {
        let cutoff = tr_time() - RecentlyActiveSeconds;
        let ids = session_ref(session).torrents__2().removedSince(cutoff);
        let removed_vec: tr_variant__Vector = ids.iter().map(|&id| tr_variant::new__2(id)).collect();
        args_out.try_emplace(TR_KEY_removed, removed_vec);
    }
    let keys: Vec<tr_quark> = args_in
        .find_if__2::<tr_variant__Vector>(TR_KEY_fields)
        .map(|fields_vec| {
            fields_vec
                .iter()
                .filter_map(|field| tr_quark_lookup(field.value_if__2::<&[u8]>()?))
                .filter(|&key| isSupportedTorrentGetField(key))
                .collect()
        })
        .unwrap_or_default();
    if keys.is_empty() {
        // keeps the `removed` list built above (the Tr4 reply carries it in `arguments`)
        return Err(RpcError { code: Error::INVALID_PARAMS, message: b"no fields specified".to_vec(), data: args_out });
    }
    if format == TrFormat::Table {
        // first entry is an array of property names
        let mut names: tr_variant__Vector = Vec::new();
        names.reserve(keys.len());
        names.extend(keys.iter().map(|&key| tr_variant::unmanaged_string(tr_quark_get_string_view(key))));
        torrents_vec.push(tr_variant::new__2(names));
    }
    for &tor in torrents.iter() {
        torrents_vec.push(make_torrent_info(torrent_ref(tor), format, &keys));
    }
    args_out.try_emplace(TR_KEY_torrents, torrents_vec);
    Ok(args_out)
}
fn make_labels(labels_vec: &tr_variant__Vector) -> Result<tr_torrent__labels_t, RpcError> {
    let mut labels: tr_torrent__labels_t = Vec::with_capacity(labels_vec.len());
    for label_var in labels_vec.iter() {
        if let Some(value) = label_var.value_if__2::<&[u8]>() {
            let label = tr_strv_strip(value);
            if label.is_empty() {
                return Err(RpcError::new(Error::INVALID_PARAMS, b"labels cannot be empty".to_vec()));
            }
            if tr_strv_contains(label, b',') {
                return Err(RpcError::new(Error::INVALID_PARAMS, b"labels cannot contain comma (,) character".to_vec()));
            }
            labels.push(tr_interned_string::new__2(tr_quark_new(label)));
        }
    }
    Ok(labels)
}
fn set_labels(tor: &mut tr_torrent, list: &tr_variant__Vector) -> Result<(), RpcError> {
    tor.set_labels(&make_labels(list)?);
    Ok(())
}
// the file indices of `files_vec`, or every file when it is empty
fn get_file_indices(tor: &tr_torrent, files_vec: &tr_variant__Vector) -> Result<Vec<tr_file_index_t>, RpcError> {
    let n_files = tor.file_count();
    if files_vec.is_empty() {
        return Ok((0..n_files).collect());
    }
    let mut files: Vec<tr_file_index_t> = Vec::with_capacity(files_vec.len());
    for file_var in files_vec.iter() {
        if let Some(val) = file_var.value_if__2::<i64>() {
            // [deviation: rpcimpl.503] a value outside the u32 range is out of range, not wrapped
            match tr_file_index_t::try_from(val) {
                Ok(idx) if idx < n_files => files.push(idx),
                _ => return Err(RpcError::code(Error::FILE_IDX_OOR)),
            }
        }
    }
    Ok(files)
}
fn set_file_priorities(tor: &mut tr_torrent, priority: tr_priority_t, files_vec: &tr_variant__Vector) -> Result<(), RpcError> {
    let indices = get_file_indices(tor, files_vec)?;
    // SAFETY: the pointer and length are those of the `indices` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe { tor.set_file_priorities_queued(indices.as_ptr(), indices.len() as tr_file_index_t, priority) };
    Ok(())
}
fn set_sequential_download_from_piece(tor: &mut tr_torrent, piece: tr_piece_index_t) -> Result<(), RpcError> {
    if piece >= tor.piece_count() {
        return Err(RpcError::new(Error::PIECE_IDX_OOR, b"piece to sequentially download from is outside pieces range".to_vec()));
    }
    tor.set_sequential_download_from_piece_queued(piece);
    Ok(())
}
fn set_file_dls(tor: *mut tr_torrent, wanted: bool, files_vec: &tr_variant__Vector) -> Result<(), RpcError> {
    let indices = get_file_indices(torrent_ref(tor), files_vec)?;
    // SAFETY: tor is the live table pointer `apply` holds on this (session) thread and no reference to it is live; the
    // call may free it, and `gated` looks it up by id before it drains
    unsafe { tr_torrent::set_files_wanted__2_queued(tor, indices.as_ptr(), indices.len(), wanted, false) };
    Ok(())
}
// sets the edited announce list; an unchanged list is the SET_ANNOUNCE_LIST error
fn set_announce_list_if_changed(tor: &mut tr_torrent, ann: crate::announce_list::tr_announce_list, baseline: &crate::announce_list::tr_announce_list) -> Result<(), RpcError> {
    if ann.operator_eq(baseline) {
        return Err(RpcError::code(Error::SET_ANNOUNCE_LIST));
    }
    tor.set_announce_list(ann);
    Ok(())
}
fn add_tracker_urls(tor: &mut tr_torrent, urls_vec: &tr_variant__Vector) -> Result<(), RpcError> {
    let baseline = tor.announce_list().clone();
    let mut ann = baseline.clone();
    for url in urls_vec.iter().filter_map(|v| v.value_if__2::<&[u8]>()) {
        ann.add(url);
    }
    set_announce_list_if_changed(tor, ann, &baseline)
}
// [deviation: rpcimpl.503] a tracker id outside the u32 range is an error, not wrapped onto another tracker
fn tracker_id(val: i64) -> Result<tr_tracker_id_t, RpcError> {
    tr_tracker_id_t::try_from(val).map_err(|_| RpcError::new(Error::INVALID_TRACKER_LIST, b"tracker id is out of range".to_vec()))
}
fn replace_trackers(tor: &mut tr_torrent, urls_vec: &tr_variant__Vector) -> Result<(), RpcError> {
    let baseline = tor.announce_list().clone();
    let mut ann = baseline.clone();
    // (id, url) pairs; a trailing odd item is ignored
    for pair in urls_vec.chunks_exact(2) {
        if let (Some(id), Some(url)) = (pair[0].value_if__2::<i64>(), pair[1].value_if__2::<&[u8]>()) {
            ann.replace(tracker_id(id)?, url);
        }
    }
    set_announce_list_if_changed(tor, ann, &baseline)
}
fn remove_trackers(tor: &mut tr_torrent, ids_vec: &tr_variant__Vector) -> Result<(), RpcError> {
    let baseline = tor.announce_list().clone();
    let mut ann = baseline.clone();
    for id in ids_vec.iter().filter_map(|v| v.value_if__2::<i64>()) {
        ann.remove__2(tracker_id(id)?);
    }
    set_announce_list_if_changed(tor, ann, &baseline)
}

// `arg::<T>` of an optional integer argument
fn opt_arg<T: TryFrom<i64>>(args: &tr_variant__Map, key: tr_quark) -> Result<Option<T>, RpcError> {
    args.value_if::<i64>(key).map(|v| arg::<T>(v, key)).transpose()
}

// RW-22: the torrent-set arguments, read once. [deviation: rpcimpl.503] BUG-19 (A05-B3): every number is range-checked
// in `parse`, before any torrent is touched, so a bad value fails the whole request and nothing is half-applied. The
// lists stay as given: their errors depend on the torrent (file count, announce list) and are found per torrent.
#[derive(Default)]
struct TorrentSetArgs<'a> {
    bandwidth_priority: Option<tr_priority_t>,
    group: Option<&'a [u8]>,
    labels: Option<&'a tr_variant__Vector>,
    files_unwanted: Option<&'a tr_variant__Vector>,
    files_wanted: Option<&'a tr_variant__Vector>,
    peer_limit: Option<u16>,
    priority_high: Option<&'a tr_variant__Vector>,
    priority_low: Option<&'a tr_variant__Vector>,
    priority_normal: Option<&'a tr_variant__Vector>,
    download_limit: Option<usize>,
    sequential_download: Option<bool>,
    sequential_download_from_piece: Option<tr_piece_index_t>,
    download_limited: Option<bool>,
    honors_session_limits: Option<bool>,
    upload_limit: Option<usize>,
    upload_limited: Option<bool>,
    seed_idle_limit: Option<u16>,
    seed_idle_mode: Option<u8>,
    seed_ratio_limit: Option<f64>,
    seed_ratio_mode: Option<u8>,
    queue_position: Option<usize>,
    tracker_add: Option<&'a tr_variant__Vector>,
    tracker_remove: Option<&'a tr_variant__Vector>,
    tracker_replace: Option<&'a tr_variant__Vector>,
    tracker_list: Option<&'a [u8]>,
}

impl<'a> TorrentSetArgs<'a> {
    // the checks run in this order; the first bad key is the error
    fn parse(args: &'a tr_variant__Map) -> Result<Self, RpcError> {
        let mode = |key: tr_quark| args.value_if::<i64>(key).map(|v| arg_mode(v, key)).transpose();
        let bandwidth_priority =
            args.value_if::<i64>(TR_KEY_bandwidth_priority).map(|v| arg_priority(v, TR_KEY_bandwidth_priority)).transpose()?;
        let peer_limit = opt_arg::<u16>(args, TR_KEY_peer_limit)?;
        let seed_idle_limit = opt_arg::<u16>(args, TR_KEY_seed_idle_limit)?;
        let download_limit = opt_arg::<usize>(args, TR_KEY_download_limit)?;
        let upload_limit = opt_arg::<usize>(args, TR_KEY_upload_limit)?;
        let queue_position = opt_arg::<usize>(args, TR_KEY_queue_position)?;
        let sequential_download_from_piece = opt_arg::<tr_piece_index_t>(args, TR_KEY_sequential_download_from_piece)?;
        let seed_idle_mode = mode(TR_KEY_seed_idle_mode)?;
        let seed_ratio_mode = mode(TR_KEY_seed_ratio_mode)?;
        let list = |key: tr_quark| args.find_if__2::<tr_variant__Vector>(key);
        Ok(Self {
            bandwidth_priority,
            group: args.value_if::<&[u8]>(TR_KEY_group),
            labels: list(TR_KEY_labels),
            files_unwanted: list(TR_KEY_files_unwanted),
            files_wanted: list(TR_KEY_files_wanted),
            peer_limit,
            priority_high: list(TR_KEY_priority_high),
            priority_low: list(TR_KEY_priority_low),
            priority_normal: list(TR_KEY_priority_normal),
            download_limit,
            sequential_download: args.value_if::<bool>(TR_KEY_sequential_download),
            sequential_download_from_piece,
            download_limited: args.value_if::<bool>(TR_KEY_download_limited),
            honors_session_limits: args.value_if::<bool>(TR_KEY_honors_session_limits),
            upload_limit,
            upload_limited: args.value_if::<bool>(TR_KEY_upload_limited),
            seed_idle_limit,
            seed_idle_mode,
            seed_ratio_limit: args.value_if::<f64>(TR_KEY_seed_ratio_limit),
            seed_ratio_mode,
            queue_position,
            tracker_add: list(TR_KEY_tracker_add),
            tracker_remove: list(TR_KEY_tracker_remove),
            tracker_replace: list(TR_KEY_tracker_replace),
            tracker_list: args.value_if::<&[u8]>(TR_KEY_tracker_list),
        })
    }

    // Applies the arguments to one torrent, in the upstream order. [deviation: rpcimpl.504] BUG-19 (A05-B4): each
    // torrent has its own result. Its first error skips its later gated setters (labels, file lists, priorities,
    // sequential_download_from_piece); the plain setters always run; the tracker setters always run and report only
    // when nothing failed before.
    // [deviation: rpcimpl.508] BUG-86b: returns `(result, gone)`; `gone` is true when a callback run by a gated call removed the
    // torrent (upstream keeps reading the freed torrent). The torrent is looked up by id after each gated call, and nothing
    // more is applied to it once it is gone; the result of what ran stays as it was (success, as for an id that does not resolve).
    fn apply(&self, session: *mut tr_session, tor: *mut tr_torrent) -> (Result<(), RpcError>, bool) {
        let id = torrent_ref(tor).id();
        let mut res: Result<(), RpcError> = Ok(());
        let gone = std::cell::Cell::new(false);
        let alive = || tr_torrentFindFromId(session_ref(session), id).is_some_and(|t| std::ptr::eq(t as *const tr_torrent, tor as *const tr_torrent));
        // [deviation: torrent.590] BUG-11c: `emit_pending_signals` runs after each queued file/sequential setter, when
        // no `&mut tr_torrent` is live; it emits the signals the call queued.
        let gated = |res: &mut Result<(), RpcError>, f: &dyn Fn(*mut tr_torrent) -> Result<(), RpcError>| {
            if res.is_ok() && !gone.get() {
                *res = f(tor);
                if alive() {
                    tr_torrent::emit_pending_signals(tor);
                }
                if !alive() {
                    gone.set(true);
                }
            }
        };
        if let Some(priority) = self.bandwidth_priority {
            tr_torrentSetPriority(torrent_mut(tor), priority);
        }
        if let Some(group) = self.group {
            torrent_mut(tor).set_bandwidth_group(group);
        }
        if let (Some(list), true) = (self.labels, res.is_ok()) {
            res = set_labels(torrent_mut(tor), list);
        }
        if let Some(files) = self.files_unwanted {
            gated(&mut res, &|t| set_file_dls(t, false, files));
            if gone.get() {
                return (res, true);
            }
        }
        if let Some(files) = self.files_wanted {
            gated(&mut res, &|t| set_file_dls(t, true, files));
            if gone.get() {
                return (res, true);
            }
        }
        if let Some(v) = self.peer_limit {
            tr_torrentSetPeerLimit(torrent_mut(tor), v);
        }
        for (files, priority) in [(self.priority_high, TR_PRI_HIGH), (self.priority_low, TR_PRI_LOW), (self.priority_normal, TR_PRI_NORMAL)] {
            if let Some(files) = files {
                gated(&mut res, &|t| set_file_priorities(torrent_mut(t), priority, files));
                if gone.get() {
                    return (res, true);
                }
            }
        }
        if let Some(v) = self.download_limit {
            tr_torrentSetSpeedLimit_KBps(torrent_mut(tor), TR_DOWN, v);
        }
        if let Some(v) = self.sequential_download {
            // [deviation: rpcimpl.511]
            // SAFETY: tor is the live torrent of this request on the session thread, the session table's own pointer (find_live_torrent,
            // root provenance), with no reference to it live across the call
            unsafe { tr_torrent::set_sequential_download_queued(tor, v) };
            tr_torrent::emit_pending_signals(tor);
            if !alive() {
                return (res, true);
            }
        }
        if let Some(piece) = self.sequential_download_from_piece {
            gated(&mut res, &|t| set_sequential_download_from_piece(torrent_mut(t), piece));
            if gone.get() {
                return (res, true);
            }
        }
        if let Some(v) = self.download_limited {
            torrent_mut(tor).use_speed_limit(TR_DOWN, v);
        }
        if let Some(v) = self.honors_session_limits {
            tr_torrentUseSessionLimits(torrent_mut(tor), v);
        }
        if let Some(v) = self.upload_limit {
            tr_torrentSetSpeedLimit_KBps(torrent_mut(tor), TR_UP, v);
        }
        if let Some(v) = self.upload_limited {
            torrent_mut(tor).use_speed_limit(TR_UP, v);
        }
        if let Some(v) = self.seed_idle_limit {
            torrent_mut(tor).set_idle_limit_minutes(v);
        }
        if let Some(v) = self.seed_idle_mode {
            torrent_mut(tor).set_idle_limit_mode(tr_idlelimit(v));
        }
        if let Some(v) = self.seed_ratio_limit {
            torrent_mut(tor).set_seed_ratio(v);
        }
        if let Some(v) = self.seed_ratio_mode {
            torrent_mut(tor).set_seed_ratio_mode(tr_ratiolimit(v));
        }
        if let Some(v) = self.queue_position {
            tr_torrentSetQueuePosition(torrent_mut(tor), v);
        }
        let trackers: [(Option<&tr_variant__Vector>, fn(&mut tr_torrent, &tr_variant__Vector) -> Result<(), RpcError>); 3] =
            [(self.tracker_add, add_tracker_urls), (self.tracker_remove, remove_trackers), (self.tracker_replace, replace_trackers)];
        for (list, set) in trackers {
            if let Some(list) = list {
                let r = set(torrent_mut(tor), list);
                if res.is_ok() {
                    res = r;
                }
            }
        }
        if let Some(list) = self.tracker_list {
            if !torrent_mut(tor).set_announce_list__2(list) && res.is_ok() {
                res = Err(RpcError::code(Error::INVALID_TRACKER_LIST));
            }
        }
        (res, false)
    }
}

fn torrentSet(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    let args = TorrentSetArgs::parse(args_in)?;
    // the first torrent error is the request's error
    let mut first: Result<(), RpcError> = Ok(());
    // [deviation: rpcimpl.508] BUG-86b: the list is turned into ids first and each id is looked up at the start of its turn; a torrent removed
    // by an earlier turn's callback (or an earlier duplicate id) no longer resolves and is skipped (upstream reads the freed torrent)
    let ids = getTorrentIds(session, args_in);
    for id in ids {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        let (res, gone) = args.apply(session, tor);
        if first.is_ok() {
            first = res;
        }
        // [deviation: rpcimpl.508] BUG-86b: a torrent that a callback removed during the set is not notified (the pointer is freed)
        if gone {
            continue;
        }
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1); no `&mut tr_session` is live
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
    }
    first.map(|()| tr_variant__Map::new())
}
fn torrentSetLocation(session: *mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    let Some(location) = args_in.value_if::<&[u8]>(TR_KEY_location) else {
        return Err(RpcError::new(Error::INVALID_PARAMS, b"no location".to_vec()));
    };
    if tr_sys_path_is_relative(location) {
        return Err(RpcError::new(Error::PATH_NOT_ABSOLUTE, b"new location path is not absolute".to_vec()));
    }
    let move_flag = args_in.value_if::<bool>(TR_KEY_move).unwrap_or(false);
    for id in getTorrentIds(session, args_in) {
        let Some(tor) = find_live_torrent(session, id) else {
            continue;
        };
        // RW-19 S6: by id (no `&mut tr_torrent` live across the inline move)
        tr_torrent::set_location_by_id(session, id, location, move_flag, None);
        // SAFETY: session is the live session (raw receiver, D-115 a1)
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_MOVED, tor) };
    }
    Ok(tr_variant__Map::new())
}
fn torrentRenamePathDone(
    tor: *mut tr_torrent,
    oldpath: *const c_char,
    newname: *const c_char,
    error: i32,
    mut data: Box<tr_rpc_idle_data>,
) {
    data.args_out.try_emplace(TR_KEY_id, torrent_ref(tor).id() as i64);
    data.args_out.try_emplace(TR_KEY_path, oldpath);
    data.args_out.try_emplace(TR_KEY_name, newname);
    if error == 0 {
        tr_rpc_idle_done(data, Error::SUCCESS, &[]);
    } else {
        tr_rpc_idle_done(data, Error::SYSTEM_ERROR, &tr_strerror(error));
    }
}
fn torrentRenamePath(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: Box<Pending>) {
    let mut torrents = getTorrents(session, args_in);
    if torrents.len() != 1 {
        tr_rpc_idle_done(idle_data, Error::INVALID_PARAMS, sv!("torrent_rename_path requires 1 torrent"));
        return;
    }
    let oldpath = args_in.value_if::<&[u8]>(TR_KEY_path).unwrap_or(&[]);
    let newname = args_in.value_if::<&[u8]>(TR_KEY_name).unwrap_or(&[]);
    // UNS-07: the reply travels in the closure, in a ManuallyDrop: when the torrent is gone before the session-thread task runs
    // the callback never fires and the reply is leaked, as when it was a raw Box::into_raw pointer (no behaviour change)
    // UNS-07b/RW-31d-U: the callback is `+ Send` and `Pending` is `Send` (session is a `SessionPtr`, the callback is `+ Send`), so no `AssertSend` is needed (D-10301 (C)).
    // The `ManuallyDrop` leak is kept (recorded): a closure dropped unrun (torrent gone) drops nothing of the reply, as at base.
    let mut pending = Some(std::mem::ManuallyDrop::new(idle_data));
    let callback: tr_torrent_rename_done_func = Some(Box::new(
        move |tor: *mut tr_torrent, old_path: *const c_char, new_name: *const c_char, error: i32| {
            if let Some(p) = pending.take() {
                torrentRenamePathDone(tor, old_path, new_name, error, std::mem::ManuallyDrop::into_inner(p))
            }
        },
    ));
    torrent_mut(torrents[0]).rename_path(oldpath, newname, callback);
}
fn onPortTested(data: Box<Pending>, web_response: &tr_web__FetchResponse) {
    let status = web_response.status;
    let body = &web_response.body;
    let primary_ip = &web_response.primary_ip;
    let mut data = data;
    let addr = tr_address::from_string(primary_ip);
    let has_ip_protocol = data.args_out.value_if::<&[u8]>(TR_KEY_ip_protocol).is_some();
    if !has_ip_protocol {
        if let Some(addr) = addr.filter(|a| a.is_valid__2()) {
            let proto = if addr.is_ipv4() { sv!("ipv4") } else { sv!("ipv6") };
            data.args_out.try_emplace(TR_KEY_ip_protocol, proto);
        }
    }
    if status != 200 {
        // [deviation: rpcimpl.250] fmt::format(fmt::runtime(_("…")), named args) becomes bformat! with positional args; `_()` is the identity and the literal is passed directly
        let msg = bformat!(
            "Couldn't test port: {} ({})",
            shim::B(tr_webGetResponseStr(status).to_bytes()),
            status
        );
        tr_rpc_idle_done(data, Error::HTTP_ERROR, &msg);
        return;
    }
    let port_is_open = tr_strv_starts_with(body, b'1');
    data.args_out.try_emplace(TR_KEY_port_is_open, port_is_open);
    tr_rpc_idle_done(data, Error::SUCCESS, &[]);
}
fn portTest(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: Box<Pending>) {
    let mut idle_data = idle_data;
    const TimeoutSecs: seconds = seconds(20);
    let port = session_ref(session).advertisedPeerPort();
    // [deviation: rpcimpl.500] fmt::format of the portcheck URL is bformat!; the same bytes
    let url = bformat!("https://portcheck.transmissionbt.com/{}", port.host());
    let mut ip_proto: Option<tr_web__FetchOptions__IPProtocol> = None;
    if let Some(val) = args_in.value_if::<&[u8]>(TR_KEY_ip_protocol) {
        if val == sv!("ipv4") {
            ip_proto = Some(tr_web__FetchOptions__IPProtocol::V4);
            idle_data.args_out.try_emplace(TR_KEY_ip_protocol, sv!("ipv4"));
        } else if val == sv!("ipv6") {
            ip_proto = Some(tr_web__FetchOptions__IPProtocol::V6);
            idle_data.args_out.try_emplace(TR_KEY_ip_protocol, sv!("ipv6"));
        } else {
            tr_rpc_idle_done(idle_data, Error::INVALID_PARAMS, sv!("invalid ip protocol string"));
            return;
        }
    }
    let mut options = tr_web__FetchOptions::with_closure(
        &url,
        owned_done(idle_data, onPortTested),
        tr_web__FetchOptions::DefaultTimeoutSecs,
    );
    options.timeout_secs = TimeoutSecs;
    if let Some(proto) = ip_proto {
        options.ip_proto = proto;
    }
    // SAFETY: session is the live session (raw receiver, D-115 a1)
    unsafe { tr_session::fetch(session, options) };
}
pub(crate) fn onBlocklistFetched_owned(data: Box<Pending>, web_response: &tr_web__FetchResponse) {
    let status = web_response.status;
    let body = &web_response.body;
    let mut data = data;
    let session = data.session.get();
    if status != 200 {
        // we failed to download the blocklist...
        // [deviation: rpcimpl.251] fmt::format(fmt::runtime(_("…")), named args) becomes bformat! with positional args; `_()` is the identity and the literal is passed directly
        let msg = bformat!(
            "Couldn't fetch blocklist: {} ({})",
            shim::B(tr_webGetResponseStr(status).to_bytes()),
            status
        );
        tr_rpc_idle_done(data, Error::HTTP_ERROR, &msg);
        return;
    }
    let content: Vec<u8> = match blocklist_decompress(body) {
        Ok(content) => content,
        Err(()) => {
            tr_rpc_idle_done(data, Error::SYSTEM_ERROR, b"blocklist too large");
            return;
        }
    };
    // tr_blocklistSetContent needs a source file,
    // so save content into a tmpfile
    let config_dir = session_ref(session).configDir();
    // [deviation: rpcimpl.253] `"/blocklist.tmp"sv` is a function-local constant (upstream position) so that the tr_pathbuf tuple constructor takes a `&[u8]` argument (precedent: blocklist.rs BinFileSuffix).
    const BlocklistTmpSuffix: &[u8] = b"/blocklist.tmp";
    let filename = tr_pathbuf::from_parts(&[config_dir, &BlocklistTmpSuffix]);
    let mut error = tr_error::new();
    if !tr_file_save(filename.sv(), &content, Some(&mut error)) {
        // [deviation: rpcimpl.252] fmt::format(fmt::runtime(_("…")), named args) becomes bformat! with positional args; `_()` is the identity and the literal is passed directly
        let msg = bformat!(
            "Couldn't save '{}': {} ({})",
            shim::B(filename.sv()),
            shim::B(error.message()),
            error.code()
        );
        tr_rpc_idle_done(data, Error::SYSTEM_ERROR, &msg);
        return;
    }
    // feed it to the session and give the client a response
    let filename_c = shim::c_str(filename.sv());
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    let blocklist_size = unsafe { tr_blocklistSetContent(session, Some(filename.sv())) };
    data.args_out.try_emplace(TR_KEY_blocklist_size, blocklist_size);
    tr_sys_path_remove(filename_c.as_ptr(), None);
    tr_rpc_idle_done(data, Error::SUCCESS, &[]);
}
fn blocklistUpdate(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: Box<Pending>) {
    let url = session_ref(session).blocklistUrl();
    let options = tr_web__FetchOptions::with_closure(
        url,
        owned_done(idle_data, onBlocklistFetched_owned),
        tr_web__FetchOptions::DefaultTimeoutSecs,
    );
    // SAFETY: session is the live session (raw receiver, D-115 a1)
    unsafe { tr_session::fetch(session, options) };
}
fn add_torrent_impl(data: Box<Pending>, ctor: &mut tr_ctor) {
    let mut data = data;
    let mut duplicate_of: *mut tr_torrent = std::ptr::null_mut();
    let tor = tr_torrentNew(Some(&mut *ctor), Some(&mut duplicate_of));
    if tor.is_null() && duplicate_of.is_null() {
        tr_rpc_idle_done(data, Error::CORRUPT_TORRENT, &[]);
        return;
    }
    const Fields: [tr_quark; 3] = [
        TR_KEY_id,
        TR_KEY_name,
        TR_KEY_hash_string,
    ];
    if !duplicate_of.is_null() {
        data.args_out.try_emplace(
            TR_KEY_torrent_duplicate,
            make_torrent_info(torrent_ref(duplicate_of), TrFormat::Object, &Fields),
        );
        tr_rpc_idle_done(data, Error::SUCCESS, &[]);
        return;
    }
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    unsafe { tr_session::rpcNotify(data.session.get(), TR_RPC_TORRENT_ADDED, tor) };
    data.args_out.try_emplace(
        TR_KEY_torrent_added,
        make_torrent_info(torrent_ref(tor), TrFormat::Object, &Fields),
    );
    tr_rpc_idle_done(data, Error::SUCCESS, &[]);
}
pub struct add_torrent_idle_data {
    pub data: Box<Pending>,
    pub ctor: tr_ctor,
}
impl add_torrent_idle_data {
    pub fn new(data_in: Box<Pending>, ctor_in: tr_ctor) -> Self {
        Self { data: data_in, ctor: ctor_in }
    }
}
fn onMetadataFetched_send(data: shim::AssertSend<add_torrent_idle_data>, web_response: &tr_web__FetchResponse) {
    onMetadataFetched(data.into_inner(), web_response)
}
fn onMetadataFetched(data: add_torrent_idle_data, web_response: &tr_web__FetchResponse) {
    let status = web_response.status;
    let body = &web_response.body;
    let add_torrent_idle_data { data: idle, mut ctor } = data;
    // [deviation: rpcimpl.300]
    let response_str = tr_webGetResponseStr(status).to_bytes();
    // [deviation: rpcimpl.300]
    tr_logAddTrace!(bformat!(
        "torrentAdd: HTTP response code was {} ({}); response length was {} bytes",
        status,
        shim::B(response_str),
        body.len()
    ));
    if status == 200 || status == 221 {
        ctor.set_metainfo(body, None);
        add_torrent_impl(idle, &mut ctor);
    }
    else {
        tr_rpc_idle_done(
            idle,
            Error::HTTP_ERROR,
            // [deviation: rpcimpl.300] named runtime arguments via shim::fmt_runtime (same bytes)
            &shim::fmt_runtime(
                __!(b"Couldn't fetch torrent: {error} ({error_code})"),
                &[
                    ("error", &shim::B(tr_webGetResponseStr(status).to_bytes())),
                    ("error_code", &status),
                ],
            ),
        );
    }
    // the ctor is dropped here; the idle record was consumed above
    drop(ctor);
}
fn isCurlURL(url: &[u8]) -> bool {
    const Schemes: [&[u8]; 4] = [b"http", b"https", b"ftp", b"sftp"];
    let parsed = tr_urlParse(url);
    return parsed.is_some_and(|p| Schemes.contains(&p.scheme));
}
// [deviation: rpcimpl.503] BUG-19 (A05-B3): the numeric torrent-add arguments are parsed and range-checked once, before a torrent is created.
// Check order (the first bad value is the one reported): peer_limit, bandwidth_priority, sequential_download_from_piece, then the
// file-index lists files_unwanted, files_wanted, priority_low, priority_normal, priority_high (non-integer list items are skipped).
struct TorrentAddArgs {
    peer_limit: Option<u16>,
    bandwidth_priority: Option<tr_priority_t>,
    sequential_download_from_piece: Option<tr_piece_index_t>,
    files_unwanted: Option<Vec<tr_file_index_t>>,
    files_wanted: Option<Vec<tr_file_index_t>>,
    priority_low: Option<Vec<tr_file_index_t>>,
    priority_normal: Option<Vec<tr_file_index_t>>,
    priority_high: Option<Vec<tr_file_index_t>>,
}
impl TorrentAddArgs {
    fn parse(args: &tr_variant__Map) -> Result<Self, RpcError> {
        let peer_limit = args.value_if::<i64>(TR_KEY_peer_limit).map(|v| arg::<u16>(v, TR_KEY_peer_limit)).transpose()?;
        let bandwidth_priority = args.value_if::<i64>(TR_KEY_bandwidth_priority).map(|v| arg_priority(v, TR_KEY_bandwidth_priority)).transpose()?;
        let sequential_download_from_piece = args
            .value_if::<i64>(TR_KEY_sequential_download_from_piece)
            .map(|v| arg::<tr_piece_index_t>(v, TR_KEY_sequential_download_from_piece))
            .transpose()?;
        let files_unwanted = Self::file_list(args, TR_KEY_files_unwanted)?;
        let files_wanted = Self::file_list(args, TR_KEY_files_wanted)?;
        let priority_low = Self::file_list(args, TR_KEY_priority_low)?;
        let priority_normal = Self::file_list(args, TR_KEY_priority_normal)?;
        let priority_high = Self::file_list(args, TR_KEY_priority_high)?;
        Ok(Self { peer_limit, bandwidth_priority, sequential_download_from_piece, files_unwanted, files_wanted, priority_low, priority_normal, priority_high })
    }
    fn file_list(args: &tr_variant__Map, key: tr_quark) -> Result<Option<Vec<tr_file_index_t>>, RpcError> {
        let Some(vec) = args.find_if__2::<tr_variant__Vector>(key) else {
            return Ok(None);
        };
        let mut files = Vec::with_capacity(vec.len());
        for item in vec.iter() {
            if let Some(v) = item.value_if__2::<i64>() {
                files.push(arg::<tr_file_index_t>(v, key)?);
            }
        }
        Ok(Some(files))
    }
}

fn torrentAdd(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: Box<Pending>) {
    // idle_data is an owned Box and cannot be null
    let filename = args_in.value_if::<&[u8]>(TR_KEY_filename).unwrap_or(&[]);
    let metainfo_base64 = args_in.value_if::<&[u8]>(TR_KEY_metainfo).unwrap_or(&[]);
    // [deviation: rpcimpl.503] the numeric arguments are range-checked here too (one error path, one tr_rpc_idle_done call)
    let parsed = if filename.is_empty() && metainfo_base64.is_empty() {
        Err(RpcError::new(Error::INVALID_PARAMS, b"no filename or metainfo specified".to_vec()))
    } else {
        TorrentAddArgs::parse(args_in)
    };
    let add_args = match parsed {
        Ok(a) => a,
        Err(e) => {
            idle_data.reply(Err(e));
            return;
        }
    };
    let download_dir = args_in.value_if::<&[u8]>(TR_KEY_download_dir);
    if download_dir.is_some_and(|d| tr_sys_path_is_relative(d)) {
        tr_rpc_idle_done(idle_data, Error::PATH_NOT_ABSOLUTE, b"download directory path is not absolute");
        return;
    }
    let mut ctor = tr_ctor::new(session_ref(session));

    let cookies = args_in.value_if::<&[u8]>(TR_KEY_cookies).unwrap_or(&[]);
    if let Some(dir) = download_dir.filter(|d| !d.is_empty()) {
        ctor.set_download_dir(TR_FORCE, dir);
    }
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_paused) {
        ctor.set_paused(TR_FORCE, val);
    }
    if let Some(val) = add_args.peer_limit {
        ctor.set_peer_limit(TR_FORCE, val);
    }
    if let Some(val) = add_args.bandwidth_priority {
        ctor.set_bandwidth_priority(val);
    }
    if let Some(files) = &add_args.files_unwanted {
        ctor.set_files_wanted(files, false);
    }
    if let Some(files) = &add_args.files_wanted {
        ctor.set_files_wanted(files, true);
    }
    if let Some(files) = &add_args.priority_low {
        ctor.set_file_priorities(files, TR_PRI_LOW);
    }
    if let Some(files) = &add_args.priority_normal {
        ctor.set_file_priorities(files, TR_PRI_NORMAL);
    }
    if let Some(files) = &add_args.priority_high {
        ctor.set_file_priorities(files, TR_PRI_HIGH);
    }
    if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_labels) {
        match make_labels(val) {
            Ok(labels) => ctor.set_labels(labels),
            Err(e) => {
                idle_data.reply(Err(e));
                return;
            }
        }
    }
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_sequential_download) {
        ctor.set_sequential_download(TR_FORCE, val);
    }
    if let Some(val) = add_args.sequential_download_from_piece {
        ctor.set_sequential_download_from_piece(TR_FORCE, val);
    }
    // [deviation: rpcimpl.301]
    tr_logAddTrace!(bformat!("torrentAdd: filename is '{}'", shim::B(filename)));
    // [deviation: rpcimpl.301]
    if isCurlURL(filename) {
        let d = add_torrent_idle_data::new(idle_data, ctor);
        let mut options = tr_web__FetchOptions::with_closure(
            filename,
            owned_done(
                // SAFETY: `tr_ctor` is not `Send` (`session_: *mut tr_session`, verify callback). The state is touched and dropped only by `onMetadataFetched_send`, on the session thread; a closure dropped unrun leaks it via `LeakUnrun`, so nothing of it is ever dropped or used on another thread.
                // The RPC-built `tr_ctor` never sets a verify callback (the only non-`Send` closure field), and `session_` is a raw pointer used solely on the session thread. `tr_rpc_request_exec` is `pub`, so the ctor may be built on the caller's thread, but moving it to the session thread is still sound: the ctor holds no thread-affine state (no callback, no borrowed or `Rc` data), only owned values and the session pointer.
                unsafe { shim::AssertSend::new(d) },
                onMetadataFetched_send,
            ),
            tr_web__FetchOptions::DefaultTimeoutSecs,
        );
        options.cookies = Some(cookies.to_vec());
        // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
        unsafe { tr_session::fetch(session, options) };
        return;
    }
    let mut ok = false;
    if filename.is_empty() {
        ok = ctor.set_metainfo(&tr_base64_decode(metainfo_base64), None);
    }
    else if tr_sys_path_exists__2(&tr_pathbuf::from_parts(&[&filename]), None) {
        ok = ctor.set_metainfo_from_file(filename, None);
    }
    else {
        ok = ctor.set_metainfo_from_magnet_link(filename, None);
    }
    if !ok {
        tr_rpc_idle_done(idle_data, Error::UNRECOGNIZED_INFO, &[]);
        return;
    }
    add_torrent_impl(idle_data, &mut ctor);
}
fn add_strings_from_var<'a>(strings: &mut BTreeSet<&'a [u8]>, var: &'a tr_variant) {
    if let Some(val) = var.value_if__2::<&[u8]>() {
        strings.insert(val);
        return;
    }
    if let Some(val) = var.get_if__2::<tr_variant__Vector>() {
        for vecvar in val.iter() {
            add_strings_from_var(strings, vecvar);
        }
    }
}
fn groupGet(session: &mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    let mut args_out = tr_variant__Map::new();
    let mut names: BTreeSet<&[u8]> = BTreeSet::new();
    let iter = args_in.find__2(TR_KEY_name);
    if iter != args_in.size() {
        add_strings_from_var(&mut names, &args_in.entry_at(iter).1);
    }
    let mut groups_vec: tr_variant__Vector = Vec::new();
    for (name, group) in session.bandwidthGroups().iter() {
        if names.is_empty() || names.contains(&name.sv()) {
            let group = group.as_deref().unwrap();
            let limits = group.get_limits();
            let mut group_map = tr_variant__Map::new__2(6);
            group_map.try_emplace(TR_KEY_honors_session_limits, group.are_parent_limits_honored(TR_UP));
            group_map.try_emplace(TR_KEY_name, name.sv());
            group_map.try_emplace(TR_KEY_speed_limit_down, limits.down_limit.count(SpeedUnits::KByps) as i64);
            group_map.try_emplace(TR_KEY_speed_limit_down_enabled, limits.down_limited);
            group_map.try_emplace(TR_KEY_speed_limit_up, limits.up_limit.count(SpeedUnits::KByps) as i64);
            group_map.try_emplace(TR_KEY_speed_limit_up_enabled, limits.up_limited);
            groups_vec.push(tr_variant::new__2(group_map));
        }
    }
    args_out.try_emplace(TR_KEY_group, groups_vec);
    Ok(args_out)
}
fn groupSet(session: &mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
    let name = tr_strv_strip(args_in.value_if::<&[u8]>(TR_KEY_name).unwrap_or(&[]));
    if name.is_empty() {
        return Err(RpcError::new(Error::INVALID_PARAMS, b"No group name given".to_vec()));
    }
    // SAFETY: the RPC session under the lock (tr_rpc_request_exec); getBandwidthGroup borrows only its two fields (RW-19d)
    let group = unsafe { tr_session::getBandwidthGroup(session, name) };
    let mut limits = group.get_limits();
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_speed_limit_down_enabled) {
        limits.down_limited = val;
    }
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_speed_limit_up_enabled) {
        limits.up_limited = val;
    }
    if let Some(val) = args_in.value_if::<i64>(TR_KEY_speed_limit_down) {
        limits.down_limit = Speed::new__3(val, SpeedUnits::KByps);
    }
    if let Some(val) = args_in.value_if::<i64>(TR_KEY_speed_limit_up) {
        limits.up_limit = Speed::new__3(val, SpeedUnits::KByps);
    }
    group.set_limits(&limits);
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_honors_session_limits) {
        group.honor_parent_limits(TR_UP, val);
        group.honor_parent_limits(TR_DOWN, val);
    }
    Ok(tr_variant__Map::new())
}
fn sessionStats(session: &mut tr_session, _args_in: &tr_variant__Map) -> RpcResult {
    let mut args_out = tr_variant__Map::new();
    let make_stats_map = |stats: &tr_session_stats| {
        let mut stats_map = tr_variant__Map::new__2(5);
        stats_map.try_emplace(TR_KEY_downloaded_bytes, stats.downloadedBytes);
        stats_map.try_emplace(TR_KEY_files_added, stats.filesAdded);
        stats_map.try_emplace(TR_KEY_seconds_active, stats.secondsActive);
        stats_map.try_emplace(TR_KEY_session_count, stats.sessionCount);
        stats_map.try_emplace(TR_KEY_uploaded_bytes, stats.uploadedBytes);
        stats_map
    };
    let torrents = session.torrents();
    let total = torrents.size();
    let n_running = torrents.iter().filter(|tor| torrent_ref(**tor).is_running()).count();
    args_out.reserve(args_out.size() + 7);
    args_out.try_emplace(TR_KEY_active_torrent_count, n_running);
    args_out.try_emplace(TR_KEY_cumulative_stats, make_stats_map(&session.stats().cumulative()));
    args_out.try_emplace(TR_KEY_current_stats, make_stats_map(&session.stats().current()));
    args_out.try_emplace(TR_KEY_download_speed, session.piece_speed(TR_DOWN).base_quantity());
    args_out.try_emplace(TR_KEY_paused_torrent_count, total - n_running);
    args_out.try_emplace(TR_KEY_torrent_count, total);
    args_out.try_emplace(TR_KEY_upload_speed, session.piece_speed(TR_UP).base_quantity());
    Ok(args_out)
}
fn values_get_units() -> tr_variant {
    fn make_units_vec<U: Values__UnitsEnum>(units: &Config__Units<U>) -> tr_variant__Vector {
        let mut units_vec: tr_variant__Vector = Vec::new();
        let mut i: usize = 0;
        loop {
            let display_name = units.display_name(i);
            if display_name.is_empty() {
                break;
            }
            // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
            units_vec.push(tr_variant::new__2(display_name));
            i += 1;
        }
        units_vec
    }
    let mut units_map = tr_variant__Map::new__2(6);
    units_map.try_emplace(TR_KEY_memory_bytes, Memory::units().base());
    units_map.try_emplace(TR_KEY_memory_units, make_units_vec(Memory::units()));
    units_map.try_emplace(TR_KEY_size_bytes, Storage::units().base());
    units_map.try_emplace(TR_KEY_size_units, make_units_vec(Storage::units()));
    units_map.try_emplace(TR_KEY_speed_bytes, Speed::units().base());
    units_map.try_emplace(TR_KEY_speed_units, make_units_vec(Speed::units()));
    tr_variant::new__2(units_map)
}
// [deviation: rpcimpl.451] getter is not nullable: every table entry has one
pub type SessionGetter = Box<dyn Fn(&tr_session) -> tr_variant + Send + Sync>;
// RW-22: a setter reads its value from the variant and applies it; a bad value is the error and the rest of the
// session-set request is not applied (upstream breaks out of the loop on the first error).
// [deviation: rpcimpl.450]
pub type SessionSetter = Option<Box<dyn Fn(*mut tr_session, &tr_variant) -> Result<(), RpcError> + Send + Sync>>;
pub type SessionAccessors = (SessionGetter, SessionSetter);

// RW-22: the session-get/session-set table rows, `key => |src| getter [, set |tgt, src| { setter }];`. A setter body
// returns early with `Err` (`?` on `arg::<T>`); the first row of a key wins (as `entry().or_insert`).
macro_rules! session_rows {
    ($map:ident; $( $key:expr => |$s:ident| $get:expr $(, set |$tgt:ident, $v:ident| $set:block)? ; )*) => {
        $(
            $map.entry($key).or_insert((
                Box::new(move |$s: &tr_session| -> tr_variant { $get }) as SessionGetter,
                session_rows!(@set $(|$tgt, $v| $set)?),
            ));
        )*
    };
    (@set) => { None };
    (@set |$tgt:ident, $v:ident| $set:block) => {
        Some(Box::new(move |$tgt: *mut tr_session, $v: &tr_variant| -> Result<(), RpcError> {
            $set
            Ok(())
        }) as Box<dyn Fn(*mut tr_session, &tr_variant) -> Result<(), RpcError> + Send + Sync>)
    };
}

fn session_accessors() -> &'static std::collections::BTreeMap<tr_quark, SessionAccessors> {
// [deviation: rpcimpl.501] the table is built once inside the LazyLock initialiser (no is_empty re-check, no raw pointer); accessors are `Fn`, so shared access suffices
static MAP_STORAGE: std::sync::LazyLock<std::collections::BTreeMap<tr_quark, SessionAccessors>> = std::sync::LazyLock::new(|| {
let mut map = std::collections::BTreeMap::<tr_quark, SessionAccessors>::new();
session_rows! { map;
// [deviation: rpcimpl.350]
TR_KEY_alt_speed_down => |src| tr_variant::new__2(tr_sessionGetAltSpeed_KBps(src, TR_DOWN)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_alt_speed_down)?;
tr_sessionSetAltSpeed_KBps(session_mut(tgt), TR_DOWN, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_alt_speed_enabled => |src| tr_variant::new__2(tr_sessionUsesAltSpeed(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
sess_set!(tr_sessionUseAltSpeed, tgt, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_alt_speed_time_begin => |src| tr_variant::new__2(tr_sessionGetAltSpeedBegin(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_alt_speed_time_begin)?;
sess_set!(tr_sessionSetAltSpeedBegin, tgt, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_alt_speed_time_day => |src| tr_variant::new__2(tr_sessionGetAltSpeedDay(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<u8>(val, TR_KEY_alt_speed_time_day)?;
sess_set!(tr_sessionSetAltSpeedDay, tgt, tr_sched_day(v));
}
};
// [deviation: rpcimpl.350]
TR_KEY_alt_speed_time_enabled => |src| tr_variant::new__2(tr_sessionUsesAltSpeedTime(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
sess_set!(tr_sessionUseAltSpeedTime, tgt, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_alt_speed_time_end => |src| tr_variant::new__2(tr_sessionGetAltSpeedEnd(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_alt_speed_time_end)?;
sess_set!(tr_sessionSetAltSpeedEnd, tgt, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_alt_speed_up => |src| tr_variant::new__2(tr_sessionGetAltSpeed_KBps(src, TR_UP)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_alt_speed_up)?;
tr_sessionSetAltSpeed_KBps(session_mut(tgt), TR_UP, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_anti_brute_force_enabled => |src| tr_variant::new__2(tr_sessionGetAntiBruteForceEnabled(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetAntiBruteForceEnabled(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_anti_brute_force_threshold => |src| tr_variant::new__2(tr_sessionGetAntiBruteForceThreshold(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg_positive_i32(val, TR_KEY_anti_brute_force_threshold)?;
tr_sessionSetAntiBruteForceThreshold(session_mut(tgt), v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_blocklist_enabled => |src| tr_variant::new__2(src.blocklist_enabled()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
// [deviation: session.609] RW-19 S6 (item 9): the quiet part under a one-expression `&mut`, then the emit with only `&Blocklists` live
session_mut(tgt).set_blocklist_enabled_quiet(val);
session_ref(tgt).blocklists_.emit_changed();
}
};
// [deviation: rpcimpl.350]
TR_KEY_blocklist_size => |src| tr_variant::new__2(tr_blocklistGetRuleCount(src));
// [deviation: rpcimpl.350]
TR_KEY_blocklist_url => |src| tr_variant::new__2(src.blocklistUrl().clone()), set |tgt, src| {
if let Some(val) = src.value_if__2::<&[u8]>() {
session_mut(tgt).setBlocklistUrl(val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_cache_size_mib => |src| tr_variant::new__2(tr_sessionGetCacheLimit_MB(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_cache_size_mib)?;
sess_set!(tr_sessionSetCacheLimit_MB, tgt, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_config_dir => |src| tr_variant::new__2(src.configDir().clone());
// [deviation: rpcimpl.350]
TR_KEY_default_trackers => |src| tr_variant::new__2(src.defaultTrackersStr().clone()), set |tgt, src| {
if let Some(val) = src.value_if__2::<&[u8]>() {
// BUG-16b (D-653): raw receiver, no `&mut tr_session` live across the announcer re-entry
// SAFETY: `tgt` is the live session (raw; no reference to it is live across the call)
unsafe { tr_session::setDefaultTrackers__raw(tgt, val) };
}
};
// [deviation: rpcimpl.350]
TR_KEY_dht_enabled => |src| tr_variant::new__2(src.allowsDHT()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
sess_set!(tr_sessionSetDHTEnabled, tgt, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_download_dir => |src| tr_variant::new__2(src.downloadDir().clone()), set |tgt, src| {
if let Some(download_dir) = src.value_if__2::<&[u8]>() {
if tr_sys_path_is_relative(download_dir) {
return Err(RpcError::new(Error::PATH_NOT_ABSOLUTE, b"download directory path is not absolute".to_vec()));
} else if !download_dir.is_empty() {
session_mut(tgt).setDownloadDir(download_dir);
}
}
};
// [deviation: rpcimpl.350]
TR_KEY_download_dir_free_space => |src| tr_variant::new__2(tr_sys_path_get_capacity(src.downloadDir()).unwrap_or(tr_sys_path_capacity::new()).free);
// [deviation: rpcimpl.350]
TR_KEY_download_queue_enabled => |src| tr_variant::new__2(src.queueEnabled(TR_DOWN)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetQueueEnabled(session_mut(tgt), TR_DOWN, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_download_queue_size => |src| tr_variant::new__2(src.queueSize(TR_DOWN)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_download_queue_size)?;
tr_sessionSetQueueSize(session_mut(tgt), TR_DOWN, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_encryption => |src| src.serialize_encryption_mode(), set |tgt, src| {
if !session_mut(tgt).deserialize_encryption_mode(src) {
return Err(RpcError::new(Error::INVALID_PARAMS, b"must be one of \"preferred\", \"required\" or \"allowed\"".to_vec()));
}
};
// [deviation: rpcimpl.350]
TR_KEY_idle_seeding_limit => |src| tr_variant::new__2(src.idleLimitMinutes()), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<u16>(val, TR_KEY_idle_seeding_limit)?;
tr_sessionSetIdleLimit(session_mut(tgt), v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_idle_seeding_limit_enabled => |src| tr_variant::new__2(src.isIdleLimited()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetIdleLimited(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_incomplete_dir => |src| tr_variant::new__2(src.incompleteDir().clone()), set |tgt, src| {
if let Some(dir) = src.value_if__2::<&[u8]>() {
if tr_sys_path_is_relative(dir) {
return Err(RpcError::new(Error::PATH_NOT_ABSOLUTE, b"incomplete torrents directory path is not absolute".to_vec()));
} else if !dir.is_empty() {
session_mut(tgt).setIncompleteDir(dir);
}
}
};
// [deviation: rpcimpl.350]
TR_KEY_incomplete_dir_enabled => |src| tr_variant::new__2(src.useIncompleteDir()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
session_mut(tgt).useIncompleteDir__2(val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_lpd_enabled => |src| tr_variant::new__2(src.allowsLPD()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
sess_set!(tr_sessionSetLPDEnabled, tgt, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_peer_limit_global => |src| tr_variant::new__2(src.peerLimit()), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<u16>(val, TR_KEY_peer_limit_global)?;
tr_sessionSetPeerLimit(session_mut(tgt), v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_peer_limit_per_torrent => |src| tr_variant::new__2(src.peerLimitPerTorrent()), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<u16>(val, TR_KEY_peer_limit_per_torrent)?;
tr_sessionSetPeerLimitPerTorrent(session_mut(tgt), v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_peer_port => |src| tr_variant::new__2(src.advertisedPeerPort().host()), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<u16>(val, TR_KEY_peer_port)?;
sess_set!(tr_sessionSetPeerPort, tgt, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_peer_port_random_on_start => |src| tr_variant::new__2(src.isPortRandom()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetPeerPortRandomOnStart(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_pex_enabled => |src| tr_variant::new__2(src.allows_pex()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
sess_set!(tr_sessionSetPexEnabled, tgt, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_port_forwarding_enabled => |src| tr_variant::new__2(tr_sessionIsPortForwardingEnabled(src)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
sess_set!(tr_sessionSetPortForwardingEnabled, tgt, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_preferred_transports => |src| src.save_preferred_transports(), set |tgt, src| {
if !session_mut(tgt).load_preferred_transports(src) {
return Err(RpcError::new(Error::INVALID_PARAMS, b"the list must be unique with the values \"utp\" or \"tcp\"".to_vec()));
}
};
// [deviation: rpcimpl.350]
TR_KEY_queue_stalled_enabled => |src| tr_variant::new__2(src.queueStalledEnabled()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetQueueStalledEnabled(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_queue_stalled_minutes => |src| tr_variant::new__2(src.queueStalledMinutes()), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg_positive_i32(val, TR_KEY_queue_stalled_minutes)?;
tr_sessionSetQueueStalledMinutes(session_mut(tgt), v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_rename_partial_files => |src| tr_variant::new__2(src.isIncompleteFileNamingEnabled()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetIncompleteFileNamingEnabled(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_reqq => |src| tr_variant::new__2(src.reqq()), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_reqq)?;
session_mut(tgt).set_reqq(v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_rpc_version => |src| tr_variant::new__2(RpcVersion);
// [deviation: rpcimpl.350]
TR_KEY_rpc_version_minimum => |src| tr_variant::new__2(RpcVersionMin);
// [deviation: rpcimpl.350]
TR_KEY_rpc_version_semver => |src| tr_variant::unmanaged_string(TrRpcVersionSemver.as_bytes());
// [deviation: rpcimpl.350]
TR_KEY_seed_ratio_limit => |src| tr_variant::new__2(src.desiredRatio()), set |tgt, src| {
if let Some(val) = src.value_if__2::<f64>() {
tr_sessionSetRatioLimit(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_seed_ratio_limited => |src| tr_variant::new__2(src.isRatioLimited()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetRatioLimited(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_seed_queue_enabled => |src| tr_variant::new__2(src.queueEnabled(TR_UP)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetQueueEnabled(session_mut(tgt), TR_UP, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_seed_queue_size => |src| tr_variant::new__2(src.queueSize(TR_UP)), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
let v = arg::<usize>(val, TR_KEY_seed_queue_size)?;
tr_sessionSetQueueSize(session_mut(tgt), TR_UP, v);
}
};
// [deviation: rpcimpl.350]
TR_KEY_sequential_download => |src| tr_variant::new__2(src.sequential_download()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
session_mut(tgt).set_sequential_download(val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_session_id => |src| tr_variant::new__2(&src.sessionId()[..]);
// [deviation: rpcimpl.350]
TR_KEY_speed_limit_down => |src| tr_variant::new__2(src.speed_limit(TR_DOWN).count(SpeedUnits::KByps) as i64), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
session_mut(tgt).set_speed_limit(TR_DOWN, Speed::new__3(val, SpeedUnits::KByps));
}
};
// [deviation: rpcimpl.350]
TR_KEY_speed_limit_down_enabled => |src| tr_variant::new__2(src.is_speed_limited(TR_DOWN)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionLimitSpeed(session_mut(tgt), TR_DOWN, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_speed_limit_up => |src| tr_variant::new__2(src.speed_limit(TR_UP).count(SpeedUnits::KByps) as i64), set |tgt, src| {
if let Some(val) = src.value_if__2::<i64>() {
session_mut(tgt).set_speed_limit(TR_UP, Speed::new__3(val, SpeedUnits::KByps));
}
};
// [deviation: rpcimpl.350]
TR_KEY_speed_limit_up_enabled => |src| tr_variant::new__2(src.is_speed_limited(TR_UP)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionLimitSpeed(session_mut(tgt), TR_UP, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_start_added_torrents => |src| tr_variant::new__2(!src.shouldPauseAddedTorrents()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetPaused(session_mut(tgt), !val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_tcp_enabled => |src| tr_variant::new__2(src.allowsTCP());
// [deviation: rpcimpl.350]
TR_KEY_trash_original_torrent_files => |src| tr_variant::new__2(src.shouldDeleteSource()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
tr_sessionSetDeleteSource(session_mut(tgt), val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_units => |src| values_get_units();
// [deviation: rpcimpl.350]
TR_KEY_utp_enabled => |src| tr_variant::new__2(src.allowsUTP()), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
sess_set!(tr_sessionSetUTPEnabled, tgt, val);
}
};
// [deviation: rpcimpl.350]
TR_KEY_version => |src| tr_variant::unmanaged_string(LONG_VERSION_STRING);
}
for row in tr_session::Scripts.iter() {
let script = row.script;
session_rows! { map;
// [deviation: rpcimpl.350]
row.enabled_key => |src| tr_variant::new__2(src.useScript__2(script)), set |tgt, src| {
if let Some(val) = src.value_if__2::<bool>() {
session_mut(tgt).useScript(script, val);
}
};
// [deviation: rpcimpl.350]
row.filename_key => |src| tr_variant::new__2(src.script(script).clone()), set |tgt, src| {
if let Some(val) = src.value_if__2::<&[u8]>() {
session_mut(tgt).setScript(script, val);
}
};
}
}
map
});
&MAP_STORAGE
}
impl tr_variant__Val for tr_sched_day {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
fn get_session_fields(fields_vec: Option<&tr_variant__Vector>) -> BTreeSet<tr_quark> {
let mut fields = BTreeSet::<tr_quark>::new();
if let Some(fields_vec) = fields_vec {
for field_var in fields_vec.iter() {
if let Some(field_name) = field_var.value_if__2::<&[u8]>() {
if let Some(field_id) = tr_quark_lookup(field_name) {
fields.insert(field_id);
}
}
}
}
if fields.is_empty() {
for (key, _accessor) in session_accessors().iter() {
fields.insert(*key);
}
}
return fields;
}
// [deviation: rpcimpl.450] a setter error stops the loop; the keys before it stay applied (upstream breaks on the first error)
fn sessionSet(session: *mut tr_session, params: &tr_variant__Map) -> RpcResult {
    let accessors = session_accessors();
    let mut res = Ok(tr_variant__Map::new());
    for (key, val) in params.iter() {
        if let Some((_getter, Some(setter))) = accessors.get(key) {
            // RW-19 S6: the setter gets the raw session; its safe rows take a reference per expression (`session_mut`/`session_ref`)
            if let Err(e) = setter(session, val) {
                res = Err(e);
                break;
            }
        }
    }
    // SAFETY: session is the caller's live session; no `&mut tr_session` is live across rpcNotify, which may re-enter
    unsafe { tr_session::rpcNotify(session, TR_RPC_SESSION_CHANGED, std::ptr::null_mut()) };
    res
}
fn sessionGet(session: &mut tr_session, params: &tr_variant__Map) -> RpcResult {
    let accessors = session_accessors();
    let mut result = tr_variant__Map::new();
    for key in get_session_fields(params.find_if__2::<tr_variant__Vector>(TR_KEY_fields)) {
        // [deviation: rpcimpl.451]
        if let Some((getter, _setter)) = accessors.get(&key) {
            result.try_emplace(key, getter(session));
        }
    }
    Ok(result)
}
fn freeSpace(_session: &mut tr_session, args_in: &tr_variant__Map) -> RpcResult {
let mut args_out = tr_variant__Map::new();
let Some(path) = args_in.value_if::<&[u8]>(TR_KEY_path) else {
return Err(RpcError::new(Error::INVALID_PARAMS, b"directory path argument is missing".to_vec()));
};
if tr_sys_path_is_relative(path) {
return Err(RpcError::new(Error::PATH_NOT_ABSOLUTE, b"directory path is not absolute".to_vec()));
}
let old_errno = shim::errno();
let mut error = tr_error::new();
let capacity = match tr_sys_path_get_capacity(path) { Ok(c) => Some(c), Err(e) => { error = e; None } };
shim::set_errno(old_errno);
args_out.try_emplace(TR_KEY_path, path);
args_out.try_emplace(TR_KEY_size_bytes, capacity.as_ref().map_or(-1, |c| c.free));
args_out.try_emplace(TR_KEY_total_size, capacity.as_ref().map_or(-1, |c| c.total));
if error.operator_bool() {
// the error carries the result built so far (upstream: error.data.result)
return Err(RpcError { code: Error::SYSTEM_ERROR, message: tr_strerror(error.code()), data: args_out });
}
Ok(args_out)
}
fn sessionClose(session: *mut tr_session, _args_in: &tr_variant__Map) -> RpcResult {
// SAFETY: session is the caller's live session, as upstream
unsafe { tr_session::rpcNotify(session, TR_RPC_SESSION_CLOSE, std::ptr::null_mut()) };
Ok(tr_variant__Map::new())
}
// RW-22: a synchronous handler. A `Session` handler gets the session as `&mut` for its whole call: it neither calls
// rpcNotify nor reaches torrent or session code that reads the session through a stored raw pointer (re-entrancy
// table in docs/audit/batches/A78/RW-22-fixer-note.md). A `Notify` handler calls rpcNotify (its callback may re-enter
// the session and this module through the raw pointer) or the torrent C-API (which reaches the session through
// `tor.session`), so it keeps the raw pointer and takes a reference per call (home: RW-19, queued notifications).
#[derive(Clone, Copy)]
enum SyncFn {
    Session(fn(&mut tr_session, &tr_variant__Map) -> RpcResult),
    Notify(fn(*mut tr_session, &tr_variant__Map) -> RpcResult),
}
// (handler, has_side_effects); the Option is always Some (upstream table shape)
type SyncHandler = Option<SyncFn>;
// An async handler owns the reply (`Box<Pending>`) and answers it once, now or from a later callback.
type AsyncFn = fn(*mut tr_session, &tr_variant__Map, Box<Pending>);
type AsyncHandler = Option<AsyncFn>;

// rows `key => handler, has_side_effects;`
macro_rules! handler_table {
    ($($key:ident => $f:expr, $side:expr;)*) => {
        BTreeMap::from([$(($key, (Some($f), $side)),)*])
    };
}

static sync_handlers: std::sync::LazyLock<BTreeMap<tr_quark, (SyncHandler, bool)>> = std::sync::LazyLock::new(|| handler_table! {
    TR_KEY_free_space => SyncFn::Session(freeSpace), false;
    TR_KEY_group_get => SyncFn::Session(groupGet), false;
    TR_KEY_group_set => SyncFn::Session(groupSet), true;
    TR_KEY_queue_move_bottom => SyncFn::Notify(queueMoveBottom), true;
    TR_KEY_queue_move_down => SyncFn::Notify(queueMoveDown), true;
    TR_KEY_queue_move_top => SyncFn::Notify(queueMoveTop), true;
    TR_KEY_queue_move_up => SyncFn::Notify(queueMoveUp), true;
    TR_KEY_session_close => SyncFn::Notify(sessionClose), true;
    TR_KEY_session_get => SyncFn::Session(sessionGet), false;
    TR_KEY_session_set => SyncFn::Notify(sessionSet), true;
    TR_KEY_session_stats => SyncFn::Session(sessionStats), false;
    TR_KEY_torrent_get => SyncFn::Notify(torrentGet), false;
    TR_KEY_torrent_reannounce => SyncFn::Notify(torrentReannounce), true;
    TR_KEY_torrent_remove => SyncFn::Notify(torrentRemove), true;
    TR_KEY_torrent_set => SyncFn::Notify(torrentSet), true;
    TR_KEY_torrent_set_location => SyncFn::Notify(torrentSetLocation), true;
    TR_KEY_torrent_start => SyncFn::Notify(torrentStart), true;
    TR_KEY_torrent_start_now => SyncFn::Notify(torrentStartNow), true;
    TR_KEY_torrent_stop => SyncFn::Notify(torrentStop), true;
    TR_KEY_torrent_verify => SyncFn::Notify(torrentVerify), true;
});
/// Wraps a done function that consumes an owned `state`: the fetch closure owns it, so no `void*` round trip. The
/// web layer calls `done_func` at most once; `done` consumes the state. A request dropped unrun leaks it (as the base).
fn owned_done<T: Send + 'static>(state: T, done: fn(T, &tr_web__FetchResponse)) -> tr_web__FetchDoneFunc {
    // `state` is `Send`; a closure dropped unrun (web shutdown, torn-down job queue) leaks it via `LeakUnrun`, as at base where the raw user data was never freed
    let mut state = crate::web::LeakUnrun::new(state);
    tr_web__FetchOptions::send_done(move |r: &tr_web__FetchResponse| {
        if let Some(s) = state.take() {
            done(s, r);
        }
    })
}
static async_handlers: std::sync::LazyLock<BTreeMap<tr_quark, (AsyncHandler, bool)>> = std::sync::LazyLock::new(|| handler_table! {
    TR_KEY_blocklist_update => blocklistUpdate as AsyncFn, true;
    TR_KEY_port_test => portTest as AsyncFn, false;
    TR_KEY_torrent_add => torrentAdd as AsyncFn, true;
    TR_KEY_torrent_rename_path => torrentRenamePath as AsyncFn, true;
});
fn noop_response_callback(session: *mut tr_session, response: tr_variant) {
}
fn tr_rpc_request_exec_impl(session: *mut tr_session, request: &mut tr_variant, mut callback: Option<tr_rpc_response_func>, is_batch: bool) {
if callback.is_none() {
callback = Some(Box::new(noop_response_callback));
}
let mut map = request.get_if::<tr_variant__Map>().map(|m| &*m);
if map.is_none() {
(callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::INVALID_REQUEST, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(if is_batch { sv!("request must be an Object") } else { sv!("request must be an Array or Object") }, tr_variant__Map::new()), true)));
return;
}
let mut is_jsonrpc = false;
let jsonrpc = map.unwrap().value_if::<&[u8]>(TR_KEY_jsonrpc); if jsonrpc == Some(Version) {
is_jsonrpc = true;
} else if jsonrpc.is_some() || is_batch {
(callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::INVALID_REQUEST, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(sv!("JSON-RPC version is not 2.0"), tr_variant__Map::new()), true)));
return;
} else {
api_compat::convert_incoming_data(request);
map = request.get_if::<tr_variant__Map>().map(|m| &*m);
TR_ASSERT!(map.is_some());
if map.is_none() {
let mut response = tr_variant__Map::new__2(2);
response.try_emplace(TR_KEY_arguments, tr_variant__Map::new());
response.try_emplace(TR_KEY_result, tr_variant::unmanaged_string(sv!("bug in api-compat, please report a bug at https://github.com/transmission/transmission/issues")));
(callback.as_mut().unwrap())(session, tr_variant::new__2(response));
return;
}
}
let empty_params = tr_variant__Map::new();
let mut params = map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_params);
if params.is_none() {
params = Some(&empty_params);
}
let method_name = map.unwrap().value_if::<&[u8]>(TR_KEY_method).unwrap_or(sv!(""));
let method_key = tr_quark_new(method_name);
// [deviation: rpcimpl.402]
    let mut data: Box<Pending> = Box::new(tr_rpc_idle_data { id: tr_variant::default(), session: SessionPtr::new(std::ptr::null_mut()), args_out: tr_variant__Map::new(), callback: Box::new(noop_response_callback), is_jsonrpc: false });
data.session = SessionPtr::new(session);
data.is_jsonrpc = is_jsonrpc;
data.callback = callback.unwrap();
let iter = map.unwrap().find__2(TR_KEY_id); if iter != map.unwrap().end__2() {
let id: &tr_variant = &map.unwrap().entry_at(iter).1;
if !is_valid_id(id) {
data.id.operator_assign(shim::nullptr_t);
tr_rpc_idle_done(data, Error::INVALID_REQUEST, sv!("id type must be String, Number, or Null"));
return;
}
data.id.merge(id);
}
let is_notification = is_jsonrpc && !data.id.has_value();
if let Some(handler) = async_handlers.get(&method_key) {
let (func, has_side_effects) = handler;
if is_notification && !*has_side_effects {
tr_rpc_idle_done(data, Error::SUCCESS, &[]);
return;
}
(func.unwrap())(session, params.unwrap(), data);
return;
}
if let Some(handler) = sync_handlers.get(&method_key) {
let (func, has_side_effects) = handler;
if is_notification && !*has_side_effects {
tr_rpc_idle_done(data, Error::SUCCESS, &[]);
return;
}
let result = match func.unwrap() {
    // the `&mut` lives for this call only; nothing else uses the session meanwhile (re-entrancy table in the RW-22 note); the session lock taken in `tr_rpc_request_exec` is held for the whole call
    SyncFn::Session(f) => f(session_mut(session), params.unwrap()),
    SyncFn::Notify(f) => f(session, params.unwrap()),
};
data.reply(result);
return;
}
tr_rpc_idle_done(data, Error::METHOD_NOT_FOUND, &[]);
}
fn tr_rpc_request_exec_batch(session: *mut tr_session, requests: &mut tr_variant__Vector, callback: Option<tr_rpc_response_func>) {
    // [deviation: rpcimpl.505] BUG-19 (A05-B15): a None callback is the no-op default on every path
    let callback = callback.or_else(|| Some(Box::new(noop_response_callback)));
let n_requests = requests.len();
// [deviation: rpcimpl.502]
// [p6-fix: UB-rpc-401] an empty batch has no request to trigger the callback; answer it once with Invalid Request (JSON-RPC 2.0)
if n_requests == 0 { let mut callback = callback; (callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::INVALID_REQUEST, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(sv!("batch must not be empty"), tr_variant__Map::new()), true))); return; } // [p6-fix: UB-rpc-401]
let responses = std::sync::Arc::new(std::sync::Mutex::new((0..n_requests).map(|_| tr_variant::default()).collect::<tr_variant__Vector>()));
let n_responses = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
let cb = std::sync::Arc::new(std::sync::Mutex::new(callback));
for i in 0..n_requests {
        let responses_c = responses.clone();
        let n_responses_c = n_responses.clone();
        let cb_c = cb.clone();
tr_rpc_request_exec_impl(session, &mut requests[i], Some(Box::new(move |s: *mut tr_session, response: tr_variant| {
                responses_c.lock().unwrap()[i] = response;
if n_responses_c.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1 >= n_requests {
let mut responses_v = responses_c.lock().unwrap(); responses_v.retain(|r| r.has_value());
let v = if !responses_v.is_empty() { tr_variant::new__2(std::mem::take(&mut *responses_v)) } else { tr_variant::default() };
                    drop(responses_v); // the lock is released before the final callback runs
                    (cb_c.lock().unwrap().as_mut().unwrap())(s, v);
}
}))
, true);
}
}
/// # Safety
/// `session` must point to a live `tr_session` for the call (and for the callbacks it posts); the caller is on the session thread.
// SAFETY: the contract is the `# Safety` section above; the RPC server passes its live session
pub unsafe fn tr_rpc_request_exec(session: *mut tr_session, request: &mut tr_variant, mut callback: Option<tr_rpc_response_func>) {
    // [deviation: rpcimpl.505] BUG-19 (A05-B15): a None callback is the no-op default on every path (upstream throws bad_function_call)
    callback.get_or_insert_with(|| Box::new(noop_response_callback));
// [deviation: rpcimpl.400] SAFETY: session is the caller's live session; the guard takes the raw receiver (D-081)
    // SAFETY: session is the live session of this RPC call (D-081 raw-receiver guard)
    let lock = unsafe { tr_session::unique_lock(session) };
if let Some(vec) = request.get_if::<tr_variant__Vector>() {
tr_rpc_request_exec_batch(session, vec, callback);
return;
}
tr_rpc_request_exec_impl(session, request, callback, false);
}
/// # Safety
/// `session` must be the live session of the call, as for `tr_rpc_request_exec`.
// SAFETY: the contract is the `# Safety` section above
pub unsafe fn tr_rpc_request_exec__2(session: *mut tr_session, request: &[u8], mut callback: Option<tr_rpc_response_func>) {
    // [deviation: rpcimpl.505] BUG-19 (A05-B15): a None callback is the no-op default on every path (upstream throws bad_function_call)
    callback.get_or_insert_with(|| Box::new(noop_response_callback));
// [deviation: rpcimpl.401]
    let mut serde_tmp = tr_variant_serde::json();
    let serde = serde_tmp.inplace();
if let Some(mut otop) = serde.parse(request) {
// SAFETY: `session` is this function's own `session` argument, live for the call (moved unsafe: the callee became `unsafe fn`, RS-18)
unsafe { tr_rpc_request_exec(session, &mut otop, callback) };
return;
}
(callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::PARSE_ERROR, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(serde.error_.message(), tr_variant__Map::new()), true)));
}

#[cfg(test)]
mod uns01_tests {
    use super::*;

    #[test]
    fn handler_tables_keep_keys_and_side_effect_flags() {
        let sync_expected: [(tr_quark, bool); 20] = [
            (TR_KEY_free_space, false), (TR_KEY_group_get, false), (TR_KEY_group_set, true),
            (TR_KEY_queue_move_bottom, true), (TR_KEY_queue_move_down, true), (TR_KEY_queue_move_top, true),
            (TR_KEY_queue_move_up, true), (TR_KEY_session_close, true), (TR_KEY_session_get, false),
            (TR_KEY_session_set, true), (TR_KEY_session_stats, false), (TR_KEY_torrent_get, false),
            (TR_KEY_torrent_reannounce, true), (TR_KEY_torrent_remove, true), (TR_KEY_torrent_set, true),
            (TR_KEY_torrent_set_location, true), (TR_KEY_torrent_start, true), (TR_KEY_torrent_start_now, true),
            (TR_KEY_torrent_stop, true), (TR_KEY_torrent_verify, true),
        ];
        let async_expected: [(tr_quark, bool); 4] = [
            (TR_KEY_blocklist_update, true), (TR_KEY_port_test, false),
            (TR_KEY_torrent_add, true), (TR_KEY_torrent_rename_path, true),
        ];
        assert_eq!(sync_handlers.len(), sync_expected.len());
        for (k, flag) in sync_expected {
            let (f, side) = sync_handlers.get(&k).expect("sync method missing");
            assert!(f.is_some());
            assert_eq!(*side, flag);
        }
        assert_eq!(async_handlers.len(), async_expected.len());
        for (k, flag) in async_expected {
            let (f, side) = async_handlers.get(&k).expect("async method missing");
            assert!(f.is_some());
            assert_eq!(*side, flag);
        }
    }

    #[test]
    fn tables_are_shared_across_threads() {
        let here = (sync_handlers.len(), async_handlers.len(), session_accessors().len());
        let handles: Vec<_> = (0..2)
            .map(|_| {
                std::thread::spawn(|| {
                    (
                        sync_handlers.get(&TR_KEY_session_get).is_some(),
                        async_handlers.get(&TR_KEY_torrent_add).is_some(),
                        (sync_handlers.len(), async_handlers.len(), session_accessors().len()),
                    )
                })
            })
            .collect();
        for h in handles {
            let (a, b, lens) = h.join().unwrap();
            assert!(a && b);
            assert_eq!(lens, here);
        }
        assert!(here.2 > 0);
        assert!(session_accessors().contains_key(&TR_KEY_alt_speed_down));
    }
}
