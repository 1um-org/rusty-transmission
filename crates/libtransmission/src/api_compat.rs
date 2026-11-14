use crate::*;
//@ upstream: libtransmission/api-compat.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C++ standard library]
//|
//| struct tr_variant;
// [no-equivalent: forward declaration]
//|
//| namespace libtransmission::api_compat
//| {
// [no-equivalent: namespace flattened]
//| enum class Style : uint8_t
//| {
//|     Tr4, // bespoke RPC, mixed-case keys,
//|     Tr5, // jsonrpc, all snake_case keys
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Style(pub u8);
impl Style {
    pub const Tr4: Style = Style(0);
    pub const Tr5: Style = Style(Style::Tr4.0 + 1);
}
//|
//| void convert(tr_variant& var, Style tgt_style);
// [no-equivalent: declaration; definition in source section]
//| void convert_incoming_data(tr_variant& var);
// [no-equivalent: declaration; definition in source section]
//| void convert_outgoing_data(tr_variant& var);
// [no-equivalent: declaration; definition in source section]
//|
//| } // namespace libtransmission::api_compat
// [no-equivalent: namespace flattened]

//@ upstream: libtransmission/api-compat.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
use std::collections::VecDeque;
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
//| #include <initializer_list>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/api-compat.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/rpcimpl.h"
use crate::rpcimpl::*;
//| #include "libtransmission/serializer.h"
use crate::serializer::*;
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//|
//| namespace libtransmission::api_compat
//| {
// [no-equivalent: namespace flattened]
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| struct ApiKey
//| {
//|     // snake-case quark
//|     tr_quark current;
// [no-equivalent: field; see struct ApiKey below]
//|
//|     // legacy mixed-case RPC quark (pre-05aef3e7)
//|     tr_quark legacy;
// [no-equivalent: field; see struct ApiKey below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct ApiKey {
    pub current: tr_quark,
    pub legacy: tr_quark,
}
//|
//| auto constexpr RpcKeys = std::array<ApiKey, 212U>{ {
//|     { TR_KEY_active_torrent_count, TR_KEY_active_torrent_count_camel_APICOMPAT },
//|     { TR_KEY_activity_date, TR_KEY_activity_date_camel_APICOMPAT },
//|     { TR_KEY_added_date, TR_KEY_added_date_camel_APICOMPAT },
//|     { TR_KEY_alt_speed_down, TR_KEY_alt_speed_down_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_enabled, TR_KEY_alt_speed_enabled_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_begin, TR_KEY_alt_speed_time_begin_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_day, TR_KEY_alt_speed_time_day_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_enabled, TR_KEY_alt_speed_time_enabled_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_end, TR_KEY_alt_speed_time_end_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_up, TR_KEY_alt_speed_up_kebab_APICOMPAT },
//|     { TR_KEY_announce_state, TR_KEY_announce_state_camel_APICOMPAT },
//|     { TR_KEY_anti_brute_force_enabled, TR_KEY_anti_brute_force_enabled_kebab_APICOMPAT },
//|     { TR_KEY_anti_brute_force_threshold, TR_KEY_anti_brute_force_threshold_kebab_APICOMPAT },
//|     { TR_KEY_bandwidth_priority, TR_KEY_bandwidth_priority_camel_APICOMPAT },
//|     { TR_KEY_blocklist_enabled, TR_KEY_blocklist_enabled_kebab_APICOMPAT },
//|     { TR_KEY_blocklist_size, TR_KEY_blocklist_size_kebab_APICOMPAT },
//|     { TR_KEY_blocklist_url, TR_KEY_blocklist_url_kebab_APICOMPAT },
//|     { TR_KEY_bytes_completed, TR_KEY_bytes_completed_camel_APICOMPAT },
//|     { TR_KEY_cache_size_mib, TR_KEY_cache_size_mb_kebab_APICOMPAT },
//|     { TR_KEY_client_is_choked, TR_KEY_client_is_choked_camel_APICOMPAT },
//|     { TR_KEY_client_is_interested, TR_KEY_client_is_interested_camel_APICOMPAT },
//|     { TR_KEY_client_name, TR_KEY_client_name_camel_APICOMPAT },
//|     { TR_KEY_config_dir, TR_KEY_config_dir_kebab_APICOMPAT },
//|     { TR_KEY_corrupt_ever, TR_KEY_corrupt_ever_camel_APICOMPAT },
//|     { TR_KEY_cumulative_stats, TR_KEY_cumulative_stats_kebab_APICOMPAT },
//|     { TR_KEY_current_stats, TR_KEY_current_stats_kebab_APICOMPAT },
//|     { TR_KEY_date_created, TR_KEY_date_created_camel_APICOMPAT },
//|     { TR_KEY_default_trackers, TR_KEY_default_trackers_kebab_APICOMPAT },
//|     { TR_KEY_delete_local_data, TR_KEY_delete_local_data_kebab_APICOMPAT },
//|     { TR_KEY_desired_available, TR_KEY_desired_available_camel_APICOMPAT },
//|     { TR_KEY_dht_enabled, TR_KEY_dht_enabled_kebab_APICOMPAT },
//|     { TR_KEY_done_date, TR_KEY_done_date_camel_APICOMPAT },
//|     { TR_KEY_download_count, TR_KEY_download_count_camel_APICOMPAT },
//|     { TR_KEY_download_dir,
//|       TR_KEY_download_dir_kebab_APICOMPAT }, // crazy case 1: camel in torrent-get/set, kebab everywhere else
//|     { TR_KEY_download_dir_free_space, TR_KEY_download_dir_free_space_kebab_APICOMPAT },
//|     { TR_KEY_download_limit, TR_KEY_download_limit_camel_APICOMPAT },
//|     { TR_KEY_download_limited, TR_KEY_download_limited_camel_APICOMPAT },
//|     { TR_KEY_download_queue_enabled, TR_KEY_download_queue_enabled_kebab_APICOMPAT },
//|     { TR_KEY_download_queue_size, TR_KEY_download_queue_size_kebab_APICOMPAT },
//|     { TR_KEY_download_speed, TR_KEY_download_speed_camel_APICOMPAT },
//|     { TR_KEY_downloaded_bytes, TR_KEY_downloaded_bytes_camel_APICOMPAT },
//|     { TR_KEY_downloaded_ever, TR_KEY_downloaded_ever_camel_APICOMPAT },
//|     { TR_KEY_edit_date, TR_KEY_edit_date_camel_APICOMPAT },
//|     { TR_KEY_error_string, TR_KEY_error_string_camel_APICOMPAT },
//|     { TR_KEY_eta_idle, TR_KEY_eta_idle_camel_APICOMPAT },
//|     { TR_KEY_file_count, TR_KEY_file_count_kebab_APICOMPAT },
//|     { TR_KEY_file_stats, TR_KEY_file_stats_camel_APICOMPAT },
//|     { TR_KEY_files_added, TR_KEY_files_added_camel_APICOMPAT },
//|     { TR_KEY_files_unwanted, TR_KEY_files_unwanted_kebab_APICOMPAT },
//|     { TR_KEY_files_wanted, TR_KEY_files_wanted_kebab_APICOMPAT },
//|     { TR_KEY_flag_str, TR_KEY_flag_str_camel_APICOMPAT },
//|     { TR_KEY_from_cache, TR_KEY_from_cache_camel_APICOMPAT },
//|     { TR_KEY_from_dht, TR_KEY_from_dht_camel_APICOMPAT },
//|     { TR_KEY_from_incoming, TR_KEY_from_incoming_camel_APICOMPAT },
//|     { TR_KEY_from_lpd, TR_KEY_from_lpd_camel_APICOMPAT },
//|     { TR_KEY_from_ltep, TR_KEY_from_ltep_camel_APICOMPAT },
//|     { TR_KEY_from_pex, TR_KEY_from_pex_camel_APICOMPAT },
//|     { TR_KEY_from_tracker, TR_KEY_from_tracker_camel_APICOMPAT },
//|     { TR_KEY_has_announced, TR_KEY_has_announced_camel_APICOMPAT },
//|     { TR_KEY_has_scraped, TR_KEY_has_scraped_camel_APICOMPAT },
//|     { TR_KEY_hash_string, TR_KEY_hash_string_camel_APICOMPAT },
//|     { TR_KEY_have_unchecked, TR_KEY_have_unchecked_camel_APICOMPAT },
//|     { TR_KEY_have_valid, TR_KEY_have_valid_camel_APICOMPAT },
//|     { TR_KEY_honors_session_limits, TR_KEY_honors_session_limits_camel_APICOMPAT },
//|     { TR_KEY_idle_seeding_limit, TR_KEY_idle_seeding_limit_kebab_APICOMPAT },
//|     { TR_KEY_idle_seeding_limit_enabled, TR_KEY_idle_seeding_limit_enabled_kebab_APICOMPAT },
//|     { TR_KEY_incomplete_dir, TR_KEY_incomplete_dir_kebab_APICOMPAT },
//|     { TR_KEY_incomplete_dir_enabled, TR_KEY_incomplete_dir_enabled_kebab_APICOMPAT },
//|     { TR_KEY_is_backup, TR_KEY_is_backup_camel_APICOMPAT },
//|     { TR_KEY_is_downloading_from, TR_KEY_is_downloading_from_camel_APICOMPAT },
//|     { TR_KEY_is_encrypted, TR_KEY_is_encrypted_camel_APICOMPAT },
//|     { TR_KEY_is_finished, TR_KEY_is_finished_camel_APICOMPAT },
//|     { TR_KEY_is_incoming, TR_KEY_is_incoming_camel_APICOMPAT },
//|     { TR_KEY_is_private, TR_KEY_is_private_camel_APICOMPAT },
//|     { TR_KEY_is_stalled, TR_KEY_is_stalled_camel_APICOMPAT },
//|     { TR_KEY_is_uploading_to, TR_KEY_is_uploading_to_camel_APICOMPAT },
//|     { TR_KEY_is_utp, TR_KEY_is_utp_camel_APICOMPAT },
//|     { TR_KEY_last_announce_peer_count, TR_KEY_last_announce_peer_count_camel_APICOMPAT },
//|     { TR_KEY_last_announce_result, TR_KEY_last_announce_result_camel_APICOMPAT },
//|     { TR_KEY_last_announce_start_time, TR_KEY_last_announce_start_time_camel_APICOMPAT },
//|     { TR_KEY_last_announce_succeeded, TR_KEY_last_announce_succeeded_camel_APICOMPAT },
//|     { TR_KEY_last_announce_time, TR_KEY_last_announce_time_camel_APICOMPAT },
//|     { TR_KEY_last_announce_timed_out, TR_KEY_last_announce_timed_out_camel_APICOMPAT },
//|     { TR_KEY_last_scrape_result, TR_KEY_last_scrape_result_camel_APICOMPAT },
//|     { TR_KEY_last_scrape_start_time, TR_KEY_last_scrape_start_time_camel_APICOMPAT },
//|     { TR_KEY_last_scrape_succeeded, TR_KEY_last_scrape_succeeded_camel_APICOMPAT },
//|     { TR_KEY_last_scrape_time, TR_KEY_last_scrape_time_camel_APICOMPAT },
//|     { TR_KEY_last_scrape_timed_out, TR_KEY_last_scrape_timed_out_camel_APICOMPAT },
//|     { TR_KEY_leecher_count, TR_KEY_leecher_count_camel_APICOMPAT },
//|     { TR_KEY_left_until_done, TR_KEY_left_until_done_camel_APICOMPAT },
//|     { TR_KEY_lpd_enabled, TR_KEY_lpd_enabled_kebab_APICOMPAT },
//|     { TR_KEY_magnet_link, TR_KEY_magnet_link_camel_APICOMPAT },
//|     { TR_KEY_manual_announce_time, TR_KEY_manual_announce_time_camel_APICOMPAT },
//|     { TR_KEY_max_connected_peers, TR_KEY_max_connected_peers_camel_APICOMPAT },
//|     { TR_KEY_memory_bytes, TR_KEY_memory_bytes_kebab_APICOMPAT },
//|     { TR_KEY_memory_units, TR_KEY_memory_units_kebab_APICOMPAT },
//|     { TR_KEY_metadata_percent_complete, TR_KEY_metadata_percent_complete_camel_APICOMPAT },
//|     { TR_KEY_next_announce_time, TR_KEY_next_announce_time_camel_APICOMPAT },
//|     { TR_KEY_next_scrape_time, TR_KEY_next_scrape_time_camel_APICOMPAT },
//|     { TR_KEY_paused_torrent_count, TR_KEY_paused_torrent_count_camel_APICOMPAT },
//|     { TR_KEY_peer_is_choked, TR_KEY_peer_is_choked_camel_APICOMPAT },
//|     { TR_KEY_peer_is_interested, TR_KEY_peer_is_interested_camel_APICOMPAT },
//|     { TR_KEY_peer_limit, TR_KEY_peer_limit_kebab_APICOMPAT },
//|     { TR_KEY_peer_limit_global, TR_KEY_peer_limit_global_kebab_APICOMPAT },
//|     { TR_KEY_peer_limit_per_torrent, TR_KEY_peer_limit_per_torrent_kebab_APICOMPAT },
//|     { TR_KEY_peer_port, TR_KEY_peer_port_kebab_APICOMPAT },
//|     { TR_KEY_peer_port_random_on_start, TR_KEY_peer_port_random_on_start_kebab_APICOMPAT },
//|     { TR_KEY_peers_connected, TR_KEY_peers_connected_camel_APICOMPAT },
//|     { TR_KEY_peers_from, TR_KEY_peers_from_camel_APICOMPAT },
//|     { TR_KEY_peers_getting_from_us, TR_KEY_peers_getting_from_us_camel_APICOMPAT },
//|     { TR_KEY_peers_sending_to_us, TR_KEY_peers_sending_to_us_camel_APICOMPAT },
//|     { TR_KEY_percent_complete, TR_KEY_percent_complete_camel_APICOMPAT },
//|     { TR_KEY_percent_done, TR_KEY_percent_done_camel_APICOMPAT },
//|     { TR_KEY_pex_enabled, TR_KEY_pex_enabled_kebab_APICOMPAT },
//|     { TR_KEY_piece_count, TR_KEY_piece_count_camel_APICOMPAT },
//|     { TR_KEY_piece_size, TR_KEY_piece_size_camel_APICOMPAT },
//|     { TR_KEY_port_forwarding_enabled, TR_KEY_port_forwarding_enabled_kebab_APICOMPAT },
//|     { TR_KEY_port_is_open, TR_KEY_port_is_open_kebab_APICOMPAT },
//|     { TR_KEY_primary_mime_type, TR_KEY_primary_mime_type_kebab_APICOMPAT },
//|     { TR_KEY_priority_high, TR_KEY_priority_high_kebab_APICOMPAT },
//|     { TR_KEY_priority_low, TR_KEY_priority_low_kebab_APICOMPAT },
//|     { TR_KEY_priority_normal, TR_KEY_priority_normal_kebab_APICOMPAT },
//|     { TR_KEY_queue_position, TR_KEY_queue_position_camel_APICOMPAT },
//|     { TR_KEY_queue_stalled_enabled, TR_KEY_queue_stalled_enabled_kebab_APICOMPAT },
//|     { TR_KEY_queue_stalled_minutes, TR_KEY_queue_stalled_minutes_kebab_APICOMPAT },
//|     { TR_KEY_rate_download, TR_KEY_rate_download_camel_APICOMPAT },
//|     { TR_KEY_rate_to_client, TR_KEY_rate_to_client_camel_APICOMPAT },
//|     { TR_KEY_rate_to_peer, TR_KEY_rate_to_peer_camel_APICOMPAT },
//|     { TR_KEY_rate_upload, TR_KEY_rate_upload_camel_APICOMPAT },
//|     { TR_KEY_recently_active, TR_KEY_recently_active_kebab_APICOMPAT },
//|     { TR_KEY_recheck_progress, TR_KEY_recheck_progress_camel_APICOMPAT },
//|     { TR_KEY_rename_partial_files, TR_KEY_rename_partial_files_kebab_APICOMPAT },
//|     { TR_KEY_rpc_host_whitelist, TR_KEY_rpc_host_whitelist_kebab_APICOMPAT },
//|     { TR_KEY_rpc_host_whitelist_enabled, TR_KEY_rpc_host_whitelist_enabled_kebab_APICOMPAT },
//|     { TR_KEY_rpc_version, TR_KEY_rpc_version_kebab_APICOMPAT },
//|     { TR_KEY_rpc_version_minimum, TR_KEY_rpc_version_minimum_kebab_APICOMPAT },
//|     { TR_KEY_rpc_version_semver, TR_KEY_rpc_version_semver_kebab_APICOMPAT },
//|     { TR_KEY_scrape_state, TR_KEY_scrape_state_camel_APICOMPAT },
//|     { TR_KEY_script_torrent_added_enabled, TR_KEY_script_torrent_added_enabled_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_added_filename, TR_KEY_script_torrent_added_filename_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_enabled, TR_KEY_script_torrent_done_enabled_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_filename, TR_KEY_script_torrent_done_filename_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_seeding_enabled, TR_KEY_script_torrent_done_seeding_enabled_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_seeding_filename, TR_KEY_script_torrent_done_seeding_filename_kebab_APICOMPAT },
//|     { TR_KEY_seconds_active, TR_KEY_seconds_active_camel_APICOMPAT },
//|     { TR_KEY_seconds_downloading, TR_KEY_seconds_downloading_camel_APICOMPAT },
//|     { TR_KEY_seconds_seeding, TR_KEY_seconds_seeding_camel_APICOMPAT },
//|     { TR_KEY_seed_idle_limit, TR_KEY_seed_idle_limit_camel_APICOMPAT },
//|     { TR_KEY_seed_idle_mode, TR_KEY_seed_idle_mode_camel_APICOMPAT },
//|     { TR_KEY_seed_queue_enabled, TR_KEY_seed_queue_enabled_kebab_APICOMPAT },
//|     { TR_KEY_seed_queue_size, TR_KEY_seed_queue_size_kebab_APICOMPAT },
//|     { TR_KEY_seed_ratio_limit, TR_KEY_seed_ratio_limit_camel_APICOMPAT },
//|     { TR_KEY_seed_ratio_limited, TR_KEY_seed_ratio_limited_camel_APICOMPAT },
//|     { TR_KEY_seed_ratio_mode, TR_KEY_seed_ratio_mode_camel_APICOMPAT },
//|     { TR_KEY_seeder_count, TR_KEY_seeder_count_camel_APICOMPAT },
//|     { TR_KEY_session_count, TR_KEY_session_count_camel_APICOMPAT },
//|     { TR_KEY_session_id, TR_KEY_session_id_kebab_APICOMPAT },
//|     { TR_KEY_size_bytes, TR_KEY_size_bytes_kebab_APICOMPAT },
//|     { TR_KEY_size_units, TR_KEY_size_units_kebab_APICOMPAT },
//|     { TR_KEY_size_when_done, TR_KEY_size_when_done_camel_APICOMPAT },
//|     { TR_KEY_speed_bytes, TR_KEY_speed_bytes_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_down, TR_KEY_speed_limit_down_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_down_enabled, TR_KEY_speed_limit_down_enabled_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_up, TR_KEY_speed_limit_up_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_up_enabled, TR_KEY_speed_limit_up_enabled_kebab_APICOMPAT },
//|     { TR_KEY_speed_units, TR_KEY_speed_units_kebab_APICOMPAT },
//|     { TR_KEY_start_added_torrents, TR_KEY_start_added_torrents_kebab_APICOMPAT },
//|     { TR_KEY_start_date, TR_KEY_start_date_camel_APICOMPAT },
//|     { TR_KEY_tcp_enabled, TR_KEY_tcp_enabled_kebab_APICOMPAT },
//|     { TR_KEY_torrent_added, TR_KEY_torrent_added_kebab_APICOMPAT },
//|     { TR_KEY_torrent_count, TR_KEY_torrent_count_camel_APICOMPAT },
//|     { TR_KEY_torrent_duplicate, TR_KEY_torrent_duplicate_kebab_APICOMPAT },
//|     { TR_KEY_torrent_file, TR_KEY_torrent_file_camel_APICOMPAT },
//|     { TR_KEY_total_size, TR_KEY_total_size_camel_APICOMPAT },
//|     { TR_KEY_tracker_add, TR_KEY_tracker_add_camel_APICOMPAT },
//|     { TR_KEY_tracker_list, TR_KEY_tracker_list_camel_APICOMPAT },
//|     { TR_KEY_tracker_remove, TR_KEY_tracker_remove_camel_APICOMPAT },
//|     { TR_KEY_tracker_replace, TR_KEY_tracker_replace_camel_APICOMPAT },
//|     { TR_KEY_tracker_stats, TR_KEY_tracker_stats_camel_APICOMPAT },
//|     { TR_KEY_trash_original_torrent_files, TR_KEY_trash_original_torrent_files_kebab_APICOMPAT },
//|     { TR_KEY_upload_limit, TR_KEY_upload_limit_camel_APICOMPAT },
//|     { TR_KEY_upload_limited, TR_KEY_upload_limited_camel_APICOMPAT },
//|     { TR_KEY_upload_ratio, TR_KEY_upload_ratio_camel_APICOMPAT },
//|     { TR_KEY_upload_speed, TR_KEY_upload_speed_camel_APICOMPAT },
//|     { TR_KEY_uploaded_bytes, TR_KEY_uploaded_bytes_camel_APICOMPAT },
//|     { TR_KEY_uploaded_ever, TR_KEY_uploaded_ever_camel_APICOMPAT },
//|     { TR_KEY_utp_enabled, TR_KEY_utp_enabled_kebab_APICOMPAT },
//|     { TR_KEY_webseeds_sending_to_us, TR_KEY_webseeds_sending_to_us_camel_APICOMPAT },
//|     { TR_KEY_blocklist_update, TR_KEY_blocklist_update_kebab_APICOMPAT },
//|     { TR_KEY_free_space, TR_KEY_free_space_kebab_APICOMPAT },
//|     { TR_KEY_group_get, TR_KEY_group_get_kebab_APICOMPAT },
//|     { TR_KEY_group_set, TR_KEY_group_set_kebab_APICOMPAT },
//|     { TR_KEY_port_test, TR_KEY_port_test_kebab_APICOMPAT },
//|     { TR_KEY_queue_move_bottom, TR_KEY_queue_move_bottom_kebab_APICOMPAT },
//|     { TR_KEY_queue_move_down, TR_KEY_queue_move_down_kebab_APICOMPAT },
//|     { TR_KEY_queue_move_top, TR_KEY_queue_move_top_kebab_APICOMPAT },
//|     { TR_KEY_queue_move_up, TR_KEY_queue_move_up_kebab_APICOMPAT },
//|     { TR_KEY_session_close, TR_KEY_session_close_kebab_APICOMPAT },
//|     { TR_KEY_session_get, TR_KEY_session_get_kebab_APICOMPAT },
//|     { TR_KEY_session_set, TR_KEY_session_set_kebab_APICOMPAT },
//|     { TR_KEY_session_stats, TR_KEY_session_stats_kebab_APICOMPAT },
//|     { TR_KEY_torrent_add, TR_KEY_torrent_add_kebab_APICOMPAT },
//|     { TR_KEY_torrent_get, TR_KEY_torrent_get_kebab },
//|     { TR_KEY_torrent_reannounce, TR_KEY_torrent_reannounce_kebab_APICOMPAT },
//|     { TR_KEY_torrent_remove, TR_KEY_torrent_remove_kebab_APICOMPAT },
//|     { TR_KEY_torrent_rename_path, TR_KEY_torrent_rename_path_kebab_APICOMPAT },
//|     { TR_KEY_torrent_set, TR_KEY_torrent_set_kebab_APICOMPAT },
//|     { TR_KEY_torrent_set_location, TR_KEY_torrent_set_location_kebab_APICOMPAT },
//|     { TR_KEY_torrent_start, TR_KEY_torrent_start_kebab_APICOMPAT },
//|     { TR_KEY_torrent_start_now, TR_KEY_torrent_start_now_kebab_APICOMPAT },
//|     { TR_KEY_torrent_stop, TR_KEY_torrent_stop_kebab_APICOMPAT },
//|     { TR_KEY_torrent_verify, TR_KEY_torrent_verify_kebab_APICOMPAT },
//| } };
const RpcKeys: [ApiKey; 212] = [
    ApiKey { current: TR_KEY_active_torrent_count, legacy: TR_KEY_active_torrent_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_activity_date, legacy: TR_KEY_activity_date_camel_APICOMPAT },
    ApiKey { current: TR_KEY_added_date, legacy: TR_KEY_added_date_camel_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_down, legacy: TR_KEY_alt_speed_down_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_enabled, legacy: TR_KEY_alt_speed_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_begin, legacy: TR_KEY_alt_speed_time_begin_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_day, legacy: TR_KEY_alt_speed_time_day_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_enabled, legacy: TR_KEY_alt_speed_time_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_end, legacy: TR_KEY_alt_speed_time_end_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_up, legacy: TR_KEY_alt_speed_up_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_announce_state, legacy: TR_KEY_announce_state_camel_APICOMPAT },
    ApiKey { current: TR_KEY_anti_brute_force_enabled, legacy: TR_KEY_anti_brute_force_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_anti_brute_force_threshold, legacy: TR_KEY_anti_brute_force_threshold_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_bandwidth_priority, legacy: TR_KEY_bandwidth_priority_camel_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_enabled, legacy: TR_KEY_blocklist_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_size, legacy: TR_KEY_blocklist_size_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_url, legacy: TR_KEY_blocklist_url_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_bytes_completed, legacy: TR_KEY_bytes_completed_camel_APICOMPAT },
    ApiKey { current: TR_KEY_cache_size_mib, legacy: TR_KEY_cache_size_mb_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_client_is_choked, legacy: TR_KEY_client_is_choked_camel_APICOMPAT },
    ApiKey { current: TR_KEY_client_is_interested, legacy: TR_KEY_client_is_interested_camel_APICOMPAT },
    ApiKey { current: TR_KEY_client_name, legacy: TR_KEY_client_name_camel_APICOMPAT },
    ApiKey { current: TR_KEY_config_dir, legacy: TR_KEY_config_dir_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_corrupt_ever, legacy: TR_KEY_corrupt_ever_camel_APICOMPAT },
    ApiKey { current: TR_KEY_cumulative_stats, legacy: TR_KEY_cumulative_stats_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_current_stats, legacy: TR_KEY_current_stats_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_date_created, legacy: TR_KEY_date_created_camel_APICOMPAT },
    ApiKey { current: TR_KEY_default_trackers, legacy: TR_KEY_default_trackers_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_delete_local_data, legacy: TR_KEY_delete_local_data_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_desired_available, legacy: TR_KEY_desired_available_camel_APICOMPAT },
    ApiKey { current: TR_KEY_dht_enabled, legacy: TR_KEY_dht_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_done_date, legacy: TR_KEY_done_date_camel_APICOMPAT },
    ApiKey { current: TR_KEY_download_count, legacy: TR_KEY_download_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_download_dir, legacy: TR_KEY_download_dir_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_download_dir_free_space, legacy: TR_KEY_download_dir_free_space_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_download_limit, legacy: TR_KEY_download_limit_camel_APICOMPAT },
    ApiKey { current: TR_KEY_download_limited, legacy: TR_KEY_download_limited_camel_APICOMPAT },
    ApiKey { current: TR_KEY_download_queue_enabled, legacy: TR_KEY_download_queue_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_download_queue_size, legacy: TR_KEY_download_queue_size_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_download_speed, legacy: TR_KEY_download_speed_camel_APICOMPAT },
    ApiKey { current: TR_KEY_downloaded_bytes, legacy: TR_KEY_downloaded_bytes_camel_APICOMPAT },
    ApiKey { current: TR_KEY_downloaded_ever, legacy: TR_KEY_downloaded_ever_camel_APICOMPAT },
    ApiKey { current: TR_KEY_edit_date, legacy: TR_KEY_edit_date_camel_APICOMPAT },
    ApiKey { current: TR_KEY_error_string, legacy: TR_KEY_error_string_camel_APICOMPAT },
    ApiKey { current: TR_KEY_eta_idle, legacy: TR_KEY_eta_idle_camel_APICOMPAT },
    ApiKey { current: TR_KEY_file_count, legacy: TR_KEY_file_count_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_file_stats, legacy: TR_KEY_file_stats_camel_APICOMPAT },
    ApiKey { current: TR_KEY_files_added, legacy: TR_KEY_files_added_camel_APICOMPAT },
    ApiKey { current: TR_KEY_files_unwanted, legacy: TR_KEY_files_unwanted_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_files_wanted, legacy: TR_KEY_files_wanted_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_flag_str, legacy: TR_KEY_flag_str_camel_APICOMPAT },
    ApiKey { current: TR_KEY_from_cache, legacy: TR_KEY_from_cache_camel_APICOMPAT },
    ApiKey { current: TR_KEY_from_dht, legacy: TR_KEY_from_dht_camel_APICOMPAT },
    ApiKey { current: TR_KEY_from_incoming, legacy: TR_KEY_from_incoming_camel_APICOMPAT },
    ApiKey { current: TR_KEY_from_lpd, legacy: TR_KEY_from_lpd_camel_APICOMPAT },
    ApiKey { current: TR_KEY_from_ltep, legacy: TR_KEY_from_ltep_camel_APICOMPAT },
    ApiKey { current: TR_KEY_from_pex, legacy: TR_KEY_from_pex_camel_APICOMPAT },
    ApiKey { current: TR_KEY_from_tracker, legacy: TR_KEY_from_tracker_camel_APICOMPAT },
    ApiKey { current: TR_KEY_has_announced, legacy: TR_KEY_has_announced_camel_APICOMPAT },
    ApiKey { current: TR_KEY_has_scraped, legacy: TR_KEY_has_scraped_camel_APICOMPAT },
    ApiKey { current: TR_KEY_hash_string, legacy: TR_KEY_hash_string_camel_APICOMPAT },
    ApiKey { current: TR_KEY_have_unchecked, legacy: TR_KEY_have_unchecked_camel_APICOMPAT },
    ApiKey { current: TR_KEY_have_valid, legacy: TR_KEY_have_valid_camel_APICOMPAT },
    ApiKey { current: TR_KEY_honors_session_limits, legacy: TR_KEY_honors_session_limits_camel_APICOMPAT },
    ApiKey { current: TR_KEY_idle_seeding_limit, legacy: TR_KEY_idle_seeding_limit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_idle_seeding_limit_enabled, legacy: TR_KEY_idle_seeding_limit_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_incomplete_dir, legacy: TR_KEY_incomplete_dir_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_incomplete_dir_enabled, legacy: TR_KEY_incomplete_dir_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_is_backup, legacy: TR_KEY_is_backup_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_downloading_from, legacy: TR_KEY_is_downloading_from_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_encrypted, legacy: TR_KEY_is_encrypted_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_finished, legacy: TR_KEY_is_finished_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_incoming, legacy: TR_KEY_is_incoming_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_private, legacy: TR_KEY_is_private_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_stalled, legacy: TR_KEY_is_stalled_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_uploading_to, legacy: TR_KEY_is_uploading_to_camel_APICOMPAT },
    ApiKey { current: TR_KEY_is_utp, legacy: TR_KEY_is_utp_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_announce_peer_count, legacy: TR_KEY_last_announce_peer_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_announce_result, legacy: TR_KEY_last_announce_result_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_announce_start_time, legacy: TR_KEY_last_announce_start_time_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_announce_succeeded, legacy: TR_KEY_last_announce_succeeded_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_announce_time, legacy: TR_KEY_last_announce_time_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_announce_timed_out, legacy: TR_KEY_last_announce_timed_out_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_scrape_result, legacy: TR_KEY_last_scrape_result_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_scrape_start_time, legacy: TR_KEY_last_scrape_start_time_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_scrape_succeeded, legacy: TR_KEY_last_scrape_succeeded_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_scrape_time, legacy: TR_KEY_last_scrape_time_camel_APICOMPAT },
    ApiKey { current: TR_KEY_last_scrape_timed_out, legacy: TR_KEY_last_scrape_timed_out_camel_APICOMPAT },
    ApiKey { current: TR_KEY_leecher_count, legacy: TR_KEY_leecher_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_left_until_done, legacy: TR_KEY_left_until_done_camel_APICOMPAT },
    ApiKey { current: TR_KEY_lpd_enabled, legacy: TR_KEY_lpd_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_magnet_link, legacy: TR_KEY_magnet_link_camel_APICOMPAT },
    ApiKey { current: TR_KEY_manual_announce_time, legacy: TR_KEY_manual_announce_time_camel_APICOMPAT },
    ApiKey { current: TR_KEY_max_connected_peers, legacy: TR_KEY_max_connected_peers_camel_APICOMPAT },
    ApiKey { current: TR_KEY_memory_bytes, legacy: TR_KEY_memory_bytes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_memory_units, legacy: TR_KEY_memory_units_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_metadata_percent_complete, legacy: TR_KEY_metadata_percent_complete_camel_APICOMPAT },
    ApiKey { current: TR_KEY_next_announce_time, legacy: TR_KEY_next_announce_time_camel_APICOMPAT },
    ApiKey { current: TR_KEY_next_scrape_time, legacy: TR_KEY_next_scrape_time_camel_APICOMPAT },
    ApiKey { current: TR_KEY_paused_torrent_count, legacy: TR_KEY_paused_torrent_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_peer_is_choked, legacy: TR_KEY_peer_is_choked_camel_APICOMPAT },
    ApiKey { current: TR_KEY_peer_is_interested, legacy: TR_KEY_peer_is_interested_camel_APICOMPAT },
    ApiKey { current: TR_KEY_peer_limit, legacy: TR_KEY_peer_limit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_limit_global, legacy: TR_KEY_peer_limit_global_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_limit_per_torrent, legacy: TR_KEY_peer_limit_per_torrent_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_port, legacy: TR_KEY_peer_port_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_port_random_on_start, legacy: TR_KEY_peer_port_random_on_start_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peers_connected, legacy: TR_KEY_peers_connected_camel_APICOMPAT },
    ApiKey { current: TR_KEY_peers_from, legacy: TR_KEY_peers_from_camel_APICOMPAT },
    ApiKey { current: TR_KEY_peers_getting_from_us, legacy: TR_KEY_peers_getting_from_us_camel_APICOMPAT },
    ApiKey { current: TR_KEY_peers_sending_to_us, legacy: TR_KEY_peers_sending_to_us_camel_APICOMPAT },
    ApiKey { current: TR_KEY_percent_complete, legacy: TR_KEY_percent_complete_camel_APICOMPAT },
    ApiKey { current: TR_KEY_percent_done, legacy: TR_KEY_percent_done_camel_APICOMPAT },
    ApiKey { current: TR_KEY_pex_enabled, legacy: TR_KEY_pex_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_piece_count, legacy: TR_KEY_piece_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_piece_size, legacy: TR_KEY_piece_size_camel_APICOMPAT },
    ApiKey { current: TR_KEY_port_forwarding_enabled, legacy: TR_KEY_port_forwarding_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_port_is_open, legacy: TR_KEY_port_is_open_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_primary_mime_type, legacy: TR_KEY_primary_mime_type_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_priority_high, legacy: TR_KEY_priority_high_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_priority_low, legacy: TR_KEY_priority_low_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_priority_normal, legacy: TR_KEY_priority_normal_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_position, legacy: TR_KEY_queue_position_camel_APICOMPAT },
    ApiKey { current: TR_KEY_queue_stalled_enabled, legacy: TR_KEY_queue_stalled_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_stalled_minutes, legacy: TR_KEY_queue_stalled_minutes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rate_download, legacy: TR_KEY_rate_download_camel_APICOMPAT },
    ApiKey { current: TR_KEY_rate_to_client, legacy: TR_KEY_rate_to_client_camel_APICOMPAT },
    ApiKey { current: TR_KEY_rate_to_peer, legacy: TR_KEY_rate_to_peer_camel_APICOMPAT },
    ApiKey { current: TR_KEY_rate_upload, legacy: TR_KEY_rate_upload_camel_APICOMPAT },
    ApiKey { current: TR_KEY_recently_active, legacy: TR_KEY_recently_active_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_recheck_progress, legacy: TR_KEY_recheck_progress_camel_APICOMPAT },
    ApiKey { current: TR_KEY_rename_partial_files, legacy: TR_KEY_rename_partial_files_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_host_whitelist, legacy: TR_KEY_rpc_host_whitelist_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_host_whitelist_enabled, legacy: TR_KEY_rpc_host_whitelist_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_version, legacy: TR_KEY_rpc_version_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_version_minimum, legacy: TR_KEY_rpc_version_minimum_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_version_semver, legacy: TR_KEY_rpc_version_semver_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_scrape_state, legacy: TR_KEY_scrape_state_camel_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_added_enabled, legacy: TR_KEY_script_torrent_added_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_added_filename, legacy: TR_KEY_script_torrent_added_filename_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_enabled, legacy: TR_KEY_script_torrent_done_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_filename, legacy: TR_KEY_script_torrent_done_filename_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_seeding_enabled, legacy: TR_KEY_script_torrent_done_seeding_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_seeding_filename, legacy: TR_KEY_script_torrent_done_seeding_filename_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_seconds_active, legacy: TR_KEY_seconds_active_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seconds_downloading, legacy: TR_KEY_seconds_downloading_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seconds_seeding, legacy: TR_KEY_seconds_seeding_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seed_idle_limit, legacy: TR_KEY_seed_idle_limit_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seed_idle_mode, legacy: TR_KEY_seed_idle_mode_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seed_queue_enabled, legacy: TR_KEY_seed_queue_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_seed_queue_size, legacy: TR_KEY_seed_queue_size_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_seed_ratio_limit, legacy: TR_KEY_seed_ratio_limit_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seed_ratio_limited, legacy: TR_KEY_seed_ratio_limited_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seed_ratio_mode, legacy: TR_KEY_seed_ratio_mode_camel_APICOMPAT },
    ApiKey { current: TR_KEY_seeder_count, legacy: TR_KEY_seeder_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_session_count, legacy: TR_KEY_session_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_session_id, legacy: TR_KEY_session_id_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_size_bytes, legacy: TR_KEY_size_bytes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_size_units, legacy: TR_KEY_size_units_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_size_when_done, legacy: TR_KEY_size_when_done_camel_APICOMPAT },
    ApiKey { current: TR_KEY_speed_bytes, legacy: TR_KEY_speed_bytes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_down, legacy: TR_KEY_speed_limit_down_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_down_enabled, legacy: TR_KEY_speed_limit_down_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_up, legacy: TR_KEY_speed_limit_up_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_up_enabled, legacy: TR_KEY_speed_limit_up_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_units, legacy: TR_KEY_speed_units_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_start_added_torrents, legacy: TR_KEY_start_added_torrents_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_start_date, legacy: TR_KEY_start_date_camel_APICOMPAT },
    ApiKey { current: TR_KEY_tcp_enabled, legacy: TR_KEY_tcp_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_added, legacy: TR_KEY_torrent_added_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_count, legacy: TR_KEY_torrent_count_camel_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_duplicate, legacy: TR_KEY_torrent_duplicate_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_file, legacy: TR_KEY_torrent_file_camel_APICOMPAT },
    ApiKey { current: TR_KEY_total_size, legacy: TR_KEY_total_size_camel_APICOMPAT },
    ApiKey { current: TR_KEY_tracker_add, legacy: TR_KEY_tracker_add_camel_APICOMPAT },
    ApiKey { current: TR_KEY_tracker_list, legacy: TR_KEY_tracker_list_camel_APICOMPAT },
    ApiKey { current: TR_KEY_tracker_remove, legacy: TR_KEY_tracker_remove_camel_APICOMPAT },
    ApiKey { current: TR_KEY_tracker_replace, legacy: TR_KEY_tracker_replace_camel_APICOMPAT },
    ApiKey { current: TR_KEY_tracker_stats, legacy: TR_KEY_tracker_stats_camel_APICOMPAT },
    ApiKey { current: TR_KEY_trash_original_torrent_files, legacy: TR_KEY_trash_original_torrent_files_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_upload_limit, legacy: TR_KEY_upload_limit_camel_APICOMPAT },
    ApiKey { current: TR_KEY_upload_limited, legacy: TR_KEY_upload_limited_camel_APICOMPAT },
    ApiKey { current: TR_KEY_upload_ratio, legacy: TR_KEY_upload_ratio_camel_APICOMPAT },
    ApiKey { current: TR_KEY_upload_speed, legacy: TR_KEY_upload_speed_camel_APICOMPAT },
    ApiKey { current: TR_KEY_uploaded_bytes, legacy: TR_KEY_uploaded_bytes_camel_APICOMPAT },
    ApiKey { current: TR_KEY_uploaded_ever, legacy: TR_KEY_uploaded_ever_camel_APICOMPAT },
    ApiKey { current: TR_KEY_utp_enabled, legacy: TR_KEY_utp_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_webseeds_sending_to_us, legacy: TR_KEY_webseeds_sending_to_us_camel_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_update, legacy: TR_KEY_blocklist_update_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_free_space, legacy: TR_KEY_free_space_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_group_get, legacy: TR_KEY_group_get_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_group_set, legacy: TR_KEY_group_set_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_port_test, legacy: TR_KEY_port_test_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_move_bottom, legacy: TR_KEY_queue_move_bottom_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_move_down, legacy: TR_KEY_queue_move_down_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_move_top, legacy: TR_KEY_queue_move_top_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_move_up, legacy: TR_KEY_queue_move_up_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_session_close, legacy: TR_KEY_session_close_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_session_get, legacy: TR_KEY_session_get_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_session_set, legacy: TR_KEY_session_set_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_session_stats, legacy: TR_KEY_session_stats_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_add, legacy: TR_KEY_torrent_add_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_get, legacy: TR_KEY_torrent_get_kebab },
    ApiKey { current: TR_KEY_torrent_reannounce, legacy: TR_KEY_torrent_reannounce_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_remove, legacy: TR_KEY_torrent_remove_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_rename_path, legacy: TR_KEY_torrent_rename_path_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_set, legacy: TR_KEY_torrent_set_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_set_location, legacy: TR_KEY_torrent_set_location_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_start, legacy: TR_KEY_torrent_start_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_start_now, legacy: TR_KEY_torrent_start_now_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_stop, legacy: TR_KEY_torrent_stop_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_verify, legacy: TR_KEY_torrent_verify_kebab_APICOMPAT },
];
//|
//| auto constexpr SessionKeys = std::array<ApiKey, 139U>{ {
//|     { TR_KEY_activity_date, TR_KEY_activity_date_kebab_APICOMPAT },
//|     { TR_KEY_added_date, TR_KEY_added_date_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_down, TR_KEY_alt_speed_down_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_enabled, TR_KEY_alt_speed_enabled_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_begin, TR_KEY_alt_speed_time_begin_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_day, TR_KEY_alt_speed_time_day_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_enabled, TR_KEY_alt_speed_time_enabled_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_time_end, TR_KEY_alt_speed_time_end_kebab_APICOMPAT },
//|     { TR_KEY_alt_speed_up, TR_KEY_alt_speed_up_kebab_APICOMPAT },
//|     { TR_KEY_announce_ip, TR_KEY_announce_ip_kebab_APICOMPAT },
//|     { TR_KEY_announce_ip_enabled, TR_KEY_announce_ip_enabled_kebab_APICOMPAT },
//|     { TR_KEY_anti_brute_force_enabled, TR_KEY_anti_brute_force_enabled_kebab_APICOMPAT },
//|     { TR_KEY_anti_brute_force_threshold, TR_KEY_anti_brute_force_threshold_kebab_APICOMPAT },
//|     { TR_KEY_bandwidth_priority, TR_KEY_bandwidth_priority_kebab_APICOMPAT },
//|     { TR_KEY_bind_address_ipv4, TR_KEY_bind_address_ipv4_kebab_APICOMPAT },
//|     { TR_KEY_bind_address_ipv6, TR_KEY_bind_address_ipv6_kebab_APICOMPAT },
//|     { TR_KEY_blocklist_date, TR_KEY_blocklist_date_kebab_APICOMPAT },
//|     { TR_KEY_blocklist_enabled, TR_KEY_blocklist_enabled_kebab_APICOMPAT },
//|     { TR_KEY_blocklist_updates_enabled, TR_KEY_blocklist_updates_enabled_kebab_APICOMPAT },
//|     { TR_KEY_blocklist_url, TR_KEY_blocklist_url_kebab_APICOMPAT },
//|     { TR_KEY_cache_size_mib, TR_KEY_cache_size_mb_kebab_APICOMPAT },
//|     { TR_KEY_compact_view, TR_KEY_compact_view_kebab_APICOMPAT },
//|     { TR_KEY_default_trackers, TR_KEY_default_trackers_kebab_APICOMPAT },
//|     { TR_KEY_details_window_height, TR_KEY_details_window_height_kebab_APICOMPAT },
//|     { TR_KEY_details_window_width, TR_KEY_details_window_width_kebab_APICOMPAT },
//|     { TR_KEY_dht_enabled, TR_KEY_dht_enabled_kebab_APICOMPAT },
//|     { TR_KEY_done_date, TR_KEY_done_date_kebab_APICOMPAT },
//|     { TR_KEY_download_dir, TR_KEY_download_dir_kebab_APICOMPAT },
//|     { TR_KEY_download_queue_enabled, TR_KEY_download_queue_enabled_kebab_APICOMPAT },
//|     { TR_KEY_download_queue_size, TR_KEY_download_queue_size_kebab_APICOMPAT },
//|     { TR_KEY_downloaded_bytes, TR_KEY_downloaded_bytes_kebab_APICOMPAT },
//|     { TR_KEY_downloading_time_seconds, TR_KEY_downloading_time_seconds_kebab_APICOMPAT },
//|     { TR_KEY_files_added, TR_KEY_files_added_kebab_APICOMPAT },
//|     { TR_KEY_filter_mode, TR_KEY_filter_mode_kebab_APICOMPAT },
//|     { TR_KEY_filter_text, TR_KEY_filter_text_kebab_APICOMPAT },
//|     { TR_KEY_filter_trackers, TR_KEY_filter_trackers_kebab_APICOMPAT },
//|     { TR_KEY_idle_limit, TR_KEY_idle_limit_kebab_APICOMPAT },
//|     { TR_KEY_idle_mode, TR_KEY_idle_mode_kebab_APICOMPAT },
//|     { TR_KEY_idle_seeding_limit, TR_KEY_idle_seeding_limit_kebab_APICOMPAT },
//|     { TR_KEY_idle_seeding_limit_enabled, TR_KEY_idle_seeding_limit_enabled_kebab_APICOMPAT },
//|     { TR_KEY_incomplete_dir, TR_KEY_incomplete_dir_kebab_APICOMPAT },
//|     { TR_KEY_incomplete_dir_enabled, TR_KEY_incomplete_dir_enabled_kebab_APICOMPAT },
//|     { TR_KEY_inhibit_desktop_hibernation, TR_KEY_inhibit_desktop_hibernation_kebab_APICOMPAT },
//|     { TR_KEY_lpd_enabled, TR_KEY_lpd_enabled_kebab_APICOMPAT },
//|     { TR_KEY_main_window_height, TR_KEY_main_window_height_kebab_APICOMPAT },
//|     { TR_KEY_main_window_is_maximized, TR_KEY_main_window_is_maximized_kebab_APICOMPAT },
//|     { TR_KEY_main_window_layout_order, TR_KEY_main_window_layout_order_kebab_APICOMPAT },
//|     { TR_KEY_main_window_width, TR_KEY_main_window_width_kebab_APICOMPAT },
//|     { TR_KEY_main_window_x, TR_KEY_main_window_x_kebab_APICOMPAT },
//|     { TR_KEY_main_window_y, TR_KEY_main_window_y_kebab_APICOMPAT },
//|     { TR_KEY_max_peers, TR_KEY_max_peers_kebab_APICOMPAT },
//|     { TR_KEY_message_level, TR_KEY_message_level_kebab_APICOMPAT },
//|     { TR_KEY_open_dialog_dir, TR_KEY_open_dialog_dir_kebab_APICOMPAT },
//|     { TR_KEY_peer_congestion_algorithm, TR_KEY_peer_congestion_algorithm_kebab_APICOMPAT },
//|     { TR_KEY_peer_limit_global, TR_KEY_peer_limit_global_kebab_APICOMPAT },
//|     { TR_KEY_peer_limit_per_torrent, TR_KEY_peer_limit_per_torrent_kebab_APICOMPAT },
//|     { TR_KEY_peer_port, TR_KEY_peer_port_kebab_APICOMPAT },
//|     { TR_KEY_peer_port_random_high, TR_KEY_peer_port_random_high_kebab_APICOMPAT },
//|     { TR_KEY_peer_port_random_low, TR_KEY_peer_port_random_low_kebab_APICOMPAT },
//|     { TR_KEY_peer_port_random_on_start, TR_KEY_peer_port_random_on_start_kebab_APICOMPAT },
//|     { TR_KEY_peer_socket_diffserv, TR_KEY_peer_socket_tos_kebab_APICOMPAT },
//|     { TR_KEY_peers2_6, TR_KEY_peers2_6_kebab_APICOMPAT },
//|     { TR_KEY_pex_enabled, TR_KEY_pex_enabled_kebab_APICOMPAT },
//|     { TR_KEY_port_forwarding_enabled, TR_KEY_port_forwarding_enabled_kebab_APICOMPAT },
//|     { TR_KEY_prompt_before_exit, TR_KEY_prompt_before_exit_kebab_APICOMPAT },
//|     { TR_KEY_queue_stalled_enabled, TR_KEY_queue_stalled_enabled_kebab_APICOMPAT },
//|     { TR_KEY_queue_stalled_minutes, TR_KEY_queue_stalled_minutes_kebab_APICOMPAT },
//|     { TR_KEY_ratio_limit, TR_KEY_ratio_limit_kebab_APICOMPAT },
//|     { TR_KEY_ratio_limit_enabled, TR_KEY_ratio_limit_enabled_kebab_APICOMPAT },
//|     { TR_KEY_ratio_mode, TR_KEY_ratio_mode_kebab_APICOMPAT },
//|     { TR_KEY_read_clipboard, TR_KEY_read_clipboard_kebab_APICOMPAT },
//|     { TR_KEY_remote_session_enabled, TR_KEY_remote_session_enabled_kebab_APICOMPAT },
//|     { TR_KEY_remote_session_host, TR_KEY_remote_session_host_kebab_APICOMPAT },
//|     { TR_KEY_remote_session_https, TR_KEY_remote_session_https_kebab_APICOMPAT },
//|     { TR_KEY_remote_session_password, TR_KEY_remote_session_password_kebab_APICOMPAT },
//|     { TR_KEY_remote_session_port, TR_KEY_remote_session_port_kebab_APICOMPAT },
//|     { TR_KEY_remote_session_requires_authentication, TR_KEY_remote_session_requres_authentication_kebab_APICOMPAT },
//|     { TR_KEY_remote_session_username, TR_KEY_remote_session_username_kebab_APICOMPAT },
//|     { TR_KEY_rename_partial_files, TR_KEY_rename_partial_files_kebab_APICOMPAT },
//|     { TR_KEY_rpc_authentication_required, TR_KEY_rpc_authentication_required_kebab_APICOMPAT },
//|     { TR_KEY_rpc_bind_address, TR_KEY_rpc_bind_address_kebab_APICOMPAT },
//|     { TR_KEY_rpc_enabled, TR_KEY_rpc_enabled_kebab_APICOMPAT },
//|     { TR_KEY_rpc_host_whitelist, TR_KEY_rpc_host_whitelist_kebab_APICOMPAT },
//|     { TR_KEY_rpc_host_whitelist_enabled, TR_KEY_rpc_host_whitelist_enabled_kebab_APICOMPAT },
//|     { TR_KEY_rpc_password, TR_KEY_rpc_password_kebab_APICOMPAT },
//|     { TR_KEY_rpc_port, TR_KEY_rpc_port_kebab_APICOMPAT },
//|     { TR_KEY_rpc_socket_mode, TR_KEY_rpc_socket_mode_kebab_APICOMPAT },
//|     { TR_KEY_rpc_url, TR_KEY_rpc_url_kebab_APICOMPAT },
//|     { TR_KEY_rpc_username, TR_KEY_rpc_username_kebab_APICOMPAT },
//|     { TR_KEY_rpc_whitelist, TR_KEY_rpc_whitelist_kebab_APICOMPAT },
//|     { TR_KEY_rpc_whitelist_enabled, TR_KEY_rpc_whitelist_enabled_kebab_APICOMPAT },
//|     { TR_KEY_scrape_paused_torrents_enabled, TR_KEY_scrape_paused_torrents_enabled_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_added_enabled, TR_KEY_script_torrent_added_enabled_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_added_filename, TR_KEY_script_torrent_added_filename_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_enabled, TR_KEY_script_torrent_done_enabled_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_filename, TR_KEY_script_torrent_done_filename_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_seeding_enabled, TR_KEY_script_torrent_done_seeding_enabled_kebab_APICOMPAT },
//|     { TR_KEY_script_torrent_done_seeding_filename, TR_KEY_script_torrent_done_seeding_filename_kebab_APICOMPAT },
//|     { TR_KEY_seconds_active, TR_KEY_seconds_active_kebab_APICOMPAT },
//|     { TR_KEY_seed_queue_enabled, TR_KEY_seed_queue_enabled_kebab_APICOMPAT },
//|     { TR_KEY_seed_queue_size, TR_KEY_seed_queue_size_kebab_APICOMPAT },
//|     { TR_KEY_seeding_time_seconds, TR_KEY_seeding_time_seconds_kebab_APICOMPAT },
//|     { TR_KEY_session_count, TR_KEY_session_count_kebab_APICOMPAT },
//|     { TR_KEY_show_backup_trackers, TR_KEY_show_backup_trackers_kebab_APICOMPAT },
//|     { TR_KEY_show_extra_peer_details, TR_KEY_show_extra_peer_details_kebab_APICOMPAT },
//|     { TR_KEY_show_filterbar, TR_KEY_show_filterbar_kebab_APICOMPAT },
//|     { TR_KEY_show_notification_area_icon, TR_KEY_show_notification_area_icon_kebab_APICOMPAT },
//|     { TR_KEY_show_options_window, TR_KEY_show_options_window_kebab_APICOMPAT },
//|     { TR_KEY_show_statusbar, TR_KEY_show_statusbar_kebab_APICOMPAT },
//|     { TR_KEY_show_toolbar, TR_KEY_show_toolbar_kebab_APICOMPAT },
//|     { TR_KEY_show_tracker_scrapes, TR_KEY_show_tracker_scrapes_kebab_APICOMPAT },
//|     { TR_KEY_sleep_per_seconds_during_verify, TR_KEY_sleep_per_seconds_during_verify_kebab_APICOMPAT },
//|     { TR_KEY_sort_mode, TR_KEY_sort_mode_kebab_APICOMPAT },
//|     { TR_KEY_sort_reversed, TR_KEY_sort_reversed_kebab_APICOMPAT },
//|     { TR_KEY_speed_Bps, TR_KEY_speed_Bps_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_down, TR_KEY_speed_limit_down_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_down_enabled, TR_KEY_speed_limit_down_enabled_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_up, TR_KEY_speed_limit_up_kebab_APICOMPAT },
//|     { TR_KEY_speed_limit_up_enabled, TR_KEY_speed_limit_up_enabled_kebab_APICOMPAT },
//|     { TR_KEY_start_added_torrents, TR_KEY_start_added_torrents_kebab_APICOMPAT },
//|     { TR_KEY_start_minimized, TR_KEY_start_minimized_kebab_APICOMPAT },
//|     { TR_KEY_statusbar_stats, TR_KEY_statusbar_stats_kebab_APICOMPAT },
//|     { TR_KEY_tcp_enabled, TR_KEY_tcp_enabled_kebab_APICOMPAT },
//|     { TR_KEY_time_checked, TR_KEY_time_checked_kebab_APICOMPAT },
//|     { TR_KEY_torrent_added_notification_enabled, TR_KEY_torrent_added_notification_enabled_kebab_APICOMPAT },
//|     { TR_KEY_torrent_added_verify_mode, TR_KEY_torrent_added_verify_mode_kebab_APICOMPAT },
//|     { TR_KEY_torrent_complete_notification_enabled, TR_KEY_torrent_complete_notification_enabled_kebab_APICOMPAT },
//|     { TR_KEY_torrent_complete_sound_command, TR_KEY_torrent_complete_sound_command_kebab_APICOMPAT },
//|     { TR_KEY_torrent_complete_sound_enabled, TR_KEY_torrent_complete_sound_enabled_kebab_APICOMPAT },
//|     { TR_KEY_trash_can_enabled, TR_KEY_trash_can_enabled_kebab_APICOMPAT },
//|     { TR_KEY_trash_original_torrent_files, TR_KEY_trash_original_torrent_files_kebab_APICOMPAT },
//|     { TR_KEY_upload_slots_per_torrent, TR_KEY_upload_slots_per_torrent_kebab_APICOMPAT },
//|     { TR_KEY_uploaded_bytes, TR_KEY_uploaded_bytes_kebab_APICOMPAT },
//|     { TR_KEY_use_global_speed_limit, TR_KEY_use_global_speed_limit_kebab_APICOMPAT },
//|     { TR_KEY_use_speed_limit, TR_KEY_use_speed_limit_kebab_APICOMPAT },
//|     { TR_KEY_utp_enabled, TR_KEY_utp_enabled_kebab_APICOMPAT },
//|     { TR_KEY_watch_dir, TR_KEY_watch_dir_kebab_APICOMPAT },
//|     { TR_KEY_watch_dir_enabled, TR_KEY_watch_dir_enabled_kebab_APICOMPAT },
//|     { TR_KEY_watch_dir_force_generic, TR_KEY_watch_dir_force_generic_kebab_APICOMPAT },
//| } };
const SessionKeys: [ApiKey; 139] = [
    ApiKey { current: TR_KEY_activity_date, legacy: TR_KEY_activity_date_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_added_date, legacy: TR_KEY_added_date_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_down, legacy: TR_KEY_alt_speed_down_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_enabled, legacy: TR_KEY_alt_speed_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_begin, legacy: TR_KEY_alt_speed_time_begin_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_day, legacy: TR_KEY_alt_speed_time_day_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_enabled, legacy: TR_KEY_alt_speed_time_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_time_end, legacy: TR_KEY_alt_speed_time_end_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_alt_speed_up, legacy: TR_KEY_alt_speed_up_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_announce_ip, legacy: TR_KEY_announce_ip_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_announce_ip_enabled, legacy: TR_KEY_announce_ip_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_anti_brute_force_enabled, legacy: TR_KEY_anti_brute_force_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_anti_brute_force_threshold, legacy: TR_KEY_anti_brute_force_threshold_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_bandwidth_priority, legacy: TR_KEY_bandwidth_priority_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_bind_address_ipv4, legacy: TR_KEY_bind_address_ipv4_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_bind_address_ipv6, legacy: TR_KEY_bind_address_ipv6_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_date, legacy: TR_KEY_blocklist_date_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_enabled, legacy: TR_KEY_blocklist_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_updates_enabled, legacy: TR_KEY_blocklist_updates_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_blocklist_url, legacy: TR_KEY_blocklist_url_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_cache_size_mib, legacy: TR_KEY_cache_size_mb_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_compact_view, legacy: TR_KEY_compact_view_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_default_trackers, legacy: TR_KEY_default_trackers_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_details_window_height, legacy: TR_KEY_details_window_height_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_details_window_width, legacy: TR_KEY_details_window_width_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_dht_enabled, legacy: TR_KEY_dht_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_done_date, legacy: TR_KEY_done_date_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_download_dir, legacy: TR_KEY_download_dir_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_download_queue_enabled, legacy: TR_KEY_download_queue_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_download_queue_size, legacy: TR_KEY_download_queue_size_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_downloaded_bytes, legacy: TR_KEY_downloaded_bytes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_downloading_time_seconds, legacy: TR_KEY_downloading_time_seconds_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_files_added, legacy: TR_KEY_files_added_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_filter_mode, legacy: TR_KEY_filter_mode_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_filter_text, legacy: TR_KEY_filter_text_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_filter_trackers, legacy: TR_KEY_filter_trackers_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_idle_limit, legacy: TR_KEY_idle_limit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_idle_mode, legacy: TR_KEY_idle_mode_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_idle_seeding_limit, legacy: TR_KEY_idle_seeding_limit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_idle_seeding_limit_enabled, legacy: TR_KEY_idle_seeding_limit_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_incomplete_dir, legacy: TR_KEY_incomplete_dir_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_incomplete_dir_enabled, legacy: TR_KEY_incomplete_dir_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_inhibit_desktop_hibernation, legacy: TR_KEY_inhibit_desktop_hibernation_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_lpd_enabled, legacy: TR_KEY_lpd_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_main_window_height, legacy: TR_KEY_main_window_height_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_main_window_is_maximized, legacy: TR_KEY_main_window_is_maximized_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_main_window_layout_order, legacy: TR_KEY_main_window_layout_order_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_main_window_width, legacy: TR_KEY_main_window_width_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_main_window_x, legacy: TR_KEY_main_window_x_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_main_window_y, legacy: TR_KEY_main_window_y_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_max_peers, legacy: TR_KEY_max_peers_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_message_level, legacy: TR_KEY_message_level_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_open_dialog_dir, legacy: TR_KEY_open_dialog_dir_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_congestion_algorithm, legacy: TR_KEY_peer_congestion_algorithm_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_limit_global, legacy: TR_KEY_peer_limit_global_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_limit_per_torrent, legacy: TR_KEY_peer_limit_per_torrent_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_port, legacy: TR_KEY_peer_port_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_port_random_high, legacy: TR_KEY_peer_port_random_high_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_port_random_low, legacy: TR_KEY_peer_port_random_low_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_port_random_on_start, legacy: TR_KEY_peer_port_random_on_start_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peer_socket_diffserv, legacy: TR_KEY_peer_socket_tos_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_peers2_6, legacy: TR_KEY_peers2_6_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_pex_enabled, legacy: TR_KEY_pex_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_port_forwarding_enabled, legacy: TR_KEY_port_forwarding_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_prompt_before_exit, legacy: TR_KEY_prompt_before_exit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_stalled_enabled, legacy: TR_KEY_queue_stalled_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_queue_stalled_minutes, legacy: TR_KEY_queue_stalled_minutes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_ratio_limit, legacy: TR_KEY_ratio_limit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_ratio_limit_enabled, legacy: TR_KEY_ratio_limit_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_ratio_mode, legacy: TR_KEY_ratio_mode_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_read_clipboard, legacy: TR_KEY_read_clipboard_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_remote_session_enabled, legacy: TR_KEY_remote_session_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_remote_session_host, legacy: TR_KEY_remote_session_host_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_remote_session_https, legacy: TR_KEY_remote_session_https_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_remote_session_password, legacy: TR_KEY_remote_session_password_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_remote_session_port, legacy: TR_KEY_remote_session_port_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_remote_session_requires_authentication, legacy: TR_KEY_remote_session_requres_authentication_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_remote_session_username, legacy: TR_KEY_remote_session_username_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rename_partial_files, legacy: TR_KEY_rename_partial_files_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_authentication_required, legacy: TR_KEY_rpc_authentication_required_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_bind_address, legacy: TR_KEY_rpc_bind_address_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_enabled, legacy: TR_KEY_rpc_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_host_whitelist, legacy: TR_KEY_rpc_host_whitelist_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_host_whitelist_enabled, legacy: TR_KEY_rpc_host_whitelist_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_password, legacy: TR_KEY_rpc_password_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_port, legacy: TR_KEY_rpc_port_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_socket_mode, legacy: TR_KEY_rpc_socket_mode_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_url, legacy: TR_KEY_rpc_url_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_username, legacy: TR_KEY_rpc_username_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_whitelist, legacy: TR_KEY_rpc_whitelist_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_rpc_whitelist_enabled, legacy: TR_KEY_rpc_whitelist_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_scrape_paused_torrents_enabled, legacy: TR_KEY_scrape_paused_torrents_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_added_enabled, legacy: TR_KEY_script_torrent_added_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_added_filename, legacy: TR_KEY_script_torrent_added_filename_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_enabled, legacy: TR_KEY_script_torrent_done_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_filename, legacy: TR_KEY_script_torrent_done_filename_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_seeding_enabled, legacy: TR_KEY_script_torrent_done_seeding_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_script_torrent_done_seeding_filename, legacy: TR_KEY_script_torrent_done_seeding_filename_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_seconds_active, legacy: TR_KEY_seconds_active_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_seed_queue_enabled, legacy: TR_KEY_seed_queue_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_seed_queue_size, legacy: TR_KEY_seed_queue_size_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_seeding_time_seconds, legacy: TR_KEY_seeding_time_seconds_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_session_count, legacy: TR_KEY_session_count_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_backup_trackers, legacy: TR_KEY_show_backup_trackers_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_extra_peer_details, legacy: TR_KEY_show_extra_peer_details_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_filterbar, legacy: TR_KEY_show_filterbar_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_notification_area_icon, legacy: TR_KEY_show_notification_area_icon_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_options_window, legacy: TR_KEY_show_options_window_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_statusbar, legacy: TR_KEY_show_statusbar_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_toolbar, legacy: TR_KEY_show_toolbar_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_show_tracker_scrapes, legacy: TR_KEY_show_tracker_scrapes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_sleep_per_seconds_during_verify, legacy: TR_KEY_sleep_per_seconds_during_verify_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_sort_mode, legacy: TR_KEY_sort_mode_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_sort_reversed, legacy: TR_KEY_sort_reversed_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_Bps, legacy: TR_KEY_speed_Bps_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_down, legacy: TR_KEY_speed_limit_down_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_down_enabled, legacy: TR_KEY_speed_limit_down_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_up, legacy: TR_KEY_speed_limit_up_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_speed_limit_up_enabled, legacy: TR_KEY_speed_limit_up_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_start_added_torrents, legacy: TR_KEY_start_added_torrents_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_start_minimized, legacy: TR_KEY_start_minimized_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_statusbar_stats, legacy: TR_KEY_statusbar_stats_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_tcp_enabled, legacy: TR_KEY_tcp_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_time_checked, legacy: TR_KEY_time_checked_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_added_notification_enabled, legacy: TR_KEY_torrent_added_notification_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_added_verify_mode, legacy: TR_KEY_torrent_added_verify_mode_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_complete_notification_enabled, legacy: TR_KEY_torrent_complete_notification_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_complete_sound_command, legacy: TR_KEY_torrent_complete_sound_command_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_torrent_complete_sound_enabled, legacy: TR_KEY_torrent_complete_sound_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_trash_can_enabled, legacy: TR_KEY_trash_can_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_trash_original_torrent_files, legacy: TR_KEY_trash_original_torrent_files_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_upload_slots_per_torrent, legacy: TR_KEY_upload_slots_per_torrent_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_uploaded_bytes, legacy: TR_KEY_uploaded_bytes_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_use_global_speed_limit, legacy: TR_KEY_use_global_speed_limit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_use_speed_limit, legacy: TR_KEY_use_speed_limit_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_utp_enabled, legacy: TR_KEY_utp_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_watch_dir, legacy: TR_KEY_watch_dir_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_watch_dir_enabled, legacy: TR_KEY_watch_dir_enabled_kebab_APICOMPAT },
    ApiKey { current: TR_KEY_watch_dir_force_generic, legacy: TR_KEY_watch_dir_force_generic_kebab_APICOMPAT },
];
//|
//| auto constexpr MethodNotFoundLegacyErrmsg = std::string_view{ "no method name" };
const MethodNotFoundLegacyErrmsg: &[u8] = b"no method name";
//|
//| namespace EncryptionModeString
//| {
mod EncryptionModeString {
//| auto constexpr PreferEncryption = std::string_view{ "preferred" };
pub const PreferEncryption: &[u8] = b"preferred";
//| auto constexpr RequireEncryption = std::string_view{ "required" };
pub const RequireEncryption: &[u8] = b"required";
//| auto constexpr PreferClear = std::string_view{ "allowed" };
pub const PreferClear: &[u8] = b"allowed";
//| auto constexpr PreferClearLegacy = std::string_view{ "tolerated" };
pub const PreferClearLegacy: &[u8] = b"tolerated";
//| } // namespace EncryptionModeString
}
//|
//| /**
//|  * Guess the error code from a legacy RPC response message.
//|  *
//|  * Use case: a modern Transmission client that parses jsonrpc needs to
//|  * connect to a legacy Transmission RPC server.
//|  *
//|  * We're not going to always get this right: There are some edge cases
//|  * where legacy Transmission's error messages are unhelpful.
//|  */
//| [[nodiscard]] JsonRpc::Error::Code guess_error_code(std::string_view const result_in)
//| {
fn guess_error_code(result_in: &[u8]) -> JsonRpc::Error::Code {
//|     using namespace JsonRpc;
// [no-equivalent: using-directive]
//|
//|     auto const result = tr_strlower(result_in);
let result = tr_strlower(result_in);
//|
//|     if (result == "success")
//|     {
if result == b"success"[..] {
//|         return Error::SUCCESS;
return JsonRpc::Error::SUCCESS;
//|     }
}
//|
//|     static auto constexpr Phrases = std::array<std::pair<std::string_view, Error::Code>, 14U>{ {
//|         { "absolute", Error::PATH_NOT_ABSOLUTE },
//|         { "couldn't fetch blocklist", Error::HTTP_ERROR },
//|         { "couldn't save", Error::SYSTEM_ERROR },
//|         { "couldn't test port", Error::HTTP_ERROR },
//|         { "file index out of range", Error::FILE_IDX_OOR },
//|         { "invalid ip protocol", Error::INVALID_PARAMS },
//|         { "invalid or corrupt torrent", Error::CORRUPT_TORRENT },
//|         { "invalid tracker list", Error::INVALID_TRACKER_LIST },
//|         { "labels cannot", Error::INVALID_PARAMS },
//|         { "no filename or metainfo specified", Error::INVALID_PARAMS },
//|         { "no location", Error::INVALID_PARAMS },
//|         { "torrent-rename-path requires 1 torrent", Error::INVALID_PARAMS },
//|         { "unrecognized info", Error::UNRECOGNIZED_INFO },
//|         { MethodNotFoundLegacyErrmsg, Error::METHOD_NOT_FOUND },
//|     } };
const Phrases: [(&[u8], JsonRpc::Error::Code); 14] = [
    (b"absolute", JsonRpc::Error::PATH_NOT_ABSOLUTE),
    (b"couldn't fetch blocklist", JsonRpc::Error::HTTP_ERROR),
    (b"couldn't save", JsonRpc::Error::SYSTEM_ERROR),
    (b"couldn't test port", JsonRpc::Error::HTTP_ERROR),
    (b"file index out of range", JsonRpc::Error::FILE_IDX_OOR),
    (b"invalid ip protocol", JsonRpc::Error::INVALID_PARAMS),
    (b"invalid or corrupt torrent", JsonRpc::Error::CORRUPT_TORRENT),
    (b"invalid tracker list", JsonRpc::Error::INVALID_TRACKER_LIST),
    (b"labels cannot", JsonRpc::Error::INVALID_PARAMS),
    (b"no filename or metainfo specified", JsonRpc::Error::INVALID_PARAMS),
    (b"no location", JsonRpc::Error::INVALID_PARAMS),
    (b"torrent-rename-path requires 1 torrent", JsonRpc::Error::INVALID_PARAMS),
    (b"unrecognized info", JsonRpc::Error::UNRECOGNIZED_INFO),
    (MethodNotFoundLegacyErrmsg, JsonRpc::Error::METHOD_NOT_FOUND),
];
//|
//|     for (auto const& [substr, code] : Phrases)
//|     {
for (substr, code) in Phrases.iter() {
//|         if (tr_strv_contains(result, substr))
//|         {
if tr_strv_contains(&result, *substr) {
//|             return code;
return *code;
//|         }
}
//|     }
}
//|
//|     return {};
return JsonRpc::Error::Code::default();
//| }
}
//|
//| struct State
//| {
//|     api_compat::Style style = {};
// [no-equivalent: field; see struct State below]
//|     bool is_free_space_response = false;
// [no-equivalent: field; see struct State below]
//|     bool is_request = false;
// [no-equivalent: field; see struct State below]
//|     bool is_response = false;
// [no-equivalent: field; see struct State below]
//|     bool is_rpc = false;
// [no-equivalent: field; see struct State below]
//|     bool is_settings = false;
// [no-equivalent: field; see struct State below]
//|     bool is_success = false;
// [no-equivalent: field; see struct State below]
//|     bool is_torrent = false;
// [no-equivalent: field; see struct State below]
//|     bool was_jsonrpc = false;
// [no-equivalent: field; see struct State below]
//|     bool was_legacy = false;
// [no-equivalent: field; see struct State below]
//|     std::deque<tr_quark> path;
// [no-equivalent: field; see struct State below]
//|
//|     [[nodiscard]] bool current_key_is_any_of(std::initializer_list<tr_quark> const pool) const noexcept
//|     {
impl State {
    pub fn current_key_is_any_of(&self, pool: &[tr_quark]) -> bool {
//|         return !std::empty(path) && std::count(std::cbegin(pool), std::cend(pool), path.back()) != 0U;
// [gap: std::initializer_list parameter; written as &[tr_quark]]
return !self.path.is_empty() && pool.iter().filter(|e| **e == *self.path.back().unwrap()).count() as isize != 0;
//|     }
}
}
//| };
#[repr(C)]
#[derive(Clone, Debug)]
struct State {
    pub style: Style,
    pub is_free_space_response: bool,
    pub is_request: bool,
    pub is_response: bool,
    pub is_rpc: bool,
    pub is_settings: bool,
    pub is_success: bool,
    pub is_torrent: bool,
    pub was_jsonrpc: bool,
    pub was_legacy: bool,
    pub path: VecDeque<tr_quark>,
}
impl State {
    pub fn new() -> Self {
        Self {
            style: Style::default(),
            is_free_space_response: false,
            is_request: false,
            is_response: false,
            is_rpc: false,
            is_settings: false,
            is_success: false,
            is_torrent: false,
            was_jsonrpc: false,
            was_legacy: false,
            path: VecDeque::new(),
        }
    }
}
impl Default for State {
    fn default() -> Self {
        State::new()
    }
}
//|
//| [[nodiscard]] State makeState(tr_variant::Map const& top)
//| {
fn makeState(top: &tr_variant__Map) -> State {
//|     auto state = State{};
let mut state = State::new();
//|
//|     state.is_request = top.contains(TR_KEY_method);
state.is_request = top.contains(TR_KEY_method);
//|     state.was_jsonrpc = top.contains(TR_KEY_jsonrpc);
state.was_jsonrpc = top.contains(TR_KEY_jsonrpc);
//|     state.was_legacy = !state.was_jsonrpc;
state.was_legacy = !state.was_jsonrpc;
//|     auto const was_jsonrpc_response = state.was_jsonrpc && (top.contains(TR_KEY_result) || top.contains(TR_KEY_error));
let was_jsonrpc_response = state.was_jsonrpc && (top.contains(TR_KEY_result) || top.contains(TR_KEY_error));
//|     auto const was_legacy_response = state.was_legacy && top.contains(TR_KEY_result);
let was_legacy_response = state.was_legacy && top.contains(TR_KEY_result);
//|     state.is_response = was_jsonrpc_response || was_legacy_response;
state.is_response = was_jsonrpc_response || was_legacy_response;
//|     state.is_rpc = state.is_request || state.is_response;
state.is_rpc = state.is_request || state.is_response;
//|     state.is_settings = !state.is_rpc;
state.is_settings = !state.is_rpc;
//|
//|     state.is_success = state.is_response &&
//|         (was_jsonrpc_response ? top.contains(TR_KEY_result) :
//|                                 top.value_if<std::string_view>(TR_KEY_result).value_or("") == "success");
state.is_success = state.is_response
    && (if was_jsonrpc_response {
        top.contains(TR_KEY_result)
    } else {
        top.value_if::<&[u8]>(TR_KEY_result).unwrap_or(b"") == &b"success"[..]
    });
//|
//|     if (auto const method = top.value_if<std::string_view>(TR_KEY_method))
//|     {
{ let method = top.value_if::<&[u8]>(TR_KEY_method); if method.is_some() {
//|         auto const key = tr_quark_lookup(*method);
let key = tr_quark_lookup(method.unwrap());
//|         state.is_torrent = key &&
//|             (*key == TR_KEY_torrent_get || *key == TR_KEY_torrent_get_kebab || *key == TR_KEY_torrent_set ||
//|              *key == TR_KEY_torrent_set_kebab_APICOMPAT);
state.is_torrent = key.is_some()
    && (key.unwrap() == TR_KEY_torrent_get
        || key.unwrap() == TR_KEY_torrent_get_kebab
        || key.unwrap() == TR_KEY_torrent_set
        || key.unwrap() == TR_KEY_torrent_set_kebab_APICOMPAT);
//|     }
} }
//|
//|     if (state.is_response)
//|     {
if state.is_response {
//|         if (auto const* const args = top.find_if<tr_variant::Map>(state.was_jsonrpc ? TR_KEY_result : TR_KEY_arguments))
//|         {
{ let args = top.find_if__2::<tr_variant__Map>(if state.was_jsonrpc { TR_KEY_result } else { TR_KEY_arguments }); if let Some(args) = args {
//|             state.is_free_space_response = args->contains(TR_KEY_path) &&
//|                 args->contains(state.was_jsonrpc ? TR_KEY_size_bytes : TR_KEY_size_bytes_kebab_APICOMPAT);
state.is_free_space_response = args.contains(TR_KEY_path)
    && args.contains(if state.was_jsonrpc { TR_KEY_size_bytes } else { TR_KEY_size_bytes_kebab_APICOMPAT });
//|             state.is_torrent = args->contains(TR_KEY_torrents);
state.is_torrent = args.contains(TR_KEY_torrents);
//|         }
} }
//|     }
}
//|
//|     return state;
return state;
//| }
}
//|
//| [[nodiscard]] tr_quark constexpr convert_key(State const& state, tr_quark const src)
//| {
fn convert_key(state: &State, src: tr_quark) -> tr_quark {
//|     // special cases here
//|
//|     // Crazy case:
//|     // download-dir in Tr4 session-get
//|     // downloadDir in Tr4 torrent-get
//|     // download_dir in Tr5
//|     if (state.is_rpc &&
//|         (src == TR_KEY_download_dir_camel_APICOMPAT || src == TR_KEY_download_dir_kebab_APICOMPAT ||
//|          src == TR_KEY_download_dir))
//|     {
if state.is_rpc && (src == TR_KEY_download_dir_camel_APICOMPAT || src == TR_KEY_download_dir_kebab_APICOMPAT || src == TR_KEY_download_dir) {
//|         if (state.style == Style::Tr5)
//|         {
if state.style == Style::Tr5 {
//|             return TR_KEY_download_dir;
return TR_KEY_download_dir;
//|         }
}
//|
//|         if (state.is_torrent)
//|         {
if state.is_torrent {
//|             return TR_KEY_download_dir_camel_APICOMPAT;
return TR_KEY_download_dir_camel_APICOMPAT;
//|         }
}
//|
//|         return TR_KEY_download_dir_kebab_APICOMPAT;
return TR_KEY_download_dir_kebab_APICOMPAT;
//|     }
}
//|
//|     // Crazy case:
//|     // totalSize in Tr4 torrent-get
//|     // total_size in Tr4 free-space
//|     // total_size in Tr5
//|     if (state.is_rpc && state.is_free_space_response && (src == TR_KEY_total_size || src == TR_KEY_total_size_camel_APICOMPAT))
//|     {
if state.is_rpc && state.is_free_space_response && (src == TR_KEY_total_size || src == TR_KEY_total_size_camel_APICOMPAT) {
//|         return state.style == Style::Tr5 || state.is_free_space_response ? TR_KEY_total_size :
//|                                                                            TR_KEY_total_size_camel_APICOMPAT;
// [upstream-bug: UB-api_compat-001]
return if state.style == Style::Tr5 || state.is_free_space_response {
    TR_KEY_total_size
} else {
    TR_KEY_total_size_camel_APICOMPAT
};
//|     }
}
//|
//|     // Crazy cases done.
//|     // Now for the lookup tables
//|
//|     if (state.style == Style::Tr5)
//|     {
if state.style == Style::Tr5 {
//|         for (auto const [current, legacy] : RpcKeys)
//|         {
for ApiKey { current, legacy } in RpcKeys.iter().copied() {
//|             if (src == current || src == legacy)
//|             {
if src == current || src == legacy {
//|                 return current;
return current;
//|             }
}
//|         }
}
//|         for (auto const [current, legacy] : SessionKeys)
//|         {
for ApiKey { current, legacy } in SessionKeys.iter().copied() {
//|             if (src == current || src == legacy)
//|             {
if src == current || src == legacy {
//|                 return current;
return current;
//|             }
}
//|         }
}
//|     }
//|     else if (state.is_rpc) // legacy RPC
//|     {
} else if state.is_rpc {
//|         for (auto const [current, legacy] : RpcKeys)
//|         {
for ApiKey { current, legacy } in RpcKeys.iter().copied() {
//|             if (src == current || src == legacy)
//|             {
if src == current || src == legacy {
//|                 return legacy;
return legacy;
//|             }
}
//|         }
}
//|     }
//|     else // legacy datafiles
//|     {
} else {
//|         for (auto const [current, legacy] : SessionKeys)
//|         {
for ApiKey { current, legacy } in SessionKeys.iter().copied() {
//|             if (src == current || src == legacy)
//|             {
if src == current || src == legacy {
//|                 return legacy;
return legacy;
//|             }
}
//|         }
}
//|     }
}
//|
//|     return src;
return src;
//| }
}
//|
//| [[nodiscard]] std::optional<std::string_view> convert_string(State const& state, std::string_view const src)
//| {
fn convert_string(state: &State, src: &[u8]) -> Option<&'static [u8]> {
//|     if (state.is_settings && state.current_key_is_any_of({ TR_KEY_sort_mode, TR_KEY_sort_mode_kebab_APICOMPAT }))
//|     {
if state.is_settings && state.current_key_is_any_of(&[TR_KEY_sort_mode, TR_KEY_sort_mode_kebab_APICOMPAT]) {
//|         static auto constexpr Strings = std::array<std::pair<std::string_view /*Tr5*/, std::string_view /*Tr4*/>, 10U>{ {
//|             { "sort_by_activity", "sort-by-activity" },
//|             { "sort_by_age", "sort-by-age" },
//|             { "sort_by_eta", "sort-by-eta" },
//|             { "sort_by_id", "sort-by-id" },
//|             { "sort_by_name", "sort-by-name" },
//|             { "sort_by_progress", "sort-by-progress" },
//|             { "sort_by_queue", "sort-by-queue" },
//|             { "sort_by_ratio", "sort-by-ratio" },
//|             { "sort_by_size", "sort-by-size" },
//|             { "sort_by_state", "sort-by-state" },
//|         } };
const Strings: [(&[u8], &[u8]); 10] = [
    (b"sort_by_activity", b"sort-by-activity"),
    (b"sort_by_age", b"sort-by-age"),
    (b"sort_by_eta", b"sort-by-eta"),
    (b"sort_by_id", b"sort-by-id"),
    (b"sort_by_name", b"sort-by-name"),
    (b"sort_by_progress", b"sort-by-progress"),
    (b"sort_by_queue", b"sort-by-queue"),
    (b"sort_by_ratio", b"sort-by-ratio"),
    (b"sort_by_size", b"sort-by-size"),
    (b"sort_by_state", b"sort-by-state"),
];
//|         for (auto const& [current, legacy] : Strings)
//|         {
for (current, legacy) in Strings.iter() {
//|             if (src == current || src == legacy)
//|             {
if src == *current || src == *legacy {
//|                 return state.style == Style::Tr5 ? current : legacy;
return Some(if state.style == Style::Tr5 { *current } else { *legacy });
//|             }
}
//|         }
}
//|     }
}
//|
//|     if (state.is_settings && state.current_key_is_any_of({ TR_KEY_filter_mode, TR_KEY_filter_mode_kebab_APICOMPAT }))
//|     {
if state.is_settings && state.current_key_is_any_of(&[TR_KEY_filter_mode, TR_KEY_filter_mode_kebab_APICOMPAT]) {
//|         static auto constexpr Strings = std::array<std::pair<std::string_view, std::string_view>, 8U>{ {
//|             { "show_active", "show-active" },
//|             { "show_all", "show-all" },
//|             { "show_downloading", "show-downloading" },
//|             { "show_error", "show-error" },
//|             { "show_finished", "show-finished" },
//|             { "show_paused", "show-paused" },
//|             { "show_seeding", "show-seeding" },
//|             { "show_verifying", "show-verifying" },
//|         } };
const Strings: [(&[u8], &[u8]); 8] = [
    (b"show_active", b"show-active"),
    (b"show_all", b"show-all"),
    (b"show_downloading", b"show-downloading"),
    (b"show_error", b"show-error"),
    (b"show_finished", b"show-finished"),
    (b"show_paused", b"show-paused"),
    (b"show_seeding", b"show-seeding"),
    (b"show_verifying", b"show-verifying"),
];
//|         for (auto const& [current, legacy] : Strings)
//|         {
for (current, legacy) in Strings.iter() {
//|             if (src == current || src == legacy)
//|             {
if src == *current || src == *legacy {
//|                 return state.style == Style::Tr5 ? current : legacy;
return Some(if state.style == Style::Tr5 { *current } else { *legacy });
//|             }
}
//|         }
}
//|     }
}
//|
//|     // TODO(ckerr): replace `new_key == TR_KEY_TORRENTS` here to turn on convert
//|     // if it's an array inside an array val whose key was `torrents`.
//|     // This is for the edge case of table mode: `torrents : [ [ 'key1', 'key2' ], [ ... ] ]`
//|     if (state.is_rpc && state.current_key_is_any_of({ TR_KEY_method, TR_KEY_fields, TR_KEY_ids, TR_KEY_torrents }))
//|     {
if state.is_rpc && state.current_key_is_any_of(&[TR_KEY_method, TR_KEY_fields, TR_KEY_ids, TR_KEY_torrents]) {
//|         if (auto const old_key = tr_quark_lookup(src))
//|         {
{ let old_key = tr_quark_lookup(src); if old_key.is_some() {
//|             if (auto const new_key = convert_key(state, *old_key); *old_key != new_key)
//|             {
{ let new_key = convert_key(state, old_key.unwrap()); if old_key.unwrap() != new_key {
//|                 return tr_quark_get_string_view(new_key);
return Some(tr_quark_get_string_view(new_key));
//|             }
} }
//|         }
} }
//|     }
}
//|
//|     return {};
return None;
//| }
}
//|
//| void convert_keys(tr_variant& var, State& state)
//| {
fn convert_keys(var: &mut tr_variant, state: &mut State) {
//|     var.visit(
//|         [&state](auto& val)
//|         {
// [glue: R4.11] the generic lambda is a visitor: tr_variant__VisitorMut has one method per alternative. Each `if constexpr` branch below is an inherent method at its own position; the trait impl after the lambda forwards to them.
// [glue: R4.6] `val` is a std::string or a std::string_view in the first branch: a local trait, one impl per type.
trait convert_keys__Str {
    fn as_sv(&self) -> &[u8];
    fn assign(&mut self, v: &'static [u8]);
}
impl convert_keys__Str for Vec<u8> {
    fn as_sv(&self) -> &[u8] {
        self.as_slice()
    }
    fn assign(&mut self, v: &'static [u8]) {
        *self = v.to_vec();
    }
}
impl convert_keys__Str for *const [u8] {
    fn as_sv(&self) -> &[u8] {
        // SAFETY: the stored view is valid for the variant's lifetime, as upstream requires of unmanaged strings.
        unsafe { &**self }
    }
    fn assign(&mut self, v: &'static [u8]) {
        *self = v as *const [u8];
    }
}
struct convert_keys__lambda<'a> {
    state: &'a mut State,
}
//|             using ValueType = std::decay_t<decltype(val)>;
// [no-equivalent: alias of the lambda's parameter type; each visitor method below is for one type]
//|
//|             if constexpr (std::is_same_v<ValueType, std::string> || std::is_same_v<ValueType, std::string_view>)
//|             {
impl<'a> convert_keys__lambda<'a> {
    fn operator_call_string<V: convert_keys__Str>(&mut self, val: &mut V) {
//|                 if (auto const new_val = convert_string(state, val))
//|                 {
{ let new_val = convert_string(&*self.state, val.as_sv()); if new_val.is_some() {
//|                     val = *new_val;
val.assign(new_val.unwrap());
//|                 }
} }
//|             }
}
}
//|             else if constexpr (std::is_same_v<ValueType, tr_variant::Vector>)
//|             {
impl<'a> convert_keys__lambda<'a> {
    fn operator_call_Vector(&mut self, val: &mut tr_variant__Vector) {
//|                 for (auto& child : val)
//|                 {
for child in val.iter_mut() {
//|                     convert_keys(child, state);
convert_keys(child, &mut *self.state);
//|                 }
}
//|             }
}
}
//|             else if constexpr (std::is_same_v<ValueType, tr_variant::Map>)
//|             {
impl<'a> convert_keys__lambda<'a> {
    fn operator_call_Map(&mut self, val: &mut tr_variant__Map) {
        // [deviation: api_compat.001]
        let val__p: *mut tr_variant__Map = val;
//|                 for (auto& [old_key, child] : val)
//|                 {
// SAFETY: val__p is val, which outlives the loop; replace_key() below never invalidates the iteration, as the upstream comment states.
for (old_key, child) in unsafe { (*val__p).iter_mut() } {
//|                     auto const new_key = convert_key(state, old_key);
let new_key = convert_key(&*self.state, *old_key);
//|
//|                     // maybe change the key.
//|                     // IMPORTANT: this is safe even inside a range loop of `val`:
//|                     // tr_variant.replace_key() does not invalidate iterators
//|                     if (old_key != new_key)
//|                     {
if *old_key != new_key {
//|                         val.replace_key(old_key, new_key);
// SAFETY: val__p is val, which outlives the loop; replace_key() only rewrites a key and never reallocates.
unsafe { (*val__p).replace_key(*old_key, new_key); }
//|                     }
}
//|
//|                     state.path.push_back(new_key);
self.state.path.push_back(new_key);
//|                     convert_keys(child, state);
convert_keys(child, &mut *self.state);
//|                     state.path.pop_back();
self.state.path.pop_back();
//|                 }
}
//|             }
}
}
//|         });
impl<'a> tr_variant__VisitorMut for convert_keys__lambda<'a> {
    type Output = ();
    fn operator_call(&mut self, val: &mut ()) {}
    fn operator_call__2(&mut self, val: &mut shim::nullptr_t) {}
    fn operator_call__3(&mut self, val: &mut bool) {}
    fn operator_call__4(&mut self, val: &mut i64) {}
    fn operator_call__5(&mut self, val: &mut f64) {}
    fn operator_call__6(&mut self, val: &mut Vec<u8>) {
        self.operator_call_string(val)
    }
    fn operator_call__7(&mut self, val: &mut *const [u8]) {
        self.operator_call_string(val)
    }
    fn operator_call__8(&mut self, val: &mut tr_variant__Vector) {
        self.operator_call_Vector(val)
    }
    fn operator_call__9(&mut self, val: &mut tr_variant__Map) {
        self.operator_call_Map(val)
    }
}
var.visit(convert_keys__lambda { state: state });
//| }
}
//|
//| void convert_settings_encryption(tr_variant::Map& top, State const& state)
//| {
fn convert_settings_encryption(top: &mut tr_variant__Map, state: &State) {
//|     if (state.is_rpc)
//|     {
if state.is_rpc {
//|         return;
return;
//|     }
}
//|
//|     if (state.style == Style::Tr4)
//|     {
if state.style == Style::Tr4 {
//|         using namespace EncryptionModeString;
// [no-equivalent: using-directive]
//|         if (auto const encryption = top.value_if<std::string_view>(TR_KEY_encryption); encryption == PreferEncryption)
//|         {
{ let encryption = top.value_if::<&[u8]>(TR_KEY_encryption); if encryption == Some(EncryptionModeString::PreferEncryption) {
//|             top.insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_PREFERRED);
top.insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_PREFERRED);
//|         }
//|         else if (encryption == RequireEncryption)
//|         {
} else if encryption == Some(EncryptionModeString::RequireEncryption) {
//|             top.insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_REQUIRED);
top.insert_or_assign(TR_KEY_encryption, TR_ENCRYPTION_REQUIRED);
//|         }
//|         else if (encryption == PreferClear)
//|         {
} else if encryption == Some(EncryptionModeString::PreferClear) {
//|             top.insert_or_assign(TR_KEY_encryption, TR_CLEAR_PREFERRED);
top.insert_or_assign(TR_KEY_encryption, TR_CLEAR_PREFERRED);
//|         }
} }
//|     }
}
//|
//|     if (state.style == Style::Tr5)
//|     {
if state.style == Style::Tr5 {
//|         if (auto const* const encryption = top.find_if<int64_t>(TR_KEY_encryption))
//|         {
{ let encryption = top.find_if::<i64>(TR_KEY_encryption); if let Some(encryption) = encryption {
//|             top.insert_or_assign(TR_KEY_encryption, serializer::to_variant(static_cast<tr_encryption_mode>(*encryption)));
// [deviation: api_compat.002]
let value = to_variant(&tr_encryption_mode(*encryption as u8));
top.insert_or_assign(TR_KEY_encryption, value);
//|         }
} }
//|     }
}
//| }
}
// [gap: implicit conversion of an unscoped enum to int64_t in tr_variant's converting constructor (variant.rs note on tr_variant__Val)]
impl tr_variant__Val for tr_encryption_mode {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//|
//| namespace convert_jsonrpc_helpers
//| {
mod convert_jsonrpc_helpers {
use super::*;
//| void convert_files_wanted(tr_variant::Vector& wanted, State const& state)
//| {
pub fn convert_files_wanted(wanted: &mut tr_variant__Vector, state: &State) {
//|     auto ret = tr_variant::Vector{};
let mut ret = tr_variant__Vector::new();
//|     ret.reserve(std::size(wanted));
ret.reserve(wanted.len());
//|     for (auto const& var : wanted)
//|     {
for var in wanted.iter() {
//|         if (state.style == Style::Tr5)
//|         {
if state.style == Style::Tr5 {
//|             if (auto const val = var.value_if<bool>())
//|             {
{ let val = var.value_if__2::<bool>(); if val.is_some() {
//|                 ret.emplace_back(*val);
ret.push(tr_variant::new__2(val.unwrap()));
//|             }
//|             else
//|             {
} else {
//|                 return;
return;
//|             }
} }
//|         }
//|         else
//|         {
} else {
//|             if (auto const val = var.value_if<int64_t>(); val == 0 || val == 1)
//|             {
{ let val = var.value_if__2::<i64>(); if val == Some(0) || val == Some(1) {
//|                 ret.emplace_back(*val);
ret.push(tr_variant::new__2(val.unwrap()));
//|             }
//|             else
//|             {
} else {
//|                 return;
return;
//|             }
} }
//|         }
}
//|     }
}
//|
//|     wanted = std::move(ret);
*wanted = ret;
//| }
}
//|
//| void convert_files_wanted_response(tr_variant::Map& top, State const& state)
//| {
pub fn convert_files_wanted_response(top: &mut tr_variant__Map, state: &State) {
//|     if (auto* const args = top.find_if<tr_variant::Map>(state.style == Style::Tr5 ? TR_KEY_result : TR_KEY_arguments))
//|     {
{ let args = top.find_if::<tr_variant__Map>(if state.style == Style::Tr5 { TR_KEY_result } else { TR_KEY_arguments }); if let Some(args) = args {
//|         if (auto* const torrents = args->find_if<tr_variant::Vector>(TR_KEY_torrents);
//|             torrents != nullptr && !std::empty(*torrents))
//|         {
{ let torrents = args.find_if::<tr_variant__Vector>(TR_KEY_torrents); if torrents.is_some() && !torrents.as_ref().unwrap().is_empty() {
//|             // TrFormat::Table
//|             if (auto* const first_vec = torrents->front().get_if<tr_variant::Vector>();
//|                 first_vec != nullptr && !std::empty(*first_vec))
//|             {
{ let first_vec = torrents.as_mut().unwrap().first_mut().unwrap().get_if::<tr_variant__Vector>(); if first_vec.is_some() && !first_vec.as_ref().unwrap().is_empty() {
//|                 if (auto const wanted_iter = std::find_if(
//|                         std::begin(*first_vec),
//|                         std::end(*first_vec),
//|                         [](tr_variant const& v)
//|                         { return v.value_if<std::string_view>() == tr_quark_get_string_view(TR_KEY_wanted); });
//|                     wanted_iter != std::end(*first_vec))
//|                 {
{ let wanted_iter = first_vec.as_ref().unwrap().iter().position(|v: &tr_variant| {
    return v.value_if__2::<&[u8]>() == Some(tr_quark_get_string_view(TR_KEY_wanted));
}).unwrap_or(first_vec.as_ref().unwrap().len());
if wanted_iter != first_vec.as_ref().unwrap().len() {
//|                     auto const wanted_idx = static_cast<size_t>(wanted_iter - std::begin(*first_vec));
let wanted_idx = ((wanted_iter as isize) - 0) as usize;
//|                     for (auto it = std::next(std::begin(*torrents)); it != std::end(*torrents); ++it)
//|                     {
{ let mut it: usize = 0 + 1; while it != torrents.as_ref().unwrap().len() {
//|                         if (auto* const row = it->get_if<tr_variant::Vector>(); row != nullptr && wanted_idx < std::size(*row))
//|                         {
{ let row = torrents.as_mut().unwrap()[it].get_if::<tr_variant__Vector>(); if row.is_some() && wanted_idx < row.as_ref().unwrap().len() {
//|                             if (auto* const wanted = (*row)[wanted_idx].get_if<tr_variant::Vector>())
//|                             {
{ let wanted = row.as_mut().unwrap()[wanted_idx].get_if::<tr_variant__Vector>(); if let Some(wanted) = wanted {
//|                                 convert_files_wanted(*wanted, state);
convert_files_wanted(wanted, state);
//|                             }
} }
//|                         }
} }
//|                     }
it += 1;
} }
//|                 }
} }
//|             }
//|             // TrFormat::Object
//|             else if (torrents->front().index() == tr_variant::MapIndex)
//|             {
} else if torrents.as_ref().unwrap().first().unwrap().index() == tr_variant::MapIndex.0 as usize {
//|                 for (auto& var : *torrents)
//|                 {
for var in torrents.as_mut().unwrap().iter_mut() {
//|                     if (auto* const map = var.get_if<tr_variant::Map>())
//|                     {
{ let map = var.get_if::<tr_variant__Map>(); if let Some(map) = map {
//|                         if (auto* const wanted = map->find_if<tr_variant::Vector>(TR_KEY_wanted))
//|                         {
{ let wanted = map.find_if::<tr_variant__Vector>(TR_KEY_wanted); if let Some(wanted) = wanted {
//|                             convert_files_wanted(*wanted, state);
convert_files_wanted(wanted, state);
//|                         }
} }
//|                     }
} }
//|                 }
}
//|             }
} }
//|         }
} }
//|     }
} }
//| }
}
//|
//| // ---
//|
//| void convert_encryption(tr_variant& var, State const& state)
//| {
pub fn convert_encryption(var: &mut tr_variant, state: &State) {
//|     using namespace EncryptionModeString;
// [no-equivalent: using-directive]
//|     if (auto const val = var.value_if<std::string_view>())
//|     {
{ let val = var.value_if::<&[u8]>(); if val.is_some() {
//|         switch (state.style)
//|         {
match state.style {
//|         case Style::Tr5:
Style::Tr5 => {
//|             if (val == PreferClearLegacy)
//|             {
if val == Some(EncryptionModeString::PreferClearLegacy) {
//|                 var = tr_variant::unmanaged_string(PreferClear);
*var = tr_variant::unmanaged_string(EncryptionModeString::PreferClear);
//|             }
}
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         case Style::Tr4:
Style::Tr4 => {
//|             if (val == PreferClear)
//|             {
if val == Some(EncryptionModeString::PreferClear) {
//|                 var = tr_variant::unmanaged_string(PreferClearLegacy);
*var = tr_variant::unmanaged_string(EncryptionModeString::PreferClearLegacy);
//|             }
}
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         }
_ => {}
}
//|     }
} }
//| }
}
//| } // namespace convert_jsonrpc_helpers
}
//|
//| // jsonrpc <-> legacy rpc conversion
//| void convert_jsonrpc(tr_variant::Map& top, State const& state)
//| {
fn convert_jsonrpc(top: &mut tr_variant__Map, state: &State) {
//|     using namespace convert_jsonrpc_helpers;
// [no-equivalent: using-directive]
//|
//|     if (!state.is_rpc)
//|     {
if !state.is_rpc {
//|         return;
return;
//|     }
}
//|
//|     auto const is_jsonrpc = state.style == Style::Tr5;
let is_jsonrpc = state.style == Style::Tr5;
//|     auto const is_legacy = state.style != Style::Tr5;
let is_legacy = state.style != Style::Tr5;
//|
//|     // - use `jsonrpc` in jsonrpc, but not in legacy
//|     // - use `id` in jsonrpc; use `tag` in legacy
//|     if (is_jsonrpc)
//|     {
if is_jsonrpc {
//|         top.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
top.try_emplace(TR_KEY_jsonrpc, tr_variant::unmanaged_string(JsonRpc::Version));
//|         if (auto const tag = top.value_if<int64_t>(TR_KEY_tag); state.was_legacy && !tag)
//|         {
{ let tag = top.value_if::<i64>(TR_KEY_tag); if state.was_legacy && tag.is_none() {
//|             top.erase(TR_KEY_tag);
top.erase(TR_KEY_tag);
//|         }
} }
//|         top.replace_key(TR_KEY_tag, TR_KEY_id);
top.replace_key(TR_KEY_tag, TR_KEY_id);
//|     }
//|     else
//|     {
} else {
//|         top.erase(TR_KEY_jsonrpc);
top.erase(TR_KEY_jsonrpc);
//|         top.replace_key(TR_KEY_id, TR_KEY_tag);
top.replace_key(TR_KEY_id, TR_KEY_tag);
//|         if (auto const tag = top.find_if<int64_t>(TR_KEY_tag); state.was_jsonrpc && tag == nullptr)
//|         {
{ let tag = top.find_if::<i64>(TR_KEY_tag); if state.was_jsonrpc && tag.is_none() {
//|             top.erase(TR_KEY_tag);
top.erase(TR_KEY_tag);
//|         }
} }
//|     }
}
//|
//|     if (state.is_response && is_legacy && state.is_success && state.was_jsonrpc)
//|     {
if state.is_response && is_legacy && state.is_success && state.was_jsonrpc {
//|         // in legacy messages:
//|         // - move `result` to `arguments`
//|         // - add `result: "success"`
//|         top.replace_key(TR_KEY_result, TR_KEY_arguments);
top.replace_key(TR_KEY_result, TR_KEY_arguments);
//|         top.try_emplace(TR_KEY_result, tr_variant::unmanaged_string("success"));
top.try_emplace(TR_KEY_result, tr_variant::unmanaged_string(b"success"));
//|
//|         convert_files_wanted_response(top, state);
convert_jsonrpc_helpers::convert_files_wanted_response(top, state);
//|
//|         if (auto* const args = top.find_if<tr_variant::Map>(TR_KEY_arguments))
//|         {
{ let args = top.find_if::<tr_variant__Map>(TR_KEY_arguments); if let Some(args) = args {
//|             if (auto const iter = args->find(TR_KEY_encryption); iter != std::end(*args))
//|             {
{ let iter = args.find(TR_KEY_encryption); if iter != args.end() {
//|                 convert_encryption(iter->second, state);
// [gap: tr_variant::Map iterator; Map::find() is taken to return a position into the private vec_ (R4.15), so iter->second is vec_[iter].1]
convert_jsonrpc_helpers::convert_encryption(&mut args.vec_[iter].1, state);
//|             }
} }
//|         }
} }
//|     }
}
//|
//|     if (state.is_response && is_legacy && !state.is_success)
//|     {
if state.is_response && is_legacy && !state.is_success {
//|         // in legacy error responses:
//|         // - copy `error.data.error_string` to `result`
//|         // - remove `error` object
//|         // - add an empty `arguments` object
//|         if (auto* error_ptr = top.find_if<tr_variant::Map>(TR_KEY_error))
//|         {
{ let error_ptr = top.find_if::<tr_variant__Map>(TR_KEY_error); if let Some(error_ptr) = error_ptr {
//|             // move the `error` object before memory reallocations invalidate the pointer
//|             auto error = std::move(*error_ptr);
let mut error = std::mem::take(error_ptr);
//|             top.erase(TR_KEY_error);
top.erase(TR_KEY_error);
//|
//|             // crazy case: current and legacy METHOD_NOT_FOUND has different error messages
//|             if (auto const code = error.value_if<int64_t>(TR_KEY_code); code && *code == JsonRpc::Error::METHOD_NOT_FOUND)
//|             {
{ let code = error.value_if::<i64>(TR_KEY_code); if code.is_some() && code.unwrap() == (JsonRpc::Error::METHOD_NOT_FOUND.0 as i64) {
//|                 top.try_emplace(TR_KEY_result, tr_variant::unmanaged_string(MethodNotFoundLegacyErrmsg));
top.try_emplace(TR_KEY_result, tr_variant::unmanaged_string(MethodNotFoundLegacyErrmsg));
//|             }
} }
//|
//|             if (auto* data = error.find_if<tr_variant::Map>(TR_KEY_data))
//|             {
{ let data = error.find_if::<tr_variant__Map>(TR_KEY_data); if let Some(data) = data {
//|                 if (auto const errmsg = data->value_if<std::string_view>(TR_KEY_error_string_camel_APICOMPAT))
//|                 {
{ let errmsg = data.value_if::<&[u8]>(TR_KEY_error_string_camel_APICOMPAT); if errmsg.is_some() {
//|                     top.try_emplace(TR_KEY_result, *errmsg);
top.try_emplace(TR_KEY_result, errmsg.unwrap());
//|                 }
} }
//|
//|                 if (auto const result = data->find(TR_KEY_result); result != std::end(*data))
//|                 {
{ let result = data.find(TR_KEY_result); if result != data.end() {
//|                     top.try_emplace(TR_KEY_arguments, std::move(result->second));
// [gap: tr_variant::Map iterator; Map::find() is taken to return a position into the private vec_ (R4.15), so iter->second is vec_[iter].1]
top.try_emplace(TR_KEY_arguments, std::mem::take(&mut data.vec_[result].1));
//|                 }
} }
//|             }
} }
//|
//|             if (auto const errmsg = error.value_if<std::string_view>(TR_KEY_message))
//|             {
{ let errmsg = error.value_if::<&[u8]>(TR_KEY_message); if errmsg.is_some() {
//|                 top.try_emplace(TR_KEY_result, *errmsg);
top.try_emplace(TR_KEY_result, errmsg.unwrap());
//|             }
} }
//|         }
} }
//|
//|         top.try_emplace(TR_KEY_arguments, tr_variant::make_map());
top.try_emplace(TR_KEY_arguments, tr_variant::make_map(0));
//|     }
}
//|
//|     if (state.is_response && is_jsonrpc && state.is_success && state.was_legacy)
//|     {
if state.is_response && is_jsonrpc && state.is_success && state.was_legacy {
//|         top.erase(TR_KEY_result);
top.erase(TR_KEY_result);
//|         top.replace_key(TR_KEY_arguments, TR_KEY_result);
top.replace_key(TR_KEY_arguments, TR_KEY_result);
//|
//|         convert_files_wanted_response(top, state);
convert_jsonrpc_helpers::convert_files_wanted_response(top, state);
//|
//|         if (auto* const result = top.find_if<tr_variant::Map>(TR_KEY_result))
//|         {
{ let result = top.find_if::<tr_variant__Map>(TR_KEY_result); if let Some(result) = result {
//|             if (auto const iter = result->find(TR_KEY_encryption); iter != std::end(*result))
//|             {
{ let iter = result.find(TR_KEY_encryption); if iter != result.end() {
//|                 convert_encryption(iter->second, state);
// [gap: tr_variant::Map iterator; Map::find() is taken to return a position into the private vec_ (R4.15), so iter->second is vec_[iter].1]
convert_jsonrpc_helpers::convert_encryption(&mut result.vec_[iter].1, state);
//|             }
} }
//|         }
} }
//|     }
}
//|
//|     if (state.is_response && is_jsonrpc && !state.is_success && state.was_legacy)
//|     {
if state.is_response && is_jsonrpc && !state.is_success && state.was_legacy {
//|         // in jsonrpc error message:
//|         // - copy `result` to `error.data.error_string`
//|         // - ensure `error` object exists and is well-formatted
//|         // - remove `result`
//|         auto const errstr = top.value_if<std::string_view>(TR_KEY_result).value_or("unknown error");
let errstr = top.value_if::<&[u8]>(TR_KEY_result).unwrap_or(b"unknown error");
//|         auto error = tr_variant::Map{ 3U };
let mut error = tr_variant__Map::new__2(3);
//|         auto data = tr_variant::Map{ 2U };
let mut data = tr_variant__Map::new__2(2);
//|         auto const code = guess_error_code(errstr);
let code = guess_error_code(errstr);
//|         auto const errmsg = JsonRpc::Error::to_string(code);
let errmsg = JsonRpc::Error::to_string(code);
//|         error.try_emplace(TR_KEY_code, code);
error.try_emplace(TR_KEY_code, code);
//|         error.try_emplace(TR_KEY_message, errmsg);
error.try_emplace(TR_KEY_message, errmsg);
//|         // crazy case: current and legacy METHOD_NOT_FOUND has different error messages
//|         if (errstr != errmsg && errstr != MethodNotFoundLegacyErrmsg)
//|         {
if errstr != errmsg && errstr != MethodNotFoundLegacyErrmsg {
//|             data.try_emplace(TR_KEY_error_string, errstr);
data.try_emplace(TR_KEY_error_string, errstr);
//|         }
}
//|         top.erase(TR_KEY_result);
top.erase(TR_KEY_result);
//|
//|         if (auto const args_it = top.find(TR_KEY_arguments); args_it != std::end(top))
//|         {
{ let args_it = top.find(TR_KEY_arguments); if args_it != top.end() {
//|             auto args = std::move(args_it->second);
// [gap: tr_variant::Map iterator; Map::find() is taken to return a position into the private vec_ (R4.15), so iter->second is vec_[iter].1]
let mut args = std::mem::take(&mut top.vec_[args_it].1);
//|             top.erase(TR_KEY_arguments);
top.erase(TR_KEY_arguments);
//|
//|             if (auto const* args_map = args.get_if<tr_variant::Map>(); args_map != nullptr && !std::empty(*args_map))
//|             {
{ let args_map = args.get_if::<tr_variant__Map>(); if args_map.is_some() && !args_map.as_ref().unwrap().empty() {
//|                 data.try_emplace(TR_KEY_result, std::move(args));
data.try_emplace(TR_KEY_result, args);
//|             }
} }
//|         }
} }
//|
//|         if (!std::empty(data))
//|         {
if !data.empty() {
//|             error.try_emplace(TR_KEY_data, std::move(data));
error.try_emplace(TR_KEY_data, data);
//|         }
}
//|         top.try_emplace(TR_KEY_error, std::move(error));
top.try_emplace(TR_KEY_error, error);
//|     }
}
//|
//|     if (state.is_request && is_jsonrpc)
//|     {
if state.is_request && is_jsonrpc {
//|         top.replace_key(TR_KEY_arguments, TR_KEY_params);
top.replace_key(TR_KEY_arguments, TR_KEY_params);
//|
//|         if (auto* const params = top.find_if<tr_variant::Map>(TR_KEY_params))
//|         {
{ let params = top.find_if::<tr_variant__Map>(TR_KEY_params); if let Some(params) = params {
//|             if (auto const iter = params->find(TR_KEY_encryption); iter != std::end(*params))
//|             {
{ let iter = params.find(TR_KEY_encryption); if iter != params.end() {
//|                 convert_encryption(iter->second, state);
// [gap: tr_variant::Map iterator; Map::find() is taken to return a position into the private vec_ (R4.15), so iter->second is vec_[iter].1]
convert_jsonrpc_helpers::convert_encryption(&mut params.vec_[iter].1, state);
//|             }
} }
//|         }
} }
//|     }
}
//|
//|     if (state.is_request && is_legacy)
//|     {
if state.is_request && is_legacy {
//|         top.replace_key(TR_KEY_params, TR_KEY_arguments);
top.replace_key(TR_KEY_params, TR_KEY_arguments);
//|
//|         if (auto* const args = top.find_if<tr_variant::Map>(TR_KEY_arguments))
//|         {
{ let args = top.find_if::<tr_variant__Map>(TR_KEY_arguments); if let Some(args) = args {
//|             if (auto const iter = args->find(TR_KEY_encryption); iter != std::end(*args))
//|             {
{ let iter = args.find(TR_KEY_encryption); if iter != args.end() {
//|                 convert_encryption(iter->second, state);
// [gap: tr_variant::Map iterator; Map::find() is taken to return a position into the private vec_ (R4.15), so iter->second is vec_[iter].1]
convert_jsonrpc_helpers::convert_encryption(&mut args.vec_[iter].1, state);
//|             }
} }
//|         }
} }
//|     }
}
//| }
}
// [gap: implicit conversion of an unscoped enum to int64_t in tr_variant's converting constructor (variant.rs note on tr_variant__Val)]
impl tr_variant__Val for JsonRpc::Error::Code {
    fn assign_to(self, this: &mut tr_variant) {
        this.operator_assign(self.0 as i64);
    }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void convert(tr_variant& var, Style const tgt_style)
//| {
pub fn convert(var: &mut tr_variant, tgt_style: Style) {
//|     if (auto* const top = var.get_if<tr_variant::Map>())
//|     {
{ let top = var.get_if::<tr_variant__Map>(); if let Some(top) = top {
// [deviation: api_compat.003]
let top: *mut tr_variant__Map = top;
//|         auto state = makeState(*top);
// SAFETY: top points into var's map, which stays in place (same alternative) while convert_keys() edits it, as in upstream.
let mut state = makeState(unsafe { &*top });
//|         state.style = tgt_style;
state.style = tgt_style;
//|         convert_keys(var, state);
convert_keys(var, &mut state);
//|         convert_settings_encryption(*top, state);
// SAFETY: top still points into var's map, which convert_keys() edited in place without replacing the map.
convert_settings_encryption(unsafe { &mut *top }, &state);
//|         convert_jsonrpc(*top, state);
// SAFETY: as above, top still points into var's map.
convert_jsonrpc(unsafe { &mut *top }, &state);
//|     }
} }
//| }
}
//|
//| void convert_outgoing_data(tr_variant& var)
//| {
pub fn convert_outgoing_data(var: &mut tr_variant) {
//|     // TODO: change default to Tr5 in transmission 5.0.0-beta.1
//|     static auto const style = tr_env_get_string("TR_SAVE_VERSION_FORMAT", "4") == "5" ? Style::Tr5 : Style::Tr4;
static style: Global<Style> = Global::new(|| if tr_env_get_string(b"TR_SAVE_VERSION_FORMAT", b"4") == b"5"[..] { Style::Tr5 } else { Style::Tr4 });
//|     convert(var, style);
// SAFETY: style is initialised once on first access and never written afterwards, as the C++ function-local static const.
convert(var, unsafe { *style.get() });
//| }
}
//|
//| void convert_incoming_data(tr_variant& var)
//| {
pub fn convert_incoming_data(var: &mut tr_variant) {
//|     convert(var, Style::Tr5);
convert(var, Style::Tr5);
//| }
}
//| } // namespace libtransmission::api_compat
// [no-equivalent: namespace flattened]
