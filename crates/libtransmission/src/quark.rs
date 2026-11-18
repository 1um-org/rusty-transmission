use crate::*;
use std::ffi::CStr;
//@ upstream: libtransmission/quark.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| /**
//|  * Quarks — a 2-way association between a compile-time interned string
//|  * and a unique integer identifier. Used to make well-known strings
//|  * (e.g. strings in settings files, the JSON-RPC API, and BitTorrent protocol)
//|  * cheap to store, cheap to compare, and usable in switch-case statements.
//|  */
//| using tr_quark = size_t;
pub type tr_quark = usize;
//|
//| /**
//|  * Predefined Quarks.
//|  *
//|  * IMPORTANT:
//|  *
//|  * * Use snake case for new entries.
//|  *
//|  * * Entries whose names contain `_camel`, `_kebab`, or `_APICOMPAT` are
//|  *   all deprecated. Do not use them in new code except in api_compat.
//|  *   - `_camel` means the entry's string is in camelCase.
//|  *   - `_kebab` means the entry's string is in kebab-case.
//|  *   - `_APICOMPAT` means the entry is only used in api_compat.
//|  */
//| enum // NOLINT(performance-enum-size)
// [no-equivalent: anonymous enum; enumerators are module-level consts]
//| {
// [no-equivalent: anonymous enum; enumerators are module-level consts]
//|     TR_KEY_NONE, /* represented as an empty string */
pub const TR_KEY_NONE: tr_quark = 0;
//|     TR_KEY_active_torrent_count_camel_APICOMPAT,
pub const TR_KEY_active_torrent_count_camel_APICOMPAT: tr_quark = TR_KEY_NONE + 1;
//|     TR_KEY_active_torrent_count, /* rpc */
pub const TR_KEY_active_torrent_count: tr_quark = TR_KEY_active_torrent_count_camel_APICOMPAT + 1;
//|     TR_KEY_activity_date_kebab_APICOMPAT,
pub const TR_KEY_activity_date_kebab_APICOMPAT: tr_quark = TR_KEY_active_torrent_count + 1;
//|     TR_KEY_activity_date_camel_APICOMPAT,
pub const TR_KEY_activity_date_camel_APICOMPAT: tr_quark = TR_KEY_activity_date_kebab_APICOMPAT + 1;
//|     TR_KEY_activity_date, /* rpc, resume file */
pub const TR_KEY_activity_date: tr_quark = TR_KEY_activity_date_camel_APICOMPAT + 1;
//|     TR_KEY_added, /* pex */
pub const TR_KEY_added: tr_quark = TR_KEY_activity_date + 1;
//|     TR_KEY_added_date_kebab_APICOMPAT,
pub const TR_KEY_added_date_kebab_APICOMPAT: tr_quark = TR_KEY_added + 1;
//|     TR_KEY_added_f, /* pex */
pub const TR_KEY_added_f: tr_quark = TR_KEY_added_date_kebab_APICOMPAT + 1;
//|     TR_KEY_added6, /* pex */
pub const TR_KEY_added6: tr_quark = TR_KEY_added_f + 1;
//|     TR_KEY_added6_f, /* pex */
pub const TR_KEY_added6_f: tr_quark = TR_KEY_added6 + 1;
//|     TR_KEY_added_date_camel_APICOMPAT,
pub const TR_KEY_added_date_camel_APICOMPAT: tr_quark = TR_KEY_added6_f + 1;
//|     TR_KEY_added_date, /* rpc, resume file */
pub const TR_KEY_added_date: tr_quark = TR_KEY_added_date_camel_APICOMPAT + 1;
//|     TR_KEY_address, /* rpc */
pub const TR_KEY_address: tr_quark = TR_KEY_added_date + 1;
//|     TR_KEY_alt_speed_down_kebab_APICOMPAT,
pub const TR_KEY_alt_speed_down_kebab_APICOMPAT: tr_quark = TR_KEY_address + 1;
//|     TR_KEY_alt_speed_enabled_kebab_APICOMPAT,
pub const TR_KEY_alt_speed_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_alt_speed_down_kebab_APICOMPAT + 1;
//|     TR_KEY_alt_speed_time_begin_kebab_APICOMPAT,
pub const TR_KEY_alt_speed_time_begin_kebab_APICOMPAT: tr_quark = TR_KEY_alt_speed_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_alt_speed_time_day_kebab_APICOMPAT,
pub const TR_KEY_alt_speed_time_day_kebab_APICOMPAT: tr_quark = TR_KEY_alt_speed_time_begin_kebab_APICOMPAT + 1;
//|     TR_KEY_alt_speed_time_enabled_kebab_APICOMPAT,
pub const TR_KEY_alt_speed_time_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_alt_speed_time_day_kebab_APICOMPAT + 1;
//|     TR_KEY_alt_speed_time_end_kebab_APICOMPAT,
pub const TR_KEY_alt_speed_time_end_kebab_APICOMPAT: tr_quark = TR_KEY_alt_speed_time_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_alt_speed_up_kebab_APICOMPAT,
pub const TR_KEY_alt_speed_up_kebab_APICOMPAT: tr_quark = TR_KEY_alt_speed_time_end_kebab_APICOMPAT + 1;
//|     TR_KEY_alt_speed_down, /* rpc, settings */
pub const TR_KEY_alt_speed_down: tr_quark = TR_KEY_alt_speed_up_kebab_APICOMPAT + 1;
//|     TR_KEY_alt_speed_enabled, /* rpc, settings */
pub const TR_KEY_alt_speed_enabled: tr_quark = TR_KEY_alt_speed_down + 1;
//|     TR_KEY_alt_speed_time_begin, /* rpc, settings */
pub const TR_KEY_alt_speed_time_begin: tr_quark = TR_KEY_alt_speed_enabled + 1;
//|     TR_KEY_alt_speed_time_day, /* rpc, settings */
pub const TR_KEY_alt_speed_time_day: tr_quark = TR_KEY_alt_speed_time_begin + 1;
//|     TR_KEY_alt_speed_time_enabled, /* rpc, settings */
pub const TR_KEY_alt_speed_time_enabled: tr_quark = TR_KEY_alt_speed_time_day + 1;
//|     TR_KEY_alt_speed_time_end, /* rpc, settings */
pub const TR_KEY_alt_speed_time_end: tr_quark = TR_KEY_alt_speed_time_enabled + 1;
//|     TR_KEY_alt_speed_up, /* rpc, settings */
pub const TR_KEY_alt_speed_up: tr_quark = TR_KEY_alt_speed_time_end + 1;
//|     TR_KEY_announce, /* metainfo */
pub const TR_KEY_announce: tr_quark = TR_KEY_alt_speed_up + 1;
//|     TR_KEY_announce_ip_kebab_APICOMPAT, /* settings (legacy) */
pub const TR_KEY_announce_ip_kebab_APICOMPAT: tr_quark = TR_KEY_announce + 1;
//|     TR_KEY_announce_ip_enabled_kebab_APICOMPAT, /* settings (legacy) */
pub const TR_KEY_announce_ip_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_announce_ip_kebab_APICOMPAT + 1;
//|     TR_KEY_announce_list, /* metainfo */
pub const TR_KEY_announce_list: tr_quark = TR_KEY_announce_ip_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_announce_state_camel_APICOMPAT,
pub const TR_KEY_announce_state_camel_APICOMPAT: tr_quark = TR_KEY_announce_list + 1;
//|     TR_KEY_announce_ip, /* settings */
pub const TR_KEY_announce_ip: tr_quark = TR_KEY_announce_state_camel_APICOMPAT + 1;
//|     TR_KEY_announce_ip_enabled, /* settings */
pub const TR_KEY_announce_ip_enabled: tr_quark = TR_KEY_announce_ip + 1;
//|     TR_KEY_announce_state, /* rpc */
pub const TR_KEY_announce_state: tr_quark = TR_KEY_announce_ip_enabled + 1;
//|     TR_KEY_anti_brute_force_enabled_kebab_APICOMPAT,
pub const TR_KEY_anti_brute_force_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_announce_state + 1;
//|     TR_KEY_anti_brute_force_threshold_kebab_APICOMPAT,
pub const TR_KEY_anti_brute_force_threshold_kebab_APICOMPAT: tr_quark = TR_KEY_anti_brute_force_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_anti_brute_force_enabled, /* rpc, settings */
pub const TR_KEY_anti_brute_force_enabled: tr_quark = TR_KEY_anti_brute_force_threshold_kebab_APICOMPAT + 1;
//|     TR_KEY_anti_brute_force_threshold, /* rpc, settings */
pub const TR_KEY_anti_brute_force_threshold: tr_quark = TR_KEY_anti_brute_force_enabled + 1;
//|     TR_KEY_arguments, /* rpc */
pub const TR_KEY_arguments: tr_quark = TR_KEY_anti_brute_force_threshold + 1;
//|     TR_KEY_availability, // rpc
pub const TR_KEY_availability: tr_quark = TR_KEY_arguments + 1;
//|     TR_KEY_bandwidth_priority_kebab_APICOMPAT,
pub const TR_KEY_bandwidth_priority_kebab_APICOMPAT: tr_quark = TR_KEY_availability + 1;
//|     TR_KEY_bandwidth_priority_camel_APICOMPAT,
pub const TR_KEY_bandwidth_priority_camel_APICOMPAT: tr_quark = TR_KEY_bandwidth_priority_kebab_APICOMPAT + 1;
//|     TR_KEY_bandwidth_priority,
pub const TR_KEY_bandwidth_priority: tr_quark = TR_KEY_bandwidth_priority_camel_APICOMPAT + 1;
//|     TR_KEY_begin_piece,
pub const TR_KEY_begin_piece: tr_quark = TR_KEY_bandwidth_priority + 1;
//|     TR_KEY_bind_address_ipv4_kebab_APICOMPAT,
pub const TR_KEY_bind_address_ipv4_kebab_APICOMPAT: tr_quark = TR_KEY_begin_piece + 1;
//|     TR_KEY_bind_address_ipv6_kebab_APICOMPAT,
pub const TR_KEY_bind_address_ipv6_kebab_APICOMPAT: tr_quark = TR_KEY_bind_address_ipv4_kebab_APICOMPAT + 1;
//|     TR_KEY_bind_address_ipv4,
pub const TR_KEY_bind_address_ipv4: tr_quark = TR_KEY_bind_address_ipv6_kebab_APICOMPAT + 1;
//|     TR_KEY_bind_address_ipv6,
pub const TR_KEY_bind_address_ipv6: tr_quark = TR_KEY_bind_address_ipv4 + 1;
//|     TR_KEY_bitfield,
pub const TR_KEY_bitfield: tr_quark = TR_KEY_bind_address_ipv6 + 1;
//|     TR_KEY_blocklist_date_kebab_APICOMPAT,
pub const TR_KEY_blocklist_date_kebab_APICOMPAT: tr_quark = TR_KEY_bitfield + 1;
//|     TR_KEY_blocklist_enabled_kebab_APICOMPAT,
pub const TR_KEY_blocklist_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_blocklist_date_kebab_APICOMPAT + 1;
//|     TR_KEY_blocklist_size_kebab_APICOMPAT,
pub const TR_KEY_blocklist_size_kebab_APICOMPAT: tr_quark = TR_KEY_blocklist_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_blocklist_update_kebab_APICOMPAT,
pub const TR_KEY_blocklist_update_kebab_APICOMPAT: tr_quark = TR_KEY_blocklist_size_kebab_APICOMPAT + 1;
//|     TR_KEY_blocklist_updates_enabled_kebab_APICOMPAT,
pub const TR_KEY_blocklist_updates_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_blocklist_update_kebab_APICOMPAT + 1;
//|     TR_KEY_blocklist_url_kebab_APICOMPAT,
pub const TR_KEY_blocklist_url_kebab_APICOMPAT: tr_quark = TR_KEY_blocklist_updates_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_blocklist_date,
pub const TR_KEY_blocklist_date: tr_quark = TR_KEY_blocklist_url_kebab_APICOMPAT + 1;
//|     TR_KEY_blocklist_enabled,
pub const TR_KEY_blocklist_enabled: tr_quark = TR_KEY_blocklist_date + 1;
//|     TR_KEY_blocklist_size,
pub const TR_KEY_blocklist_size: tr_quark = TR_KEY_blocklist_enabled + 1;
//|     TR_KEY_blocklist_update,
pub const TR_KEY_blocklist_update: tr_quark = TR_KEY_blocklist_size + 1;
//|     TR_KEY_blocklist_updates_enabled,
pub const TR_KEY_blocklist_updates_enabled: tr_quark = TR_KEY_blocklist_update + 1;
//|     TR_KEY_blocklist_url,
pub const TR_KEY_blocklist_url: tr_quark = TR_KEY_blocklist_updates_enabled + 1;
//|     TR_KEY_blocks,
pub const TR_KEY_blocks: tr_quark = TR_KEY_blocklist_url + 1;
//|     TR_KEY_bytes_completed_camel_APICOMPAT,
pub const TR_KEY_bytes_completed_camel_APICOMPAT: tr_quark = TR_KEY_blocks + 1;
//|     TR_KEY_bytes_completed,
pub const TR_KEY_bytes_completed: tr_quark = TR_KEY_bytes_completed_camel_APICOMPAT + 1;
//|     TR_KEY_bytes_to_client,
pub const TR_KEY_bytes_to_client: tr_quark = TR_KEY_bytes_completed + 1;
//|     TR_KEY_bytes_to_peer,
pub const TR_KEY_bytes_to_peer: tr_quark = TR_KEY_bytes_to_client + 1;
//|     TR_KEY_cache_size_mb_kebab_APICOMPAT,
pub const TR_KEY_cache_size_mb_kebab_APICOMPAT: tr_quark = TR_KEY_bytes_to_peer + 1;
//|     TR_KEY_cache_size_mib,
pub const TR_KEY_cache_size_mib: tr_quark = TR_KEY_cache_size_mb_kebab_APICOMPAT + 1;
//|     TR_KEY_client_is_choked_camel_APICOMPAT,
pub const TR_KEY_client_is_choked_camel_APICOMPAT: tr_quark = TR_KEY_cache_size_mib + 1;
//|     TR_KEY_client_is_interested_camel_APICOMPAT,
pub const TR_KEY_client_is_interested_camel_APICOMPAT: tr_quark = TR_KEY_client_is_choked_camel_APICOMPAT + 1;
//|     TR_KEY_client_name_camel_APICOMPAT,
pub const TR_KEY_client_name_camel_APICOMPAT: tr_quark = TR_KEY_client_is_interested_camel_APICOMPAT + 1;
//|     TR_KEY_client_is_choked,
pub const TR_KEY_client_is_choked: tr_quark = TR_KEY_client_name_camel_APICOMPAT + 1;
//|     TR_KEY_client_is_interested,
pub const TR_KEY_client_is_interested: tr_quark = TR_KEY_client_is_choked + 1;
//|     TR_KEY_client_name,
pub const TR_KEY_client_name: tr_quark = TR_KEY_client_is_interested + 1;
//|     TR_KEY_code,
pub const TR_KEY_code: tr_quark = TR_KEY_client_name + 1;
//|     TR_KEY_comment,
pub const TR_KEY_comment: tr_quark = TR_KEY_code + 1;
//|     TR_KEY_compact_view_kebab_APICOMPAT,
pub const TR_KEY_compact_view_kebab_APICOMPAT: tr_quark = TR_KEY_comment + 1;
//|     TR_KEY_compact_view,
pub const TR_KEY_compact_view: tr_quark = TR_KEY_compact_view_kebab_APICOMPAT + 1;
//|     TR_KEY_complete,
pub const TR_KEY_complete: tr_quark = TR_KEY_compact_view + 1;
//|     TR_KEY_config_dir_kebab_APICOMPAT,
pub const TR_KEY_config_dir_kebab_APICOMPAT: tr_quark = TR_KEY_complete + 1;
//|     TR_KEY_config_dir,
pub const TR_KEY_config_dir: tr_quark = TR_KEY_config_dir_kebab_APICOMPAT + 1;
//|     TR_KEY_cookies,
pub const TR_KEY_cookies: tr_quark = TR_KEY_config_dir + 1;
//|     TR_KEY_corrupt,
pub const TR_KEY_corrupt: tr_quark = TR_KEY_cookies + 1;
//|     TR_KEY_corrupt_ever_camel_APICOMPAT,
pub const TR_KEY_corrupt_ever_camel_APICOMPAT: tr_quark = TR_KEY_corrupt + 1;
//|     TR_KEY_corrupt_ever,
pub const TR_KEY_corrupt_ever: tr_quark = TR_KEY_corrupt_ever_camel_APICOMPAT + 1;
//|     TR_KEY_created_by,
pub const TR_KEY_created_by: tr_quark = TR_KEY_corrupt_ever + 1;
//|     TR_KEY_creation_date,
pub const TR_KEY_creation_date: tr_quark = TR_KEY_created_by + 1;
//|     TR_KEY_creator,
pub const TR_KEY_creator: tr_quark = TR_KEY_creation_date + 1;
//|     TR_KEY_cumulative_stats_kebab_APICOMPAT,
pub const TR_KEY_cumulative_stats_kebab_APICOMPAT: tr_quark = TR_KEY_creator + 1;
//|     TR_KEY_cumulative_stats,
pub const TR_KEY_cumulative_stats: tr_quark = TR_KEY_cumulative_stats_kebab_APICOMPAT + 1;
//|     TR_KEY_current_stats_kebab_APICOMPAT,
pub const TR_KEY_current_stats_kebab_APICOMPAT: tr_quark = TR_KEY_cumulative_stats + 1;
//|     TR_KEY_current_stats,
pub const TR_KEY_current_stats: tr_quark = TR_KEY_current_stats_kebab_APICOMPAT + 1;
//|     TR_KEY_data,
pub const TR_KEY_data: tr_quark = TR_KEY_current_stats + 1;
//|     TR_KEY_date_created_camel_APICOMPAT,
pub const TR_KEY_date_created_camel_APICOMPAT: tr_quark = TR_KEY_data + 1;
//|     TR_KEY_date_created,
pub const TR_KEY_date_created: tr_quark = TR_KEY_date_created_camel_APICOMPAT + 1;
//|     TR_KEY_default_trackers_kebab_APICOMPAT,
pub const TR_KEY_default_trackers_kebab_APICOMPAT: tr_quark = TR_KEY_date_created + 1;
//|     TR_KEY_default_trackers,
pub const TR_KEY_default_trackers: tr_quark = TR_KEY_default_trackers_kebab_APICOMPAT + 1;
//|     TR_KEY_delete_local_data_kebab_APICOMPAT,
pub const TR_KEY_delete_local_data_kebab_APICOMPAT: tr_quark = TR_KEY_default_trackers + 1;
//|     TR_KEY_delete_local_data,
pub const TR_KEY_delete_local_data: tr_quark = TR_KEY_delete_local_data_kebab_APICOMPAT + 1;
//|     TR_KEY_desired_available_camel_APICOMPAT,
pub const TR_KEY_desired_available_camel_APICOMPAT: tr_quark = TR_KEY_delete_local_data + 1;
//|     TR_KEY_desired_available,
pub const TR_KEY_desired_available: tr_quark = TR_KEY_desired_available_camel_APICOMPAT + 1;
//|     TR_KEY_destination,
pub const TR_KEY_destination: tr_quark = TR_KEY_desired_available + 1;
//|     TR_KEY_details_window_height_kebab_APICOMPAT,
pub const TR_KEY_details_window_height_kebab_APICOMPAT: tr_quark = TR_KEY_destination + 1;
//|     TR_KEY_details_window_width_kebab_APICOMPAT,
pub const TR_KEY_details_window_width_kebab_APICOMPAT: tr_quark = TR_KEY_details_window_height_kebab_APICOMPAT + 1;
//|     TR_KEY_details_window_height,
pub const TR_KEY_details_window_height: tr_quark = TR_KEY_details_window_width_kebab_APICOMPAT + 1;
//|     TR_KEY_details_window_width,
pub const TR_KEY_details_window_width: tr_quark = TR_KEY_details_window_height + 1;
//|     TR_KEY_dht_enabled_kebab_APICOMPAT,
pub const TR_KEY_dht_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_details_window_width + 1;
//|     TR_KEY_dht_enabled,
pub const TR_KEY_dht_enabled: tr_quark = TR_KEY_dht_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_dnd,
pub const TR_KEY_dnd: tr_quark = TR_KEY_dht_enabled + 1;
//|     TR_KEY_done_date_kebab_APICOMPAT,
pub const TR_KEY_done_date_kebab_APICOMPAT: tr_quark = TR_KEY_dnd + 1;
//|     TR_KEY_done_date_camel_APICOMPAT,
pub const TR_KEY_done_date_camel_APICOMPAT: tr_quark = TR_KEY_done_date_kebab_APICOMPAT + 1;
//|     TR_KEY_done_date,
pub const TR_KEY_done_date: tr_quark = TR_KEY_done_date_camel_APICOMPAT + 1;
//|     TR_KEY_download_dir_kebab_APICOMPAT,
pub const TR_KEY_download_dir_kebab_APICOMPAT: tr_quark = TR_KEY_done_date + 1;
//|     TR_KEY_download_dir_free_space_kebab_APICOMPAT,
pub const TR_KEY_download_dir_free_space_kebab_APICOMPAT: tr_quark = TR_KEY_download_dir_kebab_APICOMPAT + 1;
//|     TR_KEY_download_queue_enabled_kebab_APICOMPAT,
pub const TR_KEY_download_queue_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_download_dir_free_space_kebab_APICOMPAT + 1;
//|     TR_KEY_download_queue_size_kebab_APICOMPAT,
pub const TR_KEY_download_queue_size_kebab_APICOMPAT: tr_quark = TR_KEY_download_queue_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_download_count_camel_APICOMPAT,
pub const TR_KEY_download_count_camel_APICOMPAT: tr_quark = TR_KEY_download_queue_size_kebab_APICOMPAT + 1;
//|     TR_KEY_download_dir_camel_APICOMPAT,
pub const TR_KEY_download_dir_camel_APICOMPAT: tr_quark = TR_KEY_download_count_camel_APICOMPAT + 1;
//|     TR_KEY_download_limit_camel_APICOMPAT,
pub const TR_KEY_download_limit_camel_APICOMPAT: tr_quark = TR_KEY_download_dir_camel_APICOMPAT + 1;
//|     TR_KEY_download_limited_camel_APICOMPAT,
pub const TR_KEY_download_limited_camel_APICOMPAT: tr_quark = TR_KEY_download_limit_camel_APICOMPAT + 1;
//|     TR_KEY_download_speed_camel_APICOMPAT,
pub const TR_KEY_download_speed_camel_APICOMPAT: tr_quark = TR_KEY_download_limited_camel_APICOMPAT + 1;
//|     TR_KEY_download_count,
pub const TR_KEY_download_count: tr_quark = TR_KEY_download_speed_camel_APICOMPAT + 1;
//|     TR_KEY_download_dir,
pub const TR_KEY_download_dir: tr_quark = TR_KEY_download_count + 1;
//|     TR_KEY_download_dir_free_space,
pub const TR_KEY_download_dir_free_space: tr_quark = TR_KEY_download_dir + 1;
//|     TR_KEY_download_limit,
pub const TR_KEY_download_limit: tr_quark = TR_KEY_download_dir_free_space + 1;
//|     TR_KEY_download_limited,
pub const TR_KEY_download_limited: tr_quark = TR_KEY_download_limit + 1;
//|     TR_KEY_download_queue_enabled,
pub const TR_KEY_download_queue_enabled: tr_quark = TR_KEY_download_limited + 1;
//|     TR_KEY_download_queue_size,
pub const TR_KEY_download_queue_size: tr_quark = TR_KEY_download_queue_enabled + 1;
//|     TR_KEY_download_speed,
pub const TR_KEY_download_speed: tr_quark = TR_KEY_download_queue_size + 1;
//|     TR_KEY_downloaded,
pub const TR_KEY_downloaded: tr_quark = TR_KEY_download_speed + 1;
//|     TR_KEY_downloaded_bytes_kebab_APICOMPAT,
pub const TR_KEY_downloaded_bytes_kebab_APICOMPAT: tr_quark = TR_KEY_downloaded + 1;
//|     TR_KEY_downloaded_bytes_camel_APICOMPAT,
pub const TR_KEY_downloaded_bytes_camel_APICOMPAT: tr_quark = TR_KEY_downloaded_bytes_kebab_APICOMPAT + 1;
//|     TR_KEY_downloaded_ever_camel_APICOMPAT,
pub const TR_KEY_downloaded_ever_camel_APICOMPAT: tr_quark = TR_KEY_downloaded_bytes_camel_APICOMPAT + 1;
//|     TR_KEY_downloaded_bytes,
pub const TR_KEY_downloaded_bytes: tr_quark = TR_KEY_downloaded_ever_camel_APICOMPAT + 1;
//|     TR_KEY_downloaded_ever,
pub const TR_KEY_downloaded_ever: tr_quark = TR_KEY_downloaded_bytes + 1;
//|     TR_KEY_downloader_count,
pub const TR_KEY_downloader_count: tr_quark = TR_KEY_downloaded_ever + 1;
//|     TR_KEY_downloading_time_seconds_kebab_APICOMPAT,
pub const TR_KEY_downloading_time_seconds_kebab_APICOMPAT: tr_quark = TR_KEY_downloader_count + 1;
//|     TR_KEY_downloading_time_seconds,
pub const TR_KEY_downloading_time_seconds: tr_quark = TR_KEY_downloading_time_seconds_kebab_APICOMPAT + 1;
//|     TR_KEY_dropped,
pub const TR_KEY_dropped: tr_quark = TR_KEY_downloading_time_seconds + 1;
//|     TR_KEY_dropped6,
pub const TR_KEY_dropped6: tr_quark = TR_KEY_dropped + 1;
//|     TR_KEY_e,
pub const TR_KEY_e: tr_quark = TR_KEY_dropped6 + 1;
//|     TR_KEY_edit_date_camel_APICOMPAT,
pub const TR_KEY_edit_date_camel_APICOMPAT: tr_quark = TR_KEY_e + 1;
//|     TR_KEY_edit_date,
pub const TR_KEY_edit_date: tr_quark = TR_KEY_edit_date_camel_APICOMPAT + 1;
//|     TR_KEY_encoding,
pub const TR_KEY_encoding: tr_quark = TR_KEY_edit_date + 1;
//|     TR_KEY_encryption,
pub const TR_KEY_encryption: tr_quark = TR_KEY_encoding + 1;
//|     TR_KEY_end_piece,
pub const TR_KEY_end_piece: tr_quark = TR_KEY_encryption + 1;
//|     TR_KEY_error,
pub const TR_KEY_error: tr_quark = TR_KEY_end_piece + 1;
//|     TR_KEY_error_string_camel_APICOMPAT,
pub const TR_KEY_error_string_camel_APICOMPAT: tr_quark = TR_KEY_error + 1;
//|     TR_KEY_error_string,
pub const TR_KEY_error_string: tr_quark = TR_KEY_error_string_camel_APICOMPAT + 1;
//|     TR_KEY_eta,
pub const TR_KEY_eta: tr_quark = TR_KEY_error_string + 1;
//|     TR_KEY_eta_idle_camel_APICOMPAT,
pub const TR_KEY_eta_idle_camel_APICOMPAT: tr_quark = TR_KEY_eta + 1;
//|     TR_KEY_eta_idle,
pub const TR_KEY_eta_idle: tr_quark = TR_KEY_eta_idle_camel_APICOMPAT + 1;
//|     TR_KEY_fields,
pub const TR_KEY_fields: tr_quark = TR_KEY_eta_idle + 1;
//|     TR_KEY_file_count_kebab_APICOMPAT,
pub const TR_KEY_file_count_kebab_APICOMPAT: tr_quark = TR_KEY_fields + 1;
//|     TR_KEY_file_stats_camel_APICOMPAT,
pub const TR_KEY_file_stats_camel_APICOMPAT: tr_quark = TR_KEY_file_count_kebab_APICOMPAT + 1;
//|     TR_KEY_file_count,
pub const TR_KEY_file_count: tr_quark = TR_KEY_file_stats_camel_APICOMPAT + 1;
//|     TR_KEY_file_stats,
pub const TR_KEY_file_stats: tr_quark = TR_KEY_file_count + 1;
//|     TR_KEY_filename,
pub const TR_KEY_filename: tr_quark = TR_KEY_file_stats + 1;
//|     TR_KEY_files,
pub const TR_KEY_files: tr_quark = TR_KEY_filename + 1;
//|     TR_KEY_files_added_kebab_APICOMPAT,
pub const TR_KEY_files_added_kebab_APICOMPAT: tr_quark = TR_KEY_files + 1;
//|     TR_KEY_files_unwanted_kebab_APICOMPAT,
pub const TR_KEY_files_unwanted_kebab_APICOMPAT: tr_quark = TR_KEY_files_added_kebab_APICOMPAT + 1;
//|     TR_KEY_files_wanted_kebab_APICOMPAT,
pub const TR_KEY_files_wanted_kebab_APICOMPAT: tr_quark = TR_KEY_files_unwanted_kebab_APICOMPAT + 1;
//|     TR_KEY_files_added_camel_APICOMPAT,
pub const TR_KEY_files_added_camel_APICOMPAT: tr_quark = TR_KEY_files_wanted_kebab_APICOMPAT + 1;
//|     TR_KEY_files_added,
pub const TR_KEY_files_added: tr_quark = TR_KEY_files_added_camel_APICOMPAT + 1;
//|     TR_KEY_files_unwanted,
pub const TR_KEY_files_unwanted: tr_quark = TR_KEY_files_added + 1;
//|     TR_KEY_files_wanted,
pub const TR_KEY_files_wanted: tr_quark = TR_KEY_files_unwanted + 1;
//|     TR_KEY_filter_mode_kebab_APICOMPAT,
pub const TR_KEY_filter_mode_kebab_APICOMPAT: tr_quark = TR_KEY_files_wanted + 1;
//|     TR_KEY_filter_text_kebab_APICOMPAT,
pub const TR_KEY_filter_text_kebab_APICOMPAT: tr_quark = TR_KEY_filter_mode_kebab_APICOMPAT + 1;
//|     TR_KEY_filter_trackers_kebab_APICOMPAT,
pub const TR_KEY_filter_trackers_kebab_APICOMPAT: tr_quark = TR_KEY_filter_text_kebab_APICOMPAT + 1;
//|     TR_KEY_filter_mode,
pub const TR_KEY_filter_mode: tr_quark = TR_KEY_filter_trackers_kebab_APICOMPAT + 1;
//|     TR_KEY_filter_text,
pub const TR_KEY_filter_text: tr_quark = TR_KEY_filter_mode + 1;
//|     TR_KEY_filter_trackers,
pub const TR_KEY_filter_trackers: tr_quark = TR_KEY_filter_text + 1;
//|     TR_KEY_flag_str_camel_APICOMPAT,
pub const TR_KEY_flag_str_camel_APICOMPAT: tr_quark = TR_KEY_filter_trackers + 1;
//|     TR_KEY_flag_str,
pub const TR_KEY_flag_str: tr_quark = TR_KEY_flag_str_camel_APICOMPAT + 1;
//|     TR_KEY_flags,
pub const TR_KEY_flags: tr_quark = TR_KEY_flag_str + 1;
//|     TR_KEY_format,
pub const TR_KEY_format: tr_quark = TR_KEY_flags + 1;
//|     TR_KEY_free_space_kebab_APICOMPAT,
pub const TR_KEY_free_space_kebab_APICOMPAT: tr_quark = TR_KEY_format + 1;
//|     TR_KEY_free_space,
pub const TR_KEY_free_space: tr_quark = TR_KEY_free_space_kebab_APICOMPAT + 1;
//|     TR_KEY_from_cache_camel_APICOMPAT,
pub const TR_KEY_from_cache_camel_APICOMPAT: tr_quark = TR_KEY_free_space + 1;
//|     TR_KEY_from_dht_camel_APICOMPAT,
pub const TR_KEY_from_dht_camel_APICOMPAT: tr_quark = TR_KEY_from_cache_camel_APICOMPAT + 1;
//|     TR_KEY_from_incoming_camel_APICOMPAT,
pub const TR_KEY_from_incoming_camel_APICOMPAT: tr_quark = TR_KEY_from_dht_camel_APICOMPAT + 1;
//|     TR_KEY_from_lpd_camel_APICOMPAT,
pub const TR_KEY_from_lpd_camel_APICOMPAT: tr_quark = TR_KEY_from_incoming_camel_APICOMPAT + 1;
//|     TR_KEY_from_ltep_camel_APICOMPAT,
pub const TR_KEY_from_ltep_camel_APICOMPAT: tr_quark = TR_KEY_from_lpd_camel_APICOMPAT + 1;
//|     TR_KEY_from_pex_camel_APICOMPAT,
pub const TR_KEY_from_pex_camel_APICOMPAT: tr_quark = TR_KEY_from_ltep_camel_APICOMPAT + 1;
//|     TR_KEY_from_tracker_camel_APICOMPAT,
pub const TR_KEY_from_tracker_camel_APICOMPAT: tr_quark = TR_KEY_from_pex_camel_APICOMPAT + 1;
//|     TR_KEY_from_cache,
pub const TR_KEY_from_cache: tr_quark = TR_KEY_from_tracker_camel_APICOMPAT + 1;
//|     TR_KEY_from_dht,
pub const TR_KEY_from_dht: tr_quark = TR_KEY_from_cache + 1;
//|     TR_KEY_from_incoming,
pub const TR_KEY_from_incoming: tr_quark = TR_KEY_from_dht + 1;
//|     TR_KEY_from_lpd,
pub const TR_KEY_from_lpd: tr_quark = TR_KEY_from_incoming + 1;
//|     TR_KEY_from_ltep,
pub const TR_KEY_from_ltep: tr_quark = TR_KEY_from_lpd + 1;
//|     TR_KEY_from_pex,
pub const TR_KEY_from_pex: tr_quark = TR_KEY_from_ltep + 1;
//|     TR_KEY_from_tracker,
pub const TR_KEY_from_tracker: tr_quark = TR_KEY_from_pex + 1;
//|     TR_KEY_group,
pub const TR_KEY_group: tr_quark = TR_KEY_from_tracker + 1;
//|     TR_KEY_group_get_kebab_APICOMPAT,
pub const TR_KEY_group_get_kebab_APICOMPAT: tr_quark = TR_KEY_group + 1;
//|     TR_KEY_group_set_kebab_APICOMPAT,
pub const TR_KEY_group_set_kebab_APICOMPAT: tr_quark = TR_KEY_group_get_kebab_APICOMPAT + 1;
//|     TR_KEY_group_get,
pub const TR_KEY_group_get: tr_quark = TR_KEY_group_set_kebab_APICOMPAT + 1;
//|     TR_KEY_group_set,
pub const TR_KEY_group_set: tr_quark = TR_KEY_group_get + 1;
//|     TR_KEY_has_announced_camel_APICOMPAT,
pub const TR_KEY_has_announced_camel_APICOMPAT: tr_quark = TR_KEY_group_set + 1;
//|     TR_KEY_has_scraped_camel_APICOMPAT,
pub const TR_KEY_has_scraped_camel_APICOMPAT: tr_quark = TR_KEY_has_announced_camel_APICOMPAT + 1;
//|     TR_KEY_has_announced,
pub const TR_KEY_has_announced: tr_quark = TR_KEY_has_scraped_camel_APICOMPAT + 1;
//|     TR_KEY_has_scraped,
pub const TR_KEY_has_scraped: tr_quark = TR_KEY_has_announced + 1;
//|     TR_KEY_hash_string_camel_APICOMPAT,
pub const TR_KEY_hash_string_camel_APICOMPAT: tr_quark = TR_KEY_has_scraped + 1;
//|     TR_KEY_hash_string,
pub const TR_KEY_hash_string: tr_quark = TR_KEY_hash_string_camel_APICOMPAT + 1;
//|     TR_KEY_have_unchecked_camel_APICOMPAT,
pub const TR_KEY_have_unchecked_camel_APICOMPAT: tr_quark = TR_KEY_hash_string + 1;
//|     TR_KEY_have_valid_camel_APICOMPAT,
pub const TR_KEY_have_valid_camel_APICOMPAT: tr_quark = TR_KEY_have_unchecked_camel_APICOMPAT + 1;
//|     TR_KEY_have_unchecked,
pub const TR_KEY_have_unchecked: tr_quark = TR_KEY_have_valid_camel_APICOMPAT + 1;
//|     TR_KEY_have_valid,
pub const TR_KEY_have_valid: tr_quark = TR_KEY_have_unchecked + 1;
//|     TR_KEY_honors_session_limits_camel_APICOMPAT,
pub const TR_KEY_honors_session_limits_camel_APICOMPAT: tr_quark = TR_KEY_have_valid + 1;
//|     TR_KEY_honors_session_limits,
pub const TR_KEY_honors_session_limits: tr_quark = TR_KEY_honors_session_limits_camel_APICOMPAT + 1;
//|     TR_KEY_host,
pub const TR_KEY_host: tr_quark = TR_KEY_honors_session_limits + 1;
//|     TR_KEY_id,
pub const TR_KEY_id: tr_quark = TR_KEY_host + 1;
//|     TR_KEY_id_timestamp,
pub const TR_KEY_id_timestamp: tr_quark = TR_KEY_id + 1;
//|     TR_KEY_idle_limit_kebab_APICOMPAT,
pub const TR_KEY_idle_limit_kebab_APICOMPAT: tr_quark = TR_KEY_id_timestamp + 1;
//|     TR_KEY_idle_mode_kebab_APICOMPAT,
pub const TR_KEY_idle_mode_kebab_APICOMPAT: tr_quark = TR_KEY_idle_limit_kebab_APICOMPAT + 1;
//|     TR_KEY_idle_seeding_limit_kebab_APICOMPAT,
pub const TR_KEY_idle_seeding_limit_kebab_APICOMPAT: tr_quark = TR_KEY_idle_mode_kebab_APICOMPAT + 1;
//|     TR_KEY_idle_seeding_limit_enabled_kebab_APICOMPAT,
pub const TR_KEY_idle_seeding_limit_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_idle_seeding_limit_kebab_APICOMPAT + 1;
//|     TR_KEY_idle_limit,
pub const TR_KEY_idle_limit: tr_quark = TR_KEY_idle_seeding_limit_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_idle_mode,
pub const TR_KEY_idle_mode: tr_quark = TR_KEY_idle_limit + 1;
//|     TR_KEY_idle_seeding_limit,
pub const TR_KEY_idle_seeding_limit: tr_quark = TR_KEY_idle_mode + 1;
//|     TR_KEY_idle_seeding_limit_enabled,
pub const TR_KEY_idle_seeding_limit_enabled: tr_quark = TR_KEY_idle_seeding_limit + 1;
//|     TR_KEY_ids,
pub const TR_KEY_ids: tr_quark = TR_KEY_idle_seeding_limit_enabled + 1;
//|     TR_KEY_incomplete,
pub const TR_KEY_incomplete: tr_quark = TR_KEY_ids + 1;
//|     TR_KEY_incomplete_dir_kebab_APICOMPAT,
pub const TR_KEY_incomplete_dir_kebab_APICOMPAT: tr_quark = TR_KEY_incomplete + 1;
//|     TR_KEY_incomplete_dir_enabled_kebab_APICOMPAT,
pub const TR_KEY_incomplete_dir_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_incomplete_dir_kebab_APICOMPAT + 1;
//|     TR_KEY_incomplete_dir,
pub const TR_KEY_incomplete_dir: tr_quark = TR_KEY_incomplete_dir_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_incomplete_dir_enabled,
pub const TR_KEY_incomplete_dir_enabled: tr_quark = TR_KEY_incomplete_dir + 1;
//|     TR_KEY_info,
pub const TR_KEY_info: tr_quark = TR_KEY_incomplete_dir_enabled + 1;
//|     TR_KEY_inhibit_desktop_hibernation_kebab_APICOMPAT,
pub const TR_KEY_inhibit_desktop_hibernation_kebab_APICOMPAT: tr_quark = TR_KEY_info + 1;
//|     TR_KEY_inhibit_desktop_hibernation,
pub const TR_KEY_inhibit_desktop_hibernation: tr_quark = TR_KEY_inhibit_desktop_hibernation_kebab_APICOMPAT + 1;
//|     TR_KEY_ip_protocol,
pub const TR_KEY_ip_protocol: tr_quark = TR_KEY_inhibit_desktop_hibernation + 1;
//|     TR_KEY_ipv4,
pub const TR_KEY_ipv4: tr_quark = TR_KEY_ip_protocol + 1;
//|     TR_KEY_ipv6,
pub const TR_KEY_ipv6: tr_quark = TR_KEY_ipv4 + 1;
//|     TR_KEY_is_backup_camel_APICOMPAT,
pub const TR_KEY_is_backup_camel_APICOMPAT: tr_quark = TR_KEY_ipv6 + 1;
//|     TR_KEY_is_downloading_from_camel_APICOMPAT,
pub const TR_KEY_is_downloading_from_camel_APICOMPAT: tr_quark = TR_KEY_is_backup_camel_APICOMPAT + 1;
//|     TR_KEY_is_encrypted_camel_APICOMPAT,
pub const TR_KEY_is_encrypted_camel_APICOMPAT: tr_quark = TR_KEY_is_downloading_from_camel_APICOMPAT + 1;
//|     TR_KEY_is_finished_camel_APICOMPAT,
pub const TR_KEY_is_finished_camel_APICOMPAT: tr_quark = TR_KEY_is_encrypted_camel_APICOMPAT + 1;
//|     TR_KEY_is_incoming_camel_APICOMPAT,
pub const TR_KEY_is_incoming_camel_APICOMPAT: tr_quark = TR_KEY_is_finished_camel_APICOMPAT + 1;
//|     TR_KEY_is_private_camel_APICOMPAT,
pub const TR_KEY_is_private_camel_APICOMPAT: tr_quark = TR_KEY_is_incoming_camel_APICOMPAT + 1;
//|     TR_KEY_is_stalled_camel_APICOMPAT,
pub const TR_KEY_is_stalled_camel_APICOMPAT: tr_quark = TR_KEY_is_private_camel_APICOMPAT + 1;
//|     TR_KEY_is_utp_camel_APICOMPAT,
pub const TR_KEY_is_utp_camel_APICOMPAT: tr_quark = TR_KEY_is_stalled_camel_APICOMPAT + 1;
//|     TR_KEY_is_uploading_to_camel_APICOMPAT,
pub const TR_KEY_is_uploading_to_camel_APICOMPAT: tr_quark = TR_KEY_is_utp_camel_APICOMPAT + 1;
//|     TR_KEY_is_backup,
pub const TR_KEY_is_backup: tr_quark = TR_KEY_is_uploading_to_camel_APICOMPAT + 1;
//|     TR_KEY_is_downloading_from,
pub const TR_KEY_is_downloading_from: tr_quark = TR_KEY_is_backup + 1;
//|     TR_KEY_is_encrypted,
pub const TR_KEY_is_encrypted: tr_quark = TR_KEY_is_downloading_from + 1;
//|     TR_KEY_is_finished,
pub const TR_KEY_is_finished: tr_quark = TR_KEY_is_encrypted + 1;
//|     TR_KEY_is_incoming,
pub const TR_KEY_is_incoming: tr_quark = TR_KEY_is_finished + 1;
//|     TR_KEY_is_private,
pub const TR_KEY_is_private: tr_quark = TR_KEY_is_incoming + 1;
//|     TR_KEY_is_stalled,
pub const TR_KEY_is_stalled: tr_quark = TR_KEY_is_private + 1;
//|     TR_KEY_is_uploading_to,
pub const TR_KEY_is_uploading_to: tr_quark = TR_KEY_is_stalled + 1;
//|     TR_KEY_is_utp,
pub const TR_KEY_is_utp: tr_quark = TR_KEY_is_uploading_to + 1;
//|     TR_KEY_jsonrpc,
pub const TR_KEY_jsonrpc: tr_quark = TR_KEY_is_utp + 1;
//|     TR_KEY_labels,
pub const TR_KEY_labels: tr_quark = TR_KEY_jsonrpc + 1;
//|     TR_KEY_last_announce_peer_count_camel_APICOMPAT,
pub const TR_KEY_last_announce_peer_count_camel_APICOMPAT: tr_quark = TR_KEY_labels + 1;
//|     TR_KEY_last_announce_result_camel_APICOMPAT,
pub const TR_KEY_last_announce_result_camel_APICOMPAT: tr_quark = TR_KEY_last_announce_peer_count_camel_APICOMPAT + 1;
//|     TR_KEY_last_announce_start_time_camel_APICOMPAT,
pub const TR_KEY_last_announce_start_time_camel_APICOMPAT: tr_quark = TR_KEY_last_announce_result_camel_APICOMPAT + 1;
//|     TR_KEY_last_announce_succeeded_camel_APICOMPAT,
pub const TR_KEY_last_announce_succeeded_camel_APICOMPAT: tr_quark = TR_KEY_last_announce_start_time_camel_APICOMPAT + 1;
//|     TR_KEY_last_announce_time_camel_APICOMPAT,
pub const TR_KEY_last_announce_time_camel_APICOMPAT: tr_quark = TR_KEY_last_announce_succeeded_camel_APICOMPAT + 1;
//|     TR_KEY_last_announce_timed_out_camel_APICOMPAT,
pub const TR_KEY_last_announce_timed_out_camel_APICOMPAT: tr_quark = TR_KEY_last_announce_time_camel_APICOMPAT + 1;
//|     TR_KEY_last_scrape_result_camel_APICOMPAT,
pub const TR_KEY_last_scrape_result_camel_APICOMPAT: tr_quark = TR_KEY_last_announce_timed_out_camel_APICOMPAT + 1;
//|     TR_KEY_last_scrape_start_time_camel_APICOMPAT,
pub const TR_KEY_last_scrape_start_time_camel_APICOMPAT: tr_quark = TR_KEY_last_scrape_result_camel_APICOMPAT + 1;
//|     TR_KEY_last_scrape_succeeded_camel_APICOMPAT,
pub const TR_KEY_last_scrape_succeeded_camel_APICOMPAT: tr_quark = TR_KEY_last_scrape_start_time_camel_APICOMPAT + 1;
//|     TR_KEY_last_scrape_time_camel_APICOMPAT,
pub const TR_KEY_last_scrape_time_camel_APICOMPAT: tr_quark = TR_KEY_last_scrape_succeeded_camel_APICOMPAT + 1;
//|     TR_KEY_last_scrape_timed_out_camel_APICOMPAT,
pub const TR_KEY_last_scrape_timed_out_camel_APICOMPAT: tr_quark = TR_KEY_last_scrape_time_camel_APICOMPAT + 1;
//|     TR_KEY_last_announce_peer_count,
pub const TR_KEY_last_announce_peer_count: tr_quark = TR_KEY_last_scrape_timed_out_camel_APICOMPAT + 1;
//|     TR_KEY_last_announce_result,
pub const TR_KEY_last_announce_result: tr_quark = TR_KEY_last_announce_peer_count + 1;
//|     TR_KEY_last_announce_start_time,
pub const TR_KEY_last_announce_start_time: tr_quark = TR_KEY_last_announce_result + 1;
//|     TR_KEY_last_announce_succeeded,
pub const TR_KEY_last_announce_succeeded: tr_quark = TR_KEY_last_announce_start_time + 1;
//|     TR_KEY_last_announce_time,
pub const TR_KEY_last_announce_time: tr_quark = TR_KEY_last_announce_succeeded + 1;
//|     TR_KEY_last_announce_timed_out,
pub const TR_KEY_last_announce_timed_out: tr_quark = TR_KEY_last_announce_time + 1;
//|     TR_KEY_last_scrape_result,
pub const TR_KEY_last_scrape_result: tr_quark = TR_KEY_last_announce_timed_out + 1;
//|     TR_KEY_last_scrape_start_time,
pub const TR_KEY_last_scrape_start_time: tr_quark = TR_KEY_last_scrape_result + 1;
//|     TR_KEY_last_scrape_succeeded,
pub const TR_KEY_last_scrape_succeeded: tr_quark = TR_KEY_last_scrape_start_time + 1;
//|     TR_KEY_last_scrape_time,
pub const TR_KEY_last_scrape_time: tr_quark = TR_KEY_last_scrape_succeeded + 1;
//|     TR_KEY_last_scrape_timed_out,
pub const TR_KEY_last_scrape_timed_out: tr_quark = TR_KEY_last_scrape_time + 1;
//|     TR_KEY_leecher_count_camel_APICOMPAT,
pub const TR_KEY_leecher_count_camel_APICOMPAT: tr_quark = TR_KEY_last_scrape_timed_out + 1;
//|     TR_KEY_leecher_count,
pub const TR_KEY_leecher_count: tr_quark = TR_KEY_leecher_count_camel_APICOMPAT + 1;
//|     TR_KEY_left_until_done_camel_APICOMPAT,
pub const TR_KEY_left_until_done_camel_APICOMPAT: tr_quark = TR_KEY_leecher_count + 1;
//|     TR_KEY_left_until_done,
pub const TR_KEY_left_until_done: tr_quark = TR_KEY_left_until_done_camel_APICOMPAT + 1;
//|     TR_KEY_length,
pub const TR_KEY_length: tr_quark = TR_KEY_left_until_done + 1;
//|     TR_KEY_location,
pub const TR_KEY_location: tr_quark = TR_KEY_length + 1;
//|     TR_KEY_lpd_enabled_kebab_APICOMPAT,
pub const TR_KEY_lpd_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_location + 1;
//|     TR_KEY_lpd_enabled,
pub const TR_KEY_lpd_enabled: tr_quark = TR_KEY_lpd_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_m,
pub const TR_KEY_m: tr_quark = TR_KEY_lpd_enabled + 1;
//|     TR_KEY_magnet_link_camel_APICOMPAT,
pub const TR_KEY_magnet_link_camel_APICOMPAT: tr_quark = TR_KEY_m + 1;
//|     TR_KEY_magnet_link,
pub const TR_KEY_magnet_link: tr_quark = TR_KEY_magnet_link_camel_APICOMPAT + 1;
//|     TR_KEY_main_window_height_kebab_APICOMPAT,
pub const TR_KEY_main_window_height_kebab_APICOMPAT: tr_quark = TR_KEY_magnet_link + 1;
//|     TR_KEY_main_window_is_maximized_kebab_APICOMPAT,
pub const TR_KEY_main_window_is_maximized_kebab_APICOMPAT: tr_quark = TR_KEY_main_window_height_kebab_APICOMPAT + 1;
//|     TR_KEY_main_window_layout_order_kebab_APICOMPAT,
pub const TR_KEY_main_window_layout_order_kebab_APICOMPAT: tr_quark = TR_KEY_main_window_is_maximized_kebab_APICOMPAT + 1;
//|     TR_KEY_main_window_width_kebab_APICOMPAT,
pub const TR_KEY_main_window_width_kebab_APICOMPAT: tr_quark = TR_KEY_main_window_layout_order_kebab_APICOMPAT + 1;
//|     TR_KEY_main_window_x_kebab_APICOMPAT,
pub const TR_KEY_main_window_x_kebab_APICOMPAT: tr_quark = TR_KEY_main_window_width_kebab_APICOMPAT + 1;
//|     TR_KEY_main_window_y_kebab_APICOMPAT,
pub const TR_KEY_main_window_y_kebab_APICOMPAT: tr_quark = TR_KEY_main_window_x_kebab_APICOMPAT + 1;
//|     TR_KEY_main_window_height,
pub const TR_KEY_main_window_height: tr_quark = TR_KEY_main_window_y_kebab_APICOMPAT + 1;
//|     TR_KEY_main_window_is_maximized,
pub const TR_KEY_main_window_is_maximized: tr_quark = TR_KEY_main_window_height + 1;
//|     TR_KEY_main_window_layout_order,
pub const TR_KEY_main_window_layout_order: tr_quark = TR_KEY_main_window_is_maximized + 1;
//|     TR_KEY_main_window_width,
pub const TR_KEY_main_window_width: tr_quark = TR_KEY_main_window_layout_order + 1;
//|     TR_KEY_main_window_x,
pub const TR_KEY_main_window_x: tr_quark = TR_KEY_main_window_width + 1;
//|     TR_KEY_main_window_y,
pub const TR_KEY_main_window_y: tr_quark = TR_KEY_main_window_x + 1;
//|     TR_KEY_manual_announce_time_camel_APICOMPAT,
pub const TR_KEY_manual_announce_time_camel_APICOMPAT: tr_quark = TR_KEY_main_window_y + 1;
//|     TR_KEY_manual_announce_time,
pub const TR_KEY_manual_announce_time: tr_quark = TR_KEY_manual_announce_time_camel_APICOMPAT + 1;
//|     TR_KEY_max_peers_kebab_APICOMPAT,
pub const TR_KEY_max_peers_kebab_APICOMPAT: tr_quark = TR_KEY_manual_announce_time + 1;
//|     TR_KEY_max_connected_peers_camel_APICOMPAT,
pub const TR_KEY_max_connected_peers_camel_APICOMPAT: tr_quark = TR_KEY_max_peers_kebab_APICOMPAT + 1;
//|     TR_KEY_max_connected_peers,
pub const TR_KEY_max_connected_peers: tr_quark = TR_KEY_max_connected_peers_camel_APICOMPAT + 1;
//|     TR_KEY_max_peers,
pub const TR_KEY_max_peers: tr_quark = TR_KEY_max_connected_peers + 1;
//|     TR_KEY_memory_bytes_kebab_APICOMPAT,
pub const TR_KEY_memory_bytes_kebab_APICOMPAT: tr_quark = TR_KEY_max_peers + 1;
//|     TR_KEY_memory_units_kebab_APICOMPAT,
pub const TR_KEY_memory_units_kebab_APICOMPAT: tr_quark = TR_KEY_memory_bytes_kebab_APICOMPAT + 1;
//|     TR_KEY_memory_bytes,
pub const TR_KEY_memory_bytes: tr_quark = TR_KEY_memory_units_kebab_APICOMPAT + 1;
//|     TR_KEY_memory_units,
pub const TR_KEY_memory_units: tr_quark = TR_KEY_memory_bytes + 1;
//|     TR_KEY_message,
pub const TR_KEY_message: tr_quark = TR_KEY_memory_units + 1;
//|     TR_KEY_message_level_kebab_APICOMPAT,
pub const TR_KEY_message_level_kebab_APICOMPAT: tr_quark = TR_KEY_message + 1;
//|     TR_KEY_message_level,
pub const TR_KEY_message_level: tr_quark = TR_KEY_message_level_kebab_APICOMPAT + 1;
//|     TR_KEY_metadata_percent_complete_camel_APICOMPAT,
pub const TR_KEY_metadata_percent_complete_camel_APICOMPAT: tr_quark = TR_KEY_message_level + 1;
//|     TR_KEY_metadata_percent_complete,
pub const TR_KEY_metadata_percent_complete: tr_quark = TR_KEY_metadata_percent_complete_camel_APICOMPAT + 1;
//|     TR_KEY_metadata_size,
pub const TR_KEY_metadata_size: tr_quark = TR_KEY_metadata_percent_complete + 1;
//|     TR_KEY_metainfo,
pub const TR_KEY_metainfo: tr_quark = TR_KEY_metadata_size + 1;
//|     TR_KEY_method,
pub const TR_KEY_method: tr_quark = TR_KEY_metainfo + 1;
//|     TR_KEY_move,
pub const TR_KEY_move: tr_quark = TR_KEY_method + 1;
//|     TR_KEY_msg_type,
pub const TR_KEY_msg_type: tr_quark = TR_KEY_move + 1;
//|     TR_KEY_mtimes,
pub const TR_KEY_mtimes: tr_quark = TR_KEY_msg_type + 1;
//|     TR_KEY_name,
pub const TR_KEY_name: tr_quark = TR_KEY_mtimes + 1;
//|     TR_KEY_next_announce_time_camel_APICOMPAT,
pub const TR_KEY_next_announce_time_camel_APICOMPAT: tr_quark = TR_KEY_name + 1;
//|     TR_KEY_next_scrape_time_camel_APICOMPAT,
pub const TR_KEY_next_scrape_time_camel_APICOMPAT: tr_quark = TR_KEY_next_announce_time_camel_APICOMPAT + 1;
//|     TR_KEY_next_announce_time,
pub const TR_KEY_next_announce_time: tr_quark = TR_KEY_next_scrape_time_camel_APICOMPAT + 1;
//|     TR_KEY_next_scrape_time,
pub const TR_KEY_next_scrape_time: tr_quark = TR_KEY_next_announce_time + 1;
//|     TR_KEY_nodes,
pub const TR_KEY_nodes: tr_quark = TR_KEY_next_scrape_time + 1;
//|     TR_KEY_nodes6,
pub const TR_KEY_nodes6: tr_quark = TR_KEY_nodes + 1;
//|     TR_KEY_open_dialog_dir_kebab_APICOMPAT,
pub const TR_KEY_open_dialog_dir_kebab_APICOMPAT: tr_quark = TR_KEY_nodes6 + 1;
//|     TR_KEY_open_dialog_dir,
pub const TR_KEY_open_dialog_dir: tr_quark = TR_KEY_open_dialog_dir_kebab_APICOMPAT + 1;
//|     TR_KEY_p,
pub const TR_KEY_p: tr_quark = TR_KEY_open_dialog_dir + 1;
//|     TR_KEY_params,
pub const TR_KEY_params: tr_quark = TR_KEY_p + 1;
//|     TR_KEY_path,
pub const TR_KEY_path: tr_quark = TR_KEY_params + 1;
//|     TR_KEY_paused,
pub const TR_KEY_paused: tr_quark = TR_KEY_path + 1;
//|     TR_KEY_paused_torrent_count_camel_APICOMPAT,
pub const TR_KEY_paused_torrent_count_camel_APICOMPAT: tr_quark = TR_KEY_paused + 1;
//|     TR_KEY_paused_torrent_count,
pub const TR_KEY_paused_torrent_count: tr_quark = TR_KEY_paused_torrent_count_camel_APICOMPAT + 1;
//|     TR_KEY_peer_congestion_algorithm_kebab_APICOMPAT,
pub const TR_KEY_peer_congestion_algorithm_kebab_APICOMPAT: tr_quark = TR_KEY_paused_torrent_count + 1;
//|     TR_KEY_peer_limit_kebab_APICOMPAT,
pub const TR_KEY_peer_limit_kebab_APICOMPAT: tr_quark = TR_KEY_peer_congestion_algorithm_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_limit_global_kebab_APICOMPAT,
pub const TR_KEY_peer_limit_global_kebab_APICOMPAT: tr_quark = TR_KEY_peer_limit_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_limit_per_torrent_kebab_APICOMPAT,
pub const TR_KEY_peer_limit_per_torrent_kebab_APICOMPAT: tr_quark = TR_KEY_peer_limit_global_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_port_kebab_APICOMPAT,
pub const TR_KEY_peer_port_kebab_APICOMPAT: tr_quark = TR_KEY_peer_limit_per_torrent_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_port_random_high_kebab_APICOMPAT,
pub const TR_KEY_peer_port_random_high_kebab_APICOMPAT: tr_quark = TR_KEY_peer_port_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_port_random_low_kebab_APICOMPAT,
pub const TR_KEY_peer_port_random_low_kebab_APICOMPAT: tr_quark = TR_KEY_peer_port_random_high_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_port_random_on_start_kebab_APICOMPAT,
pub const TR_KEY_peer_port_random_on_start_kebab_APICOMPAT: tr_quark = TR_KEY_peer_port_random_low_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_socket_tos_kebab_APICOMPAT,
pub const TR_KEY_peer_socket_tos_kebab_APICOMPAT: tr_quark = TR_KEY_peer_port_random_on_start_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_is_choked_camel_APICOMPAT,
pub const TR_KEY_peer_is_choked_camel_APICOMPAT: tr_quark = TR_KEY_peer_socket_tos_kebab_APICOMPAT + 1;
//|     TR_KEY_peer_is_interested_camel_APICOMPAT,
pub const TR_KEY_peer_is_interested_camel_APICOMPAT: tr_quark = TR_KEY_peer_is_choked_camel_APICOMPAT + 1;
//|     TR_KEY_peer_congestion_algorithm,
pub const TR_KEY_peer_congestion_algorithm: tr_quark = TR_KEY_peer_is_interested_camel_APICOMPAT + 1;
//|     TR_KEY_peer_id,
pub const TR_KEY_peer_id: tr_quark = TR_KEY_peer_congestion_algorithm + 1;
//|     TR_KEY_peer_is_choked,
pub const TR_KEY_peer_is_choked: tr_quark = TR_KEY_peer_id + 1;
//|     TR_KEY_peer_is_interested,
pub const TR_KEY_peer_is_interested: tr_quark = TR_KEY_peer_is_choked + 1;
//|     TR_KEY_peer_limit,
pub const TR_KEY_peer_limit: tr_quark = TR_KEY_peer_is_interested + 1;
//|     TR_KEY_peer_limit_global,
pub const TR_KEY_peer_limit_global: tr_quark = TR_KEY_peer_limit + 1;
//|     TR_KEY_peer_limit_per_torrent,
pub const TR_KEY_peer_limit_per_torrent: tr_quark = TR_KEY_peer_limit_global + 1;
//|     TR_KEY_peer_port,
pub const TR_KEY_peer_port: tr_quark = TR_KEY_peer_limit_per_torrent + 1;
//|     TR_KEY_peer_port_random_high,
pub const TR_KEY_peer_port_random_high: tr_quark = TR_KEY_peer_port + 1;
//|     TR_KEY_peer_port_random_low,
pub const TR_KEY_peer_port_random_low: tr_quark = TR_KEY_peer_port_random_high + 1;
//|     TR_KEY_peer_port_random_on_start,
pub const TR_KEY_peer_port_random_on_start: tr_quark = TR_KEY_peer_port_random_low + 1;
//|     TR_KEY_peer_socket_diffserv,
pub const TR_KEY_peer_socket_diffserv: tr_quark = TR_KEY_peer_port_random_on_start + 1;
//|     TR_KEY_peers,
pub const TR_KEY_peers: tr_quark = TR_KEY_peer_socket_diffserv + 1;
//|     TR_KEY_peers2,
pub const TR_KEY_peers2: tr_quark = TR_KEY_peers + 1;
//|     TR_KEY_peers2_6_kebab_APICOMPAT,
pub const TR_KEY_peers2_6_kebab_APICOMPAT: tr_quark = TR_KEY_peers2 + 1;
//|     TR_KEY_peers2_6,
pub const TR_KEY_peers2_6: tr_quark = TR_KEY_peers2_6_kebab_APICOMPAT + 1;
//|     TR_KEY_peers_connected_camel_APICOMPAT,
pub const TR_KEY_peers_connected_camel_APICOMPAT: tr_quark = TR_KEY_peers2_6 + 1;
//|     TR_KEY_peers_from_camel_APICOMPAT,
pub const TR_KEY_peers_from_camel_APICOMPAT: tr_quark = TR_KEY_peers_connected_camel_APICOMPAT + 1;
//|     TR_KEY_peers_getting_from_us_camel_APICOMPAT,
pub const TR_KEY_peers_getting_from_us_camel_APICOMPAT: tr_quark = TR_KEY_peers_from_camel_APICOMPAT + 1;
//|     TR_KEY_peers_sending_to_us_camel_APICOMPAT,
pub const TR_KEY_peers_sending_to_us_camel_APICOMPAT: tr_quark = TR_KEY_peers_getting_from_us_camel_APICOMPAT + 1;
//|     TR_KEY_peers_connected,
pub const TR_KEY_peers_connected: tr_quark = TR_KEY_peers_sending_to_us_camel_APICOMPAT + 1;
//|     TR_KEY_peers_from,
pub const TR_KEY_peers_from: tr_quark = TR_KEY_peers_connected + 1;
//|     TR_KEY_peers_getting_from_us,
pub const TR_KEY_peers_getting_from_us: tr_quark = TR_KEY_peers_from + 1;
//|     TR_KEY_peers_sending_to_us,
pub const TR_KEY_peers_sending_to_us: tr_quark = TR_KEY_peers_getting_from_us + 1;
//|     TR_KEY_percent_complete_camel_APICOMPAT,
pub const TR_KEY_percent_complete_camel_APICOMPAT: tr_quark = TR_KEY_peers_sending_to_us + 1;
//|     TR_KEY_percent_done_camel_APICOMPAT,
pub const TR_KEY_percent_done_camel_APICOMPAT: tr_quark = TR_KEY_percent_complete_camel_APICOMPAT + 1;
//|     TR_KEY_percent_complete,
pub const TR_KEY_percent_complete: tr_quark = TR_KEY_percent_done_camel_APICOMPAT + 1;
//|     TR_KEY_percent_done,
pub const TR_KEY_percent_done: tr_quark = TR_KEY_percent_complete + 1;
//|     TR_KEY_pex_enabled_kebab_APICOMPAT,
pub const TR_KEY_pex_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_percent_done + 1;
//|     TR_KEY_pex_enabled,
pub const TR_KEY_pex_enabled: tr_quark = TR_KEY_pex_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_pidfile,
pub const TR_KEY_pidfile: tr_quark = TR_KEY_pex_enabled + 1;
//|     TR_KEY_piece,
pub const TR_KEY_piece: tr_quark = TR_KEY_pidfile + 1;
//|     TR_KEY_piece_length,
pub const TR_KEY_piece_length: tr_quark = TR_KEY_piece + 1;
//|     TR_KEY_piece_count_camel_APICOMPAT,
pub const TR_KEY_piece_count_camel_APICOMPAT: tr_quark = TR_KEY_piece_length + 1;
//|     TR_KEY_piece_size_camel_APICOMPAT,
pub const TR_KEY_piece_size_camel_APICOMPAT: tr_quark = TR_KEY_piece_count_camel_APICOMPAT + 1;
//|     TR_KEY_piece_count,
pub const TR_KEY_piece_count: tr_quark = TR_KEY_piece_size_camel_APICOMPAT + 1;
//|     TR_KEY_piece_size,
pub const TR_KEY_piece_size: tr_quark = TR_KEY_piece_count + 1;
//|     TR_KEY_pieces,
pub const TR_KEY_pieces: tr_quark = TR_KEY_piece_size + 1;
//|     TR_KEY_port,
pub const TR_KEY_port: tr_quark = TR_KEY_pieces + 1;
//|     TR_KEY_port_forwarding_enabled_kebab_APICOMPAT,
pub const TR_KEY_port_forwarding_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_port + 1;
//|     TR_KEY_port_is_open_kebab_APICOMPAT,
pub const TR_KEY_port_is_open_kebab_APICOMPAT: tr_quark = TR_KEY_port_forwarding_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_port_test_kebab_APICOMPAT,
pub const TR_KEY_port_test_kebab_APICOMPAT: tr_quark = TR_KEY_port_is_open_kebab_APICOMPAT + 1;
//|     TR_KEY_port_forwarding_enabled,
pub const TR_KEY_port_forwarding_enabled: tr_quark = TR_KEY_port_test_kebab_APICOMPAT + 1;
//|     TR_KEY_port_is_open,
pub const TR_KEY_port_is_open: tr_quark = TR_KEY_port_forwarding_enabled + 1;
//|     TR_KEY_port_test,
pub const TR_KEY_port_test: tr_quark = TR_KEY_port_is_open + 1;
//|     TR_KEY_preallocation,
pub const TR_KEY_preallocation: tr_quark = TR_KEY_port_test + 1;
//|     TR_KEY_preferred_transports,
pub const TR_KEY_preferred_transports: tr_quark = TR_KEY_preallocation + 1;
//|     TR_KEY_primary_mime_type_kebab_APICOMPAT,
pub const TR_KEY_primary_mime_type_kebab_APICOMPAT: tr_quark = TR_KEY_preferred_transports + 1;
//|     TR_KEY_primary_mime_type,
pub const TR_KEY_primary_mime_type: tr_quark = TR_KEY_primary_mime_type_kebab_APICOMPAT + 1;
//|     TR_KEY_priorities,
pub const TR_KEY_priorities: tr_quark = TR_KEY_primary_mime_type + 1;
//|     TR_KEY_priority,
pub const TR_KEY_priority: tr_quark = TR_KEY_priorities + 1;
//|     TR_KEY_priority_high_kebab_APICOMPAT,
pub const TR_KEY_priority_high_kebab_APICOMPAT: tr_quark = TR_KEY_priority + 1;
//|     TR_KEY_priority_low_kebab_APICOMPAT,
pub const TR_KEY_priority_low_kebab_APICOMPAT: tr_quark = TR_KEY_priority_high_kebab_APICOMPAT + 1;
//|     TR_KEY_priority_normal_kebab_APICOMPAT,
pub const TR_KEY_priority_normal_kebab_APICOMPAT: tr_quark = TR_KEY_priority_low_kebab_APICOMPAT + 1;
//|     TR_KEY_priority_high,
pub const TR_KEY_priority_high: tr_quark = TR_KEY_priority_normal_kebab_APICOMPAT + 1;
//|     TR_KEY_priority_low,
pub const TR_KEY_priority_low: tr_quark = TR_KEY_priority_high + 1;
//|     TR_KEY_priority_normal,
pub const TR_KEY_priority_normal: tr_quark = TR_KEY_priority_low + 1;
//|     TR_KEY_private,
pub const TR_KEY_private: tr_quark = TR_KEY_priority_normal + 1;
//|     TR_KEY_progress,
pub const TR_KEY_progress: tr_quark = TR_KEY_private + 1;
//|     TR_KEY_prompt_before_exit_kebab_APICOMPAT,
pub const TR_KEY_prompt_before_exit_kebab_APICOMPAT: tr_quark = TR_KEY_progress + 1;
//|     TR_KEY_prompt_before_exit,
pub const TR_KEY_prompt_before_exit: tr_quark = TR_KEY_prompt_before_exit_kebab_APICOMPAT + 1;
//|     TR_KEY_proxy_url,
pub const TR_KEY_proxy_url: tr_quark = TR_KEY_prompt_before_exit + 1;
//|     TR_KEY_queue_move_bottom_kebab_APICOMPAT,
pub const TR_KEY_queue_move_bottom_kebab_APICOMPAT: tr_quark = TR_KEY_proxy_url + 1;
//|     TR_KEY_queue_move_down_kebab_APICOMPAT,
pub const TR_KEY_queue_move_down_kebab_APICOMPAT: tr_quark = TR_KEY_queue_move_bottom_kebab_APICOMPAT + 1;
//|     TR_KEY_queue_move_top_kebab_APICOMPAT,
pub const TR_KEY_queue_move_top_kebab_APICOMPAT: tr_quark = TR_KEY_queue_move_down_kebab_APICOMPAT + 1;
//|     TR_KEY_queue_move_up_kebab_APICOMPAT,
pub const TR_KEY_queue_move_up_kebab_APICOMPAT: tr_quark = TR_KEY_queue_move_top_kebab_APICOMPAT + 1;
//|     TR_KEY_queue_stalled_enabled_kebab_APICOMPAT,
pub const TR_KEY_queue_stalled_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_queue_move_up_kebab_APICOMPAT + 1;
//|     TR_KEY_queue_stalled_minutes_kebab_APICOMPAT,
pub const TR_KEY_queue_stalled_minutes_kebab_APICOMPAT: tr_quark = TR_KEY_queue_stalled_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_queue_position_camel_APICOMPAT,
pub const TR_KEY_queue_position_camel_APICOMPAT: tr_quark = TR_KEY_queue_stalled_minutes_kebab_APICOMPAT + 1;
//|     TR_KEY_queue_move_bottom,
pub const TR_KEY_queue_move_bottom: tr_quark = TR_KEY_queue_position_camel_APICOMPAT + 1;
//|     TR_KEY_queue_move_down,
pub const TR_KEY_queue_move_down: tr_quark = TR_KEY_queue_move_bottom + 1;
//|     TR_KEY_queue_move_top,
pub const TR_KEY_queue_move_top: tr_quark = TR_KEY_queue_move_down + 1;
//|     TR_KEY_queue_move_up,
pub const TR_KEY_queue_move_up: tr_quark = TR_KEY_queue_move_top + 1;
//|     TR_KEY_queue_position,
pub const TR_KEY_queue_position: tr_quark = TR_KEY_queue_move_up + 1;
//|     TR_KEY_queue_stalled_enabled,
pub const TR_KEY_queue_stalled_enabled: tr_quark = TR_KEY_queue_position + 1;
//|     TR_KEY_queue_stalled_minutes,
pub const TR_KEY_queue_stalled_minutes: tr_quark = TR_KEY_queue_stalled_enabled + 1;
//|     TR_KEY_rate_download_camel_APICOMPAT,
pub const TR_KEY_rate_download_camel_APICOMPAT: tr_quark = TR_KEY_queue_stalled_minutes + 1;
//|     TR_KEY_rate_to_client_camel_APICOMPAT,
pub const TR_KEY_rate_to_client_camel_APICOMPAT: tr_quark = TR_KEY_rate_download_camel_APICOMPAT + 1;
//|     TR_KEY_rate_to_peer_camel_APICOMPAT,
pub const TR_KEY_rate_to_peer_camel_APICOMPAT: tr_quark = TR_KEY_rate_to_client_camel_APICOMPAT + 1;
//|     TR_KEY_rate_upload_camel_APICOMPAT,
pub const TR_KEY_rate_upload_camel_APICOMPAT: tr_quark = TR_KEY_rate_to_peer_camel_APICOMPAT + 1;
//|     TR_KEY_rate_download,
pub const TR_KEY_rate_download: tr_quark = TR_KEY_rate_upload_camel_APICOMPAT + 1;
//|     TR_KEY_rate_to_client,
pub const TR_KEY_rate_to_client: tr_quark = TR_KEY_rate_download + 1;
//|     TR_KEY_rate_to_peer,
pub const TR_KEY_rate_to_peer: tr_quark = TR_KEY_rate_to_client + 1;
//|     TR_KEY_rate_upload,
pub const TR_KEY_rate_upload: tr_quark = TR_KEY_rate_to_peer + 1;
//|     TR_KEY_ratio_limit_kebab_APICOMPAT,
pub const TR_KEY_ratio_limit_kebab_APICOMPAT: tr_quark = TR_KEY_rate_upload + 1;
//|     TR_KEY_ratio_limit_enabled_kebab_APICOMPAT,
pub const TR_KEY_ratio_limit_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_ratio_limit_kebab_APICOMPAT + 1;
//|     TR_KEY_ratio_mode_kebab_APICOMPAT,
pub const TR_KEY_ratio_mode_kebab_APICOMPAT: tr_quark = TR_KEY_ratio_limit_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_ratio_limit,
pub const TR_KEY_ratio_limit: tr_quark = TR_KEY_ratio_mode_kebab_APICOMPAT + 1;
//|     TR_KEY_ratio_limit_enabled,
pub const TR_KEY_ratio_limit_enabled: tr_quark = TR_KEY_ratio_limit + 1;
//|     TR_KEY_ratio_mode,
pub const TR_KEY_ratio_mode: tr_quark = TR_KEY_ratio_limit_enabled + 1;
//|     TR_KEY_read_clipboard_kebab_APICOMPAT,
pub const TR_KEY_read_clipboard_kebab_APICOMPAT: tr_quark = TR_KEY_ratio_mode + 1;
//|     TR_KEY_read_clipboard,
pub const TR_KEY_read_clipboard: tr_quark = TR_KEY_read_clipboard_kebab_APICOMPAT + 1;
//|     TR_KEY_recently_active_kebab_APICOMPAT,
pub const TR_KEY_recently_active_kebab_APICOMPAT: tr_quark = TR_KEY_read_clipboard + 1;
//|     TR_KEY_recently_active,
pub const TR_KEY_recently_active: tr_quark = TR_KEY_recently_active_kebab_APICOMPAT + 1;
//|     TR_KEY_recheck_progress_camel_APICOMPAT,
pub const TR_KEY_recheck_progress_camel_APICOMPAT: tr_quark = TR_KEY_recently_active + 1;
//|     TR_KEY_recheck_progress,
pub const TR_KEY_recheck_progress: tr_quark = TR_KEY_recheck_progress_camel_APICOMPAT + 1;
//|     TR_KEY_remote_session_enabled_kebab_APICOMPAT,
pub const TR_KEY_remote_session_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_recheck_progress + 1;
//|     TR_KEY_remote_session_host_kebab_APICOMPAT,
pub const TR_KEY_remote_session_host_kebab_APICOMPAT: tr_quark = TR_KEY_remote_session_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_remote_session_https_kebab_APICOMPAT,
pub const TR_KEY_remote_session_https_kebab_APICOMPAT: tr_quark = TR_KEY_remote_session_host_kebab_APICOMPAT + 1;
//|     TR_KEY_remote_session_password_kebab_APICOMPAT,
pub const TR_KEY_remote_session_password_kebab_APICOMPAT: tr_quark = TR_KEY_remote_session_https_kebab_APICOMPAT + 1;
//|     TR_KEY_remote_session_port_kebab_APICOMPAT,
pub const TR_KEY_remote_session_port_kebab_APICOMPAT: tr_quark = TR_KEY_remote_session_password_kebab_APICOMPAT + 1;
//|     TR_KEY_remote_session_requres_authentication_kebab_APICOMPAT,
pub const TR_KEY_remote_session_requres_authentication_kebab_APICOMPAT: tr_quark = TR_KEY_remote_session_port_kebab_APICOMPAT + 1;
//|     TR_KEY_remote_session_username_kebab_APICOMPAT,
pub const TR_KEY_remote_session_username_kebab_APICOMPAT: tr_quark = TR_KEY_remote_session_requres_authentication_kebab_APICOMPAT + 1;
//|     TR_KEY_remote_session_enabled,
pub const TR_KEY_remote_session_enabled: tr_quark = TR_KEY_remote_session_username_kebab_APICOMPAT + 1;
//|     TR_KEY_remote_session_host,
pub const TR_KEY_remote_session_host: tr_quark = TR_KEY_remote_session_enabled + 1;
//|     TR_KEY_remote_session_https,
pub const TR_KEY_remote_session_https: tr_quark = TR_KEY_remote_session_host + 1;
//|     TR_KEY_remote_session_password,
pub const TR_KEY_remote_session_password: tr_quark = TR_KEY_remote_session_https + 1;
//|     TR_KEY_remote_session_port,
pub const TR_KEY_remote_session_port: tr_quark = TR_KEY_remote_session_password + 1;
//|     TR_KEY_remote_session_requires_authentication,
pub const TR_KEY_remote_session_requires_authentication: tr_quark = TR_KEY_remote_session_port + 1;
//|     TR_KEY_remote_session_url_base_path,
pub const TR_KEY_remote_session_url_base_path: tr_quark = TR_KEY_remote_session_requires_authentication + 1;
//|     TR_KEY_remote_session_username,
pub const TR_KEY_remote_session_username: tr_quark = TR_KEY_remote_session_url_base_path + 1;
//|     TR_KEY_removed,
pub const TR_KEY_removed: tr_quark = TR_KEY_remote_session_username + 1;
//|     TR_KEY_rename_partial_files_kebab_APICOMPAT,
pub const TR_KEY_rename_partial_files_kebab_APICOMPAT: tr_quark = TR_KEY_removed + 1;
//|     TR_KEY_rename_partial_files,
pub const TR_KEY_rename_partial_files: tr_quark = TR_KEY_rename_partial_files_kebab_APICOMPAT + 1;
//|     TR_KEY_reqq,
pub const TR_KEY_reqq: tr_quark = TR_KEY_rename_partial_files + 1;
//|     TR_KEY_result,
pub const TR_KEY_result: tr_quark = TR_KEY_reqq + 1;
//|     TR_KEY_rpc_authentication_required_kebab_APICOMPAT,
pub const TR_KEY_rpc_authentication_required_kebab_APICOMPAT: tr_quark = TR_KEY_result + 1;
//|     TR_KEY_rpc_bind_address_kebab_APICOMPAT,
pub const TR_KEY_rpc_bind_address_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_authentication_required_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_enabled_kebab_APICOMPAT,
pub const TR_KEY_rpc_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_bind_address_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_host_whitelist_kebab_APICOMPAT,
pub const TR_KEY_rpc_host_whitelist_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_host_whitelist_enabled_kebab_APICOMPAT,
pub const TR_KEY_rpc_host_whitelist_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_host_whitelist_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_password_kebab_APICOMPAT,
pub const TR_KEY_rpc_password_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_host_whitelist_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_port_kebab_APICOMPAT,
pub const TR_KEY_rpc_port_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_password_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_socket_mode_kebab_APICOMPAT,
pub const TR_KEY_rpc_socket_mode_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_port_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_url_kebab_APICOMPAT,
pub const TR_KEY_rpc_url_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_socket_mode_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_username_kebab_APICOMPAT,
pub const TR_KEY_rpc_username_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_url_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_version_kebab_APICOMPAT,
pub const TR_KEY_rpc_version_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_username_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_version_minimum_kebab_APICOMPAT,
pub const TR_KEY_rpc_version_minimum_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_version_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_version_semver_kebab_APICOMPAT,
pub const TR_KEY_rpc_version_semver_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_version_minimum_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_whitelist_kebab_APICOMPAT,
pub const TR_KEY_rpc_whitelist_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_version_semver_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_whitelist_enabled_kebab_APICOMPAT,
pub const TR_KEY_rpc_whitelist_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_rpc_whitelist_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_authentication_required,
pub const TR_KEY_rpc_authentication_required: tr_quark = TR_KEY_rpc_whitelist_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_rpc_bind_address,
pub const TR_KEY_rpc_bind_address: tr_quark = TR_KEY_rpc_authentication_required + 1;
//|     TR_KEY_rpc_enabled,
pub const TR_KEY_rpc_enabled: tr_quark = TR_KEY_rpc_bind_address + 1;
//|     TR_KEY_rpc_host_whitelist,
pub const TR_KEY_rpc_host_whitelist: tr_quark = TR_KEY_rpc_enabled + 1;
//|     TR_KEY_rpc_host_whitelist_enabled,
pub const TR_KEY_rpc_host_whitelist_enabled: tr_quark = TR_KEY_rpc_host_whitelist + 1;
//|     TR_KEY_rpc_password,
pub const TR_KEY_rpc_password: tr_quark = TR_KEY_rpc_host_whitelist_enabled + 1;
//|     TR_KEY_rpc_port,
pub const TR_KEY_rpc_port: tr_quark = TR_KEY_rpc_password + 1;
//|     TR_KEY_rpc_socket_mode,
pub const TR_KEY_rpc_socket_mode: tr_quark = TR_KEY_rpc_port + 1;
//|     TR_KEY_rpc_url,
pub const TR_KEY_rpc_url: tr_quark = TR_KEY_rpc_socket_mode + 1;
//|     TR_KEY_rpc_username,
pub const TR_KEY_rpc_username: tr_quark = TR_KEY_rpc_url + 1;
//|     TR_KEY_rpc_version,
pub const TR_KEY_rpc_version: tr_quark = TR_KEY_rpc_username + 1;
//|     TR_KEY_rpc_version_minimum,
pub const TR_KEY_rpc_version_minimum: tr_quark = TR_KEY_rpc_version + 1;
//|     TR_KEY_rpc_version_semver,
pub const TR_KEY_rpc_version_semver: tr_quark = TR_KEY_rpc_version_minimum + 1;
//|     TR_KEY_rpc_whitelist,
pub const TR_KEY_rpc_whitelist: tr_quark = TR_KEY_rpc_version_semver + 1;
//|     TR_KEY_rpc_whitelist_enabled,
pub const TR_KEY_rpc_whitelist_enabled: tr_quark = TR_KEY_rpc_whitelist + 1;
//|     TR_KEY_scrape,
pub const TR_KEY_scrape: tr_quark = TR_KEY_rpc_whitelist_enabled + 1;
//|     TR_KEY_scrape_paused_torrents_enabled_kebab_APICOMPAT,
pub const TR_KEY_scrape_paused_torrents_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_scrape + 1;
//|     TR_KEY_scrape_state_camel_APICOMPAT,
pub const TR_KEY_scrape_state_camel_APICOMPAT: tr_quark = TR_KEY_scrape_paused_torrents_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_scrape_paused_torrents_enabled,
pub const TR_KEY_scrape_paused_torrents_enabled: tr_quark = TR_KEY_scrape_state_camel_APICOMPAT + 1;
//|     TR_KEY_scrape_state,
pub const TR_KEY_scrape_state: tr_quark = TR_KEY_scrape_paused_torrents_enabled + 1;
//|     TR_KEY_script_torrent_added_enabled_kebab_APICOMPAT,
pub const TR_KEY_script_torrent_added_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_scrape_state + 1;
//|     TR_KEY_script_torrent_added_filename_kebab_APICOMPAT,
pub const TR_KEY_script_torrent_added_filename_kebab_APICOMPAT: tr_quark = TR_KEY_script_torrent_added_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_script_torrent_done_enabled_kebab_APICOMPAT,
pub const TR_KEY_script_torrent_done_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_script_torrent_added_filename_kebab_APICOMPAT + 1;
//|     TR_KEY_script_torrent_done_filename_kebab_APICOMPAT,
pub const TR_KEY_script_torrent_done_filename_kebab_APICOMPAT: tr_quark = TR_KEY_script_torrent_done_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_script_torrent_done_seeding_enabled_kebab_APICOMPAT,
pub const TR_KEY_script_torrent_done_seeding_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_script_torrent_done_filename_kebab_APICOMPAT + 1;
//|     TR_KEY_script_torrent_done_seeding_filename_kebab_APICOMPAT,
pub const TR_KEY_script_torrent_done_seeding_filename_kebab_APICOMPAT: tr_quark = TR_KEY_script_torrent_done_seeding_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_script_torrent_added_enabled,
pub const TR_KEY_script_torrent_added_enabled: tr_quark = TR_KEY_script_torrent_done_seeding_filename_kebab_APICOMPAT + 1;
//|     TR_KEY_script_torrent_added_filename,
pub const TR_KEY_script_torrent_added_filename: tr_quark = TR_KEY_script_torrent_added_enabled + 1;
//|     TR_KEY_script_torrent_done_enabled,
pub const TR_KEY_script_torrent_done_enabled: tr_quark = TR_KEY_script_torrent_added_filename + 1;
//|     TR_KEY_script_torrent_done_filename,
pub const TR_KEY_script_torrent_done_filename: tr_quark = TR_KEY_script_torrent_done_enabled + 1;
//|     TR_KEY_script_torrent_done_seeding_enabled,
pub const TR_KEY_script_torrent_done_seeding_enabled: tr_quark = TR_KEY_script_torrent_done_filename + 1;
//|     TR_KEY_script_torrent_done_seeding_filename,
pub const TR_KEY_script_torrent_done_seeding_filename: tr_quark = TR_KEY_script_torrent_done_seeding_enabled + 1;
//|     TR_KEY_seconds_active_kebab_APICOMPAT,
pub const TR_KEY_seconds_active_kebab_APICOMPAT: tr_quark = TR_KEY_script_torrent_done_seeding_filename + 1;
//|     TR_KEY_seconds_active_camel_APICOMPAT,
pub const TR_KEY_seconds_active_camel_APICOMPAT: tr_quark = TR_KEY_seconds_active_kebab_APICOMPAT + 1;
//|     TR_KEY_seconds_downloading_camel_APICOMPAT,
pub const TR_KEY_seconds_downloading_camel_APICOMPAT: tr_quark = TR_KEY_seconds_active_camel_APICOMPAT + 1;
//|     TR_KEY_seconds_seeding_camel_APICOMPAT,
pub const TR_KEY_seconds_seeding_camel_APICOMPAT: tr_quark = TR_KEY_seconds_downloading_camel_APICOMPAT + 1;
//|     TR_KEY_seconds_active,
pub const TR_KEY_seconds_active: tr_quark = TR_KEY_seconds_seeding_camel_APICOMPAT + 1;
//|     TR_KEY_seconds_downloading,
pub const TR_KEY_seconds_downloading: tr_quark = TR_KEY_seconds_active + 1;
//|     TR_KEY_seconds_seeding,
pub const TR_KEY_seconds_seeding: tr_quark = TR_KEY_seconds_downloading + 1;
//|     TR_KEY_seed_queue_enabled_kebab_APICOMPAT,
pub const TR_KEY_seed_queue_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_seconds_seeding + 1;
//|     TR_KEY_seed_queue_size_kebab_APICOMPAT,
pub const TR_KEY_seed_queue_size_kebab_APICOMPAT: tr_quark = TR_KEY_seed_queue_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_seed_idle_limit_camel_APICOMPAT,
pub const TR_KEY_seed_idle_limit_camel_APICOMPAT: tr_quark = TR_KEY_seed_queue_size_kebab_APICOMPAT + 1;
//|     TR_KEY_seed_idle_mode_camel_APICOMPAT,
pub const TR_KEY_seed_idle_mode_camel_APICOMPAT: tr_quark = TR_KEY_seed_idle_limit_camel_APICOMPAT + 1;
//|     TR_KEY_seed_ratio_limit_camel_APICOMPAT,
pub const TR_KEY_seed_ratio_limit_camel_APICOMPAT: tr_quark = TR_KEY_seed_idle_mode_camel_APICOMPAT + 1;
//|     TR_KEY_seed_ratio_limited_camel_APICOMPAT,
pub const TR_KEY_seed_ratio_limited_camel_APICOMPAT: tr_quark = TR_KEY_seed_ratio_limit_camel_APICOMPAT + 1;
//|     TR_KEY_seed_ratio_mode_camel_APICOMPAT,
pub const TR_KEY_seed_ratio_mode_camel_APICOMPAT: tr_quark = TR_KEY_seed_ratio_limited_camel_APICOMPAT + 1;
//|     TR_KEY_seed_idle_limit,
pub const TR_KEY_seed_idle_limit: tr_quark = TR_KEY_seed_ratio_mode_camel_APICOMPAT + 1;
//|     TR_KEY_seed_idle_mode,
pub const TR_KEY_seed_idle_mode: tr_quark = TR_KEY_seed_idle_limit + 1;
//|     TR_KEY_seed_queue_enabled,
pub const TR_KEY_seed_queue_enabled: tr_quark = TR_KEY_seed_idle_mode + 1;
//|     TR_KEY_seed_queue_size,
pub const TR_KEY_seed_queue_size: tr_quark = TR_KEY_seed_queue_enabled + 1;
//|     TR_KEY_seed_ratio_limit,
pub const TR_KEY_seed_ratio_limit: tr_quark = TR_KEY_seed_queue_size + 1;
//|     TR_KEY_seed_ratio_limited,
pub const TR_KEY_seed_ratio_limited: tr_quark = TR_KEY_seed_ratio_limit + 1;
//|     TR_KEY_seed_ratio_mode,
pub const TR_KEY_seed_ratio_mode: tr_quark = TR_KEY_seed_ratio_limited + 1;
//|     TR_KEY_seeder_count_camel_APICOMPAT,
pub const TR_KEY_seeder_count_camel_APICOMPAT: tr_quark = TR_KEY_seed_ratio_mode + 1;
//|     TR_KEY_seeder_count,
pub const TR_KEY_seeder_count: tr_quark = TR_KEY_seeder_count_camel_APICOMPAT + 1;
//|     TR_KEY_seeding_time_seconds_kebab_APICOMPAT,
pub const TR_KEY_seeding_time_seconds_kebab_APICOMPAT: tr_quark = TR_KEY_seeder_count + 1;
//|     TR_KEY_seeding_time_seconds,
pub const TR_KEY_seeding_time_seconds: tr_quark = TR_KEY_seeding_time_seconds_kebab_APICOMPAT + 1;
//|     TR_KEY_sequential_download,
pub const TR_KEY_sequential_download: tr_quark = TR_KEY_seeding_time_seconds + 1;
//|     TR_KEY_sequential_download_from_piece,
pub const TR_KEY_sequential_download_from_piece: tr_quark = TR_KEY_sequential_download + 1;
//|     TR_KEY_session_close_kebab_APICOMPAT,
pub const TR_KEY_session_close_kebab_APICOMPAT: tr_quark = TR_KEY_sequential_download_from_piece + 1;
//|     TR_KEY_session_count_kebab_APICOMPAT,
pub const TR_KEY_session_count_kebab_APICOMPAT: tr_quark = TR_KEY_session_close_kebab_APICOMPAT + 1;
//|     TR_KEY_session_get_kebab_APICOMPAT,
pub const TR_KEY_session_get_kebab_APICOMPAT: tr_quark = TR_KEY_session_count_kebab_APICOMPAT + 1;
//|     TR_KEY_session_id_kebab_APICOMPAT,
pub const TR_KEY_session_id_kebab_APICOMPAT: tr_quark = TR_KEY_session_get_kebab_APICOMPAT + 1;
//|     TR_KEY_session_set_kebab_APICOMPAT,
pub const TR_KEY_session_set_kebab_APICOMPAT: tr_quark = TR_KEY_session_id_kebab_APICOMPAT + 1;
//|     TR_KEY_session_stats_kebab_APICOMPAT,
pub const TR_KEY_session_stats_kebab_APICOMPAT: tr_quark = TR_KEY_session_set_kebab_APICOMPAT + 1;
//|     TR_KEY_session_count_camel_APICOMPAT,
pub const TR_KEY_session_count_camel_APICOMPAT: tr_quark = TR_KEY_session_stats_kebab_APICOMPAT + 1;
//|     TR_KEY_session_close,
pub const TR_KEY_session_close: tr_quark = TR_KEY_session_count_camel_APICOMPAT + 1;
//|     TR_KEY_session_count,
pub const TR_KEY_session_count: tr_quark = TR_KEY_session_close + 1;
//|     TR_KEY_session_get,
pub const TR_KEY_session_get: tr_quark = TR_KEY_session_count + 1;
//|     TR_KEY_session_id,
pub const TR_KEY_session_id: tr_quark = TR_KEY_session_get + 1;
//|     TR_KEY_session_set,
pub const TR_KEY_session_set: tr_quark = TR_KEY_session_id + 1;
//|     TR_KEY_session_stats,
pub const TR_KEY_session_stats: tr_quark = TR_KEY_session_set + 1;
//|     TR_KEY_show_backup_trackers_kebab_APICOMPAT,
pub const TR_KEY_show_backup_trackers_kebab_APICOMPAT: tr_quark = TR_KEY_session_stats + 1;
//|     TR_KEY_show_extra_peer_details_kebab_APICOMPAT,
pub const TR_KEY_show_extra_peer_details_kebab_APICOMPAT: tr_quark = TR_KEY_show_backup_trackers_kebab_APICOMPAT + 1;
//|     TR_KEY_show_filterbar_kebab_APICOMPAT,
pub const TR_KEY_show_filterbar_kebab_APICOMPAT: tr_quark = TR_KEY_show_extra_peer_details_kebab_APICOMPAT + 1;
//|     TR_KEY_show_notification_area_icon_kebab_APICOMPAT,
pub const TR_KEY_show_notification_area_icon_kebab_APICOMPAT: tr_quark = TR_KEY_show_filterbar_kebab_APICOMPAT + 1;
//|     TR_KEY_show_options_window_kebab_APICOMPAT,
pub const TR_KEY_show_options_window_kebab_APICOMPAT: tr_quark = TR_KEY_show_notification_area_icon_kebab_APICOMPAT + 1;
//|     TR_KEY_show_statusbar_kebab_APICOMPAT,
pub const TR_KEY_show_statusbar_kebab_APICOMPAT: tr_quark = TR_KEY_show_options_window_kebab_APICOMPAT + 1;
//|     TR_KEY_show_toolbar_kebab_APICOMPAT,
pub const TR_KEY_show_toolbar_kebab_APICOMPAT: tr_quark = TR_KEY_show_statusbar_kebab_APICOMPAT + 1;
//|     TR_KEY_show_tracker_scrapes_kebab_APICOMPAT,
pub const TR_KEY_show_tracker_scrapes_kebab_APICOMPAT: tr_quark = TR_KEY_show_toolbar_kebab_APICOMPAT + 1;
//|     TR_KEY_show_backup_trackers,
pub const TR_KEY_show_backup_trackers: tr_quark = TR_KEY_show_tracker_scrapes_kebab_APICOMPAT + 1;
//|     TR_KEY_show_extra_peer_details,
pub const TR_KEY_show_extra_peer_details: tr_quark = TR_KEY_show_backup_trackers + 1;
//|     TR_KEY_show_filterbar,
pub const TR_KEY_show_filterbar: tr_quark = TR_KEY_show_extra_peer_details + 1;
//|     TR_KEY_show_notification_area_icon,
pub const TR_KEY_show_notification_area_icon: tr_quark = TR_KEY_show_filterbar + 1;
//|     TR_KEY_show_options_window,
pub const TR_KEY_show_options_window: tr_quark = TR_KEY_show_notification_area_icon + 1;
//|     TR_KEY_show_statusbar,
pub const TR_KEY_show_statusbar: tr_quark = TR_KEY_show_options_window + 1;
//|     TR_KEY_show_toolbar,
pub const TR_KEY_show_toolbar: tr_quark = TR_KEY_show_statusbar + 1;
//|     TR_KEY_show_tracker_scrapes,
pub const TR_KEY_show_tracker_scrapes: tr_quark = TR_KEY_show_toolbar + 1;
//|     TR_KEY_sitename,
pub const TR_KEY_sitename: tr_quark = TR_KEY_show_tracker_scrapes + 1;
//|     TR_KEY_size_bytes_kebab_APICOMPAT,
pub const TR_KEY_size_bytes_kebab_APICOMPAT: tr_quark = TR_KEY_sitename + 1;
//|     TR_KEY_size_units_kebab_APICOMPAT,
pub const TR_KEY_size_units_kebab_APICOMPAT: tr_quark = TR_KEY_size_bytes_kebab_APICOMPAT + 1;
//|     TR_KEY_size_when_done_camel_APICOMPAT,
pub const TR_KEY_size_when_done_camel_APICOMPAT: tr_quark = TR_KEY_size_units_kebab_APICOMPAT + 1;
//|     TR_KEY_size_bytes,
pub const TR_KEY_size_bytes: tr_quark = TR_KEY_size_when_done_camel_APICOMPAT + 1;
//|     TR_KEY_size_units,
pub const TR_KEY_size_units: tr_quark = TR_KEY_size_bytes + 1;
//|     TR_KEY_size_when_done,
pub const TR_KEY_size_when_done: tr_quark = TR_KEY_size_units + 1;
//|     TR_KEY_sleep_per_seconds_during_verify_kebab_APICOMPAT,
pub const TR_KEY_sleep_per_seconds_during_verify_kebab_APICOMPAT: tr_quark = TR_KEY_size_when_done + 1;
//|     TR_KEY_sleep_per_seconds_during_verify,
pub const TR_KEY_sleep_per_seconds_during_verify: tr_quark = TR_KEY_sleep_per_seconds_during_verify_kebab_APICOMPAT + 1;
//|     TR_KEY_socket_address,
pub const TR_KEY_socket_address: tr_quark = TR_KEY_sleep_per_seconds_during_verify + 1;
//|     TR_KEY_sort_mode_kebab_APICOMPAT,
pub const TR_KEY_sort_mode_kebab_APICOMPAT: tr_quark = TR_KEY_socket_address + 1;
//|     TR_KEY_sort_reversed_kebab_APICOMPAT,
pub const TR_KEY_sort_reversed_kebab_APICOMPAT: tr_quark = TR_KEY_sort_mode_kebab_APICOMPAT + 1;
//|     TR_KEY_sort_mode,
pub const TR_KEY_sort_mode: tr_quark = TR_KEY_sort_reversed_kebab_APICOMPAT + 1;
//|     TR_KEY_sort_reversed,
pub const TR_KEY_sort_reversed: tr_quark = TR_KEY_sort_mode + 1;
//|     TR_KEY_source,
pub const TR_KEY_source: tr_quark = TR_KEY_sort_reversed + 1;
//|     TR_KEY_speed,
pub const TR_KEY_speed: tr_quark = TR_KEY_source + 1;
//|     TR_KEY_speed_Bps_kebab_APICOMPAT,
pub const TR_KEY_speed_Bps_kebab_APICOMPAT: tr_quark = TR_KEY_speed + 1;
//|     TR_KEY_speed_bytes_kebab_APICOMPAT,
pub const TR_KEY_speed_bytes_kebab_APICOMPAT: tr_quark = TR_KEY_speed_Bps_kebab_APICOMPAT + 1;
//|     TR_KEY_speed_limit_down_kebab_APICOMPAT,
pub const TR_KEY_speed_limit_down_kebab_APICOMPAT: tr_quark = TR_KEY_speed_bytes_kebab_APICOMPAT + 1;
//|     TR_KEY_speed_limit_down_enabled_kebab_APICOMPAT,
pub const TR_KEY_speed_limit_down_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_speed_limit_down_kebab_APICOMPAT + 1;
//|     TR_KEY_speed_limit_up_kebab_APICOMPAT,
pub const TR_KEY_speed_limit_up_kebab_APICOMPAT: tr_quark = TR_KEY_speed_limit_down_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_speed_limit_up_enabled_kebab_APICOMPAT,
pub const TR_KEY_speed_limit_up_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_speed_limit_up_kebab_APICOMPAT + 1;
//|     TR_KEY_speed_units_kebab_APICOMPAT,
pub const TR_KEY_speed_units_kebab_APICOMPAT: tr_quark = TR_KEY_speed_limit_up_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_speed_Bps,
pub const TR_KEY_speed_Bps: tr_quark = TR_KEY_speed_units_kebab_APICOMPAT + 1;
//|     TR_KEY_speed_bytes,
pub const TR_KEY_speed_bytes: tr_quark = TR_KEY_speed_Bps + 1;
//|     TR_KEY_speed_limit_down,
pub const TR_KEY_speed_limit_down: tr_quark = TR_KEY_speed_bytes + 1;
//|     TR_KEY_speed_limit_down_enabled,
pub const TR_KEY_speed_limit_down_enabled: tr_quark = TR_KEY_speed_limit_down + 1;
//|     TR_KEY_speed_limit_up,
pub const TR_KEY_speed_limit_up: tr_quark = TR_KEY_speed_limit_down_enabled + 1;
//|     TR_KEY_speed_limit_up_enabled,
pub const TR_KEY_speed_limit_up_enabled: tr_quark = TR_KEY_speed_limit_up + 1;
//|     TR_KEY_speed_units,
pub const TR_KEY_speed_units: tr_quark = TR_KEY_speed_limit_up_enabled + 1;
//|     TR_KEY_start_added_torrents_kebab_APICOMPAT,
pub const TR_KEY_start_added_torrents_kebab_APICOMPAT: tr_quark = TR_KEY_speed_units + 1;
//|     TR_KEY_start_minimized_kebab_APICOMPAT,
pub const TR_KEY_start_minimized_kebab_APICOMPAT: tr_quark = TR_KEY_start_added_torrents_kebab_APICOMPAT + 1;
//|     TR_KEY_start_date_camel_APICOMPAT,
pub const TR_KEY_start_date_camel_APICOMPAT: tr_quark = TR_KEY_start_minimized_kebab_APICOMPAT + 1;
//|     TR_KEY_start_added_torrents,
pub const TR_KEY_start_added_torrents: tr_quark = TR_KEY_start_date_camel_APICOMPAT + 1;
//|     TR_KEY_start_date,
pub const TR_KEY_start_date: tr_quark = TR_KEY_start_added_torrents + 1;
//|     TR_KEY_start_minimized,
pub const TR_KEY_start_minimized: tr_quark = TR_KEY_start_date + 1;
//|     TR_KEY_start_paused,
pub const TR_KEY_start_paused: tr_quark = TR_KEY_start_minimized + 1;
//|     TR_KEY_status,
pub const TR_KEY_status: tr_quark = TR_KEY_start_paused + 1;
//|     TR_KEY_statusbar_stats_kebab_APICOMPAT,
pub const TR_KEY_statusbar_stats_kebab_APICOMPAT: tr_quark = TR_KEY_status + 1;
//|     TR_KEY_statusbar_stats,
pub const TR_KEY_statusbar_stats: tr_quark = TR_KEY_statusbar_stats_kebab_APICOMPAT + 1;
//|     TR_KEY_tag,
pub const TR_KEY_tag: tr_quark = TR_KEY_statusbar_stats + 1;
//|     TR_KEY_tcp_enabled_kebab_APICOMPAT,
pub const TR_KEY_tcp_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_tag + 1;
//|     TR_KEY_tcp_enabled,
pub const TR_KEY_tcp_enabled: tr_quark = TR_KEY_tcp_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_tier,
pub const TR_KEY_tier: tr_quark = TR_KEY_tcp_enabled + 1;
//|     TR_KEY_time_checked_kebab_APICOMPAT,
pub const TR_KEY_time_checked_kebab_APICOMPAT: tr_quark = TR_KEY_tier + 1;
//|     TR_KEY_time_checked,
pub const TR_KEY_time_checked: tr_quark = TR_KEY_time_checked_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_add_kebab_APICOMPAT,
pub const TR_KEY_torrent_add_kebab_APICOMPAT: tr_quark = TR_KEY_time_checked + 1;
//|     TR_KEY_torrent_added_kebab_APICOMPAT,
pub const TR_KEY_torrent_added_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_add_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_added_notification_enabled_kebab_APICOMPAT,
pub const TR_KEY_torrent_added_notification_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_added_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_added_verify_mode_kebab_APICOMPAT,
pub const TR_KEY_torrent_added_verify_mode_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_added_notification_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_complete_notification_enabled_kebab_APICOMPAT,
pub const TR_KEY_torrent_complete_notification_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_added_verify_mode_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_complete_sound_command_kebab_APICOMPAT,
pub const TR_KEY_torrent_complete_sound_command_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_complete_notification_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_complete_sound_enabled_kebab_APICOMPAT,
pub const TR_KEY_torrent_complete_sound_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_complete_sound_command_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_duplicate_kebab_APICOMPAT,
pub const TR_KEY_torrent_duplicate_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_complete_sound_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_get_kebab,
pub const TR_KEY_torrent_get_kebab: tr_quark = TR_KEY_torrent_duplicate_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_reannounce_kebab_APICOMPAT,
pub const TR_KEY_torrent_reannounce_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_get_kebab + 1;
//|     TR_KEY_torrent_remove_kebab_APICOMPAT,
pub const TR_KEY_torrent_remove_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_reannounce_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_rename_path_kebab_APICOMPAT,
pub const TR_KEY_torrent_rename_path_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_remove_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_set_kebab_APICOMPAT,
pub const TR_KEY_torrent_set_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_rename_path_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_set_location_kebab_APICOMPAT,
pub const TR_KEY_torrent_set_location_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_set_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_start_kebab_APICOMPAT,
pub const TR_KEY_torrent_start_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_set_location_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_start_now_kebab_APICOMPAT,
pub const TR_KEY_torrent_start_now_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_start_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_stop_kebab_APICOMPAT,
pub const TR_KEY_torrent_stop_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_start_now_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_verify_kebab_APICOMPAT,
pub const TR_KEY_torrent_verify_kebab_APICOMPAT: tr_quark = TR_KEY_torrent_stop_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_count_camel_APICOMPAT,
pub const TR_KEY_torrent_count_camel_APICOMPAT: tr_quark = TR_KEY_torrent_verify_kebab_APICOMPAT + 1;
//|     TR_KEY_torrent_file_camel_APICOMPAT,
pub const TR_KEY_torrent_file_camel_APICOMPAT: tr_quark = TR_KEY_torrent_count_camel_APICOMPAT + 1;
//|     TR_KEY_torrent_add,
pub const TR_KEY_torrent_add: tr_quark = TR_KEY_torrent_file_camel_APICOMPAT + 1;
//|     TR_KEY_torrent_added,
pub const TR_KEY_torrent_added: tr_quark = TR_KEY_torrent_add + 1;
//|     TR_KEY_torrent_added_notification_enabled,
pub const TR_KEY_torrent_added_notification_enabled: tr_quark = TR_KEY_torrent_added + 1;
//|     TR_KEY_torrent_added_verify_mode,
pub const TR_KEY_torrent_added_verify_mode: tr_quark = TR_KEY_torrent_added_notification_enabled + 1;
//|     TR_KEY_torrent_complete_notification_enabled,
pub const TR_KEY_torrent_complete_notification_enabled: tr_quark = TR_KEY_torrent_added_verify_mode + 1;
//|     TR_KEY_torrent_complete_sound_command,
pub const TR_KEY_torrent_complete_sound_command: tr_quark = TR_KEY_torrent_complete_notification_enabled + 1;
//|     TR_KEY_torrent_complete_sound_enabled,
pub const TR_KEY_torrent_complete_sound_enabled: tr_quark = TR_KEY_torrent_complete_sound_command + 1;
//|     TR_KEY_torrent_complete_verify_enabled,
pub const TR_KEY_torrent_complete_verify_enabled: tr_quark = TR_KEY_torrent_complete_sound_enabled + 1;
//|     TR_KEY_torrent_count,
pub const TR_KEY_torrent_count: tr_quark = TR_KEY_torrent_complete_verify_enabled + 1;
//|     TR_KEY_torrent_duplicate,
pub const TR_KEY_torrent_duplicate: tr_quark = TR_KEY_torrent_count + 1;
//|     TR_KEY_torrent_file,
pub const TR_KEY_torrent_file: tr_quark = TR_KEY_torrent_duplicate + 1;
//|     TR_KEY_torrent_get,
pub const TR_KEY_torrent_get: tr_quark = TR_KEY_torrent_file + 1;
//|     TR_KEY_torrent_reannounce,
pub const TR_KEY_torrent_reannounce: tr_quark = TR_KEY_torrent_get + 1;
//|     TR_KEY_torrent_remove,
pub const TR_KEY_torrent_remove: tr_quark = TR_KEY_torrent_reannounce + 1;
//|     TR_KEY_torrent_rename_path,
pub const TR_KEY_torrent_rename_path: tr_quark = TR_KEY_torrent_remove + 1;
//|     TR_KEY_torrent_set,
pub const TR_KEY_torrent_set: tr_quark = TR_KEY_torrent_rename_path + 1;
//|     TR_KEY_torrent_set_location,
pub const TR_KEY_torrent_set_location: tr_quark = TR_KEY_torrent_set + 1;
//|     TR_KEY_torrent_start,
pub const TR_KEY_torrent_start: tr_quark = TR_KEY_torrent_set_location + 1;
//|     TR_KEY_torrent_start_now,
pub const TR_KEY_torrent_start_now: tr_quark = TR_KEY_torrent_start + 1;
//|     TR_KEY_torrent_stop,
pub const TR_KEY_torrent_stop: tr_quark = TR_KEY_torrent_start_now + 1;
//|     TR_KEY_torrent_verify,
pub const TR_KEY_torrent_verify: tr_quark = TR_KEY_torrent_stop + 1;
//|     TR_KEY_torrents,
pub const TR_KEY_torrents: tr_quark = TR_KEY_torrent_verify + 1;
//|     TR_KEY_total_size_camel_APICOMPAT,
pub const TR_KEY_total_size_camel_APICOMPAT: tr_quark = TR_KEY_torrents + 1;
//|     TR_KEY_total_size,
pub const TR_KEY_total_size: tr_quark = TR_KEY_total_size_camel_APICOMPAT + 1;
//|     TR_KEY_tracker_add_camel_APICOMPAT,
pub const TR_KEY_tracker_add_camel_APICOMPAT: tr_quark = TR_KEY_total_size + 1;
//|     TR_KEY_tracker_list_camel_APICOMPAT,
pub const TR_KEY_tracker_list_camel_APICOMPAT: tr_quark = TR_KEY_tracker_add_camel_APICOMPAT + 1;
//|     TR_KEY_tracker_remove_camel_APICOMPAT,
pub const TR_KEY_tracker_remove_camel_APICOMPAT: tr_quark = TR_KEY_tracker_list_camel_APICOMPAT + 1;
//|     TR_KEY_tracker_replace_camel_APICOMPAT,
pub const TR_KEY_tracker_replace_camel_APICOMPAT: tr_quark = TR_KEY_tracker_remove_camel_APICOMPAT + 1;
//|     TR_KEY_tracker_stats_camel_APICOMPAT,
pub const TR_KEY_tracker_stats_camel_APICOMPAT: tr_quark = TR_KEY_tracker_replace_camel_APICOMPAT + 1;
//|     TR_KEY_tracker_add,
pub const TR_KEY_tracker_add: tr_quark = TR_KEY_tracker_stats_camel_APICOMPAT + 1;
//|     TR_KEY_tracker_list,
pub const TR_KEY_tracker_list: tr_quark = TR_KEY_tracker_add + 1;
//|     TR_KEY_tracker_remove,
pub const TR_KEY_tracker_remove: tr_quark = TR_KEY_tracker_list + 1;
//|     TR_KEY_tracker_replace,
pub const TR_KEY_tracker_replace: tr_quark = TR_KEY_tracker_remove + 1;
//|     TR_KEY_tracker_stats,
pub const TR_KEY_tracker_stats: tr_quark = TR_KEY_tracker_replace + 1;
//|     TR_KEY_trackers,
pub const TR_KEY_trackers: tr_quark = TR_KEY_tracker_stats + 1;
//|     TR_KEY_trash_can_enabled_kebab_APICOMPAT,
pub const TR_KEY_trash_can_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_trackers + 1;
//|     TR_KEY_trash_original_torrent_files_kebab_APICOMPAT,
pub const TR_KEY_trash_original_torrent_files_kebab_APICOMPAT: tr_quark = TR_KEY_trash_can_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_trash_can_enabled,
pub const TR_KEY_trash_can_enabled: tr_quark = TR_KEY_trash_original_torrent_files_kebab_APICOMPAT + 1;
//|     TR_KEY_trash_original_torrent_files,
pub const TR_KEY_trash_original_torrent_files: tr_quark = TR_KEY_trash_can_enabled + 1;
//|     TR_KEY_umask,
pub const TR_KEY_umask: tr_quark = TR_KEY_trash_original_torrent_files + 1;
//|     TR_KEY_units,
pub const TR_KEY_units: tr_quark = TR_KEY_umask + 1;
//|     TR_KEY_upload_slots_per_torrent_kebab_APICOMPAT,
pub const TR_KEY_upload_slots_per_torrent_kebab_APICOMPAT: tr_quark = TR_KEY_units + 1;
//|     TR_KEY_upload_limit_camel_APICOMPAT,
pub const TR_KEY_upload_limit_camel_APICOMPAT: tr_quark = TR_KEY_upload_slots_per_torrent_kebab_APICOMPAT + 1;
//|     TR_KEY_upload_limited_camel_APICOMPAT,
pub const TR_KEY_upload_limited_camel_APICOMPAT: tr_quark = TR_KEY_upload_limit_camel_APICOMPAT + 1;
//|     TR_KEY_upload_ratio_camel_APICOMPAT,
pub const TR_KEY_upload_ratio_camel_APICOMPAT: tr_quark = TR_KEY_upload_limited_camel_APICOMPAT + 1;
//|     TR_KEY_upload_speed_camel_APICOMPAT,
pub const TR_KEY_upload_speed_camel_APICOMPAT: tr_quark = TR_KEY_upload_ratio_camel_APICOMPAT + 1;
//|     TR_KEY_upload_limit,
pub const TR_KEY_upload_limit: tr_quark = TR_KEY_upload_speed_camel_APICOMPAT + 1;
//|     TR_KEY_upload_limited,
pub const TR_KEY_upload_limited: tr_quark = TR_KEY_upload_limit + 1;
//|     TR_KEY_upload_only,
pub const TR_KEY_upload_only: tr_quark = TR_KEY_upload_limited + 1;
//|     TR_KEY_upload_ratio,
pub const TR_KEY_upload_ratio: tr_quark = TR_KEY_upload_only + 1;
//|     TR_KEY_upload_slots_per_torrent,
pub const TR_KEY_upload_slots_per_torrent: tr_quark = TR_KEY_upload_ratio + 1;
//|     TR_KEY_upload_speed,
pub const TR_KEY_upload_speed: tr_quark = TR_KEY_upload_slots_per_torrent + 1;
//|     TR_KEY_uploaded,
pub const TR_KEY_uploaded: tr_quark = TR_KEY_upload_speed + 1;
//|     TR_KEY_uploaded_bytes_kebab_APICOMPAT,
pub const TR_KEY_uploaded_bytes_kebab_APICOMPAT: tr_quark = TR_KEY_uploaded + 1;
//|     TR_KEY_uploaded_bytes_camel_APICOMPAT,
pub const TR_KEY_uploaded_bytes_camel_APICOMPAT: tr_quark = TR_KEY_uploaded_bytes_kebab_APICOMPAT + 1;
//|     TR_KEY_uploaded_ever_camel_APICOMPAT,
pub const TR_KEY_uploaded_ever_camel_APICOMPAT: tr_quark = TR_KEY_uploaded_bytes_camel_APICOMPAT + 1;
//|     TR_KEY_uploaded_bytes,
pub const TR_KEY_uploaded_bytes: tr_quark = TR_KEY_uploaded_ever_camel_APICOMPAT + 1;
//|     TR_KEY_uploaded_ever,
pub const TR_KEY_uploaded_ever: tr_quark = TR_KEY_uploaded_bytes + 1;
//|     TR_KEY_url_list,
pub const TR_KEY_url_list: tr_quark = TR_KEY_uploaded_ever + 1;
//|     TR_KEY_use_global_speed_limit_kebab_APICOMPAT,
pub const TR_KEY_use_global_speed_limit_kebab_APICOMPAT: tr_quark = TR_KEY_url_list + 1;
//|     TR_KEY_use_speed_limit_kebab_APICOMPAT,
pub const TR_KEY_use_speed_limit_kebab_APICOMPAT: tr_quark = TR_KEY_use_global_speed_limit_kebab_APICOMPAT + 1;
//|     TR_KEY_use_global_speed_limit,
pub const TR_KEY_use_global_speed_limit: tr_quark = TR_KEY_use_speed_limit_kebab_APICOMPAT + 1;
//|     TR_KEY_use_speed_limit,
pub const TR_KEY_use_speed_limit: tr_quark = TR_KEY_use_global_speed_limit + 1;
//|     TR_KEY_ut_holepunch,
pub const TR_KEY_ut_holepunch: tr_quark = TR_KEY_use_speed_limit + 1;
//|     TR_KEY_ut_metadata,
pub const TR_KEY_ut_metadata: tr_quark = TR_KEY_ut_holepunch + 1;
//|     TR_KEY_ut_pex,
pub const TR_KEY_ut_pex: tr_quark = TR_KEY_ut_metadata + 1;
//|     TR_KEY_utp_enabled_kebab_APICOMPAT,
pub const TR_KEY_utp_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_ut_pex + 1;
//|     TR_KEY_utp_enabled,
pub const TR_KEY_utp_enabled: tr_quark = TR_KEY_utp_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_v,
pub const TR_KEY_v: tr_quark = TR_KEY_utp_enabled + 1;
//|     TR_KEY_version,
pub const TR_KEY_version: tr_quark = TR_KEY_v + 1;
//|     TR_KEY_wanted,
pub const TR_KEY_wanted: tr_quark = TR_KEY_version + 1;
//|     TR_KEY_watch_dir_kebab_APICOMPAT,
pub const TR_KEY_watch_dir_kebab_APICOMPAT: tr_quark = TR_KEY_wanted + 1;
//|     TR_KEY_watch_dir_enabled_kebab_APICOMPAT,
pub const TR_KEY_watch_dir_enabled_kebab_APICOMPAT: tr_quark = TR_KEY_watch_dir_kebab_APICOMPAT + 1;
//|     TR_KEY_watch_dir_force_generic_kebab_APICOMPAT,
pub const TR_KEY_watch_dir_force_generic_kebab_APICOMPAT: tr_quark = TR_KEY_watch_dir_enabled_kebab_APICOMPAT + 1;
//|     TR_KEY_watch_dir,
pub const TR_KEY_watch_dir: tr_quark = TR_KEY_watch_dir_force_generic_kebab_APICOMPAT + 1;
//|     TR_KEY_watch_dir_enabled,
pub const TR_KEY_watch_dir_enabled: tr_quark = TR_KEY_watch_dir + 1;
//|     TR_KEY_watch_dir_force_generic,
pub const TR_KEY_watch_dir_force_generic: tr_quark = TR_KEY_watch_dir_enabled + 1;
//|     TR_KEY_webseeds,
pub const TR_KEY_webseeds: tr_quark = TR_KEY_watch_dir_force_generic + 1;
//|     TR_KEY_webseeds_sending_to_us_camel_APICOMPAT,
pub const TR_KEY_webseeds_sending_to_us_camel_APICOMPAT: tr_quark = TR_KEY_webseeds + 1;
//|     TR_KEY_webseeds_sending_to_us,
pub const TR_KEY_webseeds_sending_to_us: tr_quark = TR_KEY_webseeds_sending_to_us_camel_APICOMPAT + 1;
//|     TR_KEY_yourip,
pub const TR_KEY_yourip: tr_quark = TR_KEY_webseeds_sending_to_us + 1;
//|     TR_N_KEYS
pub const TR_N_KEYS: tr_quark = TR_KEY_yourip + 1;
//| };
// [no-equivalent: anonymous enum; enumerators are module-level consts]
//|
//| /**
//|  * Find the quark that matches the specified string
//|  *
//|  * @return true if the specified string exists as a quark
//|  */
//| [[nodiscard]] std::optional<tr_quark> tr_quark_lookup(std::string_view key);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * Get the string view that corresponds to the specified quark.
//|  *
//|  * Note: this view is guaranteed to be zero-terminated at view[std::size(view)]
//|  */
//| [[nodiscard]] std::string_view tr_quark_get_string_view(tr_quark quark);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * Create a new quark for the specified string. If a quark already
//|  * exists for that string, it is returned so that no duplicates are
//|  * created.
//|  */
//| [[nodiscard]] tr_quark tr_quark_new(std::string_view str);
// [no-equivalent: declaration; definition in source section]

//@ upstream: libtransmission/quark.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // for std::distance()
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/quark.h"
// [no-equivalent: header of this module is in the same file]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| auto constexpr MyStatic = std::array<std::string_view, TR_N_KEYS>{
//|     ""sv,
//|     "activeTorrentCount"sv, // rpc
//|     "active_torrent_count"sv, // rpc
//|     "activity-date"sv, // .resume
//|     "activityDate"sv, // rpc
//|     "activity_date"sv, // .resume, rpc
//|     "added"sv, // BEP0011; BT protocol, rpc
//|     "added-date"sv, // .resume
//|     "added.f"sv, // BEP0011; BT protocol
//|     "added6"sv, // BEP0011; BT protocol
//|     "added6.f"sv, // BEP0011; BT protocol
//|     "addedDate"sv, // rpc
//|     "added_date"sv, // .resume, rpc
//|     "address"sv, // rpc
//|     "alt-speed-down"sv, // gtk app, rpc, speed settings
//|     "alt-speed-enabled"sv, // gtk app, rpc, speed settings
//|     "alt-speed-time-begin"sv, // rpc, speed settings
//|     "alt-speed-time-day"sv, // rpc, speed settings
//|     "alt-speed-time-enabled"sv, // rpc, speed settings
//|     "alt-speed-time-end"sv, // rpc, speed settings
//|     "alt-speed-up"sv, // gtk app, rpc, speed settings
//|     "alt_speed_down"sv, // gtk app, rpc, speed settings
//|     "alt_speed_enabled"sv, // gtk app, rpc, speed settings
//|     "alt_speed_time_begin"sv, // rpc, speed settings
//|     "alt_speed_time_day"sv, // rpc, speed settings
//|     "alt_speed_time_enabled"sv, // rpc, speed settings
//|     "alt_speed_time_end"sv, // rpc, speed settings
//|     "alt_speed_up"sv, // gtk app, rpc, speed settings
//|     "announce"sv, // BEP0003; BT protocol
//|     "announce-ip"sv, // tr_session::Settings
//|     "announce-ip-enabled"sv, // tr_session::Settings
//|     "announce-list"sv, // BEP0012; BT protocol
//|     "announceState"sv, // rpc
//|     "announce_ip"sv, // tr_session::Settings
//|     "announce_ip_enabled"sv, // tr_session::Settings
//|     "announce_state"sv, // rpc
//|     "anti-brute-force-enabled"sv, // rpc, rpc server settings
//|     "anti-brute-force-threshold"sv, // rpc server settings
//|     "anti_brute_force_enabled"sv, // rpc, rpc server settings
//|     "anti_brute_force_threshold"sv, // rpc server settings
//|     "arguments"sv, // json-rpc
//|     "availability"sv, // rpc
//|     "bandwidth-priority"sv, // .resume
//|     "bandwidthPriority"sv, // rpc
//|     "bandwidth_priority"sv, // .resume, rpc
//|     "begin_piece"sv, // rpc
//|     "bind-address-ipv4"sv, // daemon, tr_session::Settings
//|     "bind-address-ipv6"sv, // daemon, tr_session::Settings
//|     "bind_address_ipv4"sv, // daemon, tr_session::Settings
//|     "bind_address_ipv6"sv, // daemon, tr_session::Settings
//|     "bitfield"sv, // .resume
//|     "blocklist-date"sv, // gtk app, qt app
//|     "blocklist-enabled"sv, // daemon, gtk app, rpc, tr_session::Settings
//|     "blocklist-size"sv, // rpc
//|     "blocklist-update"sv, // rpc
//|     "blocklist-updates-enabled"sv, // gtk app, qt app
//|     "blocklist-url"sv, // rpc, tr_session::Settings
//|     "blocklist_date"sv, // gtk app, qt app
//|     "blocklist_enabled"sv, // daemon, gtk app, rpc, tr_session::Settings
//|     "blocklist_size"sv, // rpc
//|     "blocklist_update"sv, // rpc
//|     "blocklist_updates_enabled"sv, // gtk app, qt app
//|     "blocklist_url"sv, // rpc, tr_session::Settings
//|     "blocks"sv, // .resume
//|     "bytesCompleted"sv, // rpc
//|     "bytes_completed"sv, // rpc
//|     "bytes_to_client"sv, // rpc
//|     "bytes_to_peer"sv, // rpc
//|     "cache-size-mb"sv, // rpc, tr_session::Settings
//|     "cache_size_mib"sv, // rpc, tr_session::Settings
//|     "clientIsChoked"sv, // rpc
//|     "clientIsInterested"sv, // rpc
//|     "clientName"sv, // rpc
//|     "client_is_choked"sv, // rpc
//|     "client_is_interested"sv, // rpc
//|     "client_name"sv, // rpc
//|     "code"sv, // json-rpc
//|     "comment"sv, // .torrent, rpc
//|     "compact-view"sv, // gtk app, qt app
//|     "compact_view"sv, // gtk app, qt app
//|     "complete"sv, // BEP0048; BT protocol
//|     "config-dir"sv, // rpc
//|     "config_dir"sv, // rpc
//|     "cookies"sv, // rpc
//|     "corrupt"sv, // .resume
//|     "corruptEver"sv, // rpc
//|     "corrupt_ever"sv, // rpc
//|     "created by"sv, // .torrent
//|     "creation date"sv, // .torrent
//|     "creator"sv, // rpc
//|     "cumulative-stats"sv, // rpc
//|     "cumulative_stats"sv, // rpc
//|     "current-stats"sv, // rpc
//|     "current_stats"sv, // rpc
//|     "data"sv, // json-rpc, rpc
//|     "dateCreated"sv, // rpc
//|     "date_created"sv, // rpc
//|     "default-trackers"sv, // daemon, rpc, tr_session::Settings
//|     "default_trackers"sv, // daemon, rpc, tr_session::Settings
//|     "delete-local-data"sv, // rpc
//|     "delete_local_data"sv, // rpc
//|     "desiredAvailable"sv, // rpc
//|     "desired_available"sv, // rpc
//|     "destination"sv, // .resume
//|     "details-window-height"sv, // gtk app
//|     "details-window-width"sv, // gtk app
//|     "details_window_height"sv, // gtk app
//|     "details_window_width"sv, // gtk app
//|     "dht-enabled"sv, // daemon, rpc, tr_session::Settings
//|     "dht_enabled"sv, // daemon, rpc, tr_session::Settings
//|     "dnd"sv, // .resume
//|     "done-date"sv, // .resume
//|     "doneDate"sv, // rpc
//|     "done_date"sv, // .resume, rpc
//|     "download-dir"sv, // daemon, gtk app, tr_session::Settings
//|     "download-dir-free-space"sv, // rpc
//|     "download-queue-enabled"sv, // rpc, tr_session::Settings
//|     "download-queue-size"sv, // rpc, tr_session::Settings
//|     "downloadCount"sv, // rpc
//|     "downloadDir"sv, // rpc
//|     "downloadLimit"sv, // rpc
//|     "downloadLimited"sv, // rpc
//|     "downloadSpeed"sv, // rpc
//|     "download_count"sv, // rpc
//|     "download_dir"sv, // daemon, gtk app, rpc, tr_session::Settings
//|     "download_dir_free_space"sv, // rpc
//|     "download_limit"sv, // rpc
//|     "download_limited"sv, // rpc
//|     "download_queue_enabled"sv, // rpc, tr_session::Settings
//|     "download_queue_size"sv, // rpc, tr_session::Settings
//|     "download_speed"sv, // rpc
//|     "downloaded"sv, // BEP0048; .resume, BT protocol
//|     "downloaded-bytes"sv, // stats.json
//|     "downloadedBytes"sv, // rpc
//|     "downloadedEver"sv, // rpc
//|     "downloaded_bytes"sv, // rpc, stats.json
//|     "downloaded_ever"sv, // rpc
//|     "downloader_count"sv, // rpc
//|     "downloading-time-seconds"sv, // .resume
//|     "downloading_time_seconds"sv, // .resume
//|     "dropped"sv, // BEP0011; BT protocol
//|     "dropped6"sv, // BEP0011; BT protocol
//|     "e"sv, // BT protocol
//|     "editDate"sv, // rpc
//|     "edit_date"sv, // rpc
//|     "encoding"sv, // .torrent
//|     "encryption"sv, // daemon, rpc, tr_session::Settings
//|     "end_piece"sv, // rpc
//|     "error"sv, // rpc
//|     "errorString"sv, // rpc
//|     "error_string"sv, // rpc
//|     "eta"sv, // rpc
//|     "etaIdle"sv, // rpc
//|     "eta_idle"sv, // rpc
//|     "fields"sv, // rpc
//|     "file-count"sv, // rpc
//|     "fileStats"sv, // rpc
//|     "file_count"sv, // rpc
//|     "file_stats"sv, // rpc
//|     "filename"sv, // rpc
//|     "files"sv, // .resume, .torrent, rpc
//|     "files-added"sv, // stats.json
//|     "files-unwanted"sv, // rpc
//|     "files-wanted"sv, // rpc
//|     "filesAdded"sv, // rpc
//|     "files_added"sv, // rpc, stats.json
//|     "files_unwanted"sv, // rpc
//|     "files_wanted"sv, // rpc
//|     "filter-mode"sv, // qt app
//|     "filter-text"sv, // qt app
//|     "filter-trackers"sv, // qt app
//|     "filter_mode"sv, // qt app
//|     "filter_text"sv, // qt app
//|     "filter_trackers"sv, // qt app
//|     "flagStr"sv, // rpc
//|     "flag_str"sv, // rpc
//|     "flags"sv, // .resume
//|     "format"sv, // rpc
//|     "free-space"sv, // rpc
//|     "free_space"sv, // rpc
//|     "fromCache"sv, // rpc
//|     "fromDht"sv, // rpc
//|     "fromIncoming"sv, // rpc
//|     "fromLpd"sv, // rpc
//|     "fromLtep"sv, // rpc
//|     "fromPex"sv, // rpc
//|     "fromTracker"sv, // rpc
//|     "from_cache"sv, // rpc
//|     "from_dht"sv, // rpc
//|     "from_incoming"sv, // rpc
//|     "from_lpd"sv, // rpc
//|     "from_ltep"sv, // rpc
//|     "from_pex"sv, // rpc
//|     "from_tracker"sv, // rpc
//|     "group"sv, // .resume, rpc
//|     "group-get"sv, // rpc
//|     "group-set"sv, // rpc
//|     "group_get"sv, // rpc
//|     "group_set"sv, // rpc
//|     "hasAnnounced"sv, // rpc
//|     "hasScraped"sv, // rpc
//|     "has_announced"sv, // rpc
//|     "has_scraped"sv, // rpc
//|     "hashString"sv, // rpc
//|     "hash_string"sv, // rpc
//|     "haveUnchecked"sv, // rpc
//|     "haveValid"sv, // rpc
//|     "have_unchecked"sv, // rpc
//|     "have_valid"sv, // rpc
//|     "honorsSessionLimits"sv, // rpc
//|     "honors_session_limits"sv, // rpc
//|     "host"sv, // rpc
//|     "id"sv, // dht.dat, rpc
//|     "id_timestamp"sv, // dht.dat
//|     "idle-limit"sv, // .resume
//|     "idle-mode"sv, // .resume
//|     "idle-seeding-limit"sv, // rpc, tr_session::Settings
//|     "idle-seeding-limit-enabled"sv, // rpc, tr_session::Settings
//|     "idle_limit"sv, // .resume
//|     "idle_mode"sv, // .resume
//|     "idle_seeding_limit"sv, // rpc, tr_session::Settings
//|     "idle_seeding_limit_enabled"sv, // rpc, tr_session::Settings
//|     "ids"sv, // rpc
//|     "incomplete"sv, // BEP0048; BT protocol
//|     "incomplete-dir"sv, // .resume, daemon, gtk app, rpc, tr_session::Settings
//|     "incomplete-dir-enabled"sv, // daemon, rpc, tr_session::Settings
//|     "incomplete_dir"sv, // .resume, daemon, gtk app, rpc, tr_session::Settings
//|     "incomplete_dir_enabled"sv, // daemon, rpc, tr_session::Settings
//|     "info"sv, // .torrent
//|     "inhibit-desktop-hibernation"sv, // gtk app, qt app
//|     "inhibit_desktop_hibernation"sv, // gtk app, qt app
//|     "ip_protocol"sv, // rpc
//|     "ipv4"sv, // BEP0010; BT protocol, rpc
//|     "ipv6"sv, // BEP0010; BT protocol, rpc
//|     "isBackup"sv, // rpc
//|     "isDownloadingFrom"sv, // rpc
//|     "isEncrypted"sv, // rpc
//|     "isFinished"sv, // rpc
//|     "isIncoming"sv, // rpc
//|     "isPrivate"sv, // rpc
//|     "isStalled"sv, // rpc
//|     "isUTP"sv, // rpc
//|     "isUploadingTo"sv, // rpc
//|     "is_backup"sv, // rpc
//|     "is_downloading_from"sv, // rpc
//|     "is_encrypted"sv, // rpc
//|     "is_finished"sv, // rpc
//|     "is_incoming"sv, // rpc
//|     "is_private"sv, // rpc
//|     "is_stalled"sv, // rpc
//|     "is_uploading_to"sv, // rpc
//|     "is_utp"sv, // rpc
//|     "jsonrpc"sv, // json-rpc
//|     "labels"sv, // .resume, rpc
//|     "lastAnnouncePeerCount"sv, // rpc
//|     "lastAnnounceResult"sv, // rpc
//|     "lastAnnounceStartTime"sv, // rpc
//|     "lastAnnounceSucceeded"sv, // rpc
//|     "lastAnnounceTime"sv, // rpc
//|     "lastAnnounceTimedOut"sv, // rpc
//|     "lastScrapeResult"sv, // rpc
//|     "lastScrapeStartTime"sv, // rpc
//|     "lastScrapeSucceeded"sv, // rpc
//|     "lastScrapeTime"sv, // rpc
//|     "lastScrapeTimedOut"sv, // rpc
//|     "last_announce_peer_count"sv, // rpc
//|     "last_announce_result"sv, // rpc
//|     "last_announce_start_time"sv, // rpc
//|     "last_announce_succeeded"sv, // rpc
//|     "last_announce_time"sv, // rpc
//|     "last_announce_timed_out"sv, // rpc
//|     "last_scrape_result"sv, // rpc
//|     "last_scrape_start_time"sv, // rpc
//|     "last_scrape_succeeded"sv, // rpc
//|     "last_scrape_time"sv, // rpc
//|     "last_scrape_timed_out"sv, // rpc
//|     "leecherCount"sv, // rpc
//|     "leecher_count"sv, // rpc
//|     "leftUntilDone"sv, // rpc
//|     "left_until_done"sv, // rpc
//|     "length"sv, // .torrent, rpc
//|     "location"sv, // rpc
//|     "lpd-enabled"sv, // daemon, rpc, tr_session::Settings
//|     "lpd_enabled"sv, // daemon, rpc, tr_session::Settings
//|     "m"sv, // BEP0010, BEP0011; BT protocol
//|     "magnetLink"sv, // rpc
//|     "magnet_link"sv, // rpc
//|     "main-window-height"sv, // gtk app, qt app
//|     "main-window-is-maximized"sv, // gtk app
//|     "main-window-layout-order"sv, // qt app
//|     "main-window-width"sv, // gtk app, qt app
//|     "main-window-x"sv, // gtk app, qt app
//|     "main-window-y"sv, // gtk app, qt app
//|     "main_window_height"sv, // gtk app, qt app
//|     "main_window_is_maximized"sv, // gtk app
//|     "main_window_layout_order"sv, // qt app
//|     "main_window_width"sv, // gtk app, qt app
//|     "main_window_x"sv, // gtk app, qt app
//|     "main_window_y"sv, // gtk app, qt app
//|     "manualAnnounceTime"sv, // rpc
//|     "manual_announce_time"sv, // rpc
//|     "max-peers"sv, // .resume
//|     "maxConnectedPeers"sv, // rpc
//|     "max_connected_peers"sv, // rpc
//|     "max_peers"sv, // .resume
//|     "memory-bytes"sv, // rpc
//|     "memory-units"sv, // rpc
//|     "memory_bytes"sv, // rpc
//|     "memory_units"sv, // rpc
//|     "message"sv, // json-rpc, rpc
//|     "message-level"sv, // daemon, gtk app, tr_session::Settings
//|     "message_level"sv, // daemon, gtk app, tr_session::Settings
//|     "metadataPercentComplete"sv, // rpc
//|     "metadata_percent_complete"sv, // rpc
//|     "metadata_size"sv, // BEP0009; BT protocol
//|     "metainfo"sv, // rpc
//|     "method"sv, // json-rpc
//|     "move"sv, // rpc
//|     "msg_type"sv, // BT protocol
//|     "mtimes"sv, // .resume
//|     "name"sv, // .resume, .torrent, rpc
//|     "nextAnnounceTime"sv, // rpc
//|     "nextScrapeTime"sv, // rpc
//|     "next_announce_time"sv, // rpc
//|     "next_scrape_time"sv, // rpc
//|     "nodes"sv, // dht.dat
//|     "nodes6"sv, // dht.dat
//|     "open-dialog-dir"sv, // gtk app, qt app
//|     "open_dialog_dir"sv, // gtk app, qt app
//|     "p"sv, // BEP0010; BT protocol
//|     "params"sv, // json-rpc
//|     "path"sv, // .torrent, rpc
//|     "paused"sv, // .resume, rpc
//|     "pausedTorrentCount"sv, // rpc
//|     "paused_torrent_count"sv, // rpc
//|     "peer-congestion-algorithm"sv, // tr_session::Settings
//|     "peer-limit"sv, // rpc
//|     "peer-limit-global"sv, // daemon, rpc, tr_session::Settings
//|     "peer-limit-per-torrent"sv, // daemon, gtk app, rpc, tr_session::Settings
//|     "peer-port"sv, // daemon, gtk app, rpc, tr_session::Settings
//|     "peer-port-random-high"sv, // tr_session::Settings
//|     "peer-port-random-low"sv, // tr_session::Settings
//|     "peer-port-random-on-start"sv, // rpc, tr_session::Settings
//|     "peer-socket-tos"sv, // tr_session::Settings
//|     "peerIsChoked"sv, // rpc
//|     "peerIsInterested"sv, // rpc
//|     "peer_congestion_algorithm"sv, // tr_session::Settings
//|     "peer_id"sv, // rpc
//|     "peer_is_choked"sv, // rpc
//|     "peer_is_interested"sv, // rpc
//|     "peer_limit"sv, // rpc
//|     "peer_limit_global"sv, // daemon, rpc, tr_session::Settings
//|     "peer_limit_per_torrent"sv, // daemon, gtk app, rpc, tr_session::Settings
//|     "peer_port"sv, // daemon, gtk app, rpc, tr_session::Settings
//|     "peer_port_random_high"sv, // tr_session::Settings
//|     "peer_port_random_low"sv, // tr_session::Settings
//|     "peer_port_random_on_start"sv, // rpc, tr_session::Settings
//|     "peer_socket_diffserv"sv, // tr_session::Settings
//|     "peers"sv, // rpc
//|     "peers2"sv, // .resume
//|     "peers2-6"sv, // .resume
//|     "peers2_6"sv, // .resume
//|     "peersConnected"sv, // rpc
//|     "peersFrom"sv, // rpc
//|     "peersGettingFromUs"sv, // rpc
//|     "peersSendingToUs"sv, // rpc
//|     "peers_connected"sv, // rpc
//|     "peers_from"sv, // rpc
//|     "peers_getting_from_us"sv, // rpc
//|     "peers_sending_to_us"sv, // rpc
//|     "percentComplete"sv, // rpc
//|     "percentDone"sv, // rpc
//|     "percent_complete"sv, // rpc
//|     "percent_done"sv, // rpc
//|     "pex-enabled"sv, // rpc, tr_session::Settings
//|     "pex_enabled"sv, // rpc, tr_session::Settings
//|     "pidfile"sv, // daemon
//|     "piece"sv, // BT protocol
//|     "piece length"sv, // .torrent
//|     "pieceCount"sv, // rpc
//|     "pieceSize"sv, // rpc
//|     "piece_count"sv, // rpc
//|     "piece_size"sv, // rpc
//|     "pieces"sv, // .resume, .torrent, rpc
//|     "port"sv, // rpc
//|     "port-forwarding-enabled"sv, // daemon, rpc, tr_session::Settings
//|     "port-is-open"sv, // rpc
//|     "port-test"sv, // rpc
//|     "port_forwarding_enabled"sv, // daemon, rpc, tr_session::Settings
//|     "port_is_open"sv, // rpc
//|     "port_test"sv, // rpc
//|     "preallocation"sv, // tr_session::Settings
//|     "preferred_transports"sv, // rpc, tr_session::Settings
//|     "primary-mime-type"sv, // rpc
//|     "primary_mime_type"sv, // rpc
//|     "priorities"sv, // rpc
//|     "priority"sv, // .resume, rpc
//|     "priority-high"sv, // rpc
//|     "priority-low"sv, // rpc
//|     "priority-normal"sv, // rpc
//|     "priority_high"sv, // rpc
//|     "priority_low"sv, // rpc
//|     "priority_normal"sv, // rpc
//|     "private"sv, // .torrent
//|     "progress"sv, // .resume, rpc
//|     "prompt-before-exit"sv, // qt app
//|     "prompt_before_exit"sv, // qt app
//|     "proxy_url"sv, // tr_session::Settings
//|     "queue-move-bottom"sv, // rpc
//|     "queue-move-down"sv, // rpc
//|     "queue-move-top"sv, // rpc
//|     "queue-move-up"sv, // rpc
//|     "queue-stalled-enabled"sv, // rpc, tr_session::Settings
//|     "queue-stalled-minutes"sv, // rpc, tr_session::Settings
//|     "queuePosition"sv, // rpc
//|     "queue_move_bottom"sv, // rpc
//|     "queue_move_down"sv, // rpc
//|     "queue_move_top"sv, // rpc
//|     "queue_move_up"sv, // rpc
//|     "queue_position"sv, // rpc
//|     "queue_stalled_enabled"sv, // rpc, tr_session::Settings
//|     "queue_stalled_minutes"sv, // rpc, tr_session::Settings
//|     "rateDownload"sv, // rpc
//|     "rateToClient"sv, // rpc
//|     "rateToPeer"sv, // rpc
//|     "rateUpload"sv, // rpc
//|     "rate_download"sv, // rpc
//|     "rate_to_client"sv, // rpc
//|     "rate_to_peer"sv, // rpc
//|     "rate_upload"sv, // rpc
//|     "ratio-limit"sv, // .resume, daemon, gtk app, tr_session::Settings
//|     "ratio-limit-enabled"sv, // daemon, tr_session::Settings
//|     "ratio-mode"sv, // .resume
//|     "ratio_limit"sv, // .resume, daemon, gtk app, tr_session::Settings
//|     "ratio_limit_enabled"sv, // daemon, tr_session::Settings
//|     "ratio_mode"sv, // .resume
//|     "read-clipboard"sv, // qt app
//|     "read_clipboard"sv, // qt app
//|     "recently-active"sv, // rpc
//|     "recently_active"sv, // rpc
//|     "recheckProgress"sv, // rpc
//|     "recheck_progress"sv, // rpc
//|     "remote-session-enabled"sv, // qt app
//|     "remote-session-host"sv, // qt app
//|     "remote-session-https"sv, // qt app
//|     "remote-session-password"sv, // qt app
//|     "remote-session-port"sv, // qt app
//|     "remote-session-requres-authentication"sv, // SIC: misspelled prior to 4.1.0-beta.4; qt app
//|     "remote-session-username"sv, // qt app
//|     "remote_session_enabled"sv, // qt app
//|     "remote_session_host"sv, // qt app
//|     "remote_session_https"sv, // qt app
//|     "remote_session_password"sv, // qt app
//|     "remote_session_port"sv, // qt app
//|     "remote_session_requires_authentication"sv, // qt app
//|     "remote_session_url_base_path"sv, // qt app
//|     "remote_session_username"sv, // qt app
//|     "removed"sv, // rpc
//|     "rename-partial-files"sv, // rpc, tr_session::Settings
//|     "rename_partial_files"sv, // rpc, tr_session::Settings
//|     "reqq"sv, // BEP0010; BT protocol, rpc, tr_session::Settings
//|     "result"sv, // rpc
//|     "rpc-authentication-required"sv, // daemon, rpc server settings
//|     "rpc-bind-address"sv, // daemon, rpc server settings
//|     "rpc-enabled"sv, // daemon, rpc server settings
//|     "rpc-host-whitelist"sv, // rpc, rpc server settings
//|     "rpc-host-whitelist-enabled"sv, // rpc, rpc server settings
//|     "rpc-password"sv, // daemon, rpc server settings
//|     "rpc-port"sv, // daemon, gtk app, rpc server settings
//|     "rpc-socket-mode"sv, // rpc server settings
//|     "rpc-url"sv, // rpc server settings
//|     "rpc-username"sv, // daemon, rpc server settings
//|     "rpc-version"sv, // rpc
//|     "rpc-version-minimum"sv, // rpc
//|     "rpc-version-semver"sv, // rpc
//|     "rpc-whitelist"sv, // daemon, gtk app, rpc server settings
//|     "rpc-whitelist-enabled"sv, // daemon, rpc server settings
//|     "rpc_authentication_required"sv, // daemon, rpc server settings
//|     "rpc_bind_address"sv, // daemon, rpc server settings
//|     "rpc_enabled"sv, // daemon, rpc server settings
//|     "rpc_host_whitelist"sv, // rpc, rpc server settings
//|     "rpc_host_whitelist_enabled"sv, // rpc, rpc server settings
//|     "rpc_password"sv, // daemon, rpc server settings
//|     "rpc_port"sv, // daemon, gtk app, rpc server settings
//|     "rpc_socket_mode"sv, // rpc server settings
//|     "rpc_url"sv, // rpc server settings
//|     "rpc_username"sv, // daemon, rpc server settings
//|     "rpc_version"sv, // rpc
//|     "rpc_version_minimum"sv, // rpc
//|     "rpc_version_semver"sv, // rpc
//|     "rpc_whitelist"sv, // daemon, gtk app, rpc server settings
//|     "rpc_whitelist_enabled"sv, // daemon, rpc server settings
//|     "scrape"sv, // rpc
//|     "scrape-paused-torrents-enabled"sv, // tr_session::Settings
//|     "scrapeState"sv, // rpc
//|     "scrape_paused_torrents_enabled"sv, // tr_session::Settings
//|     "scrape_state"sv, // rpc
//|     "script-torrent-added-enabled"sv, // rpc, tr_session::Settings
//|     "script-torrent-added-filename"sv, // rpc, tr_session::Settings
//|     "script-torrent-done-enabled"sv, // rpc, tr_session::Settings
//|     "script-torrent-done-filename"sv, // rpc, tr_session::Settings
//|     "script-torrent-done-seeding-enabled"sv, // rpc, tr_session::Settings
//|     "script-torrent-done-seeding-filename"sv, // rpc, tr_session::Settings
//|     "script_torrent_added_enabled"sv, // rpc, tr_session::Settings
//|     "script_torrent_added_filename"sv, // rpc, tr_session::Settings
//|     "script_torrent_done_enabled"sv, // rpc, tr_session::Settings
//|     "script_torrent_done_filename"sv, // rpc, tr_session::Settings
//|     "script_torrent_done_seeding_enabled"sv, // rpc, tr_session::Settings
//|     "script_torrent_done_seeding_filename"sv, // rpc, tr_session::Settings
//|     "seconds-active"sv, // stats.json
//|     "secondsActive"sv, // rpc
//|     "secondsDownloading"sv, // rpc
//|     "secondsSeeding"sv, // rpc
//|     "seconds_active"sv, // rpc, stats.json
//|     "seconds_downloading"sv, // rpc
//|     "seconds_seeding"sv, // rpc
//|     "seed-queue-enabled"sv, // rpc, tr_session::Settings
//|     "seed-queue-size"sv, // rpc, tr_session::Settings
//|     "seedIdleLimit"sv, // rpc
//|     "seedIdleMode"sv, // rpc
//|     "seedRatioLimit"sv, // rpc
//|     "seedRatioLimited"sv, // rpc
//|     "seedRatioMode"sv, // rpc
//|     "seed_idle_limit"sv, // rpc
//|     "seed_idle_mode"sv, // rpc
//|     "seed_queue_enabled"sv, // rpc, tr_session::Settings
//|     "seed_queue_size"sv, // rpc, tr_session::Settings
//|     "seed_ratio_limit"sv, // rpc
//|     "seed_ratio_limited"sv, // rpc
//|     "seed_ratio_mode"sv, // rpc
//|     "seederCount"sv, // rpc
//|     "seeder_count"sv, // rpc
//|     "seeding-time-seconds"sv, // .resume
//|     "seeding_time_seconds"sv, // .resume
//|     "sequential_download"sv, // .resume, daemon, rpc, tr_session::Settings
//|     "sequential_download_from_piece"sv, // .resume, rpc
//|     "session-close"sv, // rpc
//|     "session-count"sv, // stats.json
//|     "session-get"sv, // rpc
//|     "session-id"sv, // rpc
//|     "session-set"sv, // rpc
//|     "session-stats"sv, // rpc
//|     "sessionCount"sv, // rpc
//|     "session_close"sv, // rpc
//|     "session_count"sv, // rpc, stats.json
//|     "session_get"sv, // rpc
//|     "session_id"sv, // rpc
//|     "session_set"sv, // rpc
//|     "session_stats"sv, // rpc
//|     "show-backup-trackers"sv, // gtk app, qt app
//|     "show-extra-peer-details"sv, // gtk app
//|     "show-filterbar"sv, // gtk app, qt app
//|     "show-notification-area-icon"sv, // gtk app, qt app
//|     "show-options-window"sv, // gtk app, qt app
//|     "show-statusbar"sv, // gtk app, qt app
//|     "show-toolbar"sv, // gtk app, qt app
//|     "show-tracker-scrapes"sv, // gtk app, qt app
//|     "show_backup_trackers"sv, // gtk app, qt app
//|     "show_extra_peer_details"sv, // gtk app
//|     "show_filterbar"sv, // gtk app, qt app
//|     "show_notification_area_icon"sv, // gtk app, qt app
//|     "show_options_window"sv, // gtk app, qt app
//|     "show_statusbar"sv, // gtk app, qt app
//|     "show_toolbar"sv, // gtk app, qt app
//|     "show_tracker_scrapes"sv, // gtk app, qt app
//|     "sitename"sv, // rpc
//|     "size-bytes"sv, // rpc
//|     "size-units"sv, // rpc
//|     "sizeWhenDone"sv, // rpc
//|     "size_bytes"sv, // rpc
//|     "size_units"sv, // rpc
//|     "size_when_done"sv, // rpc
//|     "sleep-per-seconds-during-verify"sv, // tr_session::Settings
//|     "sleep_per_seconds_during_verify"sv, // tr_session::Settings
//|     "socket_address"sv, // .resume
//|     "sort-mode"sv, // gtk app, qt app
//|     "sort-reversed"sv, // gtk app, qt app
//|     "sort_mode"sv, // gtk app, qt app
//|     "sort_reversed"sv, // gtk app, qt app
//|     "source"sv, // .torrent
//|     "speed"sv, // .resume
//|     "speed-Bps"sv, // .resume
//|     "speed-bytes"sv, // rpc
//|     "speed-limit-down"sv, // .resume, gtk app, rpc, tr_session::Settings
//|     "speed-limit-down-enabled"sv, // rpc, tr_session::Settings
//|     "speed-limit-up"sv, // .resume, gtk app, rpc, tr_session::Settings
//|     "speed-limit-up-enabled"sv, // rpc, tr_session::Settings
//|     "speed-units"sv, // rpc
//|     "speed_Bps"sv, // .resume
//|     "speed_bytes"sv, // rpc
//|     "speed_limit_down"sv, // .resume, gtk app, rpc, tr_session::Settings
//|     "speed_limit_down_enabled"sv, // rpc, tr_session::Settings
//|     "speed_limit_up"sv, // .resume, gtk app, rpc, tr_session::Settings
//|     "speed_limit_up_enabled"sv, // rpc, tr_session::Settings
//|     "speed_units"sv, // rpc
//|     "start-added-torrents"sv, // gtk app, rpc, tr_session::Settings
//|     "start-minimized"sv, // qt app
//|     "startDate"sv, // rpc
//|     "start_added_torrents"sv, // gtk app, rpc, tr_session::Settings
//|     "start_date"sv, // rpc
//|     "start_minimized"sv, // qt app
//|     "start_paused"sv, // daemon
//|     "status"sv, // rpc
//|     "statusbar-stats"sv, // gtk app, qt app
//|     "statusbar_stats"sv, // gtk app, qt app
//|     "tag"sv, // rpc
//|     "tcp-enabled"sv, // rpc, tr_session::Settings
//|     "tcp_enabled"sv, // rpc, tr_session::Settings
//|     "tier"sv, // rpc
//|     "time-checked"sv, // .resume
//|     "time_checked"sv, // .resume
//|     "torrent-add"sv, // rpc
//|     "torrent-added"sv, // rpc
//|     "torrent-added-notification-enabled"sv, // gtk app, qt app
//|     "torrent-added-verify-mode"sv, // tr_session::Settings
//|     "torrent-complete-notification-enabled"sv, // gtk app, qt app
//|     "torrent-complete-sound-command"sv, // gtk app, qt app
//|     "torrent-complete-sound-enabled"sv, // gtk app, qt app
//|     "torrent-duplicate"sv, // rpc
//|     "torrent-get"sv, // rpc
//|     "torrent-reannounce"sv, // rpc
//|     "torrent-remove"sv, // rpc
//|     "torrent-rename-path"sv, // rpc
//|     "torrent-set"sv, // rpc
//|     "torrent-set-location"sv, // rpc
//|     "torrent-start"sv, // rpc
//|     "torrent-start-now"sv, // rpc
//|     "torrent-stop"sv, // rpc
//|     "torrent-verify"sv, // rpc
//|     "torrentCount"sv, // rpc
//|     "torrentFile"sv, // rpc
//|     "torrent_add"sv, // rpc
//|     "torrent_added"sv, // rpc
//|     "torrent_added_notification_enabled"sv, // gtk app, qt app
//|     "torrent_added_verify_mode"sv, // tr_session::Settings
//|     "torrent_complete_notification_enabled"sv, // gtk app, qt app
//|     "torrent_complete_sound_command"sv, // gtk app, qt app
//|     "torrent_complete_sound_enabled"sv, // gtk app, qt app
//|     "torrent_complete_verify_enabled"sv, // tr_session::Settings
//|     "torrent_count"sv, // rpc
//|     "torrent_duplicate"sv, // rpc
//|     "torrent_file"sv, // rpc
//|     "torrent_get"sv, // rpc
//|     "torrent_reannounce"sv, // rpc
//|     "torrent_remove"sv, // rpc
//|     "torrent_rename_path"sv, // rpc
//|     "torrent_set"sv, // rpc
//|     "torrent_set_location"sv, // rpc
//|     "torrent_start"sv, // rpc
//|     "torrent_start_now"sv, // rpc
//|     "torrent_stop"sv, // rpc
//|     "torrent_verify"sv, // rpc
//|     "torrents"sv, // rpc
//|     "totalSize"sv, // rpc
//|     "total_size"sv, // BT protocol, rpc
//|     "trackerAdd"sv, // rpc
//|     "trackerList"sv, // rpc
//|     "trackerRemove"sv, // rpc
//|     "trackerReplace"sv, // rpc
//|     "trackerStats"sv, // rpc
//|     "tracker_add"sv, // rpc
//|     "tracker_list"sv, // rpc
//|     "tracker_remove"sv, // rpc
//|     "tracker_replace"sv, // rpc
//|     "tracker_stats"sv, // rpc
//|     "trackers"sv, // rpc
//|     "trash-can-enabled"sv, // gtk app
//|     "trash-original-torrent-files"sv, // gtk app, rpc, tr_session::Settings
//|     "trash_can_enabled"sv, // gtk app
//|     "trash_original_torrent_files"sv, // gtk app, rpc, tr_session::Settings
//|     "umask"sv, // tr_session::Settings
//|     "units"sv, // rpc
//|     "upload-slots-per-torrent"sv, // tr_session::Settings
//|     "uploadLimit"sv, // rpc
//|     "uploadLimited"sv, // rpc
//|     "uploadRatio"sv, // rpc
//|     "uploadSpeed"sv, // rpc
//|     "upload_limit"sv, // rpc
//|     "upload_limited"sv, // rpc
//|     "upload_only"sv, // BEP0021; BT protocol
//|     "upload_ratio"sv, // rpc
//|     "upload_slots_per_torrent"sv, // tr_session::Settings
//|     "upload_speed"sv, // rpc
//|     "uploaded"sv, // .resume
//|     "uploaded-bytes"sv, // stats.json
//|     "uploadedBytes"sv, // rpc
//|     "uploadedEver"sv, // rpc
//|     "uploaded_bytes"sv, // rpc, stats.json
//|     "uploaded_ever"sv, // rpc
//|     "url-list"sv, // .torrent
//|     "use-global-speed-limit"sv, // .resume
//|     "use-speed-limit"sv, // .resume
//|     "use_global_speed_limit"sv, // .resume
//|     "use_speed_limit"sv, // .resume
//|     "ut_holepunch"sv, // BT protocol
//|     "ut_metadata"sv, // BEP0011; BT protocol
//|     "ut_pex"sv, // BEP0010, BEP0011; BT protocol
//|     "utp-enabled"sv, // daemon, rpc, tr_session::Settings
//|     "utp_enabled"sv, // daemon, rpc, tr_session::Settings
//|     "v"sv, // BEP0010; BT protocol
//|     "version"sv, // rpc
//|     "wanted"sv, // rpc
//|     "watch-dir"sv, // daemon, gtk app, qt app
//|     "watch-dir-enabled"sv, // daemon, gtk app, qt app
//|     "watch-dir-force-generic"sv, // daemon
//|     "watch_dir"sv, // daemon, gtk app, qt app
//|     "watch_dir_enabled"sv, // daemon, gtk app, qt app
//|     "watch_dir_force_generic"sv, // daemon
//|     "webseeds"sv, // rpc
//|     "webseedsSendingToUs"sv, // rpc
//|     "webseeds_sending_to_us"sv, // rpc
//|     "yourip"sv, // BEP0010; BT protocol
//| };
// [deviation: quark.002] c"..." literals: every static quark string is NUL-terminated (INTERNED-B11)
const MyStatic: [&CStr; TR_N_KEYS as usize] = [
    c"",
    c"activeTorrentCount",
    c"active_torrent_count",
    c"activity-date",
    c"activityDate",
    c"activity_date",
    c"added",
    c"added-date",
    c"added.f",
    c"added6",
    c"added6.f",
    c"addedDate",
    c"added_date",
    c"address",
    c"alt-speed-down",
    c"alt-speed-enabled",
    c"alt-speed-time-begin",
    c"alt-speed-time-day",
    c"alt-speed-time-enabled",
    c"alt-speed-time-end",
    c"alt-speed-up",
    c"alt_speed_down",
    c"alt_speed_enabled",
    c"alt_speed_time_begin",
    c"alt_speed_time_day",
    c"alt_speed_time_enabled",
    c"alt_speed_time_end",
    c"alt_speed_up",
    c"announce",
    c"announce-ip",
    c"announce-ip-enabled",
    c"announce-list",
    c"announceState",
    c"announce_ip",
    c"announce_ip_enabled",
    c"announce_state",
    c"anti-brute-force-enabled",
    c"anti-brute-force-threshold",
    c"anti_brute_force_enabled",
    c"anti_brute_force_threshold",
    c"arguments",
    c"availability",
    c"bandwidth-priority",
    c"bandwidthPriority",
    c"bandwidth_priority",
    c"begin_piece",
    c"bind-address-ipv4",
    c"bind-address-ipv6",
    c"bind_address_ipv4",
    c"bind_address_ipv6",
    c"bitfield",
    c"blocklist-date",
    c"blocklist-enabled",
    c"blocklist-size",
    c"blocklist-update",
    c"blocklist-updates-enabled",
    c"blocklist-url",
    c"blocklist_date",
    c"blocklist_enabled",
    c"blocklist_size",
    c"blocklist_update",
    c"blocklist_updates_enabled",
    c"blocklist_url",
    c"blocks",
    c"bytesCompleted",
    c"bytes_completed",
    c"bytes_to_client",
    c"bytes_to_peer",
    c"cache-size-mb",
    c"cache_size_mib",
    c"clientIsChoked",
    c"clientIsInterested",
    c"clientName",
    c"client_is_choked",
    c"client_is_interested",
    c"client_name",
    c"code",
    c"comment",
    c"compact-view",
    c"compact_view",
    c"complete",
    c"config-dir",
    c"config_dir",
    c"cookies",
    c"corrupt",
    c"corruptEver",
    c"corrupt_ever",
    c"created by",
    c"creation date",
    c"creator",
    c"cumulative-stats",
    c"cumulative_stats",
    c"current-stats",
    c"current_stats",
    c"data",
    c"dateCreated",
    c"date_created",
    c"default-trackers",
    c"default_trackers",
    c"delete-local-data",
    c"delete_local_data",
    c"desiredAvailable",
    c"desired_available",
    c"destination",
    c"details-window-height",
    c"details-window-width",
    c"details_window_height",
    c"details_window_width",
    c"dht-enabled",
    c"dht_enabled",
    c"dnd",
    c"done-date",
    c"doneDate",
    c"done_date",
    c"download-dir",
    c"download-dir-free-space",
    c"download-queue-enabled",
    c"download-queue-size",
    c"downloadCount",
    c"downloadDir",
    c"downloadLimit",
    c"downloadLimited",
    c"downloadSpeed",
    c"download_count",
    c"download_dir",
    c"download_dir_free_space",
    c"download_limit",
    c"download_limited",
    c"download_queue_enabled",
    c"download_queue_size",
    c"download_speed",
    c"downloaded",
    c"downloaded-bytes",
    c"downloadedBytes",
    c"downloadedEver",
    c"downloaded_bytes",
    c"downloaded_ever",
    c"downloader_count",
    c"downloading-time-seconds",
    c"downloading_time_seconds",
    c"dropped",
    c"dropped6",
    c"e",
    c"editDate",
    c"edit_date",
    c"encoding",
    c"encryption",
    c"end_piece",
    c"error",
    c"errorString",
    c"error_string",
    c"eta",
    c"etaIdle",
    c"eta_idle",
    c"fields",
    c"file-count",
    c"fileStats",
    c"file_count",
    c"file_stats",
    c"filename",
    c"files",
    c"files-added",
    c"files-unwanted",
    c"files-wanted",
    c"filesAdded",
    c"files_added",
    c"files_unwanted",
    c"files_wanted",
    c"filter-mode",
    c"filter-text",
    c"filter-trackers",
    c"filter_mode",
    c"filter_text",
    c"filter_trackers",
    c"flagStr",
    c"flag_str",
    c"flags",
    c"format",
    c"free-space",
    c"free_space",
    c"fromCache",
    c"fromDht",
    c"fromIncoming",
    c"fromLpd",
    c"fromLtep",
    c"fromPex",
    c"fromTracker",
    c"from_cache",
    c"from_dht",
    c"from_incoming",
    c"from_lpd",
    c"from_ltep",
    c"from_pex",
    c"from_tracker",
    c"group",
    c"group-get",
    c"group-set",
    c"group_get",
    c"group_set",
    c"hasAnnounced",
    c"hasScraped",
    c"has_announced",
    c"has_scraped",
    c"hashString",
    c"hash_string",
    c"haveUnchecked",
    c"haveValid",
    c"have_unchecked",
    c"have_valid",
    c"honorsSessionLimits",
    c"honors_session_limits",
    c"host",
    c"id",
    c"id_timestamp",
    c"idle-limit",
    c"idle-mode",
    c"idle-seeding-limit",
    c"idle-seeding-limit-enabled",
    c"idle_limit",
    c"idle_mode",
    c"idle_seeding_limit",
    c"idle_seeding_limit_enabled",
    c"ids",
    c"incomplete",
    c"incomplete-dir",
    c"incomplete-dir-enabled",
    c"incomplete_dir",
    c"incomplete_dir_enabled",
    c"info",
    c"inhibit-desktop-hibernation",
    c"inhibit_desktop_hibernation",
    c"ip_protocol",
    c"ipv4",
    c"ipv6",
    c"isBackup",
    c"isDownloadingFrom",
    c"isEncrypted",
    c"isFinished",
    c"isIncoming",
    c"isPrivate",
    c"isStalled",
    c"isUTP",
    c"isUploadingTo",
    c"is_backup",
    c"is_downloading_from",
    c"is_encrypted",
    c"is_finished",
    c"is_incoming",
    c"is_private",
    c"is_stalled",
    c"is_uploading_to",
    c"is_utp",
    c"jsonrpc",
    c"labels",
    c"lastAnnouncePeerCount",
    c"lastAnnounceResult",
    c"lastAnnounceStartTime",
    c"lastAnnounceSucceeded",
    c"lastAnnounceTime",
    c"lastAnnounceTimedOut",
    c"lastScrapeResult",
    c"lastScrapeStartTime",
    c"lastScrapeSucceeded",
    c"lastScrapeTime",
    c"lastScrapeTimedOut",
    c"last_announce_peer_count",
    c"last_announce_result",
    c"last_announce_start_time",
    c"last_announce_succeeded",
    c"last_announce_time",
    c"last_announce_timed_out",
    c"last_scrape_result",
    c"last_scrape_start_time",
    c"last_scrape_succeeded",
    c"last_scrape_time",
    c"last_scrape_timed_out",
    c"leecherCount",
    c"leecher_count",
    c"leftUntilDone",
    c"left_until_done",
    c"length",
    c"location",
    c"lpd-enabled",
    c"lpd_enabled",
    c"m",
    c"magnetLink",
    c"magnet_link",
    c"main-window-height",
    c"main-window-is-maximized",
    c"main-window-layout-order",
    c"main-window-width",
    c"main-window-x",
    c"main-window-y",
    c"main_window_height",
    c"main_window_is_maximized",
    c"main_window_layout_order",
    c"main_window_width",
    c"main_window_x",
    c"main_window_y",
    c"manualAnnounceTime",
    c"manual_announce_time",
    c"max-peers",
    c"maxConnectedPeers",
    c"max_connected_peers",
    c"max_peers",
    c"memory-bytes",
    c"memory-units",
    c"memory_bytes",
    c"memory_units",
    c"message",
    c"message-level",
    c"message_level",
    c"metadataPercentComplete",
    c"metadata_percent_complete",
    c"metadata_size",
    c"metainfo",
    c"method",
    c"move",
    c"msg_type",
    c"mtimes",
    c"name",
    c"nextAnnounceTime",
    c"nextScrapeTime",
    c"next_announce_time",
    c"next_scrape_time",
    c"nodes",
    c"nodes6",
    c"open-dialog-dir",
    c"open_dialog_dir",
    c"p",
    c"params",
    c"path",
    c"paused",
    c"pausedTorrentCount",
    c"paused_torrent_count",
    c"peer-congestion-algorithm",
    c"peer-limit",
    c"peer-limit-global",
    c"peer-limit-per-torrent",
    c"peer-port",
    c"peer-port-random-high",
    c"peer-port-random-low",
    c"peer-port-random-on-start",
    c"peer-socket-tos",
    c"peerIsChoked",
    c"peerIsInterested",
    c"peer_congestion_algorithm",
    c"peer_id",
    c"peer_is_choked",
    c"peer_is_interested",
    c"peer_limit",
    c"peer_limit_global",
    c"peer_limit_per_torrent",
    c"peer_port",
    c"peer_port_random_high",
    c"peer_port_random_low",
    c"peer_port_random_on_start",
    c"peer_socket_diffserv",
    c"peers",
    c"peers2",
    c"peers2-6",
    c"peers2_6",
    c"peersConnected",
    c"peersFrom",
    c"peersGettingFromUs",
    c"peersSendingToUs",
    c"peers_connected",
    c"peers_from",
    c"peers_getting_from_us",
    c"peers_sending_to_us",
    c"percentComplete",
    c"percentDone",
    c"percent_complete",
    c"percent_done",
    c"pex-enabled",
    c"pex_enabled",
    c"pidfile",
    c"piece",
    c"piece length",
    c"pieceCount",
    c"pieceSize",
    c"piece_count",
    c"piece_size",
    c"pieces",
    c"port",
    c"port-forwarding-enabled",
    c"port-is-open",
    c"port-test",
    c"port_forwarding_enabled",
    c"port_is_open",
    c"port_test",
    c"preallocation",
    c"preferred_transports",
    c"primary-mime-type",
    c"primary_mime_type",
    c"priorities",
    c"priority",
    c"priority-high",
    c"priority-low",
    c"priority-normal",
    c"priority_high",
    c"priority_low",
    c"priority_normal",
    c"private",
    c"progress",
    c"prompt-before-exit",
    c"prompt_before_exit",
    c"proxy_url",
    c"queue-move-bottom",
    c"queue-move-down",
    c"queue-move-top",
    c"queue-move-up",
    c"queue-stalled-enabled",
    c"queue-stalled-minutes",
    c"queuePosition",
    c"queue_move_bottom",
    c"queue_move_down",
    c"queue_move_top",
    c"queue_move_up",
    c"queue_position",
    c"queue_stalled_enabled",
    c"queue_stalled_minutes",
    c"rateDownload",
    c"rateToClient",
    c"rateToPeer",
    c"rateUpload",
    c"rate_download",
    c"rate_to_client",
    c"rate_to_peer",
    c"rate_upload",
    c"ratio-limit",
    c"ratio-limit-enabled",
    c"ratio-mode",
    c"ratio_limit",
    c"ratio_limit_enabled",
    c"ratio_mode",
    c"read-clipboard",
    c"read_clipboard",
    c"recently-active",
    c"recently_active",
    c"recheckProgress",
    c"recheck_progress",
    c"remote-session-enabled",
    c"remote-session-host",
    c"remote-session-https",
    c"remote-session-password",
    c"remote-session-port",
    c"remote-session-requres-authentication",
    c"remote-session-username",
    c"remote_session_enabled",
    c"remote_session_host",
    c"remote_session_https",
    c"remote_session_password",
    c"remote_session_port",
    c"remote_session_requires_authentication",
    c"remote_session_url_base_path",
    c"remote_session_username",
    c"removed",
    c"rename-partial-files",
    c"rename_partial_files",
    c"reqq",
    c"result",
    c"rpc-authentication-required",
    c"rpc-bind-address",
    c"rpc-enabled",
    c"rpc-host-whitelist",
    c"rpc-host-whitelist-enabled",
    c"rpc-password",
    c"rpc-port",
    c"rpc-socket-mode",
    c"rpc-url",
    c"rpc-username",
    c"rpc-version",
    c"rpc-version-minimum",
    c"rpc-version-semver",
    c"rpc-whitelist",
    c"rpc-whitelist-enabled",
    c"rpc_authentication_required",
    c"rpc_bind_address",
    c"rpc_enabled",
    c"rpc_host_whitelist",
    c"rpc_host_whitelist_enabled",
    c"rpc_password",
    c"rpc_port",
    c"rpc_socket_mode",
    c"rpc_url",
    c"rpc_username",
    c"rpc_version",
    c"rpc_version_minimum",
    c"rpc_version_semver",
    c"rpc_whitelist",
    c"rpc_whitelist_enabled",
    c"scrape",
    c"scrape-paused-torrents-enabled",
    c"scrapeState",
    c"scrape_paused_torrents_enabled",
    c"scrape_state",
    c"script-torrent-added-enabled",
    c"script-torrent-added-filename",
    c"script-torrent-done-enabled",
    c"script-torrent-done-filename",
    c"script-torrent-done-seeding-enabled",
    c"script-torrent-done-seeding-filename",
    c"script_torrent_added_enabled",
    c"script_torrent_added_filename",
    c"script_torrent_done_enabled",
    c"script_torrent_done_filename",
    c"script_torrent_done_seeding_enabled",
    c"script_torrent_done_seeding_filename",
    c"seconds-active",
    c"secondsActive",
    c"secondsDownloading",
    c"secondsSeeding",
    c"seconds_active",
    c"seconds_downloading",
    c"seconds_seeding",
    c"seed-queue-enabled",
    c"seed-queue-size",
    c"seedIdleLimit",
    c"seedIdleMode",
    c"seedRatioLimit",
    c"seedRatioLimited",
    c"seedRatioMode",
    c"seed_idle_limit",
    c"seed_idle_mode",
    c"seed_queue_enabled",
    c"seed_queue_size",
    c"seed_ratio_limit",
    c"seed_ratio_limited",
    c"seed_ratio_mode",
    c"seederCount",
    c"seeder_count",
    c"seeding-time-seconds",
    c"seeding_time_seconds",
    c"sequential_download",
    c"sequential_download_from_piece",
    c"session-close",
    c"session-count",
    c"session-get",
    c"session-id",
    c"session-set",
    c"session-stats",
    c"sessionCount",
    c"session_close",
    c"session_count",
    c"session_get",
    c"session_id",
    c"session_set",
    c"session_stats",
    c"show-backup-trackers",
    c"show-extra-peer-details",
    c"show-filterbar",
    c"show-notification-area-icon",
    c"show-options-window",
    c"show-statusbar",
    c"show-toolbar",
    c"show-tracker-scrapes",
    c"show_backup_trackers",
    c"show_extra_peer_details",
    c"show_filterbar",
    c"show_notification_area_icon",
    c"show_options_window",
    c"show_statusbar",
    c"show_toolbar",
    c"show_tracker_scrapes",
    c"sitename",
    c"size-bytes",
    c"size-units",
    c"sizeWhenDone",
    c"size_bytes",
    c"size_units",
    c"size_when_done",
    c"sleep-per-seconds-during-verify",
    c"sleep_per_seconds_during_verify",
    c"socket_address",
    c"sort-mode",
    c"sort-reversed",
    c"sort_mode",
    c"sort_reversed",
    c"source",
    c"speed",
    c"speed-Bps",
    c"speed-bytes",
    c"speed-limit-down",
    c"speed-limit-down-enabled",
    c"speed-limit-up",
    c"speed-limit-up-enabled",
    c"speed-units",
    c"speed_Bps",
    c"speed_bytes",
    c"speed_limit_down",
    c"speed_limit_down_enabled",
    c"speed_limit_up",
    c"speed_limit_up_enabled",
    c"speed_units",
    c"start-added-torrents",
    c"start-minimized",
    c"startDate",
    c"start_added_torrents",
    c"start_date",
    c"start_minimized",
    c"start_paused",
    c"status",
    c"statusbar-stats",
    c"statusbar_stats",
    c"tag",
    c"tcp-enabled",
    c"tcp_enabled",
    c"tier",
    c"time-checked",
    c"time_checked",
    c"torrent-add",
    c"torrent-added",
    c"torrent-added-notification-enabled",
    c"torrent-added-verify-mode",
    c"torrent-complete-notification-enabled",
    c"torrent-complete-sound-command",
    c"torrent-complete-sound-enabled",
    c"torrent-duplicate",
    c"torrent-get",
    c"torrent-reannounce",
    c"torrent-remove",
    c"torrent-rename-path",
    c"torrent-set",
    c"torrent-set-location",
    c"torrent-start",
    c"torrent-start-now",
    c"torrent-stop",
    c"torrent-verify",
    c"torrentCount",
    c"torrentFile",
    c"torrent_add",
    c"torrent_added",
    c"torrent_added_notification_enabled",
    c"torrent_added_verify_mode",
    c"torrent_complete_notification_enabled",
    c"torrent_complete_sound_command",
    c"torrent_complete_sound_enabled",
    c"torrent_complete_verify_enabled",
    c"torrent_count",
    c"torrent_duplicate",
    c"torrent_file",
    c"torrent_get",
    c"torrent_reannounce",
    c"torrent_remove",
    c"torrent_rename_path",
    c"torrent_set",
    c"torrent_set_location",
    c"torrent_start",
    c"torrent_start_now",
    c"torrent_stop",
    c"torrent_verify",
    c"torrents",
    c"totalSize",
    c"total_size",
    c"trackerAdd",
    c"trackerList",
    c"trackerRemove",
    c"trackerReplace",
    c"trackerStats",
    c"tracker_add",
    c"tracker_list",
    c"tracker_remove",
    c"tracker_replace",
    c"tracker_stats",
    c"trackers",
    c"trash-can-enabled",
    c"trash-original-torrent-files",
    c"trash_can_enabled",
    c"trash_original_torrent_files",
    c"umask",
    c"units",
    c"upload-slots-per-torrent",
    c"uploadLimit",
    c"uploadLimited",
    c"uploadRatio",
    c"uploadSpeed",
    c"upload_limit",
    c"upload_limited",
    c"upload_only",
    c"upload_ratio",
    c"upload_slots_per_torrent",
    c"upload_speed",
    c"uploaded",
    c"uploaded-bytes",
    c"uploadedBytes",
    c"uploadedEver",
    c"uploaded_bytes",
    c"uploaded_ever",
    c"url-list",
    c"use-global-speed-limit",
    c"use-speed-limit",
    c"use_global_speed_limit",
    c"use_speed_limit",
    c"ut_holepunch",
    c"ut_metadata",
    c"ut_pex",
    c"utp-enabled",
    c"utp_enabled",
    c"v",
    c"version",
    c"wanted",
    c"watch-dir",
    c"watch-dir-enabled",
    c"watch-dir-force-generic",
    c"watch_dir",
    c"watch_dir_enabled",
    c"watch_dir_force_generic",
    c"webseeds",
    c"webseedsSendingToUs",
    c"webseeds_sending_to_us",
    c"yourip",
];
//|
//| bool constexpr quarks_are_sorted()
//| {
// [deviation: quark.001]
const fn quarks_are_sorted() -> bool {
//|     for (size_t i = 1; i < std::size(MyStatic); ++i)
//|     {
    let mut i: usize = 1;
    while i < MyStatic.len() {
//|         if (MyStatic[i - 1] >= MyStatic[i])
//|         {
        if shim::sv_ge(MyStatic[i.wrapping_sub(1)].to_bytes(), MyStatic[i].to_bytes()) {
//|             return false;
            return false;
//|         }
        }
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     return true;
    return true;
//| }
}
//|
//| static_assert(quarks_are_sorted(), "Predefined quarks must be sorted by their string value");
const _: () = assert!(quarks_are_sorted(), "Predefined quarks must be sorted by their string value");
//| static_assert(std::size(MyStatic) == TR_N_KEYS);
const _: () = assert!(MyStatic.len() == TR_N_KEYS as usize);
//|
//| auto& my_runtime{ *new std::vector<std::string_view>{} };
// [deviation: quark.002] the runtime table is locked (leaf lock: held only for one search, id and push, never across a call back out).
static my_runtime: std::sync::Mutex<Vec<&'static [u8]>> = std::sync::Mutex::new(Vec::new());
fn my_runtime_lock() -> std::sync::MutexGuard<'static, Vec<&'static [u8]>> {
    my_runtime.lock().unwrap_or_else(|e| e.into_inner())
}
// [deviation: quark.003] cap on runtime quarks minted by parsers from untrusted dict keys (QUARK-GROWTH).
const PARSED_KEY_CAP: usize = 4096;
static parsed_key_count: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::optional<tr_quark> tr_quark_lookup(std::string_view key)
//| {
pub fn tr_quark_lookup(key: &[u8]) -> Option<tr_quark> {
//|     // is it in our static array?
//|     auto constexpr Sbegin = std::begin(MyStatic);
    let Sbegin: usize = 0;
//|     auto constexpr Send = std::end(MyStatic);
    let Send: usize = MyStatic.len();
//|
//|     if (auto const sit = std::lower_bound(Sbegin, Send, key); sit != Send && *sit == key)
//|     {
    {
        let sit: usize = MyStatic[Sbegin..Send].partition_point(|e| e.to_bytes() < key) + Sbegin;
        if sit != Send && MyStatic[sit].to_bytes() == key {
//|         return std::distance(Sbegin, sit);
            return Some(((sit as isize) - (Sbegin as isize)) as tr_quark);
//|     }
        }
    }
//|
//|     /* was it added during runtime? */
//|     auto const rbegin = std::begin(my_runtime);
//|     auto const rend = std::end(my_runtime);
//|     if (auto const rit = std::find(rbegin, rend, key); rit != rend)
//|     {
    {
        let rt = my_runtime_lock();
        if let Some(rit) = rt.iter().position(|e| *e == key) {
//|         return TR_N_KEYS + std::distance(rbegin, rit);
            return Some((TR_N_KEYS as usize).wrapping_add(rit) as tr_quark);
//|     }
        }
    }
//|
//|     return {};
    return None;
//| }
}
//|
//| tr_quark tr_quark_new(std::string_view str)
//| {
pub fn tr_quark_new(str: &[u8]) -> tr_quark {
    return quark_new_locked(str, None).unwrap();
}
// Like `tr_quark_new` for keys parsed from untrusted input: an unknown key is interned only while fewer than
// PARSED_KEY_CAP such keys exist; past that it returns None (lookup-only) and the parser rejects the input.
pub fn tr_quark_new_parsed(str: &[u8]) -> Option<tr_quark> {
    return quark_new_locked(str, Some(PARSED_KEY_CAP));
}
// Number of runtime quarks (static ones excluded).
pub fn tr_quark_runtime_len() -> usize {
    return my_runtime_lock().len();
}
fn quark_new_locked(str: &[u8], parsed_cap: Option<usize>) -> Option<tr_quark> {
    // one lock for the static search, the runtime search, the id and the push (QUARK-RACE)
//|     if (auto const prior = tr_quark_lookup(str); prior)
//|     {
//|         return *prior;
//|     }
    if let Some(prior) = static_lookup(str) {
        return Some(prior);
    }
    let mut rt = my_runtime_lock();
    if let Some(rit) = rt.iter().position(|e| *e == str) {
        return Some((TR_N_KEYS as usize).wrapping_add(rit) as tr_quark);
    }
    if let Some(cap) = parsed_cap {
        if parsed_key_count.load(std::sync::atomic::Ordering::Relaxed) >= cap {
            return None;
        }
        parsed_key_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
//|
//|     auto const ret = TR_N_KEYS + std::size(my_runtime);
    let ret: usize = (TR_N_KEYS as usize).wrapping_add(rt.len());
//|     auto const len = std::size(str);
//|     auto* perma = new char[len + 1];
//|     std::copy_n(std::begin(str), len, perma);
//|     perma[len] = '\0';
//|     my_runtime.emplace_back(perma);
    // [deviation: quark.002] leaked buffer of len + 1 bytes (trailing NUL); the view keeps embedded NULs (no truncation)
    let mut buf = Vec::with_capacity(str.len().wrapping_add(1));
    buf.extend_from_slice(str);
    buf.push(0);
    let perma: &'static [u8] = Box::leak(buf.into_boxed_slice());
    rt.push(&perma[..str.len()]);
//|     return ret;
    return Some(ret as tr_quark);
//| }
}
fn static_lookup(key: &[u8]) -> Option<tr_quark> {
    let sit: usize = MyStatic.partition_point(|e| e.to_bytes() < key);
    if sit != MyStatic.len() && MyStatic[sit].to_bytes() == key {
        return Some(sit as tr_quark);
    }
    return None;
}
//|
//| std::string_view tr_quark_get_string_view(tr_quark q)
//| {
pub fn tr_quark_get_string_view(q: tr_quark) -> &'static [u8] {
//|     return q < TR_N_KEYS ? MyStatic[q] : my_runtime[q - TR_N_KEYS];
    // [upstream-bug: UB-quark-001]
    return if q < (TR_N_KEYS as usize) { MyStatic[q].to_bytes() } else { my_runtime_lock()[q.wrapping_sub(TR_N_KEYS as usize)] };
//| }
}

