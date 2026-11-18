use crate::*;
//@ upstream: libtransmission/rpcimpl.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint> // int16_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C/C++ standard library]
//|
//| struct tr_session;
// [no-equivalent: forward declaration]
//| struct tr_variant;
// [no-equivalent: forward declaration]
//|
//| #define RPC_VERSION_VARS(major, minor, patch) \
//|     auto inline constexpr TrRpcVersionSemver = std::string_view{ #major "." #minor "." #patch }; \
//|     auto inline constexpr TrRpcVersionSemverMajor = major;
#[macro_export]
macro_rules! RPC_VERSION_VARS {
    ($major:tt, $minor:tt, $patch:tt) => {
// [deviation: rpcimpl.001]
        pub const TrRpcVersionSemver: &str = concat!(stringify!($major), ".", stringify!($minor), ".", stringify!($patch));
        pub const TrRpcVersionSemverMajor: i32 = $major;
    };
}
//|
//| RPC_VERSION_VARS(6, 0, 1)
RPC_VERSION_VARS!(6, 0, 1);
//|
//| #undef RPC_VERSION_VARS
// [no-equivalent: preprocessor directive]
//|
//| namespace JsonRpc
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| auto inline constexpr Version = std::string_view{ "2.0" };
pub const Version: &[u8] = b"2.0";
//|
//| namespace Error
//| {
pub mod Error {
// [no-equivalent: the C++ namespace JsonRpc::Error is split across two Rust modules (Error, Error__2); the functions of the second are re-exported here so `Error::to_string` resolves as upstream]
pub use super::Error__2::*;
//| enum Code : int16_t
//| {
//|     PARSE_ERROR = -32700,
pub const PARSE_ERROR: Code = Code(-32700);
//|     INVALID_REQUEST = -32600,
pub const INVALID_REQUEST: Code = Code(-32600);
//|     METHOD_NOT_FOUND = -32601,
pub const METHOD_NOT_FOUND: Code = Code(-32601);
//|     INVALID_PARAMS = -32602,
pub const INVALID_PARAMS: Code = Code(-32602);
//|     INTERNAL_ERROR = -32603,
pub const INTERNAL_ERROR: Code = Code(-32603);
//|     SUCCESS = 0,
pub const SUCCESS: Code = Code(0);
//|     SET_ANNOUNCE_LIST,
pub const SET_ANNOUNCE_LIST: Code = Code(SUCCESS.0 + 1);
//|     INVALID_TRACKER_LIST,
pub const INVALID_TRACKER_LIST: Code = Code(SET_ANNOUNCE_LIST.0 + 1);
//|     PATH_NOT_ABSOLUTE,
pub const PATH_NOT_ABSOLUTE: Code = Code(INVALID_TRACKER_LIST.0 + 1);
//|     UNRECOGNIZED_INFO,
pub const UNRECOGNIZED_INFO: Code = Code(PATH_NOT_ABSOLUTE.0 + 1);
//|     SYSTEM_ERROR,
pub const SYSTEM_ERROR: Code = Code(UNRECOGNIZED_INFO.0 + 1);
//|     FILE_IDX_OOR,
pub const FILE_IDX_OOR: Code = Code(SYSTEM_ERROR.0 + 1);
//|     PIECE_IDX_OOR,
pub const PIECE_IDX_OOR: Code = Code(FILE_IDX_OOR.0 + 1);
//|     HTTP_ERROR,
pub const HTTP_ERROR: Code = Code(PIECE_IDX_OOR.0 + 1);
//|     CORRUPT_TORRENT
pub const CORRUPT_TORRENT: Code = Code(HTTP_ERROR.0 + 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Code(pub i16);
//|
//| [[nodiscard]] std::string_view to_string(Code code);
// [no-equivalent: declaration; definition in source section]
//| } // namespace Error
}
//| } // namespace JsonRpc
// [no-equivalent: namespace flattened]
//|
//| using tr_rpc_response_func = std::function<void(tr_session* session, tr_variant&& response)>;
pub type tr_rpc_response_func = Box<dyn FnMut(*mut tr_session, tr_variant)>;
//|
//| void tr_rpc_request_exec(tr_session* session, tr_variant& request, tr_rpc_response_func&& callback = {});
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_rpc_request_exec(tr_session* session, std::string_view request, tr_rpc_response_func&& callback = {});
// [no-equivalent: declaration; definition in source section]
//@ upstream: libtransmission/rpcimpl.cc
use crate::*;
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
use crate::shim::{cstr_to_sv, seconds};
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
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
//| #include <array>
//| #include <cerrno>
//| #include <cstdint>
//| #include <ctime>
//| #include <functional>
//| #include <iterator>
//| #include <memory>
//| #include <numeric>
//| #include <set>
//| #include <string>
//| #include <string_view>
//| #include <utility>
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
//|
//| #include <small/map.hpp>
//|
//| #include <libdeflate.h>
//|
//| #include "libtransmission/transmission.h"
//|
//| #include "libtransmission/announcer.h"
//| #include "libtransmission/crypto-utils.h"
//| #include "libtransmission/error.h"
//| #include "libtransmission/file.h"
//| #include "libtransmission/log.h"
//| #include "libtransmission/net.h"
//| #include "libtransmission/peer-mgr.h"
//| #include "libtransmission/api-compat.h"
//| #include "libtransmission/quark.h"
//| #include "libtransmission/rpcimpl.h"
//| #include "libtransmission/session.h"
//| #include "libtransmission/torrent-ctor.h"
//| #include "libtransmission/torrent.h"
//| #include "libtransmission/tr-assert.h"
//| #include "libtransmission/tr-strbuf.h"
//| #include "libtransmission/utils.h"
//| #include "libtransmission/values.h"
//| #include "libtransmission/variant.h"
//| #include "libtransmission/version.h"
//| #include "libtransmission/web-utils.h"
//| #include "libtransmission/web.h"
// [no-equivalent: #include; the libtransmission modules are imported by the `use` lines at the top of this part]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive; std::literals names are used by path at each site]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive; Values names are used by path at each site]
//|
//| namespace JsonRpc
//| {
//| // https://www.jsonrpc.org/specification#error_object
//| namespace Error
//| {
// [no-equivalent: namespace flattened]
pub mod Error__2 {
use super::*;
//| [[nodiscard]] std::string_view to_string(Code const code)
//| {
pub fn to_string(code: Error::Code) -> &'static [u8] {
//|     switch (code)
//|     {
    match code {
//|     case PARSE_ERROR:
//|         return "Parse error"sv;
        Error::PARSE_ERROR => b"Parse error",
//|     case INVALID_REQUEST:
//|         return "Invalid Request"sv;
        Error::INVALID_REQUEST => b"Invalid Request",
//|     case METHOD_NOT_FOUND:
//|         return "Method not found"sv;
        Error::METHOD_NOT_FOUND => b"Method not found",
//|     case INVALID_PARAMS:
//|         return "Invalid params"sv;
        Error::INVALID_PARAMS => b"Invalid params",
//|     case INTERNAL_ERROR:
//|         return "Internal error"sv;
        Error::INTERNAL_ERROR => b"Internal error",
//|     case SUCCESS:
//|         return "success"sv;
        Error::SUCCESS => b"success",
//|     case SET_ANNOUNCE_LIST:
//|         return "error setting announce list"sv;
        Error::SET_ANNOUNCE_LIST => b"error setting announce list",
//|     case INVALID_TRACKER_LIST:
//|         return "Invalid tracker list"sv;
        Error::INVALID_TRACKER_LIST => b"Invalid tracker list",
//|     case PATH_NOT_ABSOLUTE:
//|         return "path is not absolute"sv;
        Error::PATH_NOT_ABSOLUTE => b"path is not absolute",
//|     case UNRECOGNIZED_INFO:
//|         return "unrecognized info"sv;
        Error::UNRECOGNIZED_INFO => b"unrecognized info",
//|     case SYSTEM_ERROR:
//|         return "system error"sv;
        Error::SYSTEM_ERROR => b"system error",
//|     case FILE_IDX_OOR:
//|         return "file index out of range"sv;
        Error::FILE_IDX_OOR => b"file index out of range",
//|     case PIECE_IDX_OOR:
//|         return "piece index out of range"sv;
        Error::PIECE_IDX_OOR => b"piece index out of range",
//|     case HTTP_ERROR:
//|         return "HTTP error from backend service"sv;
        Error::HTTP_ERROR => b"HTTP error from backend service",
//|     case CORRUPT_TORRENT:
//|         return "invalid or corrupt torrent file"sv;
        Error::CORRUPT_TORRENT => b"invalid or corrupt torrent file",
//|     default:
//|         return {};
        _ => b"",
//|     }
    }
//| }
}
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
//| [[nodiscard]] tr_variant::Map build_data(std::string_view error_string, tr_variant::Map&& result)
//| {
// [deviation: rpcimpl.100]
pub fn build_data(error_string: &[u8], result: tr_variant__Map) -> tr_variant__Map {
//|     auto ret = tr_variant::Map{ 2U };
    let mut ret = tr_variant__Map::new__2(2);
//|
//|     if (!std::empty(error_string))
//|     {
    if !error_string.is_empty() {
//|         ret.try_emplace(TR_KEY_error_string, error_string);
        ret.try_emplace(TR_KEY_error_string, error_string);
//|     }
    }
//|
//|     if (!std::empty(result))
//|     {
    if !result.empty() {
//|         ret.try_emplace(TR_KEY_result, std::move(result));
        ret.try_emplace(TR_KEY_result, result);
//|     }
    }
//|
//|     return ret;
    ret
//| }
}
//|
//| [[nodiscard]] tr_variant::Map build(Code code, tr_variant::Map&& data)
//| {
// [deviation: rpcimpl.100]
pub fn build(code: Error::Code, data: tr_variant__Map) -> tr_variant__Map {
//|     auto ret = tr_variant::Map{ 3U };
    let mut ret = tr_variant__Map::new__2(3);
//|     ret.try_emplace(TR_KEY_code, code);
    ret.try_emplace(TR_KEY_code, code);
//|     ret.try_emplace(TR_KEY_message, tr_variant::unmanaged_string(to_string(code)));
    ret.try_emplace(TR_KEY_message, tr_variant::unmanaged_string(to_string(code)));
//|     if (!std::empty(data))
//|     {
    if !data.empty() {
//|         ret.try_emplace(TR_KEY_data, std::move(data));
        ret.try_emplace(TR_KEY_data, data);
//|     }
    }
//|
//|     return ret;
    ret
//| }
}
//| } // namespace
//| } // namespace Error
}
// [no-equivalent: Error::Code is an integer; the enum-to-variant assignment is the variant Val glue (as api_compat.rs)]
// (the `tr_variant__Val for Error::Code` glue lives in api_compat.rs; not repeated here)
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| [[nodiscard]] constexpr bool is_valid_id(tr_variant const& val)
//| {
fn is_valid_id(val: &tr_variant) -> bool {
//|     switch (val.index())
//|     {
    let index = val.index();
    match index {
//|     // https://www.jsonrpc.org/specification#request_object
//|     // An identifier established by the Client that MUST contain a String,
//|     // Number, or NULL value if included. .. The value SHOULD normally not
//|     // be Null and Numbers SHOULD NOT contain fractional parts
//|     case tr_variant::StringIndex:
//|     case tr_variant::StringViewIndex:
//|     case tr_variant::IntIndex:
//|     case tr_variant::DoubleIndex:
//|     case tr_variant::NullIndex:
//|         return true;
        i if i == tr_variant::StringIndex.0 as usize
            || i == tr_variant::StringViewIndex.0 as usize
            || i == tr_variant::IntIndex.0 as usize
            || i == tr_variant::DoubleIndex.0 as usize
            || i == tr_variant::NullIndex.0 as usize => true,
//|
//|     default:
//|         return false;
        _ => false,
//|     }
    }
//| }
}
//|
//| // https://www.jsonrpc.org/specification#response_object
//| [[nodiscard]] tr_variant::Map build_response(Error::Code code, tr_variant id, tr_variant::Map&& body, bool is_jsonrpc = true)
//| {
fn build_response(code: Error::Code, mut id: tr_variant, body: tr_variant__Map, is_jsonrpc: bool) -> tr_variant__Map {
//|     if (is_jsonrpc && !is_valid_id(id))
//|     {
    if is_jsonrpc && !is_valid_id(&id) {
//|         TR_ASSERT(false);
        TR_ASSERT!(false);
//|         id = nullptr;
        id = tr_variant::new__2(shim::nullptr_t);
//|     }
    }
//|
//|     auto ret = tr_variant::Map{ 3U };
    let mut ret = tr_variant__Map::new__2(3);
//|     ret.try_emplace(TR_KEY_jsonrpc, Version);
    ret.try_emplace(TR_KEY_jsonrpc, Version);
//|     if (code == Error::SUCCESS)
//|     {
    if code == Error::SUCCESS {
//|         ret.try_emplace(TR_KEY_result, std::move(body));
        ret.try_emplace(TR_KEY_result, body);
//|     }
//|     else
//|     {
    } else {
//|         ret.try_emplace(TR_KEY_error, Error::build(code, std::move(body)));
        ret.try_emplace(TR_KEY_error, Error__2::build(code, body));
//|     }
    }
//|     ret.try_emplace(TR_KEY_id, std::move(id));
    ret.try_emplace(TR_KEY_id, id);
//|
//|     return ret;
    ret
//| }
}
//| } // namespace
//| } // namespace JsonRpc
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| auto constexpr RecentlyActiveSeconds = time_t{ 60 };
const RecentlyActiveSeconds: i64 = 60;
//| auto constexpr RpcVersion = int64_t{ 19 };
const RpcVersion: i64 = 19;
//| auto constexpr RpcVersionMin = int64_t{ 14 };
const RpcVersionMin: i64 = 14;
//|
//| enum class TrFormat : uint8_t
//| {
//|     Object,
//|     Table
//| };
// [no-equivalent: enum class with underlying uint8_t; scoped enumerators are associated consts]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
struct TrFormat(pub u8);
impl TrFormat {
    pub const Object: TrFormat = TrFormat(0);
    pub const Table: TrFormat = TrFormat(TrFormat::Object.0 + 1);
}
//|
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
//| // ---
//|
//| /* For functions that can't be immediately executed, like torrentAdd,
//|  * this is the callback data used to pass a response to the caller
//|  * when the task is complete */
//| struct tr_rpc_idle_data
//| {
//|     tr_variant id;
//|     tr_session* session = nullptr;
//|     tr_variant::Map args_out;
//|     tr_rpc_response_func callback;
//|
//|     // TODO: api-compat
//|     bool is_jsonrpc;
//| };
// [deviation: rpcimpl.101]
pub(crate) struct tr_rpc_idle_data { // [deviation: rpcimpl.256] pub(crate) so the BUG-20 GR test can drive onBlocklistFetched
    pub id: tr_variant,
    pub session: *mut tr_session,
    pub args_out: tr_variant__Map,
    pub callback: tr_rpc_response_func,
    pub is_jsonrpc: bool,
}
//|
//| void tr_rpc_idle_done(struct tr_rpc_idle_data* data, JsonRpc::Error::Code code, std::string_view errmsg)
//| {
// [deviation: rpcimpl.103]
fn tr_rpc_idle_done(data: *mut tr_rpc_idle_data, code: Error::Code, errmsg: &[u8]) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     if (!data->is_jsonrpc || data->id.has_value())
//|     {
    // SAFETY: data is the idle record created for this request (as upstream); it is taken over here and freed at the end (upstream delete)
    let mut data: Box<tr_rpc_idle_data> = unsafe { Box::from_raw(data) };
    if !data.is_jsonrpc || data.id.has_value() {
//|         auto const is_success = code == Error::SUCCESS;
        let is_success = code == Error::SUCCESS;
//|         auto response = tr_variant{ build_response(
//|             code,
//|             std::move(data->id),
//|             is_success ? std::move(data->args_out) : Error::build_data(errmsg, std::move(data->args_out)),
//|             data->is_jsonrpc) };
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
//|         if (!data->is_jsonrpc)
//|         {
        if !data.is_jsonrpc {
//|             libtransmission::api_compat::convert(response, libtransmission::api_compat::Style::Tr4);
            crate::api_compat::convert(&mut response, crate::api_compat::Style::Tr4);
//|         }
        }
//|         data->callback(data->session, std::move(response));
        (data.callback)(data.session, response);
//|     }
//|     else // notification
//|     {
    } else {
//|         data->callback(data->session, {});
        // notification
        (data.callback)(data.session, tr_variant::default());
//|     }
    }
//|
//|     delete data;
    // [no-equivalent: delete; the Box taken at the top of this function is dropped at scope end]
//| }
}
//|
//| // ---
//|
// [deviation: rpcimpl.503] BUG-19 (A05-B3, X-DEBUG-ASSERTS): upstream narrows every numeric RPC argument with a cast
// (`static_cast<uint16_t>`, `size_t`, `tr_priority_t`, ...). Here an out-of-range value is an INVALID_PARAMS error that
// names the key, and nothing is applied.
fn arg_out_of_range(key: tr_quark, val: i64) -> ErrorInfo {
    let mut msg = tr_quark_get_string_view(key).to_vec();
    msg.extend_from_slice(format!(": value {val} is out of range").as_bytes());
    (Error::INVALID_PARAMS, msg)
}

// `T::try_from(val)`, or the INVALID_PARAMS error naming `key`.
fn arg_in_range<T: TryFrom<i64>>(val: i64, key: tr_quark) -> Result<T, ErrorInfo> {
    T::try_from(val).map_err(|_| arg_out_of_range(key, val))
}

// tr_isPriority: LOW (-1), NORMAL (0) or HIGH (1)
fn arg_priority(val: i64, key: tr_quark) -> Result<tr_priority_t, ErrorInfo> {
    match i8::try_from(val) {
        Ok(p) if tr_isPriority(tr_priority_t(p)) => Ok(tr_priority_t(p)),
        _ => Err(arg_out_of_range(key, val)),
    }
}

// idle-limit and ratio-limit modes: 0 (global), 1 (single) or 2 (unlimited)
fn arg_mode(val: i64, key: tr_quark) -> Result<u8, ErrorInfo> {
    match u8::try_from(val) {
        Ok(m) if m <= 2 => Ok(m),
        _ => Err(arg_out_of_range(key, val)),
    }
}

// a strictly positive i32 (the setters assert `> 0`)
fn arg_positive_i32(val: i64, key: tr_quark) -> Result<i32, ErrorInfo> {
    match i32::try_from(val) {
        Ok(v) if v > 0 => Ok(v),
        _ => Err(arg_out_of_range(key, val)),
    }
}

// Stores the error of a failed argument in `err` and returns None; the caller skips the setter.
fn arg_or_err<T>(res: Result<T, ErrorInfo>, err: &mut ErrorInfo) -> Option<T> {
    match res {
        Ok(v) => Some(v),
        Err(e) => {
            *err = e;
            None
        }
    }
}

// BUG-13: `torrent_mut`/`torrent_ref` turn a torrent pointer handed out by `getTorrents` or a session lookup into the reference the torrent C-API takes.
// The request handlers run on the session thread, which owns the torrents; each reference lives for one call and none is held across the
// `rpcNotify`/`emit_pending_signals` calls that take the raw pointer.
use crate::torrent::{torrent_from_ptr as torrent_ref, torrent_from_ptr_mut as torrent_mut};

//| [[nodiscard]] auto getTorrents(tr_session* session, tr_variant::Map const& args)
//| {
fn getTorrents(session: *mut tr_session, args: &tr_variant__Map) -> Vec<*mut tr_torrent> {
//|     auto torrents_vec = std::vector<tr_torrent*>{};
    let mut torrents_vec: Vec<*mut tr_torrent> = Vec::new();
//|
//|     auto& torrents = session->torrents();
    // SAFETY: session is the live session passed by the caller; no other borrow of it is live here (as upstream)
    let torrents = unsafe { (*session).torrents() };
//|     torrents_vec.reserve(std::size(torrents));
    torrents_vec.reserve(torrents.size());
//|     auto const add_torrent_from_var = [&torrents, &torrents_vec](tr_variant const& var)
//|     {
    let mut add_torrent_from_var = |var: &tr_variant| {
//|         tr_torrent* tor = nullptr;
        let mut tor: *mut tr_torrent = std::ptr::null_mut();
//|
//|         if (auto const val = var.value_if<int64_t>())
//|         {
        if let Some(val) = var.value_if__2::<i64>() {
//|             tor = torrents.get(*val);
            // [deviation: rpcimpl.503] an id outside the i32 range matches no torrent (upstream wraps it onto a real id)
            if let Ok(id) = tr_torrent_id_t::try_from(val) {
                tor = torrents.get(id);
            }
//|         }
        }
//|
//|         if (auto const val = var.value_if<std::string_view>())
//|         {
        if let Some(val) = var.value_if__2::<&[u8]>() {
//|             if (*val == tr_quark_get_string_view(TR_KEY_recently_active))
//|             {
            if val == tr_quark_get_string_view(TR_KEY_recently_active) {
//|                 auto const cutoff = tr_time() - RecentlyActiveSeconds;
                let cutoff = tr_time() - RecentlyActiveSeconds;
//|                 auto const recent = torrents.get_matching([cutoff](auto* walk) { return walk->has_changed_since(cutoff); });
                // SAFETY: get_matching passes the live torrents of the session
                let recent = torrents.get_matching(Box::new(move |walk: *const tr_torrent| unsafe { (*walk).has_changed_since(cutoff) }));
//|                 std::copy(std::begin(recent), std::end(recent), std::back_inserter(torrents_vec));
                torrents_vec.extend(recent);
//|             }
//|             else
//|             {
            } else {
//|                 tor = torrents.get(*val);
                tor = torrents.get__4(val);
//|             }
            }
//|         }
        }
//|
//|         if (tor != nullptr)
//|         {
        if !tor.is_null() {
//|             torrents_vec.push_back(tor);
            torrents_vec.push(tor);
//|         }
        }
//|     };
    };
//|
//|     if (auto const ids_iter = args.find(TR_KEY_ids); ids_iter != std::end(args))
//|     {
    let ids_iter = args.find__2(TR_KEY_ids);
    if ids_iter != args.end__2() {
//|         auto const& ids_var = ids_iter->second;
        let ids_var = &args.entry_at(ids_iter).1;
//|
//|         if (auto const* ids_vec = ids_var.get_if<tr_variant::Vector>(); ids_vec != nullptr)
//|         {
        if let Some(ids_vec) = ids_var.get_if__2::<tr_variant__Vector>() {
//|             std::for_each(std::begin(*ids_vec), std::end(*ids_vec), add_torrent_from_var);
            ids_vec.iter().for_each(&mut add_torrent_from_var);
//|         }
//|         else
//|         {
        } else {
//|             add_torrent_from_var(ids_var);
            add_torrent_from_var(ids_var);
//|         }
        }
//|     }
//|     else // all of them
//|     {
    } else {
//|         torrents_vec = torrents.get_all();
        // all of them
        torrents_vec = torrents.get_all();
//|     }
    }
//|
//|     return torrents_vec;
    torrents_vec
//| }
}
//|
//| void notifyBatchQueueChange(tr_session* session, std::vector<tr_torrent*> const& torrents)
//| {
fn notifyBatchQueueChange(session: *mut tr_session, torrents: &Vec<*mut tr_torrent>) {
//|     for (auto* tor : torrents)
//|     {
    for tor in torrents.iter().copied() {
//|         session->rpcNotify(TR_RPC_TORRENT_CHANGED, tor);
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
//|     }
    }
//|
//|     session->rpcNotify(TR_RPC_SESSION_QUEUE_POSITIONS_CHANGED);
    // SAFETY: as above
    unsafe { tr_session::rpcNotify(session, TR_RPC_SESSION_QUEUE_POSITIONS_CHANGED, std::ptr::null_mut()) };
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> queueMoveTop(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn queueMoveTop(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const torrents = getTorrents(session, args_in);
    let torrents = getTorrents(session, args_in);
//|     tr_torrentsQueueMoveTop(std::data(torrents), std::size(torrents));
    tr_torrentsQueueMoveTop(&torrents);
//|     notifyBatchQueueChange(session, torrents);
    notifyBatchQueueChange(session, &torrents);
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> queueMoveUp(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn queueMoveUp(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const torrents = getTorrents(session, args_in);
    let torrents = getTorrents(session, args_in);
//|     tr_torrentsQueueMoveUp(std::data(torrents), std::size(torrents));
    tr_torrentsQueueMoveUp(&torrents);
//|     notifyBatchQueueChange(session, torrents);
    notifyBatchQueueChange(session, &torrents);
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> queueMoveDown(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn queueMoveDown(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const torrents = getTorrents(session, args_in);
    let torrents = getTorrents(session, args_in);
//|     tr_torrentsQueueMoveDown(std::data(torrents), std::size(torrents));
    tr_torrentsQueueMoveDown(&torrents);
//|     notifyBatchQueueChange(session, torrents);
    notifyBatchQueueChange(session, &torrents);
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> queueMoveBottom(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn queueMoveBottom(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const torrents = getTorrents(session, args_in);
    let torrents = getTorrents(session, args_in);
//|     tr_torrentsQueueMoveBottom(std::data(torrents), std::size(torrents));
    tr_torrentsQueueMoveBottom(&torrents);
//|     notifyBatchQueueChange(session, torrents);
    notifyBatchQueueChange(session, &torrents);
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentStart(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentStart(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto torrents = getTorrents(session, args_in);
    let mut torrents = getTorrents(session, args_in);
//|     std::sort(std::begin(torrents), std::end(torrents), tr_torrent::CompareQueuePosition);
    torrents.sort_unstable_by(|a, b| {
        if tr_torrent::CompareQueuePosition.operator_call(*a, *b) { std::cmp::Ordering::Less }
        else if tr_torrent::CompareQueuePosition.operator_call(*b, *a) { std::cmp::Ordering::Greater }
        else { std::cmp::Ordering::Equal }
    });
//|     for (auto* tor : torrents)
//|     {
    for tor in torrents.iter().copied() {
//|         if (!tor->is_running())
//|         {
        // SAFETY: tor is a live torrent of the session (from getTorrents)
        if !unsafe { (*tor).is_running() } {
//|             tr_torrentStart(tor);
            tr_torrentStart(torrent_mut(tor));
//|             session->rpcNotify(TR_RPC_TORRENT_STARTED, tor);
            // SAFETY: as above; the notification receives the pointer only
            unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_STARTED, tor) };
//|         }
        }
//|     }
    }
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentStartNow(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentStartNow(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto torrents = getTorrents(session, args_in);
    let mut torrents = getTorrents(session, args_in);
//|     std::sort(std::begin(torrents), std::end(torrents), tr_torrent::CompareQueuePosition);
    torrents.sort_unstable_by(|a, b| {
        if tr_torrent::CompareQueuePosition.operator_call(*a, *b) { std::cmp::Ordering::Less }
        else if tr_torrent::CompareQueuePosition.operator_call(*b, *a) { std::cmp::Ordering::Greater }
        else { std::cmp::Ordering::Equal }
    });
//|     for (auto* tor : torrents)
//|     {
    for tor in torrents.iter().copied() {
//|         if (!tor->is_running())
//|         {
        // SAFETY: tor is a live torrent of the session (from getTorrents)
        if !unsafe { (*tor).is_running() } {
//|             tr_torrentStartNow(tor);
            tr_torrentStartNow(torrent_mut(tor));
//|             session->rpcNotify(TR_RPC_TORRENT_STARTED, tor);
            // SAFETY: as above; the notification receives the pointer only
            unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_STARTED, tor) };
//|         }
        }
//|     }
    }
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentStop(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentStop(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     for (auto* tor : getTorrents(session, args_in))
//|     {
    for tor in getTorrents(session, args_in) {
//|         if (tor->activity() != TR_STATUS_STOPPED)
//|         {
        // SAFETY: tor is a live torrent of the session (from getTorrents)
        if unsafe { (*tor).activity() } != TR_STATUS_STOPPED {
//|             tor->stop_soon();
            // SAFETY: as above; the temporary &mut ends with the statement
            unsafe { (*tor).stop_soon() };
//|             session->rpcNotify(TR_RPC_TORRENT_STOPPED, tor);
            // SAFETY: as above; the notification receives the pointer only
            unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_STOPPED, tor) };
//|         }
        }
//|     }
    }
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentRemove(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentRemove(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const delete_flag = args_in.value_if<bool>(TR_KEY_delete_local_data).value_or(false);
    let delete_flag = args_in.value_if::<bool>(TR_KEY_delete_local_data).unwrap_or(false);
//|     auto const type = delete_flag ? TR_RPC_TORRENT_TRASHING : TR_RPC_TORRENT_REMOVING;
    let r#type = if delete_flag { TR_RPC_TORRENT_TRASHING } else { TR_RPC_TORRENT_REMOVING };
//|
//|     for (auto* tor : getTorrents(session, args_in))
//|     {
    for tor in getTorrents(session, args_in) {
//|         if (auto const status = session->rpcNotify(type, tor); (status & TR_RPC_NOREMOVE) == 0)
//|         {
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
        let status = unsafe { tr_session::rpcNotify(session, r#type, tor) };
        if (status.0 & TR_RPC_NOREMOVE.0) == 0 {
//|             tr_torrentRemove(tor, delete_flag, nullptr, nullptr);
            tr_torrentRemove(torrent_mut(tor), delete_flag, None, std::ptr::null_mut());
//|         }
        }
//|     }
    }
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentReannounce(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentReannounce(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     for (auto* tor : getTorrents(session, args_in))
//|     {
    for tor in getTorrents(session, args_in) {
//|         if (tr_torrentCanManualUpdate(tor))
//|         {
        if tr_torrentCanManualUpdate(torrent_ref(tor)) {
//|             tr_torrentManualUpdate(tor);
            tr_torrentManualUpdate(torrent_mut(tor));
//|             session->rpcNotify(TR_RPC_TORRENT_CHANGED, tor);
            // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
            unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
//|         }
        }
//|     }
    }
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentVerify(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentVerify(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     for (auto* tor : getTorrents(session, args_in))
//|     {
    for tor in getTorrents(session, args_in) {
//|         tr_torrentVerify(tor);
        tr_torrentVerify(torrent_mut(tor));
//|         session->rpcNotify(TR_RPC_TORRENT_CHANGED, tor);
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
//|     }
    }
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| // ---
//|
//| namespace make_torrent_field_helpers
//| {
mod make_torrent_field_helpers {
    use super::*;
//| [[nodiscard]] auto make_file_wanted_vec(tr_torrent const& tor)
//| {
pub fn make_file_wanted_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_files = tor.file_count();
let n_files = tor.file_count();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_files);
vec.reserve(n_files);
//|     for (tr_file_index_t idx = 0U; idx != n_files; ++idx)
//|     {
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
//|         vec.emplace_back(tr_torrentFile(&tor, idx).wanted);
vec.push(tr_variant::new__2(tr_torrentFile(tor, idx).wanted));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_labels_vec(tr_torrent const& tor)
//| {
pub fn make_labels_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const& labels = tor.labels();
let labels = tor.labels();
//|     auto const n_labels = std::size(labels);
let n_labels = labels.len();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_labels);
vec.reserve(n_labels);
//|     for (auto const& label : labels)
//|     {
for label in labels.iter() {
//|         vec.emplace_back(tr_variant::unmanaged_string(label.sv()));
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
vec.push(tr_variant::new__2(label.sv()));
//|     }
}
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_file_priorities_vec(tr_torrent const& tor)
//| {
pub fn make_file_priorities_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_files = tor.file_count();
let n_files = tor.file_count();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_files);
vec.reserve(n_files);
//|     for (tr_file_index_t idx = 0U; idx != n_files; ++idx)
//|     {
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
//|         vec.emplace_back(tr_torrentFile(&tor, idx).priority);
vec.push(tr_variant::new__2(tr_torrentFile(tor, idx).priority));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_file_stats_vec(tr_torrent const& tor)
//| {
pub fn make_file_stats_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_files = tor.file_count();
let n_files = tor.file_count();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_files);
vec.reserve(n_files);
//|     for (tr_file_index_t idx = 0U; idx != n_files; ++idx)
//|     {
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
//|         auto const file = tr_torrentFile(&tor, idx);
let file = tr_torrentFile(tor, idx);
//|         auto stats_map = tr_variant::Map{ 3U };
let mut stats_map = tr_variant__Map::new__2(3);
//|         stats_map.try_emplace(TR_KEY_bytes_completed, file.have);
stats_map.try_emplace(TR_KEY_bytes_completed, file.have);
//|         stats_map.try_emplace(TR_KEY_priority, file.priority);
stats_map.try_emplace(TR_KEY_priority, file.priority);
//|         stats_map.try_emplace(TR_KEY_wanted, file.wanted);
stats_map.try_emplace(TR_KEY_wanted, file.wanted);
//|         vec.emplace_back(std::move(stats_map));
vec.push(tr_variant::new__2(stats_map));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_bytes_completed_vec(tr_torrent const& tor)
//| {
pub fn make_bytes_completed_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_files = tor.file_count();
let n_files = tor.file_count();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_files);
vec.reserve(n_files);
//|     tr_logAddDebug("Running bytes completed");
tr_logAddDebug!(b"Running bytes completed".to_vec());
//|     for (tr_file_index_t idx = 0U; idx != n_files; ++idx)
//|     {
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
//|         vec.emplace_back(tr_torrentFile(&tor, idx).have);
vec.push(tr_variant::new__2(tr_torrentFile(tor, idx).have));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_file_vec(tr_torrent const& tor)
//| {
pub fn make_file_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_files = tor.file_count();
let n_files = tor.file_count();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_files);
vec.reserve(n_files);
//|     for (tr_file_index_t idx = 0U; idx != n_files; ++idx)
//|     {
{ let mut idx: tr_file_index_t = 0; while idx != n_files {
//|         auto const file = tr_torrentFile(&tor, idx);
let file = tr_torrentFile(tor, idx);
//|         auto file_map = tr_variant::Map{ 5U };
let mut file_map = tr_variant__Map::new__2(5);
//|         file_map.try_emplace(TR_KEY_begin_piece, file.beginPiece);
file_map.try_emplace(TR_KEY_begin_piece, file.beginPiece);
//|         file_map.try_emplace(TR_KEY_bytes_completed, file.have);
file_map.try_emplace(TR_KEY_bytes_completed, file.have);
//|         file_map.try_emplace(TR_KEY_end_piece, file.endPiece);
file_map.try_emplace(TR_KEY_end_piece, file.endPiece);
//|         file_map.try_emplace(TR_KEY_length, file.length);
file_map.try_emplace(TR_KEY_length, file.length);
//|         file_map.try_emplace(TR_KEY_name, file.name);
file_map.try_emplace(TR_KEY_name, file.name);
//|         vec.emplace_back(std::move(file_map));
vec.push(tr_variant::new__2(file_map));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_webseed_vec(tr_torrent const& tor)
//| {
pub fn make_webseed_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_webseeds = tor.webseed_count();
let n_webseeds = tor.webseed_count();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     for (size_t idx = 0U; idx != n_webseeds; ++idx)
//|     {
{ let mut idx: usize = 0; while idx != n_webseeds {
//|         vec.emplace_back(tor.webseed(idx));
vec.push(tr_variant::new__2(tor.webseed(idx).clone()));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_tracker_vec(tr_torrent const& tor)
//| {
pub fn make_tracker_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const& trackers = tor.announce_list();
let trackers = tor.announce_list();
//|     auto const n_trackers = std::size(trackers);
let n_trackers = trackers.size();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_trackers);
vec.reserve(n_trackers);
//|     for (auto const& tracker : trackers)
//|     {
for tracker in trackers.iter() {
//|         auto tracker_map = tr_variant::Map{ 5U };
let mut tracker_map = tr_variant__Map::new__2(5);
//|         tracker_map.try_emplace(TR_KEY_announce, tr_variant::unmanaged_string(tracker.announce.sv()));
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
tracker_map.try_emplace(TR_KEY_announce, tr_variant::new__2(tracker.announce.sv()));
//|         tracker_map.try_emplace(TR_KEY_id, tracker.id);
tracker_map.try_emplace(TR_KEY_id, tracker.id);
//|         tracker_map.try_emplace(TR_KEY_scrape, tr_variant::unmanaged_string(tracker.scrape.sv()));
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
tracker_map.try_emplace(TR_KEY_scrape, tr_variant::new__2(tracker.scrape.sv()));
//|         tracker_map.try_emplace(TR_KEY_sitename, tr_variant::unmanaged_string(tracker.announce_parsed.sitename));
// [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
// SAFETY: sitename points into the parsed URL owned by the announce list, which lives across this call
tracker_map.try_emplace(TR_KEY_sitename, tr_variant::new__2(unsafe { &*tracker.announce_parsed.sitename }));
//|         tracker_map.try_emplace(TR_KEY_tier, tracker.tier);
tracker_map.try_emplace(TR_KEY_tier, tracker.tier);
//|         vec.emplace_back(std::move(tracker_map));
vec.push(tr_variant::new__2(tracker_map));
//|     }
}
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
impl tr_variant__Val for tr_tracker_state {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//| [[nodiscard]] auto make_tracker_stats_vec(tr_torrent const& tor)
//| {
pub fn make_tracker_stats_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_trackers = tr_torrentTrackerCount(&tor);
let n_trackers = tr_torrentTrackerCount(tor);
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_trackers);
vec.reserve(n_trackers);
//|     for (size_t idx = 0U; idx != n_trackers; ++idx)
//|     {
{ let mut idx: usize = 0; while idx != n_trackers {
//|         auto const tracker = tr_torrentTracker(&tor, idx);
let tracker = tr_torrentTracker(tor, idx);
//|         auto stats_map = tr_variant::Map{ 28U };
let mut stats_map = tr_variant__Map::new__2(28);
//|         stats_map.try_emplace(TR_KEY_announce, tracker.announce);
stats_map.try_emplace(TR_KEY_announce, tracker.announce);
//|         stats_map.try_emplace(TR_KEY_announce_state, tracker.announceState);
stats_map.try_emplace(TR_KEY_announce_state, tracker.announceState);
//|         stats_map.try_emplace(TR_KEY_download_count, tracker.downloadCount);
stats_map.try_emplace(TR_KEY_download_count, tracker.downloadCount);
//|         stats_map.try_emplace(TR_KEY_downloader_count, tracker.downloader_count);
stats_map.try_emplace(TR_KEY_downloader_count, tracker.downloader_count);
//|         stats_map.try_emplace(TR_KEY_has_announced, tracker.hasAnnounced);
stats_map.try_emplace(TR_KEY_has_announced, tracker.hasAnnounced);
//|         stats_map.try_emplace(TR_KEY_has_scraped, tracker.hasScraped);
stats_map.try_emplace(TR_KEY_has_scraped, tracker.hasScraped);
//|         stats_map.try_emplace(TR_KEY_host, tracker.host_and_port);
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_host, tracker.host_and_port.as_ptr() as *const std::ffi::c_char);
//|         stats_map.try_emplace(TR_KEY_id, tracker.id);
stats_map.try_emplace(TR_KEY_id, tracker.id);
//|         stats_map.try_emplace(TR_KEY_is_backup, tracker.isBackup);
stats_map.try_emplace(TR_KEY_is_backup, tracker.isBackup);
//|         stats_map.try_emplace(TR_KEY_last_announce_peer_count, tracker.lastAnnouncePeerCount);
stats_map.try_emplace(TR_KEY_last_announce_peer_count, tracker.lastAnnouncePeerCount);
//|         stats_map.try_emplace(TR_KEY_last_announce_result, tracker.lastAnnounceResult);
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_last_announce_result, tracker.lastAnnounceResult.as_ptr() as *const std::ffi::c_char);
//|         stats_map.try_emplace(TR_KEY_last_announce_start_time, tracker.lastAnnounceStartTime);
stats_map.try_emplace(TR_KEY_last_announce_start_time, tracker.lastAnnounceStartTime);
//|         stats_map.try_emplace(TR_KEY_last_announce_succeeded, tracker.lastAnnounceSucceeded);
stats_map.try_emplace(TR_KEY_last_announce_succeeded, tracker.lastAnnounceSucceeded);
//|         stats_map.try_emplace(TR_KEY_last_announce_time, tracker.lastAnnounceTime);
stats_map.try_emplace(TR_KEY_last_announce_time, tracker.lastAnnounceTime);
//|         stats_map.try_emplace(TR_KEY_last_announce_timed_out, tracker.lastAnnounceTimedOut);
stats_map.try_emplace(TR_KEY_last_announce_timed_out, tracker.lastAnnounceTimedOut);
//|         stats_map.try_emplace(TR_KEY_last_scrape_result, tracker.lastScrapeResult);
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_last_scrape_result, tracker.lastScrapeResult.as_ptr() as *const std::ffi::c_char);
//|         stats_map.try_emplace(TR_KEY_last_scrape_start_time, tracker.lastScrapeStartTime);
stats_map.try_emplace(TR_KEY_last_scrape_start_time, tracker.lastScrapeStartTime);
//|         stats_map.try_emplace(TR_KEY_last_scrape_succeeded, tracker.lastScrapeSucceeded);
stats_map.try_emplace(TR_KEY_last_scrape_succeeded, tracker.lastScrapeSucceeded);
//|         stats_map.try_emplace(TR_KEY_last_scrape_time, tracker.lastScrapeTime);
stats_map.try_emplace(TR_KEY_last_scrape_time, tracker.lastScrapeTime);
//|         stats_map.try_emplace(TR_KEY_last_scrape_timed_out, tracker.lastScrapeTimedOut);
stats_map.try_emplace(TR_KEY_last_scrape_timed_out, tracker.lastScrapeTimedOut);
//|         stats_map.try_emplace(TR_KEY_leecher_count, tracker.leecherCount);
stats_map.try_emplace(TR_KEY_leecher_count, tracker.leecherCount);
//|         stats_map.try_emplace(TR_KEY_next_announce_time, tracker.nextAnnounceTime);
stats_map.try_emplace(TR_KEY_next_announce_time, tracker.nextAnnounceTime);
//|         stats_map.try_emplace(TR_KEY_next_scrape_time, tracker.nextScrapeTime);
stats_map.try_emplace(TR_KEY_next_scrape_time, tracker.nextScrapeTime);
//|         stats_map.try_emplace(TR_KEY_scrape, tracker.scrape);
stats_map.try_emplace(TR_KEY_scrape, tracker.scrape);
//|         stats_map.try_emplace(TR_KEY_scrape_state, tracker.scrapeState);
stats_map.try_emplace(TR_KEY_scrape_state, tracker.scrapeState);
//|         stats_map.try_emplace(TR_KEY_seeder_count, tracker.seederCount);
stats_map.try_emplace(TR_KEY_seeder_count, tracker.seederCount);
//|         stats_map.try_emplace(TR_KEY_sitename, tracker.sitename);
// [deviation: rpcimpl.151]
stats_map.try_emplace(TR_KEY_sitename, tracker.sitename.as_ptr() as *const std::ffi::c_char);
//|         stats_map.try_emplace(TR_KEY_tier, tracker.tier);
stats_map.try_emplace(TR_KEY_tier, tracker.tier);
//|         vec.emplace_back(std::move(stats_map));
vec.push(tr_variant::new__2(stats_map));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_peer_vec(tr_torrent const& tor)
//| {
pub fn make_peer_vec(tor: &tr_torrent) -> tr_variant {
//|     auto n_peers = size_t{};
//|     auto* const peers = tr_torrentPeers(&tor, &n_peers);
let peers = tr_torrentPeers(tor);
// BUG-13: `n_peers` is the length of the returned slice.
let n_peers: usize = peers.len();
//|     auto peers_vec = tr_variant::Vector{};
let mut peers_vec: tr_variant__Vector = Vec::new();
//|     peers_vec.reserve(n_peers);
peers_vec.reserve(n_peers);
//|     for (size_t idx = 0U; idx != n_peers; ++idx)
//|     {
{ let mut idx: usize = 0; while idx != n_peers {
//|         auto const& peer = peers[idx];
let peer = &peers[idx];

//|         auto peer_map = tr_variant::Map{ 19U };
let mut peer_map = tr_variant__Map::new__2(19);
//|         peer_map.try_emplace(TR_KEY_address, peer.addr);
// [deviation: rpcimpl.151]
peer_map.try_emplace(TR_KEY_address, peer.addr.as_ptr() as *const std::ffi::c_char);
//|         peer_map.try_emplace(TR_KEY_client_is_choked, peer.clientIsChoked);
peer_map.try_emplace(TR_KEY_client_is_choked, peer.clientIsChoked);
//|         peer_map.try_emplace(TR_KEY_client_is_interested, peer.clientIsInterested);
peer_map.try_emplace(TR_KEY_client_is_interested, peer.clientIsInterested);
//|         peer_map.try_emplace(TR_KEY_client_name, peer.client);
peer_map.try_emplace(TR_KEY_client_name, peer.client);
//|         peer_map.try_emplace(TR_KEY_peer_id, tr_base64_encode(std::string_view{ peer.peer_id.data(), peer.peer_id.size() }));
peer_map.try_emplace(TR_KEY_peer_id, tr_base64_encode(&peer.peer_id));
//|         peer_map.try_emplace(TR_KEY_flag_str, peer.flagStr);
// [deviation: rpcimpl.151]
peer_map.try_emplace(TR_KEY_flag_str, peer.flagStr.as_ptr() as *const std::ffi::c_char);
//|         peer_map.try_emplace(TR_KEY_is_downloading_from, peer.isDownloadingFrom);
peer_map.try_emplace(TR_KEY_is_downloading_from, peer.isDownloadingFrom);
//|         peer_map.try_emplace(TR_KEY_is_encrypted, peer.isEncrypted);
peer_map.try_emplace(TR_KEY_is_encrypted, peer.isEncrypted);
//|         peer_map.try_emplace(TR_KEY_is_incoming, peer.isIncoming);
peer_map.try_emplace(TR_KEY_is_incoming, peer.isIncoming);
//|         peer_map.try_emplace(TR_KEY_is_utp, peer.isUTP);
peer_map.try_emplace(TR_KEY_is_utp, peer.isUTP);
//|         peer_map.try_emplace(TR_KEY_is_uploading_to, peer.isUploadingTo);
peer_map.try_emplace(TR_KEY_is_uploading_to, peer.isUploadingTo);
//|         peer_map.try_emplace(TR_KEY_peer_is_choked, peer.peerIsChoked);
peer_map.try_emplace(TR_KEY_peer_is_choked, peer.peerIsChoked);
//|         peer_map.try_emplace(TR_KEY_peer_is_interested, peer.peerIsInterested);
peer_map.try_emplace(TR_KEY_peer_is_interested, peer.peerIsInterested);
//|         peer_map.try_emplace(TR_KEY_port, peer.port);
peer_map.try_emplace(TR_KEY_port, peer.port);
//|         peer_map.try_emplace(TR_KEY_progress, peer.progress);
// [deviation: rpcimpl.150]
peer_map.try_emplace(TR_KEY_progress, peer.progress as f64);
//|         peer_map.try_emplace(TR_KEY_rate_to_client, Speed{ peer.rateToClient_KBps, Speed::Units::KByps }.base_quantity());
peer_map.try_emplace(TR_KEY_rate_to_client, Speed::new__3(peer.rateToClient_KBps, SpeedUnits::KByps).base_quantity());
//|         peer_map.try_emplace(TR_KEY_rate_to_peer, Speed{ peer.rateToPeer_KBps, Speed::Units::KByps }.base_quantity());
peer_map.try_emplace(TR_KEY_rate_to_peer, Speed::new__3(peer.rateToPeer_KBps, SpeedUnits::KByps).base_quantity());
//|         peer_map.try_emplace(TR_KEY_bytes_to_peer, peer.bytes_to_peer);
peer_map.try_emplace(TR_KEY_bytes_to_peer, peer.bytes_to_peer);
//|         peer_map.try_emplace(TR_KEY_bytes_to_client, peer.bytes_to_client);
peer_map.try_emplace(TR_KEY_bytes_to_client, peer.bytes_to_client);
//|         peers_vec.emplace_back(std::move(peer_map));
peers_vec.push(tr_variant::new__2(peer_map));
//|     }
idx += 1; } }
//|     tr_torrentPeersFree(peers, n_peers);
tr_torrentPeersFree(peers);
//|     return tr_variant{ std::move(peers_vec) };
return tr_variant::new__2(peers_vec);
//| }
}
//|
//| [[nodiscard]] auto make_peer_counts_map(tr_stat const& st)
//| {
pub fn make_peer_counts_map(st: &tr_stat) -> tr_variant {
//|     auto const& from = st.peersFrom;
let from = &st.peersFrom;
//|     auto peer_counts_map = tr_variant::Map{ 7U };
let mut peer_counts_map = tr_variant__Map::new__2(7);
//|     peer_counts_map.try_emplace(TR_KEY_from_cache, from[TR_PEER_FROM_RESUME]);
peer_counts_map.try_emplace(TR_KEY_from_cache, from[TR_PEER_FROM_RESUME.0 as usize]);
//|     peer_counts_map.try_emplace(TR_KEY_from_dht, from[TR_PEER_FROM_DHT]);
peer_counts_map.try_emplace(TR_KEY_from_dht, from[TR_PEER_FROM_DHT.0 as usize]);
//|     peer_counts_map.try_emplace(TR_KEY_from_incoming, from[TR_PEER_FROM_INCOMING]);
peer_counts_map.try_emplace(TR_KEY_from_incoming, from[TR_PEER_FROM_INCOMING.0 as usize]);
//|     peer_counts_map.try_emplace(TR_KEY_from_lpd, from[TR_PEER_FROM_LPD]);
peer_counts_map.try_emplace(TR_KEY_from_lpd, from[TR_PEER_FROM_LPD.0 as usize]);
//|     peer_counts_map.try_emplace(TR_KEY_from_ltep, from[TR_PEER_FROM_LTEP]);
peer_counts_map.try_emplace(TR_KEY_from_ltep, from[TR_PEER_FROM_LTEP.0 as usize]);
//|     peer_counts_map.try_emplace(TR_KEY_from_pex, from[TR_PEER_FROM_PEX]);
peer_counts_map.try_emplace(TR_KEY_from_pex, from[TR_PEER_FROM_PEX.0 as usize]);
//|     peer_counts_map.try_emplace(TR_KEY_from_tracker, from[TR_PEER_FROM_TRACKER]);
peer_counts_map.try_emplace(TR_KEY_from_tracker, from[TR_PEER_FROM_TRACKER.0 as usize]);
//|     return tr_variant{ std::move(peer_counts_map) };
return tr_variant::new__2(peer_counts_map);
//| }
}
//|
//| [[nodiscard]] auto make_piece_availability_vec(tr_torrent const& tor)
//| {
pub fn make_piece_availability_vec(tor: &tr_torrent) -> tr_variant {
//|     auto const n_pieces = tor.piece_count();
let n_pieces = tor.piece_count();
//|     auto vec = tr_variant::Vector{};
let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(n_pieces);
vec.reserve(n_pieces as usize);
//|     for (tr_piece_index_t idx = 0U; idx != n_pieces; ++idx)
//|     {
{ let mut idx: tr_piece_index_t = 0; while idx != n_pieces {
//|         vec.emplace_back(tr_peerMgrPieceAvailability(&tor, idx));
vec.push(tr_variant::new__2(tr_peerMgrPieceAvailability(tor, idx)));
//|     }
idx += 1; } }
//|     return tr_variant{ std::move(vec) };
return tr_variant::new__2(vec);
//| }
}
//|
//| [[nodiscard]] auto make_piece_bitfield(tr_torrent const& tor)
//| {
pub fn make_piece_bitfield(tor: &tr_torrent) -> tr_variant {
//|     if (tor.has_metainfo())
//|     {
if tor.has_metainfo() {
//|         auto const bytes = tor.create_piece_bitfield();
let bytes = tor.create_piece_bitfield();
//|         return tr_variant{ tr_base64_encode({ reinterpret_cast<char const*>(std::data(bytes)), std::size(bytes) }) };
return tr_variant::new__2(tr_base64_encode(&bytes));
//|     }
}
//|
//|     return tr_variant::unmanaged_string(""sv);
return tr_variant::unmanaged_string(b"");
//| }
}
//| } // namespace make_torrent_field_helpers
}
//|
//| [[nodiscard]] auto constexpr isSupportedTorrentGetField(tr_quark key)
//| {
fn isSupportedTorrentGetField(key: tr_quark) -> bool {
//|     switch (key)
//|     {
match key {
//|     case TR_KEY_activity_date:
//|     case TR_KEY_added_date:
//|     case TR_KEY_availability:
//|     case TR_KEY_bandwidth_priority:
//|     case TR_KEY_bytes_completed:
//|     case TR_KEY_comment:
//|     case TR_KEY_corrupt_ever:
//|     case TR_KEY_creator:
//|     case TR_KEY_date_created:
//|     case TR_KEY_desired_available:
//|     case TR_KEY_done_date:
//|     case TR_KEY_download_dir:
//|     case TR_KEY_download_limit:
//|     case TR_KEY_download_limited:
//|     case TR_KEY_downloaded_ever:
//|     case TR_KEY_edit_date:
//|     case TR_KEY_error:
//|     case TR_KEY_error_string:
//|     case TR_KEY_eta:
//|     case TR_KEY_eta_idle:
//|     case TR_KEY_file_count:
//|     case TR_KEY_file_stats:
//|     case TR_KEY_files:
//|     case TR_KEY_group:
//|     case TR_KEY_hash_string:
//|     case TR_KEY_have_unchecked:
//|     case TR_KEY_have_valid:
//|     case TR_KEY_honors_session_limits:
//|     case TR_KEY_id:
//|     case TR_KEY_is_finished:
//|     case TR_KEY_is_private:
//|     case TR_KEY_is_stalled:
//|     case TR_KEY_labels:
//|     case TR_KEY_left_until_done:
//|     case TR_KEY_magnet_link:
//|     case TR_KEY_manual_announce_time:
//|     case TR_KEY_max_connected_peers:
//|     case TR_KEY_metadata_percent_complete:
//|     case TR_KEY_name:
//|     case TR_KEY_peer_limit:
//|     case TR_KEY_peers:
//|     case TR_KEY_peers_connected:
//|     case TR_KEY_peers_from:
//|     case TR_KEY_peers_getting_from_us:
//|     case TR_KEY_peers_sending_to_us:
//|     case TR_KEY_percent_complete:
//|     case TR_KEY_percent_done:
//|     case TR_KEY_piece_count:
//|     case TR_KEY_piece_size:
//|     case TR_KEY_pieces:
//|     case TR_KEY_primary_mime_type:
//|     case TR_KEY_priorities:
//|     case TR_KEY_queue_position:
//|     case TR_KEY_rate_download:
//|     case TR_KEY_rate_upload:
//|     case TR_KEY_recheck_progress:
//|     case TR_KEY_seconds_downloading:
//|     case TR_KEY_seconds_seeding:
//|     case TR_KEY_seed_idle_limit:
//|     case TR_KEY_seed_idle_mode:
//|     case TR_KEY_seed_ratio_limit:
//|     case TR_KEY_seed_ratio_mode:
//|     case TR_KEY_sequential_download:
//|     case TR_KEY_sequential_download_from_piece:
//|     case TR_KEY_size_when_done:
//|     case TR_KEY_source:
//|     case TR_KEY_start_date:
//|     case TR_KEY_status:
//|     case TR_KEY_torrent_file:
//|     case TR_KEY_total_size:
//|     case TR_KEY_tracker_list:
//|     case TR_KEY_tracker_stats:
//|     case TR_KEY_trackers:
//|     case TR_KEY_upload_limit:
//|     case TR_KEY_upload_limited:
//|     case TR_KEY_upload_ratio:
//|     case TR_KEY_uploaded_ever:
//|     case TR_KEY_wanted:
//|     case TR_KEY_webseeds:
//|     case TR_KEY_webseeds_sending_to_us:
//|         return true;
        TR_KEY_activity_date | TR_KEY_added_date | TR_KEY_availability | TR_KEY_bandwidth_priority | TR_KEY_bytes_completed | TR_KEY_comment | TR_KEY_corrupt_ever | TR_KEY_creator | TR_KEY_date_created | TR_KEY_desired_available | TR_KEY_done_date | TR_KEY_download_dir | TR_KEY_download_limit | TR_KEY_download_limited | TR_KEY_downloaded_ever | TR_KEY_edit_date | TR_KEY_error | TR_KEY_error_string | TR_KEY_eta | TR_KEY_eta_idle | TR_KEY_file_count | TR_KEY_file_stats | TR_KEY_files | TR_KEY_group | TR_KEY_hash_string | TR_KEY_have_unchecked | TR_KEY_have_valid | TR_KEY_honors_session_limits | TR_KEY_id | TR_KEY_is_finished | TR_KEY_is_private | TR_KEY_is_stalled | TR_KEY_labels | TR_KEY_left_until_done | TR_KEY_magnet_link | TR_KEY_manual_announce_time | TR_KEY_max_connected_peers | TR_KEY_metadata_percent_complete | TR_KEY_name | TR_KEY_peer_limit | TR_KEY_peers | TR_KEY_peers_connected | TR_KEY_peers_from | TR_KEY_peers_getting_from_us | TR_KEY_peers_sending_to_us | TR_KEY_percent_complete | TR_KEY_percent_done | TR_KEY_piece_count | TR_KEY_piece_size | TR_KEY_pieces | TR_KEY_primary_mime_type | TR_KEY_priorities | TR_KEY_queue_position | TR_KEY_rate_download | TR_KEY_rate_upload | TR_KEY_recheck_progress | TR_KEY_seconds_downloading | TR_KEY_seconds_seeding | TR_KEY_seed_idle_limit | TR_KEY_seed_idle_mode | TR_KEY_seed_ratio_limit | TR_KEY_seed_ratio_mode | TR_KEY_sequential_download | TR_KEY_sequential_download_from_piece | TR_KEY_size_when_done | TR_KEY_source | TR_KEY_start_date | TR_KEY_status | TR_KEY_torrent_file | TR_KEY_total_size | TR_KEY_tracker_list | TR_KEY_tracker_stats | TR_KEY_trackers | TR_KEY_upload_limit | TR_KEY_upload_limited | TR_KEY_upload_ratio | TR_KEY_uploaded_ever | TR_KEY_wanted | TR_KEY_webseeds | TR_KEY_webseeds_sending_to_us => true,
//|
//|     default:
//|         return false;
        _ => false,
//|     }
    }
//| }
}
//|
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
//| [[nodiscard]] tr_variant make_torrent_field(tr_torrent const& tor, tr_stat const& st, tr_quark key)
//| {
pub fn make_torrent_field(tor: &tr_torrent, st: &tr_stat, key: tr_quark) -> tr_variant {
//|     using namespace make_torrent_field_helpers;
    use make_torrent_field_helpers::*;
//|
//|     TR_ASSERT(isSupportedTorrentGetField(key));
    TR_ASSERT!(isSupportedTorrentGetField(key));
//|
//|     switch (key)
//|     {
    match key {
//|     case TR_KEY_activity_date:
//|         return st.activityDate;
        TR_KEY_activity_date => tr_variant::new__2(st.activityDate),
//|     case TR_KEY_added_date:
//|         return st.addedDate;
        TR_KEY_added_date => tr_variant::new__2(st.addedDate),
//|     case TR_KEY_availability:
//|         return make_piece_availability_vec(tor);
        TR_KEY_availability => make_piece_availability_vec(tor),
//|     case TR_KEY_bandwidth_priority:
//|         return tor.get_priority();
        TR_KEY_bandwidth_priority => tr_variant::new__2(tor.get_priority()),
//|     case TR_KEY_bytes_completed:
//|         return make_bytes_completed_vec(tor);
        TR_KEY_bytes_completed => make_bytes_completed_vec(tor),
//|     case TR_KEY_comment:
//|         return tor.comment();
        TR_KEY_comment => tr_variant::new__2(tor.comment().as_slice()),
//|     case TR_KEY_corrupt_ever:
//|         return st.corruptEver;
        TR_KEY_corrupt_ever => tr_variant::new__2(st.corruptEver),
//|     case TR_KEY_creator:
//|         return tor.creator();
        TR_KEY_creator => tr_variant::new__2(tor.creator().as_slice()),
//|     case TR_KEY_date_created:
//|         return tor.date_created();
        TR_KEY_date_created => tr_variant::new__2(tor.date_created()),
//|     case TR_KEY_desired_available:
//|         return st.desiredAvailable;
        TR_KEY_desired_available => tr_variant::new__2(st.desiredAvailable),
//|     case TR_KEY_done_date:
//|         return st.doneDate;
        TR_KEY_done_date => tr_variant::new__2(st.doneDate),
//|     case TR_KEY_download_dir:
//|         return tr_variant::unmanaged_string(tor.download_dir().sv());
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_download_dir => tr_variant::new__2(tor.download_dir().sv()),
//|     case TR_KEY_download_limit:
//|         return tr_torrentGetSpeedLimit_KBps(&tor, TR_DOWN);
        TR_KEY_download_limit => tr_variant::new__2(tr_torrentGetSpeedLimit_KBps(tor, TR_DOWN)),
//|     case TR_KEY_download_limited:
//|         return tor.uses_speed_limit(TR_DOWN);
        TR_KEY_download_limited => tr_variant::new__2(tor.uses_speed_limit(TR_DOWN)),
//|     case TR_KEY_downloaded_ever:
//|         return st.downloadedEver;
        TR_KEY_downloaded_ever => tr_variant::new__2(st.downloadedEver),
//|     case TR_KEY_edit_date:
//|         return st.editDate;
        TR_KEY_edit_date => tr_variant::new__2(st.editDate),
//|     case TR_KEY_error:
//|         return st.error;
        TR_KEY_error => tr_variant::new__2(st.error),
//|     case TR_KEY_error_string:
//|         return st.errorString;
        TR_KEY_error_string => tr_variant::new__2(st.errorString),
//|     case TR_KEY_eta:
//|         return st.eta;
        TR_KEY_eta => tr_variant::new__2(st.eta),
//|     case TR_KEY_eta_idle:
//|         return st.etaIdle;
        TR_KEY_eta_idle => tr_variant::new__2(st.etaIdle),
//|     case TR_KEY_file_count:
//|         return tor.file_count();
        TR_KEY_file_count => tr_variant::new__2(tor.file_count()),
//|     case TR_KEY_file_stats:
//|         return make_file_stats_vec(tor);
        TR_KEY_file_stats => make_file_stats_vec(tor),
//|     case TR_KEY_files:
//|         return make_file_vec(tor);
        TR_KEY_files => make_file_vec(tor),
//|     case TR_KEY_group:
//|         return tr_variant::unmanaged_string(tor.bandwidth_group().sv());
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_group => tr_variant::new__2(tor.bandwidth_group().sv()),
//|     case TR_KEY_hash_string:
//|         return tr_variant::unmanaged_string(tor.info_hash_string().sv());
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_hash_string => tr_variant::new__2(tor.info_hash_string().sv()),
//|     case TR_KEY_have_unchecked:
//|         return st.haveUnchecked;
        TR_KEY_have_unchecked => tr_variant::new__2(st.haveUnchecked),
//|     case TR_KEY_have_valid:
//|         return st.haveValid;
        TR_KEY_have_valid => tr_variant::new__2(st.haveValid),
//|     case TR_KEY_honors_session_limits:
//|         return tor.uses_session_limits();
        TR_KEY_honors_session_limits => tr_variant::new__2(tor.uses_session_limits()),
//|     case TR_KEY_id:
//|         return st.id;
        TR_KEY_id => tr_variant::new__2(st.id),
//|     case TR_KEY_is_finished:
//|         return st.finished;
        TR_KEY_is_finished => tr_variant::new__2(st.finished),
//|     case TR_KEY_is_private:
//|         return tor.is_private();
        TR_KEY_is_private => tr_variant::new__2(tor.is_private()),
//|     case TR_KEY_is_stalled:
//|         return st.isStalled;
        TR_KEY_is_stalled => tr_variant::new__2(st.isStalled),
//|     case TR_KEY_labels:
//|         return make_labels_vec(tor);
        TR_KEY_labels => make_labels_vec(tor),
//|     case TR_KEY_left_until_done:
//|         return st.leftUntilDone;
        TR_KEY_left_until_done => tr_variant::new__2(st.leftUntilDone),
//|     case TR_KEY_magnet_link:
//|         return tor.magnet();
        TR_KEY_magnet_link => tr_variant::new__2(tor.magnet()),
//|     case TR_KEY_manual_announce_time:
//|         return tr_announcerNextManualAnnounce(&tor);
        TR_KEY_manual_announce_time => tr_variant::new__2(tr_announcerNextManualAnnounce(tor)),
//|     case TR_KEY_max_connected_peers:
//|         return tor.peer_limit();
        TR_KEY_max_connected_peers => tr_variant::new__2(tor.peer_limit()),
//|     case TR_KEY_metadata_percent_complete:
//|         return st.metadataPercentComplete;
        TR_KEY_metadata_percent_complete => tr_variant::new__2(st.metadataPercentComplete as f64), // [deviation: rpcimpl.200]
//|     case TR_KEY_name:
//|         return tor.name();
        TR_KEY_name => tr_variant::new__2(tor.name().as_slice()),
//|     case TR_KEY_peer_limit:
//|         return tor.peer_limit();
        TR_KEY_peer_limit => tr_variant::new__2(tor.peer_limit()),
//|     case TR_KEY_peers:
//|         return make_peer_vec(tor);
        TR_KEY_peers => make_peer_vec(tor),
//|     case TR_KEY_peers_connected:
//|         return st.peersConnected;
        TR_KEY_peers_connected => tr_variant::new__2(st.peersConnected),
//|     case TR_KEY_peers_from:
//|         return make_peer_counts_map(st);
        TR_KEY_peers_from => make_peer_counts_map(st),
//|     case TR_KEY_peers_getting_from_us:
//|         return st.peersGettingFromUs;
        TR_KEY_peers_getting_from_us => tr_variant::new__2(st.peersGettingFromUs),
//|     case TR_KEY_peers_sending_to_us:
//|         return st.peersSendingToUs;
        TR_KEY_peers_sending_to_us => tr_variant::new__2(st.peersSendingToUs),
//|     case TR_KEY_percent_complete:
//|         return st.percentComplete;
        TR_KEY_percent_complete => tr_variant::new__2(st.percentComplete as f64), // [deviation: rpcimpl.200]
//|     case TR_KEY_percent_done:
//|         return st.percentDone;
        TR_KEY_percent_done => tr_variant::new__2(st.percentDone as f64), // [deviation: rpcimpl.200]
//|     case TR_KEY_piece_count:
//|         return tor.piece_count();
        TR_KEY_piece_count => tr_variant::new__2(tor.piece_count()),
//|     case TR_KEY_piece_size:
//|         return tor.piece_size();
        TR_KEY_piece_size => tr_variant::new__2(tor.piece_size()),
//|     case TR_KEY_pieces:
//|         return make_piece_bitfield(tor);
        TR_KEY_pieces => make_piece_bitfield(tor),
//|     case TR_KEY_primary_mime_type:
//|         return tr_variant::unmanaged_string(tor.primary_mime_type());
        // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
        TR_KEY_primary_mime_type => tr_variant::new__2(tor.primary_mime_type()),
//|     case TR_KEY_priorities:
//|         return make_file_priorities_vec(tor);
        TR_KEY_priorities => make_file_priorities_vec(tor),
//|     case TR_KEY_queue_position:
//|         return st.queuePosition;
        TR_KEY_queue_position => tr_variant::new__2(st.queuePosition),
//|     case TR_KEY_rate_download:
//|         return Speed{ st.pieceDownloadSpeed_KBps, Speed::Units::KByps }.base_quantity();
        TR_KEY_rate_download => tr_variant::new__2(Speed::new__3(st.pieceDownloadSpeed_KBps as f64, SpeedUnits::KByps).base_quantity()), // [deviation: rpcimpl.200]
//|     case TR_KEY_rate_upload:
//|         return Speed{ st.pieceUploadSpeed_KBps, Speed::Units::KByps }.base_quantity();
        TR_KEY_rate_upload => tr_variant::new__2(Speed::new__3(st.pieceUploadSpeed_KBps as f64, SpeedUnits::KByps).base_quantity()), // [deviation: rpcimpl.200]
//|     case TR_KEY_recheck_progress:
//|         return st.recheckProgress;
        TR_KEY_recheck_progress => tr_variant::new__2(st.recheckProgress as f64), // [deviation: rpcimpl.200]
//|     case TR_KEY_seconds_downloading:
//|         return st.secondsDownloading;
        TR_KEY_seconds_downloading => tr_variant::new__2(st.secondsDownloading),
//|     case TR_KEY_seconds_seeding:
//|         return st.secondsSeeding;
        TR_KEY_seconds_seeding => tr_variant::new__2(st.secondsSeeding),
//|     case TR_KEY_seed_idle_limit:
//|         return tor.idle_limit_minutes();
        TR_KEY_seed_idle_limit => tr_variant::new__2(tor.idle_limit_minutes()),
//|     case TR_KEY_seed_idle_mode:
//|         return tor.idle_limit_mode();
        TR_KEY_seed_idle_mode => tr_variant::new__2(tor.idle_limit_mode()),
//|     case TR_KEY_seed_ratio_limit:
//|         return tor.seed_ratio();
        TR_KEY_seed_ratio_limit => tr_variant::new__2(tor.seed_ratio() as f64), // [deviation: rpcimpl.200]
//|     case TR_KEY_seed_ratio_mode:
//|         return tor.seed_ratio_mode();
        TR_KEY_seed_ratio_mode => tr_variant::new__2(tor.seed_ratio_mode()),
//|     case TR_KEY_sequential_download:
//|         return tor.is_sequential_download();
        TR_KEY_sequential_download => tr_variant::new__2(tor.is_sequential_download()),
//|     case TR_KEY_sequential_download_from_piece:
//|         return tor.sequential_download_from_piece();
        TR_KEY_sequential_download_from_piece => tr_variant::new__2(tor.sequential_download_from_piece()),
//|     case TR_KEY_size_when_done:
//|         return st.sizeWhenDone;
        TR_KEY_size_when_done => tr_variant::new__2(st.sizeWhenDone),
//|     case TR_KEY_source:
//|         return tor.source();
        TR_KEY_source => tr_variant::new__2(tor.source().as_slice()),
//|     case TR_KEY_start_date:
//|         return st.startDate;
        TR_KEY_start_date => tr_variant::new__2(st.startDate),
//|     case TR_KEY_status:
//|         return st.activity;
        TR_KEY_status => tr_variant::new__2(st.activity),
//|     case TR_KEY_torrent_file:
//|         return tor.torrent_file();
        TR_KEY_torrent_file => tr_variant::new__2(tor.torrent_file()),
//|     case TR_KEY_total_size:
//|         return tor.total_size();
        TR_KEY_total_size => tr_variant::new__2(tor.total_size()),
//|     case TR_KEY_tracker_list:
//|         return tor.announce_list().to_string();
        TR_KEY_tracker_list => tr_variant::new__2(tor.announce_list().to_string()),
//|     case TR_KEY_tracker_stats:
//|         return make_tracker_stats_vec(tor);
        TR_KEY_tracker_stats => make_tracker_stats_vec(tor),
//|     case TR_KEY_trackers:
//|         return make_tracker_vec(tor);
        TR_KEY_trackers => make_tracker_vec(tor),
//|     case TR_KEY_upload_limit:
//|         return tr_torrentGetSpeedLimit_KBps(&tor, TR_UP);
        TR_KEY_upload_limit => tr_variant::new__2(tr_torrentGetSpeedLimit_KBps(tor, TR_UP)),
//|     case TR_KEY_upload_limited:
//|         return tor.uses_speed_limit(TR_UP);
        TR_KEY_upload_limited => tr_variant::new__2(tor.uses_speed_limit(TR_UP)),
//|     case TR_KEY_upload_ratio:
//|         return st.ratio;
        TR_KEY_upload_ratio => tr_variant::new__2(st.ratio as f64), // [deviation: rpcimpl.200]
//|     case TR_KEY_uploaded_ever:
//|         return st.uploadedEver;
        TR_KEY_uploaded_ever => tr_variant::new__2(st.uploadedEver),
//|     case TR_KEY_wanted:
//|         return make_file_wanted_vec(tor);
        TR_KEY_wanted => make_file_wanted_vec(tor),
//|     case TR_KEY_webseeds:
//|         return make_webseed_vec(tor);
        TR_KEY_webseeds => make_webseed_vec(tor),
//|     case TR_KEY_webseeds_sending_to_us:
//|         return st.webseedsSendingToUs;
        TR_KEY_webseeds_sending_to_us => tr_variant::new__2(st.webseedsSendingToUs),
//|     default:
//|         return tr_variant{};
        _ => tr_variant::new(),
//|     }
    }
//| }
}
//|
//| [[nodiscard]] auto make_torrent_info_map(tr_torrent* const tor, tr_quark const* const fields, size_t const field_count)
//| {
fn make_torrent_info_map(tor: *mut tr_torrent, fields: *const tr_quark, field_count: usize) -> tr_variant {
//|     auto const* const st = tr_torrentStat(tor);
    // SAFETY: `tor` is a live torrent owned by the session; the stat record and torrent are read only.
    let st: &tr_stat = unsafe { &*tr_torrentStat(torrent_mut(tor)) };
//|     auto info_map = tr_variant::Map{ field_count };
    // SAFETY: tor is the live torrent passed by torrentGet; it is read only here.
    let tor_ref: &tr_torrent = unsafe { &*tor };
//|     for (size_t i = 0; i < field_count; ++i)
//|     {
    // SAFETY: fields points to field_count keys owned by the caller; they are only read here.
    let fields = unsafe { shim::slice_from_raw_parts(fields, field_count) };
    let mut info_map = tr_variant__Map::new__2(field_count);
    for &field in fields {
//|         info_map.try_emplace(fields[i], make_torrent_field(*tor, *st, fields[i]));
        info_map.try_emplace(field, make_torrent_field(tor_ref, st, field));
//|     }
    }
//|     return tr_variant{ std::move(info_map) };
    tr_variant::new__2(info_map)
//| }
}
//|
//| [[nodiscard]] auto make_torrent_info_vec(tr_torrent* const tor, tr_quark const* const fields, size_t const field_count)
//| {
fn make_torrent_info_vec(tor: *mut tr_torrent, fields: *const tr_quark, field_count: usize) -> tr_variant {
//|     auto const* const st = tr_torrentStat(tor);
    // SAFETY: tor is the live torrent passed by torrentGet; the stat record is read only here.
    let st: &tr_stat = unsafe { &*tr_torrentStat(torrent_mut(tor)) };
//|     auto info_vec = tr_variant::Vector{};
    // SAFETY: tor is the live torrent passed by torrentGet; it is read only here.
    let tor_ref: &tr_torrent = unsafe { &*tor };
//|     info_vec.reserve(field_count);
    // (d) R5f-2 11: reserve pair kept as Vec::new + reserve
    let mut info_vec: tr_variant__Vector = Vec::new();
//|     for (size_t i = 0; i < field_count; ++i)
//|     {
    info_vec.reserve(field_count);
    // SAFETY: fields points to field_count keys owned by the caller; they are only read here.
    let fields = unsafe { shim::slice_from_raw_parts(fields, field_count) };
    for &field in fields {
//|         info_vec.emplace_back(make_torrent_field(*tor, *st, fields[i]));
        info_vec.push(make_torrent_field(tor_ref, st, field));
//|     }
    }
//|     return tr_variant{ std::move(info_vec) };
    tr_variant::new__2(info_vec)
//| }
}
//|
//| [[nodiscard]] auto make_torrent_info(
//|     tr_torrent* const tor,
//|     TrFormat const format,
//|     tr_quark const* const fields,
//|     size_t const field_count)
//| {
fn make_torrent_info(tor: *mut tr_torrent, format: TrFormat, fields: *const tr_quark, field_count: usize) -> tr_variant {
//|     return format == TrFormat::Table ? make_torrent_info_vec(tor, fields, field_count) :
//|                                        make_torrent_info_map(tor, fields, field_count);
    if format == TrFormat::Table {
        make_torrent_info_vec(tor, fields, field_count)
    } else {
        make_torrent_info_map(tor, fields, field_count)
    }
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentGet(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& args_out)
//| {
fn torrentGet(session: *mut tr_session, args_in: &tr_variant__Map, args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const torrents = getTorrents(session, args_in);
    let torrents = getTorrents(session, args_in);
//|     auto torrents_vec = tr_variant::Vector{};
    let mut torrents_vec: tr_variant__Vector = Vec::new();
//|
//|     auto const format = args_in.value_if<std::string_view>(TR_KEY_format).value_or("object"sv) == "table"sv ? TrFormat::Table :
//|                                                                                                               TrFormat::Object;
    let format = if args_in.value_if::<&[u8]>(TR_KEY_format).unwrap_or(&b"object"[..]) == &b"table"[..] {
        TrFormat::Table
    } else {
        TrFormat::Object
    };
//|
//|     if (auto val = args_in.value_if<std::string_view>(TR_KEY_ids); val == tr_quark_get_string_view(TR_KEY_recently_active))
//|     {
    if args_in.value_if::<&[u8]>(TR_KEY_ids) == Some(tr_quark_get_string_view(TR_KEY_recently_active)) {
//|         auto const cutoff = tr_time() - RecentlyActiveSeconds;
        let cutoff = tr_time() - RecentlyActiveSeconds;
//|         auto const ids = session->torrents().removedSince(cutoff);
        // SAFETY: `session` is the live session passed by the RPC dispatcher; removedSince() only reads.
        let ids = unsafe { (*session).torrents() }.removedSince(cutoff);
//|
//|         auto removed_vec = tr_variant::Vector{};
        let mut removed_vec: tr_variant__Vector = Vec::new();
//|         removed_vec.reserve(std::size(ids));
        removed_vec.reserve(ids.len());
//|         for (auto const& id : ids)
//|         {
        for &id in &ids {
//|             removed_vec.emplace_back(id);
            removed_vec.push(tr_variant::new__2(id));
//|         }
        }
//|         args_out.try_emplace(TR_KEY_removed, std::move(removed_vec));
        args_out.try_emplace(TR_KEY_removed, removed_vec);
//|     }
    }
//|
//|     auto keys = std::vector<tr_quark>{};
    let mut keys: Vec<tr_quark> = Vec::new();
//|     if (auto const* const fields_vec = args_in.find_if<tr_variant::Vector>(TR_KEY_fields); fields_vec != nullptr)
//|     {
    if let Some(fields_vec) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_fields) {
//|         auto const n_fields = std::size(*fields_vec);
        let n_fields = fields_vec.len();
//|         keys.reserve(n_fields);
        keys.reserve(n_fields);
//|         for (auto const& field : *fields_vec)
//|         {
        for field in fields_vec.iter() {
//|             if (auto const field_sv = field.value_if<std::string_view>())
//|             {
            if let Some(field_sv) = field.value_if__2::<&[u8]>() {
//|                 if (auto const key = tr_quark_lookup(*field_sv); key && isSupportedTorrentGetField(*key))
//|                 {
                if let Some(key) = tr_quark_lookup(field_sv) {
                    if isSupportedTorrentGetField(key) {
//|                     keys.emplace_back(*key);
                        keys.push(key);
//|                 }
                    }
                }
//|             }
            }
//|         }
        }
//|     }
    }
//|
//|     if (std::empty(keys))
//|     {
    if keys.is_empty() {
//|         return { Error::INVALID_PARAMS, "no fields specified"s };
        return (Error::INVALID_PARAMS, b"no fields specified".to_vec());
//|     }
    }
//|
//|     if (format == TrFormat::Table)
//|     {
    if format == TrFormat::Table {
//|         /* first entry is an array of property names */
//|         auto names = tr_variant::Vector{};
        // first entry is an array of property names
        let mut names: tr_variant__Vector = Vec::new();
//|         names.reserve(std::size(keys));
        names.reserve(keys.len());
//|         std::transform(
//|             std::begin(keys),
//|             std::end(keys),
//|             std::back_inserter(names),
//|             [](tr_quark key) { return tr_quark_get_string_view(key); });
        // SAFETY: the back inserter only appends to names; keys is read only.
        unsafe { shim::transform(&keys, shim::back_inserter(&mut names), |&key| tr_variant::unmanaged_string(tr_quark_get_string_view(key))) };
//|         torrents_vec.emplace_back(std::move(names));
        torrents_vec.push(tr_variant::new__2(names));
//|     }
    }
//|
//|     for (auto* const tor : torrents)
//|     {
    for &tor in torrents.iter() {
//|         torrents_vec.emplace_back(make_torrent_info(tor, format, std::data(keys), std::size(keys)));
        torrents_vec.push(make_torrent_info(tor, format, keys.as_ptr(), keys.len()));
//|     }
    }
//|
//|     args_out.try_emplace(TR_KEY_torrents, std::move(torrents_vec));
    args_out.try_emplace(TR_KEY_torrents, torrents_vec);
//|     return { Error::SUCCESS, {} }; // no error message
    (Error::SUCCESS, Vec::new()) // no error message
//| }
}
//|
//| // ---
//|
//| [[nodiscard]] std::tuple<tr_torrent::labels_t, JsonRpc::Error::Code, std::string> make_labels(
//|     tr_variant::Vector const& labels_vec)
//| {
fn make_labels(labels_vec: &tr_variant__Vector) -> (tr_torrent__labels_t, Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const n_labels = std::size(labels_vec);
    let n_labels = labels_vec.len();
//|
//|     auto labels = tr_torrent::labels_t{};
    let mut labels: tr_torrent__labels_t = Vec::new();
//|     labels.reserve(n_labels);
    labels.reserve(n_labels);
//|     for (auto const& label_var : labels_vec)
//|     {
    for label_var in labels_vec.iter() {
//|         if (auto const value = label_var.value_if<std::string_view>())
//|         {
        if let Some(value) = label_var.value_if__2::<&[u8]>() {
//|             auto const label = tr_strv_strip(*value);
            let label = tr_strv_strip(value);
//|
//|             if (std::empty(label))
//|             {
            if label.is_empty() {
//|                 return { {}, Error::INVALID_PARAMS, "labels cannot be empty"s };
                return (Vec::new(), Error::INVALID_PARAMS, b"labels cannot be empty".to_vec());
//|             }
            }
//|
//|             if (tr_strv_contains(label, ','))
//|             {
            if tr_strv_contains(label, b',') {
//|                 return { {}, Error::INVALID_PARAMS, "labels cannot contain comma (,) character"s };
                return (Vec::new(), Error::INVALID_PARAMS, b"labels cannot contain comma (,) character".to_vec());
//|             }
            }
//|
//|             labels.emplace_back(tr_quark_new(label));
            labels.push(tr_interned_string::new__2(tr_quark_new(label)));
//|         }
        }
//|     }
    }
//|
//|     return { std::move(labels), Error::SUCCESS, {} };
    (labels, Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> set_labels(tr_torrent* tor, tr_variant::Vector const& list)
//| {
fn set_labels(tor: &mut tr_torrent, list: &tr_variant__Vector) -> (Error::Code, Vec<u8>) {
//|     auto [labels, err, errmsg] = make_labels(list);
    let (labels, err, errmsg) = make_labels(list);
//|     if (err == JsonRpc::Error::SUCCESS)
//|     {
    if err == Error::SUCCESS {
//|         tor->set_labels(labels);
        tor.set_labels(&labels);
//|     }
    }
//|     return { err, std::move(errmsg) };
    (err, errmsg)
//| }
}
//|
//| [[nodiscard]] std::tuple<std::vector<tr_file_index_t>, JsonRpc::Error::Code, std::string> get_file_indices(
//|     tr_torrent const* tor,
//|     tr_variant::Vector const& files_vec)
//| {
fn get_file_indices(tor: &tr_torrent, files_vec: &tr_variant__Vector) -> (Vec<tr_file_index_t>, Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const n_files = tor->file_count();
    let n_files = tor.file_count();
//|
//|     auto files = std::vector<tr_file_index_t>{};
    let mut files: Vec<tr_file_index_t> = Vec::with_capacity(n_files);
//|     files.reserve(n_files);
    // [no-equivalent: folded into Vec::with_capacity above]
//|
//|     if (std::empty(files_vec)) // if empty set, apply to all
//|     {
    if files_vec.is_empty() {
//|         files.resize(n_files);
        // if empty set, apply to all
        files.resize(n_files, 0);
//|         std::iota(std::begin(files), std::end(files), 0);
        let mut next: tr_file_index_t = 0;
        for file in files.iter_mut() {
            *file = next;
            next = next.wrapping_add(1);
        }
//|     }
//|     else
//|     {
    } else {
//|         for (auto const& file_var : files_vec)
//|         {
        for file_var in files_vec.iter() {
//|             if (auto const val = file_var.value_if<int64_t>())
//|             {
            if let Some(val) = file_var.value_if__2::<i64>() {
//|                 if (auto const idx = static_cast<tr_file_index_t>(*val); idx < n_files)
//|                 {
                // [deviation: rpcimpl.503] a value outside the u32 range is out of range, not wrapped
                let idx = tr_file_index_t::try_from(val).unwrap_or(tr_file_index_t::MAX);
                if idx < n_files {
//|                     files.push_back(idx);
                    files.push(idx);
//|                 }
//|                 else
//|                 {
                } else {
//|                     return { {}, Error::FILE_IDX_OOR, std::string{} };
                    return (Vec::new(), Error::FILE_IDX_OOR, Vec::new());
//|                 }
                }
//|             }
            }
//|         }
        }
//|     }
    }
//|
//|     return { std::move(files), Error::SUCCESS, {} };
    (files, Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> set_file_priorities(
//|     tr_torrent* tor,
//|     tr_priority_t priority,
//|     tr_variant::Vector const& files_vec)
//| {
fn set_file_priorities(tor: &mut tr_torrent, priority: tr_priority_t, files_vec: &tr_variant__Vector) -> (Error::Code, Vec<u8>) {
//|     auto const [indices, err, errmsg] = get_file_indices(tor, files_vec);
    let (indices, err, errmsg) = get_file_indices(tor, files_vec);
//|     if (err == JsonRpc::Error::SUCCESS)
//|     {
    if err == Error::SUCCESS {
//|         tor->set_file_priorities(std::data(indices), std::size(indices), priority);
        tor.set_file_priorities_queued(indices.as_ptr(), indices.len() as tr_file_index_t, priority);
//|     }
    }
//|     return { err, std::move(errmsg) };
    (err, errmsg)
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> set_sequential_download_from_piece(
//|     tr_torrent& tor,
//|     tr_piece_index_t piece)
//| {
fn set_sequential_download_from_piece(tor: &mut tr_torrent, piece: tr_piece_index_t) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     if (piece >= tor.piece_count())
//|     {
    if piece >= tor.piece_count() {
//|         return { Error::PIECE_IDX_OOR, "piece to sequentially download from is outside pieces range"s };
        return (Error::PIECE_IDX_OOR, b"piece to sequentially download from is outside pieces range".to_vec());
//|     }
    }
//|
//|     tor.set_sequential_download_from_piece(piece);
    tor.set_sequential_download_from_piece_queued(piece);
//|     return { Error::SUCCESS, {} }; // no error
    (Error::SUCCESS, Vec::new()) // no error
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> set_file_dls(
//|     tr_torrent* tor,
//|     bool wanted,
//|     tr_variant::Vector const& files_vec)
//| {
fn set_file_dls(tor: &mut tr_torrent, wanted: bool, files_vec: &tr_variant__Vector) -> (Error::Code, Vec<u8>) {
//|     auto const [indices, err, errmsg] = get_file_indices(tor, files_vec);
    let (indices, err, errmsg) = get_file_indices(tor, files_vec);
//|     if (err == JsonRpc::Error::SUCCESS)
//|     {
    if err == Error::SUCCESS {
//|         tor->set_files_wanted(std::data(indices), std::size(indices), wanted);
        tor.set_files_wanted_queued(indices.as_ptr(), indices.len(), wanted);
//|     }
    }
//|     return { err, std::move(errmsg) };
    (err, errmsg)
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> add_tracker_urls(tr_torrent* tor, tr_variant::Vector const& urls_vec)
//| {
fn add_tracker_urls(tor: &mut tr_torrent, urls_vec: &tr_variant__Vector) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto ann = tor->announce_list();
    let mut ann = tor.announce_list().clone();
//|     auto const baseline = ann;
    let baseline = ann.clone();
//|
//|     for (auto const& url_var : urls_vec)
//|     {
    for url_var in urls_vec.iter() {
//|         if (auto const val = url_var.value_if<std::string_view>())
//|         {
        if let Some(val) = url_var.value_if__2::<&[u8]>() {
//|             ann.add(*val);
            ann.add(val);
//|         }
        }
//|     }
    }
//|
//|     if (ann == baseline) // unchanged
//|     {
    if ann.operator_eq(&baseline) {
//|         return { Error::SET_ANNOUNCE_LIST, {} };
        // unchanged
        return (Error::SET_ANNOUNCE_LIST, Vec::new());
//|     }
    }
//|
//|     tor->set_announce_list(std::move(ann));
    tor.set_announce_list(ann);
//|     return { Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> replace_trackers(tr_torrent* tor, tr_variant::Vector const& urls_vec)
//| {
fn replace_trackers(tor: &mut tr_torrent, urls_vec: &tr_variant__Vector) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto ann = tor->announce_list();
    let mut ann = tor.announce_list().clone();
//|     auto const baseline = ann;
    let baseline = ann.clone();
//|
//|     for (size_t i = 0, vec_size = std::size(urls_vec); i + 1 < vec_size; i += 2U)
//|     {
    let vec_size = urls_vec.len();
    let mut i: usize = 0;
    while i.wrapping_add(1) < vec_size {
//|         auto const id = urls_vec[i].value_if<int64_t>();
        let id = urls_vec[i].value_if__2::<i64>();
//|         auto const url = urls_vec[i + 1U].value_if<std::string_view>();
        let url = urls_vec[i.wrapping_add(1)].value_if__2::<&[u8]>();
//|
//|         if (id && url)
//|         {
        if let (Some(id), Some(url)) = (id, url) {
//|             ann.replace(static_cast<tr_tracker_id_t>(*id), *url);
            // [deviation: rpcimpl.503] a tracker id outside the u32 range is an error, not wrapped onto another tracker
            let Ok(id) = tr_tracker_id_t::try_from(id) else {
                return (Error::INVALID_TRACKER_LIST, b"tracker id is out of range".to_vec());
            };
            ann.replace(id, url);
//|         }
        }
//|     }
        i = i.wrapping_add(2);
    }
//|
//|     if (ann == baseline) // unchanged
//|     {
    if ann.operator_eq(&baseline) {
//|         return { Error::SET_ANNOUNCE_LIST, {} };
        // unchanged
        return (Error::SET_ANNOUNCE_LIST, Vec::new());
//|     }
    }
//|
//|     tor->set_announce_list(std::move(ann));
    tor.set_announce_list(ann);
//|     return { Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> remove_trackers(tr_torrent* tor, tr_variant::Vector const& ids_vec)
//| {
fn remove_trackers(tor: &mut tr_torrent, ids_vec: &tr_variant__Vector) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto ann = tor->announce_list();
    let mut ann = tor.announce_list().clone();
//|     auto const baseline = ann;
    let baseline = ann.clone();
//|
//|     for (auto const& id_var : ids_vec)
//|     {
    for id_var in ids_vec.iter() {
//|         if (auto const val = id_var.value_if<int64_t>())
//|         {
        if let Some(val) = id_var.value_if__2::<i64>() {
//|             ann.remove(static_cast<tr_tracker_id_t>(*val));
            // [deviation: rpcimpl.503] a tracker id outside the u32 range is an error, not wrapped onto another tracker
            let Ok(id) = tr_tracker_id_t::try_from(val) else {
                return (Error::INVALID_TRACKER_LIST, b"tracker id is out of range".to_vec());
            };
            ann.remove__2(id);
//|         }
        }
//|     }
    }
//|
//|     if (ann == baseline) // unchanged
//|     {
    if ann.operator_eq(&baseline) {
//|         return { Error::SET_ANNOUNCE_LIST, {} };
        // unchanged
        return (Error::SET_ANNOUNCE_LIST, Vec::new());
//|     }
    }
//|
//|     tor->set_announce_list(std::move(ann));
    tor.set_announce_list(ann);
//|     return { Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
// [deviation: rpcimpl.503] BUG-19 (A05-B3): every numeric torrent-set argument is checked once before any torrent is touched,
// so a bad value fails the whole request and nothing is half-applied.
fn torrent_set_check_args(args: &tr_variant__Map) -> Result<(), ErrorInfo> {
    if let Some(v) = args.value_if::<i64>(TR_KEY_bandwidth_priority) {
        arg_priority(v, TR_KEY_bandwidth_priority)?;
    }
    for key in [TR_KEY_peer_limit, TR_KEY_seed_idle_limit] {
        if let Some(v) = args.value_if::<i64>(key) {
            arg_in_range::<u16>(v, key)?;
        }
    }
    for key in [TR_KEY_download_limit, TR_KEY_upload_limit, TR_KEY_queue_position] {
        if let Some(v) = args.value_if::<i64>(key) {
            arg_in_range::<usize>(v, key)?;
        }
    }
    if let Some(v) = args.value_if::<i64>(TR_KEY_sequential_download_from_piece) {
        arg_in_range::<tr_piece_index_t>(v, TR_KEY_sequential_download_from_piece)?;
    }
    for key in [TR_KEY_seed_idle_mode, TR_KEY_seed_ratio_mode] {
        if let Some(v) = args.value_if::<i64>(key) {
            arg_mode(v, key)?;
        }
    }
    Ok(())
}

//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentSet(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentSet(
    session: *mut tr_session,
    args_in: &tr_variant__Map,
    args_out: &mut tr_variant__Map,
) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto err = Error::SUCCESS;
    let mut err = Error::SUCCESS;
//|     auto errmsg = std::string{};
    let mut errmsg: Vec<u8> = Vec::new();
    if let Err(e) = torrent_set_check_args(args_in) {
        return e;
    }
//|
//|     for (auto* tor : getTorrents(session, args_in))
//|     {
    for tor in getTorrents(session, args_in) {
        // [deviation: rpcimpl.504] BUG-19 (A05-B4): upstream shares one `err` across the torrent loop, so after the first failing
        // torrent every later torrent skips its gated setters. Each torrent has its own result; the first error is reported.
        let mut tor_err = Error::SUCCESS;
        let mut tor_errmsg: Vec<u8> = Vec::new();
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_bandwidth_priority); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_bandwidth_priority) {
//|             if (auto const priority = static_cast<tr_priority_t>(*val); tr_isPriority(priority))
//|             {
            let priority = tr_priority_t(i8::try_from(val).unwrap_or(i8::MAX)); // validated by torrent_set_check_args
            if tr_isPriority(priority) {
//|                 tr_torrentSetPriority(tor, priority);
                tr_torrentSetPriority(torrent_mut(tor), priority);
//|             }
            }
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<std::string_view>(TR_KEY_group))
//|         {
        if let Some(val) = args_in.value_if::<&[u8]>(TR_KEY_group) {
//|             tor->set_bandwidth_group(*val);
            // SAFETY: tor is the live torrent from getTorrents; the session keeps it alive for this request
            unsafe { (*tor).set_bandwidth_group(val) };
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_labels); val != nullptr && err == Error::SUCCESS)
//|         {
        if let (Some(val), true) = (args_in.find_if__2::<tr_variant__Vector>(TR_KEY_labels), tor_err == Error::SUCCESS) {
//|             std::tie(err, errmsg) = set_labels(tor, *val);
            // SAFETY: tor is the live torrent from getTorrents; the reference lives for this call only ; the session keeps the torrent alive for this request
            (tor_err, tor_errmsg) = set_labels(unsafe { &mut *tor }, val);
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_files_unwanted);
//|             val != nullptr && err == Error::SUCCESS)
//|         {
        if let (Some(val), true) = (args_in.find_if__2::<tr_variant__Vector>(TR_KEY_files_unwanted), tor_err == Error::SUCCESS) {
//|             std::tie(err, errmsg) = set_file_dls(tor, false, *val);
            // SAFETY: tor is the live torrent from getTorrents (the session keeps it alive for this request); the `&mut` lives for the call only (BUG-11c): the signals it queued are emitted after it, below.
            (tor_err, tor_errmsg) = set_file_dls(unsafe { &mut *tor }, false, val);
            // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here; emit the signals the call queued
            tr_torrent::emit_pending_signals(tor);
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_files_wanted); val != nullptr && err == Error::SUCCESS)
//|         {
        if let (Some(val), true) = (args_in.find_if__2::<tr_variant__Vector>(TR_KEY_files_wanted), tor_err == Error::SUCCESS) {
//|             std::tie(err, errmsg) = set_file_dls(tor, true, *val);
            // SAFETY: tor is the live torrent from getTorrents (the session keeps it alive for this request); the `&mut` lives for the call only (BUG-11c): the signals it queued are emitted after it, below.
            (tor_err, tor_errmsg) = set_file_dls(unsafe { &mut *tor }, true, val);
            // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here; emit the signals the call queued
            tr_torrent::emit_pending_signals(tor);
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_peer_limit); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_peer_limit) {
//|             tr_torrentSetPeerLimit(tor, *val);
            if let Ok(v) = u16::try_from(val) { tr_torrentSetPeerLimit(torrent_mut(tor), v); }
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_priority_high);
//|             val != nullptr && err == Error::SUCCESS)
//|         {
        if let (Some(val), true) = (args_in.find_if__2::<tr_variant__Vector>(TR_KEY_priority_high), tor_err == Error::SUCCESS) {
//|             std::tie(err, errmsg) = set_file_priorities(tor, TR_PRI_HIGH, *val);
            // SAFETY: tor is the live torrent from getTorrents (the session keeps it alive for this request); the `&mut` lives for the call only (BUG-11c): the signals it queued are emitted after it, below.
            (tor_err, tor_errmsg) = set_file_priorities(unsafe { &mut *tor }, TR_PRI_HIGH, val);
            // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here; emit the signals the call queued
            tr_torrent::emit_pending_signals(tor);
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_priority_low); val != nullptr && err == Error::SUCCESS)
//|         {
        if let (Some(val), true) = (args_in.find_if__2::<tr_variant__Vector>(TR_KEY_priority_low), tor_err == Error::SUCCESS) {
//|             std::tie(err, errmsg) = set_file_priorities(tor, TR_PRI_LOW, *val);
            // SAFETY: tor is the live torrent from getTorrents (the session keeps it alive for this request); the `&mut` lives for the call only (BUG-11c): the signals it queued are emitted after it, below.
            (tor_err, tor_errmsg) = set_file_priorities(unsafe { &mut *tor }, TR_PRI_LOW, val);
            // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here; emit the signals the call queued
            tr_torrent::emit_pending_signals(tor);
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_priority_normal);
//|             val != nullptr && err == Error::SUCCESS)
//|         {
        if let (Some(val), true) = (args_in.find_if__2::<tr_variant__Vector>(TR_KEY_priority_normal), tor_err == Error::SUCCESS) {
//|             std::tie(err, errmsg) = set_file_priorities(tor, TR_PRI_NORMAL, *val);
            // SAFETY: tor is the live torrent from getTorrents (the session keeps it alive for this request); the `&mut` lives for the call only (BUG-11c): the signals it queued are emitted after it, below.
            (tor_err, tor_errmsg) = set_file_priorities(unsafe { &mut *tor }, TR_PRI_NORMAL, val);
            // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here; emit the signals the call queued
            tr_torrent::emit_pending_signals(tor);
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_download_limit); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_download_limit) {
//|             tr_torrentSetSpeedLimit_KBps(tor, TR_DOWN, *val);
            if let Ok(v) = usize::try_from(val) { tr_torrentSetSpeedLimit_KBps(torrent_mut(tor), TR_DOWN, v); }
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<bool>(TR_KEY_sequential_download); val)
//|         {
        if let Some(val) = args_in.value_if::<bool>(TR_KEY_sequential_download) {
//|             tor->set_sequential_download(*val);
            // SAFETY: tor is the live torrent from getTorrents (the session keeps it alive for this request); the `&mut` lives for the call only (BUG-11c): the signals it queued are emitted after it, below.
            unsafe { (*tor).set_sequential_download_queued(val) };
            // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here; emit the signals the call queued
            tr_torrent::emit_pending_signals(tor);
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_sequential_download_from_piece); val && err == Error::SUCCESS)
//|         {
        if let (Some(val), true) = (args_in.value_if::<i64>(TR_KEY_sequential_download_from_piece), tor_err == Error::SUCCESS) {
//|             std::tie(err, errmsg) = set_sequential_download_from_piece(*tor, *val);
            // SAFETY: tor is the live torrent from getTorrents (the session keeps it alive for this request); the `&mut` lives for the call only (BUG-11c): the signals it queued are emitted after it, below.
            (tor_err, tor_errmsg) = set_sequential_download_from_piece(unsafe { &mut *tor }, tr_piece_index_t::try_from(val).unwrap_or(tr_piece_index_t::MAX));
            // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here; emit the signals the call queued
            tr_torrent::emit_pending_signals(tor);
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<bool>(TR_KEY_download_limited); val)
//|         {
        if let Some(val) = args_in.value_if::<bool>(TR_KEY_download_limited) {
//|             tor->use_speed_limit(TR_DOWN, *val);
            // SAFETY: tor is the live torrent from getTorrents; the session keeps the torrent alive for this request
            unsafe { (*tor).use_speed_limit(TR_DOWN, val) };
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<bool>(TR_KEY_honors_session_limits); val)
//|         {
        if let Some(val) = args_in.value_if::<bool>(TR_KEY_honors_session_limits) {
//|             tr_torrentUseSessionLimits(tor, *val);
            tr_torrentUseSessionLimits(torrent_mut(tor), val);
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_upload_limit); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_upload_limit) {
//|             tr_torrentSetSpeedLimit_KBps(tor, TR_UP, *val);
            if let Ok(v) = usize::try_from(val) { tr_torrentSetSpeedLimit_KBps(torrent_mut(tor), TR_UP, v); }
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<bool>(TR_KEY_upload_limited); val)
//|         {
        if let Some(val) = args_in.value_if::<bool>(TR_KEY_upload_limited) {
//|             tor->use_speed_limit(TR_UP, *val);
            // SAFETY: tor is the live torrent from getTorrents; the session keeps the torrent alive for this request
            unsafe { (*tor).use_speed_limit(TR_UP, val) };
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_seed_idle_limit); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_seed_idle_limit) {
//|             tor->set_idle_limit_minutes(static_cast<uint16_t>(*val));
            // SAFETY: tor is the live torrent from getTorrents; the session keeps the torrent alive for this request
            if let Ok(v) = u16::try_from(val) { unsafe { (*tor).set_idle_limit_minutes(v) }; } // SAFETY: as above
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_seed_idle_mode); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_seed_idle_mode) {
//|             tor->set_idle_limit_mode(static_cast<tr_idlelimit>(*val));
            // SAFETY: tor is the live torrent from getTorrents; the session keeps the torrent alive for this request
            if let Ok(v) = arg_mode(val, TR_KEY_seed_idle_mode) { unsafe { (*tor).set_idle_limit_mode(tr_idlelimit(v)) }; } // SAFETY: as above
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<double>(TR_KEY_seed_ratio_limit); val)
//|         {
        if let Some(val) = args_in.value_if::<f64>(TR_KEY_seed_ratio_limit) {
//|             tor->set_seed_ratio(*val);
            // SAFETY: tor is the live torrent from getTorrents; the session keeps the torrent alive for this request
            unsafe { (*tor).set_seed_ratio(val) };
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_seed_ratio_mode); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_seed_ratio_mode) {
//|             tor->set_seed_ratio_mode(static_cast<tr_ratiolimit>(*val));
            // SAFETY: tor is the live torrent from getTorrents; the session keeps the torrent alive for this request
            if let Ok(v) = arg_mode(val, TR_KEY_seed_ratio_mode) { unsafe { (*tor).set_seed_ratio_mode(tr_ratiolimit(v)) }; } // SAFETY: as above
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<int64_t>(TR_KEY_queue_position); val)
//|         {
        if let Some(val) = args_in.value_if::<i64>(TR_KEY_queue_position) {
//|             tr_torrentSetQueuePosition(tor, static_cast<size_t>(*val));
            if let Ok(v) = usize::try_from(val) { tr_torrentSetQueuePosition(torrent_mut(tor), v); }
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_tracker_add); val != nullptr)
//|         {
        if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_tracker_add) {
//|             std::tie(err, errmsg) = add_tracker_urls(tor, *val);
            // SAFETY: tor is the live torrent from getTorrents; the reference lives for this call only ; the session keeps the torrent alive for this request
            let res = add_tracker_urls(unsafe { &mut *tor }, val);
            if tor_err == Error::SUCCESS {
                (tor_err, tor_errmsg) = res;
            }
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_tracker_remove); val != nullptr)
//|         {
        if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_tracker_remove) {
//|             std::tie(err, errmsg) = remove_trackers(tor, *val);
            // SAFETY: tor is the live torrent from getTorrents; the session keeps it alive for this request; remove_trackers only reads and replaces the announce list; set_announce_list emits no torrent signal (R5f-2 10), the same form as add_tracker_urls and replace_trackers
            let res = remove_trackers(unsafe { &mut *tor }, val);
            if tor_err == Error::SUCCESS {
                (tor_err, tor_errmsg) = res;
            }
//|         }
        }
//|
//|         if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_tracker_replace); val != nullptr)
//|         {
        if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_tracker_replace) {
//|             std::tie(err, errmsg) = replace_trackers(tor, *val);
            // SAFETY: tor is the live torrent from getTorrents; the reference lives for this call only ; the session keeps the torrent alive for this request
            let res = replace_trackers(unsafe { &mut *tor }, val);
            if tor_err == Error::SUCCESS {
                (tor_err, tor_errmsg) = res;
            }
//|         }
        }
//|
//|         if (auto const val = args_in.value_if<std::string_view>(TR_KEY_tracker_list); val)
//|         {
        if let Some(val) = args_in.value_if::<&[u8]>(TR_KEY_tracker_list) {
//|             if (!tor->set_announce_list(*val))
//|             {
            // SAFETY: tor is the live torrent from getTorrents; the session keeps the torrent alive for this request
            if !unsafe { (*tor).set_announce_list__2(val) } {
//|                 err = Error::INVALID_TRACKER_LIST;
                if tor_err == Error::SUCCESS {
                    tor_err = Error::INVALID_TRACKER_LIST;
                    tor_errmsg = Vec::new();
                }
//|                 errmsg = {};
                // (the message is cleared above, together with the first-error gate)
//|             }
            }
//|         }
        }
//|
//|         session->rpcNotify(TR_RPC_TORRENT_CHANGED, tor);
        if err == Error::SUCCESS {
            (err, errmsg) = (tor_err, tor_errmsg);
        }
        // SAFETY: session is the live session; rpcNotify takes the raw receiver (D-115 a1)
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_CHANGED, tor) };
//|     }
    }
//|
//|     return { err, std::move(errmsg) };
    (err, errmsg)
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> torrentSetLocation(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn torrentSetLocation(
    session: *mut tr_session,
    args_in: &tr_variant__Map,
    args_out: &mut tr_variant__Map,
) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const location = args_in.value_if<std::string_view>(TR_KEY_location);
    let location = args_in.value_if::<&[u8]>(TR_KEY_location);
//|     if (!location)
//|     {
    if location.is_none() {
//|         return { Error::INVALID_PARAMS, "no location"s };
        return (Error::INVALID_PARAMS, b"no location".to_vec());
//|     }
    }
//|
//|     if (tr_sys_path_is_relative(*location))
//|     {
    let location = location.unwrap();
    if tr_sys_path_is_relative(location) {
//|         return { Error::PATH_NOT_ABSOLUTE, "new location path is not absolute"s };
        return (Error::PATH_NOT_ABSOLUTE, b"new location path is not absolute".to_vec());
//|     }
    }
//|
//|     auto const move_flag = args_in.value_if<bool>(TR_KEY_move).value_or(false);
    let move_flag = args_in.value_if::<bool>(TR_KEY_move).unwrap_or(false);
//|     for (auto* tor : getTorrents(session, args_in))
//|     {
    for tor in getTorrents(session, args_in) {
//|         tor->set_location(*location, move_flag, nullptr);
        // SAFETY: tor is the live torrent from getTorrents; the session keeps it alive for this request
        unsafe { (*tor).set_location(location, move_flag, None) };
//|         session->rpcNotify(TR_RPC_TORRENT_MOVED, tor);
        // SAFETY: session is the live session (raw receiver, D-115 a1)
        unsafe { tr_session::rpcNotify(session, TR_RPC_TORRENT_MOVED, tor) };
//|     }
    }
//|
//|     return { Error::SUCCESS, {} };
    (Error::SUCCESS, Vec::new())
//| }
}
//|
//| // ---
//|
//| void torrentRenamePathDone(tr_torrent* tor, char const* oldpath, char const* newname, int error, void* user_data)
//| {
fn torrentRenamePathDone(
    tor: *mut tr_torrent,
    oldpath: *const c_char,
    newname: *const c_char,
    error: i32,
    user_data: *mut c_void,
) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto* const data = static_cast<struct tr_rpc_idle_data*>(user_data);
    let data = user_data as *mut tr_rpc_idle_data;
//|
//|     data->args_out.try_emplace(TR_KEY_id, tor->id());
    // SAFETY: user_data is the idle record passed to rename_path; it is live until tr_rpc_idle_done, and tor is the torrent the rename callback reports (its id is read here)
    unsafe {
        (*data).args_out.try_emplace(TR_KEY_id, (*tor).id() as i64);
//|     data->args_out.try_emplace(TR_KEY_path, oldpath);
        (*data).args_out.try_emplace(TR_KEY_path, oldpath);
//|     data->args_out.try_emplace(TR_KEY_name, newname);
        (*data).args_out.try_emplace(TR_KEY_name, newname);
    }
//|
//|     if (error == 0)
//|     {
    if error == 0 {
//|         tr_rpc_idle_done(data, Error::SUCCESS, {});
        tr_rpc_idle_done(data, Error::SUCCESS, &[]);
//|     }
//|     else
//|     {
    } else {
//|         tr_rpc_idle_done(data, Error::SYSTEM_ERROR, tr_strerror(error));
        tr_rpc_idle_done(data, Error::SYSTEM_ERROR, &tr_strerror(error));
//|     }
    }
//| }
}
//|
//| void torrentRenamePath(tr_session* session, tr_variant::Map const& args_in, struct tr_rpc_idle_data* idle_data)
//| {
fn torrentRenamePath(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: *mut tr_rpc_idle_data) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const torrents = getTorrents(session, args_in);
    let mut torrents = getTorrents(session, args_in);
//|     if (std::size(torrents) != 1U)
//|     {
    if torrents.len() != 1 {
//|         tr_rpc_idle_done(idle_data, Error::INVALID_PARAMS, "torrent_rename_path requires 1 torrent"sv);
        tr_rpc_idle_done(idle_data, Error::INVALID_PARAMS, sv!("torrent_rename_path requires 1 torrent"));
//|         return;
        return;
//|     }
    }
//|
//|     auto const oldpath = args_in.value_if<std::string_view>(TR_KEY_path).value_or(""sv);
    let oldpath = args_in.value_if::<&[u8]>(TR_KEY_path).unwrap_or(&[]);
//|     auto const newname = args_in.value_if<std::string_view>(TR_KEY_name).value_or(""sv);
    let newname = args_in.value_if::<&[u8]>(TR_KEY_name).unwrap_or(&[]);
//|     torrents[0]->rename_path(
//|         oldpath,
//|         newname,
//|         [](tr_torrent* tor, char const* old_path, char const* new_name, int error, void* user_data)
//|         { torrentRenamePathDone(tor, old_path, new_name, error, user_data); },
//|         idle_data);
    let callback: tr_torrent_rename_done_func = Some(Box::new(
        |tor: *mut tr_torrent, old_path: *const c_char, new_name: *const c_char, error: i32, user_data: *mut c_void| {
            torrentRenamePathDone(tor, old_path, new_name, error, user_data)
        },
    ));
    // SAFETY: torrents[0] is the live torrent from getTorrents; the callback runs later on the session thread
    unsafe { (*torrents[0]).rename_path(oldpath, newname, callback, idle_data as *mut c_void) };
//| }
}
//|
//| // ---
//|
//| void onPortTested(tr_web::FetchResponse const& web_response)
//| {
fn onPortTested(web_response: &tr_web__FetchResponse) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const& [status, body, primary_ip, did_connect, did_timeout, user_data] = web_response;
    let status = web_response.status;
    let body = &web_response.body;
    let primary_ip = &web_response.primary_ip;
//|     auto* data = static_cast<tr_rpc_idle_data*>(user_data);
    let data = web_response.user_data as *mut tr_rpc_idle_data;
//|
//|     if (auto const addr = tr_address::from_string(primary_ip);
//|         !data->args_out.value_if<std::string_view>(TR_KEY_ip_protocol).has_value() && addr && addr->is_valid())
//|     {
    let addr = tr_address::from_string(primary_ip);
    // SAFETY: data is the idle record of this request, live until tr_rpc_idle_done (as upstream)
    let has_ip_protocol = unsafe { (*data).args_out.value_if::<&[u8]>(TR_KEY_ip_protocol).is_some() };
    if !has_ip_protocol {
        if let Some(addr) = addr.filter(|a| a.is_valid__2()) {
//|         data->args_out.try_emplace(TR_KEY_ip_protocol, addr->is_ipv4() ? "ipv4"sv : "ipv6"sv);
            let proto = if addr.is_ipv4() { sv!("ipv4") } else { sv!("ipv6") };
            // SAFETY: as above
            unsafe { (*data).args_out.try_emplace(TR_KEY_ip_protocol, proto) };
//|     }
        }
    }
//|
//|     if (status != 200)
//|     {
    if status != 200 {
//|         tr_rpc_idle_done(
//|             data,
//|             Error::HTTP_ERROR,
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't test port: {error} ({error_code})")),
//|                 fmt::arg("error", tr_webGetResponseStr(status)),
//|                 fmt::arg("error_code", status)));
        // [deviation: rpcimpl.250] fmt::format(fmt::runtime(_("…")), named args) becomes bformat! with positional args; `_()` is the identity and the literal is passed directly
        // SAFETY: tr_webGetResponseStr returns a static NUL-terminated message
        let msg = bformat!(
            "Couldn't test port: {} ({})",
            // SAFETY: the C string returned is static (as upstream's string_view over it)
            shim::B(unsafe { cstr_to_sv(tr_webGetResponseStr(status)) }),
            status
        );
        tr_rpc_idle_done(data, Error::HTTP_ERROR, &msg);
//|         return;
        return;
//|     }
    }
//|
//|     auto const port_is_open = tr_strv_starts_with(body, '1');
    let port_is_open = tr_strv_starts_with(body, b'1');
//|     data->args_out.try_emplace(TR_KEY_port_is_open, port_is_open);
    // SAFETY: as above
    unsafe { (*data).args_out.try_emplace(TR_KEY_port_is_open, port_is_open) };
//|     tr_rpc_idle_done(data, Error::SUCCESS, {});
    tr_rpc_idle_done(data, Error::SUCCESS, &[]);
//| }
}
//|
//| void portTest(tr_session* session, tr_variant::Map const& args_in, struct tr_rpc_idle_data* idle_data)
//| {
fn portTest(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: *mut tr_rpc_idle_data) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     static auto constexpr TimeoutSecs = 20s;
    const TimeoutSecs: seconds = seconds(20);
//|
//|     auto const port = session->advertisedPeerPort();
    // SAFETY: session is the live session; advertisedPeerPort is a getter (raw receiver, as upstream)
    let port = unsafe { (*session).advertisedPeerPort() };
//|     auto const url = fmt::format("https://portcheck.transmissionbt.com/{:d}", port.host());
    // [deviation: rpcimpl.500] fmt::format of the portcheck URL is bformat!; the same bytes
    let url = bformat!("https://portcheck.transmissionbt.com/{}", port.host());
//|     auto ip_proto = std::optional<tr_web::FetchOptions::IPProtocol>{};
    let mut ip_proto: Option<tr_web__FetchOptions__IPProtocol> = None;
//|
//|     if (auto const val = args_in.value_if<std::string_view>(TR_KEY_ip_protocol); val)
//|     {
    if let Some(val) = args_in.value_if::<&[u8]>(TR_KEY_ip_protocol) {
//|         if (*val == "ipv4"sv)
//|         {
        if val == sv!("ipv4") {
//|             ip_proto = tr_web::FetchOptions::IPProtocol::V4;
            ip_proto = Some(tr_web__FetchOptions__IPProtocol::V4);
//|             idle_data->args_out.try_emplace(TR_KEY_ip_protocol, "ipv4"sv);
            // SAFETY: idle_data is the live idle record (as upstream)
            unsafe { (*idle_data).args_out.try_emplace(TR_KEY_ip_protocol, sv!("ipv4")) };
//|         }
//|         else if (*val == "ipv6"sv)
//|         {
        } else if val == sv!("ipv6") {
//|             ip_proto = tr_web::FetchOptions::IPProtocol::V6;
            ip_proto = Some(tr_web__FetchOptions__IPProtocol::V6);
//|             idle_data->args_out.try_emplace(TR_KEY_ip_protocol, "ipv6"sv);
            // SAFETY: as above
            unsafe { (*idle_data).args_out.try_emplace(TR_KEY_ip_protocol, sv!("ipv6")) };
//|         }
//|         else
//|         {
        } else {
//|             tr_rpc_idle_done(idle_data, Error::INVALID_PARAMS, "invalid ip protocol string"sv);
            tr_rpc_idle_done(idle_data, Error::INVALID_PARAMS, sv!("invalid ip protocol string"));
//|             return;
            return;
//|         }
        }
//|     }
    }
//|
//|     auto options = tr_web::FetchOptions{
//|         url,
//|         [](tr_web::FetchResponse const& r) { onPortTested(r); },
//|         idle_data,
//|     };
    let mut options = tr_web__FetchOptions::new(
        &url,
        Box::new(|r: &tr_web__FetchResponse| onPortTested(r)),
        idle_data as *mut c_void,
        tr_web__FetchOptions::DefaultTimeoutSecs,
    );
//|     options.timeout_secs = TimeoutSecs;
    options.timeout_secs = TimeoutSecs;
//|     if (ip_proto)
//|     {
    if let Some(proto) = ip_proto {
//|         options.ip_proto = *ip_proto;
        options.ip_proto = proto;
//|     }
    }
//|     session->fetch(std::move(options));
    // SAFETY: session is the live session (raw receiver, D-115 a1)
    unsafe { tr_session::fetch(session, options) };
//| }
}
//|
//| // ---
//|
//| void onBlocklistFetched(tr_web::FetchResponse const& web_response)
//| {
pub(crate) fn onBlocklistFetched(web_response: &tr_web__FetchResponse) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const& [status, body, primary_ip, did_connect, did_timeout, user_data] = web_response;
    let status = web_response.status;
    let body = &web_response.body;
//|     auto* data = static_cast<struct tr_rpc_idle_data*>(user_data);
    let data = web_response.user_data as *mut tr_rpc_idle_data;
//|     auto* const session = data->session;
    // SAFETY: data is the idle record of this request, live until tr_rpc_idle_done (as upstream)
    let session = unsafe { (*data).session };
//|
//|     if (status != 200)
//|     {
    if status != 200 {
//|         // we failed to download the blocklist...
//|         tr_rpc_idle_done(
//|             data,
//|             Error::HTTP_ERROR,
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't fetch blocklist: {error} ({error_code})")),
//|                 fmt::arg("error", tr_webGetResponseStr(status)),
//|                 fmt::arg("error_code", status)));
        // we failed to download the blocklist...
        // [deviation: rpcimpl.251] fmt::format(fmt::runtime(_("…")), named args) becomes bformat! with positional args; `_()` is the identity and the literal is passed directly
        // SAFETY: tr_webGetResponseStr returns a static NUL-terminated message
        let msg = bformat!(
            "Couldn't fetch blocklist: {} ({})",
            // SAFETY: the C string returned is static (as upstream's string_view over it)
            shim::B(unsafe { cstr_to_sv(tr_webGetResponseStr(status)) }),
            status
        );
        tr_rpc_idle_done(data, Error::HTTP_ERROR, &msg);
//|         return;
        return;
//|     }
    }
//|
//|     // see if we need to decompress the content
//|     auto content = std::vector<char>{};
    let content: Vec<u8> = match blocklist_decompress(body) {
        Ok(content) => content,
        Err(()) => {
            tr_rpc_idle_done(data, Error::SYSTEM_ERROR, b"blocklist too large");
            return;
        }
    };
//|     content.resize(1024 * 128);
//|     for (;;)
//|     {
//|         auto decompressor = std::unique_ptr<libdeflate_decompressor, void (*)(libdeflate_decompressor*)>{
//|             libdeflate_alloc_decompressor(),
//|             libdeflate_free_decompressor
//|         };
//|         auto actual_size = size_t{};
//|         auto const decompress_result = libdeflate_gzip_decompress(
//|             decompressor.get(),
//|             std::data(body),
//|             std::size(body),
//|             std::data(content),
//|             std::size(content),
//|             &actual_size);
//|         switch (decompress_result)
//|         {
//|         case LIBDEFLATE_INSUFFICIENT_SPACE:
//|             // need a bigger buffer
//|             content.resize(content.size() * 2);
//|             continue;
//|
//|         case LIBDEFLATE_BAD_DATA:
//|             // couldn't decompress it; maybe we downloaded an uncompressed file
//|             content.assign(std::begin(body), std::end(body));
//|             break;
//|
//|         case LIBDEFLATE_SUCCESS:
//|             // shrink buffer to actual size
//|             content.resize(actual_size);
//|             break;
//|
//|         default:
//|             break;
//|         }
//|         break;
//|     }
//|
//|     // tr_blocklistSetContent needs a source file,
//|     // so save content into a tmpfile
//|     auto const filename = tr_pathbuf{ session->configDir(), "/blocklist.tmp"sv };
    // tr_blocklistSetContent needs a source file,
    // so save content into a tmpfile
    // SAFETY: session is the live session; configDir is a getter (as upstream)
    let config_dir = unsafe { (*session).configDir() };
    // [deviation: rpcimpl.253] `"/blocklist.tmp"sv` is a function-local constant (upstream position) so that the tr_pathbuf tuple constructor takes a `&[u8]` argument (precedent: blocklist.rs BinFileSuffix).
    const BlocklistTmpSuffix: &[u8] = b"/blocklist.tmp";
    let filename = tr_pathbuf::new__2((config_dir, &BlocklistTmpSuffix));
//|     if (auto error = tr_error{}; !tr_file_save(filename, content, &error))
//|     {
    let mut error = tr_error::new();
    if !tr_file_save(filename.sv(), &content, Some(&mut error)) {
//|         tr_rpc_idle_done(
//|             data,
//|             Error::SYSTEM_ERROR,
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't save '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
        // [deviation: rpcimpl.252] fmt::format(fmt::runtime(_("…")), named args) becomes bformat! with positional args; `_()` is the identity and the literal is passed directly
        let msg = bformat!(
            "Couldn't save '{}': {} ({})",
            shim::B(filename.sv()),
            shim::B(error.message()),
            error.code()
        );
        tr_rpc_idle_done(data, Error::SYSTEM_ERROR, &msg);
//|         return;
        return;
//|     }
    }
//|
//|     // feed it to the session and give the client a response
//|     auto const blocklist_size = tr_blocklistSetContent(session, filename);
    // feed it to the session and give the client a response
    let filename_c = shim::c_str(filename.sv());
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    let blocklist_size = unsafe { tr_blocklistSetContent(session, filename_c.as_ptr()) };
//|     data->args_out.try_emplace(TR_KEY_blocklist_size, blocklist_size);
    // SAFETY: as above
    unsafe { (*data).args_out.try_emplace(TR_KEY_blocklist_size, blocklist_size) };
//|     tr_sys_path_remove(filename);
    tr_sys_path_remove(filename_c.as_ptr(), None);
//|     tr_rpc_idle_done(data, Error::SUCCESS, {});
    tr_rpc_idle_done(data, Error::SUCCESS, &[]);
//| }
}
//|
//| void blocklistUpdate(tr_session* session, tr_variant::Map const& /*args_in*/, struct tr_rpc_idle_data* idle_data)
//| {
fn blocklistUpdate(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: *mut tr_rpc_idle_data) {
//|     session->fetch(
//|         {
//|             session->blocklistUrl(),
//|             [](tr_web::FetchResponse const& r) { onBlocklistFetched(r); },
//|             idle_data,
//|         });
    // SAFETY: session is the live session; blocklistUrl is a getter, and FetchOptions copies the URL
    let url = unsafe { (*session).blocklistUrl() };
    let options = tr_web__FetchOptions::new(
        url,
        Box::new(|r: &tr_web__FetchResponse| onBlocklistFetched(r)),
        idle_data as *mut c_void,
        tr_web__FetchOptions::DefaultTimeoutSecs,
    );
    // SAFETY: session is the live session (raw receiver, D-115 a1)
    unsafe { tr_session::fetch(session, options) };
//| }
}
//|
//| // ---
//|
//| void add_torrent_impl(struct tr_rpc_idle_data* data, tr_ctor& ctor)
//| {
fn add_torrent_impl(data: *mut tr_rpc_idle_data, ctor: &mut tr_ctor) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     tr_torrent* duplicate_of = nullptr;
    let mut duplicate_of: *mut tr_torrent = std::ptr::null_mut();
//|     tr_torrent* tor = tr_torrentNew(&ctor, &duplicate_of);
    let tor = tr_torrentNew(Some(&mut *ctor), Some(&mut duplicate_of));
//|
//|     if (tor == nullptr && duplicate_of == nullptr)
    if tor.is_null() && duplicate_of.is_null() {
//|     {
//|         tr_rpc_idle_done(data, Error::CORRUPT_TORRENT, {});
        // SAFETY: the idle record is live until tr_rpc_idle_done consumes it (as upstream)
        unsafe { tr_rpc_idle_done(data, Error::CORRUPT_TORRENT, &[]) };
//|         return;
        return;
//|     }
    }
//|
//|     static auto constexpr Fields = std::array<tr_quark, 3U>{
    const Fields: [tr_quark; 3] = [
//|         TR_KEY_id,
        TR_KEY_id,
//|         TR_KEY_name,
        TR_KEY_name,
//|         TR_KEY_hash_string,
        TR_KEY_hash_string,
//|     };
    ];
//|     if (duplicate_of != nullptr)
    if !duplicate_of.is_null() {
//|     {
//|         data->args_out.try_emplace(
        // SAFETY: pointer is live for the duration of this RPC call (as upstream)
        unsafe {
//|             TR_KEY_torrent_duplicate,
            (*data).args_out.try_emplace(
                TR_KEY_torrent_duplicate,
//|             make_torrent_info(duplicate_of, TrFormat::Object, std::data(Fields), std::size(Fields)));
                make_torrent_info(duplicate_of, TrFormat::Object, Fields.as_ptr(), Fields.len()),
            );
        };
//|         tr_rpc_idle_done(data, Error::SUCCESS, {});
        // SAFETY: the idle record is live until tr_rpc_idle_done consumes it (as upstream)
        unsafe { tr_rpc_idle_done(data, Error::SUCCESS, &[]) };
//|         return;
        return;
//|     }
    }
//|
//|     data->session->rpcNotify(TR_RPC_TORRENT_ADDED, tor);
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    unsafe { tr_session::rpcNotify((*data).session, TR_RPC_TORRENT_ADDED, tor) };
//|     data->args_out.try_emplace(
    // SAFETY: pointer is live for the duration of this RPC call (as upstream)
    unsafe {
//|         TR_KEY_torrent_added,
        (*data).args_out.try_emplace(
            TR_KEY_torrent_added,
//|         make_torrent_info(tor, TrFormat::Object, std::data(Fields), std::size(Fields)));
            make_torrent_info(tor, TrFormat::Object, Fields.as_ptr(), Fields.len()),
        );
    };
//|     tr_rpc_idle_done(data, Error::SUCCESS, {});
    // SAFETY: the idle record is live until tr_rpc_idle_done consumes it (as upstream)
    unsafe { tr_rpc_idle_done(data, Error::SUCCESS, &[]) };
//| }
}
//|
//| struct add_torrent_idle_data
//| {
//|     add_torrent_idle_data(tr_rpc_idle_data* data_in, tr_ctor&& ctor_in)
//|         : data{ data_in }
//|         , ctor{ std::move(ctor_in) }
//|     {
//|     }
//|
//|     tr_rpc_idle_data* data;
// [no-equivalent: field; see struct add_torrent_idle_data below]
//|     tr_ctor ctor;
// [no-equivalent: field; see struct add_torrent_idle_data below]
//| };
pub struct add_torrent_idle_data {
    pub data: *mut tr_rpc_idle_data,
    pub ctor: tr_ctor,
}
impl add_torrent_idle_data {
    pub fn new(data_in: *mut tr_rpc_idle_data, ctor_in: tr_ctor) -> Self {
        Self { data: data_in, ctor: ctor_in }
    }
}
//|
//| void onMetadataFetched(tr_web::FetchResponse const& web_response)
//| {
fn onMetadataFetched(web_response: &tr_web__FetchResponse) {
//|     auto const& [status, body, primary_ip, did_connect, did_timeout, user_data] = web_response;
    let status = web_response.status;
    let body = &web_response.body;
    let user_data = web_response.user_data;
//|     auto* data = static_cast<struct add_torrent_idle_data*>(user_data);
    let data = user_data as *mut add_torrent_idle_data;
//|
//|     tr_logAddTrace(
//|         fmt::format(
//|             "torrentAdd: HTTP response code was {} ({}); response length was {} bytes",
//|             status,
//|             tr_webGetResponseStr(status),
//|             std::size(body)));
    // [deviation: rpcimpl.300]
    // SAFETY: tr_webGetResponseStr returns a static NUL-terminated string
    let response_str = unsafe { cstr_to_sv(tr_webGetResponseStr(status)) };
    // [deviation: rpcimpl.300]
    tr_logAddTrace!(bformat!(
        "torrentAdd: HTTP response code was {} ({}); response length was {} bytes",
        status,
        shim::B(response_str),
        body.len()
    ));
//|
//|     if (status == 200 || status == 221) /* http or ftp success.. */
    if status == 200 || status == 221 {
//|     {
//|         data->ctor.set_metainfo(body);
        // SAFETY: data is the live idle record of this request (as upstream's `data->`)
        unsafe { (*data).ctor.set_metainfo(body, None) };
//|         add_torrent_impl(data->data, data->ctor);
        // SAFETY: data is the live idle record of this request (as upstream's `data->`)
        unsafe { add_torrent_impl((*data).data, &mut (*data).ctor) };
//|     }
    }
//|     else
    else {
//|     {
//|         tr_rpc_idle_done(
        // SAFETY: pointer is live for the duration of this RPC call (as upstream)
        unsafe {
//|             data->data,
            tr_rpc_idle_done(
                (*data).data,
//|             JsonRpc::Error::HTTP_ERROR,
                Error::HTTP_ERROR,
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't fetch torrent: {error} ({error_code})")),
//|                 fmt::arg("error", tr_webGetResponseStr(status)),
//|                 fmt::arg("error_code", status)));
                // [deviation: rpcimpl.300] named runtime arguments via shim::fmt_runtime (same bytes)
                &shim::fmt_runtime(
                    __!(b"Couldn't fetch torrent: {error} ({error_code})"),
                    &[
                        ("error", &shim::B(cstr_to_sv(tr_webGetResponseStr(status))) as &dyn std::fmt::Display),
                        ("error_code", &status as &dyn std::fmt::Display),
                    ],
                ),
            );
        };
//|     }
    }
//|
//|     delete data;
    // SAFETY: data is the idle record allocated with Box::into_raw for this request and is freed exactly once here (upstream delete)
    unsafe { drop(Box::from_raw(data)) };
//| }
}
//|
//| bool isCurlURL(std::string_view url)
//| {
fn isCurlURL(url: &[u8]) -> bool {
//|     auto constexpr Schemes = std::array<std::string_view, 4>{ "http"sv, "https"sv, "ftp"sv, "sftp"sv };
    const Schemes: [&[u8]; 4] = [b"http", b"https", b"ftp", b"sftp"];
//|     auto const parsed = tr_urlParse(url);
    let parsed = tr_urlParse(url);
//|     return parsed && std::find(std::begin(Schemes), std::end(Schemes), parsed->scheme) != std::end(Schemes);
    // SAFETY: pointer is live for the duration of this RPC call (as upstream)
    return parsed.is_some_and(|p| Schemes.contains(&unsafe { &*p.scheme }));
//| }
}
//|
//| [[nodiscard]] auto file_list_from_list(tr_variant::Vector const& idx_vec)
//| {
fn file_list_from_list(idx_vec: &tr_variant__Vector) -> Vec<tr_file_index_t> {
//|     auto const n_files = std::size(idx_vec);
    let n_files = idx_vec.len();
//|     auto files = std::vector<tr_file_index_t>{};
    let mut files: Vec<tr_file_index_t> = Vec::new();
//|     files.reserve(n_files);
    files.reserve(n_files);
//|     for (auto const& idx_var : idx_vec)
    for idx_var in idx_vec.iter() {
//|     {
//|         if (auto const val = idx_var.value_if<int64_t>())
        if let Some(val) = idx_var.value_if__2::<i64>() {
//|         {
//|             files.emplace_back(static_cast<tr_file_index_t>(*val));
            if let Ok(i) = tr_file_index_t::try_from(val) {
                files.push(i); // out-of-range values are rejected by torrent_add_check_args
            }
//|         }
        }
//|     }
    }
//|     return files;
    files
//| }
}
// [deviation: rpcimpl.503] BUG-19 (A05-B3): numeric torrent-add arguments are range-checked before a torrent is created.
fn torrent_add_check_args(args: &tr_variant__Map) -> Result<(), ErrorInfo> {
    if let Some(v) = args.value_if::<i64>(TR_KEY_peer_limit) {
        arg_in_range::<u16>(v, TR_KEY_peer_limit)?;
    }
    if let Some(v) = args.value_if::<i64>(TR_KEY_bandwidth_priority) {
        arg_priority(v, TR_KEY_bandwidth_priority)?;
    }
    if let Some(v) = args.value_if::<i64>(TR_KEY_sequential_download_from_piece) {
        arg_in_range::<tr_piece_index_t>(v, TR_KEY_sequential_download_from_piece)?;
    }
    for key in [TR_KEY_files_unwanted, TR_KEY_files_wanted, TR_KEY_priority_low, TR_KEY_priority_normal, TR_KEY_priority_high] {
        if let Some(vec) = args.find_if__2::<tr_variant__Vector>(key) {
            for item in vec.iter() {
                if let Some(v) = item.value_if__2::<i64>() {
                    arg_in_range::<tr_file_index_t>(v, key)?;
                }
            }
        }
    }
    Ok(())
}

//|
//| void torrentAdd(tr_session* session, tr_variant::Map const& args_in, tr_rpc_idle_data* idle_data)
//| {
fn torrentAdd(session: *mut tr_session, args_in: &tr_variant__Map, idle_data: *mut tr_rpc_idle_data) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     TR_ASSERT(idle_data != nullptr);
    TR_ASSERT!(!idle_data.is_null());
//|
//|     auto const filename = args_in.value_if<std::string_view>(TR_KEY_filename).value_or(""sv);
    let filename = args_in.value_if::<&[u8]>(TR_KEY_filename).unwrap_or(&[]);
//|     auto const metainfo_base64 = args_in.value_if<std::string_view>(TR_KEY_metainfo).value_or(""sv);
    let metainfo_base64 = args_in.value_if::<&[u8]>(TR_KEY_metainfo).unwrap_or(&[]);
//|     if (std::empty(filename) && std::empty(metainfo_base64))
    // [deviation: rpcimpl.503] the numeric arguments are range-checked here too (one error path, one tr_rpc_idle_done call)
    let bad_args = if filename.is_empty() && metainfo_base64.is_empty() {
        Some((Error::INVALID_PARAMS, b"no filename or metainfo specified".to_vec()))
    } else {
        torrent_add_check_args(args_in).err()
    };
    if let Some((code, msg)) = bad_args {
//|     {
//|         tr_rpc_idle_done(idle_data, Error::INVALID_PARAMS, "no filename or metainfo specified"sv);
        // SAFETY: the idle record is live until tr_rpc_idle_done consumes it (as upstream)
        unsafe { tr_rpc_idle_done(idle_data, code, &msg) };
//|         return;
        return;
//|     }
    }
//|
//|     auto const download_dir = args_in.value_if<std::string_view>(TR_KEY_download_dir);
    let download_dir = args_in.value_if::<&[u8]>(TR_KEY_download_dir);
//|     if (download_dir && tr_sys_path_is_relative(*download_dir))
    if download_dir.is_some_and(|d| tr_sys_path_is_relative(d)) {
//|     {
//|         tr_rpc_idle_done(idle_data, Error::PATH_NOT_ABSOLUTE, "download directory path is not absolute"sv);
        // SAFETY: the idle record is live until tr_rpc_idle_done consumes it (as upstream)
        unsafe { tr_rpc_idle_done(idle_data, Error::PATH_NOT_ABSOLUTE, b"download directory path is not absolute") };
//|         return;
        return;
//|     }
    }
//|
//|     auto ctor = tr_ctor{ session };
    // SAFETY: session is the live session the request handler runs on.
    let mut ctor = tr_ctor::new(unsafe { &*session });

//|
//|     // set the optional parameters
//|
//|     auto const cookies = args_in.value_if<std::string_view>(TR_KEY_cookies).value_or(""sv);
    let cookies = args_in.value_if::<&[u8]>(TR_KEY_cookies).unwrap_or(&[]);
//|
//|     if (download_dir && !std::empty(*download_dir))
    if let Some(dir) = download_dir.filter(|d| !d.is_empty()) {
//|     {
//|         ctor.set_download_dir(TR_FORCE, *download_dir);
        ctor.set_download_dir(TR_FORCE, dir);
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<bool>(TR_KEY_paused))
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_paused) {
//|     {
//|         ctor.set_paused(TR_FORCE, *val);
        ctor.set_paused(TR_FORCE, val);
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<int64_t>(TR_KEY_peer_limit); val)
    if let Some(val) = args_in.value_if::<i64>(TR_KEY_peer_limit) {
//|     {
//|         ctor.set_peer_limit(TR_FORCE, static_cast<uint16_t>(*val));
        ctor.set_peer_limit(TR_FORCE, u16::try_from(val).unwrap_or_default()); // validated by torrent_add_check_args
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<int64_t>(TR_KEY_bandwidth_priority); val)
    if let Some(val) = args_in.value_if::<i64>(TR_KEY_bandwidth_priority) {
//|     {
//|         ctor.set_bandwidth_priority(static_cast<tr_priority_t>(*val));
        ctor.set_bandwidth_priority(tr_priority_t(i8::try_from(val).unwrap_or_default())); // validated by torrent_add_check_args
//|     }
    }
//|
//|     if (auto const val = args_in.find_if<tr_variant::Vector>(TR_KEY_files_unwanted); val != nullptr)
    if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_files_unwanted) {
//|     {
//|         auto const files = file_list_from_list(*val);
        let files = file_list_from_list(val);
//|         ctor.set_files_wanted(std::data(files), std::size(files), false);
        ctor.set_files_wanted(&files, false);
//|     }
    }
//|
//|     if (auto const val = args_in.find_if<tr_variant::Vector>(TR_KEY_files_wanted); val != nullptr)
    if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_files_wanted) {
//|     {
//|         auto const files = file_list_from_list(*val);
        let files = file_list_from_list(val);
//|         ctor.set_files_wanted(std::data(files), std::size(files), true);
        ctor.set_files_wanted(&files, true);
//|     }
    }
//|
//|     if (auto const val = args_in.find_if<tr_variant::Vector>(TR_KEY_priority_low); val != nullptr)
    if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_priority_low) {
//|     {
//|         auto const files = file_list_from_list(*val);
        let files = file_list_from_list(val);
//|         ctor.set_file_priorities(std::data(files), std::size(files), TR_PRI_LOW);
        ctor.set_file_priorities(&files, TR_PRI_LOW);
//|     }
    }
//|
//|     if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_priority_normal); val != nullptr)
    if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_priority_normal) {
//|     {
//|         auto const files = file_list_from_list(*val);
        let files = file_list_from_list(val);
//|         ctor.set_file_priorities(std::data(files), std::size(files), TR_PRI_NORMAL);
        ctor.set_file_priorities(&files, TR_PRI_NORMAL);
//|     }
    }
//|
//|     if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_priority_high); val != nullptr)
    if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_priority_high) {
//|     {
//|         auto const files = file_list_from_list(*val);
        let files = file_list_from_list(val);
//|         ctor.set_file_priorities(std::data(files), std::size(files), TR_PRI_HIGH);
        ctor.set_file_priorities(&files, TR_PRI_HIGH);
//|     }
    }
//|
//|     if (auto const* val = args_in.find_if<tr_variant::Vector>(TR_KEY_labels); val != nullptr)
    if let Some(val) = args_in.find_if__2::<tr_variant__Vector>(TR_KEY_labels) {
//|     {
//|         auto [labels, err, errmsg] = make_labels(*val);
        let (labels, err, errmsg) = make_labels(val);
//|
//|         if (err != Error::SUCCESS)
        if err != Error::SUCCESS {
//|         {
//|             tr_rpc_idle_done(idle_data, err, errmsg);
            // SAFETY: the idle record is live until tr_rpc_idle_done consumes it (as upstream)
            unsafe { tr_rpc_idle_done(idle_data, err, &errmsg) };
//|             return;
            return;
//|         }
        }
//|
//|         ctor.set_labels(std::move(labels));
        ctor.set_labels(labels);
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<bool>(TR_KEY_sequential_download); val)
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_sequential_download) {
//|     {
//|         ctor.set_sequential_download(TR_FORCE, *val);
        ctor.set_sequential_download(TR_FORCE, val);
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<int64_t>(TR_KEY_sequential_download_from_piece); val)
    if let Some(val) = args_in.value_if::<i64>(TR_KEY_sequential_download_from_piece) {
//|     {
//|         ctor.set_sequential_download_from_piece(TR_FORCE, *val);
        ctor.set_sequential_download_from_piece(TR_FORCE, tr_piece_index_t::try_from(val).unwrap_or_default()); // validated by torrent_add_check_args
//|     }
    }
//|
//|     tr_logAddTrace(fmt::format("torrentAdd: filename is '{}'", filename));
    // [deviation: rpcimpl.301]
    tr_logAddTrace!(bformat!("torrentAdd: filename is '{}'", shim::B(filename)));
    // [deviation: rpcimpl.301]
//|
//|     if (isCurlURL(filename))
    if isCurlURL(filename) {
//|     {
//|         auto* const d = new add_torrent_idle_data{ idle_data, std::move(ctor) };
        let d = Box::into_raw(Box::new(add_torrent_idle_data::new(idle_data, ctor)));
//|         auto options = tr_web::FetchOptions{
//|             filename,
//|             [](tr_web::FetchResponse const& r) { onMetadataFetched(r); },
//|             d,
//|         };
        let mut options = tr_web__FetchOptions::new(
            filename,
            Box::new(|r: &tr_web__FetchResponse| onMetadataFetched(r)),
            d as *mut c_void,
            tr_web__FetchOptions::DefaultTimeoutSecs,
        );
//|         options.cookies = cookies;
        options.cookies = Some(cookies.to_vec());
//|         session->fetch(std::move(options));
        // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
        unsafe { tr_session::fetch(session, options) };
//|         return;
        return;
//|     }
    }
//|
//|     auto ok = false;
    let mut ok = false;
//|
//|     if (std::empty(filename))
    if filename.is_empty() {
//|     {
//|         ok = ctor.set_metainfo(tr_base64_decode(metainfo_base64));
        ok = ctor.set_metainfo(&tr_base64_decode(metainfo_base64), None);
//|     }
    }
//|     else if (tr_sys_path_exists(tr_pathbuf{ filename }))
    else if tr_sys_path_exists__2(&tr_pathbuf::new__2((&filename,)), None) {
//|     {
//|         ok = ctor.set_metainfo_from_file(filename);
        ok = ctor.set_metainfo_from_file(filename, None);
//|     }
    }
//|     else
    else {
//|     {
//|         ok = ctor.set_metainfo_from_magnet_link(filename);
        ok = ctor.set_metainfo_from_magnet_link(filename, None);
//|     }
    }
//|
//|     if (!ok)
    if !ok {
//|     {
//|         tr_rpc_idle_done(idle_data, Error::UNRECOGNIZED_INFO, {});
        // SAFETY: the idle record is live until tr_rpc_idle_done consumes it (as upstream)
        unsafe { tr_rpc_idle_done(idle_data, Error::UNRECOGNIZED_INFO, &[]) };
//|         return;
        return;
//|     }
    }
//|
//|     add_torrent_impl(idle_data, ctor);
    add_torrent_impl(idle_data, &mut ctor);
//| }
}
//|
//| // ---
//|
//| void add_strings_from_var(std::set<std::string_view>& strings, tr_variant const& var)
//| {
fn add_strings_from_var<'a>(strings: &mut BTreeSet<&'a [u8]>, var: &'a tr_variant) {
//|     if (auto const val = var.value_if<std::string_view>())
    if let Some(val) = var.value_if__2::<&[u8]>() {
//|     {
//|         strings.insert(*val);
        strings.insert(val);
//|         return;
        return;
//|     }
    }
//|
//|     if (auto const* val = var.get_if<tr_variant::Vector>(); val != nullptr)
    if let Some(val) = var.get_if__2::<tr_variant__Vector>() {
//|     {
//|         for (auto const& vecvar : *val)
        for vecvar in val.iter() {
//|         {
//|             add_strings_from_var(strings, vecvar);
            add_strings_from_var(strings, vecvar);
//|         }
        }
//|     }
    }
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> groupGet(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& args_out)
//| {
fn groupGet(session: *mut tr_session, args_in: &tr_variant__Map, args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto names = std::set<std::string_view>{};
    let mut names: BTreeSet<&[u8]> = BTreeSet::new();
//|     if (auto const iter = args_in.find(TR_KEY_name); iter != std::end(args_in))
    let iter = args_in.find__2(TR_KEY_name);
    if iter != args_in.size() {
//|     {
//|         add_strings_from_var(names, iter->second);
        add_strings_from_var(&mut names, &args_in.entry_at(iter).1);
//|     }
    }
//|
//|     auto groups_vec = tr_variant::Vector{};
    let mut groups_vec: tr_variant__Vector = Vec::new();
//|     for (auto const& [name, group] : session->bandwidthGroups())
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    for (name, group) in unsafe { (*session).bandwidthGroups() }.iter() {
//|     {
//|         if (names.empty() || names.count(name.sv()) > 0U)
        if names.is_empty() || names.contains(&name.sv()) {
//|         {
//|             auto const limits = group->get_limits();
            let group = group.as_deref().unwrap();
            let limits = group.get_limits();
//|             auto group_map = tr_variant::Map{ 6U };
            let mut group_map = tr_variant__Map::new__2(6);
//|             group_map.try_emplace(TR_KEY_honors_session_limits, group->are_parent_limits_honored(TR_UP));
            group_map.try_emplace(TR_KEY_honors_session_limits, group.are_parent_limits_honored(TR_UP));
//|             group_map.try_emplace(TR_KEY_name, name.sv());
            group_map.try_emplace(TR_KEY_name, name.sv());
//|             group_map.try_emplace(TR_KEY_speed_limit_down, static_cast<int64_t>(limits.down_limit.count(Speed::Units::KByps)));
            group_map.try_emplace(TR_KEY_speed_limit_down, limits.down_limit.count(SpeedUnits::KByps) as i64);
//|             group_map.try_emplace(TR_KEY_speed_limit_down_enabled, limits.down_limited);
            group_map.try_emplace(TR_KEY_speed_limit_down_enabled, limits.down_limited);
//|             group_map.try_emplace(TR_KEY_speed_limit_up, static_cast<int64_t>(limits.up_limit.count(Speed::Units::KByps)));
            group_map.try_emplace(TR_KEY_speed_limit_up, limits.up_limit.count(SpeedUnits::KByps) as i64);
//|             group_map.try_emplace(TR_KEY_speed_limit_up_enabled, limits.up_limited);
            group_map.try_emplace(TR_KEY_speed_limit_up_enabled, limits.up_limited);
//|             groups_vec.emplace_back(std::move(group_map));
            groups_vec.push(tr_variant::new__2(group_map));
//|         }
        }
//|     }
    }
//|     args_out.try_emplace(TR_KEY_group, std::move(groups_vec));
    args_out.try_emplace(TR_KEY_group, groups_vec);
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    return (Error::SUCCESS, Vec::new());
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> groupSet(
//|     tr_session* session,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& /*args_out*/)
//| {
fn groupSet(session: *mut tr_session, args_in: &tr_variant__Map, _args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const name = tr_strv_strip(args_in.value_if<std::string_view>(TR_KEY_name).value_or(""sv));
    let name = tr_strv_strip(args_in.value_if::<&[u8]>(TR_KEY_name).unwrap_or(&[]));
//|     if (std::empty(name))
    if name.is_empty() {
//|     {
//|         return { Error::INVALID_PARAMS, "No group name given"s };
        return (Error::INVALID_PARAMS, b"No group name given".to_vec());
//|     }
    }
//|
//|     auto& group = session->getBandwidthGroup(name);
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    let group = unsafe { (*session).getBandwidthGroup(name) };
//|     auto limits = group.get_limits();
    let mut limits = group.get_limits();
//|
//|     if (auto const val = args_in.value_if<bool>(TR_KEY_speed_limit_down_enabled); val)
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_speed_limit_down_enabled) {
//|     {
//|         limits.down_limited = *val;
        limits.down_limited = val;
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<bool>(TR_KEY_speed_limit_up_enabled); val)
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_speed_limit_up_enabled) {
//|     {
//|         limits.up_limited = *val;
        limits.up_limited = val;
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<int64_t>(TR_KEY_speed_limit_down); val)
    if let Some(val) = args_in.value_if::<i64>(TR_KEY_speed_limit_down) {
//|     {
//|         limits.down_limit = Speed{ *val, Speed::Units::KByps };
        limits.down_limit = Speed::new__3(val, SpeedUnits::KByps);
//|     }
    }
//|
//|     if (auto const val = args_in.value_if<int64_t>(TR_KEY_speed_limit_up); val)
    if let Some(val) = args_in.value_if::<i64>(TR_KEY_speed_limit_up) {
//|     {
//|         limits.up_limit = Speed{ *val, Speed::Units::KByps };
        limits.up_limit = Speed::new__3(val, SpeedUnits::KByps);
//|     }
    }
//|
//|     group.set_limits(limits);
    group.set_limits(&limits);
//|
//|     if (auto const val = args_in.value_if<bool>(TR_KEY_honors_session_limits); val)
    if let Some(val) = args_in.value_if::<bool>(TR_KEY_honors_session_limits) {
//|     {
//|         group.honor_parent_limits(TR_UP, *val);
        group.honor_parent_limits(TR_UP, val);
//|         group.honor_parent_limits(TR_DOWN, *val);
        group.honor_parent_limits(TR_DOWN, val);
//|     }
    }
//|
//|     return { Error::SUCCESS, {} };
    return (Error::SUCCESS, Vec::new());
//| }
}
//|
//| // ---
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> sessionStats(
//|     tr_session* session,
//|     tr_variant::Map const& /*args_in*/,
//|     tr_variant::Map& args_out)
//| {
fn sessionStats(session: *mut tr_session, _args_in: &tr_variant__Map, args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const make_stats_map = [](auto const& stats)
//|     {
    let make_stats_map = |stats: &tr_session_stats| {
//|         auto stats_map = tr_variant::Map{ 5U };
        let mut stats_map = tr_variant__Map::new__2(5);
//|         stats_map.try_emplace(TR_KEY_downloaded_bytes, stats.downloadedBytes);
        stats_map.try_emplace(TR_KEY_downloaded_bytes, stats.downloadedBytes);
//|         stats_map.try_emplace(TR_KEY_files_added, stats.filesAdded);
        stats_map.try_emplace(TR_KEY_files_added, stats.filesAdded);
//|         stats_map.try_emplace(TR_KEY_seconds_active, stats.secondsActive);
        stats_map.try_emplace(TR_KEY_seconds_active, stats.secondsActive);
//|         stats_map.try_emplace(TR_KEY_session_count, stats.sessionCount);
        stats_map.try_emplace(TR_KEY_session_count, stats.sessionCount);
//|         stats_map.try_emplace(TR_KEY_uploaded_bytes, stats.uploadedBytes);
        stats_map.try_emplace(TR_KEY_uploaded_bytes, stats.uploadedBytes);
//|         return stats_map;
        stats_map
//|     };
    };
//|
//|     auto const& torrents = session->torrents();
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    let torrents = unsafe { (*session).torrents() };
//|     auto const total = std::size(torrents);
    let total = torrents.size();
//|     auto const n_running = std::count_if(
//|         std::begin(torrents),
//|         std::end(torrents),
//|         [](auto const* tor) { return tor->is_running(); });
    // SAFETY: pointer is live for the duration of this RPC call (as upstream)
    let n_running = torrents.iter().filter(|tor| unsafe { (*(**tor)).is_running() }).count();
//|
//|     args_out.reserve(std::size(args_out) + 7U);
    args_out.reserve(args_out.size().wrapping_add(7));
//|     args_out.try_emplace(TR_KEY_active_torrent_count, n_running);
    args_out.try_emplace(TR_KEY_active_torrent_count, n_running);
//|     args_out.try_emplace(TR_KEY_cumulative_stats, make_stats_map(session->stats().cumulative()));
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    args_out.try_emplace(TR_KEY_cumulative_stats, make_stats_map(&unsafe { (*session).stats() }.cumulative()));
//|     args_out.try_emplace(TR_KEY_current_stats, make_stats_map(session->stats().current()));
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    args_out.try_emplace(TR_KEY_current_stats, make_stats_map(&unsafe { (*session).stats() }.current()));
//|     args_out.try_emplace(TR_KEY_download_speed, session->piece_speed(TR_DOWN).base_quantity());
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    args_out.try_emplace(TR_KEY_download_speed, unsafe { (*session).piece_speed(TR_DOWN) }.base_quantity());
//|     args_out.try_emplace(TR_KEY_paused_torrent_count, total - n_running);
    args_out.try_emplace(TR_KEY_paused_torrent_count, total.wrapping_sub(n_running));
//|     args_out.try_emplace(TR_KEY_torrent_count, total);
    args_out.try_emplace(TR_KEY_torrent_count, total);
//|     args_out.try_emplace(TR_KEY_upload_speed, session->piece_speed(TR_UP).base_quantity());
    // SAFETY: session is the live session of this RPC call (as upstream's `session->`)
    args_out.try_emplace(TR_KEY_upload_speed, unsafe { (*session).piece_speed(TR_UP) }.base_quantity());
//|
//|     return { JsonRpc::Error::SUCCESS, {} };
    return (Error::SUCCESS, Vec::new());
//| }
}
//|
//| [[nodiscard]] auto values_get_units()
//| {
fn values_get_units() -> tr_variant {
//|     using namespace libtransmission::Values;
    // [no-equivalent: using-directive]
//|
//|     auto const make_units_vec = [](auto const& units)
//|     {
    fn make_units_vec<U: Values__UnitsEnum>(units: &Config__Units<U>) -> tr_variant__Vector {
//|         auto units_vec = tr_variant::Vector{};
        let mut units_vec: tr_variant__Vector = Vec::new();
//|         for (size_t i = 0;; ++i)
        let mut i: usize = 0;
//|         {
        loop {
//|             auto const display_name = units.display_name(i);
            let display_name = units.display_name(i);
//|             if (std::empty(display_name))
            if display_name.is_empty() {
//|             {
//|                 break;
                break;
//|             }
            }
//|             units_vec.emplace_back(tr_variant::unmanaged_string(display_name));
            // [deviation: rpcimpl.507] copies: unmanaged_string() takes only static data (VARIANT-B2)
            units_vec.push(tr_variant::new__2(display_name));
//|         }
            i = i.wrapping_add(1);
        }
//|         return units_vec;
        units_vec
//|     };
    }
//|
//|     auto units_map = tr_variant::Map{ 6U };
    let mut units_map = tr_variant__Map::new__2(6);
//|     units_map.try_emplace(TR_KEY_memory_bytes, Memory::units().base());
    units_map.try_emplace(TR_KEY_memory_bytes, Memory::units().base());
//|     units_map.try_emplace(TR_KEY_memory_units, make_units_vec(Memory::units()));
    units_map.try_emplace(TR_KEY_memory_units, make_units_vec(Memory::units()));
//|     units_map.try_emplace(TR_KEY_size_bytes, Storage::units().base());
    units_map.try_emplace(TR_KEY_size_bytes, Storage::units().base());
//|     units_map.try_emplace(TR_KEY_size_units, make_units_vec(Storage::units()));
    units_map.try_emplace(TR_KEY_size_units, make_units_vec(Storage::units()));
//|     units_map.try_emplace(TR_KEY_speed_bytes, Speed::units().base());
    units_map.try_emplace(TR_KEY_speed_bytes, Speed::units().base());
//|     units_map.try_emplace(TR_KEY_speed_units, make_units_vec(Speed::units()));
    units_map.try_emplace(TR_KEY_speed_units, make_units_vec(Speed::units()));
//|     return tr_variant{ std::move(units_map) };
    tr_variant::new__2(units_map)
//| }
}
//|
//| using ErrorInfo = std::pair<JsonRpc::Error::Code, std::string>;
pub type ErrorInfo = (Error::Code, Vec<u8>);
//| auto const error_none = ErrorInfo{ JsonRpc::Error::SUCCESS, {} };
const error_none: ErrorInfo = (Error::SUCCESS, Vec::new());
//|
//| using SessionGetter = std::function<tr_variant(tr_session const& src)>;
// [deviation: rpcimpl.451] getter is not nullable: every table entry has one
pub type SessionGetter = Box<dyn Fn(&tr_session) -> tr_variant + Send + Sync>;
//| using SessionSetter = std::function<void(tr_session& tgt, tr_variant const&, ErrorInfo& err)>;
// [deviation: rpcimpl.450]
pub type SessionSetter = Option<Box<dyn Fn(&mut tr_session, &tr_variant, &mut ErrorInfo) + Send + Sync>>;
//| using SessionAccessors = std::pair<SessionGetter, SessionSetter>;
pub type SessionAccessors = (SessionGetter, SessionSetter);
//|
//| [[nodiscard]] auto& session_accessors()
fn session_accessors() -> &'static std::collections::BTreeMap<tr_quark, SessionAccessors> {
//| {
//|     static auto map = small::max_size_map<tr_quark, SessionAccessors, 64U>{};
// [deviation: rpcimpl.501] the table is built once inside the LazyLock initialiser (no is_empty re-check, no raw pointer); accessors are `Fn`, so shared access suffices
static MAP_STORAGE: std::sync::LazyLock<std::collections::BTreeMap<tr_quark, SessionAccessors>> = std::sync::LazyLock::new(|| {
let mut map = std::collections::BTreeMap::<tr_quark, SessionAccessors>::new();
//|
//|     if (!std::empty(map))
//|     {
//|         return map;
//|     }
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_alt_speed_down,
TR_KEY_alt_speed_down).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetAltSpeed_KBps(&src, TR_DOWN); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetAltSpeed_KBps(src as *const tr_session, TR_DOWN) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetAltSpeed_KBps(&tgt, TR_DOWN, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_alt_speed_down), err) { unsafe { tr_sessionSetAltSpeed_KBps(tgt as *mut tr_session, TR_DOWN, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_alt_speed_enabled,
TR_KEY_alt_speed_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionUsesAltSpeed(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionUsesAltSpeed(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionUseAltSpeed(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionUseAltSpeed(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_alt_speed_time_begin,
TR_KEY_alt_speed_time_begin).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetAltSpeedBegin(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetAltSpeedBegin(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetAltSpeedBegin(&tgt, static_cast<size_t>(*val));
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_alt_speed_time_begin), err) { unsafe { tr_sessionSetAltSpeedBegin(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_alt_speed_time_day,
TR_KEY_alt_speed_time_day).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetAltSpeedDay(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetAltSpeedDay(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetAltSpeedDay(&tgt, static_cast<tr_sched_day>(*val));
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<u8>(val, TR_KEY_alt_speed_time_day), err) { unsafe { tr_sessionSetAltSpeedDay(tgt as *mut tr_session, tr_sched_day(v)) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_alt_speed_time_enabled,
TR_KEY_alt_speed_time_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionUsesAltSpeedTime(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionUsesAltSpeedTime(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionUseAltSpeedTime(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionUseAltSpeedTime(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_alt_speed_time_end,
TR_KEY_alt_speed_time_end).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetAltSpeedEnd(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetAltSpeedEnd(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetAltSpeedEnd(&tgt, static_cast<size_t>(*val));
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_alt_speed_time_end), err) { unsafe { tr_sessionSetAltSpeedEnd(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_alt_speed_up,
TR_KEY_alt_speed_up).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetAltSpeed_KBps(&src, TR_UP); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetAltSpeed_KBps(src as *const tr_session, TR_UP) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetAltSpeed_KBps(&tgt, TR_UP, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_alt_speed_up), err) { unsafe { tr_sessionSetAltSpeed_KBps(tgt as *mut tr_session, TR_UP, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_anti_brute_force_enabled,
TR_KEY_anti_brute_force_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetAntiBruteForceEnabled(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetAntiBruteForceEnabled(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetAntiBruteForceEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetAntiBruteForceEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_anti_brute_force_threshold,
TR_KEY_anti_brute_force_threshold).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetAntiBruteForceThreshold(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetAntiBruteForceThreshold(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetAntiBruteForceThreshold(&tgt, static_cast<int>(*val));
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_positive_i32(val, TR_KEY_anti_brute_force_threshold), err) { unsafe { tr_sessionSetAntiBruteForceThreshold(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_blocklist_enabled,
TR_KEY_blocklist_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.blocklist_enabled(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.blocklist_enabled()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tgt.set_blocklist_enabled(*val);
tgt.set_blocklist_enabled(val);
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_blocklist_size,
TR_KEY_blocklist_size).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_blocklistGetRuleCount(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_blocklistGetRuleCount(src as *const tr_session) }) }),
//|         nullptr);
None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_blocklist_url,
TR_KEY_blocklist_url).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.blocklistUrl(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.blocklistUrl().clone()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<std::string_view>())
if let Some(val) = src.value_if__2::<&[u8]>() {
//|             {
//|                 tgt.setBlocklistUrl(*val);
tgt.setBlocklistUrl(val);
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_cache_size_mib,
TR_KEY_cache_size_mib).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionGetCacheLimit_MB(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionGetCacheLimit_MB(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetCacheLimit_MB(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_cache_size_mib), err) { unsafe { tr_sessionSetCacheLimit_MB(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(TR_KEY_config_dir, [](tr_session const& src) -> tr_variant { return src.configDir(); }, nullptr);
// [deviation: rpcimpl.350]
map.entry(TR_KEY_config_dir).or_insert((Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.configDir().clone()) }), None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_default_trackers,
TR_KEY_default_trackers).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.defaultTrackersStr(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.defaultTrackersStr().clone()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<std::string_view>())
if let Some(val) = src.value_if__2::<&[u8]>() {
//|             {
//|                 tgt.setDefaultTrackers(*val);
// BUG-16b (D-653): raw receiver, no `&mut tr_session` live across the announcer re-entry
// SAFETY: `tgt` is the live session; it is not used after the raw pointer is derived
unsafe { tr_session::setDefaultTrackers__raw(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_dht_enabled,
TR_KEY_dht_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.allowsDHT(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.allowsDHT()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetDHTEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetDHTEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_download_dir,
TR_KEY_download_dir).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.downloadDir(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.downloadDir().clone()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& err)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const download_dir = src.value_if<std::string_view>())
if let Some(download_dir) = src.value_if__2::<&[u8]>() {
//|             {
//|                 if (tr_sys_path_is_relative(*download_dir))
if tr_sys_path_is_relative(download_dir) {
//|                 {
//|                     err = { JsonRpc::Error::PATH_NOT_ABSOLUTE, "download directory path is not absolute"s };
*err = (Error::PATH_NOT_ABSOLUTE, b"download directory path is not absolute".to_vec());
//|                 }
//|                 else if (!std::empty(*download_dir))
} else if !download_dir.is_empty() {
//|                 {
//|                     tgt.setDownloadDir(*download_dir);
tgt.setDownloadDir(download_dir);
//|                 }
}
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_download_dir_free_space,
TR_KEY_download_dir_free_space).or_insert((
//|         [](tr_session const& src) -> tr_variant
//|         { return tr_sys_path_get_capacity(src.downloadDir()).value_or(tr_sys_path_capacity{}).free; },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(tr_sys_path_get_capacity(src.downloadDir()).unwrap_or(tr_sys_path_capacity::new()).free) }),
//|         nullptr);
None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_download_queue_enabled,
TR_KEY_download_queue_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.queueEnabled(TR_DOWN); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.queueEnabled(TR_DOWN)) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetQueueEnabled(&tgt, TR_DOWN, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetQueueEnabled(tgt as *mut tr_session, TR_DOWN, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_download_queue_size,
TR_KEY_download_queue_size).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.queueSize(TR_DOWN); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.queueSize(TR_DOWN)) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetQueueSize(&tgt, TR_DOWN, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_download_queue_size), err) { unsafe { tr_sessionSetQueueSize(tgt as *mut tr_session, TR_DOWN, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_encryption,
TR_KEY_encryption).or_insert((
//|         [](tr_session const& src) { return src.serialize_encryption_mode(); },
Box::new(|src: &tr_session| -> tr_variant { src.serialize_encryption_mode() }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& err)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (!tgt.deserialize_encryption_mode(src))
if !tgt.deserialize_encryption_mode(src) {
//|             {
//|                 err = { JsonRpc::Error::INVALID_PARAMS, R"(must be one of "preferred", "required" or "allowed")"s };
*err = (Error::INVALID_PARAMS, b"must be one of \"preferred\", \"required\" or \"allowed\"".to_vec());
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_idle_seeding_limit,
TR_KEY_idle_seeding_limit).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.idleLimitMinutes(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.idleLimitMinutes()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetIdleLimit(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<u16>(val, TR_KEY_idle_seeding_limit), err) { unsafe { tr_sessionSetIdleLimit(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_idle_seeding_limit_enabled,
TR_KEY_idle_seeding_limit_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.isIdleLimited(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.isIdleLimited()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetIdleLimited(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetIdleLimited(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_incomplete_dir,
TR_KEY_incomplete_dir).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.incompleteDir(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.incompleteDir().clone()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& err)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const dir = src.value_if<std::string_view>())
if let Some(dir) = src.value_if__2::<&[u8]>() {
//|             {
//|                 if (tr_sys_path_is_relative(*dir))
if tr_sys_path_is_relative(dir) {
//|                 {
//|                     err = { JsonRpc::Error::PATH_NOT_ABSOLUTE, "incomplete torrents directory path is not absolute"s };
*err = (Error::PATH_NOT_ABSOLUTE, b"incomplete torrents directory path is not absolute".to_vec());
//|                 }
//|                 else if (!std::empty(*dir))
} else if !dir.is_empty() {
//|                 {
//|                     tgt.setIncompleteDir(*dir);
tgt.setIncompleteDir(dir);
//|                 }
}
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_incomplete_dir_enabled,
TR_KEY_incomplete_dir_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.useIncompleteDir(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.useIncompleteDir()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tgt.useIncompleteDir(*val);
tgt.useIncompleteDir__2(val);
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_lpd_enabled,
TR_KEY_lpd_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.allowsLPD(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.allowsLPD()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetLPDEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetLPDEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_peer_limit_global,
TR_KEY_peer_limit_global).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.peerLimit(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.peerLimit()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetPeerLimit(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<u16>(val, TR_KEY_peer_limit_global), err) { unsafe { tr_sessionSetPeerLimit(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_peer_limit_per_torrent,
TR_KEY_peer_limit_per_torrent).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.peerLimitPerTorrent(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.peerLimitPerTorrent()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetPeerLimitPerTorrent(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<u16>(val, TR_KEY_peer_limit_per_torrent), err) { unsafe { tr_sessionSetPeerLimitPerTorrent(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_peer_port,
TR_KEY_peer_port).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.advertisedPeerPort().host(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.advertisedPeerPort().host()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetPeerPort(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<u16>(val, TR_KEY_peer_port), err) { unsafe { tr_sessionSetPeerPort(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_peer_port_random_on_start,
TR_KEY_peer_port_random_on_start).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.isPortRandom(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.isPortRandom()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetPeerPortRandomOnStart(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetPeerPortRandomOnStart(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_pex_enabled,
TR_KEY_pex_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.allows_pex(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.allows_pex()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetPexEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetPexEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_port_forwarding_enabled,
TR_KEY_port_forwarding_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return tr_sessionIsPortForwardingEnabled(&src); },
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(unsafe { tr_sessionIsPortForwardingEnabled(src as *const tr_session) }) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetPortForwardingEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetPortForwardingEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_preferred_transports,
TR_KEY_preferred_transports).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.save_preferred_transports(); },
Box::new(|src: &tr_session| -> tr_variant { src.save_preferred_transports() }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& err)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (!tgt.load_preferred_transports(src))
if !tgt.load_preferred_transports(src) {
//|             {
//|                 err = { JsonRpc::Error::INVALID_PARAMS, R"(the list must be unique with the values "utp" or "tcp")" };
*err = (Error::INVALID_PARAMS, b"the list must be unique with the values \"utp\" or \"tcp\"".to_vec());
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_queue_stalled_enabled,
TR_KEY_queue_stalled_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.queueStalledEnabled(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.queueStalledEnabled()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetQueueStalledEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetQueueStalledEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_queue_stalled_minutes,
TR_KEY_queue_stalled_minutes).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.queueStalledMinutes(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.queueStalledMinutes()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetQueueStalledMinutes(&tgt, static_cast<int>(*val));
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_positive_i32(val, TR_KEY_queue_stalled_minutes), err) { unsafe { tr_sessionSetQueueStalledMinutes(tgt as *mut tr_session, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_rename_partial_files,
TR_KEY_rename_partial_files).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.isIncompleteFileNamingEnabled(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.isIncompleteFileNamingEnabled()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetIncompleteFileNamingEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetIncompleteFileNamingEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_reqq,
TR_KEY_reqq).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.reqq(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.reqq()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tgt.set_reqq(*val);
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_reqq), err) { tgt.set_reqq(v); }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(TR_KEY_rpc_version, [](tr_session const& /*src*/) -> tr_variant { return RpcVersion; }, nullptr);
// [deviation: rpcimpl.350]
map.entry(TR_KEY_rpc_version).or_insert((Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(RpcVersion) }), None));
//|
//|     map.try_emplace(TR_KEY_rpc_version_minimum, [](tr_session const& /*src*/) -> tr_variant { return RpcVersionMin; }, nullptr);
// [deviation: rpcimpl.350]
map.entry(TR_KEY_rpc_version_minimum).or_insert((Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(RpcVersionMin) }), None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_rpc_version_semver,
TR_KEY_rpc_version_semver).or_insert((
//|         [](tr_session const& /*src*/) -> tr_variant { return tr_variant::unmanaged_string(TrRpcVersionSemver); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::unmanaged_string(TrRpcVersionSemver.as_bytes()) }),
//|         nullptr);
None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_seed_ratio_limit,
TR_KEY_seed_ratio_limit).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.desiredRatio(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.desiredRatio()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<double>())
if let Some(val) = src.value_if__2::<f64>() {
//|             {
//|                 tr_sessionSetRatioLimit(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetRatioLimit(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_seed_ratio_limited,
TR_KEY_seed_ratio_limited).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.isRatioLimited(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.isRatioLimited()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetRatioLimited(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetRatioLimited(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_seed_queue_enabled,
TR_KEY_seed_queue_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.queueEnabled(TR_UP); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.queueEnabled(TR_UP)) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetQueueEnabled(&tgt, TR_UP, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetQueueEnabled(tgt as *mut tr_session, TR_UP, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_seed_queue_size,
TR_KEY_seed_queue_size).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.queueSize(TR_UP); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.queueSize(TR_UP)) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tr_sessionSetQueueSize(&tgt, TR_UP, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
if let Some(v) = arg_or_err(arg_in_range::<usize>(val, TR_KEY_seed_queue_size), err) { unsafe { tr_sessionSetQueueSize(tgt as *mut tr_session, TR_UP, v) }; }
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_sequential_download,
TR_KEY_sequential_download).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.sequential_download(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.sequential_download()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tgt.set_sequential_download(*val);
tgt.set_sequential_download(val);
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(TR_KEY_session_id, [](tr_session const& src) -> tr_variant { return src.sessionId(); }, nullptr);
// [deviation: rpcimpl.350]
map.entry(TR_KEY_session_id).or_insert((Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(&src.sessionId()[..]) }), None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_speed_limit_down,
TR_KEY_speed_limit_down).or_insert((
//|         [](tr_session const& src) -> tr_variant
//|         { return static_cast<int64_t>(src.speed_limit(TR_DOWN).count(Speed::Units::KByps)); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.speed_limit(TR_DOWN).count(SpeedUnits::KByps) as i64) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tgt.set_speed_limit(TR_DOWN, Speed{ *val, Speed::Units::KByps });
tgt.set_speed_limit(TR_DOWN, Speed::new__3(val, SpeedUnits::KByps));
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_speed_limit_down_enabled,
TR_KEY_speed_limit_down_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.is_speed_limited(TR_DOWN); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.is_speed_limited(TR_DOWN)) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionLimitSpeed(&tgt, TR_DOWN, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionLimitSpeed(tgt as *mut tr_session, TR_DOWN, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_speed_limit_up,
TR_KEY_speed_limit_up).or_insert((
//|         [](tr_session const& src) -> tr_variant
//|         { return static_cast<int64_t>(src.speed_limit(TR_UP).count(Speed::Units::KByps)); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.speed_limit(TR_UP).count(SpeedUnits::KByps) as i64) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<int64_t>())
if let Some(val) = src.value_if__2::<i64>() {
//|             {
//|                 tgt.set_speed_limit(TR_UP, Speed{ *val, Speed::Units::KByps });
tgt.set_speed_limit(TR_UP, Speed::new__3(val, SpeedUnits::KByps));
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_speed_limit_up_enabled,
TR_KEY_speed_limit_up_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.is_speed_limited(TR_UP); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.is_speed_limited(TR_UP)) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionLimitSpeed(&tgt, TR_UP, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionLimitSpeed(tgt as *mut tr_session, TR_UP, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_start_added_torrents,
TR_KEY_start_added_torrents).or_insert((
//|         [](tr_session const& src) -> tr_variant { return !src.shouldPauseAddedTorrents(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(!src.shouldPauseAddedTorrents()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetPaused(&tgt, !*val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetPaused(tgt as *mut tr_session, !val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(TR_KEY_tcp_enabled, [](tr_session const& src) -> tr_variant { return src.allowsTCP(); }, nullptr);
// [deviation: rpcimpl.350]
map.entry(TR_KEY_tcp_enabled).or_insert((Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.allowsTCP()) }), None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_trash_original_torrent_files,
TR_KEY_trash_original_torrent_files).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.shouldDeleteSource(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.shouldDeleteSource()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetDeleteSource(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetDeleteSource(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(TR_KEY_units, [](tr_session const& /*src*/) -> tr_variant { return values_get_units(); }, nullptr);
// [deviation: rpcimpl.350]
map.entry(TR_KEY_units).or_insert((Box::new(|src: &tr_session| -> tr_variant { values_get_units() }), None));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_utp_enabled,
TR_KEY_utp_enabled).or_insert((
//|         [](tr_session const& src) -> tr_variant { return src.allowsUTP(); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::new__2(src.allowsUTP()) }),
//|         [](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(|tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|         {
//|             if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|             {
//|                 tr_sessionSetUTPEnabled(&tgt, *val);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionSetUTPEnabled(tgt as *mut tr_session, val) };
//|             }
}
//|         });
}))));
//|
//|     map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|         TR_KEY_version,
TR_KEY_version).or_insert((
//|         [](tr_session const& /*src*/) -> tr_variant { return tr_variant::unmanaged_string(LONG_VERSION_STRING); },
Box::new(|src: &tr_session| -> tr_variant { tr_variant::unmanaged_string(LONG_VERSION_STRING) }),
//|         nullptr);
None));
//|
//|     for (auto const& row : tr_session::Scripts)
for row in tr_session::Scripts.iter() {
//|     {
//|         auto const script = row.script;
let script = row.script;
//|
//|         map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|             row.enabled_key,
row.enabled_key).or_insert((
//|             [script](tr_session const& src) -> tr_variant { return src.useScript(script); },
Box::new(move |src: &tr_session| -> tr_variant { tr_variant::new__2(src.useScript__2(script)) }),
//|             [script](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(move |tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|             {
//|                 if (auto const val = src.value_if<bool>())
if let Some(val) = src.value_if__2::<bool>() {
//|                 {
//|                     tgt.useScript(script, *val);
tgt.useScript(script, val);
//|                 }
}
//|             });
}))));
//|
//|         map.try_emplace(
// [deviation: rpcimpl.350]
map.entry(
//|             row.filename_key,
row.filename_key).or_insert((
//|             [script](tr_session const& src) -> tr_variant { return src.script(script); },
Box::new(move |src: &tr_session| -> tr_variant { tr_variant::new__2(src.script(script).clone()) }),
//|             [script](tr_session& tgt, tr_variant const& src, ErrorInfo& /*err*/)
Some(Box::new(move |tgt: &mut tr_session, src: &tr_variant, _err: &mut ErrorInfo| {
//|             {
//|                 if (auto const val = src.value_if<std::string_view>())
if let Some(val) = src.value_if__2::<&[u8]>() {
//|                 {
//|                     tgt.setScript(script, *val);
tgt.setScript(script, val);
//|                 }
}
//|             });
}))));
//|     }
}
//|
//|     return map;
map
});
&MAP_STORAGE
//| }
}
impl tr_variant__Val for tr_sched_day {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//|
//| [[nodiscard]] auto get_session_fields(tr_variant::Vector const* fields_vec)
//| {
fn get_session_fields(fields_vec: Option<&tr_variant__Vector>) -> BTreeSet<tr_quark> {
//|     auto fields = std::set<tr_quark>{};
let mut fields = BTreeSet::<tr_quark>::new();
//|
//|     if (fields_vec != nullptr)
//|     {
if let Some(fields_vec) = fields_vec {
//|         for (auto const& field_var : *fields_vec)
//|         {
for field_var in fields_vec.iter() {
//|             if (auto const field_name = field_var.value_if<std::string_view>())
//|             {
if let Some(field_name) = field_var.value_if__2::<&[u8]>() {
//|                 if (auto const field_id = tr_quark_lookup(*field_name); field_id)
//|                 {
if let Some(field_id) = tr_quark_lookup(field_name) {
//|                     fields.insert(*field_id);
fields.insert(field_id);
//|                 }
}
//|             }
}
//|         }
}
//|     }
}
//|
//|     if (std::empty(fields)) // no fields specified; get them all
//|     {
if fields.is_empty() {
//|         for (auto const& [key, accessor] : session_accessors())
//|         {
for (key, _accessor) in session_accessors().iter() {
//|             fields.insert(key);
fields.insert(*key);
//|         }
}
//|     }
}
//|
//|     return fields;
return fields;
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> sessionSet(
//|     tr_session* session,
//|     tr_variant::Map const& params,
//|     tr_variant::Map& /*result*/)
//| {
fn sessionSet(session: *mut tr_session, params: &tr_variant__Map, result: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const& accessors = session_accessors();
let accessors = session_accessors();
//|
//|     auto err = error_none;
let mut err = error_none;
//|
//|     for (auto const& [key, val] : params)
//|     {
for (key, val) in params.iter() {
//|         if (auto const iter = accessors.find(key); iter != std::end(accessors))
//|         {
if let Some(iter) = accessors.get(key) {
//|             if (auto const& [getter, setter] = iter->second; setter)
//|             {
let (getter, setter) = iter;
            if let Some(setter) = setter.as_ref() {
//|                 setter(*session, val, err);
// SAFETY: session is the caller's live session, as upstream
                (setter)(unsafe { &mut *session }, val, &mut err);
//|             }
}
//|         }
}
//|
//|         if (err != error_none)
//|         {
if err != error_none {
//|             break;
break;
//|         }
}
//|     }
}
//|
//|     session->rpcNotify(TR_RPC_SESSION_CHANGED, nullptr);
// SAFETY: session is the caller's live session, as upstream
unsafe { tr_session::rpcNotify(session, TR_RPC_SESSION_CHANGED, std::ptr::null_mut()) };
//|     return err;
return err;
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> sessionGet(
//|     tr_session* session,
//|     tr_variant::Map const& params,
//|     tr_variant::Map& result)
//| {
fn sessionGet(session: *mut tr_session, params: &tr_variant__Map, result: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     auto const& accessors = session_accessors();
let accessors = session_accessors();
//|
//|     for (auto const key : get_session_fields(params.find_if<tr_variant::Vector>(TR_KEY_fields)))
//|     {
for key in get_session_fields(params.find_if__2::<tr_variant__Vector>(TR_KEY_fields)) {
//|         if (auto const iter = accessors.find(key); iter != std::end(accessors))
//|         {
if let Some(iter) = accessors.get(&key) {
//|             if (auto const& [getter, setter] = iter->second; getter)
//|             {
// [deviation: rpcimpl.451]
let (getter, setter) = iter;
            {
//|                 result.try_emplace(key, getter(*session));
// SAFETY: session is the caller's live session, as upstream
                result.try_emplace(key, (getter)(unsafe { &*session }));
//|             }
}
//|         }
}
//|     }
}
//|
//|     return error_none;
return error_none;
//| }
}
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> freeSpace(
//|     tr_session* /*session*/,
//|     tr_variant::Map const& args_in,
//|     tr_variant::Map& args_out)
//| {
fn freeSpace(session: *mut tr_session, args_in: &tr_variant__Map, args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto const path = args_in.value_if<std::string_view>(TR_KEY_path);
let path = args_in.value_if::<&[u8]>(TR_KEY_path);
//|     if (!path)
//|     {
if path.is_none() {
//|         return { Error::INVALID_PARAMS, "directory path argument is missing"s };
return (Error::INVALID_PARAMS, b"directory path argument is missing".to_vec());
//|     }
}
//|
//|     if (tr_sys_path_is_relative(*path))
//|     {
if tr_sys_path_is_relative(path.unwrap()) {
//|         return { Error::PATH_NOT_ABSOLUTE, "directory path is not absolute"s };
return (Error::PATH_NOT_ABSOLUTE, b"directory path is not absolute".to_vec());
//|     }
}
//|
//|     // get the free space
//|     auto const old_errno = errno;
let old_errno = shim::errno();
//|     auto error = tr_error{};
let mut error = tr_error::new();
//|     auto const capacity = tr_sys_path_get_capacity(*path, &error);
let capacity = match tr_sys_path_get_capacity(path.unwrap()) { Ok(c) => Some(c), Err(e) => { error = e; None } };
//|     errno = old_errno;
shim::set_errno(old_errno);
//|
//|     // response
//|     args_out.try_emplace(TR_KEY_path, *path);
args_out.try_emplace(TR_KEY_path, path.unwrap());
//|     args_out.try_emplace(TR_KEY_size_bytes, capacity ? capacity->free : -1);
args_out.try_emplace(TR_KEY_size_bytes, capacity.as_ref().map_or(-1, |c| c.free));
//|     args_out.try_emplace(TR_KEY_total_size, capacity ? capacity->total : -1);
args_out.try_emplace(TR_KEY_total_size, capacity.as_ref().map_or(-1, |c| c.total));
//|
//|     if (error)
//|     {
if error.operator_bool() {
//|         return { Error::SYSTEM_ERROR, tr_strerror(error.code()) };
return (Error::SYSTEM_ERROR, tr_strerror(error.code()));
//|     }
}
//|     return { Error::SUCCESS, {} };
return (Error::SUCCESS, Vec::new());
//| }
}
//|
//| // ---
//|
//| [[nodiscard]] std::pair<JsonRpc::Error::Code, std::string> sessionClose(
//|     tr_session* session,
//|     tr_variant::Map const& /*args_in*/,
//|     tr_variant::Map& /*args_out*/)
//| {
fn sessionClose(session: *mut tr_session, args_in: &tr_variant__Map, args_out: &mut tr_variant__Map) -> (Error::Code, Vec<u8>) {
//|     session->rpcNotify(TR_RPC_SESSION_CLOSE, nullptr);
// SAFETY: session is the caller's live session, as upstream
unsafe { tr_session::rpcNotify(session, TR_RPC_SESSION_CLOSE, std::ptr::null_mut()) };
//|     return { JsonRpc::Error::SUCCESS, {} };
return (Error::SUCCESS, Vec::new());
//| }
}
//|
//| // ---
//|
//| using SyncHandler = std::pair<JsonRpc::Error::Code, std::string> (*)(tr_session*, tr_variant::Map const&, tr_variant::Map&);
type SyncHandler = Option<fn(*mut tr_session, &tr_variant__Map, &mut tr_variant__Map) -> (Error::Code, Vec<u8>)>;
fn sync_handler_some(f: fn(*mut tr_session, &tr_variant__Map, &mut tr_variant__Map) -> (Error::Code, Vec<u8>)) -> SyncHandler { Some(f) }
//|
//| auto const sync_handlers = small::max_size_map<tr_quark, std::pair<SyncHandler, bool /*has_side_effects*/>, 20U>{ {
static sync_handlers: std::sync::LazyLock<BTreeMap<tr_quark, (SyncHandler, bool)>> = std::sync::LazyLock::new(|| BTreeMap::<tr_quark, (SyncHandler, bool)>::from([
//|     { TR_KEY_free_space, { freeSpace, false } },
(TR_KEY_free_space, (sync_handler_some(freeSpace), false)),
//|     { TR_KEY_group_get, { groupGet, false } },
(TR_KEY_group_get, (sync_handler_some(groupGet), false)),
//|     { TR_KEY_group_set, { groupSet, true } },
(TR_KEY_group_set, (sync_handler_some(groupSet), true)),
//|     { TR_KEY_queue_move_bottom, { queueMoveBottom, true } },
(TR_KEY_queue_move_bottom, (sync_handler_some(queueMoveBottom), true)),
//|     { TR_KEY_queue_move_down, { queueMoveDown, true } },
(TR_KEY_queue_move_down, (sync_handler_some(queueMoveDown), true)),
//|     { TR_KEY_queue_move_top, { queueMoveTop, true } },
(TR_KEY_queue_move_top, (sync_handler_some(queueMoveTop), true)),
//|     { TR_KEY_queue_move_up, { queueMoveUp, true } },
(TR_KEY_queue_move_up, (sync_handler_some(queueMoveUp), true)),
//|     { TR_KEY_session_close, { sessionClose, true } },
(TR_KEY_session_close, (sync_handler_some(sessionClose), true)),
//|     { TR_KEY_session_get, { sessionGet, false } },
(TR_KEY_session_get, (sync_handler_some(sessionGet), false)),
//|     { TR_KEY_session_set, { sessionSet, true } },
(TR_KEY_session_set, (sync_handler_some(sessionSet), true)),
//|     { TR_KEY_session_stats, { sessionStats, false } },
(TR_KEY_session_stats, (sync_handler_some(sessionStats), false)),
//|     { TR_KEY_torrent_get, { torrentGet, false } },
(TR_KEY_torrent_get, (sync_handler_some(torrentGet), false)),
//|     { TR_KEY_torrent_reannounce, { torrentReannounce, true } },
(TR_KEY_torrent_reannounce, (sync_handler_some(torrentReannounce), true)),
//|     { TR_KEY_torrent_remove, { torrentRemove, true } },
(TR_KEY_torrent_remove, (sync_handler_some(torrentRemove), true)),
//|     { TR_KEY_torrent_set, { torrentSet, true } },
(TR_KEY_torrent_set, (sync_handler_some(torrentSet), true)),
//|     { TR_KEY_torrent_set_location, { torrentSetLocation, true } },
(TR_KEY_torrent_set_location, (sync_handler_some(torrentSetLocation), true)),
//|     { TR_KEY_torrent_start, { torrentStart, true } },
(TR_KEY_torrent_start, (sync_handler_some(torrentStart), true)),
//|     { TR_KEY_torrent_start_now, { torrentStartNow, true } },
(TR_KEY_torrent_start_now, (sync_handler_some(torrentStartNow), true)),
//|     { TR_KEY_torrent_stop, { torrentStop, true } },
(TR_KEY_torrent_stop, (sync_handler_some(torrentStop), true)),
//|     { TR_KEY_torrent_verify, { torrentVerify, true } },
(TR_KEY_torrent_verify, (sync_handler_some(torrentVerify), true)),
//| } };
]));
//|
//| using AsyncHandler = void (*)(tr_session*, tr_variant::Map const&, tr_rpc_idle_data*);
type AsyncHandler = Option<fn(*mut tr_session, &tr_variant__Map, *mut tr_rpc_idle_data)>;
fn async_handler_some(f: fn(*mut tr_session, &tr_variant__Map, *mut tr_rpc_idle_data)) -> AsyncHandler { Some(f) }
//|
//| auto const async_handlers = small::max_size_map<tr_quark, std::pair<AsyncHandler, bool /*has_side_effects*/>, 4U>{ {
static async_handlers: std::sync::LazyLock<BTreeMap<tr_quark, (AsyncHandler, bool)>> = std::sync::LazyLock::new(|| BTreeMap::<tr_quark, (AsyncHandler, bool)>::from([
//|     { TR_KEY_blocklist_update, { blocklistUpdate, true } },
(TR_KEY_blocklist_update, (async_handler_some(blocklistUpdate), true)),
//|     { TR_KEY_port_test, { portTest, false } },
(TR_KEY_port_test, (async_handler_some(portTest), false)),
//|     { TR_KEY_torrent_add, { torrentAdd, true } },
(TR_KEY_torrent_add, (async_handler_some(torrentAdd), true)),
//|     { TR_KEY_torrent_rename_path, { torrentRenamePath, true } },
(TR_KEY_torrent_rename_path, (async_handler_some(torrentRenamePath), true)),
//| } };
]));
//|
//| void noop_response_callback(tr_session* /*session*/, tr_variant&& /*response*/)
//| {
fn noop_response_callback(session: *mut tr_session, response: tr_variant) {
//| }
}
//|
//| void tr_rpc_request_exec_impl(tr_session* session, tr_variant& request, tr_rpc_response_func&& callback, bool is_batch)
//| {
fn tr_rpc_request_exec_impl(session: *mut tr_session, request: &mut tr_variant, mut callback: Option<tr_rpc_response_func>, is_batch: bool) {
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     if (!callback)
//|     {
if callback.is_none() {
//|         callback = noop_response_callback;
callback = Some(Box::new(noop_response_callback));
//|     }
}
//|
//|     auto const* map = request.get_if<tr_variant::Map>();
let mut map = request.get_if::<tr_variant__Map>().map(|m| &*m);
//|     if (map == nullptr)
//|     {
if map.is_none() {
//|         callback(
//|             session,
//|             build_response(
//|                 Error::INVALID_REQUEST,
//|                 nullptr,
//|                 Error::build_data(is_batch ? "request must be an Object"sv : "request must be an Array or Object"sv, {})));
(callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::INVALID_REQUEST, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(if is_batch { sv!("request must be an Object") } else { sv!("request must be an Array or Object") }, tr_variant__Map::new()), true)));
//|         return;
return;
//|     }
}
//|
//|     auto is_jsonrpc = false;
let mut is_jsonrpc = false;
//|     if (auto jsonrpc = map->value_if<std::string_view>(TR_KEY_jsonrpc); jsonrpc == Version)
//|     {
let jsonrpc = map.unwrap().value_if::<&[u8]>(TR_KEY_jsonrpc); if jsonrpc == Some(Version) {
//|         is_jsonrpc = true;
is_jsonrpc = true;
//|     }
//|     else if (jsonrpc || is_batch)
//|     {
} else if jsonrpc.is_some() || is_batch {
//|         callback(
//|             session,
//|             build_response(Error::INVALID_REQUEST, nullptr, Error::build_data("JSON-RPC version is not 2.0"sv, {})));
(callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::INVALID_REQUEST, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(sv!("JSON-RPC version is not 2.0"), tr_variant__Map::new()), true)));
//|         return;
return;
//|     }
//|     else
//|     {
} else {
//|         libtransmission::api_compat::convert_incoming_data(request);
api_compat::convert_incoming_data(request);
//|         map = request.get_if<tr_variant::Map>();
map = request.get_if::<tr_variant__Map>().map(|m| &*m);
//|         TR_ASSERT(map != nullptr);
TR_ASSERT!(map.is_some());
//|         if (map == nullptr)
//|         {
if map.is_none() {
//|             auto response = tr_variant::Map{ 2U };
let mut response = tr_variant__Map::new__2(2);
//|             response.try_emplace(TR_KEY_arguments, tr_variant::Map{});
response.try_emplace(TR_KEY_arguments, tr_variant__Map::new());
//|             response.try_emplace(
//|                 TR_KEY_result,
//|                 tr_variant::unmanaged_string(
//|                     "bug in api-compat, please report a bug at https://github.com/transmission/transmission/issues"sv));
response.try_emplace(TR_KEY_result, tr_variant::unmanaged_string(sv!("bug in api-compat, please report a bug at https://github.com/transmission/transmission/issues")));
//|             callback(session, std::move(response));
(callback.as_mut().unwrap())(session, tr_variant::new__2(response));
//|             return;
return;
//|         }
}
//|     }
}
//|
//|     auto const empty_params = tr_variant::Map{};
let empty_params = tr_variant__Map::new();
//|     auto const* params = map->find_if<tr_variant::Map>(TR_KEY_params);
let mut params = map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_params);
//|     if (params == nullptr)
//|     {
if params.is_none() {
//|         params = &empty_params;
params = Some(&empty_params);
//|     }
}
//|
//|     auto const method_name = map->value_if<std::string_view>(TR_KEY_method).value_or(""sv);
let method_name = map.unwrap().value_if::<&[u8]>(TR_KEY_method).unwrap_or(sv!(""));
//|     auto const method_key = tr_quark_new(method_name);
let method_key = tr_quark_new(method_name);
//|
//|     auto* const data = new tr_rpc_idle_data{};
// [deviation: rpcimpl.402]
    let data: *mut tr_rpc_idle_data = Box::into_raw(Box::new(tr_rpc_idle_data { id: tr_variant::default(), session: std::ptr::null_mut(), args_out: tr_variant__Map::new(), callback: Box::new(noop_response_callback), is_jsonrpc: false }));
//|     data->session = session;
// SAFETY: data was just allocated and is not shared yet
unsafe { (*data).session = session; }
//|     data->is_jsonrpc = is_jsonrpc;
// SAFETY: data was just allocated and is not shared yet
unsafe { (*data).is_jsonrpc = is_jsonrpc; }
//|     data->callback = std::move(callback);
// SAFETY: data was just allocated and is not shared yet
unsafe { (*data).callback = callback.unwrap(); }
//|
//|     if (auto iter = map->find(TR_KEY_id); iter != std::end(*map))
//|     {
let iter = map.unwrap().find__2(TR_KEY_id); if iter != map.unwrap().end__2() {
//|         tr_variant const& id = iter->second;
let id: &tr_variant = &map.unwrap().entry_at(iter).1;
//|         if (!is_valid_id(id))
//|         {
if !is_valid_id(id) {
//|             data->id = nullptr;
// SAFETY: data was just allocated and is not shared yet
unsafe { (*data).id.operator_assign(shim::nullptr_t); }
//|             tr_rpc_idle_done(data, Error::INVALID_REQUEST, "id type must be String, Number, or Null"sv);
tr_rpc_idle_done(data, Error::INVALID_REQUEST, sv!("id type must be String, Number, or Null"));
//|             return;
return;
//|         }
}
//|         data->id.merge(id);
// SAFETY: data was just allocated and is not shared yet
unsafe { (*data).id.merge(id); }
//|     }
}
//|
//|     auto const is_notification = is_jsonrpc && !data->id.has_value();
// SAFETY: data is the live idle record of this request (as upstream's `data->`)
let is_notification = is_jsonrpc && !unsafe { (*data).id.has_value() };
//|
//|     if (auto const handler = async_handlers.find(method_key); handler != std::end(async_handlers))
//|     {
if let Some(handler) = async_handlers.get(&method_key) {
//|         auto const& [func, has_side_effects] = handler->second;
let (func, has_side_effects) = handler;
//|         if (is_notification && !has_side_effects)
//|         {
if is_notification && !*has_side_effects {
//|             tr_rpc_idle_done(data, Error::SUCCESS, {});
tr_rpc_idle_done(data, Error::SUCCESS, &[]);
//|             return;
return;
//|         }
}
//|
//|         func(session, *params, data);
(func.unwrap())(session, params.unwrap(), data);
//|         return;
return;
//|     }
}
//|
//|     if (auto const handler = sync_handlers.find(method_key); handler != std::end(sync_handlers))
//|     {
if let Some(handler) = sync_handlers.get(&method_key) {
//|         auto const& [func, has_side_effects] = handler->second;
let (func, has_side_effects) = handler;
//|         if (is_notification && !has_side_effects)
//|         {
if is_notification && !*has_side_effects {
//|             tr_rpc_idle_done(data, Error::SUCCESS, {});
tr_rpc_idle_done(data, Error::SUCCESS, &[]);
//|             return;
return;
//|         }
}
//|
//|         auto const [err, errmsg] = func(session, *params, data->args_out);
// SAFETY: data is the live idle record of this request (as upstream's `data->`)
let (err, errmsg) = (func.unwrap())(session, params.unwrap(), unsafe { &mut (*data).args_out });
//|         tr_rpc_idle_done(data, err, errmsg);
tr_rpc_idle_done(data, err, &errmsg);
//|         return;
return;
//|     }
}
//|
//|     // couldn't find a handler
//|     tr_rpc_idle_done(data, Error::METHOD_NOT_FOUND, {});
tr_rpc_idle_done(data, Error::METHOD_NOT_FOUND, &[]);
//| }
}
//|
//| void tr_rpc_request_exec_batch(tr_session* session, tr_variant::Vector& requests, tr_rpc_response_func&& callback)
//| {
fn tr_rpc_request_exec_batch(session: *mut tr_session, requests: &mut tr_variant__Vector, callback: Option<tr_rpc_response_func>) {
    // [deviation: rpcimpl.505] BUG-19 (A05-B15): a None callback is the no-op default on every path
    let callback = callback.or_else(|| Some(Box::new(noop_response_callback)));
//|     auto const n_requests = std::size(requests);
let n_requests = requests.len();
// [deviation: rpcimpl.502]
// [p6-fix: UB-rpc-401] an empty batch has no request to trigger the callback; answer it once with Invalid Request (JSON-RPC 2.0)
if n_requests == 0 { let mut callback = callback; (callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::INVALID_REQUEST, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(sv!("batch must not be empty"), tr_variant__Map::new()), true))); return; } // [p6-fix: UB-rpc-401]
//|     auto responses = std::make_shared<tr_variant::Vector>(n_requests);
let responses = shim::make_shared((0..n_requests).map(|_| tr_variant::default()).collect::<tr_variant__Vector>());
//|     auto n_responses = std::make_shared<size_t>();
let n_responses = shim::make_shared(0usize);
//|     auto cb = std::make_shared<tr_rpc_response_func>(std::move(callback));
let cb = shim::make_shared(callback);
//|
//|     for (size_t i = 0U; i < n_requests; ++i)
//|     {
let mut i: usize = 0; while i < n_requests {
        let responses_c = responses.clone();
        let n_responses_c = n_responses.clone();
        let cb_c = cb.clone();
//|         tr_rpc_request_exec_impl(
//|             session,
//|             requests[i],
//|             [responses, n_requests, n_responses, i, cb](tr_session* s, tr_variant&& response)
//|             {
tr_rpc_request_exec_impl(session, &mut requests[i], Some(Box::new(move |s: *mut tr_session, response: tr_variant| {
//|                 (*responses)[i] = std::move(response);
// SAFETY: responses_c shares the vector with the other requests' closures; no reference into it is live here
                unsafe { let responses_v = &mut *responses_c.get(); responses_v[i] = response; }
//|
//|                 if (++(*n_responses) >= n_requests)
//|                 {
// SAFETY: the cell is shared only among closures of this request, all run on the session thread; no reference into it is live across the access
unsafe { *n_responses_c.get() += 1; } if unsafe { *n_responses_c.get() } >= n_requests {
//|                     // Remove notifications from reply
//|                     auto const it_end = std::remove_if(
//|                         std::begin(*responses),
//|                         std::end(*responses),
//|                         [](auto const& r) { return !r.has_value(); });
// SAFETY: the cell is shared only among closures of this request, all run on the session thread; no reference into it is live across the access
let responses_v = unsafe { &mut *responses_c.get() }; responses_v.retain(|r| r.has_value());
//|                     responses->erase(it_end, std::end(*responses));
// [no-equivalent: erase(remove_if) is the retain form, strings-containers.md:60]
//|
//|                     (*cb)(s, !std::empty(*responses) ? std::move(*responses) : tr_variant{});
let v = if !responses_v.is_empty() { tr_variant::new__2(std::mem::take(responses_v)) } else { tr_variant::default() };
                    // SAFETY: the cell is shared only among closures of this request, all run on the session thread; no reference into it is live across the access
                    (unsafe { &mut *cb_c.get() }.as_mut().unwrap())(s, v);
//|                 }
}
//|             },
}))
//|             true);
, true);
//|     }
i += 1; }
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // TODO(tearfur): take `tr_variant const& request` after removing api_compat
//| void tr_rpc_request_exec(tr_session* session, tr_variant& request, tr_rpc_response_func&& callback)
//| {
pub fn tr_rpc_request_exec(session: *mut tr_session, request: &mut tr_variant, mut callback: Option<tr_rpc_response_func>) {
    // [deviation: rpcimpl.505] BUG-19 (A05-B15): a None callback is the no-op default on every path (upstream throws bad_function_call)
    callback.get_or_insert_with(|| Box::new(noop_response_callback));
//|     auto const lock = session->unique_lock();
// [deviation: rpcimpl.400] SAFETY: session is the caller's live session; the guard takes the raw receiver (D-081)
    // SAFETY: session is the live session of this RPC call (D-081 raw-receiver guard)
    let lock = unsafe { tr_session::unique_lock(session) };
//|
//|     if (auto* const vec = request.get_if<tr_variant::Vector>(); vec != nullptr)
//|     {
if let Some(vec) = request.get_if::<tr_variant__Vector>() {
//|         tr_rpc_request_exec_batch(session, *vec, std::move(callback));
tr_rpc_request_exec_batch(session, vec, callback);
//|         return;
return;
//|     }
}
//|
//|     tr_rpc_request_exec_impl(session, request, std::move(callback), false);
tr_rpc_request_exec_impl(session, request, callback, false);
//| }
}
//|
//| void tr_rpc_request_exec(tr_session* session, std::string_view request, tr_rpc_response_func&& callback)
//| {
pub fn tr_rpc_request_exec__2(session: *mut tr_session, request: &[u8], mut callback: Option<tr_rpc_response_func>) {
    // [deviation: rpcimpl.505] BUG-19 (A05-B15): a None callback is the no-op default on every path (upstream throws bad_function_call)
    callback.get_or_insert_with(|| Box::new(noop_response_callback));
//|     using namespace JsonRpc;
    // [no-equivalent: using-directive]
//|
//|     auto serde = tr_variant_serde::json().inplace();
// [deviation: rpcimpl.401]
    let mut serde_tmp = tr_variant_serde::json();
    let serde = serde_tmp.inplace();
//|     if (auto otop = serde.parse(request); otop)
//|     {
if let Some(mut otop) = serde.parse(request) {
//|         tr_rpc_request_exec(session, *otop, std::move(callback));
tr_rpc_request_exec(session, &mut otop, callback);
//|         return;
return;
//|     }
}
//|
//|     callback(session, build_response(Error::PARSE_ERROR, nullptr, Error::build_data(serde.error_.message(), {})));
(callback.as_mut().unwrap())(session, tr_variant::new__2(build_response(Error::PARSE_ERROR, tr_variant::new__2(shim::nullptr_t), Error__2::build_data(serde.error_.message(), tr_variant__Map::new()), true)));
//| }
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
