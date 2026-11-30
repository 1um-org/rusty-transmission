use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const JSONRPC_VERSION: &str = "2.0";
pub const RPC_VERSION: u16 = 19;
pub const RPC_VERSION_MIN: u16 = 14;
pub const RPC_VERSION_SEMVER: &str = "6.0.1";
pub const RECENTLY_ACTIVE_SECONDS: u64 = 60;

macro_rules! define_error_codes {
    ($($variant:ident = $code:literal => $msg:literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(i16)]
        pub enum RpcErrorCode {
            $($variant = $code,)*
        }

        impl RpcErrorCode {
            pub const fn code(self) -> i16 {
                self as i16
            }

            pub const fn from_code(code: i64) -> Option<Self> {
                match code {
                    $($code => Some(Self::$variant),)*
                    _ => None,
                }
            }

            pub const fn message(self) -> &'static str {
                match self {
                    $(Self::$variant => $msg,)*
                }
            }

            pub fn message_for_code(code: i64) -> &'static str {
                Self::from_code(code).map_or("", Self::message)
            }
        }
    };
}

define_error_codes! {
    ParseError = -32700 => "Parse error",
    InvalidRequest = -32600 => "Invalid Request",
    MethodNotFound = -32601 => "Method not found",
    InvalidParams = -32602 => "Invalid params",
    InternalError = -32603 => "Internal error",
    Success = 0 => "success",
    SetAnnounceList = 1 => "error setting announce list",
    InvalidTrackerList = 2 => "Invalid tracker list",
    PathNotAbsolute = 3 => "path is not absolute",
    UnrecognizedInfo = 4 => "unrecognized info",
    SystemError = 5 => "system error",
    FileIdxOor = 6 => "file index out of range",
    PieceIdxOor = 7 => "piece index out of range",
    HttpError = 8 => "HTTP error from backend service",
    CorruptTorrent = 9 => "invalid or corrupt torrent file",
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcErrorData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_string: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcErrorObj {
    pub code: i16,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<JsonRpcErrorData>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcErrorObj>,
    pub id: Value,
}

pub fn is_valid_id(val: &Value) -> bool {
    matches!(val, Value::Null | Value::Number(_) | Value::String(_))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RpcMethodSpec {
    pub method: RpcMethod,
    pub name: &'static str,
    pub is_async: bool,
    pub has_side_effects: bool,
}

macro_rules! define_methods {
    ($(($variant:ident, $name:literal, $async:literal, $side_effects:literal)),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum RpcMethod {
            $($variant,)*
        }

        pub const METHODS: [RpcMethodSpec; 24] = [$(RpcMethodSpec {
            method: RpcMethod::$variant,
            name: $name,
            is_async: $async,
            has_side_effects: $side_effects,
        }),*];
    };
}

define_methods! {
    (FreeSpace, "free_space", false, false), (GroupGet, "group_get", false, false),
    (GroupSet, "group_set", false, true), (QueueMoveBottom, "queue_move_bottom", false, true),
    (QueueMoveDown, "queue_move_down", false, true), (QueueMoveTop, "queue_move_top", false, true),
    (QueueMoveUp, "queue_move_up", false, true), (SessionClose, "session_close", false, true),
    (SessionGet, "session_get", false, false), (SessionSet, "session_set", false, true),
    (SessionStats, "session_stats", false, false), (TorrentGet, "torrent_get", false, false),
    (TorrentReannounce, "torrent_reannounce", false, true),
    (TorrentRemove, "torrent_remove", false, true), (TorrentSet, "torrent_set", false, true),
    (TorrentSetLocation, "torrent_set_location", false, true),
    (TorrentStart, "torrent_start", false, true), (TorrentStartNow, "torrent_start_now", false, true),
    (TorrentStop, "torrent_stop", false, true), (TorrentVerify, "torrent_verify", false, true),
    (BlocklistUpdate, "blocklist_update", true, true), (PortTest, "port_test", true, false),
    (TorrentAdd, "torrent_add", true, true), (TorrentRenamePath, "torrent_rename_path", true, true),
}

pub fn lookup_method(name: &str) -> Option<&'static RpcMethodSpec> {
    METHODS.iter().find(|spec| spec.name == name)
}

pub const TORRENT_GET_FIELDS: [&str; 80] = [
    "activity_date",
    "added_date",
    "availability",
    "bandwidth_priority",
    "bytes_completed",
    "comment",
    "corrupt_ever",
    "creator",
    "date_created",
    "desired_available",
    "done_date",
    "download_dir",
    "download_limit",
    "download_limited",
    "downloaded_ever",
    "edit_date",
    "error",
    "error_string",
    "eta",
    "eta_idle",
    "file_count",
    "file_stats",
    "files",
    "group",
    "hash_string",
    "have_unchecked",
    "have_valid",
    "honors_session_limits",
    "id",
    "is_finished",
    "is_private",
    "is_stalled",
    "labels",
    "left_until_done",
    "magnet_link",
    "manual_announce_time",
    "max_connected_peers",
    "metadata_percent_complete",
    "name",
    "peer_limit",
    "peers",
    "peers_connected",
    "peers_from",
    "peers_getting_from_us",
    "peers_sending_to_us",
    "percent_complete",
    "percent_done",
    "piece_count",
    "piece_size",
    "pieces",
    "primary_mime_type",
    "priorities",
    "queue_position",
    "rate_download",
    "rate_upload",
    "recheck_progress",
    "seconds_downloading",
    "seconds_seeding",
    "seed_idle_limit",
    "seed_idle_mode",
    "seed_ratio_limit",
    "seed_ratio_mode",
    "sequential_download",
    "sequential_download_from_piece",
    "size_when_done",
    "source",
    "start_date",
    "status",
    "torrent_file",
    "total_size",
    "tracker_list",
    "tracker_stats",
    "trackers",
    "upload_limit",
    "upload_limited",
    "upload_ratio",
    "uploaded_ever",
    "wanted",
    "webseeds",
    "webseeds_sending_to_us",
];

pub fn is_torrent_get_field(name: &str) -> bool {
    TORRENT_GET_FIELDS.binary_search(&name).is_ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionKeySpec {
    pub name: &'static str,
    pub writable: bool,
}

macro_rules! session_keys {
    ($(($k:expr, $w:expr)),* $(,)?) => {
        [$(SessionKeySpec { name: $k, writable: $w }),*]
    };
}

pub const SESSION_GET_KEYS: [SessionKeySpec; 62] = session_keys! {
    ("alt_speed_down", true), ("alt_speed_enabled", true), ("alt_speed_time_begin", true),
    ("alt_speed_time_day", true), ("alt_speed_time_enabled", true), ("alt_speed_time_end", true),
    ("alt_speed_up", true), ("anti_brute_force_enabled", true),
    ("anti_brute_force_threshold", true), ("blocklist_enabled", true), ("blocklist_size", false),
    ("blocklist_url", true), ("cache_size_mib", true), ("config_dir", false),
    ("default_trackers", true), ("dht_enabled", true), ("download_dir", true),
    ("download_dir_free_space", false), ("download_queue_enabled", true),
    ("download_queue_size", true), ("encryption", true), ("idle_seeding_limit", true),
    ("idle_seeding_limit_enabled", true), ("incomplete_dir", true),
    ("incomplete_dir_enabled", true), ("lpd_enabled", true), ("peer_limit_global", true),
    ("peer_limit_per_torrent", true), ("peer_port", true), ("peer_port_random_on_start", true),
    ("pex_enabled", true), ("port_forwarding_enabled", true), ("preferred_transports", true),
    ("queue_stalled_enabled", true), ("queue_stalled_minutes", true),
    ("rename_partial_files", true), ("reqq", true), ("rpc_version", false),
    ("rpc_version_minimum", false), ("rpc_version_semver", false),
    ("script_torrent_added_enabled", true), ("script_torrent_added_filename", true),
    ("script_torrent_done_enabled", true), ("script_torrent_done_filename", true),
    ("script_torrent_done_seeding_enabled", true), ("script_torrent_done_seeding_filename", true),
    ("seed_queue_enabled", true), ("seed_queue_size", true), ("seed_ratio_limit", true),
    ("seed_ratio_limited", true), ("sequential_download", true), ("session_id", false),
    ("speed_limit_down", true), ("speed_limit_down_enabled", true), ("speed_limit_up", true),
    ("speed_limit_up_enabled", true), ("start_added_torrents", true), ("tcp_enabled", false),
    ("trash_original_torrent_files", true), ("units", false), ("utp_enabled", true),
    ("version", false),
};

pub fn lookup_session_key(name: &str) -> Option<&'static SessionKeySpec> {
    SESSION_GET_KEYS
        .binary_search_by(|spec| spec.name.cmp(name))
        .ok()
        .and_then(|idx| SESSION_GET_KEYS.get(idx))
}
