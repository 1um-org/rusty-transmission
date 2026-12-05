use crate::types::Style;
use serde_json::Value;

pub const SESSION_KEYS: [(&str, &str); 139] = [
    ("activity_date", "activity-date"),
    ("added_date", "added-date"),
    ("alt_speed_down", "alt-speed-down"),
    ("alt_speed_enabled", "alt-speed-enabled"),
    ("alt_speed_time_begin", "alt-speed-time-begin"),
    ("alt_speed_time_day", "alt-speed-time-day"),
    ("alt_speed_time_enabled", "alt-speed-time-enabled"),
    ("alt_speed_time_end", "alt-speed-time-end"),
    ("alt_speed_up", "alt-speed-up"),
    ("announce_ip", "announce-ip"),
    ("announce_ip_enabled", "announce-ip-enabled"),
    ("anti_brute_force_enabled", "anti-brute-force-enabled"),
    ("anti_brute_force_threshold", "anti-brute-force-threshold"),
    ("bandwidth_priority", "bandwidth-priority"),
    ("bind_address_ipv4", "bind-address-ipv4"),
    ("bind_address_ipv6", "bind-address-ipv6"),
    ("blocklist_date", "blocklist-date"),
    ("blocklist_enabled", "blocklist-enabled"),
    ("blocklist_updates_enabled", "blocklist-updates-enabled"),
    ("blocklist_url", "blocklist-url"),
    ("cache_size_mib", "cache-size-mb"),
    ("compact_view", "compact-view"),
    ("default_trackers", "default-trackers"),
    ("details_window_height", "details-window-height"),
    ("details_window_width", "details-window-width"),
    ("dht_enabled", "dht-enabled"),
    ("done_date", "done-date"),
    ("download_dir", "download-dir"),
    ("download_queue_enabled", "download-queue-enabled"),
    ("download_queue_size", "download-queue-size"),
    ("downloaded_bytes", "downloaded-bytes"),
    ("downloading_time_seconds", "downloading-time-seconds"),
    ("files_added", "files-added"),
    ("filter_mode", "filter-mode"),
    ("filter_text", "filter-text"),
    ("filter_trackers", "filter-trackers"),
    ("idle_limit", "idle-limit"),
    ("idle_mode", "idle-mode"),
    ("idle_seeding_limit", "idle-seeding-limit"),
    ("idle_seeding_limit_enabled", "idle-seeding-limit-enabled"),
    ("incomplete_dir", "incomplete-dir"),
    ("incomplete_dir_enabled", "incomplete-dir-enabled"),
    ("inhibit_desktop_hibernation", "inhibit-desktop-hibernation"),
    ("lpd_enabled", "lpd-enabled"),
    ("main_window_height", "main-window-height"),
    ("main_window_is_maximized", "main-window-is-maximized"),
    ("main_window_layout_order", "main-window-layout-order"),
    ("main_window_width", "main-window-width"),
    ("main_window_x", "main-window-x"),
    ("main_window_y", "main-window-y"),
    ("max_peers", "max-peers"),
    ("message_level", "message-level"),
    ("open_dialog_dir", "open-dialog-dir"),
    ("peer_congestion_algorithm", "peer-congestion-algorithm"),
    ("peer_limit_global", "peer-limit-global"),
    ("peer_limit_per_torrent", "peer-limit-per-torrent"),
    ("peer_port", "peer-port"),
    ("peer_port_random_high", "peer-port-random-high"),
    ("peer_port_random_low", "peer-port-random-low"),
    ("peer_port_random_on_start", "peer-port-random-on-start"),
    ("peer_socket_diffserv", "peer-socket-tos"),
    ("peers2_6", "peers2-6"),
    ("pex_enabled", "pex-enabled"),
    ("port_forwarding_enabled", "port-forwarding-enabled"),
    ("prompt_before_exit", "prompt-before-exit"),
    ("queue_stalled_enabled", "queue-stalled-enabled"),
    ("queue_stalled_minutes", "queue-stalled-minutes"),
    ("ratio_limit", "ratio-limit"),
    ("ratio_limit_enabled", "ratio-limit-enabled"),
    ("ratio_mode", "ratio-mode"),
    ("read_clipboard", "read-clipboard"),
    ("remote_session_enabled", "remote-session-enabled"),
    ("remote_session_host", "remote-session-host"),
    ("remote_session_https", "remote-session-https"),
    ("remote_session_password", "remote-session-password"),
    ("remote_session_port", "remote-session-port"),
    (
        "remote_session_requires_authentication",
        "remote-session-requres-authentication",
    ),
    ("remote_session_username", "remote-session-username"),
    ("rename_partial_files", "rename-partial-files"),
    ("rpc_authentication_required", "rpc-authentication-required"),
    ("rpc_bind_address", "rpc-bind-address"),
    ("rpc_enabled", "rpc-enabled"),
    ("rpc_host_whitelist", "rpc-host-whitelist"),
    ("rpc_host_whitelist_enabled", "rpc-host-whitelist-enabled"),
    ("rpc_password", "rpc-password"),
    ("rpc_port", "rpc-port"),
    ("rpc_socket_mode", "rpc-socket-mode"),
    ("rpc_url", "rpc-url"),
    ("rpc_username", "rpc-username"),
    ("rpc_whitelist", "rpc-whitelist"),
    ("rpc_whitelist_enabled", "rpc-whitelist-enabled"),
    (
        "scrape_paused_torrents_enabled",
        "scrape-paused-torrents-enabled",
    ),
    (
        "script_torrent_added_enabled",
        "script-torrent-added-enabled",
    ),
    (
        "script_torrent_added_filename",
        "script-torrent-added-filename",
    ),
    ("script_torrent_done_enabled", "script-torrent-done-enabled"),
    (
        "script_torrent_done_filename",
        "script-torrent-done-filename",
    ),
    (
        "script_torrent_done_seeding_enabled",
        "script-torrent-done-seeding-enabled",
    ),
    (
        "script_torrent_done_seeding_filename",
        "script-torrent-done-seeding-filename",
    ),
    ("seconds_active", "seconds-active"),
    ("seed_queue_enabled", "seed-queue-enabled"),
    ("seed_queue_size", "seed-queue-size"),
    ("seeding_time_seconds", "seeding-time-seconds"),
    ("session_count", "session-count"),
    ("show_backup_trackers", "show-backup-trackers"),
    ("show_extra_peer_details", "show-extra-peer-details"),
    ("show_filterbar", "show-filterbar"),
    ("show_notification_area_icon", "show-notification-area-icon"),
    ("show_options_window", "show-options-window"),
    ("show_statusbar", "show-statusbar"),
    ("show_toolbar", "show-toolbar"),
    ("show_tracker_scrapes", "show-tracker-scrapes"),
    (
        "sleep_per_seconds_during_verify",
        "sleep-per-seconds-during-verify",
    ),
    ("sort_mode", "sort-mode"),
    ("sort_reversed", "sort-reversed"),
    ("speed_Bps", "speed-Bps"),
    ("speed_limit_down", "speed-limit-down"),
    ("speed_limit_down_enabled", "speed-limit-down-enabled"),
    ("speed_limit_up", "speed-limit-up"),
    ("speed_limit_up_enabled", "speed-limit-up-enabled"),
    ("start_added_torrents", "start-added-torrents"),
    ("start_minimized", "start-minimized"),
    ("statusbar_stats", "statusbar-stats"),
    ("tcp_enabled", "tcp-enabled"),
    ("time_checked", "time-checked"),
    (
        "torrent_added_notification_enabled",
        "torrent-added-notification-enabled",
    ),
    ("torrent_added_verify_mode", "torrent-added-verify-mode"),
    (
        "torrent_complete_notification_enabled",
        "torrent-complete-notification-enabled",
    ),
    (
        "torrent_complete_sound_command",
        "torrent-complete-sound-command",
    ),
    (
        "torrent_complete_sound_enabled",
        "torrent-complete-sound-enabled",
    ),
    ("trash_can_enabled", "trash-can-enabled"),
    (
        "trash_original_torrent_files",
        "trash-original-torrent-files",
    ),
    ("upload_slots_per_torrent", "upload-slots-per-torrent"),
    ("uploaded_bytes", "uploaded-bytes"),
    ("use_global_speed_limit", "use-global-speed-limit"),
    ("use_speed_limit", "use-speed-limit"),
    ("utp_enabled", "utp-enabled"),
    ("watch_dir", "watch-dir"),
    ("watch_dir_enabled", "watch-dir-enabled"),
    ("watch_dir_force_generic", "watch-dir-force-generic"),
];

const SORT_MODES: [(&str, &str); 10] = [
    ("sort_by_activity", "sort-by-activity"),
    ("sort_by_age", "sort-by-age"),
    ("sort_by_eta", "sort-by-eta"),
    ("sort_by_id", "sort-by-id"),
    ("sort_by_name", "sort-by-name"),
    ("sort_by_progress", "sort-by-progress"),
    ("sort_by_queue", "sort-by-queue"),
    ("sort_by_ratio", "sort-by-ratio"),
    ("sort_by_size", "sort-by-size"),
    ("sort_by_state", "sort-by-state"),
];

const FILTER_MODES: [(&str, &str); 8] = [
    ("show_active", "show-active"),
    ("show_all", "show-all"),
    ("show_downloading", "show-downloading"),
    ("show_error", "show-error"),
    ("show_finished", "show-finished"),
    ("show_paused", "show-paused"),
    ("show_seeding", "show-seeding"),
    ("show_verifying", "show-verifying"),
];

const ERROR_PHRASES: [(&str, i16); 14] = [
    ("absolute", 3),
    ("couldn't fetch blocklist", 8),
    ("couldn't save", 5),
    ("couldn't test port", 8),
    ("file index out of range", 6),
    ("invalid ip protocol", -32602),
    ("invalid or corrupt torrent", 9),
    ("invalid tracker list", 2),
    ("labels cannot", -32602),
    ("no filename or metainfo specified", -32602),
    ("no location", -32602),
    ("torrent-rename-path requires 1 torrent", -32602),
    ("unrecognized info", 4),
    ("no method name", -32601),
];

pub fn lookup_session_tr5(key: &str) -> Option<(&'static str, &'static str)> {
    let i = SESSION_KEYS.binary_search_by_key(&key, |&(k, _)| k).ok()?;
    SESSION_KEYS.get(i).copied()
}
pub fn lookup_session(key: &str) -> Option<(&'static str, &'static str)> {
    lookup_session_tr5(key).or_else(|| SESSION_KEYS.iter().find(|&&(_, t)| t == key).copied())
}
pub fn encryption_rpc_convert(val: &str, style: Style) -> Option<&'static str> {
    match (style, val) {
        (Style::Tr5, "tolerated") => Some("allowed"),
        (Style::Tr4, "allowed") => Some("tolerated"),
        _ => None,
    }
}
pub fn encryption_settings_to_tr4(val: &str) -> Option<i64> {
    match val {
        "allowed" => Some(0),
        "preferred" => Some(1),
        "required" => Some(2),
        _ => None,
    }
}
pub fn encryption_settings_to_tr5(val: i64) -> Value {
    match val {
        0 => Value::String("allowed".into()),
        1 => Value::String("preferred".into()),
        2 => Value::String("required".into()),
        _ => Value::Number(val.into()),
    }
}
fn convert_pair(
    val: &str,
    style: Style,
    pairs: &[(&'static str, &'static str)],
) -> Option<&'static str> {
    pairs
        .iter()
        .find(|&&(tr5, tr4)| val == tr5 || val == tr4)
        .map(|&(tr5, tr4)| if style == Style::Tr5 { tr5 } else { tr4 })
}
pub fn convert_sort_mode(val: &str, style: Style) -> Option<&'static str> {
    convert_pair(val, style, &SORT_MODES)
}
pub fn convert_filter_mode(val: &str, style: Style) -> Option<&'static str> {
    convert_pair(val, style, &FILTER_MODES)
}
pub fn wanted_item_to_tr5(val: &Value) -> Option<bool> {
    match val {
        Value::Bool(b) => Some(*b),
        Value::Number(n) if n.as_i64() == Some(0) => Some(false),
        Value::Number(n) if n.as_i64() == Some(1) => Some(true),
        Value::String(s) if s == "true" => Some(true),
        Value::String(s) if s == "false" => Some(false),
        _ => None,
    }
}
pub fn wanted_item_to_tr4(val: &Value) -> Option<i64> {
    match val {
        Value::Number(n) => n.as_i64().filter(|&v| v == 0 || v == 1),
        Value::Bool(b) => Some(i64::from(*b)),
        _ => None,
    }
}
pub fn guess_error_code(result: &str) -> i16 {
    let lower = result.to_ascii_lowercase();
    if lower == "success" {
        return 0;
    }
    ERROR_PHRASES
        .iter()
        .find(|&&(p, _)| lower.contains(p))
        .map_or(0, |&(_, c)| c)
}
